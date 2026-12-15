// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Name {
    #[serde(rename = "SOLSTONE_GMAIL_CLIENT_ID")]
    Gmail,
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
    solstone_gmail_client_id: Option<String>,
    #[serde(default, deserialize_with = "public_id")]
    solstone_microsoft_client_id: Option<String>,
    #[serde(default)]
    solstone_gmail_sign_in_offered: bool,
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

impl BuildInputs {
    pub fn load(path: Option<&Path>) -> Result<Self, String> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        if !path.is_absolute() {
            return Err("--build-inputs requires an absolute file path".into());
        }
        Self::parse(&fs::read(path).map_err(|e| format!("cannot read --build-inputs: {e}"))?)
    }

    fn parse(bytes: &[u8]) -> Result<Self, String> {
        if !bytes.trim_ascii_start().starts_with(b"{") {
            return Err("expected a public OAuth configuration object".into());
        }
        let config: Config = serde_json::from_slice(bytes)
            .map_err(|_| "invalid public OAuth build configuration")?;
        let mut inputs = Self::default();
        for (name, id, offered, switch) in [
            (
                Name::Gmail,
                config.solstone_gmail_client_id,
                config.solstone_gmail_sign_in_offered,
                "SOLSTONE_GMAIL_SIGN_IN_OFFERED",
            ),
            (
                Name::Microsoft,
                config.solstone_microsoft_client_id,
                config.solstone_microsoft_sign_in_offered,
                "SOLSTONE_MICROSOFT_SIGN_IN_OFFERED",
            ),
        ] {
            if offered {
                if id.is_none() {
                    return Err(format!("{switch} requires a public client ID"));
                }
                inputs.offers.push(switch);
            }
            if let Some(value) = id {
                inputs.rows.push(PublicInput { name, value });
            }
        }
        validate(&inputs.rows)?;
        Ok(inputs)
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
    // Check the email unit from this Cargo invocation, including fresh cache hits.
    pub(super) fn verify_compilation(&self, messages: &str, deps: &Path) -> Result<(), String> {
        if self.rows.is_empty() {
            return Ok(());
        }
        let unit = messages
            .lines()
            .find_map(|line| {
                let msg: serde_json::Value = serde_json::from_str(line).ok()?;
                if msg["reason"] != "compiler-artifact"
                    || msg["target"]["name"] != "solstone_core_email"
                {
                    return None;
                }
                msg["filenames"].as_array()?.iter().find_map(|file| {
                    let file = Path::new(file.as_str()?);
                    if file.parent()? != deps {
                        return None;
                    }
                    let stem = file.file_stem()?.to_str()?;
                    let stem = stem.strip_prefix("lib").unwrap_or(stem);
                    let hash = stem.strip_prefix("solstone_core_email-")?;
                    if hash.len() != 16 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                        return None;
                    }
                    Some(deps.join(format!("{stem}.d")))
                })
            })
            .ok_or("missing email compiler artifact")?;
        let native: PathBuf = unit.components().collect();
        let info = super::windows_build::read_bounded(&native, 1024 * 1024)?;
        self.verify_dependencies(&info)
    }

    fn verify_dependencies(&self, info: &[u8]) -> Result<(), String> {
        for row in &self.rows {
            let expected = format!(
                "# env-dep:{}={}",
                row.key(),
                row.value.replace('\\', "\\\\")
            );
            if !info
                .split(|b| *b == b'\n')
                .any(|line| line.strip_suffix(b"\r").unwrap_or(line) == expected.as_bytes())
            {
                return Err(format!(
                    "email compiler did not consume the configured {:?} client ID",
                    row.name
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
            Name::Gmail => "SOLSTONE_GMAIL_CLIENT_ID",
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
        let upper = key.to_string_lossy().to_ascii_uppercase();
        if upper.starts_with("SOLSTONE_")
            && (upper.contains("_CLIENT_") || upper.ends_with("_SIGN_IN_OFFERED"))
        {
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
    fn only_explicit_ids_reach_product_commands_and_evidence() {
        let ambient = [
            "SOLSTONE_FUTURE_CLIENT_TOKEN",
            "solstone_future_sign_in_offered",
            "SOLSTONE_GMAIL_CLIENT_SECRET",
            "SOLSTONE_GMAIL_CLIENT_ID",
            "SOLSTONE_MICROSOFT_CLIENT_ID",
        ];
        let mut command = scrub(ambient.into_iter().map(OsString::from));
        assert_eq!(
            command.get_envs().filter(|(_, v)| v.is_none()).count(),
            ambient.len()
        );
        let inputs = BuildInputs::parse(
            br#"{
                "SOLSTONE_MICROSOFT_CLIENT_ID":"test-b",
                "SOLSTONE_GMAIL_CLIENT_ID":"test-a",
                "SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":true
            }"#,
        )
        .unwrap();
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
        assert_eq!(env.len(), 3);
        assert_eq!(env["SOLSTONE_MICROSOFT_SIGN_IN_OFFERED"], "1");
        assert_eq!(env["SOLSTONE_GMAIL_CLIENT_ID"], "test-a");
        assert_eq!(env["SOLSTONE_MICROSOFT_CLIENT_ID"], "test-b");
        assert!(inputs.verify(Some(b"test-a")).is_err());
        inputs.verify(Some(b"prefix-test-b-test-a")).unwrap();
        assert_eq!(
            serde_json::to_value(inputs.rows).unwrap(),
            serde_json::json!([
            {"name":"SOLSTONE_GMAIL_CLIENT_ID","value":"test-a"},
            {"name":"SOLSTONE_MICROSOFT_CLIENT_ID","value":"test-b"}])
        );
    }

    #[test]
    fn matching_bytes_require_a_dependency_for_the_right_provider_and_value() {
        let inputs = BuildInputs::parse(
            br#"{"SOLSTONE_GMAIL_CLIENT_ID":"MZ","SOLSTONE_MICROSOFT_CLIENT_ID":"MZ"}"#,
        )
        .unwrap();
        inputs.verify(Some(b"MZ executable")).unwrap();
        assert!(
            inputs
                .verify_dependencies(b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID=MZ\n")
                .is_err()
        );
        assert!(inputs.verify_dependencies(b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID=MZ\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=MZx\n").is_err());
        inputs.verify_dependencies(b"# env-dep:SOLSTONE_GMAIL_CLIENT_ID=MZ\r\n# env-dep:SOLSTONE_MICROSOFT_CLIENT_ID=MZ\n").unwrap();
    }

    #[test]
    fn refuses_invalid_inputs_without_echoing_configuration() {
        for bad in [
            r#"["fixture-id"]"#,
            r#"{"SOLSTONE_GMAIL_SIGN_IN_OFFERED":true}"#,
            r#"{"SOLSTONE_MICROSOFT_SIGN_IN_OFFERED":true}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":""}"#,
            r#"{"SOLSTONE_MICROSOFT_CLIENT_ID":null}"#,
            r#"{"SOLSTONE_GMAIL_CLIENT_ID":null}"#,
            r#"{"SOLSTONE_GMAIL_CLIENT_ID":"bad id"}"#,
            r#"{"SOLSTONE_GMAIL_CLIENT_SECRET":"sentinel"}"#,
            r#"{"SOLSTONE_GMAIL_CLIENT_ID":"one","SOLSTONE_GMAIL_CLIENT_ID":"two"}"#,
        ] {
            let result = BuildInputs::parse(bad.as_bytes());
            assert!(result.is_err_and(|e| !e.contains("sentinel")));
        }
    }
}
