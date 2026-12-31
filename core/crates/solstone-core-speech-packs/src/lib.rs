// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Dark host speech model data catalog, storage, installer, RAII generation
//! leases, crash reconciliation, and multi-journal garbage collection.
//!
//! This crate manages reconstructable model data packs strictly outside journal
//! folders, signed application bundles, and executable runtime roots. Authoritative
//! owner intent (`auto_download`, per-language opt-outs) travels with each
//! journal's portable configuration and is passed per call as
//! [`JournalSpeechIntent`]. This crate never stores account-level owner intent,
//! never downloads executables into writable model storage, and never issues
//! hosted audio calls.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod disk;
pub mod installer;
pub mod paths;
pub mod policy;
pub mod types;

#[cfg(test)]
mod tests;

pub use catalog::{
    AdapterKind, COHERE_NANO_COREML_FAMILY_ID, COHERE_NANO_COREML_KO_PROFILE_ID,
    COHERE_NANO_COREML_NOTICE_BYTES, COHERE_NANO_COREML_RECIPE_TOML,
    COHERE_NANO_COREML_VI_PROFILE_ID, COHERE_NANO_EXT_FAMILY_ID, COHERE_NANO_EXT_R1_KO_PROFILE_ID,
    COHERE_NANO_EXT_R1_NOTICE_BYTES, COHERE_NANO_EXT_R1_RECIPE_TOML,
    COHERE_NANO_EXT_R1_VI_PROFILE_ID, CatalogError, FamilyDescriptor, HelperProtocol,
    INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_R1_HI_PROFILE_ID, INDIC_600M_EXT2_R1_NOTICE_BYTES,
    INDIC_600M_EXT2_R1_RECIPE_TOML, INDIC_600M_EXT2_R1_TE_PROFILE_ID, JA_HAAS_FAMILY_ID,
    JA_HAAS_R1_JA_PROFILE_ID, JA_HAAS_R1_NOTICE_BYTES, JA_HAAS_R1_RECIPE_TOML,
    KO_NANO_EXT_FAMILY_ID, KO_NANO_EXT_R1_KO_PROFILE_ID, KO_NANO_EXT_R1_NOTICE_BYTES,
    KO_NANO_EXT_R1_RECIPE_TOML, MemberRole, NARA_SAR_EXT2_FAMILY_ID,
    NARA_SAR_EXT2_R1_MY_PROFILE_ID, NARA_SAR_EXT2_R1_NOTICE_BYTES, NARA_SAR_EXT2_R1_RECIPE_TOML,
    PATHUMMA_0_6B_EXT2_FAMILY_ID, PATHUMMA_0_6B_EXT2_R1_NOTICE_BYTES,
    PATHUMMA_0_6B_EXT2_R1_RECIPE_TOML, PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
    PERKUTUT_0_6B_EXT2_FAMILY_ID, PERKUTUT_0_6B_EXT2_R1_ID_PROFILE_ID,
    PERKUTUT_0_6B_EXT2_R1_NOTICE_BYTES, PERKUTUT_0_6B_EXT2_R1_RECIPE_TOML, PackMember,
    ProfileDescriptor, SpeechPackCatalog, VI_NANO_EXT_FAMILY_ID, VI_NANO_EXT_R1_NOTICE_BYTES,
    VI_NANO_EXT_R1_RECIPE_TOML, VI_NANO_EXT_R1_VI_PROFILE_ID, X_ASR_ZH_EN_EXT2_FAMILY_ID,
    X_ASR_ZH_EN_EXT2_R1_NOTICE_BYTES, X_ASR_ZH_EN_EXT2_R1_RECIPE_TOML,
    X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, cohere_language_tag,
};
pub use disk::{
    DEFAULT_HEADROOM_BYTES, DiskSpaceProvider, OsDiskSpaceProvider, PackPlan, compute_pack_plan,
};
pub use installer::{
    FetchAuthority, FetchTransport, FileStageOps, GcReport, HostSpeechPackConfig,
    HostSpeechPackManager, JobOrigin, NetworkMeteredProvider, NoopWakeSink, OsFileStageOps,
    PackReadinessProbe, PartialReclaimReport, ProductionFetchAuthority, ProductionFetchTransport,
    ReconcileReport, RemovePackReport, SpeechPackError, StaticMeteredProvider,
    StructuralNoticeProbe, WakeEvent, WakeSink,
};
#[cfg(feature = "runtime-fetch-test")]
pub use installer::{FixtureFetchAuthority, LoopbackFetchTransport};
pub use paths::SpeechPackPaths;
pub use policy::{
    InstallFailureRecord, InstallationRecord, JobRecord, JournalClaimRecord, JournalFamilyRecord,
    LanguageClaim, PublishedGenerationRef, REGISTRY_SCHEMA_VERSION, RegistryState,
    RollbackActivationSnapshot, StoreError, UpgradeFailureRecord,
};
pub use types::{
    ActiveOperation, CancelOutcome, CancelReceipt, GenerationUseLease, HostPackReadinessState,
    HostPackSnapshot, InstalledPackGeneration, JournalScope, JournalSpeechIntent,
    MeteredConnectionState, MeteredOverride, NoticeSource, OperationKind, PackDemand,
    PackNoticeDocument, PackStorageAccounting, PackTransferEstimate, PackUpdateStatus,
    format_operation_id, journal_binding_id_for_path, parse_operation_id,
};
