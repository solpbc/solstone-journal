// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Catch an unconditional Linux-sized path limit in the two shared Unix validators.
//! Limit the check to a function's immediate statements. Platform-specific branches
//! and Linux-only helpers can use their native limit.

use quote::ToTokens;

fn bare_limit(source: &str, function: &str, grandfathered: Option<&str>) -> bool {
    syn::parse_file(source).unwrap().items.iter().any(|item| {
        let syn::Item::Fn(f) = item else { return false };
        if f.sig.ident != function || super::test_only(&f.attrs) {
            return false;
        }
        f.block.stmts.iter().any(|stmt| {
            let expr = match stmt {
                syn::Stmt::Local(local) if local.attrs.is_empty() => {
                    local.init.as_ref().map(|init| init.expr.as_ref())
                }
                syn::Stmt::Expr(syn::Expr::If(check), _) if check.attrs.is_empty() => {
                    Some(check.cond.as_ref())
                }
                _ => None,
            };
            if expr.is_some_and(|e| Some(e.to_token_stream().to_string().as_str()) == grandfathered)
            {
                return false;
            }
            match expr {
                Some(syn::Expr::Binary(binary)) => {
                    binary.right.to_token_stream().to_string() == "108"
                }
                Some(syn::Expr::Lit(lit)) => lit.lit.to_token_stream().to_string() == "108",
                _ => false,
            }
        })
    })
}

#[test]
fn portable_socket_path_limits() {
    let local = include_str!("../../../solstone-core-local-endpoint/src/unix.rs");
    let mcp = include_str!("../../../solstone-core-mcp-endpoint/src/unix.rs");
    // Existing MCP comparison, pending its macOS 104-byte bound fix.
    let legacy = Some("path_bytes . len () + 1 > 108");
    for (source, function, allowed) in [
        (local, "validate_socket_path", None),
        (mcp, "bind_byo_socket", legacy),
    ] {
        assert!(
            !bare_limit(source, function, allowed),
            "{function}: allow space for the terminating NUL on Darwin. See docs/coding-standards.md"
        );
    }
}

#[test]
fn split_bounds_and_test_copies_do_not_mask_an_unconditional_limit() {
    let split = r#"let limit = if cfg!(target_os = "macos") { 104 } else { 108 };"#;
    let tested = format!("#[cfg(test)] mod tests {{ fn validate() {{ {split} }} }}");
    assert!(!bare_limit(
        &format!("fn validate() {{ {split} }}"),
        "validate",
        None
    ));
    assert!(bare_limit(
        &format!("fn validate() {{ if bytes.len() + 1 > 108 {{ return; }} }} {tested}"),
        "validate",
        None
    ));
    assert!(!bare_limit(
        "fn validate() { #[cfg(target_os = \"linux\")] { let limit = 108; } }",
        "validate",
        None
    ));
}
