// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub const MAX_BUILD_INPUTS_BYTES: u64 = 1024 * 1024 - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Name {
    #[serde(rename = "SOLSTONE_MICROSOFT_CLIENT_ID")]
    Microsoft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicInput {
    name: Name,
    value: String,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "SCREAMING_SNAKE_CASE")]
struct Config {
    #[serde(default, deserialize_with = "public_id")]
    solstone_microsoft_client_id: Option<String>,
    #[serde(default)]
    solstone_microsoft_sign_in_offered: bool,
}

// Only omission means unconfigured. An explicit null is not a client ID.
fn public_id<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Default)]
pub struct BuildInputs {
    pub(super) rows: Vec<PublicInput>,
    offers: Vec<&'static str>,
    sha256: Option<String>,
}

fn validate(rows: &[PublicInput]) -> Result<(), String> {
    if rows.windows(2).any(|pair| pair[0].name >= pair[1].name)
        || rows.iter().any(|row| {
            !(1..=256).contains(&row.value.len())
                || !row.value.bytes().all(|b| b.is_ascii_graphic())
        })
    {
        return Err(
            "expected unique, sorted public client IDs of 1 to 256 visible ASCII characters".into(),
        );
    }
    Ok(())
}

fn is_oauth_env_var(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.starts_with("SOLSTONE_")
        && (upper.contains("_CLIENT_") || upper.ends_with("_SIGN_IN_OFFERED"))
}

impl BuildInputs {
    pub fn load(path: Option<&Path>) -> Result<Self, String> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        if !path.is_absolute() {
            return Err("--build-inputs requires an absolute file path".into());
        }
        let bytes = super::windows_build::read_bounded(path, MAX_BUILD_INPUTS_BYTES)
            .map_err(|e| format!("cannot read --build-inputs: {e}"))?;
        Self::parse(&bytes)
    }

    fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.is_empty() || (bytes.len() as u64) > MAX_BUILD_INPUTS_BYTES {
            return Err("invalid public OAuth build configuration size".into());
        }
        if !bytes.trim_ascii_start().starts_with(b"{") {
            return Err("expected a public OAuth configuration object".into());
        }
        let config: Config = serde_json::from_slice(bytes)
            .map_err(|_| "invalid public OAuth build configuration")?;
        let Some(value) = config.solstone_microsoft_client_id else {
            if config.solstone_microsoft_sign_in_offered {
                return Err(
                    "SOLSTONE_MICROSOFT_SIGN_IN_OFFERED requires a public client ID".into(),
                );
            }
            return Err("--build-inputs requires SOLSTONE_MICROSOFT_CLIENT_ID".into());
        };
        let mut inputs = Self {
            rows: vec![PublicInput {
                name: Name::Microsoft,
                value,
            }],
            offers: Vec::new(),
            sha256: Some(crate::digest::sha256_hex(bytes)),
        };
        if config.solstone_microsoft_sign_in_offered {
            inputs.offers.push("SOLSTONE_MICROSOFT_SIGN_IN_OFFERED");
        }
        validate(&inputs.rows)?;
        Ok(inputs)
    }

    pub(super) fn sha256(&self) -> Option<&str> {
        self.sha256.as_deref()
    }

    pub(super) fn microsoft_sign_in_offered(&self) -> bool {
        self.offers.contains(&"SOLSTONE_MICROSOFT_SIGN_IN_OFFERED")
    }

    pub(super) fn apply_to_batch(&self, command: &mut Command, bins: &[(String, String)]) -> bool {
        let product = bins.iter().any(|(_, bin)| bin == "solstone-core");
        if product {
            self.apply(command);
        }
        product
    }

    pub(super) fn apply(&self, command: &mut Command) {
        for row in &self.rows {
            command.env(row.key(), &row.value);
        }
        for key in &self.offers {
            command.env(key, "1");
        }
    }

    // A byte match alone can be incidental (for example "MZ" in any PE file).
    // Check the email unit from this Cargo invocation on every product build,
    // including fresh cache hits and unconfigured builds.
    pub(super) fn verify_compilation(&self, messages: &str, deps: &Path) -> Result<(), String> {
        let canonical_deps = fs::canonicalize(deps).unwrap_or_else(|_| deps.to_path_buf());
        let mut matched = BTreeSet::new();
        for line in messages.lines() {
            let Ok(msg) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            if msg["reason"] != "compiler-artifact"
                || msg["target"]["name"] != "solstone_core_email"
            {
                continue;
            }
            let Some(files) = msg["filenames"].as_array() else {
                continue;
            };
            for file in files {
                let Some(file_str) = file.as_str() else {
                    continue;
                };
                let file = Path::new(file_str);
                let Some(parent) = file.parent() else {
                    continue;
                };
                let parent_matches = parent == deps
                    || fs::canonicalize(parent).ok().as_deref() == Some(canonical_deps.as_path());
                if !parent_matches {
                    continue;
                }
                let Some(stem) = file.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let stem = stem.strip_prefix("lib").unwrap_or(stem);
                let Some(hash) = stem.strip_prefix("solstone_core_email-") else {
                    continue;
                };
                if hash.len() == 16 && hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                    matched.insert(deps.join(format!("{stem}.d")));
                }
            }
        }
        let unit = match matched.len() {
            0 => return Err("missing email compiler artifact".into()),
            1 => matched.into_iter().next().unwrap(),
            _ => return Err("ambiguous email compiler artifacts".into()),
        };
        let native: PathBuf = unit.components().collect();
        let info = super::windows_build::read_bounded(&native, 1024 * 1024)?;
        self.verify_dependencies(&info)
    }

    fn verify_dependencies(&self, info: &[u8]) -> Result<(), String> {
        let lines: Vec<&[u8]> = info
            .split(|b| *b == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .collect();
        let expected_id = match self.rows.first() {
            Some(row) => format!(
                "# env-dep:{}={}",
                row.key(),
                row.value.replace('\\', "\\\\")
            ),
            None => "# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID".to_owned(),
        };
        if !lines.contains(&expected_id.as_bytes()) {
            return Err(if self.rows.is_empty() {
                "email compiler did not record unset SOLSTONE_MICROSOFT_CLIENT_ID".into()
            } else {
                "email compiler did not consume the configured Microsoft client ID".into()
            });
        }
        let expected_offer = if self.microsoft_sign_in_offered() {
            "# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1"
        } else {
            "# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED"
        };
        if !lines.contains(&expected_offer.as_bytes()) {
            return Err(if self.microsoft_sign_in_offered() {
                "email compiler did not consume SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1".into()
            } else {
                "email compiler did not record unset SOLSTONE_MICROSOFT_SIGN_IN_OFFERED".into()
            });
        }
        for line in &lines {
            let Some(rest) = line.strip_prefix(b"# env-dep:") else {
                continue;
            };
            let Some(eq) = rest.iter().position(|b| *b == b'=') else {
                continue;
            };
            let name = std::str::from_utf8(&rest[..eq]).unwrap_or("");
            if !is_oauth_env_var(name) {
                continue;
            }
            let allowed_id = !self.rows.is_empty() && *line == expected_id.as_bytes();
            let allowed_offer =
                self.microsoft_sign_in_offered() && *line == expected_offer.as_bytes();
            if !allowed_id && !allowed_offer {
                return Err(format!(
                    "email compiler consumed unexpected OAuth environment variable {name}"
                ));
            }
        }
        Ok(())
    }

    pub(super) fn verify(&self, executable: Option<&[u8]>) -> Result<(), String> {
        verify_executable(&self.rows, executable)
    }
}

impl PublicInput {
    fn key(&self) -> &'static str {
        match self.name {
            Name::Microsoft => "SOLSTONE_MICROSOFT_CLIENT_ID",
        }
    }
}

pub(crate) fn verify_executable(
    rows: &[PublicInput],
    executable: Option<&[u8]>,
) -> Result<(), String> {
    validate(rows)?;
    for row in rows {
        let bytes = executable.ok_or("missing solstone-core executable")?;
        if !bytes
            .windows(row.value.len())
            .any(|window| window == row.value.as_bytes())
        {
            return Err(format!(
                "configured {:?} client ID missing from solstone-core",
                row.name
            ));
        }
    }
    Ok(())
}

pub(super) fn cargo() -> Command {
    scrub(std::env::vars_os().map(|(key, _)| key))
}

fn scrub(keys: impl Iterator<Item = OsString>) -> Command {
    let mut command = Command::new("cargo");
    for key in keys {
        if is_oauth_env_var(&key.to_string_lossy()) {
            command.env_remove(key);
        }
    }
    command
}

pub(crate) fn write_evidence(
    dir: &Path,
    version: &str,
    target: &str,
    rows: &[PublicInput],
) -> Result<(), String> {
    validate(rows)?;
    let evidence = serde_json::json!({
        "product":solstone_core_installed_payload::PRODUCT,
        "version":version,"target":target,"build_inputs":rows,
    });
    let file = dir.join(format!(
        "solstone-journal-{version}-{target}.build-inputs.json"
    ));
    fs::write(file, format!("{evidence}\n")).map_err(|e| format!("write build inputs: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_microsoft_inputs_reach_product_commands_and_evidence() {
        let ambient = [
            "SOLSTONE_FUTURE_CLIENT_TOKEN",
            "solstone_future_sign_in_offered",
            "SOLSTONE_GMAIL_CLIENT_SECRET",
            "SOLSTONE_GMAIL_CLIENT_ID",
            "SOLSTONE_GMAIL_SIGN_IN_OFFERED",
            "SOLSTONE_MICROSOFT_CLIENT_ID",
            "SOLSTONE_MICROSOFT_SIGN_IN_OFFERED",
        ];
        let mut command = scrub(ambient.into_iter().map(OsString::from));
        assert_eq!(
            command.get_envs().filter(|(_, v)| v.is_none()).count(),
            ambient.len()
        );
        let raw = br#"{
            "SOLSTONE_MICROSOFT_CLIENT_ID":"test-ms-id",
            "SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":true
        }"#;
        let inputs = BuildInputs::parse(raw).unwrap();
        assert_eq!(
            inputs.sha256(),
            Some(crate::digest::sha256_hex(raw).as_str())
        );
        assert!(inputs.microsoft_sign_in_offered());
        let mut helper = cargo();
        assert!(!inputs.apply_to_batch(
            &mut helper,
            &[("speech".into(), "solstone-core-speakers-analyze".into())]
        ));
        assert!(helper.get_envs().all(|(_, v)| v.is_none()));
        assert!(inputs.apply_to_batch(
            &mut command,
            &[("solstone-core".into(), "solstone-core".into())]
        ));
        let env: std::collections::BTreeMap<_, _> = command
            .get_envs()
            .filter_map(|(k, v)| v.map(|v| (k.to_str().unwrap(), v.to_str().unwrap())))
            .collect();
        assert_eq!(env.len(), 2);
        assert_eq!(env["SOLSTONE_MICROSOFT_SIGN_IN_OFFERED"], "1");
        assert_eq!(env["SOLSTONE_MICROSOFT_CLIENT_ID"], "test-ms-id");
        assert!(inputs.verify(Some(b"missing")).is_err());
        inputs.verify(Some(b"prefix-test-ms-id-suffix")).unwrap();
        assert_eq!(
            serde_json::to_value(&inputs.rows).unwrap(),
            serde_json::json!([{"name":"SOLSTONE_MICROSOFT_CLIENT_ID","value":"test-ms-id"}])
        );

        let id_only =
            BuildInputs::parse(br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"test-ms-id"}"#).unwrap();
        assert!(!id_only.microsoft_sign_in_offered());
        let explicit_false = BuildInputs::parse(
            br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"test-ms-id","SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":false}"#,
        )
        .unwrap();
        assert!(!explicit_false.microsoft_sign_in_offered());
    }

    #[test]
    fn verify_dependencies_enforces_configured_and_unconfigured_id_and_offer_switch() {
        let configured_on = BuildInputs::parse(
            br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"id\\a=b","SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":true}"#,
        )
        .unwrap();
        configured_on
            .verify_dependencies(
                b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID\r\n# env-dep:SOLSTONE_GMAIL_CLIENT_SECRET\n# env-dep:SOLSTONE_GMAIL_SIGN_IN_OFFERED\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n",
            )
            .unwrap();
        // Missing/unset/wrong client ID or offer switch refused
        for bad in [
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=bx\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=true\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n".as_slice(),
        ] {
            assert!(configured_on.verify_dependencies(bad).is_err());
        }
        // Unexpected Gmail env var (including empty `=`) refused without echoing values
        for leak in [
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n# env-dep:SOLSTONE_GMAIL_CLIENT_ID=\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n# env-dep:SOLSTONE_GMAIL_CLIENT_SECRET=sentinel\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n# env-dep:SOLSTONE_GMAIL_SIGN_IN_OFFERED=1\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=id\\\\a=b\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n# env-dep:SOLSTONE_FUTURE_CLIENT_ID=sentinel\n".as_slice(),
        ] {
            let err = configured_on.verify_dependencies(leak).unwrap_err();
            assert!(!err.contains("sentinel"), "{err}");
        }

        let configured_off =
            BuildInputs::parse(br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"MZ"}"#).unwrap();
        configured_off
            .verify_dependencies(
                b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=MZ\r\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n",
            )
            .unwrap();
        for bad in [
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=MZ\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=MZx\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=MZ\n".as_slice(),
        ] {
            assert!(configured_off.verify_dependencies(bad).is_err());
        }

        let unconfigured = BuildInputs::default();
        assert_eq!(unconfigured.sha256(), None);
        assert!(!unconfigured.microsoft_sign_in_offered());
        unconfigured
            .verify_dependencies(
                b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID\n# env-dep:SOLSTONE_GMAIL_CLIENT_SECRET\n# env-dep:SOLSTONE_GMAIL_SIGN_IN_OFFERED\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n",
            )
            .unwrap();
        for bad in [
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=leak\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n".as_slice(),
        ] {
            assert!(unconfigured.verify_dependencies(bad).is_err());
        }
    }

    #[test]
    fn verify_compilation_checks_unconfigured_builds_and_canonicalizes_symlinked_deps() {
        let tmp = tempfile::tempdir().unwrap();
        let real_deps = tmp.path().join("real/deps");
        fs::create_dir_all(&real_deps).unwrap();
        let dep_file = real_deps.join("solstone_core_email-0123456789abcdef.d");
        fs::write(
            &dep_file,
            b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID\n# env-dep:SOLSTONE_GMAIL_CLIENT_SECRET\n# env-dep:SOLSTONE_GMAIL_SIGN_IN_OFFERED\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n",
        )
        .unwrap();
        let canonical_rlib = fs::canonicalize(&real_deps)
            .unwrap()
            .join("libsolstone_core_email-0123456789abcdef.rlib");
        let messages = serde_json::json!({
            "reason": "compiler-artifact",
            "target": {"name": "solstone_core_email"},
            "filenames": [canonical_rlib],
        })
        .to_string();

        let unconfigured = BuildInputs::default();
        unconfigured
            .verify_compilation(&messages, &real_deps)
            .unwrap();

        #[cfg(unix)]
        {
            let link_parent = tmp.path().join("var-link");
            std::os::unix::fs::symlink(tmp.path().join("real"), &link_parent).unwrap();
            unconfigured
                .verify_compilation(&messages, &link_parent.join("deps"))
                .unwrap();
        }

        // Absent email artifact refuses even on unconfigured builds.
        assert!(unconfigured.verify_compilation("", &real_deps).is_err());

        // Ambiguous email artifacts refuse.
        let second_rlib = fs::canonicalize(&real_deps)
            .unwrap()
            .join("libsolstone_core_email-fedcba9876543210.rlib");
        let two_messages = format!(
            "{messages}\n{}",
            serde_json::json!({
                "reason": "compiler-artifact",
                "target": {"name": "solstone_core_email"},
                "filenames": [second_rlib],
            })
        );
        assert!(
            unconfigured
                .verify_compilation(&two_messages, &real_deps)
                .is_err()
        );

        // Leaked Gmail or offer env-dep on an unconfigured build refuses.
        for bad in [
            b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID=x\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_GMAIL_SIGN_IN_OFFERED=1\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED\n".as_slice(),
            b"# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID\n# env-dep:SOLSTONE_MICROSOFT_SIGN_IN_OFFERED=1\n".as_slice(),
        ] {
            fs::write(&dep_file, bad).unwrap();
            assert!(unconfigured.verify_compilation(&messages, &real_deps).is_err());
        }
    }

    #[test]
    fn load_enforces_absolute_regular_bounded_file() {
        assert!(BuildInputs::load(Some(Path::new("relative.json"))).is_err());
        let tmp = tempfile::tempdir().unwrap();
        let valid = tmp.path().join("ms.json");
        let raw = br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"load-id","SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":true}"#;
        fs::write(&valid, raw).unwrap();
        let loaded = BuildInputs::load(Some(&valid)).unwrap();
        assert_eq!(
            loaded.sha256(),
            Some(crate::digest::sha256_hex(raw).as_str())
        );
        assert!(loaded.microsoft_sign_in_offered());

        // Empty file refused.
        let empty = tmp.path().join("empty.json");
        fs::write(&empty, b"").unwrap();
        assert!(BuildInputs::load(Some(&empty)).is_err());

        // Strictly < 1 MiB: 1048575 bytes accepted, 1048576 bytes refused.
        let max_ok = tmp.path().join("max-ok.json");
        let mut ok_bytes = br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"x"}"#.to_vec();
        ok_bytes.resize(1024 * 1024 - 1, b' ');
        fs::write(&max_ok, &ok_bytes).unwrap();
        let loaded_max = BuildInputs::load(Some(&max_ok)).unwrap();
        assert_eq!(
            loaded_max.sha256(),
            Some(crate::digest::sha256_hex(&ok_bytes).as_str())
        );

        let oversized = tmp.path().join("too-big.json");
        let mut big = br#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"x"}"#.to_vec();
        big.resize(1024 * 1024, b' ');
        fs::write(&oversized, &big).unwrap();
        assert!(BuildInputs::load(Some(&oversized)).is_err());

        #[cfg(unix)]
        {
            let link = tmp.path().join("link.json");
            std::os::unix::fs::symlink(&valid, &link).unwrap();
            assert!(BuildInputs::load(Some(&link)).is_err());
        }
    }

    #[test]
    fn refuses_invalid_and_google_inputs_without_echoing_configuration() {
        for bad in [
            r#"["fixture-id"]"#,
            r#"{}"#,
            r#"{"SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":false}"#,
            r#"{"SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":true}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":""}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":null}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"bad id"}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"x","SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":null}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"x","SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":1}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"x","SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":"true"}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"one","SOLSTONE_MICROSOFT_CLIENT_ID":"two"}"#,
            r#"{"SOLSTONE_GMAIL_CLIENT_ID":"sentinel"}"#,
            r#"{"SOLSTONE_GMAIL_CLIENT_SECRET":"sentinel"}"#,
            r#"{"SOLSTONE_GMAIL_SIGN_IN_OFFERED":true}"#,
            r#"{"SOLSTONE_GMAIL_SIGN_IN_OFFERED":false}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"ms-id","SOLSTONE_GMAIL_CLIENT_ID":"sentinel"}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"ms-id","SOLSTONE_GMAIL_CLIENT_SECRET":"sentinel"}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":"ms-id","SOLSTONE_GMAIL_SIGN_IN_OFFERED":true}"#,
        ] {
            let result = BuildInputs::parse(bad.as_bytes());
            assert!(
                result.is_err_and(|e| !e.contains("sentinel")),
                "expected refusal without echo for {bad}"
            );
        }
    }
}
