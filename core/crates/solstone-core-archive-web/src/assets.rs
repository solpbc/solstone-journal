// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    body::Body,
    extract::Path,
    http::{Response, header},
};

const SHELL: &[u8] = include_bytes!("../../solstone-core-convey-shell/assets/static/shell.html");
const WORKSPACE: &[u8] = include_bytes!("../assets/workspace.html");
include!(concat!(env!("OUT_DIR"), "/static_assets.rs"));

pub async fn shell() -> Response<Body> {
    asset_response(SHELL, "text/html; charset=utf-8")
}

pub async fn workspace() -> Response<Body> {
    asset_response(WORKSPACE, "text/html; charset=utf-8")
}

pub async fn static_asset(Path(name): Path<String>) -> Response<Body> {
    STATIC_ASSETS
        .iter()
        .find(|(asset, _, _)| *asset == name)
        .map_or_else(
            solstone_core_convey_http::window_catalog::not_found_response,
            |(_, content_type, bytes)| asset_response(bytes, content_type),
        )
}

fn asset_response(bytes: &'static [u8], content_type: &'static str) -> Response<Body> {
    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(bytes))
        .expect("embedded archive asset response")
}

#[cfg(test)]
mod tests {
    use super::{STATIC_ASSETS, WORKSPACE};

    /// The build script embeds whatever is in the static folder, so a file the
    /// page asks for under another name would build and then not be found.
    #[test]
    fn every_file_the_page_asks_for_is_embedded_with_its_type() {
        let page = std::str::from_utf8(WORKSPACE).expect("utf-8 workspace");
        let asked: Vec<&str> = page
            .split("\"/app/archive/static/")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        assert!(asked.contains(&"archive.js"), "{asked:?}");
        for name in asked {
            let (_, content_type, bytes) = STATIC_ASSETS
                .iter()
                .find(|(asset, _, _)| *asset == name)
                .unwrap_or_else(|| panic!("{name} is not embedded"));
            let expected = match name.rsplit_once('.') {
                Some((_, "js")) => "text/javascript; charset=utf-8",
                Some((_, "css")) => "text/css; charset=utf-8",
                _ => panic!("{name} is neither a script nor a stylesheet"),
            };
            assert_eq!(*content_type, expected, "{name}");
            assert!(!bytes.is_empty(), "{name} is empty");
        }
    }
}
