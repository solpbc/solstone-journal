// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Actual joined S3 transport under the original teardown admission and budget.

use std::collections::BTreeSet;

use crate::teardown::owned::{
    RemoteTeardownPhase, TeardownOperation, TeardownProtocolRefusal, TeardownRemoteRefusal,
};
use crate::teardown_admission::{CarrierTeardownAdmission, TeardownReader};

#[cfg(not(target_os = "ios"))]
use solstone_core_backup::HostedBinding;

use super::{DELETE_OBJECT_BATCH_SIZE, S3Credentials, Signer, base64, strict};

impl From<strict::ProtocolError> for TeardownRemoteRefusal {
    fn from(error: strict::ProtocolError) -> Self {
        use strict::ProtocolError as Error;
        Self::Protocol(match error {
            Error::Malformed => TeardownProtocolRefusal::Malformed,
            Error::Limit => TeardownProtocolRefusal::Limit,
            Error::Namespace => TeardownProtocolRefusal::Namespace,
            Error::Pagination => TeardownProtocolRefusal::Pagination,
            Error::Acknowledgment => TeardownProtocolRefusal::Acknowledgment,
        })
    }
}

fn binding_prefix(admission: &CarrierTeardownAdmission) -> Result<&str, TeardownRemoteRefusal> {
    let binding = admission.configuration().binding();
    Ok(&binding
        .ok_or(TeardownRemoteRefusal::BindingUnavailable)?
        .prefix)
}

struct OwnedClient<'a, 'reader> {
    operation: &'a mut TeardownOperation,
    admission: &'a CarrierTeardownAdmission,
    reader: &'a mut TeardownReader<'reader>,
    credentials: &'a S3Credentials,
    limit: strict::InventoryLimit,
}

impl OwnedClient<'_, '_> {
    fn request(
        &self,
        method: &str,
        key: Option<&str>,
        query: Vec<(String, String)>,
        body: Vec<u8>,
        extra: Vec<(String, String)>,
    ) -> Result<Vec<u8>, TeardownRemoteRefusal> {
        self.operation
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?;
        self.admission
            .revalidate()
            .map_err(TeardownRemoteRefusal::Admission)?;
        let binding = self
            .admission
            .configuration()
            .binding()
            .ok_or(TeardownRemoteRefusal::BindingUnavailable)?;
        // Signing has no transport; execution always uses the bounded joined entry.
        let date = self.operation.date()?;
        let signer = Signer {
            credentials: self.credentials,
            amz_date: &date,
        };
        let request = signer.signed_request(method, &binding.bucket, key, query, body, extra);
        let response = self.operation.request(request);
        self.admission
            .revalidate()
            .map_err(TeardownRemoteRefusal::Admission)?;
        let response = response?;
        if !(200..300).contains(&response.status) {
            return Err(TeardownRemoteRefusal::HttpStatus(response.status));
        }
        Ok(response.body)
    }

    fn objects(&mut self) -> Result<Vec<String>, TeardownRemoteRefusal> {
        let prefix = binding_prefix(self.admission)?;
        let mut limit = std::mem::take(&mut self.limit);
        let listed = list(prefix, &mut limit, |query| {
            self.request("GET", None, query, vec![], vec![])
        });
        self.limit = limit;
        listed
    }

    fn uploads(&mut self) -> Result<Vec<(String, String)>, TeardownRemoteRefusal> {
        let prefix = binding_prefix(self.admission)?;
        let mut uploads = BTreeSet::new();
        let mut markers = BTreeSet::new();
        let mut current: Option<(String, String)> = None;
        loop {
            let mut query = vec![
                ("uploads".into(), "".into()),
                ("prefix".into(), prefix.to_owned()),
            ];
            if let Some((key, id)) = &current {
                query.push(("key-marker".into(), key.clone()));
                query.push(("upload-id-marker".into(), id.clone()));
            }
            let body = self.request("GET", None, query, vec![], vec![])?;
            let page = strict::uploads(&body, prefix)?;
            for (key, id) in page.uploads {
                self.limit.add(&[&key, &id])?;
                if !uploads.insert((key, id)) {
                    return Err(strict::ProtocolError::Pagination.into());
                }
            }
            match page.next {
                Some(marker) => {
                    self.limit.add(&[&marker.0, &marker.1])?;
                    if !marker.0.starts_with(prefix) || !markers.insert(marker.clone()) {
                        return Err(strict::ProtocolError::Pagination.into());
                    }
                    current = Some(marker);
                }
                None => return Ok(uploads.into_iter().collect()),
            }
        }
    }

    fn before_delete(&mut self) -> Result<(), TeardownRemoteRefusal> {
        self.operation
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?;
        self.admission
            .check(self.reader)
            .map_err(TeardownRemoteRefusal::Admission)?;
        self.operation
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?;
        Ok(())
    }
}

fn check_endpoint(credentials: &S3Credentials) -> Result<(), TeardownRemoteRefusal> {
    let uri = credentials
        .endpoint
        .parse::<ureq::http::Uri>()
        .map_err(|_| TeardownRemoteRefusal::Protocol(TeardownProtocolRefusal::Namespace))?;
    if !matches!(uri.scheme_str(), Some("http" | "https"))
        || uri
            .authority()
            .is_none_or(|authority| authority.as_str().contains('@'))
        || !matches!(uri.path(), "" | "/")
        || uri.query().is_some()
    {
        return Err(TeardownRemoteRefusal::Protocol(
            TeardownProtocolRefusal::Namespace,
        ));
    }
    Ok(())
}

/// Every key under `prefix`, each page asked for with `get`.
fn list(
    prefix: &str,
    limit: &mut strict::InventoryLimit,
    mut get: impl FnMut(Vec<(String, String)>) -> Result<Vec<u8>, TeardownRemoteRefusal>,
) -> Result<Vec<String>, TeardownRemoteRefusal> {
    let mut keys = BTreeSet::new();
    let mut tokens = BTreeSet::new();
    let mut continuation: Option<String> = None;
    loop {
        let mut query = vec![
            ("list-type".into(), "2".into()),
            ("prefix".into(), prefix.to_owned()),
        ];
        if let Some(token) = &continuation {
            query.push(("continuation-token".into(), token.clone()));
        }
        let page = strict::objects(&get(query)?, prefix)?;
        for key in page.keys {
            limit.add(&[&key])?;
            if !keys.insert(key) {
                return Err(strict::ProtocolError::Pagination.into());
            }
        }
        match page.next {
            Some(token) => {
                limit.add(&[&token])?;
                if !tokens.insert(token.clone()) {
                    return Err(strict::ProtocolError::Pagination.into());
                }
                continuation = Some(token);
            }
            None => return Ok(keys.into_iter().collect()),
        }
    }
}

/// What the storage lists in one folder of this backup, by name, or in all of it
/// for an empty `folder`. It needs nothing of the backup's own, which a wipe that
/// was cut short can leave too little of for restic to open.
#[cfg(not(target_os = "ios"))]
pub(crate) fn names_in(
    operation: &TeardownOperation,
    binding: &HostedBinding,
    credentials: &S3Credentials,
    folder: &str,
) -> Result<BTreeSet<String>, TeardownRemoteRefusal> {
    check_endpoint(credentials)?;
    let prefix = format!("{}/{folder}", binding.prefix.trim_end_matches('/'));
    let keys = list(&prefix, &mut Default::default(), |query| {
        let signer = Signer {
            credentials,
            amz_date: &operation.date()?,
        };
        let request = signer.signed_request("GET", &binding.bucket, None, query, vec![], vec![]);
        let response = operation.request(request)?;
        if !(200..300).contains(&response.status) {
            return Err(TeardownRemoteRefusal::HttpStatus(response.status));
        }
        Ok(response.body)
    })?;
    Ok(keys
        .iter()
        .filter_map(|key| key.strip_prefix(&prefix))
        .map(str::to_owned)
        .collect())
}

/// When a wipe deletes an object. One that is cut short leaves a backup that can
/// be looked in and backed up to again:
/// - snapshots first, so none is left whose files are gone;
/// - the index before the data, because a backup leaves out what the index lists,
///   and would leave out data that is gone;
/// - what opens the repository last.
fn wipe_step(prefix: &str, key: &str) -> u8 {
    let name = in_backup(prefix, key);
    match name.split_once('/') {
        Some(("snapshots", _)) => 0,
        Some(("index", _)) => 1,
        Some(("keys", _)) => 3,
        None if name == "config" => 3,
        _ => 2,
    }
}

fn in_backup<'k>(prefix: &str, key: &'k str) -> &'k str {
    let name = key.strip_prefix(prefix).unwrap_or(key);
    name.trim_start_matches('/')
}

fn snapshot_name<'k>(prefix: &str, key: &'k str) -> Option<&'k str> {
    in_backup(prefix, key).strip_prefix("snapshots/")
}

pub(crate) fn wipe(
    operation: &mut TeardownOperation,
    admission: &CarrierTeardownAdmission,
    reader: &mut TeardownReader<'_>,
    credentials: &S3Credentials,
) -> Result<(), TeardownRemoteRefusal> {
    check_endpoint(credentials)?;
    let mut client = OwnedClient {
        operation,
        admission,
        reader,
        credentials,
        limit: strict::InventoryLimit::default(),
    };
    client.operation.report_mut().phase = RemoteTeardownPhase::Inventory;
    let prefix = binding_prefix(admission)?;
    let mut keys = client.objects()?;
    client
        .operation
        .only_what_it_may_take(keys.iter().filter_map(|key| snapshot_name(prefix, key)))?;
    keys.sort_by_key(|key| wipe_step(prefix, key));
    // A step starts only once the one before it is confirmed gone, so no request
    // holds two of them: storage may do part of a request, in any order.
    let batches = keys
        .chunk_by(|a, b| wipe_step(prefix, a) == wipe_step(prefix, b))
        .flat_map(|step| step.chunks(DELETE_OBJECT_BATCH_SIZE));
    for batch in batches {
        let body = strict::delete_body(batch)?;
        let md5 = base64(&md5::compute(&body).0);
        client.before_delete()?;
        let report = client.operation.report_mut();
        report.phase = RemoteTeardownPhase::Deleting;
        report.delete_attempts += 1;
        let response = client.request(
            "POST",
            None,
            vec![("delete".into(), "".into())],
            body,
            vec![("Content-MD5".into(), md5)],
        )?;
        strict::deleted(&response, batch)?;
        client.operation.report_mut().delete_confirmations += 1;
    }
    let uploads = client.uploads()?;
    for (key, id) in uploads {
        client.before_delete()?;
        let report = client.operation.report_mut();
        report.phase = RemoteTeardownPhase::Aborting;
        report.abort_attempts += 1;
        client.request(
            "DELETE",
            Some(&key),
            vec![("uploadId".into(), id)],
            vec![],
            vec![],
        )?;
        client.operation.report_mut().abort_confirmations += 1;
    }
    client.operation.report_mut().phase = RemoteTeardownPhase::Confirming;
    if !client.objects()?.is_empty() {
        return Err(TeardownRemoteRefusal::Residual);
    }
    client.operation.report_mut().objects_empty = true;
    if !client.uploads()?.is_empty() {
        return Err(TeardownRemoteRefusal::Residual);
    }
    client.operation.report_mut().uploads_empty = true;
    client.before_delete()?;
    Ok(())
}

#[cfg(all(test, feature = "full-tests"))]
mod native_tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::wipe_step;

    /// Every object of the repository in `repo`, as a wipe names it.
    fn objects(repo: &Path, folder: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap().map(Result::unwrap) {
            if entry.path().is_dir() {
                objects(repo, &entry.path(), found);
            } else {
                let path = entry.path().strip_prefix(repo).unwrap().to_owned();
                let parts = path.iter().map(|part| part.to_str().unwrap());
                found.push(parts.collect::<Vec<_>>().join("/"));
            }
        }
    }

    /// Wherever a wipe is cut short, up to what opens the backup, the next backup
    /// restores, and so does each snapshot that is left. That a backup leaves out
    /// what the index lists is restic's doing, so only restic can show it.
    #[test]
    #[ignore = "requires a native restic executable; set SOLSTONE_NATIVE_RESTIC and run explicitly"]
    fn a_backup_made_after_a_wipe_was_cut_short_restores() {
        let restic = std::env::var_os("SOLSTONE_NATIVE_RESTIC").expect("SOLSTONE_NATIVE_RESTIC");
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path().join("journal");
        fs::create_dir(&journal).unwrap();
        let run = |repo: &Path, args: &[&str]| {
            let output = Command::new(&restic)
                .env_remove("RESTIC_REPOSITORY_FILE")
                .env_remove("RESTIC_PASSWORD_FILE")
                .env("RESTIC_PASSWORD", "made-up")
                .args(["--no-cache", "-q", "-r"])
                .arg(repo)
                .args(args)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{args:?}: {stderr}");
        };
        let backup = |repo: &Path| run(repo, &["backup", journal.to_str().unwrap()]);
        let whole = temp.path().join("whole");
        run(&whole, &["init"]);
        let recording = |seed: u32| {
            let bytes = (0..100_000u32).flat_map(move |n| {
                n.wrapping_add(seed)
                    .wrapping_mul(2_654_435_761)
                    .to_le_bytes()
            });
            bytes.collect::<Vec<_>>()
        };
        for seed in [1, 2] {
            fs::write(journal.join(seed.to_string()), recording(seed * 1_000_000)).unwrap();
            backup(&whole);
        }
        let mut order = Vec::new();
        objects(&whole, &whole, &mut order);
        order.sort();
        order.sort_by_key(|key| wipe_step("", key));
        let opens = order.iter().position(|key| wipe_step("", key) == 3);
        for cut in 1..=opens.unwrap() {
            let left = temp.path().join(format!("cut-{cut}"));
            for key in &order[cut..] {
                let to = left.join(key);
                fs::create_dir_all(to.parent().unwrap()).unwrap();
                fs::copy(whole.join(key), to).unwrap();
            }
            for folder in ["data", "index", "keys", "locks", "snapshots"] {
                fs::create_dir_all(left.join(folder)).unwrap();
            }
            backup(&left);
            run(&left, &["check", "--read-data"]);
            let restored: PathBuf = temp.path().join(format!("restored-{cut}"));
            let snapshot = format!("latest:{}", crate::restic_tree_path(&journal));
            run(
                &left,
                &["restore", &snapshot, "--target", restored.to_str().unwrap()],
            );
            for seed in ["1", "2"] {
                assert_eq!(
                    fs::read(restored.join(seed)).unwrap(),
                    fs::read(journal.join(seed)).unwrap(),
                    "after {:?}",
                    &order[..cut]
                );
            }
        }
    }
}
