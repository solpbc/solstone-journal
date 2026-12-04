// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared policy for admitting and configuring FFmpeg source builds.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

pub const BUILD_RUN_ID_ENV: &str = "SOLSTONE_FFMPEG_BUILD_RUN_ID";
pub const EVIDENCE_DIR: &str = "solstone-ffmpeg-evidence";

// This is the complete component surface Journal builds on every platform:
// H.264/VP8/VP9 video; AAC, ALAC, AC-3/E-AC-3, FLAC, MP3, Opus, Vorbis, linear PCM,
// G.711 and the common WAV/QuickTime ADPCM audio codecs; MOV/MP4, Matroska/WebM,
// MP3, Ogg, WAV and FLAC demuxing; and remux into each extension `journal
// import` accepts. `--disable-everything` makes this an allowlist rather than a
// description of whatever the FFmpeg defaults happened to include at build
// time, and `--disable-iamf` removes the immersive-audio parser the MOV demuxer
// would otherwise pull in.
const AUDIO_REMUX_COMPONENT_ARGS: &[&str] = &[
    "--disable-everything",
    "--disable-network",
    "--disable-autodetect",
    "--disable-programs",
    "--disable-doc",
    "--disable-avdevice",
    "--disable-avfilter",
    "--disable-iconv",
    "--disable-iamf",
    "--enable-static",
    "--disable-shared",
    "--enable-pic",
    "--enable-avcodec",
    "--enable-avformat",
    "--enable-avutil",
    "--enable-swresample",
    "--enable-swscale",
    "--enable-protocol=file",
    "--enable-demuxer=amr",
    "--enable-demuxer=flac",
    "--enable-demuxer=matroska",
    "--enable-demuxer=mov",
    "--enable-demuxer=mp3",
    "--enable-demuxer=ogg",
    "--enable-demuxer=wav",
    "--enable-muxer=flac",
    "--enable-muxer=ipod",
    "--enable-muxer=mov",
    "--enable-muxer=mp3",
    "--enable-muxer=mp4",
    "--enable-muxer=ogg",
    "--enable-muxer=opus",
    "--enable-muxer=wav",
    "--enable-muxer=webm",
    "--enable-decoder=aac",
    "--enable-decoder=ac3",
    "--enable-decoder=adpcm_ima_qt",
    "--enable-decoder=adpcm_ima_wav",
    "--enable-decoder=adpcm_ms",
    "--enable-decoder=alac",
    "--enable-decoder=amrnb",
    "--enable-decoder=amrwb",
    "--enable-decoder=eac3",
    "--enable-decoder=flac",
    "--enable-decoder=h264",
    "--enable-decoder=mp3",
    "--enable-decoder=mp3float",
    "--enable-decoder=opus",
    "--enable-decoder=pcm_alaw",
    "--enable-decoder=pcm_f32be",
    "--enable-decoder=pcm_f32le",
    "--enable-decoder=pcm_f64be",
    "--enable-decoder=pcm_f64le",
    "--enable-decoder=pcm_mulaw",
    "--enable-decoder=pcm_s16be",
    "--enable-decoder=pcm_s16le",
    "--enable-decoder=pcm_s24be",
    "--enable-decoder=pcm_s24le",
    "--enable-decoder=pcm_s32be",
    "--enable-decoder=pcm_s32le",
    "--enable-decoder=pcm_s8",
    "--enable-decoder=pcm_u8",
    "--enable-decoder=vorbis",
    "--enable-decoder=vp8",
    "--enable-decoder=vp9",
    "--enable-parser=aac",
    "--enable-parser=ac3",
    "--enable-parser=flac",
    "--enable-parser=h264",
    "--enable-parser=mpegaudio",
    "--enable-parser=opus",
    "--enable-parser=vorbis",
    "--enable-parser=vp8",
    "--enable-parser=vp9",
];

// FFmpeg 9.0's effective component inventory for AUDIO_REMUX_COMPONENT_ARGS.
// This includes dependency closures selected by configure, not merely the
// command-line requests. The source digest in the same receipt pins the
// configure implementation to which this exact set applies.
const AUDIO_REMUX_COMPONENT_INVENTORY: &[&str] = &[
    "CONFIG_AAC_ADTSTOASC_BSF",
    "CONFIG_AAC_DECODER",
    "CONFIG_AAC_PARSER",
    "CONFIG_AC3_DECODER",
    "CONFIG_AC3_PARSER",
    "CONFIG_ADPCM_IMA_QT_DECODER",
    "CONFIG_ADPCM_IMA_WAV_DECODER",
    "CONFIG_ADPCM_MS_DECODER",
    "CONFIG_ALAC_DECODER",
    "CONFIG_AMRNB_DECODER",
    "CONFIG_AMRWB_DECODER",
    "CONFIG_AMR_DEMUXER",
    "CONFIG_EAC3_DECODER",
    "CONFIG_FILE_PROTOCOL",
    "CONFIG_FLAC_DECODER",
    "CONFIG_FLAC_DEMUXER",
    "CONFIG_FLAC_MUXER",
    "CONFIG_FLAC_PARSER",
    "CONFIG_H264_DECODER",
    "CONFIG_H264_PARSER",
    "CONFIG_IPOD_MUXER",
    "CONFIG_MATROSKA_DEMUXER",
    "CONFIG_MOV_DEMUXER",
    "CONFIG_MOV_MUXER",
    "CONFIG_MP3FLOAT_DECODER",
    "CONFIG_MP3_DECODER",
    "CONFIG_MP3_DEMUXER",
    "CONFIG_MP3_MUXER",
    "CONFIG_MP4_MUXER",
    "CONFIG_MPEGAUDIO_PARSER",
    "CONFIG_OGG_DEMUXER",
    "CONFIG_OGG_MUXER",
    "CONFIG_OPUS_DECODER",
    "CONFIG_OPUS_MUXER",
    "CONFIG_OPUS_PARSER",
    "CONFIG_PCM_ALAW_DECODER",
    "CONFIG_PCM_F32BE_DECODER",
    "CONFIG_PCM_F32LE_DECODER",
    "CONFIG_PCM_F64BE_DECODER",
    "CONFIG_PCM_F64LE_DECODER",
    "CONFIG_PCM_MULAW_DECODER",
    "CONFIG_PCM_S16BE_DECODER",
    "CONFIG_PCM_S16LE_DECODER",
    "CONFIG_PCM_S24BE_DECODER",
    "CONFIG_PCM_S24LE_DECODER",
    "CONFIG_PCM_S32BE_DECODER",
    "CONFIG_PCM_S32LE_DECODER",
    "CONFIG_PCM_S8_DECODER",
    "CONFIG_PCM_U8_DECODER",
    "CONFIG_VORBIS_DECODER",
    "CONFIG_VORBIS_PARSER",
    "CONFIG_VP8_DECODER",
    "CONFIG_VP8_PARSER",
    "CONFIG_VP9_DECODER",
    "CONFIG_VP9_PARSER",
    "CONFIG_VP9_SUPERFRAME_BSF",
    "CONFIG_VP9_SUPERFRAME_SPLIT_BSF",
    "CONFIG_WAV_DEMUXER",
    "CONFIG_WAV_MUXER",
    "CONFIG_WEBM_MUXER",
];

// Describe needs only image extraction from the journal screen recording
// containers. This set applies when nothing in the build enables swresample; a
// build that also compiles the audio importer unifies that feature, so its
// describe gets the audio remux set, which carries these decoders too.
const VIDEO_DECODE_COMPONENT_ARGS: &[&str] = &[
    "--disable-everything",
    "--disable-network",
    "--disable-autodetect",
    "--disable-programs",
    "--disable-doc",
    "--disable-avdevice",
    "--disable-avfilter",
    "--disable-iconv",
    "--disable-iamf",
    "--enable-static",
    "--disable-shared",
    "--enable-pic",
    "--enable-avcodec",
    "--enable-avformat",
    "--enable-avutil",
    "--enable-swscale",
    "--enable-protocol=file",
    "--enable-demuxer=matroska",
    "--enable-demuxer=mov",
    "--enable-decoder=h264",
    "--enable-decoder=vp8",
    "--enable-decoder=vp9",
    "--enable-parser=h264",
    "--enable-parser=vp8",
    "--enable-parser=vp9",
];

const VIDEO_DECODE_COMPONENT_INVENTORY: &[&str] = &[
    "CONFIG_FILE_PROTOCOL",
    "CONFIG_H264_DECODER",
    "CONFIG_H264_PARSER",
    "CONFIG_MATROSKA_DEMUXER",
    "CONFIG_MOV_DEMUXER",
    "CONFIG_VP8_DECODER",
    "CONFIG_VP8_PARSER",
    "CONFIG_VP9_DECODER",
    "CONFIG_VP9_PARSER",
    "CONFIG_VP9_SUPERFRAME_SPLIT_BSF",
];

pub fn controlled_component_args() -> &'static [&'static str] {
    AUDIO_REMUX_COMPONENT_ARGS
}

pub fn controlled_component_inventory() -> &'static [&'static str] {
    AUDIO_REMUX_COMPONENT_INVENTORY
}

pub fn controlled_component_inventory_for_audio_remux(
    audio_remux: bool,
) -> &'static [&'static str] {
    if audio_remux {
        AUDIO_REMUX_COMPONENT_INVENTORY
    } else {
        VIDEO_DECODE_COMPONENT_INVENTORY
    }
}

pub fn controlled_component_args_for_audio_remux(audio_remux: bool) -> &'static [&'static str] {
    if audio_remux {
        AUDIO_REMUX_COMPONENT_ARGS
    } else {
        VIDEO_DECODE_COMPONENT_ARGS
    }
}

pub fn validate_controlled_component_args(args: &[String]) -> Result<(), String> {
    let Some(allowed_components) = [AUDIO_REMUX_COMPONENT_ARGS, VIDEO_DECODE_COMPONENT_ARGS]
        .into_iter()
        .find(|candidate| {
            candidate
                .iter()
                .all(|required| args.iter().filter(|arg| arg.as_str() == *required).count() == 1)
        })
    else {
        return Err("unexpected:\n  controlled FFmpeg configure argument set".into());
    };

    for arg in args {
        if !allowed_components.contains(&arg.as_str()) && !is_allowed_build_arg(arg) {
            return Err(format!(
                "unexpected:\n  unapproved FFmpeg configure argument {arg}"
            ));
        }
    }
    if args.iter().any(|arg| arg == "--enable-network") {
        return Err("unexpected:\n  network-enabled FFmpeg configure argument".into());
    }
    Ok(())
}

pub const WINDOWS_ARM64_TARGET: &str = "aarch64-pc-windows-msvc";

/// Host tools for the controlled Intel-to-ARM Windows build. The host compiler
/// restores its own x64 SDK environment; target linker proxies restore ARM64.
/// These tools are builder inputs and are never installed with the journal.
pub struct WindowsArm64Tools<'a> {
    pub compiler: &'a str,
    pub assembler: &'a str,
    pub linker: &'a str,
    pub librarian: &'a str,
    pub dumpbin: &'a str,
    pub host_compiler: &'a str,
}

fn windows_arm64_tool_path(value: &str) -> Result<String, String> {
    let value = value.replace('\\', "/");
    let bytes = value.as_bytes();
    let drive =
        bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/';
    let msys =
        bytes.len() > 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b'/';
    if !(drive || msys)
        || !value.ends_with(".exe")
        || !bytes.iter().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(*byte, b'/' | b':' | b'.' | b'_' | b'-' | b'+')
        })
        || value[3..].contains(':')
        || value[3..]
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
    {
        return Err("unexpected:\n  FFmpeg Windows ARM tool path".into());
    }
    Ok(value)
}

pub fn windows_arm64_configure_args(tools: &WindowsArm64Tools<'_>) -> Result<Vec<String>, String> {
    let compiler = windows_arm64_tool_path(tools.compiler)?;
    let assembler = windows_arm64_tool_path(tools.assembler)?;
    if !compiler.ends_with("/clang-cl.exe") || !assembler.ends_with("/arm-as.exe") {
        return Err("unexpected:\n  FFmpeg Windows ARM clang tool roles".into());
    }
    let linker = windows_arm64_tool_path(tools.linker)?;
    let librarian = windows_arm64_tool_path(tools.librarian)?;
    let dumpbin = windows_arm64_tool_path(tools.dumpbin)?;
    let host_compiler = windows_arm64_tool_path(tools.host_compiler)?;
    for (path, role) in [
        (&linker, "/arm-link.exe"),
        (&librarian, "/arm-lib.exe"),
        (&dumpbin, "/arm-nm.exe"),
        (&host_compiler, "/host-cc.exe"),
    ] {
        if !path.ends_with(role) {
            return Err("unexpected:\n  FFmpeg Windows ARM environment proxy role".into());
        }
    }
    Ok(vec![
        "--enable-cross-compile".into(),
        "--arch=aarch64".into(),
        "--target-os=win32".into(),
        format!("--cc={compiler} --target={WINDOWS_ARM64_TARGET}"),
        format!("--cxx={compiler} --target={WINDOWS_ARM64_TARGET}"),
        format!("--as={assembler} --target={WINDOWS_ARM64_TARGET}"),
        format!("--ld={linker}"),
        format!("--ar={librarian}"),
        format!("--nm={dumpbin} -symbols"),
        "--host-os=win32".into(),
        format!("--host-cc={host_compiler}"),
        format!("--host-ld={host_compiler}"),
        "--host-cflags=/O2 /MT".into(),
    ])
}

/// Target is supplied by the caller's trusted build tuple. The legacy entry
/// point keeps its original argument boundary, including for x64 receipts.
pub fn validate_controlled_component_args_for_target(
    args: &[String],
    target: &str,
) -> Result<(), String> {
    if target != WINDOWS_ARM64_TARGET {
        return validate_controlled_component_args(args);
    }
    let value = |key: &str| -> Result<&str, String> {
        let values = args
            .iter()
            .filter_map(|arg| arg.strip_prefix(key))
            .collect::<Vec<_>>();
        if let [value] = values.as_slice() {
            Ok(*value)
        } else {
            Err(format!("unexpected:\n  FFmpeg Windows ARM singleton {key}"))
        }
    };
    let target_suffix = format!(" --target={WINDOWS_ARM64_TARGET}");
    let compiler = value("--cc=")?
        .strip_suffix(&target_suffix)
        .ok_or("unexpected:\n  FFmpeg Windows ARM compiler target")?;
    let assembler = value("--as=")?
        .strip_suffix(&target_suffix)
        .ok_or("unexpected:\n  FFmpeg Windows ARM assembler target")?;
    let dumpbin = value("--nm=")?
        .strip_suffix(" -symbols")
        .ok_or("unexpected:\n  FFmpeg Windows ARM symbol tool")?;
    let required = windows_arm64_configure_args(&WindowsArm64Tools {
        compiler,
        assembler,
        linker: value("--ld=")?,
        librarian: value("--ar=")?,
        dumpbin,
        host_compiler: value("--host-cc=")?,
    })?;
    for required in required
        .iter()
        .map(String::as_str)
        .chain(["--toolchain=msvc", "--extra-cflags=/MT"])
    {
        if args.iter().filter(|arg| arg.as_str() == required).count() != 1 {
            return Err(format!(
                "unexpected:\n  FFmpeg Windows ARM required argument {required}"
            ));
        }
    }
    let components = [AUDIO_REMUX_COMPONENT_ARGS, VIDEO_DECODE_COMPONENT_ARGS]
        .into_iter()
        .find(|candidate| {
            candidate
                .iter()
                .all(|required| args.iter().filter(|arg| arg.as_str() == *required).count() == 1)
        })
        .ok_or("unexpected:\n  controlled FFmpeg Windows ARM component set")?;
    for arg in args {
        if components.contains(&arg.as_str())
            || required.contains(arg)
            || matches!(
                arg.as_str(),
                "--toolchain=msvc"
                    | "--extra-cflags=/MT"
                    | "--extra-cflags=/O2"
                    | "--extra-cflags=-w"
                    | "--enable-debug"
                    | "--disable-debug"
                    | "--enable-stripping"
                    | "--disable-stripping"
                    | "--disable-gpl"
                    | "--disable-version3"
                    | "--disable-nonfree"
            )
        {
            continue;
        }
        if arg
            .strip_prefix("--prefix=")
            .is_some_and(|prefix| windows_arm64_tool_path(&format!("{prefix}/prefix.exe")).is_ok())
        {
            continue;
        }
        return Err(format!(
            "unexpected:\n  unapproved FFmpeg Windows ARM configure argument {arg}"
        ));
    }
    Ok(())
}

fn is_allowed_build_arg(arg: &str) -> bool {
    matches!(
        arg,
        "--enable-debug"
            | "--disable-debug"
            | "--enable-stripping"
            | "--disable-stripping"
            | "--enable-pthreads"
            | "--disable-gpl"
            | "--disable-version3"
            | "--disable-nonfree"
            | "--enable-cross-compile"
            | "--disable-asm"
            | "--disable-x86asm"
            | "--toolchain=msvc"
    ) || [
        "--prefix=",
        "--extra-cflags=",
        "--extra-ldflags=",
        "--cc=",
        "--cross-prefix=",
        "--arch=",
        "--target-os=",
        "--sysroot=",
    ]
    .iter()
    .any(|prefix| {
        arg.strip_prefix(prefix)
            .is_some_and(|value| !value.is_empty())
    })
}

pub fn parse_component_inventory(config_components: &str) -> Result<Vec<String>, String> {
    let mut inventory = Vec::new();
    for line in config_components.lines() {
        let Some(rest) = line.strip_prefix("#define CONFIG_") else {
            continue;
        };
        let Some((name, value)) = rest.split_once(' ') else {
            return Err("unexpected:\n  FFmpeg config component definition".into());
        };
        let component = format!("CONFIG_{name}");
        validate_component_name(&component)?;
        match value.trim() {
            "0" => {}
            "1" => inventory.push(component),
            _ => return Err("unexpected:\n  FFmpeg config component value".into()),
        }
    }
    canonicalize_component_inventory(&mut inventory)?;
    if inventory.is_empty() {
        return Err("missing required:\n  enabled FFmpeg component inventory".into());
    }
    Ok(inventory)
}

pub fn validate_controlled_component_inventory(components: &[String]) -> Result<(), String> {
    validate_component_inventory(components)?;
    if ![
        AUDIO_REMUX_COMPONENT_INVENTORY,
        VIDEO_DECODE_COMPONENT_INVENTORY,
    ]
    .into_iter()
    .any(|expected| {
        components
            .iter()
            .map(String::as_str)
            .eq(expected.iter().copied())
    }) {
        return Err("unexpected:\n  enabled FFmpeg component inventory".into());
    }
    Ok(())
}

fn canonicalize_component_inventory(components: &mut [String]) -> Result<(), String> {
    components.sort_unstable();
    for component in components.iter() {
        validate_component_name(component)?;
    }
    if components.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("unexpected:\n  duplicate FFmpeg config component".into());
    }
    Ok(())
}

fn validate_component_inventory(components: &[String]) -> Result<(), String> {
    if components.is_empty() {
        return Err("missing required:\n  enabled FFmpeg component inventory".into());
    }
    for component in components {
        validate_component_name(component)?;
    }
    if components.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("unexpected:\n  non-canonical FFmpeg component inventory".into());
    }
    Ok(())
}

fn validate_component_name(component: &str) -> Result<(), String> {
    if !component.starts_with("CONFIG_")
        || component.len() == "CONFIG_".len()
        || !component.chars().all(|character| {
            character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
        })
    {
        return Err(format!(
            "unexpected:\n  FFmpeg config component name {component}"
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildProfile {
    Developer,
    Release,
}

pub fn parse_build_profile(value: &str) -> Result<BuildProfile, String> {
    match value {
        "debug" => Ok(BuildProfile::Developer),
        "release" => Ok(BuildProfile::Release),
        _ => Err(format!("unexpected:\n  PROFILE value {value}")),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigureMode {
    Debug,
    Release,
}

pub fn parse_debug_env(value: &str) -> Result<ConfigureMode, String> {
    match value {
        "true" => Ok(ConfigureMode::Debug),
        "false" => Ok(ConfigureMode::Release),
        _ => Err(format!("unexpected:\n  DEBUG value {value}")),
    }
}

pub fn configure_mode_args(mode: ConfigureMode, windows: bool) -> Vec<String> {
    match mode {
        ConfigureMode::Debug => vec!["--enable-debug".into(), "--disable-stripping".into()],
        ConfigureMode::Release => {
            let mut args = vec!["--disable-debug".into(), "--enable-stripping".into()];
            if windows {
                // FFmpeg's MSVC toolchain passes these directly to cl.exe.
                // Keep the release speed policy without leaking GNU-only flags
                // into the native Windows compiler probe. FFmpeg's C code relies
                // on IEEE floating-point semantics, so no fast-math mode is set.
                args.push("--extra-cflags=/O2".into());
            } else {
                args.push("--extra-cflags=-O3 -funroll-loops".into());
                args.push("--extra-ldflags=-flto".into());
            }
            args
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsvcCrtChoice {
    Static,
    Dynamic,
    Debug,
}

pub fn msvc_crt_configure_arg(
    target_env: Option<&str>,
    target_feature: Option<&str>,
) -> Option<&'static str> {
    if target_env != Some("msvc") {
        return None;
    }
    let static_crt = target_feature
        .unwrap_or("")
        .split(',')
        .any(|token| token == "crt-static");
    Some(if static_crt {
        "--extra-cflags=/MT"
    } else {
        "--extra-cflags=/MD"
    })
}

pub fn msvc_crt_choices(args: &[String]) -> Vec<MsvcCrtChoice> {
    let mut choices = Vec::new();
    for value in args
        .iter()
        .filter_map(|arg| arg.strip_prefix("--extra-cflags="))
    {
        for token in value.split_ascii_whitespace() {
            let choice = match token {
                "/MT" | "-MT" => MsvcCrtChoice::Static,
                "/MD" | "-MD" => MsvcCrtChoice::Dynamic,
                "/MTd" | "-MTd" | "/MDd" | "-MDd" => MsvcCrtChoice::Debug,
                _ => continue,
            };
            choices.push(choice);
        }
    }
    choices
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAdmission {
    UseArchive,
    Fetch,
}

pub fn select_source_admission(
    profile: BuildProfile,
    archive_present: bool,
    offline_present: bool,
) -> Result<SourceAdmission, String> {
    match (profile, archive_present, offline_present) {
        (BuildProfile::Release, false, _) => {
            Err("missing required:\n  SOLSTONE_FFMPEG_SOURCE_ARCHIVE for release profile".into())
        }
        (_, true, _) => Ok(SourceAdmission::UseArchive),
        (BuildProfile::Developer, false, true) => {
            Err("missing required:\n  SOLSTONE_FFMPEG_SOURCE_ARCHIVE while offline".into())
        }
        (BuildProfile::Developer, false, false) => Ok(SourceAdmission::Fetch),
    }
}

pub fn run_fetch_if_selected(
    admission: SourceAdmission,
    mut fetch: impl FnMut() -> Result<(), String>,
) -> Result<SourceAdmission, String> {
    if admission == SourceAdmission::Fetch {
        fetch()?;
    }
    Ok(admission)
}

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> Result<(), String> {
    if bytes.is_empty() {
        return Err("unexpected:\n  SHA-256 input is empty".into());
    }

    let actual = sha256_hex(bytes);
    if actual == expected_hex {
        Ok(())
    } else {
        Err(format!("unexpected:\n  SHA-256 digest {actual}"))
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn configure_fingerprint(
    target: &str,
    profile: &str,
    source_sha256: &str,
    program: &str,
    args: &[String],
    components: &[String],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"solstone-ffmpeg-configure-fingerprint-v2");
    fingerprint_field(&mut hasher, target);
    fingerprint_field(&mut hasher, profile);
    fingerprint_field(&mut hasher, source_sha256);
    fingerprint_field(&mut hasher, program);
    hasher.update((args.len() as u64).to_be_bytes());
    for arg in args {
        fingerprint_field(&mut hasher, arg);
    }
    hasher.update((components.len() as u64).to_be_bytes());
    for component in components {
        fingerprint_field(&mut hasher, component);
    }
    format!("{:x}", hasher.finalize())
}

fn fingerprint_field(hasher: &mut Sha256, value: &str) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value.as_bytes());
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigureReceipt {
    pub target: String,
    pub profile: String,
    pub source_sha256: String,
    pub program: String,
    pub args: Vec<String>,
    pub components: Vec<String>,
    pub fingerprint: String,
}

impl ConfigureReceipt {
    pub fn new(
        target: &str,
        profile: &str,
        source_sha256: &str,
        program: &str,
        args: &[String],
        components: &[String],
    ) -> Self {
        Self {
            target: target.to_owned(),
            profile: profile.to_owned(),
            source_sha256: source_sha256.to_owned(),
            program: program.to_owned(),
            args: args.to_vec(),
            components: components.to_vec(),
            fingerprint: configure_fingerprint(
                target,
                profile,
                source_sha256,
                program,
                args,
                components,
            ),
        }
    }

    pub fn filename(&self) -> Result<String, String> {
        configure_receipt_filename(&self.target, &self.fingerprint)
    }

    pub fn serialize(&self) -> Result<String, String> {
        self.validate()?;
        let mut text = String::from("version=2\n");
        append_line(&mut text, "target", &self.target)?;
        append_line(&mut text, "profile", &self.profile)?;
        append_line(&mut text, "source_sha256", &self.source_sha256)?;
        append_line(&mut text, "program", &self.program)?;
        for arg in &self.args {
            append_line(&mut text, "arg", arg)?;
        }
        for component in &self.components {
            append_line(&mut text, "component", component)?;
        }
        append_line(&mut text, "fingerprint", &self.fingerprint)?;
        Ok(text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut version = None;
        let mut target = None;
        let mut profile = None;
        let mut source_sha256 = None;
        let mut program = None;
        let mut args = Vec::new();
        let mut components = Vec::new();
        let mut fingerprint = None;
        for line in text.split_terminator('\n') {
            let (key, value) = parse_line(line)?;
            match key {
                "version" => set_once(&mut version, key, value)?,
                "target" => set_once(&mut target, key, value)?,
                "profile" => set_once(&mut profile, key, value)?,
                "source_sha256" => set_once(&mut source_sha256, key, value)?,
                "program" => set_once(&mut program, key, value)?,
                "arg" => args.push(value.to_owned()),
                "component" => components.push(value.to_owned()),
                "fingerprint" => set_once(&mut fingerprint, key, value)?,
                _ => return Err(format!("unexpected:\n  configure receipt key {key}")),
            }
        }
        if version.as_deref() != Some("2") {
            return Err("unexpected:\n  configure receipt version".into());
        }
        let receipt = Self {
            target: required_record_field(target, "target")?,
            profile: required_record_field(profile, "profile")?,
            source_sha256: required_record_field(source_sha256, "source_sha256")?,
            program: required_record_field(program, "program")?,
            args,
            components,
            fingerprint: required_record_field(fingerprint, "fingerprint")?,
        };
        receipt.validate()?;
        if receipt.serialize()? != text {
            return Err("unexpected:\n  non-canonical configure receipt".into());
        }
        Ok(receipt)
    }

    fn validate(&self) -> Result<(), String> {
        for (key, value) in [
            ("target", &self.target),
            ("profile", &self.profile),
            ("source_sha256", &self.source_sha256),
            ("program", &self.program),
            ("fingerprint", &self.fingerprint),
        ] {
            validate_line_value(key, value)?;
        }
        for arg in &self.args {
            validate_line_value("arg", arg)?;
        }
        validate_component_inventory(&self.components)?;
        let expected = configure_fingerprint(
            &self.target,
            &self.profile,
            &self.source_sha256,
            &self.program,
            &self.args,
            &self.components,
        );
        if self.fingerprint != expected {
            return Err("unexpected:\n  configure receipt fingerprint".into());
        }
        self.filename()?;
        Ok(())
    }
}

pub fn configure_receipt_filename(target: &str, fingerprint: &str) -> Result<String, String> {
    if target.is_empty()
        || !target
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(format!("unexpected:\n  configure receipt target {target}"));
    }
    if fingerprint.len() != 64
        || !fingerprint
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err("unexpected:\n  configure receipt fingerprint filename".into());
    }
    Ok(format!("configure-{target}-{fingerprint}.v2"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredConfigureReceipt {
    pub receipt: ConfigureReceipt,
    pub content_sha256: String,
}

pub fn write_configure_receipt(
    evidence_dir: &Path,
    receipt: &ConfigureReceipt,
) -> Result<StoredConfigureReceipt, String> {
    let filename = receipt.filename()?;
    let content = receipt.serialize()?;
    let expected_sha256 = sha256_hex(content.as_bytes());
    fs::create_dir_all(evidence_dir).map_err(|error| error.to_string())?;
    let path = evidence_dir.join(&filename);
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => file
            .write_all(content.as_bytes())
            .map_err(|error| error.to_string())?,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let stored = read_configure_receipt(evidence_dir, &filename)?;
            if stored.receipt != *receipt || stored.content_sha256 != expected_sha256 {
                return Err("unexpected:\n  conflicting configure receipt".into());
            }
            return Ok(stored);
        }
        Err(error) => return Err(error.to_string()),
    }
    read_configure_receipt(evidence_dir, &filename)
}

pub fn read_configure_receipt(
    evidence_dir: &Path,
    filename: &str,
) -> Result<StoredConfigureReceipt, String> {
    validate_filename(filename)?;
    let content =
        fs::read_to_string(evidence_dir.join(filename)).map_err(|error| error.to_string())?;
    let receipt = ConfigureReceipt::parse(&content)?;
    if receipt.filename()? != filename {
        return Err("unexpected:\n  configure receipt filename".into());
    }
    Ok(StoredConfigureReceipt {
        receipt,
        content_sha256: sha256_hex(content.as_bytes()),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigureRunRecord {
    pub run_id: String,
    pub target: String,
    pub profile: String,
    pub source_sha256: String,
    pub fingerprint: String,
    pub configure_executed: bool,
    pub receipt_filename: String,
    pub receipt_sha256: String,
}

impl ConfigureRunRecord {
    pub fn new(
        run_id: &str,
        receipt: &StoredConfigureReceipt,
        configure_executed: bool,
    ) -> Result<Self, String> {
        Ok(Self {
            run_id: run_id.to_owned(),
            target: receipt.receipt.target.clone(),
            profile: receipt.receipt.profile.clone(),
            source_sha256: receipt.receipt.source_sha256.clone(),
            fingerprint: receipt.receipt.fingerprint.clone(),
            configure_executed,
            receipt_filename: receipt.receipt.filename()?,
            receipt_sha256: receipt.content_sha256.clone(),
        })
    }

    pub fn serialize(&self) -> Result<String, String> {
        self.validate()?;
        let mut text = String::from("version=1\n");
        append_line(&mut text, "run_id", &self.run_id)?;
        append_line(&mut text, "target", &self.target)?;
        append_line(&mut text, "profile", &self.profile)?;
        append_line(&mut text, "source_sha256", &self.source_sha256)?;
        append_line(&mut text, "fingerprint", &self.fingerprint)?;
        append_line(
            &mut text,
            "configure_executed",
            if self.configure_executed {
                "true"
            } else {
                "false"
            },
        )?;
        append_line(&mut text, "receipt_filename", &self.receipt_filename)?;
        append_line(&mut text, "receipt_sha256", &self.receipt_sha256)?;
        Ok(text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut version = None;
        let mut run_id = None;
        let mut target = None;
        let mut profile = None;
        let mut source_sha256 = None;
        let mut fingerprint = None;
        let mut configure_executed = None;
        let mut receipt_filename = None;
        let mut receipt_sha256 = None;
        for line in text.split_terminator('\n') {
            let (key, value) = parse_line(line)?;
            match key {
                "version" => set_once(&mut version, key, value)?,
                "run_id" => set_once(&mut run_id, key, value)?,
                "target" => set_once(&mut target, key, value)?,
                "profile" => set_once(&mut profile, key, value)?,
                "source_sha256" => set_once(&mut source_sha256, key, value)?,
                "fingerprint" => set_once(&mut fingerprint, key, value)?,
                "configure_executed" => set_once(&mut configure_executed, key, value)?,
                "receipt_filename" => set_once(&mut receipt_filename, key, value)?,
                "receipt_sha256" => set_once(&mut receipt_sha256, key, value)?,
                _ => return Err(format!("unexpected:\n  configure run record key {key}")),
            }
        }
        if version.as_deref() != Some("1") {
            return Err("unexpected:\n  configure run record version".into());
        }
        let configure_executed =
            match required_record_field(configure_executed, "configure_executed")?.as_str() {
                "true" => true,
                "false" => false,
                value => return Err(format!("unexpected:\n  configure_executed {value}")),
            };
        let record = Self {
            run_id: required_record_field(run_id, "run_id")?,
            target: required_record_field(target, "target")?,
            profile: required_record_field(profile, "profile")?,
            source_sha256: required_record_field(source_sha256, "source_sha256")?,
            fingerprint: required_record_field(fingerprint, "fingerprint")?,
            configure_executed,
            receipt_filename: required_record_field(receipt_filename, "receipt_filename")?,
            receipt_sha256: required_record_field(receipt_sha256, "receipt_sha256")?,
        };
        record.validate()?;
        if record.serialize()? != text {
            return Err("unexpected:\n  non-canonical configure run record".into());
        }
        Ok(record)
    }

    fn validate(&self) -> Result<(), String> {
        for (key, value) in [
            ("run_id", &self.run_id),
            ("target", &self.target),
            ("profile", &self.profile),
            ("source_sha256", &self.source_sha256),
            ("fingerprint", &self.fingerprint),
            ("receipt_filename", &self.receipt_filename),
            ("receipt_sha256", &self.receipt_sha256),
        ] {
            validate_line_value(key, value)?;
        }
        if configure_receipt_filename(&self.target, &self.fingerprint)? != self.receipt_filename {
            return Err("unexpected:\n  configure run record receipt filename".into());
        }
        Ok(())
    }
}

pub fn write_current_run_record(
    evidence_dir: &Path,
    record: &ConfigureRunRecord,
) -> Result<PathBuf, String> {
    fs::create_dir_all(evidence_dir).map_err(|error| error.to_string())?;
    let path = evidence_dir.join("current-run.v1");
    fs::write(&path, record.serialize()?).map_err(|error| error.to_string())?;
    Ok(path)
}

pub fn read_current_run_record(evidence_dir: &Path) -> Result<ConfigureRunRecord, String> {
    let text = fs::read_to_string(evidence_dir.join("current-run.v1"))
        .map_err(|error| error.to_string())?;
    ConfigureRunRecord::parse(&text)
}

fn append_line(text: &mut String, key: &str, value: &str) -> Result<(), String> {
    validate_line_value(key, value)?;
    text.push_str(key);
    text.push('=');
    text.push_str(value);
    text.push('\n');
    Ok(())
}

fn parse_line(line: &str) -> Result<(&str, &str), String> {
    if line.is_empty() || line.contains('\r') {
        return Err("unexpected:\n  configure evidence line".into());
    }
    line.split_once('=')
        .ok_or_else(|| "unexpected:\n  configure evidence line".into())
}

fn set_once(slot: &mut Option<String>, key: &str, value: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!(
            "unexpected:\n  duplicate configure evidence key {key}"
        ));
    }
    *slot = Some(value.to_owned());
    Ok(())
}

fn required_record_field(value: Option<String>, key: &str) -> Result<String, String> {
    value.ok_or_else(|| format!("missing required:\n  configure evidence {key}"))
}

fn validate_line_value(key: &str, value: &str) -> Result<(), String> {
    if value.contains(['\n', '\r']) {
        return Err(format!(
            "unexpected:\n  configure evidence {key} contains newline"
        ));
    }
    Ok(())
}

fn validate_filename(filename: &str) -> Result<(), String> {
    let mut components = Path::new(filename).components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        return Err("unexpected:\n  configure receipt filename".into());
    }
    Ok(())
}

/// What FFmpeg's `config.h` names in place of the build's real install prefix.
/// `configure` compiles the prefix into `FFMPEG_CONFIGURATION`,
/// `FFMPEG_DATADIR` and `AVCONV_DATADIR`; the prefix is a path under the build
/// script's `OUT_DIR`, so it would otherwise ship inside every binary that keeps
/// those strings. `make install` reads the prefix from `ffbuild/config.mak`,
/// not from `config.h`, so the rewrite does not move the installed files.
pub const CONFIG_H_PREFIX_TOKEN: &str = "/ffmpeg";

/// Rewrites every occurrence of `prefix` in an FFmpeg `config.h` to
/// [`CONFIG_H_PREFIX_TOKEN`], and returns the rewritten text with the number of
/// occurrences rewritten. An occurrence matches only where the prefix ends a
/// path component. Fails if the prefix still appears afterwards.
///
/// The count means opposite things to the two callers: right after `configure`
/// a count of zero must be refused (the prefix was written in a form this does
/// not recognise), while for a `config.h` that may already have been rewritten,
/// zero means it is clean. Windows is not handled: `configure` under MSYS may
/// write the prefix in another form.
pub fn scrub_config_h_prefix(config_h: &str, prefix: &str) -> Result<(String, usize), String> {
    let prefix = prefix.trim_end_matches('/');
    if prefix.len() <= 1 {
        return Err(format!("FFmpeg prefix {prefix:?} is too short to rewrite"));
    }
    let (text, rewritten) = replace_path_prefix(config_h, prefix, CONFIG_H_PREFIX_TOKEN);
    if text.contains(prefix) {
        return Err(format!(
            "FFmpeg config.h still names its build prefix after rewriting ({prefix})"
        ));
    }
    Ok((text, rewritten))
}

fn replace_path_prefix(text: &str, prefix: &str, token: &str) -> (String, usize) {
    let mut count = 0;
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(prefix) {
        let after = &rest[at + prefix.len()..];
        out.push_str(&rest[..at]);
        let ends_component = after.chars().next().is_none_or(|next| {
            !(next.is_ascii_alphanumeric() || matches!(next, '.' | '_' | '-' | '+' | '@'))
        });
        if ends_component {
            out.push_str(token);
            count += 1;
        } else {
            out.push_str(prefix);
        }
        rest = after;
    }
    out.push_str(rest);
    (out, count)
}

#[cfg(test)]
mod config_h_scrub_tests {
    use super::*;

    const UNIX_PREFIX: &str = "/var/tmp/w/target/release/build/ffmpeg-sys-next-1/out/dist";

    fn unix_config_h() -> String {
        format!(
            "#define FFMPEG_CONFIG_H\n\
             #define FFMPEG_CONFIGURATION \"--prefix={UNIX_PREFIX} --disable-everything --enable-pic\"\n\
             #define FFMPEG_LICENSE \"LGPL version 2.1 or later\"\n\
             #define FFMPEG_DATADIR \"{UNIX_PREFIX}/share/ffmpeg\"\n\
             #define AVCONV_DATADIR \"{UNIX_PREFIX}/share/ffmpeg\"\n\
             #define CC_IDENT \"clang version 21.1.0\"\n"
        )
    }

    #[test]
    fn every_unix_prefix_occurrence_becomes_the_token() {
        let (scrubbed, count) = scrub_config_h_prefix(&unix_config_h(), UNIX_PREFIX).unwrap();
        assert_eq!(count, 3);
        assert!(!scrubbed.contains("/var/tmp"), "{scrubbed}");
        assert!(scrubbed.contains("FFMPEG_CONFIGURATION \"--prefix=/ffmpeg --disable-everything"));
        assert!(scrubbed.contains("FFMPEG_DATADIR \"/ffmpeg/share/ffmpeg\""));
        assert!(scrubbed.contains("AVCONV_DATADIR \"/ffmpeg/share/ffmpeg\""));
        let original = unix_config_h();
        for (before, after) in original.lines().zip(scrubbed.lines()) {
            if !before.contains(UNIX_PREFIX) {
                assert_eq!(before, after);
            }
        }
        assert_eq!(original.lines().count(), scrubbed.lines().count());
    }

    #[test]
    fn a_trailing_separator_on_the_prefix_does_not_matter() {
        let with_slash = format!("{UNIX_PREFIX}/");
        assert_eq!(
            scrub_config_h_prefix(&unix_config_h(), &with_slash).unwrap(),
            scrub_config_h_prefix(&unix_config_h(), UNIX_PREFIX).unwrap()
        );
    }

    #[test]
    fn a_config_h_without_the_prefix_is_unchanged() {
        let config_h = "#define FFMPEG_CONFIGURATION \"\"\n#define CC_IDENT \"clang\"\n";
        assert_eq!(
            scrub_config_h_prefix(config_h, UNIX_PREFIX).unwrap(),
            (config_h.to_owned(), 0)
        );
    }

    #[test]
    fn a_longer_sibling_path_is_not_a_match_and_fails_closed() {
        let config_h = format!("#define FFMPEG_DATADIR \"{UNIX_PREFIX}2/share\"\n");
        let error = scrub_config_h_prefix(&config_h, UNIX_PREFIX).unwrap_err();
        assert!(error.contains("still names its build prefix"), "{error}");
    }

    #[test]
    fn a_root_or_empty_prefix_is_refused() {
        assert!(scrub_config_h_prefix("x", "/").is_err());
        assert!(scrub_config_h_prefix("x", "").is_err());
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FfmpegPin {
    pub commit: String,
    pub filename: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

impl FfmpegPin {
    pub fn archive_root(&self) -> String {
        format!("FFmpeg-{}", self.commit)
    }
}

pub fn parse_ffmpeg_pin(builder_inputs_toml_text: &str) -> Result<FfmpegPin, String> {
    let mut in_ffmpeg = false;
    let mut ffmpeg_seen = false;
    let mut commit = None;
    let mut filename = None;
    let mut url = None;
    let mut sha256 = None;
    let mut size = None;

    for raw_line in builder_inputs_toml_text.lines() {
        let line = raw_line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            if line == "[ffmpeg]" {
                if ffmpeg_seen {
                    return Err("unexpected:\n  duplicate [ffmpeg] table".into());
                }
                ffmpeg_seen = true;
                in_ffmpeg = true;
            } else {
                in_ffmpeg = false;
            }
            continue;
        }
        if !in_ffmpeg || line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((key, raw_value)) = line.split_once('=') else {
            return Err(format!("unexpected:\n  ffmpeg table entry {line}"));
        };
        let key = key.trim();
        let raw_value = raw_value.trim();
        match key {
            "commit" => set_string_value(&mut commit, "commit", raw_value)?,
            "filename" => set_string_value(&mut filename, "filename", raw_value)?,
            "url" => set_string_value(&mut url, "url", raw_value)?,
            "sha256" => set_string_value(&mut sha256, "sha256", raw_value)?,
            "size" => set_size_value(&mut size, raw_value)?,
            _ => {}
        }
    }

    if !ffmpeg_seen {
        return Err("missing required:\n  [ffmpeg] table".into());
    }

    Ok(FfmpegPin {
        commit: required_field(commit, "commit")?,
        filename: required_field(filename, "filename")?,
        url: required_field(url, "url")?,
        sha256: required_field(sha256, "sha256")?,
        size: size.ok_or_else(|| "missing required:\n  ffmpeg.size".to_owned())?,
    })
}

fn set_string_value(slot: &mut Option<String>, key: &str, raw_value: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("unexpected:\n  duplicate ffmpeg.{key}"));
    }
    let Some(value) = raw_value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    else {
        return Err(format!(
            "unexpected:\n  ffmpeg.{key} must be a quoted string"
        ));
    };
    *slot = Some(value.to_owned());
    Ok(())
}

fn set_size_value(slot: &mut Option<u64>, raw_value: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err("unexpected:\n  duplicate ffmpeg.size".into());
    }
    *slot = Some(
        raw_value
            .parse()
            .map_err(|_| format!("unexpected:\n  ffmpeg.size value {raw_value}"))?,
    );
    Ok(())
}

fn required_field(value: Option<String>, key: &str) -> Result<String, String> {
    value.ok_or_else(|| format!("missing required:\n  ffmpeg.{key}"))
}

#[cfg(test)]
mod media_corpus_manifest_tests;

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    const BUILDER_INPUTS: &str = include_str!("../../../distribution/builder-inputs.toml");

    #[test]
    fn parses_cargo_profile_values_strictly() {
        assert_eq!(parse_build_profile("debug"), Ok(BuildProfile::Developer));
        assert_eq!(parse_build_profile("release"), Ok(BuildProfile::Release));

        let error = parse_build_profile("custom").unwrap_err();
        assert!(error.contains("PROFILE"));
        assert!(error.contains("custom"));
    }

    #[test]
    fn parses_cargo_debug_values_strictly() {
        assert_eq!(parse_debug_env("true"), Ok(ConfigureMode::Debug));
        assert_eq!(parse_debug_env("false"), Ok(ConfigureMode::Release));

        let error = parse_debug_env("sometimes").unwrap_err();
        assert!(error.contains("DEBUG"));
        assert!(error.contains("sometimes"));
    }

    #[test]
    fn configure_mode_arguments_match_the_selected_mode() {
        let mistyped_optimization = ["-", "0", "3"].concat();
        let debug_args = configure_mode_args(ConfigureMode::Debug, false);
        assert!(debug_args.contains(&"--enable-debug".into()));
        assert!(debug_args.contains(&"--disable-stripping".into()));
        assert!(
            !debug_args
                .iter()
                .any(|arg| arg.contains(&mistyped_optimization))
        );

        let release_args = configure_mode_args(ConfigureMode::Release, false);
        assert!(release_args.contains(&"--disable-debug".into()));
        assert!(release_args.contains(&"--enable-stripping".into()));
        assert!(release_args.iter().any(|arg| arg.contains("-O3")));
        assert!(
            !release_args
                .iter()
                .any(|arg| arg.contains(&mistyped_optimization))
        );
        assert!(release_args.contains(&"--extra-ldflags=-flto".into()));
        assert!(
            !configure_mode_args(ConfigureMode::Release, true)
                .iter()
                .any(|arg| arg == "--extra-ldflags=-flto")
        );
        let windows_release_args = configure_mode_args(ConfigureMode::Release, true);
        assert!(windows_release_args.contains(&"--extra-cflags=/O2".into()));
        assert!(
            !windows_release_args
                .iter()
                .any(|arg| arg.contains("-O3") || arg.contains("fast"))
        );
        assert!(!release_args.iter().any(|arg| arg.contains("fast-math")));
    }

    #[test]
    fn msvc_crt_configure_arg_and_choices_follow_locked_rules() {
        for feature in ["crt-static", "fxsr,crt-static,sse"] {
            let arg = msvc_crt_configure_arg(Some("msvc"), Some(feature));
            assert_eq!(arg, Some("--extra-cflags=/MT"));
            let choices = msvc_crt_choices(&[arg.unwrap().to_owned()]);
            assert_eq!(choices, [MsvcCrtChoice::Static]);
            assert!(!choices.contains(&MsvcCrtChoice::Dynamic));
            assert!(!choices.contains(&MsvcCrtChoice::Debug));
        }

        for feature in [
            None,
            Some(""),
            Some("sse"),
            Some("not-crt-static"),
            Some("crt-static-extra"),
        ] {
            let arg = msvc_crt_configure_arg(Some("msvc"), feature);
            assert_eq!(arg, Some("--extra-cflags=/MD"));
            let choices = msvc_crt_choices(&[arg.unwrap().to_owned()]);
            assert_eq!(choices, [MsvcCrtChoice::Dynamic]);
            assert!(!choices.contains(&MsvcCrtChoice::Static));
            assert!(!choices.contains(&MsvcCrtChoice::Debug));
        }

        assert_eq!(
            msvc_crt_configure_arg(Some("gnu"), Some("crt-static")),
            None
        );
        assert_eq!(msvc_crt_configure_arg(None, Some("crt-static")), None);

        let non_windows_release = configure_mode_args(ConfigureMode::Release, false);
        assert!(non_windows_release.iter().any(|arg| arg.contains("-O3")));
        assert!(non_windows_release.contains(&"--extra-ldflags=-flto".into()));
        assert!(msvc_crt_choices(&non_windows_release).is_empty());

        let mut debug_windows = configure_mode_args(ConfigureMode::Debug, true);
        assert!(!debug_windows.iter().any(|arg| arg.contains("/O2")));
        let static_arg = msvc_crt_configure_arg(Some("msvc"), Some("crt-static")).unwrap();
        debug_windows.push(static_arg.to_owned());
        assert_eq!(msvc_crt_choices(&debug_windows), [MsvcCrtChoice::Static]);

        let mut release_windows = configure_mode_args(ConfigureMode::Release, true);
        assert!(release_windows.contains(&"--extra-cflags=/O2".into()));
        assert!(msvc_crt_choices(&release_windows).is_empty());
        release_windows.push(static_arg.to_owned());
        assert_eq!(msvc_crt_choices(&release_windows), [MsvcCrtChoice::Static]);
        assert!(release_windows.contains(&"--extra-cflags=/O2".into()));
    }

    #[test]
    fn source_admission_is_independent_of_configure_mode() {
        assert_eq!(
            select_source_admission(BuildProfile::Release, true, false),
            Ok(SourceAdmission::UseArchive)
        );
        assert!(select_source_admission(BuildProfile::Release, false, false).is_err());
        assert!(select_source_admission(BuildProfile::Release, false, true).is_err());
        assert_eq!(
            select_source_admission(BuildProfile::Developer, true, false),
            Ok(SourceAdmission::UseArchive)
        );
        assert!(select_source_admission(BuildProfile::Developer, false, true).is_err());
        assert_eq!(
            select_source_admission(BuildProfile::Developer, false, false),
            Ok(SourceAdmission::Fetch)
        );
    }

    #[test]
    fn fetch_seam_only_runs_for_selected_fetches() {
        let mut called = false;
        let release_result =
            select_source_admission(BuildProfile::Release, false, false).and_then(|admission| {
                run_fetch_if_selected(admission, || {
                    called = true;
                    Ok(())
                })
            });
        assert!(release_result.is_err());
        assert!(!called);

        let offline_result = select_source_admission(BuildProfile::Developer, false, true)
            .and_then(|admission| {
                run_fetch_if_selected(admission, || {
                    called = true;
                    Ok(())
                })
            });
        assert!(offline_result.is_err());
        assert!(!called);

        let fetch_result =
            select_source_admission(BuildProfile::Developer, false, false).and_then(|admission| {
                run_fetch_if_selected(admission, || {
                    called = true;
                    Ok(())
                })
            });
        assert_eq!(fetch_result, Ok(SourceAdmission::Fetch));
        assert!(called);
    }

    #[test]
    fn sha256_verification_refuses_empty_and_mismatched_inputs() {
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(verify_sha256(b"abc", expected), Ok(()));

        let mismatch = verify_sha256(b"abc", "0").unwrap_err();
        assert!(mismatch.contains("SHA-256 digest"));

        let empty = verify_sha256(b"", expected).unwrap_err();
        assert!(empty.contains("empty"));
    }

    #[test]
    fn parses_the_checked_in_ffmpeg_pin_table() {
        let pin = parse_ffmpeg_pin(BUILDER_INPUTS).unwrap();
        assert!(!pin.commit.is_empty());
        assert_eq!(pin.filename, format!("FFmpeg-{}.tar.gz", pin.commit));
        assert_eq!(
            pin.url,
            format!(
                "https://github.com/FFmpeg/FFmpeg/archive/{}.tar.gz",
                pin.commit
            )
        );
        assert_eq!(pin.sha256.len(), 64);
        // ⛔ Not the pinned byte count: that moves with the pin and is verified
        // against the table at fetch time.
        assert_ne!(pin.size, 0);
        assert_eq!(pin.archive_root(), format!("FFmpeg-{}", pin.commit));
    }

    #[test]
    fn rejects_ffmpeg_pin_missing_a_required_key() {
        let missing_size = r#"
[ffmpeg]
commit = "commit"
filename = "archive.tar.gz"
url = "https://example.invalid/archive.tar.gz"
sha256 = "digest"
"#;
        let error = parse_ffmpeg_pin(missing_size).unwrap_err();
        assert!(error.contains("ffmpeg.size"));
    }

    fn receipt(args: &[&str]) -> ConfigureReceipt {
        ConfigureReceipt::new(
            "x86_64-unknown-linux-gnu",
            "release",
            &"a".repeat(64),
            "/source/configure",
            &args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
            &["CONFIG_TEST_COMPONENT".to_owned()],
        )
    }

    fn evidence_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        PathBuf::from("/var/tmp").join(format!(
            "solstone-ffmpeg-build-support-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn configure_fingerprint_binds_every_field_without_boundary_collisions() {
        let args = vec!["a".to_owned(), "bc".to_owned()];
        let components = vec!["CONFIG_ONE".to_owned()];
        let fingerprint = configure_fingerprint(
            "target",
            "release",
            "source",
            "configure",
            &args,
            &components,
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint("target", "debug", "source", "configure", &args, &components)
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint(
                "other-target",
                "release",
                "source",
                "configure",
                &args,
                &components
            )
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint(
                "target",
                "release",
                "other-source",
                "configure",
                &args,
                &components
            )
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint(
                "target",
                "release",
                "source",
                "other-configure",
                &args,
                &components
            )
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint(
                "target",
                "release",
                "source",
                "configure",
                &["ab".to_owned(), "c".to_owned()],
                &components
            )
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint(
                "target",
                "release",
                "source",
                "configure",
                &["a".to_owned(), "bd".to_owned()],
                &components
            )
        );
        assert_ne!(
            fingerprint,
            configure_fingerprint(
                "target",
                "release",
                "source",
                "configure",
                &args,
                &["CONFIG_OTHER".to_owned()]
            )
        );
    }

    #[test]
    fn configure_receipts_round_trip_and_use_content_addressed_filenames() {
        let first = receipt(&["--disable-debug"]);
        let second = receipt(&["--enable-debug"]);
        assert_ne!(first.fingerprint, second.fingerprint);
        assert_ne!(first.filename().unwrap(), second.filename().unwrap());

        let dir = evidence_dir("receipt");
        let stored = write_configure_receipt(&dir, &first).unwrap();
        assert_eq!(stored.receipt, first);
        let reread = read_configure_receipt(&dir, &stored.receipt.filename().unwrap()).unwrap();
        assert_eq!(reread, stored);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn configure_receipt_rejects_a_tampered_fingerprint_binding() {
        let receipt = receipt(&["--disable-debug"]);
        let tampered = receipt
            .serialize()
            .unwrap()
            .replace("arg=--disable-debug", "arg=--enable-debug");
        let dir = evidence_dir("tampered-receipt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(receipt.filename().unwrap()), tampered).unwrap();
        let error = read_configure_receipt(&dir, &receipt.filename().unwrap()).unwrap_err();
        assert!(error.contains("fingerprint"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn configure_run_records_round_trip_with_receipt_digest() {
        let dir = evidence_dir("run-record");
        let stored = write_configure_receipt(&dir, &receipt(&["--disable-debug"])).unwrap();
        let record = ConfigureRunRecord::new("run-1", &stored, false).unwrap();
        write_current_run_record(&dir, &record).unwrap();
        assert_eq!(read_current_run_record(&dir).unwrap(), record);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn controlled_component_policy_is_complete_and_rejects_widening() {
        let args = controlled_component_args()
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect::<Vec<_>>();
        assert_eq!(validate_controlled_component_args(&args), Ok(()));
        assert_eq!(
            validate_controlled_component_inventory(
                &controlled_component_inventory()
                    .iter()
                    .map(|component| (*component).to_owned())
                    .collect::<Vec<_>>()
            ),
            Ok(())
        );
        let video_args = controlled_component_args_for_audio_remux(false)
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect::<Vec<_>>();
        assert_eq!(validate_controlled_component_args(&video_args), Ok(()));
        assert_eq!(
            validate_controlled_component_inventory(
                &VIDEO_DECODE_COMPONENT_INVENTORY
                    .iter()
                    .map(|component| (*component).to_owned())
                    .collect::<Vec<_>>()
            ),
            Ok(())
        );

        let mut widened = args;
        widened.push("--enable-decoder=hevc".to_owned());
        assert!(validate_controlled_component_args(&widened).is_err());
        let mut disabled = controlled_component_args()
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect::<Vec<_>>();
        disabled.push("--disable-decoder=h264".to_owned());
        assert!(validate_controlled_component_args(&disabled).is_err());
    }

    #[test]
    fn windows_arm64_policy_preserves_components_and_separates_legacy_admission() {
        let tool_args = windows_arm64_configure_args(&WindowsArm64Tools {
            compiler: "C:/tools/llvm/clang-cl.exe",
            assembler: "C:/tools/proxies/arm-as.exe",
            linker: "C:/tools/proxies/arm-link.exe",
            librarian: "C:/tools/proxies/arm-lib.exe",
            dumpbin: "C:/tools/proxies/arm-nm.exe",
            host_compiler: "C:/tools/proxies/host-cc.exe",
        })
        .unwrap();
        for audio_remux in [false, true] {
            let mut args = controlled_component_args_for_audio_remux(audio_remux)
                .iter()
                .map(|arg| (*arg).to_owned())
                .collect::<Vec<_>>();
            args.extend(tool_args.clone());
            args.extend(
                [
                    "--toolchain=msvc",
                    "--extra-cflags=/MT",
                    "--extra-cflags=/O2",
                    "--disable-debug",
                ]
                .map(str::to_owned),
            );
            assert!(
                validate_controlled_component_args_for_target(&args, WINDOWS_ARM64_TARGET).is_ok()
            );
            assert!(validate_controlled_component_args(&args).is_err());
            assert!(
                validate_controlled_component_args_for_target(&args, "x86_64-pc-windows-msvc")
                    .is_err()
            );
            for extra in [
                "--disable-asm",
                "--disable-inline-asm",
                "--disable-neon",
                "--disable-x86asm",
                "--extra-cflags=/MD",
                "--extra-cflags=--target=x86_64-pc-windows-msvc",
                "--cross-prefix=clang-",
                "--arch=x86_64",
                "--host-ld=C:/foreign/cc.exe",
                "--enable-network",
                "--enable-decoder=hevc",
            ] {
                let mut changed = args.clone();
                changed.push(extra.into());
                assert!(
                    validate_controlled_component_args_for_target(&changed, WINDOWS_ARM64_TARGET)
                        .is_err(),
                    "accepted {extra}"
                );
            }
            for key in ["--cc=", "--as=", "--host-cc="] {
                let mut changed = args.clone();
                let arg = changed.iter_mut().find(|arg| arg.starts_with(key)).unwrap();
                *arg = if key == "--host-cc=" {
                    "--host-cc=C:/tools/../foreign.exe".into()
                } else {
                    arg.replace("aarch64-pc-windows-msvc", "arm64ec-pc-windows-msvc")
                };
                assert!(
                    validate_controlled_component_args_for_target(&changed, WINDOWS_ARM64_TARGET)
                        .is_err()
                );
            }
            for (from, to) in [
                ("/arm-as.exe", "/clang.exe"),
                ("/arm-link.exe", "/host-cc.exe"),
                ("/arm-lib.exe", "/arm-link.exe"),
                ("/arm-nm.exe", "/arm-lib.exe"),
                ("/host-cc.exe", "/clang-cl.exe"),
            ] {
                let changed = args
                    .iter()
                    .map(|arg| arg.replace(from, to))
                    .collect::<Vec<_>>();
                assert!(
                    validate_controlled_component_args_for_target(&changed, WINDOWS_ARM64_TARGET)
                        .is_err()
                );
            }
        }
    }

    #[test]
    fn windows_arm64_tool_commands_reject_shell_and_relative_paths() {
        assert_eq!(
            windows_arm64_tool_path("C:\\tools\\clang.exe").unwrap(),
            "C:/tools/clang.exe"
        );
        assert!(windows_arm64_tool_path("/c/tools/clang.exe").is_ok());
        for bad in [
            "clang.exe",
            "/usr/bin/clang.exe",
            "C:/tools/../clang.exe",
            "C:/Program Files/clang.exe",
            "C:/tools/clang.exe;foreign",
            "C:/tools/$(foreign).exe",
            "C:/tools/clang.exe --target=x86_64",
            "C:/tools//clang.exe",
            "C:/tools/a:stream.exe",
        ] {
            assert!(windows_arm64_tool_path(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn component_inventory_parser_refuses_malformed_or_duplicate_entries() {
        let parsed = parse_component_inventory(
            "#define CONFIG_MOV_DEMUXER 1\n#define CONFIG_AAC_DECODER 1\n#define CONFIG_UNUSED 0\n",
        )
        .unwrap();
        assert_eq!(
            parsed,
            vec![
                "CONFIG_AAC_DECODER".to_owned(),
                "CONFIG_MOV_DEMUXER".to_owned()
            ]
        );
        assert!(parse_component_inventory("#define CONFIG_AAC_DECODER yes\n").is_err());
        assert!(
            parse_component_inventory(
                "#define CONFIG_AAC_DECODER 1\n#define CONFIG_AAC_DECODER 1\n"
            )
            .is_err()
        );
    }
}
