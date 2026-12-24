// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Consuming settlement preserves receipts and keeps every uncertain owner closed.

use super::*;
use solstone_core_backup::archive_readback::{
    OwnedDirectReadHold, OwnedHeldDirectRead, OwnedSettledDirectRead, ReadOperation, ReadbackError,
    RefusedDirectRead,
};
use solstone_core_journal_io::media::RootActivityCarrier;

pub enum RestoreFinishRefusal<'a> {
    Native {
        file: Option<usize>,
        reason: &'static str,
        source: Option<&'a std::io::Error>,
        readback: Option<ReadbackError>,
    },
    Lower(ReadbackError),
}

impl RestoreFinishRefusal<'_> {
    /// What kept the run from ending well when it wasn't a file, which says so
    /// itself. Being asked to stop is nothing that went wrong.
    pub fn said(&self) -> Option<String> {
        let error = match self {
            Self::Native { file: Some(_), .. } => return None,
            Self::Native {
                source: Some(source),
                ..
            } => return solstone_core_backup::without_a_path(source),
            Self::Native { readback, .. } => (*readback)?,
            Self::Lower(error) => *error,
        };
        (error != ReadbackError::Admission(AdmissionError::Cancelled)).then(|| error.to_string())
    }
}

struct NativeRefusal {
    file: Option<usize>,
    failure: SettlementFailure,
    readback: Option<ReadbackError>,
}

impl NativeRefusal {
    fn facts(&self) -> RestoreFinishRefusal<'_> {
        RestoreFinishRefusal::Native {
            file: self.file,
            reason: self.failure.reason,
            source: self.failure.source.as_ref(),
            readback: self.readback,
        }
    }
}

enum OwnedRead {
    Native {
        read: Box<OwnedDirectReadHold>,
        refusal: NativeRefusal,
    },
    Lower(OwnedHeldDirectRead),
}

#[must_use = "closed custody must survive worker exit and rejected handoff"]
pub struct OwnedRestoreFinishHold {
    report: RestoreResult,
    files: Vec<FileRecord>,
    legacy: Vec<LegacyRestoreBinding>,
    read: OwnedRead,
}

struct SettledFile {
    _detail: usize,
    day: String,
    stream: String,
    segment: String,
    witness: ArchiveWitness,
    disposition: RestoreDisposition,
    reason: Option<&'static str>,
    files: u64,
    bytes: u64,
    said: Option<String>,
    transaction: Option<Box<SettledTransaction>>,
}

/// Original receipts/data only. Retain this alongside the outside Runtime result.
#[must_use]
pub struct SettledRestoreReport {
    report: RestoreResult,
    files: Vec<SettledFile>,
    legacy: Vec<LegacyRestoreBinding>,
}

pub(super) fn file_facts(file: &FileRecord) -> RestoreFileFacts<'_> {
    RestoreFileFacts {
        day: &file.day,
        stream: &file.stream,
        segment: &file.segment,
        witness: &file.witness,
        disposition: file.disposition,
        reason: file.reason,
        files_restored: file.files,
        bytes_restored: file.bytes,
        said: file.said.as_deref(),
        evidence: match &file.owner {
            FileOwner::None => FileEvidence::NotAttempted,
            FileOwner::Staging(failure) => FileEvidence::Staging(failure.facts()),
            FileOwner::PassedOver(facts) => FileEvidence::Staging(facts.clone()),
            FileOwner::Transaction(outcome) => FileEvidence::Transaction(Box::new(outcome.facts())),
            FileOwner::Settled(settled) => FileEvidence::Transaction(Box::new(settled.facts())),
            FileOwner::Review(review) => FileEvidence::LegacyReview(review.facts()),
        },
    }
}

/// Each recording was settled when it was done. One that wasn't, or that
/// couldn't be read, never qualifies success.
fn qualify_native(
    files: &mut [FileRecord],
    operation: &ReadOperation,
) -> Result<(), NativeRefusal> {
    for (index, file) in files.iter_mut().enumerate() {
        let failure = match &file.owner {
            FileOwner::Settled(_) => continue,
            FileOwner::None if file.untouched() => continue,
            FileOwner::Transaction(_) => file.unsettled.take(),
            _ => None,
        };
        return Err(NativeRefusal {
            file: Some(index),
            failure: failure.unwrap_or_else(|| SettlementFailure::refused("unsettled_file")),
            readback: None,
        });
    }
    operation
        .revalidate_admission()
        .map_err(|readback| NativeRefusal {
            file: None,
            failure: SettlementFailure::refused("settlement_read_refused"),
            readback: Some(readback),
        })
}

impl FileRecord {
    fn untouched(&self) -> bool {
        self.files == 0 && self.bytes == 0 && self.disposition == RestoreDisposition::Unattempted
    }

    /// Whether a refused run may let go of this one: nothing of it is left, or
    /// it can be settled now. That never reports success.
    fn release(&mut self, carrier: &Arc<RootActivityCarrier>) -> bool {
        match &self.owner {
            FileOwner::None => self.untouched(),
            FileOwner::PassedOver(_) => self.files == 0 && self.bytes == 0,
            FileOwner::Staging(failure) => failure.removed() && self.files == 0 && self.bytes == 0,
            FileOwner::Settled(_) => true,
            FileOwner::Transaction(_) => self.settle(carrier),
            FileOwner::Review(_) => false,
        }
    }
}

impl OwnedRestoreFinishHold {
    pub fn report(&self) -> &RestoreResult {
        &self.report
    }
    pub fn legacy_bindings(&self) -> impl ExactSizeIterator<Item = &LegacyRestoreBinding> {
        self.legacy.iter()
    }
    pub fn files(&self) -> impl ExactSizeIterator<Item = RestoreFileFacts<'_>> {
        self.files.iter().map(file_facts)
    }
    pub fn refusal(&self) -> RestoreFinishRefusal<'_> {
        match &self.read {
            OwnedRead::Lower(read) => RestoreFinishRefusal::Lower(read.reason()),
            OwnedRead::Native { refusal, .. } => refusal.facts(),
        }
    }
    pub fn carrier(&self) -> &Arc<RootActivityCarrier> {
        match &self.read {
            OwnedRead::Native { read, .. } => read.carrier(),
            OwnedRead::Lower(read) => read.carrier(),
        }
    }

    /// Every child its read launched was reaped, so nothing of it is running.
    /// This only observes; it ends and releases nothing.
    pub fn quiescent(&self) -> bool {
        match &self.read {
            OwnedRead::Native { read, .. } => read.quiescent(),
            OwnedRead::Lower(read) => read.quiescent(),
        }
    }

    /// End a refused restore once every file is settled, unattempted or left
    /// no stage, and every child its read launched was reaped. Its empty
    /// carrier remains for the outside finish owner; nothing reports success.
    pub fn release_refused(
        mut self,
    ) -> Result<(RefusedDirectRead, SettledRestoreReport), Box<Self>> {
        let carrier = Arc::clone(self.carrier());
        let released = self.files.iter_mut().all(|file| file.release(&carrier));
        drop(carrier);
        if !released {
            return Err(Box::new(self));
        }
        let Self {
            report,
            files,
            legacy,
            read,
        } = self;
        let released = match read {
            OwnedRead::Native { read, refusal } => (*read)
                .release_refused()
                .map_err(|read| OwnedRead::Native { read, refusal }),
            OwnedRead::Lower(read) => read
                .release_refused()
                .map_err(|read| OwnedRead::Lower(*read)),
        };
        match released {
            Ok(read) => Ok((
                read,
                SettledRestoreReport {
                    report,
                    files: settled_files(files),
                    legacy,
                },
            )),
            Err(read) => Err(Box::new(Self {
                report,
                files,
                legacy,
                read,
            })),
        }
    }
}

impl SettledRestoreReport {
    pub fn report(&self) -> &RestoreResult {
        &self.report
    }
    pub fn legacy_bindings(&self) -> impl ExactSizeIterator<Item = &LegacyRestoreBinding> {
        self.legacy.iter()
    }
    pub fn files(&self) -> impl ExactSizeIterator<Item = RestoreFileFacts<'_>> {
        self.files.iter().map(|file| RestoreFileFacts {
            day: &file.day,
            stream: &file.stream,
            segment: &file.segment,
            witness: &file.witness,
            disposition: file.disposition,
            reason: file.reason,
            files_restored: file.files,
            bytes_restored: file.bytes,
            said: file.said.as_deref(),
            evidence: file
                .transaction
                .as_ref()
                .map_or(FileEvidence::NotAttempted, |transaction| {
                    FileEvidence::Transaction(Box::new(transaction.facts()))
                }),
        })
    }
}

fn settled_files(files: Vec<FileRecord>) -> Vec<SettledFile> {
    files
        .into_iter()
        .map(|file| {
            let FileRecord {
                detail,
                day,
                stream,
                segment,
                witness,
                disposition,
                reason,
                files,
                bytes,
                passed_over: _,
                stopped: _,
                said,
                unsettled: _,
                owner,
            } = file;
            let transaction = match owner {
                FileOwner::Settled(settled) => Some(settled),
                // Only a refused release admits the unread ones, and only once
                // no stage remains. Neither end admits the other two.
                FileOwner::None
                | FileOwner::PassedOver(_)
                | FileOwner::Staging(_)
                | FileOwner::Transaction(_)
                | FileOwner::Review(_) => None,
            };
            SettledFile {
                _detail: detail,
                day,
                stream,
                segment,
                witness,
                disposition,
                reason,
                files,
                bytes,
                said,
                transaction,
            }
        })
        .collect()
}

impl OwnedRestoreRunOutcome {
    pub fn settle_direct(
        mut self,
    ) -> Result<(OwnedSettledDirectRead, SettledRestoreReport), Box<OwnedRestoreFinishHold>> {
        if let Err(refusal) = qualify_native(&mut self.files, self._operation.as_read()) {
            return Err(Box::new(OwnedRestoreFinishHold {
                report: self.report,
                files: self.files,
                legacy: self.legacy,
                read: OwnedRead::Native {
                    read: Box::new(self._operation.into_owned_hold()),
                    refusal,
                },
            }));
        }
        let Self {
            report,
            files,
            _operation,
            legacy,
        } = self;
        match _operation.settle_direct() {
            Err(read) => Err(Box::new(OwnedRestoreFinishHold {
                report,
                files,
                legacy,
                read: OwnedRead::Lower(read),
            })),
            Ok(read) => Ok((
                read,
                SettledRestoreReport {
                    report,
                    files: settled_files(files),
                    legacy,
                },
            )),
        }
    }

    pub fn into_owned_hold(self) -> OwnedRestoreFinishHold {
        OwnedRestoreFinishHold {
            report: self.report,
            files: self.files,
            legacy: self.legacy,
            read: OwnedRead::Native {
                read: Box::new(self._operation.into_owned_hold()),
                refusal: NativeRefusal {
                    file: None,
                    failure: SettlementFailure::refused("restore_unsettled"),
                    readback: None,
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn closed_native_custody_and_settled_data_are_send_static() {
        fn require<T: Send + 'static>() {}
        require::<super::OwnedRestoreFinishHold>();
        require::<super::SettledRestoreReport>();
    }
}
