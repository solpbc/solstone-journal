// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::time::Duration;

use serde::{Deserialize, Serialize};
use solstone_core_journal_config::work_priority::WorkPriority;

use crate::error::WireRequestError;
use crate::partition::{Partition, journal_alias_form, partition_for};

/// A recognized task-service command retaining its exact original wire argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownTaskArgv {
    raw: Vec<String>,
}

impl KnownTaskArgv {
    fn new(raw: Vec<String>) -> Self {
        Self { raw }
    }

    pub fn as_wire(&self) -> &[String] {
        &self.raw
    }
}

/// Typed task command categories accepted by the ordinary bus path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskArgv {
    Think(KnownTaskArgv),
    Indexer(KnownTaskArgv),
    Importer(KnownTaskArgv),
    Brain(KnownTaskArgv),
    Maintenance(KnownTaskArgv),
    Heartbeat(KnownTaskArgv),
    FacetCandidates(KnownTaskArgv),
    /// A forward-compatible ordinary-bus command outside the current census.
    Unknown {
        raw: Vec<String>,
    },
}

impl TaskArgv {
    pub fn from_wire(raw: Vec<String>) -> Result<Self, WireRequestError> {
        if raw.is_empty() {
            return Err(WireRequestError::MissingCommand);
        }

        let alias = journal_alias_form(&raw);
        let known = matches!(
            alias.first().map(String::as_str),
            Some("solstone" | "journal")
        )
        .then(|| alias.get(1).map(String::as_str))
        .flatten();
        let task = KnownTaskArgv::new(raw.clone());
        match known {
            Some("think") => Ok(Self::Think(task)),
            Some("indexer") => Ok(Self::Indexer(task)),
            Some("importer") => Ok(Self::Importer(task)),
            Some("brain") => Ok(Self::Brain(task)),
            Some("maintenance") => Ok(Self::Maintenance(task)),
            Some("heartbeat") => Ok(Self::Heartbeat(task)),
            Some("facet-candidates") => Ok(Self::FacetCandidates(task)),
            _ => Ok(Self::Unknown { raw }),
        }
    }

    pub fn as_wire(&self) -> &[String] {
        match self {
            Self::Think(value)
            | Self::Indexer(value)
            | Self::Importer(value)
            | Self::Brain(value)
            | Self::Maintenance(value)
            | Self::Heartbeat(value)
            | Self::FacetCandidates(value) => value.as_wire(),
            Self::Unknown { raw } => raw,
        }
    }

    pub fn partition(&self) -> Partition {
        partition_for(self.as_wire())
    }
}

/// A non-empty argv admitted solely by the scheduler-facing construction path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledArgv {
    raw: Vec<String>,
}

impl ScheduledArgv {
    pub fn from_wire(raw: Vec<String>) -> Result<Self, WireRequestError> {
        if raw.is_empty() {
            return Err(WireRequestError::MissingCommand);
        }
        Ok(Self { raw })
    }

    pub fn as_wire(&self) -> &[String] {
        &self.raw
    }

    pub fn partition(&self) -> Partition {
        partition_for(&self.raw)
    }
}

/// The wire fields carried by a supervisor task request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireTaskRequest {
    pub cmd: Option<Vec<String>>,
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    pub day: Option<String>,
    pub scheduler_name: Option<String>,
    #[serde(default)]
    pub queue_if_active_cmd_differs: bool,
    pub priority: Option<WorkPriority>,
}

/// Internal provenance attached only to automatic whole-day catchup dispatches.
///
/// This deliberately has no wire representation. Bus decoders always leave it
/// absent, so an inbound callosum request cannot claim automatic-catchup state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyCatchupProvenance {
    pub day: String,
}

/// A decoded ordinary bus request. It cannot carry a schedule-only argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusTaskRequest {
    pub cmd: TaskArgv,
    pub reference: String,
    pub day: Option<String>,
    pub scheduler_name: Option<String>,
    pub queue_if_active_cmd_differs: bool,
    pub priority: Option<WorkPriority>,
    pub daily_catchup_provenance: Option<DailyCatchupProvenance>,
}

impl BusTaskRequest {
    /// Decode an ordinary bus message. Its return type intentionally cannot
    /// produce `ExecutionRequest::Scheduled`; scheduled work requires an
    /// internal `ScheduledRequest`.
    pub fn decode(
        wire: WireTaskRequest,
        fallback_reference: impl Into<String>,
    ) -> Result<Self, WireRequestError> {
        let cmd = TaskArgv::from_wire(wire.cmd.ok_or(WireRequestError::MissingCommand)?)?;
        Ok(Self {
            cmd,
            reference: wire.reference.unwrap_or_else(|| fallback_reference.into()),
            day: wire.day,
            scheduler_name: wire.scheduler_name,
            queue_if_active_cmd_differs: wire.queue_if_active_cmd_differs,
            daily_catchup_provenance: None,
            priority: wire.priority,
        })
    }
}

/// Scheduler-created work preserving a schedule's open argv grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledRequest {
    pub cmd: ScheduledArgv,
    /// Budget from the configuration that admitted this scheduled run.
    pub max_runtime: Option<Duration>,
    pub reference: String,
    pub day: Option<String>,
    /// Completion bookkeeping is absent for event-triggered schedule followups.
    pub scheduler_name: Option<String>,
}

impl ScheduledRequest {
    /// Construct scheduler-originated work with no day context.
    pub fn new(
        cmd: ScheduledArgv,
        reference: impl Into<String>,
        scheduler_name: impl Into<String>,
    ) -> Self {
        Self {
            cmd,
            reference: reference.into(),
            day: None,
            scheduler_name: Some(scheduler_name.into()),
            max_runtime: None,
        }
    }
}

/// Work accepted by a future queue from either its bus or scheduler boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionRequest {
    Bus(BusTaskRequest),
    Scheduled(ScheduledRequest),
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{BusTaskRequest, WireTaskRequest};

    #[test]
    fn malformed_priority_never_decodes_as_live_work() {
        for value in [
            json!({"band":"wrong","source_time":1}),
            json!({"band":"now","source_time":-1}),
            json!("1:0"),
        ] {
            assert!(
                serde_json::from_value::<WireTaskRequest>(
                    json!({"cmd":["journal","think"],"priority":value})
                )
                .is_err()
            );
        }
        let wire: WireTaskRequest = serde_json::from_value(json!({"cmd":["journal","think"],"priority":{"band":"import","source_time":20260101120000u64}})).unwrap();
        assert_eq!(
            BusTaskRequest::decode(wire, "valid")
                .unwrap()
                .priority
                .unwrap()
                .to_string(),
            "4:20260101120000"
        );
    }

    #[test]
    fn wire_decode_cannot_supply_daily_catchup_provenance() {
        let wire: WireTaskRequest = serde_json::from_value(json!({
            "cmd": ["journal", "think", "--day", "20260101"],
            "daily_catchup_provenance": {
                "day": "20260101",
                "reference": "forged",
                "admitted_generation": 99,
                "fingerprint": "forged"
            }
        }))
        .expect("wire request");
        assert!(
            BusTaskRequest::decode(wire, "fallback")
                .expect("decoded request")
                .daily_catchup_provenance
                .is_none()
        );
    }
}
