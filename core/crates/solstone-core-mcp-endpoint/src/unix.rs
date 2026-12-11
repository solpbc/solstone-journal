// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::os::fd::AsFd;
use std::path::Path;

use nix::errno::Errno;
use nix::fcntl::{AT_FDCWD, AtFlags, Flock, FlockArg, OFlag, openat};
use nix::sys::stat::{FileStat, Mode, SFlag, fchmod, fstat, fstatat, mkdirat};
use nix::unistd::{fsync, geteuid};
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use solstone_core_journal_config::{
    McpEndpointCapability, mcp_endpoint_capability, mcp_endpoint_certificate_environment,
    mcp_endpoint_force_staging_renewal, read_journal_config_bound,
};
use solstone_core_journal_io::atomic::{
    BoundAtomicOutcome, atomic_replace_bound, write_bytes_exclusive_bound,
};
use solstone_core_journal_io::errors::AtomicWriteError;
use solstone_core_journal_io::journal_root::JournalRoot;
use solstone_core_sol_link::committed::load_committed_identity_bound;

#[cfg(all(unix, any(test, feature = "test-hooks")))]
use crate::test_seam::{OwnerBootstrapPrimitive, checkpoint};
use crate::{McpEndpointBootstrapError, McpEndpointOwnerContext};

const ENDPOINT_DIRECTORY: &str = "mcp-endpoint";
const TLS_DIRECTORY: &str = "tls";
const TLS_STATE_FILE: &str = "state.json";
const TLS_RENEWAL_FILE: &str = "renewal.json";
const TLS_ISSUANCE_FILE: &str = "issuance.json";
const TLS_STAGING_ACCOUNT_FILE: &str = "account-staging.pk8";
const TLS_PRODUCTION_ACCOUNT_FILE: &str = "account-production.pk8";
const CREATE_LOCK: &str = ".create.lock";
const POP_KEY: &str = "pop.ed25519.pk8";
const DIRECTORY_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;
const MAX_POP_PKCS8_DER_BYTES: u64 = 512;
const POP_PKCS8_READ_LIMIT: u64 = MAX_POP_PKCS8_DER_BYTES + 1;
pub(crate) const MAX_TLS_STATE_BYTES: usize = 256 * 1024;
pub(crate) const MAX_TLS_ACME_ACCOUNT_BYTES: usize = 1024;
pub(crate) const MAX_TLS_RENEWAL_BYTES: usize = 8192;
pub(crate) const MAX_TLS_ISSUANCE_BYTES: usize = 16384;

const DIRECTORY_OPEN_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_DIRECTORY)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);
pub(crate) const FILE_OPEN_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_NONBLOCK)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);
pub(crate) const LOCK_OPEN_FLAGS: OFlag = OFlag::O_RDWR
    .union(OFlag::O_NONBLOCK)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FileIdentity {
    device: u64,
    inode: u64,
}

struct EndpointDirectory {
    file: File,
}

/// Owner-only descriptor for the endpoint's TLS state.
///
/// It is deliberately crate-private: callers may neither supply another
/// directory nor obtain the descriptor that names private certificate bytes.
pub(crate) struct TlsStateDirectory {
    file: File,
    owner: u32,
}

struct LoadedKey {
    identity: FileIdentity,
    bytes: Vec<u8>,
}

pub(super) fn bootstrap(
    journal_root: &Path,
) -> Result<Option<McpEndpointOwnerContext>, McpEndpointBootstrapError> {
    bootstrap_route(journal_root, None)
}

pub(super) fn bootstrap_route(
    journal_root: &Path,
    pds_hostname: Option<String>,
) -> Result<Option<McpEndpointOwnerContext>, McpEndpointBootstrapError> {
    use McpEndpointBootstrapError::{Capability, ConfigRead, Endpoint};

    let root =
        JournalRoot::open(journal_root).map_err(failed(SetupStep::JournalFolder, Endpoint))?;
    let config =
        read_journal_config_bound(&root).map_err(failed(SetupStep::Configuration, ConfigRead))?;
    if pds_hostname.is_none() {
        match mcp_endpoint_capability(&config)
            .map_err(failed(SetupStep::Configuration, Capability))?
        {
            McpEndpointCapability::Disabled => return Ok(None),
            McpEndpointCapability::Enabled => {}
        }
    }
    let certificate_environment = mcp_endpoint_certificate_environment(&config)
        .map_err(failed(SetupStep::Configuration, Capability))?;
    let force_staging_renewal = mcp_endpoint_force_staging_renewal(&config)
        .map_err(failed(SetupStep::Configuration, Capability))?;

    checkpoint(OwnerBootstrapPrimitive::CommittedIdentityLoad)
        .map_err(failed(SetupStep::Identity, Endpoint))?;
    revalidate_root_binding(&root).map_err(failed(SetupStep::JournalFolder, Endpoint))?;
    let committed =
        load_committed_identity_bound(&root).map_err(failed(SetupStep::Identity, Endpoint))?;

    checkpoint(OwnerBootstrapPrimitive::RootRevalidateBeforeEndpoint)
        .map_err(failed(SetupStep::JournalFolder, Endpoint))?;
    revalidate_root_binding(&root).map_err(failed(SetupStep::JournalFolder, Endpoint))?;

    checkpoint(OwnerBootstrapPrimitive::EffectiveUid)
        .map_err(failed(SetupStep::EndpointFolder, Endpoint))?;
    let owner = geteuid().as_raw();
    let root = if pds_hostname.is_some() {
        let folder = open_endpoint_folder(&root, owner, "pds")
            .map_err(failed(SetupStep::EndpointFolder, Endpoint))?;
        let nested = JournalRoot::open(&root.canonical_path().join("pds"))
            .map_err(failed(SetupStep::EndpointFolder, Endpoint))?;
        ensure_named_handle_binding(
            &root,
            OsStr::new("pds"),
            &folder.file,
            OwnerBootstrapPrimitive::DirectoryBindingCheckBeforeLock,
        )
        .map_err(failed(SetupStep::EndpointFolder, Endpoint))?;
        nested
    } else {
        root
    };
    let endpoint = create_or_open_endpoint_directory(&root, owner)
        .map_err(failed(SetupStep::EndpointFolder, Endpoint))?;
    ensure_named_handle_binding(
        &root,
        OsStr::new(ENDPOINT_DIRECTORY),
        &endpoint.file,
        OwnerBootstrapPrimitive::DirectoryBindingCheckBeforeLock,
    )
    .map_err(failed(SetupStep::EndpointFolder, Endpoint))?;
    let lock =
        create_or_open_lock(&endpoint.file, owner).map_err(failed(SetupStep::Lock, Endpoint))?;
    checkpoint(OwnerBootstrapPrimitive::LockAcquire).map_err(failed(SetupStep::Lock, Endpoint))?;
    let lock = Flock::lock(lock, FlockArg::LockExclusive)
        .map_err(|(_, errno)| errno)
        .map_err(failed(SetupStep::Lock, Endpoint))?;
    validate_named_regular_binding(
        &endpoint.file,
        OsStr::new(CREATE_LOCK),
        &lock,
        owner,
        OwnerBootstrapPrimitive::LockBindingAfterAcquire,
    )
    .map_err(failed(SetupStep::Lock, Endpoint))?;

    let loaded =
        load_or_generate_key(&endpoint.file, owner).map_err(failed(SetupStep::Key, Endpoint))?;
    let keypair = finalize_key(
        &root,
        &endpoint.file,
        &lock,
        owner,
        loaded.identity,
        &loaded.bytes,
    )
    .map_err(failed(SetupStep::Key, Endpoint))?;
    Ok(Some(McpEndpointOwnerContext {
        _private: (),
        pds_hostname,
        committed: std::sync::Arc::new(committed),
        keypair: std::sync::Arc::new(keypair),
        journal_root: std::sync::Arc::new(root),
        certificate_environment,
        force_staging_renewal,
        acme_account_uri: std::sync::Arc::new(std::sync::Mutex::new(None)),
        acme_account_setup: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    }))
}

/// The bootstrap step that refused, named in the log so an owner can find the
/// entry that needs a change: most of these refusals do not clear up on their
/// own. Each message is a fixed literal; no error detail reaches the log.
#[derive(Clone, Copy)]
enum SetupStep {
    JournalFolder,
    Configuration,
    Identity,
    EndpointFolder,
    Lock,
    Key,
}

fn failed<E>(
    step: SetupStep,
    class: McpEndpointBootstrapError,
) -> impl FnOnce(E) -> McpEndpointBootstrapError {
    move |_| {
        match step {
            SetupStep::JournalFolder => {
                log::warn!(
                    "solstone.me address setup failed: the journal folder could not be opened, or changed during setup"
                );
            }
            SetupStep::Configuration => {
                log::warn!(
                    "solstone.me address setup failed: config/journal.json could not be read or has an invalid mcp_endpoint setting"
                );
            }
            SetupStep::Identity => {
                log::warn!(
                    "solstone.me address setup failed: the journal identity under link/ could not be loaded"
                );
            }
            SetupStep::EndpointFolder => {
                log::warn!(
                    "solstone.me address setup failed: mcp-endpoint/ must be a folder owned by the journal's user, not a link"
                );
            }
            SetupStep::Lock => {
                log::warn!(
                    "solstone.me address setup failed: mcp-endpoint/.create.lock must be a file owned by the journal's user with mode 0600, not a link"
                );
            }
            SetupStep::Key => {
                log::warn!(
                    "solstone.me address setup failed: mcp-endpoint/pop.ed25519.pk8 must be a valid key file owned by the journal's user with mode 0600, not a link"
                );
            }
        }
        class
    }
}

/// Open the fixed `<journal>/mcp-endpoint/tls/` directory, creating it with
/// owner-only permissions only after the endpoint capability has admitted the
/// journal. State file reads and writes remain descriptor-bound below it.
pub(crate) fn open_tls_state_directory(root: &JournalRoot) -> io::Result<TlsStateDirectory> {
    let owner = geteuid().as_raw();
    revalidate_root_binding(root)?;
    let endpoint = create_or_open_endpoint_directory(root, owner)?;
    let file =
        create_or_open_owned_child_directory(&endpoint.file, OsStr::new(TLS_DIRECTORY), owner)?;
    revalidate_root_binding(root)?;
    Ok(TlsStateDirectory { file, owner })
}

/// Read the one TLS state file only after no-follow, type, effective-owner,
/// exact-mode, identity, and size validation. This never repairs hostile
/// state; the caller receives no bytes on any failed check.
pub(crate) fn read_tls_state_bytes(directory: &TlsStateDirectory) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(directory, OsStr::new(TLS_STATE_FILE), MAX_TLS_STATE_BYTES)
}

/// Read the renewal schedule file bounded at 8192 bytes.
pub(crate) fn read_tls_renewal_bytes(directory: &TlsStateDirectory) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(
        directory,
        OsStr::new(TLS_RENEWAL_FILE),
        MAX_TLS_RENEWAL_BYTES,
    )
}

/// Read the issuance record file bounded at 16384 bytes.
pub(crate) fn read_tls_issuance_bytes(
    directory: &TlsStateDirectory,
) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(
        directory,
        OsStr::new(TLS_ISSUANCE_FILE),
        MAX_TLS_ISSUANCE_BYTES,
    )
}

/// Load the bounded persistent ACME account key for exactly one certificate
/// environment. The name is fixed by this module, never caller supplied.
pub(crate) fn read_tls_acme_account_bytes(
    directory: &TlsStateDirectory,
    production: bool,
) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(
        directory,
        OsStr::new(acme_account_file_name(production)),
        MAX_TLS_ACME_ACCOUNT_BYTES,
    )
}

fn read_tls_named_bytes(
    directory: &TlsStateDirectory,
    name: &OsStr,
    max_bytes: usize,
) -> io::Result<Option<Vec<u8>>> {
    let directory_stat = fstat(&directory.file).map_err(errno_error)?;
    if !is_exact_directory(&directory_stat, directory.owner, DIRECTORY_MODE) {
        return Err(invalid_entry());
    }
    let before = match fstatat(&directory.file, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(Errno::ENOENT) => return Ok(None),
        Err(error) => return Err(errno_error(error)),
    };
    if !is_exact_regular(&before, directory.owner, FILE_MODE)
        || before.st_size < 0
        || u64::try_from(before.st_size).map_err(|_| invalid_entry())? > max_bytes as u64
    {
        return Err(invalid_entry());
    }
    let fd = openat(&directory.file, name, FILE_OPEN_FLAGS, Mode::empty()).map_err(errno_error)?;
    let mut file = File::from(fd);
    let opened = fstat(&file).map_err(errno_error)?;
    if identity(&before) != identity(&opened)
        || !is_exact_regular(&opened, directory.owner, FILE_MODE)
    {
        return Err(identity_changed());
    }
    let size = usize::try_from(opened.st_size).map_err(|_| invalid_entry())?;
    let mut bytes = vec![0_u8; size];
    file.read_exact(&mut bytes)?;
    let after = fstat(&file).map_err(errno_error)?;
    let named =
        fstatat(&directory.file, name, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(errno_error)?;
    let final_directory = fstat(&directory.file).map_err(errno_error)?;
    if identity(&opened) != identity(&after)
        || identity(&opened) != identity(&named)
        || !is_exact_regular(&after, directory.owner, FILE_MODE)
        || !is_exact_regular(&named, directory.owner, FILE_MODE)
        || !is_exact_directory(&final_directory, directory.owner, DIRECTORY_MODE)
    {
        return Err(identity_changed());
    }
    Ok(Some(bytes))
}

/// Durably replace TLS state under the retained descriptor. A publication with
/// any durability or final-name uncertainty is a failure for activation.
#[allow(dead_code)] // Called by the same-crate certificate lifecycle owner.
pub(crate) fn persist_tls_state_bytes(
    directory: &TlsStateDirectory,
    bytes: &[u8],
) -> io::Result<()> {
    persist_tls_named_bytes(
        directory,
        OsStr::new(TLS_STATE_FILE),
        bytes,
        MAX_TLS_STATE_BYTES,
    )
}

pub(crate) const BYO_DIRECTORY: &str = "byo";
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) const BYO_INGRESS_SOCKET: &str = "ingress.sock";
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) const BYO_CUTOVER_SOCKET: &str = "cutover.sock";
pub(crate) const BYO_ACCOUNTS_DIR: &str = "accounts";
pub(crate) const BYO_CERTS_DIR: &str = "certs";
pub(crate) const BYO_ACCOUNT_KEY_FILE: &str = "account.pk8";
pub(crate) const BYO_ACCOUNT_URI_FILE: &str = "account.uri";

pub(crate) struct ByoDirectory {
    pub(crate) file: File,
    pub(crate) owner: u32,
}

pub(crate) fn open_byo_directory(root: &JournalRoot) -> io::Result<ByoDirectory> {
    let owner = geteuid().as_raw();
    revalidate_root_binding(root)?;
    let endpoint = create_or_open_endpoint_directory(root, owner)?;
    let file =
        create_or_open_owned_child_directory(&endpoint.file, OsStr::new(BYO_DIRECTORY), owner)?;
    revalidate_root_binding(root)?;
    Ok(ByoDirectory { file, owner })
}

pub(crate) fn open_byo_account_directory(
    byo_dir: &ByoDirectory,
    hostname: &str,
) -> io::Result<TlsStateDirectory> {
    let accounts_dir = create_or_open_owned_child_directory(
        &byo_dir.file,
        OsStr::new(BYO_ACCOUNTS_DIR),
        byo_dir.owner,
    )?;
    let host_dir =
        create_or_open_owned_child_directory(&accounts_dir, OsStr::new(hostname), byo_dir.owner)?;
    Ok(TlsStateDirectory {
        file: host_dir,
        owner: byo_dir.owner,
    })
}

pub(crate) fn open_byo_cert_directory(
    byo_dir: &ByoDirectory,
    hostname: &str,
    generation: u64,
) -> io::Result<TlsStateDirectory> {
    let certs_dir = create_or_open_owned_child_directory(
        &byo_dir.file,
        OsStr::new(BYO_CERTS_DIR),
        byo_dir.owner,
    )?;
    let host_dir =
        create_or_open_owned_child_directory(&certs_dir, OsStr::new(hostname), byo_dir.owner)?;
    let gen_str = generation.to_string();
    let gen_dir =
        create_or_open_owned_child_directory(&host_dir, OsStr::new(&gen_str), byo_dir.owner)?;
    Ok(TlsStateDirectory {
        file: gen_dir,
        owner: byo_dir.owner,
    })
}

pub(crate) fn read_byo_account_key(dir: &TlsStateDirectory) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(
        dir,
        OsStr::new(BYO_ACCOUNT_KEY_FILE),
        MAX_TLS_ACME_ACCOUNT_BYTES,
    )
}

pub(crate) fn persist_byo_account_key(dir: &TlsStateDirectory, bytes: &[u8]) -> io::Result<()> {
    persist_tls_named_bytes(
        dir,
        OsStr::new(BYO_ACCOUNT_KEY_FILE),
        bytes,
        MAX_TLS_ACME_ACCOUNT_BYTES,
    )
}

pub(crate) fn read_byo_account_uri(dir: &TlsStateDirectory) -> io::Result<Option<String>> {
    let bytes = read_tls_named_bytes(dir, OsStr::new(BYO_ACCOUNT_URI_FILE), 2048)?;
    match bytes {
        Some(b) => {
            let s = String::from_utf8(b).map_err(|_| invalid_entry())?;
            Ok(Some(s.trim().to_string()))
        }
        None => Ok(None),
    }
}

pub(crate) fn persist_byo_account_uri(dir: &TlsStateDirectory, uri: &str) -> io::Result<()> {
    persist_tls_named_bytes(dir, OsStr::new(BYO_ACCOUNT_URI_FILE), uri.as_bytes(), 2048)
}

pub(crate) fn delete_byo_account_pair(dir: &TlsStateDirectory) -> io::Result<()> {
    let _ = nix::unistd::unlinkat(
        &dir.file,
        OsStr::new(BYO_ACCOUNT_KEY_FILE),
        nix::unistd::UnlinkatFlags::NoRemoveDir,
    );
    let _ = nix::unistd::unlinkat(
        &dir.file,
        OsStr::new(BYO_ACCOUNT_URI_FILE),
        nix::unistd::UnlinkatFlags::NoRemoveDir,
    );
    Ok(())
}

pub(crate) const BYO_RELAY_DIR: &str = "relay";
pub(crate) const BYO_RELAY_CLIENT_KEY_FILE: &str = "client-key";
pub(crate) const BYO_RELAY_KNOWN_HOST_FILE: &str = "known-host";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ExclusiveCreate {
    Created,
    Present(Vec<u8>),
}

pub(crate) fn create_exclusive_or_read(
    dir: &TlsStateDirectory,
    name: &str,
    bytes: &[u8],
) -> io::Result<ExclusiveCreate> {
    match write_bytes_exclusive_bound(&dir.file, OsStr::new(name), bytes, FILE_MODE) {
        Ok(()) => Ok(ExclusiveCreate::Created),
        Err(AtomicWriteError::Io { source, .. })
            if source.kind() == io::ErrorKind::AlreadyExists
                || source.raw_os_error() == Some(nix::libc::EEXIST) =>
        {
            let existing =
                read_tls_named_bytes(dir, OsStr::new(name), 64 * 1024)?.ok_or_else(|| {
                    io::Error::new(io::ErrorKind::NotFound, "file missing on re-read")
                })?;
            Ok(ExclusiveCreate::Present(existing))
        }
        Err(e) => Err(io::Error::other(e)),
    }
}

pub(crate) fn open_byo_relay_directory(byo_dir: &ByoDirectory) -> io::Result<TlsStateDirectory> {
    let relay_dir = create_or_open_owned_child_directory(
        &byo_dir.file,
        OsStr::new(BYO_RELAY_DIR),
        byo_dir.owner,
    )?;
    Ok(TlsStateDirectory {
        file: relay_dir,
        owner: byo_dir.owner,
    })
}

pub(crate) fn read_byo_relay_client_key(dir: &TlsStateDirectory) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(dir, OsStr::new(BYO_RELAY_CLIENT_KEY_FILE), 64 * 1024)
}

pub(crate) fn read_byo_relay_known_host(dir: &TlsStateDirectory) -> io::Result<Option<Vec<u8>>> {
    read_tls_named_bytes(dir, OsStr::new(BYO_RELAY_KNOWN_HOST_FILE), 64 * 1024)
}

pub(crate) fn persist_byo_relay_known_host(
    dir: &TlsStateDirectory,
    bytes: &[u8],
) -> io::Result<()> {
    persist_tls_named_bytes(dir, OsStr::new(BYO_RELAY_KNOWN_HOST_FILE), bytes, 64 * 1024)
}

pub(crate) fn delete_byo_relay_known_host(dir: &TlsStateDirectory) -> io::Result<()> {
    let _ = nix::unistd::unlinkat(
        &dir.file,
        OsStr::new(BYO_RELAY_KNOWN_HOST_FILE),
        nix::unistd::UnlinkatFlags::NoRemoveDir,
    );
    Ok(())
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) use crate::byo_door::ByoSocketBlocker;

#[cfg(not(any(target_os = "ios", target_os = "android")))]
const UNIX_SUN_PATH_LIMIT: usize = if cfg!(target_os = "macos") { 104 } else { 108 };

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn check_socket_path_len(
    path_bytes_len: usize,
    limit: usize,
) -> Result<(), (io::Error, Option<ByoSocketBlocker>)> {
    if path_bytes_len >= limit {
        return Err((
            io::Error::other(format!("socket path must be shorter than {limit} bytes")),
            Some(ByoSocketBlocker::PathTooLong),
        ));
    }
    Ok(())
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) fn socket_path_exceeds_limit(socket_path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    check_socket_path_len(
        socket_path.as_os_str().as_bytes().len(),
        UNIX_SUN_PATH_LIMIT,
    )
    .is_err()
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) fn bind_byo_socket(
    byo_dir: &ByoDirectory,
    socket_name: &str,
    socket_path: &Path,
) -> Result<(std::os::unix::net::UnixListener, u64), (io::Error, Option<ByoSocketBlocker>)> {
    use std::os::unix::ffi::OsStrExt;
    check_socket_path_len(
        socket_path.as_os_str().as_bytes().len(),
        UNIX_SUN_PATH_LIMIT,
    )?;

    let dir_stat = fstat(&byo_dir.file).map_err(|e| (errno_error(e), None))?;
    if !is_exact_directory(&dir_stat, byo_dir.owner, DIRECTORY_MODE) {
        return Err((invalid_entry(), None));
    }

    let name = OsStr::new(socket_name);
    match fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => {
            let file_type = stat.st_mode & 0o170000;
            if file_type == 0o120000 {
                return Err((
                    io::Error::other("symlink blocker"),
                    Some(ByoSocketBlocker::Symlink),
                ));
            }
            if file_type == 0o100000 {
                return Err((
                    io::Error::other("regular file blocker"),
                    Some(ByoSocketBlocker::RegularFile),
                ));
            }
            if file_type == 0o140000 {
                // Test if socket is live
                if std::os::unix::net::UnixStream::connect(socket_path).is_ok() {
                    return Err((
                        io::Error::other("live socket blocker"),
                        Some(ByoSocketBlocker::LiveSocket),
                    ));
                }
                // Second fstatat to check inode stability
                let second = fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW)
                    .map_err(|e| (errno_error(e), None))?;
                if identity(&stat) != identity(&second) {
                    return Err((
                        io::Error::other("inode replaced blocker"),
                        Some(ByoSocketBlocker::InodeReplaced),
                    ));
                }
                nix::unistd::unlinkat(&byo_dir.file, name, nix::unistd::UnlinkatFlags::NoRemoveDir)
                    .map_err(|e| (errno_error(e), None))?;
            } else {
                return Err((invalid_entry(), None));
            }
        }
        Err(Errno::ENOENT) => {}
        Err(e) => return Err((errno_error(e), None)),
    }

    let listener = std::os::unix::net::UnixListener::bind(socket_path).map_err(|e| (e, None))?;

    let post_stat = fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW)
        .map_err(|e| (errno_error(e), None))?;
    // A socket fd's fstat inode is sockfs on Linux, not the bound pathname's
    // inode. Verify the named entry across chmod under the owner-only parent.
    if (post_stat.st_mode & 0o170000) != 0o140000 || post_stat.st_uid != byo_dir.owner {
        return Err((invalid_entry(), Some(ByoSocketBlocker::InodeReplaced)));
    }
    if let Err(error) = nix::sys::stat::fchmodat(
        &byo_dir.file,
        name,
        mode(FILE_MODE),
        nix::sys::stat::FchmodatFlags::NoFollowSymlink,
    ) {
        unlink_byo_socket_if_inode_matches(byo_dir, socket_name, post_stat.st_ino);
        return Err((errno_error(error), None));
    }
    let verified = fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW)
        .map_err(|e| (errno_error(e), None))?;
    if identity(&post_stat) != identity(&verified)
        || (verified.st_mode & 0o170000) != 0o140000
        || permission_bits(&verified) != mode(FILE_MODE)
        || verified.st_uid != byo_dir.owner
    {
        unlink_byo_socket_if_inode_matches(byo_dir, socket_name, post_stat.st_ino);
        return Err((invalid_entry(), Some(ByoSocketBlocker::InodeReplaced)));
    }
    let bound_inode = post_stat.st_ino;
    Ok((listener, bound_inode))
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) fn unlink_byo_socket_if_inode_matches(
    byo_dir: &ByoDirectory,
    socket_name: &str,
    bound_inode: u64,
) {
    let name = OsStr::new(socket_name);
    if let Ok(stat) = fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW)
        && stat.st_ino == bound_inode
    {
        let _ = nix::unistd::unlinkat(&byo_dir.file, name, nix::unistd::UnlinkatFlags::NoRemoveDir);
    }
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) fn reclaim_stale_byo_socket_if_inactive(
    byo_dir: &ByoDirectory,
    socket_name: &str,
    socket_path: &Path,
) -> Result<(), Option<ByoSocketBlocker>> {
    use std::os::unix::ffi::OsStrExt;
    check_socket_path_len(
        socket_path.as_os_str().as_bytes().len(),
        UNIX_SUN_PATH_LIMIT,
    )
    .map_err(|(_, blocker)| blocker)?;

    let dir_stat = fstat(&byo_dir.file).map_err(|_| None)?;
    if !is_exact_directory(&dir_stat, byo_dir.owner, DIRECTORY_MODE) {
        return Err(None);
    }

    let name = OsStr::new(socket_name);
    match fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => {
            let file_type = stat.st_mode & 0o170000;
            if file_type == 0o120000 {
                return Err(Some(ByoSocketBlocker::Symlink));
            }
            if file_type == 0o100000 {
                return Err(Some(ByoSocketBlocker::RegularFile));
            }
            if file_type == 0o140000 {
                // Test if socket is live
                if std::os::unix::net::UnixStream::connect(socket_path).is_ok() {
                    return Err(Some(ByoSocketBlocker::LiveSocket));
                }
                // Second fstatat to check inode stability
                let second =
                    fstatat(&byo_dir.file, name, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(|_| None)?;
                if identity(&stat) != identity(&second) {
                    return Err(Some(ByoSocketBlocker::InodeReplaced));
                }
                nix::unistd::unlinkat(&byo_dir.file, name, nix::unistd::UnlinkatFlags::NoRemoveDir)
                    .map_err(|_| None)?;
                Ok(())
            } else {
                Err(None)
            }
        }
        Err(Errno::ENOENT) => Ok(()),
        Err(_) => Err(None),
    }
}

/// Persist one ACME account key under its fixed environment-specific name.
/// Both the account and certificate state remain descriptor-bound and
/// owner-only; callers cannot select a path.
pub(crate) fn persist_tls_acme_account_bytes(
    directory: &TlsStateDirectory,
    production: bool,
    bytes: &[u8],
) -> io::Result<()> {
    persist_tls_named_bytes(
        directory,
        OsStr::new(acme_account_file_name(production)),
        bytes,
        MAX_TLS_ACME_ACCOUNT_BYTES,
    )
}

/// Persist the renewal schedule file bounded at 8192 bytes.
pub(crate) fn persist_tls_renewal_bytes(
    directory: &TlsStateDirectory,
    bytes: &[u8],
) -> io::Result<()> {
    persist_tls_named_bytes(
        directory,
        OsStr::new(TLS_RENEWAL_FILE),
        bytes,
        MAX_TLS_RENEWAL_BYTES,
    )
}

/// Persist the issuance record file bounded at 16384 bytes.
pub(crate) fn persist_tls_issuance_bytes(
    directory: &TlsStateDirectory,
    bytes: &[u8],
) -> io::Result<()> {
    persist_tls_named_bytes(
        directory,
        OsStr::new(TLS_ISSUANCE_FILE),
        bytes,
        MAX_TLS_ISSUANCE_BYTES,
    )
}

/// Delete the issuance record file if present.
pub(crate) fn delete_tls_issuance_file(directory: &TlsStateDirectory) -> io::Result<()> {
    match nix::unistd::unlinkat(
        &directory.file,
        OsStr::new(TLS_ISSUANCE_FILE),
        nix::unistd::UnlinkatFlags::NoRemoveDir,
    ) {
        Ok(()) | Err(Errno::ENOENT) => Ok(()),
        Err(e) => Err(errno_error(e)),
    }
}

fn persist_tls_named_bytes(
    directory: &TlsStateDirectory,
    name: &OsStr,
    bytes: &[u8],
    max_bytes: usize,
) -> io::Result<()> {
    if bytes.len() > max_bytes {
        return Err(invalid_entry());
    }
    let directory_stat = fstat(&directory.file).map_err(errno_error)?;
    if !is_exact_directory(&directory_stat, directory.owner, DIRECTORY_MODE) {
        return Err(invalid_entry());
    }
    match atomic_replace_bound(&directory.file, name, bytes, FILE_MODE) {
        Ok(BoundAtomicOutcome::Published { .. }) => Ok(()),
        Ok(_) => Err(io::Error::other(
            "TLS state publication was not durable and certain",
        )),
        Err(_) => Err(io::Error::other("TLS state publication failed")),
    }
}

const fn acme_account_file_name(production: bool) -> &'static str {
    if production {
        TLS_PRODUCTION_ACCOUNT_FILE
    } else {
        TLS_STAGING_ACCOUNT_FILE
    }
}

fn create_or_open_owned_child_directory(
    parent: &impl AsFd,
    name: &OsStr,
    owner: u32,
) -> io::Result<File> {
    let mut created = false;
    let before = match fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(Errno::ENOENT) => {
            match mkdirat(parent, name, mode(DIRECTORY_MODE)) {
                Ok(()) => created = true,
                Err(Errno::EEXIST) => {}
                Err(error) => return Err(errno_error(error)),
            }
            fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(errno_error)?
        }
        Err(error) => return Err(errno_error(error)),
    };
    if !is_directory(&before) || before.st_uid != owner {
        return Err(invalid_entry());
    }
    let fd = openat(parent, name, DIRECTORY_OPEN_FLAGS, Mode::empty()).map_err(errno_error)?;
    let file = File::from(fd);
    let after = fstat(&file).map_err(errno_error)?;
    if identity(&before) != identity(&after) || !is_directory(&after) || after.st_uid != owner {
        return Err(identity_changed());
    }
    if created {
        fchmod(&file, mode(DIRECTORY_MODE)).map_err(errno_error)?;
    }
    let final_stat = fstat(&file).map_err(errno_error)?;
    if !is_exact_directory(&final_stat, owner, DIRECTORY_MODE) {
        return Err(invalid_entry());
    }
    fsync(parent).map_err(errno_error)?;
    Ok(file)
}

fn create_or_open_endpoint_directory(
    root: &JournalRoot,
    owner: u32,
) -> io::Result<EndpointDirectory> {
    open_endpoint_folder(root, owner, ENDPOINT_DIRECTORY)
}

fn open_endpoint_folder(
    root: &JournalRoot,
    owner: u32,
    directory: &str,
) -> io::Result<EndpointDirectory> {
    let name = OsStr::new(directory);
    let mut created = false;
    let before = match probe(root, name, OwnerBootstrapPrimitive::DirectoryNoFollowProbe)? {
        Some(stat) => stat,
        None => {
            checkpoint(OwnerBootstrapPrimitive::DirectoryCreate)?;
            match mkdirat(root, name, mode(DIRECTORY_MODE)) {
                Ok(()) => created = true,
                Err(Errno::EEXIST) => {}
                Err(error) => return Err(errno_error(error)),
            }
            probe(root, name, OwnerBootstrapPrimitive::DirectoryNoFollowProbe)?
                .ok_or_else(identity_changed)?
        }
    };
    if !is_directory(&before) || before.st_uid != owner {
        return Err(invalid_entry());
    }

    checkpoint(OwnerBootstrapPrimitive::DirectoryOpen)?;
    let fd = openat(root, name, DIRECTORY_OPEN_FLAGS, Mode::empty()).map_err(errno_error)?;
    let file = File::from(fd);
    checkpoint(OwnerBootstrapPrimitive::DirectoryFstat)?;
    let after = fstat(&file).map_err(errno_error)?;
    if identity(&before) != identity(&after) || !is_directory(&after) || after.st_uid != owner {
        return Err(identity_changed());
    }

    // The door state files share this directory and are written first on most
    // journals, so it usually already exists at the process umask. It is this
    // owner's own directory, opened without following links, so narrow it to
    // the owner alone rather than refusing; every entry the bootstrap reads is
    // still checked for this owner and its exact mode.
    if created || !is_exact_directory(&after, owner, DIRECTORY_MODE) {
        checkpoint(OwnerBootstrapPrimitive::DirectoryFchmod)?;
        fchmod(&file, mode(DIRECTORY_MODE)).map_err(errno_error)?;
        checkpoint(OwnerBootstrapPrimitive::DirectoryFstat)?;
        let restat = fstat(&file).map_err(errno_error)?;
        if identity(&after) != identity(&restat)
            || !is_exact_directory(&restat, owner, DIRECTORY_MODE)
        {
            return Err(identity_changed());
        }
    }

    checkpoint(OwnerBootstrapPrimitive::RootRevalidateAndFsync)?;
    revalidate_root_binding(root)?;
    fsync(root).map_err(errno_error)?;

    Ok(EndpointDirectory { file })
}

fn create_or_open_lock(parent: &File, owner: u32) -> io::Result<File> {
    let name = OsStr::new(CREATE_LOCK);
    for _ in 0..2 {
        let before = probe(parent, name, OwnerBootstrapPrimitive::LockNoFollowProbe)?;
        if let Some(before) = before {
            if !is_exact_regular(&before, owner, FILE_MODE) {
                return Err(invalid_entry());
            }
            checkpoint(OwnerBootstrapPrimitive::LockOpen)?;
            let fd = openat(parent, name, LOCK_OPEN_FLAGS, Mode::empty()).map_err(errno_error)?;
            let file = File::from(fd);
            checkpoint(OwnerBootstrapPrimitive::LockFstat)?;
            let after = fstat(&file).map_err(errno_error)?;
            if identity(&before) != identity(&after) || !is_exact_regular(&after, owner, FILE_MODE)
            {
                return Err(identity_changed());
            }
            return Ok(file);
        }

        checkpoint(OwnerBootstrapPrimitive::LockCreate)?;
        let created = openat(
            parent,
            name,
            LOCK_OPEN_FLAGS | OFlag::O_CREAT | OFlag::O_EXCL,
            mode(FILE_MODE),
        );
        let fd = match created {
            Ok(fd) => fd,
            Err(Errno::EEXIST) => continue,
            Err(error) => return Err(errno_error(error)),
        };
        let file = File::from(fd);
        let named = probe(parent, name, OwnerBootstrapPrimitive::LockNoFollowProbe)?
            .ok_or_else(identity_changed)?;
        checkpoint(OwnerBootstrapPrimitive::LockFstat)?;
        let opened = fstat(&file).map_err(errno_error)?;
        if identity(&named) != identity(&opened) || !is_regular(&opened) || opened.st_uid != owner {
            return Err(identity_changed());
        }
        checkpoint(OwnerBootstrapPrimitive::LockFchmod)?;
        fchmod(&file, mode(FILE_MODE)).map_err(errno_error)?;
        checkpoint(OwnerBootstrapPrimitive::LockFstat)?;
        let restat = fstat(&file).map_err(errno_error)?;
        if identity(&opened) != identity(&restat) || !is_exact_regular(&restat, owner, FILE_MODE) {
            return Err(identity_changed());
        }
        return Ok(file);
    }
    Err(identity_changed())
}

fn load_or_generate_key(parent: &File, owner: u32) -> io::Result<LoadedKey> {
    match load_existing_key(parent, owner)? {
        Some(loaded) => Ok(loaded),
        None => generate_and_publish_key(parent, owner),
    }
}

fn generate_and_publish_key(parent: &File, owner: u32) -> io::Result<LoadedKey> {
    checkpoint(OwnerBootstrapPrimitive::KeyGenerate)?;
    let pkcs8 =
        Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).map_err(|_| invalid_entry())?;
    checkpoint(OwnerBootstrapPrimitive::KeyPublish)?;
    match write_bytes_exclusive_bound(parent, OsStr::new(POP_KEY), pkcs8.as_ref(), FILE_MODE) {
        Ok(()) => load_existing_key(parent, owner)?.ok_or_else(identity_changed),
        Err(AtomicWriteError::Io { source, .. })
            if source.kind() == io::ErrorKind::AlreadyExists
                || source.raw_os_error() == Some(nix::libc::EEXIST) =>
        {
            Err(identity_changed())
        }
        Err(_) => Err(invalid_entry()),
    }
}

fn load_existing_key(parent: &File, owner: u32) -> io::Result<Option<LoadedKey>> {
    let name = OsStr::new(POP_KEY);
    let before = match probe(parent, name, OwnerBootstrapPrimitive::KeyPrecheckStat)? {
        Some(stat) => stat,
        None => return Ok(None),
    };
    validate_key_stat(&before, owner)?;

    checkpoint(OwnerBootstrapPrimitive::KeyOpen)?;
    let fd = openat(parent, name, FILE_OPEN_FLAGS, Mode::empty()).map_err(errno_error)?;
    let mut file = File::from(fd);
    checkpoint(OwnerBootstrapPrimitive::KeyFstat)?;
    let opened = fstat(&file).map_err(errno_error)?;
    if identity(&before) != identity(&opened) || !same_key_metadata(&before, &opened, owner) {
        return Err(identity_changed());
    }

    checkpoint(OwnerBootstrapPrimitive::KeyRead)?;
    let bytes = read_pkcs8_bounded(&mut file)?;
    checkpoint(OwnerBootstrapPrimitive::KeyFinalRestat)?;
    let restat = fstat(&file).map_err(errno_error)?;
    if !same_key_metadata(&opened, &restat, owner) {
        return Err(identity_changed());
    }
    checkpoint(OwnerBootstrapPrimitive::KeyDecode)?;
    Ed25519KeyPair::from_pkcs8(&bytes).map_err(|_| invalid_entry())?;
    Ok(Some(LoadedKey {
        identity: identity(&restat),
        bytes,
    }))
}

fn finalize_key(
    root: &JournalRoot,
    parent: &File,
    lock: &File,
    owner: u32,
    expected: FileIdentity,
    expected_bytes: &[u8],
) -> io::Result<Ed25519KeyPair> {
    checkpoint(OwnerBootstrapPrimitive::FinalKeyOpen)?;
    let fd =
        openat(parent, OsStr::new(POP_KEY), FILE_OPEN_FLAGS, Mode::empty()).map_err(errno_error)?;
    let mut file = File::from(fd);
    checkpoint(OwnerBootstrapPrimitive::FinalKeyRestat)?;
    let stat = fstat(&file).map_err(errno_error)?;
    if identity(&stat) != expected || !is_exact_regular(&stat, owner, FILE_MODE) {
        return Err(identity_changed());
    }
    if key_size(&stat)? > MAX_POP_PKCS8_DER_BYTES {
        return Err(invalid_entry());
    }
    validate_named_regular_binding(
        parent,
        OsStr::new(POP_KEY),
        &file,
        owner,
        OwnerBootstrapPrimitive::FinalKeyInitialNameBinding,
    )?;
    checkpoint(OwnerBootstrapPrimitive::FinalKeyContentCompare)?;
    let bytes = read_pkcs8_bounded(&mut file)?;
    if bytes != expected_bytes {
        return Err(identity_changed());
    }
    Ed25519KeyPair::from_pkcs8(&bytes).map_err(|_| invalid_entry())?;
    checkpoint(OwnerBootstrapPrimitive::FinalKeyFsync)?;
    fsync(&file).map_err(errno_error)?;
    checkpoint(OwnerBootstrapPrimitive::FinalDirectoryFsync)?;
    fsync(parent).map_err(errno_error)?;

    validate_named_regular_binding(
        parent,
        OsStr::new(CREATE_LOCK),
        lock,
        owner,
        OwnerBootstrapPrimitive::FinalLockBinding,
    )?;
    checkpoint(OwnerBootstrapPrimitive::FinalDirectoryRestat)?;
    let directory_stat = fstat(parent).map_err(errno_error)?;
    if !is_exact_directory(&directory_stat, owner, DIRECTORY_MODE) {
        return Err(identity_changed());
    }
    checkpoint(OwnerBootstrapPrimitive::FinalKeyAuthorityRestat)?;
    let final_stat = fstat(&file).map_err(errno_error)?;
    if identity(&final_stat) != expected
        || !is_exact_regular(&final_stat, owner, FILE_MODE)
        || key_size(&final_stat)? > MAX_POP_PKCS8_DER_BYTES
    {
        return Err(identity_changed());
    }
    validate_named_regular_binding(
        parent,
        OsStr::new(POP_KEY),
        &file,
        owner,
        OwnerBootstrapPrimitive::FinalKeyNameBinding,
    )?;
    checkpoint(OwnerBootstrapPrimitive::FinalRootRevalidate)?;
    revalidate_root_binding(root)?;
    validate_named_directory_binding(
        root,
        OsStr::new(ENDPOINT_DIRECTORY),
        parent,
        owner,
        OwnerBootstrapPrimitive::DirectoryBindingCheckBeforeSuccess,
    )?;

    checkpoint(OwnerBootstrapPrimitive::FinalKeySeek)?;
    file.seek(SeekFrom::Start(0))?;
    checkpoint(OwnerBootstrapPrimitive::FinalKeyRead)?;
    let bytes = read_pkcs8_bounded(&mut file)?;
    if bytes != expected_bytes {
        return Err(identity_changed());
    }
    checkpoint(OwnerBootstrapPrimitive::FinalKeyDecode)?;
    Ed25519KeyPair::from_pkcs8(&bytes).map_err(|_| invalid_entry())
}

fn validate_named_regular_binding(
    parent: &impl AsFd,
    name: &OsStr,
    retained: &File,
    owner: u32,
    primitive: OwnerBootstrapPrimitive,
) -> io::Result<()> {
    let named = probe(parent, name, primitive)?.ok_or_else(identity_changed)?;
    let retained = fstat(retained).map_err(errno_error)?;
    if identity(&named) != identity(&retained)
        || !is_exact_regular(&named, owner, FILE_MODE)
        || !is_exact_regular(&retained, owner, FILE_MODE)
    {
        return Err(identity_changed());
    }
    Ok(())
}

fn validate_named_directory_binding(
    parent: &impl AsFd,
    name: &OsStr,
    retained: &File,
    owner: u32,
    primitive: OwnerBootstrapPrimitive,
) -> io::Result<()> {
    let named = probe(parent, name, primitive)?.ok_or_else(identity_changed)?;
    let retained = fstat(retained).map_err(errno_error)?;
    if identity(&named) != identity(&retained)
        || !is_exact_directory(&named, owner, DIRECTORY_MODE)
        || !is_exact_directory(&retained, owner, DIRECTORY_MODE)
    {
        return Err(identity_changed());
    }
    Ok(())
}

fn ensure_named_handle_binding(
    parent: &impl AsFd,
    name: &OsStr,
    retained: &File,
    primitive: OwnerBootstrapPrimitive,
) -> io::Result<()> {
    let named = probe(parent, name, primitive)?.ok_or_else(identity_changed)?;
    let retained = fstat(retained).map_err(errno_error)?;
    if identity(&named) != identity(&retained) {
        return Err(identity_changed());
    }
    Ok(())
}

fn revalidate_root_binding(root: &JournalRoot) -> io::Result<()> {
    root.revalidate().map_err(io::Error::other)?;
    let named = fstatat(
        AT_FDCWD,
        root.canonical_path(),
        AtFlags::AT_SYMLINK_NOFOLLOW,
    )
    .map_err(errno_error)?;
    let retained = fstat(root).map_err(errno_error)?;
    if !is_directory(&named) || identity(&named) != identity(&retained) {
        return Err(identity_changed());
    }
    Ok(())
}

fn probe(
    parent: &impl AsFd,
    name: &OsStr,
    primitive: OwnerBootstrapPrimitive,
) -> io::Result<Option<FileStat>> {
    checkpoint(primitive)?;
    match fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => Ok(Some(stat)),
        Err(Errno::ENOENT) => Ok(None),
        Err(error) => Err(errno_error(error)),
    }
}

fn read_pkcs8_bounded(file: &mut File) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(POP_PKCS8_READ_LIMIT).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_err(|_| invalid_entry())? > MAX_POP_PKCS8_DER_BYTES {
        return Err(invalid_entry());
    }
    Ok(bytes)
}

fn validate_key_stat(stat: &FileStat, owner: u32) -> io::Result<()> {
    if !is_exact_regular(stat, owner, FILE_MODE) || key_size(stat)? > MAX_POP_PKCS8_DER_BYTES {
        return Err(invalid_entry());
    }
    Ok(())
}

pub(crate) fn same_key_metadata(left: &FileStat, right: &FileStat, owner: u32) -> bool {
    identity(left) == identity(right)
        && is_exact_regular(left, owner, FILE_MODE)
        && is_exact_regular(right, owner, FILE_MODE)
        && key_size(left).ok() == key_size(right).ok()
        && key_size(right).is_ok_and(|size| size <= MAX_POP_PKCS8_DER_BYTES)
}

fn key_size(stat: &FileStat) -> io::Result<u64> {
    u64::try_from(stat.st_size).map_err(|_| invalid_entry())
}

#[allow(clippy::unnecessary_cast)]
pub(crate) fn identity(stat: &FileStat) -> FileIdentity {
    FileIdentity {
        device: stat.st_dev as u64,
        inode: stat.st_ino as u64,
    }
}

pub(crate) fn is_directory(stat: &FileStat) -> bool {
    SFlag::from_bits_truncate(stat.st_mode) & SFlag::S_IFMT == SFlag::S_IFDIR
}

pub(crate) fn is_regular(stat: &FileStat) -> bool {
    SFlag::from_bits_truncate(stat.st_mode) & SFlag::S_IFMT == SFlag::S_IFREG
}

pub(crate) fn is_exact_directory(stat: &FileStat, owner: u32, required_mode: u32) -> bool {
    is_directory(stat) && stat.st_uid == owner && permission_bits(stat) == mode(required_mode)
}

pub(crate) fn is_exact_regular(stat: &FileStat, owner: u32, required_mode: u32) -> bool {
    is_regular(stat) && stat.st_uid == owner && permission_bits(stat) == mode(required_mode)
}

fn permission_bits(stat: &FileStat) -> Mode {
    Mode::from_bits_truncate(stat.st_mode) & mode(0o777)
}

fn mode(bits: u32) -> Mode {
    Mode::from_bits_truncate(bits as nix::libc::mode_t)
}

fn errno_error(error: Errno) -> io::Error {
    io::Error::from_raw_os_error(error as i32)
}

fn invalid_entry() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid endpoint entry")
}

fn identity_changed() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "endpoint entry changed")
}

#[cfg(all(unix, not(any(test, feature = "test-hooks"))))]
fn checkpoint(_primitive: OwnerBootstrapPrimitive) -> io::Result<()> {
    Ok(())
}

#[cfg(all(unix, not(any(test, feature = "test-hooks"))))]
#[derive(Clone, Copy)]
enum OwnerBootstrapPrimitive {
    CommittedIdentityLoad,
    RootRevalidateBeforeEndpoint,
    EffectiveUid,
    DirectoryNoFollowProbe,
    DirectoryCreate,
    DirectoryOpen,
    DirectoryFchmod,
    DirectoryFstat,
    RootRevalidateAndFsync,
    DirectoryBindingCheckBeforeLock,
    LockNoFollowProbe,
    LockCreate,
    LockOpen,
    LockFchmod,
    LockFstat,
    LockAcquire,
    LockBindingAfterAcquire,
    KeyPrecheckStat,
    KeyOpen,
    KeyFstat,
    KeyRead,
    KeyFinalRestat,
    KeyDecode,
    KeyGenerate,
    KeyPublish,
    FinalKeyOpen,
    FinalKeyRestat,
    FinalKeyInitialNameBinding,
    FinalKeyContentCompare,
    FinalKeyFsync,
    FinalDirectoryFsync,
    FinalLockBinding,
    FinalDirectoryRestat,
    FinalKeyAuthorityRestat,
    FinalKeyNameBinding,
    FinalRootRevalidate,
    DirectoryBindingCheckBeforeSuccess,
    FinalKeySeek,
    FinalKeyRead,
    FinalKeyDecode,
}

#[cfg(all(test, not(any(target_os = "ios", target_os = "android"))))]
mod sun_path_tests {
    use super::*;

    #[test]
    fn check_socket_path_len_enforces_macos_and_linux_boundaries() {
        // macOS sockaddr_un.sun_path is 104 bytes including trailing NUL (max 103 path bytes).
        assert!(check_socket_path_len(103, 104).is_ok());
        assert!(matches!(
            check_socket_path_len(104, 104),
            Err((_, Some(ByoSocketBlocker::PathTooLong)))
        ));
        assert!(matches!(
            check_socket_path_len(107, 104),
            Err((_, Some(ByoSocketBlocker::PathTooLong)))
        ));
        assert!(matches!(
            check_socket_path_len(108, 104),
            Err((_, Some(ByoSocketBlocker::PathTooLong)))
        ));

        // Linux sockaddr_un.sun_path is 108 bytes including trailing NUL (max 107 path bytes).
        assert!(check_socket_path_len(103, 108).is_ok());
        assert!(check_socket_path_len(104, 108).is_ok());
        assert!(check_socket_path_len(107, 108).is_ok());
        assert!(matches!(
            check_socket_path_len(108, 108),
            Err((_, Some(ByoSocketBlocker::PathTooLong)))
        ));
    }

    #[test]
    fn unix_sun_path_limit_matches_platform_sockaddr_un() {
        #[cfg(target_os = "macos")]
        assert_eq!(UNIX_SUN_PATH_LIMIT, 104);
        #[cfg(target_os = "linux")]
        assert_eq!(UNIX_SUN_PATH_LIMIT, 108);

        let sun_path_bytes = std::mem::size_of::<nix::libc::sockaddr_un>()
            - std::mem::offset_of!(nix::libc::sockaddr_un, sun_path);
        assert_eq!(UNIX_SUN_PATH_LIMIT, sun_path_bytes);
    }
}
