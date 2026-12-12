// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Static icon assets and minimal root icon-discovery page served on MCP hosts.

use std::sync::OnceLock;

use base64::Engine as _;

use crate::http1::HttpResponse;

const FAVICON_ICO: &[u8] = include_bytes!("../../../../favicon.ico");
const ICON_128_PNG: &[u8] = include_bytes!("../assets/app-icon-transparent-128.png");
const ICON_256_PNG: &[u8] = include_bytes!("../assets/app-icon-transparent-256.png");

const CACHE_CONTROL: &str = "public, max-age=86400";
const ROOT_CSP: &str = "default-src 'none'; img-src 'self'; frame-ancestors 'none'";

const ROOT_HTML: &str = concat!(
    "<!DOCTYPE html>\n",
    "<html lang=\"en\">\n",
    "<head>\n",
    "<meta charset=\"utf-8\">\n",
    "<title>solstone</title>\n",
    "<link rel=\"icon\" type=\"image/png\" sizes=\"128x128\" href=\"/icon-128.png\">\n",
    "<link rel=\"icon\" type=\"image/png\" sizes=\"256x256\" href=\"/icon-256.png\">\n",
    "<link rel=\"icon\" href=\"/favicon.ico\" sizes=\"any\">\n",
    "</head>\n",
    "<body></body>\n",
    "</html>\n",
);

static ICON_128_DATA_URI: OnceLock<String> = OnceLock::new();

/// Inline `data:image/png;base64,...` URI for the transparent 128x128 icon.
pub(crate) fn icon_128_data_uri() -> &'static str {
    ICON_128_DATA_URI
        .get_or_init(|| {
            let mut uri = String::with_capacity(
                "data:image/png;base64,".len() + ICON_128_PNG.len().div_ceil(3) * 4,
            );
            uri.push_str("data:image/png;base64,");
            base64::engine::general_purpose::STANDARD.encode_string(ICON_128_PNG, &mut uri);
            uri
        })
        .as_str()
}

/// True when `path` (query and fragment already stripped) is one of the four
/// static icon-discovery routes served by every MCP host.
pub(crate) fn is_icon_path(path: &str) -> bool {
    matches!(
        path,
        "/" | "/favicon.ico" | "/icon-128.png" | "/icon-256.png"
    )
}

/// Build the static `GET`/`HEAD` response for one of the four icon-discovery
/// paths, or `None` for any other path.
pub(crate) fn serve(path: &str) -> Option<HttpResponse> {
    match path {
        "/" => Some(
            HttpResponse::html(200, "OK", ROOT_HTML.to_owned())
                .with_header("Cache-Control", CACHE_CONTROL.to_owned())
                .with_header("X-Content-Type-Options", "nosniff".to_owned())
                .with_header("X-Frame-Options", "DENY".to_owned())
                .with_header("Referrer-Policy", "no-referrer".to_owned())
                .with_header("Content-Security-Policy", ROOT_CSP.to_owned()),
        ),
        "/favicon.ico" => Some(binary_icon("image/x-icon", FAVICON_ICO)),
        "/icon-128.png" => Some(binary_icon("image/png", ICON_128_PNG)),
        "/icon-256.png" => Some(binary_icon("image/png", ICON_256_PNG)),
        _ => None,
    }
}

fn binary_icon(content_type: &'static str, bytes: &'static [u8]) -> HttpResponse {
    HttpResponse::bytes(200, "OK", content_type, bytes.to_vec())
        .with_header("Cache-Control", CACHE_CONTROL.to_owned())
        .with_header("X-Content-Type-Options", "nosniff".to_owned())
}
