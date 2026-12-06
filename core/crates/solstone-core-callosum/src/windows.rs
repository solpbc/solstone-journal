// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Windows-only Callosum endpoint derivation and authentication support.

use std::io;
use std::path::{Path, PathBuf};

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

pub(crate) const PIPE_SECRET_FILE: &str = "callosum.pipe-secret";
pub(crate) const PIPE_MAGIC: [u8; 4] = *b"SCNP";
pub(crate) const PIPE_VERSION: u8 = 1;
pub(crate) const PIPE_CHALLENGE_LEN: usize = 32;
pub(crate) const PIPE_HANDSHAKE_LEN: usize = 4 + 1 + PIPE_CHALLENGE_LEN;
const PIPE_NAME_PREFIX: &str = r"\\.\pipe\solstone-callosum-v1-";
const DERIVATION_DOMAIN: &[u8] = b"solstone-callosum-windows-pipe-name-v1\0";
const AUTH_DOMAIN: &[u8] = b"solstone-callosum-windows-client-proof-v1\0";

/// Keeps the Windows namespace input explicit and unit-testable without importing installation
/// identity.
pub(crate) trait WindowsPipeNamespace {
    fn namespace_bytes(&self) -> &[u8];
}

#[cfg(test)]
pub(crate) struct FixedWindowsPipeNamespace;

#[cfg(test)]
impl WindowsPipeNamespace for FixedWindowsPipeNamespace {
    fn namespace_bytes(&self) -> &[u8] {
        b"solstone-callosum-windows-placeholder-v1"
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) struct LiveWindowsPipeNamespace(pub(crate) Vec<u8>);

#[cfg_attr(not(windows), allow(dead_code))]
impl WindowsPipeNamespace for LiveWindowsPipeNamespace {
    fn namespace_bytes(&self) -> &[u8] {
        &self.0
    }
}

// Native transport fixtures substitute only namespace lookup. The registry is keyed by the
// exact disposable socket path, works across async and ordinary threads, and is absent from
// production builds without test-fixtures. Pipe naming, DACLs, authentication and I/O remain real.
#[cfg(all(windows, feature = "test-fixtures"))]
pub(crate) mod namespace_fixture {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};

    fn fixtures() -> &'static Mutex<HashMap<PathBuf, Vec<u8>>> {
        static FIXTURES: OnceLock<Mutex<HashMap<PathBuf, Vec<u8>>>> = OnceLock::new();
        FIXTURES.get_or_init(|| Mutex::new(HashMap::new()))
    }

    pub(crate) struct Guard(PathBuf);

    impl Guard {
        pub(crate) fn register(socket: &Path) -> Self {
            let mut fixtures = fixtures().lock().unwrap();
            if fixtures.contains_key(socket) {
                drop(fixtures);
                panic!("duplicate pipe namespace fixture");
            }
            fixtures.insert(socket.to_owned(), b"native-callosum-fixture-v1".to_vec());
            Self(socket.to_owned())
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            fixtures().lock().unwrap().remove(&self.0);
        }
    }

    pub(super) fn lookup(socket: &Path) -> Option<super::LiveWindowsPipeNamespace> {
        fixtures()
            .lock()
            .unwrap()
            .get(socket)
            .cloned()
            .map(super::LiveWindowsPipeNamespace)
    }
}

#[cfg(any(windows, test))]
fn inherited_guard(
    mut lookup: impl FnMut(&str) -> Option<std::ffi::OsString>,
) -> io::Result<Option<solstone_core_installation_identity::GuardFields>> {
    let mut environment = std::collections::BTreeMap::new();
    for name in [
        "SOLSTONE_INSTALLATION_NAMESPACE",
        "SOLSTONE_INSTALLATION_ID",
        "SOLSTONE_INSTALLATION_GENERATION",
        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
    ] {
        if let Some(value) = lookup(name) {
            let value = value.into_string().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "non-Unicode installation guard",
                )
            })?;
            environment.insert(name.to_owned(), value);
        }
    }
    solstone_core_installation_identity::parse_service_guard_environment(&environment).map_err(
        |error| {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("installation guard: {error:?}"),
            )
        },
    )
}

#[cfg(any(windows, test))]
fn validate_inherited_guard(
    inherited: Option<&solstone_core_installation_identity::GuardFields>,
    expected: &solstone_core_installation_identity::GuardFields,
) -> io::Result<()> {
    if inherited.is_some_and(|guard| guard != expected) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "installation guard does not match the loaded binding",
        ));
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn resolve_pipe_namespace(socket_path: &Path) -> io::Result<LiveWindowsPipeNamespace> {
    #[cfg(feature = "test-fixtures")]
    if let Some(namespace) = namespace_fixture::lookup(socket_path) {
        return Ok(namespace);
    }
    let guard_fields = inherited_guard(|name| std::env::var_os(name))?;

    let owner = solstone_core_installation_identity::owner_base()
        .map_err(|error| io::Error::other(format!("owner base: {error}")))?;
    let exe = std::env::current_exe()
        .map_err(|error| io::Error::other(format!("current exe: {error}")))?;
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let root = solstone_core_journal::resolve_identity_root_from_executable_dir(exe_dir)
        .ok_or_else(|| io::Error::other("could not resolve identity root".to_owned()))?;
    let root_token = solstone_core_installation_identity::root_token_from_path(&root)
        .map_err(|error| io::Error::other(format!("root token: {error}")))?;
    let binding =
        solstone_core_installation_identity::load_installation_binding(&owner, &root_token)
            .map_err(|error| io::Error::other(format!("installation binding: {error}")))?;

    validate_inherited_guard(
        guard_fields.as_ref(),
        &solstone_core_installation_identity::GuardFields::from_binding(&binding),
    )?;
    let journal_dir = socket_path
        .parent()
        .and_then(Path::parent)
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Callosum socket has no journal root",
            )
        })?;
    // The same journal may be reached through a link or junction; it still
    // has to be the folder the binding saved.
    let same_journal = solstone_core_installation_identity::journal_path_matches_token(
        journal_dir,
        &binding.journal_token,
    )
    .map_err(|error| {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("Callosum journal: {error}"),
        )
    })?;
    if !same_journal {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Callosum journal does not match the loaded installation binding",
        ));
    }

    Ok(LiveWindowsPipeNamespace(
        binding.id.as_hex().as_bytes().to_vec(),
    ))
}

pub(crate) fn secret_path(socket_path: &Path) -> io::Result<PathBuf> {
    let parent = socket_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Callosum socket path has no parent",
            )
        })?;
    Ok(parent.join(PIPE_SECRET_FILE))
}

pub(crate) fn pipe_name_from_utf16(
    canonical_path: &[u16],
    namespace: &impl WindowsPipeNamespace,
) -> io::Result<String> {
    if canonical_path.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Callosum socket path cannot be empty",
        ));
    }
    let mut input = Vec::with_capacity(
        DERIVATION_DOMAIN.len()
            + 16
            + canonical_path.len().saturating_mul(2)
            + namespace.namespace_bytes().len(),
    );
    input.extend_from_slice(DERIVATION_DOMAIN);
    input.extend_from_slice(&(canonical_path.len() as u64).to_le_bytes());
    for unit in canonical_path {
        input.extend_from_slice(&unit.to_le_bytes());
    }
    input.extend_from_slice(&(namespace.namespace_bytes().len() as u64).to_le_bytes());
    input.extend_from_slice(namespace.namespace_bytes());
    let digest = Sha256::digest(input);
    let pipe_name = format!("{PIPE_NAME_PREFIX}{digest:x}");
    if pipe_name.len() > 256 || !pipe_name.is_ascii() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "derived Callosum pipe name is invalid",
        ));
    }
    Ok(pipe_name)
}

// The wire server is its only caller outside tests.
#[cfg(any(test, windows))]
pub(crate) fn server_greeting(challenge: [u8; PIPE_CHALLENGE_LEN]) -> [u8; PIPE_HANDSHAKE_LEN] {
    let mut greeting = [0_u8; PIPE_HANDSHAKE_LEN];
    greeting[..4].copy_from_slice(&PIPE_MAGIC);
    greeting[4] = PIPE_VERSION;
    greeting[5..].copy_from_slice(&challenge);
    greeting
}

pub(crate) fn client_proof(
    secret: &[u8; PIPE_CHALLENGE_LEN],
    greeting: &[u8; PIPE_HANDSHAKE_LEN],
) -> io::Result<[u8; PIPE_HANDSHAKE_LEN]> {
    if greeting[..4] != PIPE_MAGIC || greeting[4] != PIPE_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid Callosum handshake",
        ));
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(secret)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid Callosum secret"))?;
    mac.update(AUTH_DOMAIN);
    mac.update(greeting);
    let mut proof = [0_u8; PIPE_HANDSHAKE_LEN];
    proof[..4].copy_from_slice(&PIPE_MAGIC);
    proof[4] = PIPE_VERSION;
    proof[5..].copy_from_slice(&mac.finalize().into_bytes());
    Ok(proof)
}

// The wire server is its only caller outside tests.
#[cfg(any(test, windows))]
pub(crate) fn verify_client_proof(
    secret: &[u8; PIPE_CHALLENGE_LEN],
    greeting: &[u8; PIPE_HANDSHAKE_LEN],
    proof: &[u8; PIPE_HANDSHAKE_LEN],
) -> bool {
    if proof[..4] != PIPE_MAGIC || proof[4] != PIPE_VERSION {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
        return false;
    };
    mac.update(AUTH_DOMAIN);
    mac.update(greeting);
    mac.verify_slice(&proof[5..]).is_ok()
}

#[cfg(windows)]
pub(crate) fn pipe_name(socket_path: &Path) -> io::Result<String> {
    use std::os::windows::ffi::OsStrExt;

    let parent = socket_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Callosum socket path has no parent",
            )
        })?;
    let filename = socket_path
        .file_name()
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Callosum socket path has no filename",
            )
        })?;
    let canonical_parent = std::fs::canonicalize(parent)?;
    let canonical_path = canonical_parent.join(filename);
    let units: Vec<u16> = canonical_path.as_os_str().encode_wide().collect();
    let namespace = resolve_pipe_namespace(socket_path)?;
    pipe_name_from_utf16(&units, &namespace)
}

#[cfg(any(windows, test))]
pub(crate) fn read_secret_at(path: &Path) -> io::Result<[u8; PIPE_CHALLENGE_LEN]> {
    let bytes = std::fs::read(path)?;
    bytes.try_into().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Callosum pipe secret has invalid length",
        )
    })
}

#[cfg(windows)]
pub(crate) fn read_secret(socket_path: &Path) -> io::Result<[u8; PIPE_CHALLENGE_LEN]> {
    read_secret_at(&secret_path(socket_path)?)
}

#[cfg(any(windows, test))]
pub(crate) fn create_or_read_secret_at(path: &Path) -> io::Result<[u8; PIPE_CHALLENGE_LEN]> {
    use std::fs::OpenOptions;
    use std::io::Write;

    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Callosum pipe secret path has no parent",
            )
        })?;
    let mut secret = [0_u8; PIPE_CHALLENGE_LEN];
    getrandom::fill(&mut secret).map_err(|error| io::Error::other(error.to_string()))?;

    let (tmp_path, mut tmp_file) = {
        let mut created = None;
        for _ in 0..8 {
            let mut suffix = [0_u8; 8];
            getrandom::fill(&mut suffix).map_err(|error| io::Error::other(error.to_string()))?;
            let hex: String = suffix.iter().map(|byte| format!("{byte:02x}")).collect();
            let candidate = parent.join(format!(
                "{PIPE_SECRET_FILE}.{}.{hex}.tmp",
                std::process::id()
            ));
            match OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&candidate)
            {
                Ok(file) => {
                    created = Some((candidate, file));
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        created.ok_or_else(|| io::Error::other("could not allocate temporary pipe secret file"))?
    };

    // Publish only after all 32 bytes are written and flushed so a concurrent
    // creator never observes a zero-byte file on AlreadyExists.
    // Intentional: the ordinary inherited file descriptor protects this secret.
    let write_res = (|| {
        tmp_file.write_all(&secret)?;
        tmp_file.sync_all()
    })();
    drop(tmp_file);
    if let Err(error) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(error);
    }

    let link_res = std::fs::hard_link(&tmp_path, path);
    let _ = std::fs::remove_file(&tmp_path);
    match link_res {
        Ok(()) => Ok(secret),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => read_secret_at(path),
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
pub(crate) fn create_or_read_secret(socket_path: &Path) -> io::Result<[u8; PIPE_CHALLENGE_LEN]> {
    create_or_read_secret_at(&secret_path(socket_path)?)
}

#[cfg(all(windows, feature = "wire"))]
pub(crate) mod overlapped {
    #![allow(unsafe_code)]

    use std::ffi::OsStr;
    use std::io;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;

    use tokio::net::windows::named_pipe::{NamedPipeServer, PipeMode, ServerOptions};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

    struct OwnedSecurityDescriptor(*mut core::ffi::c_void);

    impl OwnedSecurityDescriptor {
        fn from_sddl(sddl: &str) -> io::Result<Self> {
            let wide: Vec<u16> = OsStr::new(sddl)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let mut raw = null_mut();
            // SAFETY: `wide` is NUL-terminated UTF-16 and `raw` points to writable output storage.
            if unsafe {
                ConvertStringSecurityDescriptorToSecurityDescriptorW(
                    wide.as_ptr(),
                    SDDL_REVISION_1,
                    &mut raw,
                    null_mut(),
                )
            } == 0
                || raw.is_null()
            {
                return Err(io::Error::last_os_error());
            }
            Ok(Self(raw))
        }
    }

    impl Drop for OwnedSecurityDescriptor {
        fn drop(&mut self) {
            // SAFETY: Allocated by ConvertStringSecurityDescriptorToSecurityDescriptorW with LocalAlloc.
            unsafe {
                LocalFree(self.0);
            }
        }
    }

    pub(crate) fn create_pipe_instance(name: &str, first: bool) -> io::Result<NamedPipeServer> {
        let sddl = super::current_user_pipe_sddl()?;
        let descriptor = OwnedSecurityDescriptor::from_sddl(&sddl)?;
        let mut attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: 0,
        };
        // SAFETY: `attributes` and `descriptor` stay live until CreateNamedPipeW returns.
        unsafe {
            ServerOptions::new()
                .first_pipe_instance(first)
                .reject_remote_clients(true)
                .pipe_mode(PipeMode::Byte)
                .create_with_security_attributes_raw(
                    name,
                    (&raw mut attributes).cast::<core::ffi::c_void>(),
                )
        }
    }
}

/// A DACL granting the owner's account alone. With remote clients refused at
/// listener creation, it keeps out other accounts and the network, not
/// same-account software, which is out of scope.
#[cfg(windows)]
pub(crate) fn current_user_pipe_sddl() -> io::Result<String> {
    let sid = sid::current_user_sid()?;
    Ok(format!("O:{sid}D:P(A;;GA;;;{sid})"))
}

#[cfg(windows)]
pub(crate) fn current_user_pipe_security_descriptor()
-> io::Result<interprocess::os::windows::security_descriptor::SecurityDescriptor> {
    use widestring::U16CString;

    let sddl = current_user_pipe_sddl()?;
    let sddl = U16CString::from_str(&sddl)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Callosum SDDL contains NUL"))?;
    interprocess::os::windows::security_descriptor::SecurityDescriptor::deserialize(sddl.as_ucstr())
}

#[cfg(windows)]
pub mod sid {
    #![allow(unsafe_code)]

    use std::io;
    use std::mem::size_of;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::ptr::NonNull;

    use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError, LocalFree};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    struct LocalWideString(NonNull<u16>);

    impl LocalWideString {
        fn as_ptr(&self) -> *const u16 {
            self.0.as_ptr()
        }
    }

    impl Drop for LocalWideString {
        fn drop(&mut self) {
            // SAFETY: ConvertSidToStringSidW allocated this pointer with LocalAlloc, whose
            // documented matching release is LocalFree exactly once.
            unsafe {
                LocalFree(self.0.as_ptr().cast());
            }
        }
    }

    pub fn current_user_sid() -> io::Result<String> {
        let mut token = std::ptr::null_mut();
        // SAFETY: GetCurrentProcess is a valid pseudo-handle and token points to writable storage.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0
            || token.is_null()
        {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: OpenProcessToken returned a non-null owned handle, transferred to OwnedHandle.
        let token = unsafe { OwnedHandle::from_raw_handle(token) };
        let mut required = 0_u32;
        // SAFETY: this is the documented sizing call with a valid token and null output buffer.
        let first = unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                std::ptr::null_mut(),
                0,
                &mut required,
            )
        };
        // SAFETY: retrieves the error produced by the preceding sizing call.
        if first != 0
            || unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER
            || required < size_of::<TOKEN_USER>() as u32
        {
            return Err(io::Error::last_os_error());
        }
        let mut bytes = vec![0_u8; required as usize];
        // SAFETY: bytes has the exact capacity reported by the successful sizing call.
        if unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                bytes.as_mut_ptr().cast(),
                required,
                &mut required,
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: GetTokenInformation initialized TOKEN_USER at the start of the returned buffer.
        let user = unsafe { bytes.as_ptr().cast::<TOKEN_USER>().read_unaligned() };
        if user.User.Sid.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "TokenUser returned a null SID",
            ));
        }
        let mut text = std::ptr::null_mut();
        // SAFETY: the SID points into the still-live token-information buffer and text is writable.
        if unsafe { ConvertSidToStringSidW(user.User.Sid, &mut text) } == 0 || text.is_null() {
            return Err(io::Error::last_os_error());
        }
        let text = LocalWideString(NonNull::new(text).expect("null checked above"));
        // SAFETY: ConvertSidToStringSidW returned a NUL-terminated UTF-16 LocalAlloc buffer.
        let length = unsafe {
            (0..)
                .take_while(|index| *text.as_ptr().add(*index) != 0)
                .count()
        };
        // SAFETY: length was bounded by the allocation's NUL terminator, and LocalWideString keeps
        // that allocation alive for this conversion and releases it on every return path.
        unsafe { String::from_utf16(std::slice::from_raw_parts(text.as_ptr(), length)) }
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Windows SID is not UTF-16"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FixedWindowsPipeNamespace, PIPE_CHALLENGE_LEN, PIPE_SECRET_FILE, PIPE_VERSION,
        WindowsPipeNamespace, client_proof, create_or_read_secret_at, pipe_name_from_utf16,
        read_secret_at, secret_path, server_greeting, verify_client_proof,
    };
    use std::path::Path;

    fn guard_fixture() -> solstone_core_installation_identity::GuardFields {
        use solstone_core_installation_identity::{
            Generation, GuardFields, InstallationId, JournalToken, NamespaceName,
        };
        #[cfg(unix)]
        let journal = b"/journal".to_vec();
        #[cfg(windows)]
        let journal = r"C:\journal"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        GuardFields {
            namespace: NamespaceName::parse(&"a".repeat(64)).unwrap(),
            id: InstallationId::parse(&"b".repeat(32)).unwrap(),
            generation: Generation::new(1).unwrap(),
            journal_token: JournalToken::from_raw_absolute(journal).unwrap(),
        }
    }

    #[test]
    fn inherited_guard_requires_a_complete_parseable_set() {
        use solstone_core_installation_identity::service_guard_environment;
        let expected = guard_fixture();
        let environment = service_guard_environment(&expected);
        assert_eq!(super::inherited_guard(|_| None).unwrap(), None);
        assert_eq!(
            super::inherited_guard(|name| environment.get(name).map(Into::into)).unwrap(),
            Some(expected)
        );
        for name in environment.keys() {
            let mut partial = environment.clone();
            partial.remove(name);
            assert!(super::inherited_guard(|key| partial.get(key).map(Into::into)).is_err());
            let mut malformed = environment.clone();
            malformed.insert(name.clone(), String::new());
            assert!(super::inherited_guard(|key| malformed.get(key).map(Into::into)).is_err());
        }
    }

    #[test]
    fn inherited_guard_does_not_drop_non_unicode_values() {
        #[cfg(unix)]
        let invalid = {
            use std::os::unix::ffi::OsStringExt;
            std::ffi::OsString::from_vec(vec![0xff])
        };
        #[cfg(windows)]
        let invalid = {
            use std::os::windows::ffi::OsStringExt;
            std::ffi::OsString::from_wide(&[0xd800])
        };
        for name in
            solstone_core_installation_identity::service_guard_environment(&guard_fixture()).keys()
        {
            let result = super::inherited_guard(|key| (key == name).then(|| invalid.clone()));
            assert_eq!(
                result.unwrap_err().kind(),
                std::io::ErrorKind::PermissionDenied
            );
        }
    }

    #[test]
    fn inherited_guard_compares_every_binding_field() {
        use solstone_core_installation_identity::{
            Generation, InstallationId, JournalToken, NamespaceName,
        };
        let expected = guard_fixture();
        assert!(super::validate_inherited_guard(None, &expected).is_ok());
        assert!(super::validate_inherited_guard(Some(&expected), &expected).is_ok());
        let mut different = expected.clone();
        different.namespace = NamespaceName::parse(&"c".repeat(64)).unwrap();
        assert!(super::validate_inherited_guard(Some(&different), &expected).is_err());
        different = expected.clone();
        different.id = InstallationId::parse(&"c".repeat(32)).unwrap();
        assert!(super::validate_inherited_guard(Some(&different), &expected).is_err());
        different = expected.clone();
        different.generation = Generation::new(2).unwrap();
        assert!(super::validate_inherited_guard(Some(&different), &expected).is_err());
        different = expected.clone();
        let mut path = expected.journal_token.as_bytes().to_vec();
        #[cfg(unix)]
        path.extend_from_slice(b"-other");
        #[cfg(windows)]
        path.extend("-other".encode_utf16().flat_map(u16::to_le_bytes));
        different.journal_token = JournalToken::from_raw_absolute(path).unwrap();
        assert!(super::validate_inherited_guard(Some(&different), &expected).is_err());
    }

    #[test]
    fn pipe_name_derivation_has_a_stable_golden_value() {
        let name = pipe_name_from_utf16(
            &[
                67, 58, 92, 106, 92, 104, 92, 99, 97, 108, 108, 111, 115, 117, 109, 46, 115, 111,
                99, 107,
            ],
            &FixedWindowsPipeNamespace,
        )
        .unwrap();
        assert_eq!(
            name,
            r"\\.\pipe\solstone-callosum-v1-a4a4990315f382ac70e7c49249ffbf6ba523e2e952417e48ad328c652e117858"
        );
        assert!(name.is_ascii());
    }

    #[test]
    fn pipe_name_derivation_rejects_an_empty_canonical_path() {
        assert!(pipe_name_from_utf16(&[], &FixedWindowsPipeNamespace).is_err());
    }

    #[test]
    fn fixed_windows_namespace_seam_is_explicit_and_stable() {
        assert_eq!(
            FixedWindowsPipeNamespace.namespace_bytes(),
            b"solstone-callosum-windows-placeholder-v1"
        );
    }

    #[test]
    fn handshake_hmac_uses_the_versioned_domain_separated_transcript() {
        let secret = [7_u8; PIPE_CHALLENGE_LEN];
        let greeting = server_greeting([9_u8; PIPE_CHALLENGE_LEN]);
        let proof = client_proof(&secret, &greeting).unwrap();
        assert_eq!(
            &proof[5..],
            [
                0x81, 0x4d, 0xaf, 0x32, 0x2c, 0x33, 0xfd, 0x40, 0xfe, 0x28, 0x23, 0xa7, 0x56, 0x9a,
                0x57, 0x49, 0x37, 0x2c, 0xf0, 0x13, 0x97, 0x60, 0x32, 0xab, 0x89, 0xba, 0x05, 0xae,
                0x33, 0x61, 0xef, 0x26,
            ]
        );
        assert!(verify_client_proof(&secret, &greeting, &proof));
        let mut wrong = proof;
        wrong[5] ^= 1;
        assert!(!verify_client_proof(&secret, &greeting, &wrong));
        let mut wrong_version = greeting;
        wrong_version[4] = PIPE_VERSION + 1;
        assert!(client_proof(&secret, &wrong_version).is_err());
    }

    #[test]
    fn secret_path_is_a_health_sibling() {
        assert_eq!(
            secret_path(Path::new("journal/health/callosum.sock")).unwrap(),
            Path::new("journal/health/callosum.pipe-secret")
        );
    }

    #[test]
    fn concurrent_create_or_read_secret_publishes_one_complete_secret() {
        use std::sync::{Arc, Barrier};

        let dir = tempfile::tempdir().unwrap();
        let path = Arc::new(dir.path().join(PIPE_SECRET_FILE));
        let barrier = Arc::new(Barrier::new(8));
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let path = Arc::clone(&path);
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    create_or_read_secret_at(&path).expect("atomic create or read")
                })
            })
            .collect();
        let results: Vec<_> = handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect();
        let first = results[0];
        assert!(results.iter().all(|secret| *secret == first));
        assert_eq!(read_secret_at(&path).unwrap(), first);
        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tmp"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "unexpected temp files left behind: {leftovers:?}"
        );
    }
}
