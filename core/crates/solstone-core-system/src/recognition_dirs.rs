// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where this account keeps the speech and text recognition files the journal
//! downloads outside the journal folder.
//!
//! Every installation on the account shares them, and all of them can be
//! downloaded or rebuilt again. Removing the last installation removes them.

use std::io;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::path::Path;
use std::path::PathBuf;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use solstone_core_ocr_packs::OcrPackPaths;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use solstone_core_speech_packs::SpeechPackPaths;

/// Every folder outside the journal that holds downloaded speech or text
/// recognition files for this account, whether or not it exists yet.
pub fn account_recognition_dirs() -> io::Result<Vec<PathBuf>> {
    #[cfg(target_os = "linux")]
    {
        let variable = |name| std::env::var_os(name).map(PathBuf::from);
        Ok(linux_dirs(
            &account_home()?,
            variable("XDG_CACHE_HOME").as_deref(),
            variable("XDG_DATA_HOME").as_deref(),
        ))
    }
    #[cfg(target_os = "macos")]
    {
        Ok(macos_dirs(&account_home()?))
    }
    #[cfg(windows)]
    {
        Ok(store_dirs(
            &SpeechPackPaths::for_current_account()?,
            &OcrPackPaths::for_current_account()?,
        ))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Ok(Vec::new())
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn account_home() -> io::Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn store_dirs(speech: &SpeechPackPaths, ocr: &OcrPackPaths) -> Vec<PathBuf> {
    use crate::speech_routing::{
        native_runtime::speech_components_root, speech_component_data_root,
    };

    let mut dirs = vec![speech.cache_root.clone(), ocr.cache_root.clone()];
    dirs.extend(speech_component_data_root(speech).map(|root| speech_components_root(&root)));
    dirs.extend([speech.state_root.clone(), ocr.state_root.clone()]);
    dirs
}

/// The background service doesn't inherit the shell's `XDG_*` variables, so it
/// may have filled the default folders even where this process sees others.
#[cfg(target_os = "linux")]
fn linux_dirs(home: &Path, xdg_cache: Option<&Path>, xdg_data: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for (cache, data) in [(xdg_cache, xdg_data), (None, None)] {
        for dir in store_dirs(
            &SpeechPackPaths::for_linux_env(home, cache, data),
            &OcrPackPaths::for_linux_env(home, cache, data),
        ) {
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// A Mac also has the Parakeet model the journal downloads, and the compiled
/// copies Core ML keeps in a cache folder named after each helper we ship.
/// A Parakeet folder the owner chose in settings is theirs and isn't listed.
#[cfg(target_os = "macos")]
fn macos_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = store_dirs(
        &SpeechPackPaths::for_macos_home(home),
        &OcrPackPaths::for_macos_home(home),
    );
    dirs.extend(
        solstone_core_journal_config::parakeet_coreml::default_parakeet_coreml_cache_dir(home)
            .parent()
            .map(Path::to_path_buf),
    );
    let caches = home.join("Library/Caches");
    dirs.extend(["cohere-coreml-helper", "parakeet-helper"].map(|name| caches.join(name)));
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_lists_each_store_once_files_before_state() {
        let home = Path::new("/home/owner");
        let default = [
            "/home/owner/.cache/solstone-journal/speech-packs",
            "/home/owner/.cache/solstone-journal/ocr-packs",
            "/home/owner/.local/share/solstone-journal/components/speech-worker",
            "/home/owner/.local/share/solstone-journal/speech-packs",
            "/home/owner/.local/share/solstone-journal/ocr-packs",
        ]
        .map(PathBuf::from);
        assert_eq!(linux_dirs(home, None, None), default);

        let moved_cache = linux_dirs(home, Some(Path::new("/big/cache")), None);
        let mut expected = vec![
            PathBuf::from("/big/cache/solstone-journal/speech-packs"),
            PathBuf::from("/big/cache/solstone-journal/ocr-packs"),
        ];
        expected.extend_from_slice(&default[2..]);
        expected.extend_from_slice(&default[..2]);
        assert_eq!(moved_cache, expected);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_lists_each_store_the_parakeet_model_and_the_compiled_copies() {
        assert_eq!(
            macos_dirs(Path::new("/Users/owner")),
            [
                "/Users/owner/Library/Caches/solstone-journal/speech-packs",
                "/Users/owner/Library/Caches/solstone-journal/ocr-packs",
                "/Users/owner/Library/Application Support/solstone-journal/components/speech-worker",
                "/Users/owner/Library/Application Support/solstone-journal/speech-packs",
                "/Users/owner/Library/Application Support/solstone-journal/ocr-packs",
                "/Users/owner/Library/Application Support/solstone/parakeet",
                "/Users/owner/Library/Caches/cohere-coreml-helper",
                "/Users/owner/Library/Caches/parakeet-helper",
            ]
            .map(PathBuf::from)
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_lists_each_store_files_before_state() {
        let root = PathBuf::from(r"C:\Users\owner\AppData\Local\solstone-journal");
        assert_eq!(
            store_dirs(
                &SpeechPackPaths::for_windows_journal_root(&root),
                &OcrPackPaths::for_windows_journal_root(&root),
            ),
            [
                r"cache\speech-packs",
                r"cache\ocr-packs",
                r"components\speech-worker",
                "speech-packs",
                "ocr-packs",
            ]
            .map(|name| root.join(name))
        );
    }
}
