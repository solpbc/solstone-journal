// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The FFmpeg build provenance a Linux or macOS release tree carries at
//! `share/provenance/ffmpeg/build.json`: the pinned source, each FFmpeg build's
//! configure contract, component inventory, configuring compiler and library
//! digests, the toolchain that linked each lane, and the shipped binaries that
//! carry each build.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use solstone_core_ffmpeg_build_support::{
    EVIDENCE_DIR, FfmpegPin, read_configure_receipt, read_current_run_record,
};

use super::ProduceError;
use crate::digest::sha256_hex;
use crate::select::ArtifactId;

/// Where produce writes the file inside its fresh checkout; an ignored path, so
/// a produce that did not write it fails the inventory's stage read.
pub const SOURCE: &str = "target/ffmpeg-provenance/build.json";
pub const SCHEMA: &str = "solstone.ffmpeg-build-provenance.v1";

const AUDIO_REMUX: &str = "audio-remux";
const VIDEO_DECODE: &str = "video-decode";
/// Path fragments that only a host-specific absolute path carries.
const HOST_PATH_MARKERS: &[&str] = &[
    "/home/",
    "/Users/",
    "/var/tmp",
    "/tmp/",
    "/private/",
    "/root/",
];

/// One cargo invocation: the FFmpeg build-script out directories it emitted and
/// the binaries it built.
#[derive(Debug, Clone, Default)]
pub struct Invocation {
    pub triple: String,
    pub out_dirs: Vec<PathBuf>,
    pub artifacts: BTreeSet<ArtifactId>,
}

/// The toolchain one lane linked with in this run.
#[derive(Debug, Clone)]
pub struct LaneToolchain {
    pub triple: String,
    pub linked_with: BTreeMap<String, String>,
}

/// Rewrites host paths to stable tokens. The longest matching prefix wins, and a
/// prefix matches only where it ends a path component.
#[derive(Debug, Clone)]
pub struct Remap {
    prefixes: Vec<(String, String)>,
}

impl Remap {
    pub fn new(pairs: &[(&Path, &str)]) -> Self {
        let mut prefixes = Vec::new();
        for (path, token) in pairs {
            let mut forms = vec![path.to_path_buf()];
            if let Ok(canonical) = path.canonicalize() {
                forms.push(canonical);
            }
            for form in forms {
                let text = form.to_string_lossy().trim_end_matches('/').to_owned();
                if text.len() > 1 && !prefixes.iter().any(|(known, _)| known == &text) {
                    prefixes.push((text, (*token).to_owned()));
                }
            }
        }
        prefixes.sort_by(|left, right| right.0.len().cmp(&left.0.len()).then(left.cmp(right)));
        Self { prefixes }
    }

    pub fn apply(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        'scan: while let Some(first) = rest.chars().next() {
            for (prefix, token) in &self.prefixes {
                if let Some(after) = rest.strip_prefix(prefix.as_str())
                    && after
                        .chars()
                        .next()
                        .is_none_or(|next| !is_component_char(next))
                {
                    out.push_str(token);
                    rest = after;
                    continue 'scan;
                }
            }
            out.push(first);
            rest = &rest[first.len_utf8()..];
        }
        out
    }

    fn leak<'a>(&'a self, text: &str) -> Option<&'a str> {
        self.prefixes
            .iter()
            .map(|(prefix, _)| prefix.as_str())
            .chain(HOST_PATH_MARKERS.iter().copied())
            .find(|needle| text.contains(needle))
    }
}

fn is_component_char(value: char) -> bool {
    value.is_ascii_alphanumeric() || matches!(value, '.' | '_' | '-' | '+' | '@')
}

/// Every `Lavf<major>.<minor>.<micro>` ident in a binary's bytes. libavformat
/// embeds it, so a binary links FFmpeg exactly when it carries one.
pub fn lavf_idents(bytes: &[u8]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut at = 0;
    while let Some(offset) = find(&bytes[at..], b"Lavf") {
        let start = at + offset;
        let mut end = start + 4;
        let mut groups = 0;
        loop {
            let digits = bytes[end..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
            if digits == 0 {
                break;
            }
            end += digits;
            groups += 1;
            if groups == 3 || bytes.get(end) != Some(&b'.') {
                break;
            }
            end += 1;
        }
        if groups == 3 {
            found.insert(String::from_utf8_lossy(&bytes[start..end]).into_owned());
        }
        at = start + 4;
    }
    found
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// What one FFmpeg build-script out directory holds, read independently of cargo.
#[derive(Debug, Clone)]
pub struct FfmpegBuild {
    pub triple: String,
    pub role: &'static str,
    pub lavf_ident: String,
    pub configure_executed: bool,
    pub record: Value,
}

fn provenance_error(detail: impl std::fmt::Display) -> ProduceError {
    ProduceError::new(format!("incomplete FFmpeg build provenance:\n  {detail}"))
}

pub fn read_build(
    out_dir: &Path,
    triple: &str,
    pin: &FfmpegPin,
) -> Result<FfmpegBuild, ProduceError> {
    let evidence = out_dir.join(EVIDENCE_DIR);
    let record = read_current_run_record(&evidence).map_err(provenance_error)?;
    let stored =
        read_configure_receipt(&evidence, &record.receipt_filename).map_err(provenance_error)?;
    let receipt = stored.receipt;
    if receipt.source_sha256 != pin.sha256 {
        return Err(provenance_error(format!(
            "FFmpeg build for {triple} configured source {} but the pinned source is {}",
            receipt.source_sha256, pin.sha256
        )));
    }
    let role = if receipt.components.iter().any(|c| c == "CONFIG_OPUS_MUXER") {
        AUDIO_REMUX
    } else {
        VIDEO_DECODE
    };
    let source = source_tree(out_dir)?;
    let config_h = fs::read_to_string(source.join("config.h")).map_err(|error| {
        provenance_error(format!("{}: {error}", source.join("config.h").display()))
    })?;
    let cc_ident = define_value(&config_h, "CC_IDENT")
        .ok_or_else(|| provenance_error(format!("no CC_IDENT in the {triple} FFmpeg config.h")))?;
    let config_mak = fs::read_to_string(source.join("ffbuild/config.mak")).map_err(|error| {
        provenance_error(format!(
            "{}: {error}",
            source.join("ffbuild/config.mak").display()
        ))
    })?;
    let mut configured_with = BTreeMap::from([("cc_ident".to_owned(), cc_ident)]);
    for key in ["CC", "LD", "AR"] {
        let value = make_value(&config_mak, key).ok_or_else(|| {
            provenance_error(format!("no {key} in the {triple} FFmpeg config.mak"))
        })?;
        configured_with.insert(key.to_ascii_lowercase(), value);
    }
    let lavf_ident = lavf_header_ident(&source)?;
    let libraries = library_digests(&out_dir.join("dist/lib"), role, triple)?;
    Ok(FfmpegBuild {
        triple: triple.to_owned(),
        role,
        lavf_ident: lavf_ident.clone(),
        configure_executed: record.configure_executed,
        record: json!({
            "components": receipt.components,
            "configure": {
                "args": receipt.args,
                "fingerprint": receipt.fingerprint,
                "program": receipt.program,
                "receipt_sha256": stored.content_sha256,
            },
            "configured_with": configured_with,
            "libavformat_ident": lavf_ident,
            "libraries": libraries,
            "profile": receipt.profile,
            "role": role,
            "triple": triple,
        }),
    })
}

fn source_tree(out_dir: &Path) -> Result<PathBuf, ProduceError> {
    let mut trees = Vec::new();
    for entry in fs::read_dir(out_dir)
        .map_err(|error| provenance_error(format!("{}: {error}", out_dir.display())))?
    {
        let path = entry.map_err(provenance_error)?.path();
        let is_tree = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("ffmpeg-"))
            && path.join("config.h").is_file();
        if is_tree {
            trees.push(path);
        }
    }
    match <[PathBuf; 1]>::try_from(trees) {
        Ok([tree]) => Ok(tree),
        Err(trees) => Err(provenance_error(format!(
            "expected one configured FFmpeg source tree in {}, found {}",
            out_dir.display(),
            trees.len()
        ))),
    }
}

fn define_value(header: &str, name: &str) -> Option<String> {
    header.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("#define")?.trim_start();
        let value = rest.strip_prefix(name)?;
        if !value.starts_with(char::is_whitespace) {
            return None;
        }
        Some(value.trim().trim_matches('"').to_owned()).filter(|value| !value.is_empty())
    })
}

fn make_value(makefile: &str, name: &str) -> Option<String> {
    makefile.lines().find_map(|line| {
        let value = line.strip_prefix(name)?.strip_prefix('=')?;
        Some(value.trim().to_owned()).filter(|value| !value.is_empty())
    })
}

fn lavf_header_ident(source: &Path) -> Result<String, ProduceError> {
    let read = |name: &str| {
        let path = source.join("libavformat").join(name);
        fs::read_to_string(&path)
            .map_err(|error| provenance_error(format!("{}: {error}", path.display())))
    };
    let headers = format!("{}\n{}", read("version_major.h")?, read("version.h")?);
    let part = |name: &str| {
        define_value(&headers, name)
            .filter(|value| value.chars().all(|c| c.is_ascii_digit()))
            .ok_or_else(|| provenance_error(format!("no numeric {name} in libavformat")))
    };
    Ok(format!(
        "Lavf{}.{}.{}",
        part("LIBAVFORMAT_VERSION_MAJOR")?,
        part("LIBAVFORMAT_VERSION_MINOR")?,
        part("LIBAVFORMAT_VERSION_MICRO")?
    ))
}

fn expected_libraries(role: &str) -> &'static [&'static str] {
    if role == AUDIO_REMUX {
        &[
            "libavcodec.a",
            "libavformat.a",
            "libavutil.a",
            "libswresample.a",
            "libswscale.a",
        ]
    } else {
        &[
            "libavcodec.a",
            "libavformat.a",
            "libavutil.a",
            "libswscale.a",
        ]
    }
}

fn library_digests(lib_dir: &Path, role: &str, triple: &str) -> Result<Vec<Value>, ProduceError> {
    let mut libraries = BTreeMap::new();
    if let Ok(entries) = fs::read_dir(lib_dir) {
        for entry in entries {
            let path = entry.map_err(provenance_error)?.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if name.ends_with(".a") {
                let bytes = fs::read(&path).map_err(provenance_error)?;
                libraries.insert(
                    name.to_owned(),
                    json!({
                        "bytes": bytes.len(),
                        "name": name,
                        "sha256": sha256_hex(&bytes),
                    }),
                );
            }
        }
    }
    for expected in expected_libraries(role) {
        if !libraries.contains_key(*expected) {
            return Err(provenance_error(format!(
                "the {role} FFmpeg build for {triple} has no {expected}"
            )));
        }
    }
    Ok(libraries.into_values().collect())
}

/// The toolchain that linked a lane: `rustc -vV`, and the lane's own linker identity.
pub fn lane_toolchain(
    triple: &str,
    vars: &BTreeMap<String, String>,
    zig: Option<&Path>,
) -> Result<LaneToolchain, ProduceError> {
    let mut linked_with = BTreeMap::new();
    let rustc = command_text("rustc", &["-vV"])?;
    for (field, key) in [
        ("release", "rustc_release"),
        ("commit-hash", "rustc_commit"),
        ("LLVM version", "rustc_llvm"),
    ] {
        let value = rustc
            .lines()
            .find_map(|line| line.strip_prefix(field)?.strip_prefix(':'))
            .map(str::trim)
            .ok_or_else(|| provenance_error(format!("rustc -vV has no {field}")))?;
        linked_with.insert(key.to_owned(), value.to_owned());
    }
    let linker_key = format!(
        "CARGO_TARGET_{}_LINKER",
        triple.to_ascii_uppercase().replace(['-', '.'], "_")
    );
    linked_with.insert(
        "linker".to_owned(),
        vars.get(&linker_key)
            .cloned()
            .unwrap_or_else(|| "platform default".to_owned()),
    );
    match zig {
        Some(zig) => {
            let zig = zig.to_string_lossy();
            linked_with.insert(
                "zig".to_owned(),
                command_text(&zig, &["version"])?.trim().to_owned(),
            );
        }
        None => {
            let ld = command_text("ld", &["-v"])?;
            linked_with.insert(
                "ld".to_owned(),
                ld.lines().next().unwrap_or_default().trim().to_owned(),
            );
            linked_with.insert(
                "sdk".to_owned(),
                command_text("xcrun", &["--show-sdk-version"])?
                    .trim()
                    .to_owned(),
            );
        }
    }
    Ok(LaneToolchain {
        triple: triple.to_owned(),
        linked_with,
    })
}

/// Stdout, or stderr when stdout is empty (`ld -v` prints there).
fn command_text(program: &str, args: &[&str]) -> Result<String, ProduceError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| provenance_error(format!("{program}: {error}")))?;
    if !output.status.success() {
        return Err(provenance_error(format!(
            "{program} {} failed",
            args.join(" ")
        )));
    }
    let text = if output.stdout.is_empty() {
        output.stderr
    } else {
        output.stdout
    };
    Ok(String::from_utf8_lossy(&text).into_owned())
}

pub struct Inputs<'a> {
    pub target_id: &'a str,
    pub commit: &'a str,
    pub cargo_lock_sha256: &'a str,
    pub pin: &'a FfmpegPin,
    pub invocations: &'a [Invocation],
    pub lanes: &'a [LaneToolchain],
    pub artifacts: &'a BTreeMap<ArtifactId, PathBuf>,
    pub remap: &'a Remap,
}

#[derive(Debug)]
pub struct Provenance {
    pub document: Vec<u8>,
    /// Shipped binary names that carry an FFmpeg build.
    pub outputs: BTreeSet<String>,
}

/// Binds every shipped binary to the FFmpeg build it carries and renders the file.
/// Fails when an invocation emitted more than one FFmpeg build, a binary carries
/// FFmpeg its invocation did not build or a different libavformat than it built,
/// or a build is carried by no binary.
pub fn assemble(
    inputs: &Inputs<'_>,
    read: impl Fn(&Path, &str) -> Result<FfmpegBuild, ProduceError>,
) -> Result<Provenance, ProduceError> {
    let mut builds: BTreeMap<PathBuf, (FfmpegBuild, BTreeMap<String, Value>)> = BTreeMap::new();
    for invocation in inputs.invocations {
        if invocation.out_dirs.len() > 1 {
            return Err(provenance_error(format!(
                "one {} cargo invocation emitted {} FFmpeg builds",
                invocation.triple,
                invocation.out_dirs.len()
            )));
        }
        for out_dir in &invocation.out_dirs {
            if !builds.contains_key(out_dir) {
                let build = read(out_dir, &invocation.triple)?;
                println!(
                    "ffmpeg build {} {}: configure executed={}",
                    build.triple, build.role, build.configure_executed
                );
                builds.insert(out_dir.clone(), (build, BTreeMap::new()));
            }
        }
    }
    let mut outputs = BTreeSet::new();
    for (artifact, path) in inputs.artifacts {
        let bytes = fs::read(path)
            .map_err(|error| provenance_error(format!("{}: {error}", path.display())))?;
        let idents = lavf_idents(&bytes);
        let Some(ident) = idents.iter().next() else {
            continue;
        };
        if idents.len() > 1 {
            return Err(provenance_error(format!(
                "{} carries more than one libavformat: {idents:?}",
                artifact.bin
            )));
        }
        let out_dir = inputs
            .invocations
            .iter()
            .find(|invocation| invocation.artifacts.contains(artifact))
            .and_then(|invocation| invocation.out_dirs.first())
            .ok_or_else(|| {
                provenance_error(format!(
                    "{} carries {ident} but the cargo invocation that built it emitted no FFmpeg build",
                    artifact.bin
                ))
            })?;
        let (build, carried) = builds.get_mut(out_dir).ok_or_else(|| {
            provenance_error(format!("{} has no FFmpeg build record", artifact.bin))
        })?;
        if &build.lavf_ident != ident {
            return Err(provenance_error(format!(
                "{} carries {ident} but its FFmpeg build defines {}",
                artifact.bin, build.lavf_ident
            )));
        }
        carried.insert(
            artifact.bin.clone(),
            json!({"bytes": bytes.len(), "name": artifact.bin, "sha256": sha256_hex(&bytes)}),
        );
        outputs.insert(artifact.bin.clone());
    }
    let mut rendered = Vec::new();
    for (build, carried) in builds.into_values() {
        if carried.is_empty() {
            return Err(provenance_error(format!(
                "the {} {} FFmpeg build is carried by no shipped binary",
                build.triple, build.role
            )));
        }
        let mut record = build.record;
        record["outputs"] = Value::Array(carried.into_values().collect());
        rendered.push(record);
    }
    let mut document = json!({
        "builds": rendered,
        "lanes": inputs.lanes.iter().map(|lane| json!({
            "linked_with": lane.linked_with,
            "triple": lane.triple,
        })).collect::<Vec<_>>(),
        "notes": [
            "configure.fingerprint and configure.receipt_sha256 are computed over the arguments before host paths were rewritten",
            "configured_with is the compiler that configured these libraries; linked_with is the toolchain that linked this run, and a warm build cache can make them differ",
            "outputs are the binaries as selected for staging, before any platform signing",
            "host paths are rewritten: /source is the checkout, /target the cargo target directory, /rustc the Rust sysroot, /work the produce work directory, ~ the home directory",
            "config.h had its --prefix rewritten to /ffmpeg before compiling, so the libraries' configuration string reads --prefix=/ffmpeg while configure.args keep the real prefix",
        ],
        "product": {"cargo_lock_sha256": inputs.cargo_lock_sha256, "commit": inputs.commit},
        "schema": SCHEMA,
        "source": {
            "bytes": inputs.pin.size,
            "commit": inputs.pin.commit,
            "sha256": inputs.pin.sha256,
            "url": inputs.pin.url,
        },
        "target": inputs.target_id,
    });
    sort_builds(&mut document);
    remap_strings(&mut document, inputs.remap, "")?;
    let mut text = serde_json::to_vec_pretty(&sort_keys(document)).map_err(provenance_error)?;
    text.push(b'\n');
    Ok(Provenance {
        document: text,
        outputs,
    })
}

fn sort_builds(document: &mut Value) {
    if let Some(builds) = document["builds"].as_array_mut() {
        builds.sort_by_key(|build| (build["triple"].to_string(), build["role"].to_string()));
    }
    if let Some(lanes) = document["lanes"].as_array_mut() {
        lanes.sort_by_key(|lane| lane["triple"].to_string());
    }
}

fn sort_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> = map
                .into_iter()
                .map(|(key, value)| (key, sort_keys(value)))
                .collect();
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sort_keys).collect()),
        other => other,
    }
}

fn remap_strings(value: &mut Value, remap: &Remap, at: &str) -> Result<(), ProduceError> {
    match value {
        Value::String(text) => {
            let rewritten = remap.apply(text);
            if let Some(leak) = remap.leak(&rewritten) {
                return Err(provenance_error(format!(
                    "{at} still names a host path ({leak}) after rewriting: {rewritten}"
                )));
            }
            *text = rewritten;
        }
        Value::Array(items) => {
            for (index, item) in items.iter_mut().enumerate() {
                remap_strings(item, remap, &format!("{at}[{index}]"))?;
            }
        }
        Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                remap_strings(item, remap, &format!("{at}.{key}"))?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// A staged `bin/` file that carries FFmpeg must be one the provenance names.
pub fn require_named_outputs<'a>(
    staged: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    outputs: &BTreeSet<String>,
) -> Result<(), ProduceError> {
    for (dest, bytes) in staged {
        let Some(name) = dest.strip_prefix("bin/") else {
            continue;
        };
        if !lavf_idents(bytes).is_empty() && !outputs.contains(name) {
            return Err(provenance_error(format!(
                "staged {dest} carries FFmpeg but the provenance does not name it"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
