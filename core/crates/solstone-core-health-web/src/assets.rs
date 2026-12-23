// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    body::Body,
    http::{Response, header},
};

const SHELL: &[u8] = include_bytes!("../../solstone-core-convey-shell/assets/static/shell.html");
const WORKSPACE: &str = include_str!("../assets/workspace.html");
include!(concat!(env!("OUT_DIR"), "/static_assets.rs"));

/// The page this computer's journal serves. Only a Unix journal asks about its
/// folder's privacy, so any other leaves that section out.
pub(crate) fn page(workspace: &str, unix: bool) -> String {
    const OPENS: &str = r#"<section class="dashboard-card" id="storagePrivacy""#;
    const CLOSES: &str = "</section>";
    if unix {
        return workspace.to_owned();
    }
    let start = workspace.find(OPENS).expect("the folder privacy section");
    let end = start + workspace[start..].find(CLOSES).expect("its end") + CLOSES.len();
    format!("{}{}", &workspace[..start], &workspace[end..])
}

pub async fn shell() -> Response<Body> {
    asset_response(SHELL, "text/html; charset=utf-8")
}
pub async fn workspace() -> Response<Body> {
    use solstone_core_system::stt_backend_choice::{SttRuntimeKind, stt_host_policy};
    let applicable = matches!(
        stt_host_policy(std::env::consts::OS, std::env::consts::ARCH).runtime_kind,
        Some(SttRuntimeKind::LinuxCpp | SttRuntimeKind::MacosCoreml)
    );
    let html = WORKSPACE.replace(
        "{{SPEECH_SETUP_APPLICABLE}}",
        if applicable { "true" } else { "false" },
    );
    let html = page(&html, cfg!(unix));
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(html))
        .expect("health workspace response")
}
/// Serve any file under the app's static directory, mirroring the reference's
/// `static_folder`. ⛔ Not one literal path: that narrows a published contract
/// and the narrowing is silent.
pub async fn static_asset(
    axum::extract::Path(name): axum::extract::Path<String>,
) -> Response<Body> {
    match STATIC_ASSETS.iter().find(|(asset, _, _)| *asset == name) {
        Some((_, content_type, bytes)) => asset_response(bytes, content_type),
        None => solstone_core_convey_http::window_catalog::not_found_response(),
    }
}

fn asset_response(bytes: &'static [u8], content_type: &'static str) -> Response<Body> {
    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(bytes))
        .expect("embedded health asset response")
}

#[cfg(test)]
mod tests {
    use super::{WORKSPACE, page};

    #[test]
    fn only_a_unix_journal_asks_about_its_folders_privacy() {
        assert_eq!(page(WORKSPACE, true), WORKSPACE);
        let other = page(WORKSPACE, false);
        assert!(WORKSPACE.contains("data-storage-privacy-consent"));
        assert!(!other.contains("torage-privacy") && !other.contains("storagePrivacy"));
        // One section fewer, and every other line as it was.
        let sections = |html: &str| {
            (
                html.matches("<section").count(),
                html.matches("</section>").count(),
            )
        };
        let (opened, closed) = sections(WORKSPACE);
        assert_eq!(sections(&other), (opened - 1, closed - 1));
        let kept: Vec<&str> = other
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        let all: Vec<&str> = WORKSPACE
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        assert_eq!(all.len() - kept.len(), 6);
        assert!(all.starts_with(&kept[..10]) && all.ends_with(&kept[kept.len() - 10..]));
    }
}
