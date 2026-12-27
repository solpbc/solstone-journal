// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use jiff::{SignedDuration, Timestamp};
    use serde_json::{Value, json};
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;
    use tower::ServiceExt;

    use crate::{Clock, routes};
    use solstone_core_journal_stats_cli::{
        FilesystemBacklogViewReader, FilesystemDocumentWriter, run_cli,
    };

    fn make_clock(utc: Timestamp) -> Clock {
        Clock::new(move || utc)
    }

    fn configure_daily_work(journal: &Path, enabled: Option<&str>) {
        let (talent, apps) = solstone_core_system::daily_coverage::package_roots().unwrap();
        let configs =
            solstone_core_system::daily_coverage::daily_configs(journal, &talent, &apps).unwrap();
        let overrides = configs
            .into_iter()
            .map(|config| {
                let key = match config.key.split_once(':') {
                    Some((app, name)) => format!("talent.{app}.{name}"),
                    None => format!("talent.system.{}", config.key),
                };
                (
                    key,
                    json!({"disabled": enabled != Some(config.key.as_str())}),
                )
            })
            .collect::<serde_json::Map<String, serde_json::Value>>();
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            serde_json::to_vec(
                &json!({"identity":{"timezone":"UTC"},"talent_overrides":overrides}),
            )
            .unwrap(),
        )
        .unwrap();
    }

    fn write_run_log(root: &Path, day: &str, file: &str, lines: &[&str]) {
        let dir = root.join("chronicle").join(day).join("health");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(file), lines.join("\n") + "\n").unwrap();
    }

    #[tokio::test]
    async fn dashboard_reads_the_compact_charts_and_dates_health_separately() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let chart_time = "2026-11-23T00:00:00Z";
        let health_time = "2026-11-28T00:00:00Z";
        let now = health_time.parse::<Timestamp>().unwrap();
        let dashboard = json!({
            "schema_version": 10, "generated_at": chart_time, "day_count": 120,
            "days": {"20261127": {"day_bytes": 12}}, "totals": {"day_bytes": 128},
            "tokens": {"by_day": {}, "by_model": {}}, "talents": {"counts_by_day": {}},
            "facets": {"counts_by_day": {}}, "heatmap": []
        });
        fs::write(root.join("stats-dashboard.json"), dashboard.to_string()).unwrap();
        fs::write(
            root.join("stats-health.json"),
            json!({
                "version": 1, "generated_at": health_time,
                    "backlog": {"days": [], "stuck_days": 0, "pending_days": 0, "degraded": false}
            })
            .to_string(),
        )
        .unwrap();
        fs::write(root.join("stats.json"), b"damaged legacy document").unwrap();
        let app = routes(root.to_owned(), make_clock(now));
        let read = |url: &'static str| {
            let app = app.clone();
            async move {
                let response = app
                    .oneshot(Request::get(url).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                let status = response.status();
                let body: Value = serde_json::from_slice(
                    &to_bytes(response.into_body(), 256 * 1024).await.unwrap(),
                )
                .unwrap();
                (status, body)
            }
        };
        let (status, body) = read("/app/stats/api/stats?view=dashboard").await;
        assert!(status.is_success());
        assert_eq!(body["stats"]["day_count"], 120);
        assert_eq!(body["stats"]["generated_at"], chart_time);
        assert_eq!(body["stats"]["journal_status"]["freshness"], "fresh");
        assert!(body.get("generators").is_none());
        assert!(read("/app/stats/api/stats").await.0.is_server_error());

        fs::remove_file(root.join("stats-dashboard.json")).unwrap();
        fs::write(
            root.join("stats.json"),
            json!({
                "generated_at": chart_time, "retained_extension": 123, "days": {}
            })
            .to_string(),
        )
        .unwrap();
        let (status, body) = read("/app/stats/api/stats?view=dashboard").await;
        assert!(status.is_success());
        assert_eq!(body["stats"]["retained_extension"], 123);
    }

    /// A stuck day's reason on the stats page comes from the same mapping as
    /// /app/health, so two days with different codes read differently here.
    #[test]
    fn stats_backlog_days_carry_the_health_reason() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        configure_daily_work(root, None);
        let days = json!([
            {"day":"20990101","state":"stuck","reason":"failing_step","reason_code":"provider_key_missing"},
            {"day":"20990102","state":"stuck","reason":"corrupt_raw"},
        ]);
        fs::write(
            root.join("stats.json"),
            json!({"generated_at": solstone_core_time::utc_rfc3339(Timestamp::now()), "backlog": {"stuck_days": 2, "days": days}}).to_string(),
        )
        .unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let body: Value = rt.block_on(async {
            let resp = routes(root.to_path_buf(), make_clock(Timestamp::now()))
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap()).unwrap()
        });
        let served = body["stats"]["backlog"]["days"].as_array().unwrap();
        let copies = served
            .iter()
            .zip(days.as_array().unwrap())
            .map(|(served, source)| {
                assert_eq!(
                    served["reason_copy"],
                    json!(solstone_core_system_health::backlog_day_reason_copy(
                        source.as_object().unwrap()
                    ))
                );
                served["reason_copy"].as_str().unwrap().to_owned()
            })
            .collect::<Vec<_>>();
        assert_eq!(copies.len(), 2);
        assert_ne!(copies[0], copies[1]);
    }

    #[test]
    fn test_stats_api_status_evaluation_with_injected_clock() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        configure_daily_work(root, None);

        let day = "20990101";
        fs::create_dir_all(root.join("chronicle").join(day)).unwrap();

        // Control journal without fail row
        let temp_control = TempDir::new().unwrap();
        let root_control = temp_control.path();
        configure_daily_work(root_control, None);
        fs::create_dir_all(root_control.join("chronicle").join(day)).unwrap();

        let t_secs = 1_800_000_000i64;
        let t = Timestamp::new(t_secs, 0).unwrap();
        let (talent_root, apps_root) =
            solstone_core_system::daily_coverage::package_roots().unwrap();

        // Control run_cli
        let ctrl_res = run_cli(
            &[],
            root_control,
            t,
            &talent_root,
            &apps_root,
            &FilesystemBacklogViewReader,
            &FilesystemDocumentWriter,
        );
        assert_eq!(ctrl_res.exit_code, 0);

        // Activity failure in test journal
        let record = json!({
            "ts": 10_000,
            "event": "talent.fail",
            "mode": "activity",
            "name": "entities_observe",
            "facet": "work",
            "activity": "meeting-1",
            "reason_code": "timeout"
        });
        write_run_log(root, day, "001.jsonl", &[&record.to_string()]);

        let run_res = run_cli(
            &[],
            root,
            t,
            &talent_root,
            &apps_root,
            &FilesystemBacklogViewReader,
            &FilesystemDocumentWriter,
        );
        assert_eq!(run_res.exit_code, 0);

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let now_shortly = t + SignedDuration::from_secs(10);
        rt.block_on(async {
            // Control check
            let ctrl_router = routes(root_control.to_path_buf(), make_clock(now_shortly));
            let resp = ctrl_router
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), 200);
            let ctrl_body: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            let ctrl_status = &ctrl_body["stats"]["journal_status"];
            assert_eq!(ctrl_status["verdict"], "your journal's all caught up.");
            assert_eq!(ctrl_status["unfinished_activities"]["activities"], 0);

            // Fresh check with unfinished activities: your journal's caught up.
            let router = routes(root.to_path_buf(), make_clock(now_shortly));
            let resp = router
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), 200);
            let body: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            let status = &body["stats"]["journal_status"];
            assert_eq!(status["freshness"], "fresh");
            assert_eq!(status["verdict"], "your journal's caught up.");
            assert_eq!(status["unfinished_activities"]["activities"], 1);
            assert_eq!(status["unfinished_activities"]["day_count"], 1);
            assert_eq!(status["unfinished_activities"]["oldest_day"], "20990101");

            // +2h -> returns same verdict text
            let r2 = routes(
                root.to_path_buf(),
                make_clock(t + SignedDuration::from_hours(2)),
            );
            let resp = r2
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let b2: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(b2["stats"]["journal_status"]["freshness"], "fresh");
            assert_eq!(
                b2["stats"]["journal_status"]["verdict"],
                "your journal's caught up."
            );

            // +40h -> stale, unclear with 40 hours
            let r40 = routes(
                root.to_path_buf(),
                make_clock(t + SignedDuration::from_hours(40)),
            );
            let resp = r40
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let b40: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(b40["stats"]["journal_status"]["freshness"], "stale");
            assert_eq!(b40["stats"]["journal_status"]["pending_days"], 0);
            assert_eq!(
                b40["stats"]["journal_status"]["unfinished_activities"]["activities"],
                0
            );
            let v40 = b40["stats"]["journal_status"]["verdict"].as_str().unwrap();
            assert!(v40.contains("40 hours"));
            assert!(!v40.contains("1 day is still catching up."));

            // No top-level generated_at -> unknown age sentence
            let stats_path = root.join("stats.json");
            let mut stats_val: Value =
                serde_json::from_str(&fs::read_to_string(&stats_path).unwrap()).unwrap();
            stats_val.as_object_mut().unwrap().remove("generated_at");
            fs::write(&stats_path, stats_val.to_string()).unwrap();

            let rnogen = routes(root.to_path_buf(), make_clock(now_shortly));
            let resp = rnogen
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let bnogen: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(bnogen["stats"]["journal_status"]["freshness"], "unknown");
            assert_eq!(
                bnogen["stats"]["journal_status"]["verdict"],
                "without a reliable time for its last status update, your journal can't tell whether it's caught up."
            );

            // One pending day in a 40-hour-old summary uses the unclear sentence with 40 hours, not 1 day is still catching up.
            let stats_40h = json!({
                "generated_at": solstone_core_time::utc_rfc3339(t - SignedDuration::from_hours(40)),
                "backlog": {
                    "pending_days": 1,
                    "oldest_pending_day": "20990101",
                    "stuck_days": 0
                }
            });
            fs::write(&stats_path, stats_40h.to_string()).unwrap();

            let r_pending_40h = routes(root.to_path_buf(), make_clock(t));
            let resp = r_pending_40h
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let b_pending_40h: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(
                b_pending_40h["stats"]["journal_status"]["freshness"],
                "stale"
            );
            let v_pending_40h = b_pending_40h["stats"]["journal_status"]["verdict"]
                .as_str()
                .unwrap();
            assert!(v_pending_40h.contains("40 hours"));
            assert!(!v_pending_40h.contains("1 day is still catching up."));
        });
    }

    #[test]
    fn usage_api_defaults_to_owner_zone_today() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            json!({ "identity": { "timezone": "Asia/Tokyo" } }).to_string(),
        )
        .unwrap();

        // 20:00 UTC on 2026-09-30 is 2026-10-01 in Tokyo
        let t = "2026-09-30T20:00:00Z".parse::<Timestamp>().unwrap();

        let tokens_dir = root.join("tokens");
        fs::create_dir_all(&tokens_dir).unwrap();
        fs::write(
            tokens_dir.join("20261001.jsonl"),
            json!({
                "ts": 1_700_000_000,
                "type": "generate",
                "model": "model",
                "context": "context",
                "input_tokens": 100
            })
            .to_string()
                + "\n",
        )
        .unwrap();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async {
            let router = routes(root.to_path_buf(), make_clock(t));
            let resp = router
                .oneshot(
                    Request::get("/app/stats/api/usage")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), 200);
            let body: Value =
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(body["day"], "20261001");
            assert_eq!(body["total"]["requests"], 1);
        });
    }

    #[test]
    fn journal_status_matches_system_health() {
        let now = "2026-09-30T12:00:00Z".parse::<Timestamp>().unwrap();
        let host_tz = solstone_core_journal_config::host_zone();
        let host_date = now.to_zoned_datetime(host_tz.clone()).date();
        let kiritimati = solstone_core_time::zone("Pacific/Kiritimati").unwrap();
        let gmt_minus_12 = solstone_core_time::zone("Etc/GMT+12").unwrap();
        let chosen_tz = if now.to_zoned_datetime(kiritimati.clone()).date() != host_date {
            kiritimati
        } else {
            gmt_minus_12
        };

        for tz_name in [chosen_tz.iana_name().unwrap(), host_tz.iana_name().unwrap()] {
            let temp = TempDir::new().unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("config")).unwrap();
            fs::write(
                root.join("config/journal.json"),
                json!({ "identity": { "timezone": tz_name } }).to_string(),
            )
            .unwrap();

            let stats_val = json!({
                "generated_at": solstone_core_time::utc_rfc3339(now - SignedDuration::from_hours(2)),
                "backlog": {
                    "pending_days": 0,
                    "stuck_days": 0,
                    "days": []
                }
            });
            fs::write(root.join("stats.json"), stats_val.to_string()).unwrap();

            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();

            let body: Value = rt.block_on(async {
                let resp = routes(root.to_path_buf(), make_clock(now))
                    .oneshot(
                        Request::get("/app/stats/api/stats")
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(resp.status(), 200);
                serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                    .unwrap()
            });

            let zone = solstone_core_journal_config::owner_zone(root);
            let owner_local = now.to_zoned_datetime(zone).datetime();
            let not_yet = solstone_core_system_health::summary_not_yet(root, owner_local);
            let expected_eval = match not_yet {
                Some(not_yet) => solstone_core_system_health::not_yet_evaluation(not_yet),
                None => {
                    let gen_at = stats_val.get("generated_at").and_then(Value::as_str);
                    let bl_obj = stats_val.get("backlog").and_then(Value::as_object);
                    solstone_core_system_health::evaluate_backlog_status(
                        bl_obj,
                        gen_at,
                        now,
                        owner_local,
                    )
                }
            };

            assert_eq!(
                body["stats"]["journal_status"]["verdict"],
                expected_eval.verdict
            );
            assert_eq!(
                body["stats"]["journal_status"]["freshness"],
                expected_eval.freshness.as_str()
            );
        }
    }

    #[test]
    fn journal_status_reflects_saved_thinking_lane() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let now = Timestamp::now();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"thinking_choice":"byo"}}"#,
        )
        .unwrap();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let body: Value = rt.block_on(async {
            let resp = routes(root.to_path_buf(), make_clock(now))
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), 200);
            serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap()).unwrap()
        });

        assert_eq!(
            body["stats"]["journal_status"]["not_yet"],
            "awaiting_engine"
        );
        assert_eq!(
            body["stats"]["journal_status"]["verdict"],
            solstone_core_system_health::NotYet::AwaitingEngine(Some(
                solstone_core_journal_config::SavedLane::Byo
            ))
            .text()
        );
    }

    #[test]
    fn dashboard_known_activity_keys_match_window_catalog() {
        let js = include_str!("../assets/static/dashboard.js");
        let start = js
            .find("const KNOWN_ACTIVITY_KEYS = Object.freeze({")
            .expect("KNOWN_ACTIVITY_KEYS declaration");
        let after = &js[start..];
        let end = after
            .find("});")
            .expect("KNOWN_ACTIVITY_KEYS closing brace");
        let block = &after[..end];
        let mut js_pairs: Vec<(String, String)> = Vec::new();
        for line in block.lines().skip(1) {
            let trimmed = line.trim().trim_end_matches(',');
            if trimmed.is_empty() || trimmed.starts_with("//") {
                continue;
            }
            let (k, v) = trimmed
                .split_once(':')
                .unwrap_or_else(|| panic!("malformed KNOWN_ACTIVITY_KEYS line: {trimmed}"));
            let slug = k.trim().trim_matches('\'').trim_matches('"').to_owned();
            let id = v.trim().trim_matches('\'').trim_matches('"').to_owned();
            js_pairs.push((slug, id));
        }
        let rust_pairs: Vec<(String, String)> =
            solstone_core_convey_http::window_catalog::KNOWN_ACTIVITY_SLUGS
                .iter()
                .map(|(slug, id)| ((*slug).to_owned(), (*id).to_owned()))
                .collect();
        assert_eq!(
            js_pairs, rust_pairs,
            "dashboard.js KNOWN_ACTIVITY_KEYS drifted from window_catalog::KNOWN_ACTIVITY_SLUGS"
        );
    }
}
