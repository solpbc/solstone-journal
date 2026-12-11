// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only `tp-data` v1 envelope dispatcher, built-in operations
//! (`sys.discover`, `store.*`, `host.openRecord`), paging/coverage types, and
//! extension trait [`TileOpHandler`] for domain vocabulary readers.

use std::path::Path;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::handles::{TileHandleCodec, TileRecordTarget};
use crate::kv::{KvError, TileKvStore};
use crate::session::TileSession;
use crate::{
    DEFAULT_PAGE_BYTES, MAX_MESSAGE_BYTES, MAX_STORE_KEY_BYTES, MAX_STORE_KEYS,
    MAX_STORE_TOTAL_BYTES, MAX_STORE_VALUE_BYTES, MAX_THUMBNAIL_RAW_BYTES, TILE_PROTO,
    TILE_PROTO_VERSION,
};

/// Built-in operation tokens always present on every tile session.
pub const BUILTIN_OPS: &[&str] = &[
    "sys.discover",
    "store.get",
    "store.put",
    "store.delete",
    "store.list",
    "host.openRecord",
];

/// Closed error code vocabulary for `tp-data` v1 replies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvelopeErrorCode {
    Invalid,
    NotAvailable,
    ExpiredContinuation,
    Quota,
    Partial,
    TemporaryFailure,
}

impl EnvelopeErrorCode {
    pub const ALL: &'static [Self] = &[
        Self::Invalid,
        Self::NotAvailable,
        Self::ExpiredContinuation,
        Self::Quota,
        Self::Partial,
        Self::TemporaryFailure,
    ];

    #[must_use]
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::NotAvailable => "not_available",
            Self::ExpiredContinuation => "expired_continuation",
            Self::Quota => "quota",
            Self::Partial => "partial",
            Self::TemporaryFailure => "temporary_failure",
        }
    }
}

/// Typed `tp-data` operation error returned to the tile inside `tile_reply`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeError {
    pub code: EnvelopeErrorCode,
    pub message: String,
}

impl EnvelopeError {
    #[must_use]
    pub fn new(code: EnvelopeErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Bin and aggregate coverage classification shared by vocabulary v1 readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    Exact,
    LowerBound,
    Partial,
    NoData,
}

impl Coverage {
    pub const ALL: &'static [Self] = &[Self::Exact, Self::LowerBound, Self::Partial, Self::NoData];
}

/// Standard bounded paging wrapper for list vocabulary operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageResult<T> {
    pub items: Vec<T>,
    pub returned: usize,
    pub has_more: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub coverage: Coverage,
}

/// Correlation identifier echoed unchanged from request to reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RequestId {
    String(String),
    Integer(i64),
}

impl RequestId {
    fn is_valid(&self) -> bool {
        match self {
            Self::String(s) => !s.is_empty() && s.len() <= 128,
            Self::Integer(_) => true,
        }
    }
}

/// Wire `tp-data` request envelope sent by a tile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileRequest {
    pub proto: String,
    pub v: u32,
    pub id: RequestId,
    pub op: String,
    #[serde(default)]
    pub params: Map<String, Value>,
}

/// Trusted native side-action stripped by the native app BEFORE forwarding
/// `tile_reply` into the tile WebView so tile JS never sees raw URLs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HostAction {
    OpenRecord {
        target_kind: String,
        dashboard_path: String,
    },
}

/// HTTP relay response wrapper returned by `POST /app/tiles/api/sessions/{sid}/data`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DispatchResult {
    pub tile_reply: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_action: Option<HostAction>,
}

/// Read-only context supplied to a registered [`TileOpHandler`].
/// Carries no dashboard session cookies, agent tokens, or raw host URLs.
pub struct TileOpContext<'a> {
    pub journal_root: &'a Path,
    pub session: &'a TileSession,
    pub codec: &'a TileHandleCodec,
    pub now: Timestamp,
    pub cancelled: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
}

/// Extension seam implemented by read-only journal vocabulary readers.
pub trait TileOpHandler: Send + Sync {
    /// Operation names owned by this handler (must not collide with [`BUILTIN_OPS`]).
    fn ops(&self) -> &[&'static str];

    /// Recheck the issuing source before resolving the destination.
    fn record(&self, ctx: &TileOpContext<'_>, token: &str) -> Option<TileRecordTarget> {
        ctx.codec.open_handle(
            &ctx.session.tile_id,
            &ctx.session.session_id,
            &ctx.session.manifest_cid,
            token,
        )
    }

    /// Execute one read-only vocabulary operation.
    fn handle(
        &self,
        ctx: &TileOpContext<'_>,
        op: &str,
        params: &Map<String, Value>,
    ) -> Result<Value, EnvelopeError>;
}

/// Live liveness and route resolver used by `host.openRecord`.
/// Implementations must check owner deletion/hiding state and return only a
/// validated relative dashboard path (or `Ok(None)` when absent/deleted/hidden).
pub trait RecordOpenResolver: Send + Sync {
    fn resolve_live(
        &self,
        journal_root: &Path,
        target: &TileRecordTarget,
        now: Timestamp,
    ) -> Result<Option<String>, String>;
}

/// Empty resolver returning `None` for all targets (used when no dashboard
/// router context is attached).
#[derive(Debug, Default)]
pub struct DenyAllRecordResolver;

impl RecordOpenResolver for DenyAllRecordResolver {
    fn resolve_live(
        &self,
        _journal_root: &Path,
        _target: &TileRecordTarget,
        _now: Timestamp,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }
}

/// Empty vocabulary handler list (default in the foundation layer).
#[derive(Debug, Default)]
pub struct EmptyOpHandler;

impl TileOpHandler for EmptyOpHandler {
    fn ops(&self) -> &[&'static str] {
        &[]
    }

    fn handle(
        &self,
        _ctx: &TileOpContext<'_>,
        op: &str,
        _params: &Map<String, Value>,
    ) -> Result<Value, EnvelopeError> {
        Err(EnvelopeError::new(
            EnvelopeErrorCode::NotAvailable,
            format!("unsupported operation '{op}'"),
        ))
    }
}

/// Build the canonical `ready` / `sys.discover` payload for a journal session.
#[must_use]
pub fn ready_payload(journal_root: &Path, now: Timestamp, extra_ops: &[&str]) -> Value {
    let zone = solstone_core_journal_config::owner_zone(journal_root);
    let tz_name = zone.iana_name().unwrap_or("UTC").to_owned();
    let today_date = now.to_zoned_datetime(zone).date();
    let today = format!(
        "{:04}-{:02}-{:02}",
        today_date.year(),
        today_date.month(),
        today_date.day()
    );
    let mut ops: Vec<&str> = BUILTIN_OPS.to_vec();
    for &op in extra_ops {
        if !BUILTIN_OPS.contains(&op) && !ops.contains(&op) {
            ops.push(op);
        }
    }
    json!({
        "proto": TILE_PROTO,
        "v": TILE_PROTO_VERSION,
        "capabilities": {
            "features": extra_ops.iter().map(|op| ((*op).to_owned(),json!("available"))).collect::<Map<String,Value>>(),
            "ops": ops,
            "max_message_bytes": MAX_MESSAGE_BYTES,
            "max_page_bytes": DEFAULT_PAGE_BYTES,
            "max_thumbnail_raw_bytes": MAX_THUMBNAIL_RAW_BYTES,
            "store": {
                "max_key_bytes": MAX_STORE_KEY_BYTES,
                "max_value_bytes": MAX_STORE_VALUE_BYTES,
                "max_keys": MAX_STORE_KEYS,
                "max_total_bytes": MAX_STORE_TOTAL_BYTES,
            }
        },
        "context": {
            "timezone": tz_name,
            "today": today, "params": {},
        }
    })
}

fn is_safe_relative_dashboard_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.bytes().any(|b| b < 0x20 || b == 0x7f || b == b'\\')
}

fn reply_ok(id: &RequestId, result: Value) -> Value {
    json!({
        "proto": TILE_PROTO,
        "v": TILE_PROTO_VERSION,
        "id": id,
        "ok": true,
        "result": result,
    })
}

fn reply_err(id: &RequestId, err: EnvelopeError) -> Value {
    json!({
        "proto": TILE_PROTO,
        "v": TILE_PROTO_VERSION,
        "id": id,
        "ok": false,
        "error": {
            "code": err.code.as_wire(),
            "message": err.message,
        }
    })
}

/// Dispatch one raw JSON `tp-data` request frame (`<= 65,536 B`) against an
/// already-verified live [`TileSession`]. Guarantees the serialized
/// `tile_reply` never exceeds [`MAX_MESSAGE_BYTES`].
pub fn dispatch_raw_message(
    raw_bytes: &[u8],
    ctx: &TileOpContext<'_>,
    handler: &dyn TileOpHandler,
    resolver: &dyn RecordOpenResolver,
) -> Result<DispatchResult, EnvelopeError> {
    if raw_bytes.len() > MAX_MESSAGE_BYTES {
        return Err(EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            format!("message exceeds {MAX_MESSAGE_BYTES} bytes"),
        ));
    }
    let req: TileRequest = serde_json::from_slice(raw_bytes).map_err(|e| {
        EnvelopeError::new(EnvelopeErrorCode::Invalid, format!("invalid envelope: {e}"))
    })?;
    if req.proto != TILE_PROTO || req.v != TILE_PROTO_VERSION || !req.id.is_valid() {
        return Err(EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            "envelope proto, version, or id is invalid",
        ));
    }
    Ok(dispatch_request(&req, ctx, handler, resolver))
}

/// Dispatch a parsed [`TileRequest`], capping the serialized `tile_reply` at
/// [`MAX_MESSAGE_BYTES`] (`temporary_failure` on overflow).
pub fn dispatch_request(
    req: &TileRequest,
    ctx: &TileOpContext<'_>,
    handler: &dyn TileOpHandler,
    resolver: &dyn RecordOpenResolver,
) -> DispatchResult {
    let kv = TileKvStore::new(ctx.journal_root);
    let mut host_action: Option<HostAction> = None;

    let outcome: Result<Value, EnvelopeError> = match req.op.as_str() {
        "sys.discover" => {
            if !req.params.is_empty() {
                Err(EnvelopeError::new(
                    EnvelopeErrorCode::Invalid,
                    "sys.discover takes no parameters",
                ))
            } else {
                Ok(ready_payload(ctx.journal_root, ctx.now, handler.ops()))
            }
        }
        "store.get" => match exact_str_param(&req.params, "key", &["key"]) {
            Ok(key) => kv
                .get(&ctx.session.tile_id, Some(&ctx.session.manifest_cid), key)
                .map(|val| json!({ "value": val }))
                .map_err(map_kv_error),
            Err(e) => Err(e),
        },
        "store.put" => match exact_put_params(&req.params) {
            Ok((key, value)) => kv
                .put(
                    &ctx.session.tile_id,
                    Some(&ctx.session.manifest_cid),
                    key,
                    value,
                )
                .map(|stats| {
                    json!({
                        "ok": true,
                        "used_keys": stats.used_keys,
                        "used_bytes": stats.used_bytes,
                    })
                })
                .map_err(map_kv_error),
            Err(e) => Err(e),
        },
        "store.delete" => match exact_str_param(&req.params, "key", &["key"]) {
            Ok(key) => kv
                .delete(&ctx.session.tile_id, Some(&ctx.session.manifest_cid), key)
                .map(|(deleted, stats)| {
                    json!({
                        "deleted": deleted,
                        "used_keys": stats.used_keys,
                        "used_bytes": stats.used_bytes,
                    })
                })
                .map_err(map_kv_error),
            Err(e) => Err(e),
        },
        "store.list" => match optional_str_param(&req.params, "prefix") {
            Ok(prefix) => kv
                .list(
                    &ctx.session.tile_id,
                    Some(&ctx.session.manifest_cid),
                    prefix,
                )
                .map(|(keys, stats)| {
                    json!({
                        "keys": keys,
                        "used_keys": stats.used_keys,
                        "used_bytes": stats.used_bytes,
                    })
                })
                .map_err(map_kv_error),
            Err(e) => Err(e),
        },
        "host.openRecord" => match exact_str_param(&req.params, "handle", &["handle"]) {
            Ok(token) => {
                let Some(target) = handler.record(ctx, token) else {
                    return DispatchResult {
                        tile_reply: reply_err(
                            &req.id,
                            EnvelopeError::new(
                                EnvelopeErrorCode::NotAvailable,
                                "record handle is not available for this tile session",
                            ),
                        ),
                        host_action: None,
                    };
                };
                match resolver.resolve_live(ctx.journal_root, &target, ctx.now) {
                    Ok(Some(dashboard_path)) => {
                        if !is_safe_relative_dashboard_path(&dashboard_path) {
                            Err(EnvelopeError::new(
                                EnvelopeErrorCode::TemporaryFailure,
                                "could not verify record right now",
                            ))
                        } else {
                            host_action = Some(HostAction::OpenRecord {
                                target_kind: target.kind_token().to_owned(),
                                dashboard_path,
                            });
                            // Deliberately omit dashboard_path from tile_reply!
                            Ok(json!({ "opened": true }))
                        }
                    }
                    Ok(None) => Err(EnvelopeError::new(
                        EnvelopeErrorCode::NotAvailable,
                        "record is no longer available",
                    )),
                    Err(_) => Err(EnvelopeError::new(
                        EnvelopeErrorCode::TemporaryFailure,
                        "could not verify record right now",
                    )),
                }
            }
            Err(e) => Err(e),
        },
        op => {
            if handler.ops().contains(&op) {
                handler.handle(ctx, op, &req.params)
            } else {
                Err(EnvelopeError::new(
                    EnvelopeErrorCode::NotAvailable,
                    format!("unsupported operation '{op}'"),
                ))
            }
        }
    };

    let tile_reply = match outcome {
        Ok(val) => {
            let candidate = reply_ok(&req.id, val);
            let encoded_len = serde_json::to_vec(&candidate).map_or(usize::MAX, |v| v.len());
            if encoded_len > MAX_MESSAGE_BYTES {
                host_action = None;
                reply_err(
                    &req.id,
                    EnvelopeError::new(
                        EnvelopeErrorCode::TemporaryFailure,
                        format!("reply exceeded {MAX_MESSAGE_BYTES}-byte transport limit"),
                    ),
                )
            } else {
                candidate
            }
        }
        Err(err) => {
            host_action = None;
            let code = err.code;
            let candidate = reply_err(&req.id, err);
            let encoded_len = serde_json::to_vec(&candidate).map_or(usize::MAX, |v| v.len());
            if encoded_len > MAX_MESSAGE_BYTES {
                reply_err(
                    &req.id,
                    EnvelopeError::new(
                        code,
                        format!("error reply exceeded {MAX_MESSAGE_BYTES}-byte transport limit"),
                    ),
                )
            } else {
                candidate
            }
        }
    };

    DispatchResult {
        tile_reply,
        host_action,
    }
}

fn exact_str_param<'a>(
    params: &'a Map<String, Value>,
    key: &str,
    allowed: &[&str],
) -> Result<&'a str, EnvelopeError> {
    if params.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            "unexpected parameter",
        ));
    }
    params.get(key).and_then(Value::as_str).ok_or_else(|| {
        EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            format!("missing string '{key}'"),
        )
    })
}

fn optional_str_param<'a>(
    params: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a str>, EnvelopeError> {
    if params.keys().any(|k| k != key) {
        return Err(EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            "unexpected parameter",
        ));
    }
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            format!("'{key}' must be a string"),
        )),
    }
}

fn exact_put_params(params: &Map<String, Value>) -> Result<(&str, &str), EnvelopeError> {
    if params.keys().any(|k| k != "key" && k != "value") {
        return Err(EnvelopeError::new(
            EnvelopeErrorCode::Invalid,
            "unexpected parameter",
        ));
    }
    let key = params
        .get("key")
        .and_then(Value::as_str)
        .ok_or_else(|| EnvelopeError::new(EnvelopeErrorCode::Invalid, "missing string 'key'"))?;
    let value = params
        .get("value")
        .and_then(Value::as_str)
        .ok_or_else(|| EnvelopeError::new(EnvelopeErrorCode::Invalid, "missing string 'value'"))?;
    Ok((key, value))
}

fn map_kv_error(err: KvError) -> EnvelopeError {
    match err {
        KvError::Invalid(m) => EnvelopeError::new(EnvelopeErrorCode::Invalid, m),
        KvError::Quota(m) => EnvelopeError::new(EnvelopeErrorCode::Quota, m),
        KvError::SessionStale | KvError::TileNotFound => EnvelopeError::new(
            EnvelopeErrorCode::NotAvailable,
            "tile session is no longer active",
        ),
        KvError::RegistryCorrupt(_) | KvError::StoreCorrupt(_) => EnvelopeError::new(
            EnvelopeErrorCode::TemporaryFailure,
            "tile store unavailable",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{InlineManifestInput, InlineResourceInput, build_inline_masl_package};
    use crate::model::TileOrigin;
    use crate::session::TileSessionTable;
    use crate::store::RegistryStore;
    use std::collections::BTreeMap;

    struct OversizedHandler;
    impl TileOpHandler for OversizedHandler {
        fn ops(&self) -> &[&'static str] {
            &["test.huge"]
        }
        fn handle(
            &self,
            _ctx: &TileOpContext<'_>,
            _op: &str,
            _params: &Map<String, Value>,
        ) -> Result<Value, EnvelopeError> {
            Ok(json!({ "blob": "x".repeat(MAX_MESSAGE_BYTES + 100) }))
        }
    }

    struct StubResolver(Option<String>);
    impl RecordOpenResolver for StubResolver {
        fn resolve_live(
            &self,
            _journal_root: &Path,
            _target: &TileRecordTarget,
            _now: Timestamp,
        ) -> Result<Option<String>, String> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn oversized_handler_reply_and_host_open_separation() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let pkg = build_inline_masl_package(
            InlineManifestInput {
                name: "Env".into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                headers: BTreeMap::new(),
                bytes: b"<h1>e</h1>".to_vec(),
            }],
            1024 * 1024,
        )
        .unwrap();
        let rec = store
            .import_owner_package(
                pkg,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap()
            .record;
        let mut sessions = TileSessionTable::new();
        let sess = sessions.open(tmp.path(), &rec.tile_id, 10).unwrap();
        let other = sessions.open(tmp.path(), &rec.tile_id, 11).unwrap();
        let mut permits: Vec<_> = (0..4).map(|_| sess.begin_read().unwrap()).collect();
        assert!(sess.clone().begin_read().is_none());
        assert!(other.begin_read().is_some());
        permits.pop();
        assert!(sess.begin_read().is_some());
        let codec = TileHandleCodec::ephemeral().unwrap();
        let reference = codec.seal_reference(&sess, &42_u32).unwrap();
        assert_eq!(codec.open_reference::<u32>(&sess, &reference), Some(42));
        assert_eq!(codec.open_reference::<u32>(&other, &reference), None);
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let ctx = TileOpContext {
            journal_root: tmp.path(),
            session: &sess,
            codec: &codec,
            cancelled: std::sync::Arc::new(|| false),
            now,
        };

        // Oversized TileOpHandler reply becomes temporary_failure (<= 64 KiB).
        let huge = serde_json::to_vec(&json!({
            "proto": TILE_PROTO, "v": 1, "id": "r1", "op": "test.huge"
        }))
        .unwrap();
        let res =
            dispatch_raw_message(&huge, &ctx, &OversizedHandler, &DenyAllRecordResolver).unwrap();
        assert_eq!(res.tile_reply["ok"], false);
        assert_eq!(res.tile_reply["error"]["code"], "temporary_failure");
        assert!(serde_json::to_vec(&res.tile_reply).unwrap().len() <= MAX_MESSAGE_BYTES);

        // host.openRecord puts dashboard_path ONLY in host_action, never inside tile_reply.
        let handle = codec
            .seal_handle(
                &rec.tile_id,
                &sess.session_id,
                &rec.active.manifest_cid,
                &TileRecordTarget::Day {
                    day: "20261206".into(),
                },
            )
            .unwrap();
        let open_req = serde_json::to_vec(&json!({
            "proto": TILE_PROTO, "v": 1, "id": 7, "op": "host.openRecord",
            "params": { "handle": handle }
        }))
        .unwrap();
        let live = dispatch_raw_message(
            &open_req,
            &ctx,
            &EmptyOpHandler,
            &StubResolver(Some("/app/activities/20261206".into())),
        )
        .unwrap();
        assert_eq!(live.tile_reply["ok"], true);
        assert_eq!(live.tile_reply["result"], json!({ "opened": true }));
        assert!(!live.tile_reply.to_string().contains("/app/activities"));
        assert_eq!(
            live.host_action,
            Some(HostAction::OpenRecord {
                target_kind: "day".into(),
                dashboard_path: "/app/activities/20261206".into(),
            })
        );

        // Absent / deleted target -> not_available + host_action None.
        let absent =
            dispatch_raw_message(&open_req, &ctx, &EmptyOpHandler, &StubResolver(None)).unwrap();
        assert_eq!(absent.tile_reply["ok"], false);
        assert_eq!(absent.tile_reply["error"]["code"], "not_available");
        assert_eq!(absent.host_action, None);

        // Unsafe non-relative resolver paths fail closed with host_action None.
        for bad in [
            "https://evil.example/app",
            "//evil.example/app",
            "/app/ok\r\nX-Injected: 1",
        ] {
            let rej = dispatch_raw_message(
                &open_req,
                &ctx,
                &EmptyOpHandler,
                &StubResolver(Some(bad.into())),
            )
            .unwrap();
            assert_eq!(rej.tile_reply["ok"], false);
            assert_eq!(rej.tile_reply["error"]["code"], "temporary_failure");
            assert_eq!(rej.host_action, None);
        }

        // Oversized unknown operation name cannot push reply_err past MAX_MESSAGE_BYTES.
        let huge_op = "x".repeat(MAX_MESSAGE_BYTES - 100);
        let huge_op_req = serde_json::to_vec(&json!({
            "proto": TILE_PROTO, "v": 1, "id": "r2", "op": huge_op
        }))
        .unwrap();
        assert!(huge_op_req.len() <= MAX_MESSAGE_BYTES);
        let err_res =
            dispatch_raw_message(&huge_op_req, &ctx, &EmptyOpHandler, &DenyAllRecordResolver)
                .unwrap();
        assert_eq!(err_res.tile_reply["ok"], false);
        assert!(serde_json::to_vec(&err_res.tile_reply).unwrap().len() <= MAX_MESSAGE_BYTES);
    }
}
