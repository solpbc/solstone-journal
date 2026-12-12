// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Review new production endpoints and direct port-file users. Removing one is always fine.

use super::{module_contexts, rust_files};
use std::fs;
use std::path::Path;
use syn::visit::{self, Visit};

const TCP_BINDS: &[&str] = &[
    "solstone-core/src/main.rs",
    "solstone-core/src/supervisor/runtime.rs",
    "solstone-core-chatgpt-auth/src/callback.rs",
    "solstone-core-convey-http/src/listener.rs",
    "solstone-core-convey-shell/src/door.rs",
    "solstone-core-convey-shell/src/lib.rs",
    // The owner's HTTPS proxy needs a stable loopback port for public PDS requests.
    "solstone-core-mcp-endpoint/src/pds_tunnel.rs",
    "solstone-core-oauth/src/callback.rs",
    "solstone-core-system/src/provider_runtime/launch.rs",
];

const PORT_FILES: &[&str] = &[
    "solstone-core/src/settings.rs",
    "solstone-core/src/supervisor/runtime.rs",
    "solstone-core-convey-shell/src/lib.rs", // publishes and removes the file
    "solstone-core-local-endpoint/src/unix.rs",
    "solstone-core-local-endpoint/src/windows.rs",
    "solstone-core-segment/src/supervisor.rs",
    "solstone-core-settings-web/src/convey.rs",
    "solstone-core-setup/src/steps.rs",
    "solstone-core-transcribe/src/args.rs",
];

fn test_only(attrs: &[syn::Attribute]) -> bool {
    crate::single_index_writer::test_only(attrs) || super::has_test_attr(attrs)
}

#[derive(Debug, Default)]
struct Uses {
    bind: bool,
    port: bool,
    sid_conversion: bool,
}

impl<'ast> Visit<'ast> for Uses {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !test_only(&item.attrs) {
            visit::visit_item_mod(self, item);
        }
    }
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if !test_only(&item.attrs) {
            self.visit_block(&item.block);
        }
    }
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if !test_only(&item.attrs) {
            visit::visit_item_impl(self, item);
        }
    }
    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if !test_only(&item.attrs) {
            self.visit_block(&item.block);
        }
    }
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        if !test_only(&item.attrs) {
            visit::visit_item_const(self, item);
        }
    }
    fn visit_local(&mut self, local: &'ast syn::Local) {
        if !test_only(&local.attrs) {
            visit::visit_local(self, local);
        }
    }
    fn visit_expr_block(&mut self, block: &'ast syn::ExprBlock) {
        if !test_only(&block.attrs) {
            visit::visit_expr_block(self, block);
        }
    }
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {} // includes rustdoc
    fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
        self.sid_conversion |= expr
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == "ConvertSidToStringSidW");
        let mut tail = expr.path.segments.iter().rev();
        self.bind |= tail.next().is_some_and(|s| s.ident == "bind")
            && tail.next().is_some_and(|s| s.ident == "TcpListener");
    }
    fn visit_lit_str(&mut self, s: &'ast syn::LitStr) {
        self.port |= matches!(s.value().as_str(), "health/convey.port" | "convey.port");
    }
}

fn scan(source: &str) -> Uses {
    let file = syn::parse_file(source).expect("parse IPC candidate");
    let mut uses = Uses::default();
    if !test_only(&file.attrs) {
        uses.visit_file(&file);
    }
    uses
}

#[test]
fn production_local_ipc() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut findings = Vec::new();
    assert!(crates.join("solstone-core/src/main.rs").is_file());
    for entry in fs::read_dir(crates).unwrap() {
        let member = entry.unwrap().path();
        // Release tooling and its clean-room test server are outside the product.
        if member.ends_with("solstone-core-distribution") {
            continue;
        }
        let mut contexts = None;
        for path in rust_files(&member.join("src"))
            .unwrap()
            .into_iter()
            .chain(rust_files(&member.join("native")).unwrap())
        {
            let name = path.file_stem().unwrap().to_string_lossy();
            if name.ends_with("_tests")
                || matches!(
                    name.as_ref(),
                    "tests" | "solstone-resident-fixture" | "solstone_system_test_child"
                )
                || path
                    .components()
                    .any(|c| c.as_os_str() == "tests" || c.as_os_str() == "fixtures")
            {
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            if !source.contains("TcpListener")
                && !source.contains("convey.port")
                && !source.contains("ConvertSidToStringSidW")
            {
                continue;
            }
            let contexts =
                contexts.get_or_insert_with(|| module_contexts(&member, false).unwrap().0);
            if contexts.get(&path).is_some_and(|ctx| ctx.test) {
                continue;
            }
            let rel = path
                .strip_prefix(crates)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let uses = scan(&source);
            if uses.bind && !TCP_BINDS.contains(&rel.as_str()) {
                findings.push(format!("{rel}: TcpListener::bind"));
            }
            if uses.sid_conversion && rel != "solstone-core-win-sid/src/lib.rs" {
                findings.push(format!("{rel}: use the shared Windows SID conversion"));
            }
            if uses.port && !PORT_FILES.contains(&rel.as_str()) {
                findings.push(format!("{rel}: convey.port"));
            }
        }
    }
    findings.sort();
    assert!(
        findings.is_empty(),
        "{}\nReview the endpoint against docs/coding-standards.md",
        findings.join("\n")
    );
}

#[test]
fn detects_direct_uses_and_skips_test_modules() {
    let source = r#"fn open() { let bind = std::net::TcpListener::bind; read(root.join("health").join("convey.port")); }"#;
    let used = scan(source);
    assert!(used.bind && used.port);
    let skipped = scan(&format!(
        "#[cfg(all(test, unix))] mod fixture {{ {source} }}"
    ));
    assert!(!skipped.bind && !skipped.port);
    assert!(scan(&format!("#[cfg(not(test))] {source}")).bind);
    let adjacent = scan(
        r#"
        #[cfg(test)] mod fixture { fn open() { TcpListener::bind(addr); } }
        mod service { fn port() { read(root.join("health/convey.port")); } }
    "#,
    );
    assert!(!adjacent.bind && adjacent.port);
    let in_block = scan(r#"fn service() { #[cfg(test)] { TcpListener::bind(addr); } }"#);
    assert!(!in_block.bind);
}

#[path = "local_ipc_path.rs"]
mod path_limit;
