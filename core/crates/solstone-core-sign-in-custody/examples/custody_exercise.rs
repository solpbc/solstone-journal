// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Drive the sign-in store against this host's real key store.
//!
//! ```text
//! custody_exercise probe
//! custody_exercise status <journal>
//! custody_exercise plant <journal> <rel>     write a plain sign-in as older journals did
//! custody_exercise sweep <journal> [--holder]
//! custody_exercise read <journal> <rel> [--holder]
//! custody_exercise store <journal> <rel> [--holder]
//! ```
//!
//! Prints one JSON object per command; never prints token bytes, only their
//! digest and whether they match the planted sign-in.

use std::path::PathBuf;
use std::process::ExitCode;

use solstone_core_sign_in_custody as custody;

const PLANTED: &[u8] = br#"{
  "client": {
    "client_id": "exercise-client",
    "mode": "public"
  },
  "epoch": 1,
  "service": "email",
  "token_endpoint": "https://mail.example.test/token",
  "tokens": {
    "access_token": "exercise-access-token",
    "expires_at": 4102444800,
    "refresh_token": "exercise-refresh-token",
    "token_type": "Bearer"
  },
  "version": 1
}"#;

fn digest(bytes: &[u8]) -> String {
    let d = ring::digest::digest(&ring::digest::SHA256, bytes);
    d.as_ref()
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn on_disk(journal: &std::path::Path, rel: &str) -> serde_json::Value {
    match std::fs::read(journal.join(rel)) {
        Err(_) => serde_json::json!("absent"),
        Ok(bytes) => {
            let has_token = bytes
                .windows(b"exercise-refresh-token".len())
                .any(|w| w == b"exercise-refresh-token");
            serde_json::json!({ "bytes": bytes.len(), "token_readable_in_file": has_token })
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--holder") {
        custody::become_memory_holder();
    }
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let out = match positional.as_slice() {
        [cmd] if *cmd == "probe" => {
            let found: Vec<_> = custody::probe_host_mechanisms()
                .into_iter()
                .map(|(tier, mech)| serde_json::json!({ "tier": tier, "mechanism": mech }))
                .collect();
            let (tier, mechanism) = custody::host_tier();
            serde_json::json!({ "host_tier": tier, "mechanism": mechanism, "usable": found })
        }
        [cmd, journal] if *cmd == "status" => {
            serde_json::json!(custody::status(&PathBuf::from(journal)))
        }
        [cmd, journal, rel] if *cmd == "plant" => {
            let journal = PathBuf::from(journal);
            std::fs::create_dir_all(journal.join("config")).expect("config dir");
            std::fs::write(journal.join(rel.as_str()), PLANTED).expect("plant");
            serde_json::json!({ "planted": rel, "on_disk": on_disk(&journal, rel) })
        }
        [cmd, journal] if *cmd == "sweep" => {
            let journal = PathBuf::from(journal);
            match custody::seal_existing(&journal) {
                Ok(entries) => serde_json::json!({ "swept": entries }),
                Err(err) => serde_json::json!({ "error": err.to_string() }),
            }
        }
        [cmd, journal, rel] if *cmd == "read" => {
            let journal = PathBuf::from(journal);
            let loaded = match custody::load(&journal, rel) {
                Ok(custody::Loaded::Present(bytes)) => serde_json::json!({
                    "present": true,
                    "matches_planted": bytes == PLANTED,
                    "digest": digest(&bytes),
                }),
                Ok(other) => serde_json::json!(format!("{other:?}")),
                Err(err) => serde_json::json!({ "error": err.to_string() }),
            };
            serde_json::json!({ "read": rel, "loaded": loaded, "on_disk": on_disk(&journal, rel) })
        }
        [cmd, journal, rel] if *cmd == "store" => {
            let journal = PathBuf::from(journal);
            let result = custody::store(&journal, rel, PLANTED).map_err(|e| e.to_string());
            serde_json::json!({ "store": rel, "result": format!("{result:?}"), "on_disk": on_disk(&journal, rel) })
        }
        _ => {
            eprintln!("usage: custody_exercise probe|status|plant|sweep|read|store ...");
            return ExitCode::from(2);
        }
    };
    println!("{out}");
    ExitCode::SUCCESS
}
