// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Consuming settlement preserves receipts and keeps every uncertain owner closed.

use super::*;
use crate::restore_intent_store::transaction::{SettledTransaction, SettlementFailure};
use solstone_core_backup::archive_readback::{
    OwnedDirectReadHold, OwnedHeldDirectRead, OwnedSettledDirectRead, ReadOperation, ReadbackError,
    RefusedDirectRead,
};
use solstone_core_journal_io::media::RootActivityCarrier;
use solstone_core_retention::restore_intent::AttemptEffects;

pub enum RestoreFinishRefusal<'a> {
    Native {
        file: Option<usize>,
        reason: &'static str,
        source: Option<&'a std::io::Error>,
        readback: Option<ReadbackError>,
    },
    Lower(ReadbackError),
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

fn file_facts(file: &FileRecord) -> RestoreFileFacts<'_> {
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
            FileOwner::Transaction(outcome) => FileEvidence::Transaction(Box::new(outcome.facts())),
            FileOwner::Review(review) => FileEvidence::LegacyReview(review.facts()),
        },
    }
}

fn qualify_native(files: &[FileRecord], operation: &ReadOperation) -> Result<(), NativeRefusal> {
    qualify_files(files, operation.carrier(), false)?;
    operation
        .revalidate_admission()
        .map_err(|readback| NativeRefusal {
            file: None,
            failure: SettlementFailure::refused("settlement_read_refused"),
            readback: Some(readback),
        })
}

/// A staging failure that left no stage never qualifies success; only a
/// refused release, which never reports success, accepts it.
fn qualify_files(
    files: &[FileRecord],
    carrier: &Arc<RootActivityCarrier>,
    removed_staging: bool,
) -> Result<(), NativeRefusal> {
    for (index, file) in files.iter().enumerate() {
        let failure = match &file.owner {
            FileOwner::None
                if file.files == 0
                    && file.bytes == 0
                    && file.disposition == RestoreDisposition::Unattempted =>
            {
                None
            }
            FileOwner::Staging(failure)
                if removed_staging && failure.removed() && file.files == 0 && file.bytes == 0 =>
            {
                None
            }
            FileOwner::None | FileOwner::Staging(_) | FileOwner::Review(_) => {
                Some(SettlementFailure::refused("unsettled_file"))
            }
            // It qualified before it was cleaned up.
            FileOwner::Transaction(transaction) if transaction.cleaned_up() => {
                transaction.revalidate_settlement(carrier).err()
            }
            FileOwner::Transaction(transaction) => transaction
                .qualify_settlement(
                    carrier,
                    &file.witness,
                    file.disposition,
                    AttemptEffects {
                        files: file.files,
                        bytes: file.bytes,
                    },
                )
                .and_then(|()| transaction.revalidate_settlement(carrier))
                .err(),
        };
        if let Some(failure) = failure {
            return Err(NativeRefusal {
                file: Some(index),
                failure,
                readback: None,
            });
        }
    }
    Ok(())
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

    /// End a refused restore once every file is settled, unattempted or left
    /// no stage, and every child its read launched was reaped. Its empty
    /// carrier remains for the outside finish owner; nothing reports success.
    pub fn release_refused(
        mut self,
    ) -> Result<(RefusedDirectRead, SettledRestoreReport), Box<Self>> {
        let carrier = Arc::clone(self.carrier());
        let settled = qualify_files(&self.files, &carrier, true).and_then(|()| {
            self.files
                .iter_mut()
                .enumerate()
                .try_for_each(|(index, file)| cleanup_file(index, file, &carrier))
        });
        drop(carrier);
        if settled.is_err() {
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

fn cleanup_native(
    files: &mut [FileRecord],
    carrier: &Arc<RootActivityCarrier>,
) -> Result<(), NativeRefusal> {
    // Inspect all files first; retain every earlier successful cleanup on a later refusal.
    for (index, file) in files.iter_mut().enumerate() {
        cleanup_file(index, file, carrier)?;
    }
    Ok(())
}

fn cleanup_file(
    index: usize,
    file: &mut FileRecord,
    carrier: &Arc<RootActivityCarrier>,
) -> Result<(), NativeRefusal> {
    if let FileOwner::Transaction(transaction) = &mut file.owner
        && !transaction.cleaned_up()
        && let Err(failure) = transaction
            .revalidate_settlement(carrier)
            .and_then(|()| transaction.cleanup_settlement())
            .and_then(|()| transaction.revalidate_settlement(carrier))
    {
        return Err(NativeRefusal {
            file: Some(index),
            failure,
            readback: None,
        });
    }
    Ok(())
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
                owner,
            } = file;
            let transaction = match owner {
                FileOwner::Transaction(transaction) => Some(Box::new(transaction.into_settled())),
                // Only a refused release admits Staging, and only once no stage
                // remains; qualification excludes a retained review. No cleanup
                // is inferred on consumption.
                FileOwner::None | FileOwner::Staging(_) | FileOwner::Review(_) => None,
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
        let qualified = qualify_native(&self.files, self._operation.as_read());
        if let Err(refusal) =
            qualified.and_then(|()| cleanup_native(&mut self.files, self._operation.carrier()))
        {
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
