// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The languages this computer's owner set it to, most wanted first and in the system's own
//! spelling. A suggestion for a new journal, never a record of what anyone speaks.

/// The Mac's preferred languages.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn computer_languages() -> Vec<String> {
    use core_foundation_sys::array::{CFArrayGetCount, CFArrayGetValueAtIndex};
    use core_foundation_sys::base::{CFGetTypeID, CFRelease};
    use core_foundation_sys::locale::CFLocaleCopyPreferredLanguages;
    use core_foundation_sys::string::{
        CFStringGetCString, CFStringGetTypeID, kCFStringEncodingASCII,
    };

    let mut languages = Vec::new();
    // SAFETY: Copy gives us a retained array. Each borrowed value is type-checked and copied into
    // a bounded buffer before the array is released.
    unsafe {
        let list = CFLocaleCopyPreferredLanguages();
        if list.is_null() {
            return languages;
        }
        for index in 0..CFArrayGetCount(list) {
            let value = CFArrayGetValueAtIndex(list, index);
            let mut tag = [0u8; 64];
            if !value.is_null()
                && CFGetTypeID(value) == CFStringGetTypeID()
                && CFStringGetCString(
                    value.cast(),
                    tag.as_mut_ptr().cast(),
                    tag.len() as isize,
                    kCFStringEncodingASCII,
                ) != 0
                && let Ok(tag) = std::ffi::CStr::from_bytes_until_nul(&tag)
                && let Ok(tag) = tag.to_str()
            {
                languages.push(tag.to_owned());
            }
        }
        CFRelease(list.cast());
    }
    languages
}

/// Windows Settings > Preferred languages, which holds more than the display language.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn computer_languages() -> Vec<String> {
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, RRF_RT_REG_MULTI_SZ, RegGetValueW,
    };

    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let key = wide(r"Control Panel\International\User Profile");
    let value = wide("Languages");
    let mut buffer = [0u16; 1024];
    let mut bytes = size_of_val(&buffer) as u32;
    // SAFETY: both names end in a zero, and `bytes` is the size of the writable buffer.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_MULTI_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return Vec::new();
    }
    buffer[..(bytes as usize / 2).min(buffer.len())]
        .split(|unit| *unit == 0)
        .filter(|tag| !tag.is_empty())
        .filter_map(|tag| String::from_utf16(tag).ok())
        .collect()
}

/// The languages named by the locale settings a login shell or the system would give.
#[cfg(target_os = "linux")]
pub fn computer_languages() -> Vec<String> {
    crate::region::linux_locale_languages()
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn computer_languages() -> Vec<String> {
    Vec::new()
}

/// The languages in an `Accept-Language` header, in its order. One the browser refuses is left out.
pub fn accept_language_tags(header: &str) -> Vec<String> {
    header
        .split(',')
        .filter_map(|entry| {
            let mut parts = entry.split(';').map(str::trim);
            let tag = parts.next().filter(|tag| !tag.is_empty() && *tag != "*")?;
            let refused = parts
                .filter_map(|part| part.strip_prefix("q="))
                .any(|weight| weight.trim().parse::<f32>() == Ok(0.0));
            (!refused).then(|| tag.to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_header_gives_its_languages_in_order() {
        assert_eq!(accept_language_tags("en-US,sv;q=0.8"), ["en-US", "sv"]);
        assert_eq!(
            accept_language_tags(" cs-CZ , cs;q=0.9, de;q=0, *;q=0.1,"),
            ["cs-CZ", "cs"]
        );
        assert!(accept_language_tags("").is_empty());
    }
}
