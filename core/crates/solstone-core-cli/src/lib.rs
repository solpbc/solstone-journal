// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use solstone_core_format::segment::segment_key;

pub use solstone_core_cli_boundary::DESCRIBE_USAGE;

#[cfg(test)]
#[path = "../../solstone-core-system-health/tests/support/fixtures.rs"]
mod health_text_fixture;

macro_rules! speaker_resolve_usage {
    () => {
        "  solstone-core speaker-resolve <accumulate-voiceprints|write-owner-centroid|rebuild-owner-centroid|write-owner-candidate|read-owner-candidate|screen-owner-contamination|clear-owner-candidate|write-voiceprint|remove-voiceprint|backfill-voiceprint-last-seen|write-stub-labels|write-full-labels|patch-labels|restore-label-rows|append-correction|wipe-speaker-artifacts|identify|undo-identify|bootstrap-voiceprints|seed-from-imports|merge-names|backfill|backfill-status>\n"
    };
}

// Embedded callers and the terminal share the same command inventory.
macro_rules! core_usage_syntax {
    () => {
        concat!(
            "  solstone-core --version\n  solstone-core warm [--json]\n  solstone-core check [--json]\n  solstone-core setup-copy [-h] [--json]\n  solstone-core assets\n  solstone-core doctor [--verbose] [--json | --jsonl] [--port PORT] [--feature NAME] [--readiness]\n  solstone-core journal-path [--journal PATH] [--create]\n  solstone-core indexer [--journal PATH] [--reset] [--rebuild-edges] [--rescan | --rescan-full | --rescan-file PATH]\n  solstone-core indexer search [QUERY] [--journal PATH] [--json] [--limit N] [--offset N] [--day DAY] [--day-from DAY] [--day-to DAY] [--facet FACET] [--agent AGENT] [--stream STREAM] [--time-bucket BUCKET] [--relax] [--counts] [--order relevance|recency]\n  solstone-core indexer counts [QUERY] [--journal PATH] [--json] [--day DAY] [--day-from DAY] [--day-to DAY] [--facet FACET] [--agent AGENT] [--stream STREAM] [--time-bucket BUCKET] [--relax]\n  solstone-core indexer agents [--journal PATH] [--json]\n  solstone-core indexer coverage [--journal PATH] [--json]\n  solstone-core indexer path-lookup [--journal PATH] [--json] [--apply]\n  solstone-core indexer classifications [--journal PATH] [--json] [--apply] [--drain]\n  solstone-core indexer drain [--journal PATH] [--json] [--force] [--budget-seconds N]\n  solstone-core journal-config read [--journal PATH]\n  solstone-core journal-config commit [--journal PATH] [--lock-timeout-ms N] --expect <fingerprint|absent>\n  solstone-core speaker-transcript-write\n",
            speaker_resolve_usage!(),
            "  solstone-core local probe-nvidia\n  solstone-core local plan\n  solstone-core local connect\n  solstone-core local install <pins|paths|fingerprint|verify|cuda|manifest|inspect|probe-binary|run> ...\n  solstone-core local generate\n  solstone-core generate --contract\n  solstone-core generate --one-shot\n  solstone-core generate --session --max-in-flight N\n  solstone-core brain refresh --session [--journal PATH] [--run-id ID] [--expect-fingerprint SHA256 | --expect-absent] [--bundled-runtime-fingerprint SHA256]\n  solstone-core brain prerequisite-renewal --session [--journal PATH] [--run-id ID] [--expect-fingerprint SHA256] [--bundled-runtime-fingerprint SHA256]\n  solstone-core brain record-runtime-failure [--journal PATH]\n  solstone-core brain inspect [--journal PATH] [--bundled-runtime-fingerprint SHA256]\n  solstone-core brain fingerprint\n  solstone journal convey --port PORT [--journal PATH]\n  solstone journal schedule [-v | --verbose] [-d | --debug]\n  solstone-core grab [DAY [STREAM [SEGMENT [SCREEN [FRAME_ID[,FRAME_ID...]]]]]] [--out PATH] [--force] [--json] [-v | --verbose] [-d | --debug] [-h | --help]\n  solstone-core spl service [-v | --verbose] [-d | --debug]\n  solstone-core supervisor [PORT] [--direct-port DIRECT_PORT] [--no-daily] [--journal PATH] [--no-convey] [--no-cortex] [--no-spl] [--no-schedule]\n",
            "  solstone journal top [-h] [-v | --verbose] [-d | --debug]\n  solstone journal health [-h] [-v | --verbose] [-d | --debug]\n  solstone journal health logs [-h] [-c N] [-f] [--since TIME] [--service NAME] [--grep PATTERN] [-v | --verbose] [-d | --debug]\n",
            "  solstone-core sense [-v | --verbose] [-d | --debug]\n",
            "  solstone-core navigate [-h | --help] PATH\n",
            "  solstone-core settings [-h | --help] [-v | --verbose] [-d | --debug] [convey [status [--json]]]\n",
            "  solstone-core contract <build|check> ...\n",
            "  solstone-core transcribe [-h] [--all] [--redo] [--backend {parakeet,parakeet-cpp,confidential}] [-v] [-d] [audio_path]\n",
            "  solstone-core facet-candidates [-h] [-v] [-d]\n  solstone-core install-models [--check | --force] [--variant {auto,cpu,cuda,coreml}]\n  solstone-core install-provider <name>\n  solstone-core thinking set-lane {local,byo,confidential} [--provider PROVIDER] [--model MODEL] [--journal PATH]\n",
            "  solstone-core streams [args...]\n",
            "  solstone-core importer [args...]\n",
            "  solstone-core segment [args...]\n",
            "  solstone-core backup [args...]\n",
            "  solstone-core journal-stats [args...]\n",
            "  solstone-core talent [args...]\n",
            "  solstone-core share [args...]\n",
            "  solstone-core experiences [args...]\n",
            "  solstone-core reprocess [args...]\n",
            "  solstone-core backfill-processing-records [args...]\n"
        )
    };
}

pub const USAGE: &str = concat!("Usage:\n", core_usage_syntax!());
pub const USAGE_COMMANDS: &str = core_usage_syntax!();

pub const SPEAKER_RESOLVE_USAGE: &str = speaker_resolve_usage!();
pub const THINK_USAGE: &str = "usage: solstone journal think [-h] [--day DAY] [--segment SEGMENT] [--refresh] [--from-scratch] [--segments] [--facet NAME] [--activity ID] [--reactivate] [--stream STREAM] [--flush] [--settle] [-j N] [--no-timeout] [--segment-workers N] [--no-activity-prompts] [--skip-talents SKIP_TALENTS] [--live] [--updated] [--weekly] [--cadence] [--dry-run] [--sense-batch] [-v] [-d]\n";
/// The usage line the ERROR path prints, verbatim from the reference.
/// It names `journal grab`, not `solstone-core grab`: the owner-facing verb
/// is `journal grab`, and the native dispatch is a POSIX exec into the same
/// process, so naming the internal binary here names a command the owner
/// never typed.
pub const GRAB_USAGE: &str =
    "usage: solstone journal grab [-h] [--out OUT] [--force] [--json] [-v] [-d] [args ...]\n";

/// The usage line native `journal navigate` prints for an argument error.
/// It names `journal navigate`, not `solstone-core navigate`, because that is
/// the command the owner typed.
pub const NAVIGATE_USAGE: &str = "usage: solstone journal navigate [-h] PATH\n";

/// Owner-facing grammar for the deterministic heartbeat pass.
pub const HEARTBEAT_USAGE: &str = "usage: solstone journal heartbeat [-h] [--force]\n";

pub const HEARTBEAT_HELP: &str = concat!(
    "usage: solstone journal heartbeat [-h] [--force]\n",
    "\n",
    "Run deterministic health repair pass\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
    "  --force     Run full check regardless of recency\n",
);

pub const JOURNAL_BRAIN_OWNER_SENTINEL: &str = "\u{1f}solstone-journal-brain-owner-v1";
pub const BRAIN_OWNER_USAGE: &str = "usage: solstone journal brain [-h] {status,refresh} ...\n";
pub const BRAIN_OWNER_HELP: &str = concat!(
    "usage: solstone journal brain [-h] {status,refresh} ...\n\n",
    "Active-brain status and bounded refresh CLI.\n\n",
    "positional arguments:\n  {status,refresh}\n    status              Show active-brain status\n    refresh             Run one bounded active-brain check\n\n",
    "options:\n  -h, --help          show this help message and exit\n",
);
pub const BRAIN_STATUS_HELP: &str = concat!(
    "usage: solstone journal brain status [-h] [--json]\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
    "  --json      Emit JSON instead of plain output\n",
);
pub const BRAIN_REFRESH_HELP: &str = concat!(
    "usage: solstone journal brain refresh [-h] [--json] [--expected-fingerprint EXPECTED_FINGERPRINT]\n",
    "                            [--expected-active-fingerprint]\n",
    "                            [--expect-active-fingerprint-absent]\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --json                Emit JSON instead of plain output\n",
    "  --expected-fingerprint EXPECTED_FINGERPRINT\n",
    "  --expected-active-fingerprint\n",
    "  --expect-active-fingerprint-absent\n",
);
pub const BRAIN_RENEW_PREREQUISITES_HELP: &str = concat!(
    "usage: solstone journal brain renew-prerequisites [-h]\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
);

/// `journal navigate --help` in the owner-facing command vocabulary.
/// It names `journal navigate`, not `solstone-core navigate`, because that is
/// the command the owner typed.
pub const NAVIGATE_HELP: &str = concat!(
    "usage: solstone journal navigate [-h] PATH\n",
    "\n",
    "Navigate the browser to a path.\n",
    "\n",
    "positional arguments:\n",
    "  PATH                  URL path to navigate to.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
);

pub const OPEN_USAGE: &str = "usage: solstone journal open [-h] [--print-url] [PATH]\n";

/// `journal open --help` in the owner-facing command vocabulary.
pub const OPEN_HELP: &str = concat!(
    "usage: solstone journal open [-h] [--print-url] [PATH]\n",
    "\n",
    "open your journal in your browser with a one-time link.\n",
    "\n",
    "positional arguments:\n",
    "  PATH          page to open (default: /)\n",
    "\n",
    "options:\n",
    "  -h, --help    show this help message and exit\n",
    "  --print-url   print the one-time link instead of opening a browser\n",
);

pub const SETTINGS_USAGE: &str = "usage: solstone journal settings [-h] [-v] [-d] {convey} ...\n";

pub const SETTINGS_HELP: &str = concat!(
    "usage: solstone journal settings [-h] [-v] [-d] {convey} ...\n",
    "\n",
    "Manage local journal settings\n",
    "\n",
    "positional arguments:\n",
    "  {convey}\n",
    "    convey       Manage convey settings\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

pub const SETTINGS_CONVEY_USAGE: &str =
    "usage: solstone journal settings convey [-h] {status} ...\n";

pub const SETTINGS_CONVEY_HELP: &str = concat!(
    "usage: solstone journal settings convey [-h] {status} ...\n",
    "\n",
    "positional arguments:\n",
    "  {status}\n",
    "    status    Show convey bind and dashboard URL status\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
);

pub const SETTINGS_STATUS_USAGE: &str =
    "usage: solstone journal settings convey status [-h] [--json]\n";

pub const SETTINGS_STATUS_HELP: &str = concat!(
    "usage: solstone journal settings convey status [-h] [--json]\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
    "  --json      Print machine-readable status.\n",
);

pub const CONTRACT_USAGE: &str = "usage: solstone journal contract [-h] {build,check} ...\n";
pub const CONTRACT_HELP: &str = concat!(
    "usage: solstone journal contract [-h] {build,check} ...\n\n",
    "Build and validate the journal contract bundle.\n\n",
    "positional arguments:\n  {build,check}\n",
    "    build               Build the contract bundle.\n",
    "    check               Check the bundle and journal files.\n\n",
    "options:\n  -h, --help            show this help message and exit\n",
);
pub const CONTRACT_BUILD_USAGE: &str =
    "usage: solstone journal contract build [-h] [--check] [--root PATH]\n";
pub const CONTRACT_BUILD_HELP: &str = concat!(
    "usage: solstone journal contract build [-h] [--check] [--root PATH]\n\n",
    "Build the journal contract bundle.\n\n",
    "options:\n  -h, --help            show this help message and exit\n",
    "  --check               Check whether the bundle is current without writing.\n",
    "  --root PATH           Contract checkout or installed-package root.\n",
);
pub const CONTRACT_CHECK_USAGE: &str =
    "usage: solstone journal contract check [-h] [--journal PATH]... [--root PATH]\n";
pub const CONTRACT_CHECK_HELP: &str = concat!(
    "usage: solstone journal contract check [-h] [--journal PATH]... [--root PATH]\n\n",
    "Check the bundle and journal files against their schemas.\n\n",
    "options:\n  -h, --help            show this help message and exit\n",
    "  --journal PATH        Additional journal root to validate (repeatable).\n",
    "  --root PATH           Contract checkout or installed-package root.\n",
);

/// `journal grab --help`, verbatim from the reference. The native verb
/// previously answered --help with the one-line usage above, losing every
/// argument description.
pub const GRAB_HELP: &str = concat!(
    "usage: solstone journal grab [-h] [--out OUT] [--force] [--json] [-v] [-d] [args ...]\n",
    "\n",
    "Walk observed screen frames and optionally write frame images.\n",
    "\n",
    "positional arguments:\n",
    "  args           Path tokens: [day] [stream] [segment] [screen] [frame-\n",
    "                 id[,frame-id...]]\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  --out OUT      Write the selected frame image here (.png, .jpg, .jpeg, or\n",
    "                 .webp).\n",
    "  --force        Replace an existing output path.\n",
    "  --json         Emit JSON instead of table or plain output.\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

/// `journal transcribe --help`, verbatim from the Python reference.
pub const TRANSCRIBE_HELP: &str = concat!(
    "usage: solstone journal transcribe [-h] [--all] [--redo]\n",
    "                          [--backend {parakeet,parakeet-cpp,confidential}]\n",
    "                          [-v] [-d]\n",
    "                          [audio_path]\n",
    "\n",
    "Transcribe audio files using pluggable STT and native speaker analysis\n",
    "\n",
    "positional arguments:\n",
    "  audio_path            Path to audio file in journal segment directory, e.g.\n",
    "                        HHMMSS_LEN/audio.flac\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --all                 Batch-transcribe all unprocessed audio segments in the\n",
    "                        journal\n",
    "  --redo                Reprocess file, overwriting existing outputs\n",
    "  --backend {parakeet,parakeet-cpp,confidential}\n",
    "                        STT backend to use (overrides config and resource-\n",
    "                        aware auto default)\n",
    "  -v, --verbose         Enable verbose output\n",
    "  -d, --debug           Enable debug logging\n",
);

/// The wrapped usage lines argparse prints on a `journal transcribe` error.
pub const TRANSCRIBE_USAGE: &str = concat!(
    "usage: solstone journal transcribe [-h] [--all] [--redo]\n",
    "                          [--backend {parakeet,parakeet-cpp,confidential}]\n",
    "                          [-v] [-d]\n",
    "                          [audio_path]\n",
);

pub const SUPERVISOR_USAGE: &str = concat!(
    "usage: solstone journal supervisor [-h] [--no-daily] [--no-cortex] [--no-spl]\n",
    "                          [--no-convey] [--no-schedule]\n",
    "                          [--journal JOURNAL] [--direct-port DIRECT_PORT]\n",
    "                          [-v] [-d]\n",
    "                          [port]\n",
);

pub const START_USAGE: &str = concat!(
    "usage: solstone journal start [-h] [--no-daily] [--no-cortex] [--no-spl]\n",
    "                     [--no-convey] [--no-schedule]\n",
    "                     [--hosted-parent] [--journal JOURNAL]\n",
    "                     [--direct-port DIRECT_PORT] [-v] [-d]\n",
    "                     [port]\n",
);

pub const SUPERVISOR_HELP: &str = concat!(
    "usage: solstone journal supervisor [-h] [--no-daily] [--no-cortex] [--no-spl]\n",
    "                          [--no-convey] [--no-schedule]\n",
    "                          [--journal JOURNAL] [--direct-port DIRECT_PORT]\n",
    "                          [-v] [-d]\n",
    "                          [port]\n",
    "\n",
    "Monitor journal system health\n",
    "\n",
    "positional arguments:\n",
    "  port               Convey port (0 = auto-select available port)\n",
    "\n",
    "options:\n",
    "  -h, --help         show this help message and exit\n",
    "  --no-daily         Disable daily processing run at midnight\n",
    "  --no-cortex        Do not start the Cortex server (run it manually for\n",
    "                     debugging)\n",
    "  --no-spl           Do not start the private network relay\n",
    "  --no-convey        Do not start the Convey web application\n",
    "  --no-schedule      Do not initialize or run the schedule engine\n",
    "  --journal JOURNAL  Use this path as the journal root instead of normal\n",
    "                     journal resolution.\n",
    "  --direct-port DIRECT_PORT\n",
    "                     Paired-device door port (default: 7657)\n",
    "  -v, --verbose      Enable verbose output\n",
    "  -d, --debug        Enable debug logging\n",
);

pub const START_HELP: &str = concat!(
    "usage: solstone journal start [-h] [--no-daily] [--no-cortex] [--no-spl]\n",
    "                     [--no-convey] [--no-schedule]\n",
    "                     [--hosted-parent] [--journal JOURNAL]\n",
    "                     [--direct-port DIRECT_PORT] [-v] [-d]\n",
    "                     [port]\n",
    "\n",
    "Monitor journal system health\n",
    "\n",
    "positional arguments:\n",
    "  port               Convey port (0 = auto-select available port)\n",
    "\n",
    "options:\n",
    "  -h, --help         show this help message and exit\n",
    "  --no-daily         Disable daily processing run at midnight\n",
    "  --no-cortex        Do not start the Cortex server (run it manually for\n",
    "                     debugging)\n",
    "  --no-spl           Do not start the private network relay\n",
    "  --no-convey        Do not start the Convey web application\n",
    "  --no-schedule      Do not initialize or run the schedule engine\n",
    "  --hosted-parent    Require the direct parent process to remain live\n",
    "  --journal JOURNAL  Use this path as the journal root instead of normal\n",
    "                     journal resolution.\n",
    "  --direct-port DIRECT_PORT\n",
    "                     Paired-device door port (default: 7657)\n",
    "  -v, --verbose      Enable verbose output\n",
    "  -d, --debug        Enable debug logging\n",
);

pub const HEALTH_USAGE: &str = "usage: solstone journal health [-h] [-v] [-d]\n";

pub const TOP_USAGE: &str = "usage: solstone journal top [-h] [-v] [-d]\n";

pub const TOP_HELP: &str = concat!(
    "usage: solstone journal top [-h] [-v] [-d]\n",
    "\nShow interactive service, observation, task, and brain activity.\n\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  enable verbose output\n",
    "  -d, --debug    enable debug output\n",
);

pub const UP_HELP: &str = concat!(
    "usage: solstone journal up [-h]\n",
    "\n",
    "Start the installed journal service if it is not running, then wait until it is ready.\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
);

pub const DOWN_HELP: &str = concat!(
    "usage: solstone journal down [-h]\n",
    "\n",
    "Stop the journal service.\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
);

pub const HEALTH_HELP: &str = concat!(
    "usage: solstone journal health [-h] [-v] [-d]\n",
    "\n",
    "Show the retained supervisor service status.\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  enable verbose output\n",
    "  -d, --debug    enable debug output\n",
);

pub const HEALTH_LOGS_USAGE: &str = "usage: solstone journal health logs [-h] [-c N] [-f] [--since TIME] [--service NAME] [--grep PATTERN] [-v] [-d]\n";

pub const HEALTH_LOGS_HELP: &str = concat!(
    "usage: solstone journal health logs [-h] [-c N] [-f] [--since TIME] [--service NAME] [--grep PATTERN] [-v] [-d]\n",
    "\nView operational service logs.\n\noptions:\n",
    "  -h, --help            show this help message and exit\n",
    "  -c N                  number of lines to show (default: 5)\n",
    "  -f                    follow log output\n",
    "  --since TIME          show rows at or after TIME\n",
    "  --service NAME        show rows for one service\n",
    "  --grep PATTERN        show rows matching PATTERN\n",
    "  -v, --verbose         enable verbose output\n",
    "  -d, --debug           enable debug output\n",
);

pub const SENSE_USAGE: &str = concat!(
    "usage: solstone journal sense [-h] [--day DAY] [-j JOBS]\n",
    "                    [--reprocess {screen,audio,image,all}] [--segment SEGMENT]\n",
    "                    [--stream STREAM] [--dry-run] [-v] [-d]\n",
);

pub const SENSE_HELP: &str = concat!(
    "usage: solstone journal sense [-h] [--day DAY] [-j JOBS]\n",
    "                    [--reprocess {screen,audio,image,all}] [--segment SEGMENT]\n",
    "                    [--stream STREAM] [--dry-run] [-v] [-d]\n",
    "\n",
    "Unified observe file processor\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --day DAY             Process files from specific day (YYYYMMDD format) instead of watching\n",
    "  -j JOBS, --jobs JOBS  Max concurrent screen-describe jobs when using --day (default: 1).\n",
    "  --reprocess {screen,audio,image,all}\n",
    "                        Delete existing screen or audio outputs and reprocess (requires --day)\n",
    "  --segment SEGMENT     Filter to specific segment (HHMMSS_LEN format, requires --day)\n",
    "  --stream STREAM       Filter to specific stream (requires --day)\n",
    "  --dry-run             Show what would be processed (or deleted with --reprocess) without making changes\n",
    "  -v, --verbose         Enable verbose output\n",
    "  -d, --debug           Enable debug logging\n",
);

pub const CORTEX_USAGE: &str = "usage: solstone journal cortex [-h] [-v] [-d]\n";

pub const CORTEX_HELP: &str = concat!(
    "usage: solstone journal cortex [-h] [-v] [-d]\n",
    "\n",
    "solstone Cortex Talent Manager\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

pub const CHECK_USAGE: &str = "usage: solstone journal check [-h] [--json]\n";

pub const CHECK_HELP: &str = concat!(
    "usage: solstone journal check [-h] [--json]\n",
    "\n",
    "Readiness verdict for bundled local journal models.\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
    "  --json      emit the readiness verdict as JSON for agents\n",
);

pub const INSTALL_MODELS_USAGE: &str = concat!(
    "usage: solstone journal install-models [-h] [--check | --force]\n",
    "                              [--required-only]\n",
    "                              [--variant {auto,cpu,cuda,coreml}]\n",
);

pub const INSTALL_MODELS_HELP: &str = concat!(
    "usage: solstone journal install-models [-h] [--check | --force]\n",
    "                              [--required-only]\n",
    "                              [--variant {auto,cpu,cuda,coreml}]\n",
    "\n",
    "install and verify solstone's bundled ML models (local STT plus bundled\n",
    "wespeaker/pyannote assets). default action checks the local STT artifacts and\n",
    "fetches if missing; --force re-fetches; --check verifies only and exits\n",
    "nonzero on any problem.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --check               verify bundled assets and local STT artifacts without\n",
    "                        fetching.\n",
    "  --force               ignore readiness and refetch/verify local STT\n",
    "                        artifacts.\n",
    "  --required-only       install or verify only bundled models required for\n",
    "                        journal readiness; do not fetch optional providers.\n",
    "  --variant {auto,cpu,cuda,coreml}\n",
    "                        journal variant to install or verify. auto honors\n",
    "                        JOURNAL_VARIANT on linux/x86_64, then autodetects.\n",
);

pub const INSTALL_PROVIDER_USAGE: &str = "usage: solstone journal install-provider [-h] name\n";

pub const INSTALL_PROVIDER_HELP: &str = concat!(
    "usage: solstone journal install-provider [-h] name\n",
    "\n",
    "Install or retry a provider runtime.\n",
    "\n",
    "positional arguments:\n",
    "  name        Provider to install: 'local' or 'parakeet'.\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
);

pub const THINKING_USAGE: &str = "usage: solstone journal thinking [-h] {set-lane,chatgpt} ...\n";

pub const THINKING_HELP: &str = concat!(
    "usage: solstone journal thinking [-h] {set-lane,chatgpt} ...\n",
    "\n",
    "Select the journal thinking lane or manage ChatGPT authentication.\n",
    "\n",
    "positional arguments:\n",
    "  {set-lane,chatgpt}\n",
    "    set-lane             Set the thinking lane (local, byo, or confidential)\n",
    "    chatgpt              Manage ChatGPT sign-in and tokens\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
);

pub const THINKING_CHATGPT_USAGE: &str =
    "usage: solstone journal thinking chatgpt [-h] {sign-in,sign-out,status,models} ...\n";

pub const THINKING_CHATGPT_HELP: &str = concat!(
    "usage: solstone journal thinking chatgpt [-h] {sign-in,sign-out,status,models} ...\n",
    "\n",
    "Manage ChatGPT sign-in, tokens, and model catalog.\n",
    "\n",
    "positional arguments:\n",
    "  {sign-in,sign-out,status,models}\n",
    "    sign-in              Sign in to ChatGPT via browser OAuth\n",
    "    sign-out             Sign out and revoke active ChatGPT credentials\n",
    "    status               Show current ChatGPT authentication status\n",
    "    models               List available ChatGPT models\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
);

pub const THINKING_CHATGPT_SIGN_IN_USAGE: &str =
    "usage: solstone journal thinking chatgpt sign-in [-h] [--journal PATH] [--no-browser]\n";
pub const THINKING_CHATGPT_SIGN_IN_HELP: &str = concat!(
    "usage: solstone journal thinking chatgpt sign-in [-h] [--journal PATH] [--no-browser]\n",
    "\n",
    "Sign in to ChatGPT via browser OAuth.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --journal PATH        Journal root\n",
    "  --no-browser          Do not open default browser automatically\n",
);

pub const THINKING_CHATGPT_SIGN_OUT_USAGE: &str =
    "usage: solstone journal thinking chatgpt sign-out [-h] [--journal PATH] [--forget]\n";
pub const THINKING_CHATGPT_SIGN_OUT_HELP: &str = concat!(
    "usage: solstone journal thinking chatgpt sign-out [-h] [--journal PATH] [--forget]\n",
    "\n",
    "Sign out and revoke active ChatGPT credentials.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --journal PATH        Journal root\n",
    "  --forget              Remove stored credential file and registration\n",
);

pub const THINKING_CHATGPT_STATUS_USAGE: &str =
    "usage: solstone journal thinking chatgpt status [-h] [--journal PATH] [--json]\n";
pub const THINKING_CHATGPT_STATUS_HELP: &str = concat!(
    "usage: solstone journal thinking chatgpt status [-h] [--journal PATH] [--json]\n",
    "\n",
    "Show current ChatGPT authentication status.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --journal PATH        Journal root\n",
    "  --json                Emit machine-readable JSON\n",
);

pub const THINKING_CHATGPT_MODELS_USAGE: &str =
    "usage: solstone journal thinking chatgpt models [-h] [--journal PATH] [--json]\n";
pub const THINKING_CHATGPT_MODELS_HELP: &str = concat!(
    "usage: solstone journal thinking chatgpt models [-h] [--journal PATH] [--json]\n",
    "\n",
    "List available ChatGPT models.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --journal PATH        Journal root\n",
    "  --json                Emit machine-readable JSON\n",
);

pub const THINKING_SET_LANE_USAGE: &str = concat!(
    "usage: solstone journal thinking set-lane [-h] {local,byo,confidential} ",
    "[--provider PROVIDER] [--model MODEL] [--journal PATH]\n",
);

pub const THINKING_SET_LANE_HELP: &str = concat!(
    "usage: solstone journal thinking set-lane [-h] {local,byo,confidential} ",
    "[--provider PROVIDER] [--model MODEL] [--journal PATH]\n",
    "\n",
    "Set the thinking lane used by generate.\n",
    "\n",
    "positional arguments:\n",
    "  {local,byo,confidential}\n",
    "                        Thinking lane to activate.\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "  --provider PROVIDER   BYO provider: anthropic, chatgpt, google, local, or openai\n",
    "  --model MODEL         Cloud BYO model name\n",
    "  --journal PATH        Journal root\n",
);

/// `journal facet-candidates --help`, verbatim from the reference.
pub const FACET_CANDIDATES_HELP: &str = concat!(
    "usage: solstone journal facet-candidates [-h] [-v] [-d]\n",
    "\n",
    "Record recurring facet review candidates.\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

/// The wrapped usage line argparse prints on a `journal facet-candidates` error.
pub const FACET_CANDIDATES_USAGE: &str =
    "usage: solstone journal facet-candidates [-h] [-v] [-d]\n";

/// `journal convey --help`, captured verbatim from the retained owner command.
pub const CONVEY_HELP: &str = concat!(
    "usage: solstone journal convey [-h] --port PORT [-v] [-d]\n",
    "\n",
    "Convey web interface\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  --port PORT    Port to serve on\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

/// The parse-error usage for `journal convey`.
pub const CONVEY_USAGE: &str = "usage: solstone journal convey [-h] --port PORT [-v] [-d]\n";

/// `journal schedule --help`, captured from the retained scheduler CLI.
pub const SCHEDULE_HELP: &str = concat!(
    "usage: solstone journal schedule [-h] [-v] [-d]\n",
    "\n",
    "Show scheduled tasks\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

/// The parse-error usage for `journal schedule`.
pub const SCHEDULE_USAGE: &str = "usage: solstone journal schedule [-h] [-v] [-d]\n";

/// The parse-error usage for `journal spl`.
pub const SPL_USAGE: &str = "usage: solstone journal spl [-h] [-v] [-d]\n";

pub const SPL_HELP: &str = concat!(
    "usage: solstone journal spl [-h] [-v] [-d]\n",
    "\n",
    "options:\n",
    "  -h, --help     show this help message and exit\n",
    "  -v, --verbose  Enable verbose output\n",
    "  -d, --debug    Enable debug logging\n",
);

/// The parse-error usage for `journal mcp`.
pub const MCP_USAGE: &str = "usage: solstone journal mcp [-h] {connect,service,local-door,status,token,pairing,oauth,permission,activity,probe} ...\n";

/// `journal mcp --help`.
pub const MCP_HELP: &str = concat!(
    "usage: solstone journal mcp [-h] {connect,service,local-door,status,token,pairing,oauth,permission,activity,probe} ...\n",
    "\n",
    "options:\n",
    "  -h, --help            show this help message and exit\n",
    "\n",
    "subcommands:\n",
    "  connect               show how to connect a local coding agent and check local MCP readiness\n",
    "  service               run the MCP endpoint\n",
    "  local-door            run the connection for agents on this computer\n",
    "  status                show MCP endpoint status\n",
    "  token                 manage MCP bearer tokens\n",
    "  pairing               manage the agent pairing code\n",
    "  oauth                 manage registered OAuth clients\n",
    "  permission            manage connection permissions\n",
    "  activity              show what connections asked for and how each request ended\n",
    "  probe                 invoke one MCP read without opening a port\n",
);

/// The help for each `journal mcp` subcommand, chosen by [`mcp_help`].
pub fn permission_kind_label(kind: &solstone_core_format::content::kinds::KindSpec) -> String {
    permission_kind_label_for(solstone_core_window_catalog::ENGLISH, kind)
}

pub fn permission_kind_label_for(
    locale: &str,
    kind: &solstone_core_format::content::kinds::KindSpec,
) -> String {
    let copy = kind
        .permission_copy
        .expect("registered permissions have copy");
    copy.render_label(|id| solstone_core_window_catalog::text(locale, id))
}

fn mcp_subcommand_help(locale: &str, words: &[&str]) -> String {
    match words {
        ["connect", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.connect.help", &[])
        }
        ["service", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.service.help", &[])
        }
        ["local-door", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.local.door.help", &[])
        }
        ["status", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.status.help", &[])
        }
        ["token", "create", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.token.create.help",
            &[],
        ),
        ["token", "list", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.token.list.help", &[])
        }
        ["token", "revoke", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.token.revoke.help",
            &[],
        ),
        ["token", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.token.help", &[])
        }
        ["pairing", "generate", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.pairing.generate.help",
            &[],
        ),
        ["pairing", "revoke", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.pairing.revoke.help",
            &[],
        ),
        ["pairing", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.pairing.help", &[])
        }
        ["oauth", "list", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.oauth.list.help", &[])
        }
        ["oauth", "revoke", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.oauth.revoke.help",
            &[],
        ),
        ["oauth", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.oauth.help", &[])
        }
        ["permission", "show", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.permission.show.help",
            &[],
        ),
        ["permission", "set", ..] => {
            let mut help = solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.host.mcp.permission.set.help.v3",
                &[],
            );
            help.push_str(&solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.host.mcp.permission.set.help.places.precision",
                &[],
            ));
            help.push_str(&solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.host.mcp.permission.set.help.tiles",
                &[],
            ));
            use std::fmt::Write as _;
            for kind in solstone_core_format::content::kinds::permission_kinds() {
                let copy = kind
                    .permission_copy
                    .expect("registered permissions have copy");
                let _ = writeln!(
                    help,
                    "  {:<12} {}: {}",
                    kind.stored_word,
                    copy.render_label(|id| solstone_core_window_catalog::text(locale, id)),
                    copy.render_description(|id| solstone_core_window_catalog::text(locale, id))
                );
                if kind.stored_word == "places" {
                    for (value, label_id, desc_id) in [
                        (
                            "full",
                            "journal.window.agents.permission.places.precision.full.label",
                            "journal.window.agents.permission.places.precision.full.description",
                        ),
                        (
                            "approx",
                            "journal.window.agents.permission.places.precision.approx.label",
                            "journal.window.agents.permission.places.precision.approx.description",
                        ),
                        (
                            "names",
                            "journal.window.agents.permission.places.precision.names.label",
                            "journal.window.agents.permission.places.precision.names.description",
                        ),
                    ] {
                        let _ = writeln!(
                            help,
                            "    {:<10} {}: {}",
                            value,
                            solstone_core_window_catalog::text(locale, label_id),
                            solstone_core_window_catalog::text(locale, desc_id)
                        );
                    }
                }
            }
            help
        }
        ["permission", "clear", ..] => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.permission.clear.help",
            &[],
        ),
        ["permission", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.permission.help", &[])
        }
        ["activity", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.activity.help", &[])
        }
        ["probe", ..] => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.probe.help", &[])
        }
        _ => solstone_core_cli_copy::render_for(locale, "journal.cli.host.mcp.help.v2", &[]),
    }
}

/// `journal mcp ... --help` prints the help of the deepest subcommand named
/// before the help flag; with none named, the `journal mcp` help.
fn mcp_help(locale: &str, args: &[OsString]) -> String {
    let words: Vec<&str> = args
        .iter()
        .take_while(|argument| *argument != OsStr::new("--help") && *argument != OsStr::new("-h"))
        .take(2)
        .filter_map(|argument| argument.to_str())
        .collect();
    mcp_subcommand_help(locale, &words)
}

pub const BACKFILL_FACET_IDS_USAGE: &str =
    "usage: solstone journal backfill-facet-ids [-h] [--commit]\n";

pub const BACKFILL_FACET_IDS_HELP: &str = concat!(
    "usage: solstone journal backfill-facet-ids [-h] [--commit]\n",
    "\n",
    "Backfill missing UUIDv4 identifiers across all facet declarations.\n",
    "\n",
    "options:\n",
    "  -h, --help  show this help message and exit\n",
    "  --commit    Write backfilled facet IDs to disk (default is dry run)\n",
);

pub const TALENT_USAGE: &str =
    "usage: solstone journal talent [-h] [-v] [-d] {list,show,passages,logs,log} ...\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Config(ConfigCommand),
    ConfigUsage,
    ConfigHelp,
    Doctor(solstone_core_doctor::args::DoctorArgs),
    DoctorUsage(solstone_core_doctor::args::DoctorUsageError),
    DoctorHelp,
    Setup(solstone_core_setup::args::SetupArgs),
    SetupUsage(solstone_core_setup::args::UsageError),
    SetupHelp,
    SetupCopy(Vec<OsString>),
    Version,
    Assets,
    Warm {
        json: bool,
    },
    Check {
        json: bool,
    },
    CheckUsage,
    CheckHelp,
    JournalPath(JournalPathOptions),
    Indexer(Box<IndexerCommand>),
    JournalConfig(JournalConfigCommand),
    SpeakerTranscriptWrite,
    SpeakerResolve(SpeakerResolveCommand),
    Local(LocalCommand),
    Generate(GenerateCommand),
    Brain(BrainCommand),
    JournalBrainOwner(JournalBrainOwnerCommand),
    Transcribe(TranscribeOptions),
    Think(Vec<OsString>),
    Thinking(ThinkingCommand),
    ThinkingUsage,
    ThinkingHelp,
    Streams(Vec<OsString>),
    Importer(Vec<OsString>),
    Segment(Vec<OsString>),
    Backup(Vec<OsString>),
    Maintenance(Vec<OsString>),
    TalentWorker(Vec<OsString>),
    /// Private: print what the possible-names talent would send for one
    /// segment directory, for evaluation. Never calls Generate or writes.
    PossibleNamesPacket(PathBuf),
    /// Private: print what the activity-media talent would send for one day,
    /// for evaluation. Never calls Generate or writes.
    ActivityMediaPacket {
        journal: PathBuf,
        day: String,
        window_min: Option<u32>,
    },
    ParentLossCoordinator(Vec<OsString>),
    JournalRouteInspect,
    JournalRouteRepair {
        lock_owner: String,
    },
    Reprocess(Vec<OsString>),
    JournalStats(Vec<OsString>),
    Talent(Vec<OsString>),
    Share(Vec<OsString>),
    Experiences(Vec<OsString>),
    Backfill(Vec<OsString>),
    BackfillFacetIds {
        commit: bool,
    },
    BackfillFacetIdsHelp,
    BackfillFacetIdsUsage,
    FacetCandidates,
    InstallModels(InstallModelsOptions),
    InstallModelsUsage,
    InstallModelsHelp,
    InstallProvider(InstallProviderOptions),
    InstallProviderUsage,
    InstallProviderHelp,
    Convey(ConveyOptions),
    ConveyHelp,
    ConveyUsage(ConveyUsageError),
    Schedule(ScheduleOptions),
    ScheduleHelp,
    ScheduleUsage(ScheduleUsageError),
    Grab(GrabCommand),
    Spl(SplCommand),
    SplUsage(SplUsageError),
    SplHelp,
    Mcp(McpCommand),
    McpUsage(McpUsageError),
    McpHelp(String),
    Sense(SenseOptions),
    SenseLibraryPhoto(Vec<PathBuf>),
    SenseEmailAttachment(PathBuf),
    SenseUsage,
    SenseHelp,
    Cortex(ServiceOptions),
    CortexUsage(CortexUsageError),
    CortexHelp,
    Supervisor(SupervisorOptions),
    SupervisorUsage,
    SupervisorInvalid(SupervisorUsageError),
    SupervisorHelp,
    StartUsage,
    StartInvalid(SupervisorUsageError),
    StartHelp,
    SupervisorLifecycleRedirect(&'static str),
    Health {
        verbose: bool,
        debug: bool,
    },
    HealthUsage,
    HealthHelp,
    Top {
        verbose: bool,
        debug: bool,
    },
    TopUsage,
    TopHelp,
    HealthLogs(HealthLogsArgs),
    HealthLogsUsage(HealthLogsArgs),
    HealthLogsHelp(HealthLogsArgs),
    Heartbeat {
        force: bool,
    },
    HeartbeatUsage,
    HeartbeatHelp,
    Service(ServiceParseOutcome),
    Navigate {
        path: String,
    },
    NavigateUsage,
    NavigateFacetRetired(&'static str),
    NavigateHelp,
    Open {
        path: String,
        print_url: bool,
    },
    OpenUsage,
    OpenHelp,
    Settings(SettingsCommand),
    SettingsHelp,
    SettingsConveyHelp,
    SettingsStatusHelp,
    SettingsParseError(SettingsParseError),
    Contract(ContractCommand),
    ContractUsage,
    ContractHelp,
    ContractBuildUsage,
    ContractBuildHelp,
    ContractCheckUsage,
    ContractCheckHelp,
    TranscribeHelp,
    FacetCandidatesHelp,
    FacetCandidatesUsage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalBrainOwnerCommand {
    Status {
        json: bool,
    },
    Refresh(JournalBrainRefreshOptions),
    RenewPrerequisites {
        json: bool,
        expected_fingerprint: Option<String>,
    },
    Help,
    StatusHelp,
    RefreshHelp,
    RenewPrerequisitesHelp,
    Bare,
    Usage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalBrainRefreshOptions {
    pub json: bool,
    pub expected_fingerprint: Option<String>,
    pub expected_active_fingerprint: bool,
    pub expect_active_fingerprint_absent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthLogsArgs {
    pub count: String,
    pub follow: bool,
    pub since: Option<String>,
    pub service: Option<String>,
    pub grep: Option<String>,
    pub verbose: bool,
    pub debug: bool,
    pub value_checks: Vec<HealthLogsValueCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthLogsValueCheck {
    Count(String),
    Since(String),
    Grep(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceLogsArgs {
    pub follow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallModelsVariant {
    Auto,
    Cpu,
    Cuda,
    Coreml,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallModelsOptions {
    pub check: bool,
    pub force: bool,
    pub required_only: bool,
    pub variant: InstallModelsVariant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallProviderOptions {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinkingSetLaneOptions {
    pub lane: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub journal_override: Option<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatGptSignInOptions {
    pub journal_override: Option<OsString>,
    pub no_browser: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatGptSignOutOptions {
    pub journal_override: Option<OsString>,
    pub forget: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatGptStatusOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatGptModelsOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatGptCommand {
    SignIn(ChatGptSignInOptions),
    SignOut(ChatGptSignOutOptions),
    Status(ChatGptStatusOptions),
    Models(ChatGptModelsOptions),
    SignInHelp,
    SignInUsage,
    SignOutHelp,
    SignOutUsage,
    StatusHelp,
    StatusUsage,
    ModelsHelp,
    ModelsUsage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThinkingCommand {
    SetLane(ThinkingSetLaneOptions),
    SetLaneUsage,
    SetLaneHelp,
    ChatGpt(ChatGptCommand),
    ChatGptUsage,
    ChatGptHelp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractCommand {
    Build {
        check: bool,
        root: Option<PathBuf>,
    },
    Check {
        journals: Vec<PathBuf>,
        root: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsCommand {
    RootFallbackHelp,
    Convey(SettingsConveyCommand),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsConveyCommand {
    FallbackHelp,
    Status { json: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsParseError {
    InvalidSection(String),
    InvalidConveyCommand(String),
    UnrecognizedArgument(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscribeOptions {
    pub arguments: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConveyOptions {
    pub port: u16,
    pub journal_override: Option<OsString>,
    pub read_only: bool,
    pub prepare_read_only: bool,
    pub bind: Option<std::net::IpAddr>,
    pub clock: Option<String>,
    pub allow_hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConveyUsageError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CortexUsageError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleOptions {
    pub verbose: bool,
    pub debug: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleUsageError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplUsageError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpUsageError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorOptions {
    pub port: u16,
    pub journal_override: Option<OsString>,
    pub no_daily: bool,
    pub no_schedule: bool,
    pub no_convey: bool,
    pub no_cortex: bool,
    pub no_spl: bool,
    pub direct_port: Option<u16>,
    pub hosted_parent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorUsageError(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakerResolveCommand {
    AccumulateVoiceprints,
    WriteOwnerCentroid,
    RebuildOwnerCentroid,
    WriteOwnerCandidate,
    ReadOwnerCandidate,
    ScreenOwnerContamination,
    ClearOwnerCandidate,
    WriteVoiceprint,
    RemoveVoiceprint,
    BackfillVoiceprintLastSeen,
    WriteStubLabels,
    WriteFullLabels,
    PatchLabels,
    RestoreLabelRows,
    AppendCorrection,
    WipeSpeakerArtifacts,
    Identify,
    UndoIdentify,
    BootstrapVoiceprints,
    SeedFromImports,
    MergeNames,
    Backfill,
    BackfillStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalCommand {
    ProbeNvidia,
    Plan,
    Connect,
    Install(InstallCommand),
    Generate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerateCommand {
    Contract,
    OneShot,
    Session(GenerateSessionOptions),
    Malformed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateSessionOptions {
    pub arguments: Vec<OsString>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallCommand {
    PinsLocal,
    PathsLocal,
    FingerprintLocal,
    VerifySha256,
    CudaTrust,
    ManifestVulkan,
    ManifestCuda,
    ManifestModel,
    InspectLocal,
    InspectParakeet,
    ProbeBinary,
    RunLocal,
    PinsParakeet,
    PathsParakeet,
    FingerprintParakeet,
    RunParakeet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainCommand {
    RefreshSession(BrainRefreshSessionOptions),
    PrerequisiteRenewalSession(BrainPrerequisiteRenewalSessionOptions),
    RecordRuntimeFailure(BrainRuntimeFailureOptions),
    Inspect(BrainInspectOptions),
    Fingerprint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainRefreshSessionOptions {
    pub journal_override: Option<OsString>,
    pub run_id: Option<String>,
    pub expect: Option<BrainRefreshExpectArg>,
    pub bundled_runtime_fingerprint_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainRefreshExpectArg {
    Absent,
    Sha256(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainPrerequisiteRenewalSessionOptions {
    pub journal_override: Option<OsString>,
    pub run_id: Option<String>,
    pub expected_fingerprint_sha256: Option<String>,
    pub bundled_runtime_fingerprint_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainRuntimeFailureOptions {
    pub journal_override: Option<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainInspectOptions {
    pub journal_override: Option<OsString>,
    pub bundled_runtime_fingerprint_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalConfigCommand {
    Read(JournalConfigReadOptions),
    Commit(JournalConfigCommitOptions),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigCommand {
    Show,
    Journal(ConfigJournalOptions),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigAction {
    Move,
    Switch,
    Force,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigJournalOptions {
    pub path: String,
    pub action: Option<ConfigAction>,
    pub yes: bool,
    pub dry_run: bool,
}

pub const CONFIG_USAGE: &str = concat!(
    "usage: solstone journal config [-h] {show,journal} ...\n",
    "       solstone journal config journal PATH [--move | --switch | --force] [--yes | --dry-run]\n"
);
pub const CONFIG_HELP: &str = concat!(
    "usage: solstone journal config [-h] {show,journal} ...\n",
    "       solstone journal config journal PATH [--move | --switch | --force] [--yes | --dry-run]\n\n",
    "positional arguments:\n  {show,journal}\n",
    "    show          show the configured journal path and source\n",
    "    journal PATH  change the journal path used by this installation\n"
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalConfigReadOptions {
    pub journal_override: Option<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalConfigCommitOptions {
    pub journal_override: Option<OsString>,
    pub lock_timeout_ms: Option<u64>,
    pub expect: JournalConfigExpectArg,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalConfigExpectArg {
    Absent,
    Sha256(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplCommand {
    Service(ServiceOptions),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpCommand {
    Connect { json: bool },
    Service,
    LocalDoor,
    Status,
    Token(McpTokenCommand),
    Pairing(McpPairingCommand),
    Oauth(McpOauthCommand),
    Permission(McpPermissionCommand),
    Activity(McpActivityCommand),
    Probe(McpProbeCommand),
}

/// An owner's filter over recorded agent activity.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpActivityCommand {
    pub target: Option<McpTarget>,
    pub tool: Option<String>,
    pub outcome: Option<String>,
    pub day_from: Option<String>,
    pub day_to: Option<String>,
    pub limit: usize,
    pub json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpTarget {
    Token {
        label: String,
    },
    Oauth {
        client_id: String,
        created_at: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpPermissionCommand {
    Show {
        target: Option<McpTarget>,
    },
    Set {
        target: McpTarget,
        preset: Option<String>,
        categories: Vec<String>,
        facets: Vec<String>,
        places_precision: Option<String>,
        tiles: Option<bool>,
    },
    Clear {
        target: McpTarget,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpProbeCommand {
    pub target: McpTarget,
    pub tool: String,
    pub arguments: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpTokenCommand {
    Create { label: String },
    List,
    Revoke { label: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpPairingCommand {
    Generate { door: Option<String> },
    Revoke,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpOauthCommand {
    List,
    Revoke { client_id: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceOptions {
    pub verbose: bool,
    pub debug: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SenseReprocessKind {
    Screen,
    Audio,
    Image,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenseOptions {
    pub day: Option<String>,
    pub jobs: i64,
    pub reprocess: Option<SenseReprocessKind>,
    pub segment: Option<String>,
    pub stream: Option<String>,
    pub dry_run: bool,
    pub verbose: bool,
    pub debug: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrabCommand {
    Help,
    Run(GrabOptions),
    ParseError(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrabOptions {
    pub tokens: Vec<String>,
    pub out: Option<OsString>,
    pub force: bool,
    pub json: bool,
    pub verbose: bool,
    pub debug: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalPathOptions {
    pub journal_override: Option<OsString>,
    pub create: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub reset: bool,
    pub rebuild_edges: bool,
    pub rescan: bool,
    pub rescan_full: bool,
    pub rescan_file: Option<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexerCommand {
    Maintenance(IndexerOptions),
    Search(IndexerSearchOptions),
    Counts(IndexerCountsOptions),
    Agents(IndexerReadOptions),
    Coverage(IndexerReadOptions),
    PathLookup(IndexerPathLookupOptions),
    Classifications(IndexerClassificationsOptions),
    PruneStream(IndexerPruneStreamOptions),
    PrunePaths(IndexerPrunePathsOptions),
    EdgeFingerprint(IndexerReadOptions),
    Drain(IndexerDrainOptions),
}

/// Applies queued search updates; daily thinking spawns this through its own executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerDrainOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub force: bool,
    pub budget_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerClassificationsOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub apply: bool,
    pub drain: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerPathLookupOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub apply: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerPruneStreamOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub stream: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerPrunePathsOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerQueryOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
    pub query: Option<String>,
    pub day: Option<String>,
    pub day_from: Option<String>,
    pub day_to: Option<String>,
    pub facet: Option<String>,
    pub agent: Option<String>,
    pub stream: Option<String>,
    pub time_bucket: Option<String>,
    pub relax: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerSearchOptions {
    pub query: IndexerQueryOptions,
    pub limit: usize,
    pub offset: usize,
    pub counts: bool,
    pub order: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerCountsOptions {
    pub query: IndexerQueryOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerReadOptions {
    pub journal_override: Option<OsString>,
    pub json: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsageError;

#[derive(Clone, Copy, Default)]
struct ParserCopy<'a> {
    locale: Option<&'a str>,
    command: &'a str,
}

impl<'a> ParserCopy<'a> {
    // Library and machine callers historically receive the bare parser reason.
    // The terminal receives a complete sentence with its command and literal arguments.
    fn diagnostic<const N: usize>(
        self,
        id: &str,
        values: [(&str, &dyn std::fmt::Display); N],
        canonical_reason: impl FnOnce() -> String,
    ) -> String {
        match self.locale {
            Some(locale) => solstone_core_cli_copy::display_for(locale, id, values),
            None => canonical_reason(),
        }
    }

    fn language(self) -> &'a str {
        self.locale.unwrap_or(solstone_core_cli_copy::ENGLISH)
    }
}

/// Select the language for a public terminal invocation. A switch consumed as
/// an option value is ordinary data. Protocol-only verbs retain their source bytes.
pub fn parser_locale(args: &[OsString]) -> &'static str {
    parser_locale_with(args, solstone_core_cli_copy::terminal_locale())
}

fn parser_locale_with(args: &[OsString], terminal: Option<&'static str>) -> &'static str {
    use solstone_core_cli_copy::ENGLISH;
    let Some(locale) = terminal else {
        return ENGLISH;
    };
    let Some((verb, rest)) = args.split_first() else {
        return ENGLISH;
    };
    let verb = verb.to_str().unwrap_or_default();
    let word = |n: usize| rest.get(n).and_then(|arg| arg.to_str());
    let has_help = rest.iter().any(|arg| arg == "-h" || arg == "--help");
    let options: &[&str] = match verb {
        "mcp" => match (word(0), word(1)) {
            (Some("token"), Some("create" | "revoke")) => &["--label"],
            (Some("oauth"), Some("revoke")) => &["--client-id"],
            (Some("pairing"), Some("generate")) => &["--door"],
            (Some("permission"), _) => {
                &["--token", "--oauth", "--created", "--category", "--facet"]
            }
            // Connection selectors are parsed from the leftovers. A following
            // --json is recognized by the activity grammar itself.
            (Some("activity"), _) => &["--tool", "--outcome", "--day-from", "--day-to", "--limit"],
            (Some("probe"), _) if !has_help => return ENGLISH,
            (Some("probe"), _) => &["--token", "--oauth", "--created", "--tool", "--arguments"],
            (Some("local-door"), _) | (Some("token" | "oauth"), Some("list")) if !has_help => {
                return ENGLISH;
            }
            _ => &[],
        },
        "service"
            if word(0).is_some_and(|s| {
                s.starts_with("__") && s != SERVICE_SIGN_IN && s != SERVICE_SWITCH
            }) =>
        {
            return ENGLISH;
        }
        "service" if word(0) == Some("install") => &[
            "--port",
            "--initial-start-at-sign-in",
            "--installation-generation",
            "--installation-id",
            "--installation-namespace",
            "--installation-journal-token",
        ],
        "setup" => &[
            "--journal",
            "--port",
            "--variant",
            "--step-timeout-seconds",
            "--initial-start-at-sign-in",
        ],
        "doctor" => &["--port"],
        "supervisor" | "start" => &["--journal", "--direct-port"],
        "convey" => &["--journal", "--port"],
        "grab" => &["--out"],

        "thinking" if word(0) == Some("set-lane") => &["--provider", "--model", "--journal"],
        "thinking" if word(0) == Some("chatgpt") => &["--journal"],
        "contract" if word(0) == Some("check") => &["--root", "--journal"],
        "contract" if word(0) == Some("build") => &["--root"],
        "contract" => &[],
        "install-models" => &["--variant"],
        // Match the installed importer grammar in import-host::cli_argv::takes_value.
        "importer" => &[
            "--preview-token",
            "--preview-zone",
            "--preview-stamp",
            "--fallback-timestamp",
            "--snapshot-digest",
            "--timestamp",
            "--facet",
            "--bulk-selection",
            "--listed-moves-shown",
            "--import-id",
            "--setting",
            "--source",
            "--sync",
            "--path",
            "--window-days",
            "--connect",
            "--date-from",
            "--date-to",
            "--audio-archive",
            "--archive-identity",
            "--source-zone",
            "--resume",
            "--audio-archive-status",
            "--audio-archive-members",
            "--offset",
            "--limit",
        ],
        "sense" => &[
            "--day",
            "--segment",
            "--stream",
            "--reprocess",
            "-j",
            "--jobs",
        ],
        "transcribe" => &["--backend"],
        "think" => &[
            "--day",
            "--segment",
            "--facet",
            "--activity",
            "--stream",
            "-j",
            "--segment-workers",
            "--skip-talents",
            "--work-intent",
            "--retry-unit",
            "--retry-cause",
            "--jobs",
        ],
        "config"
        | "settings"
        | "schedule"
        | "cortex"
        | "backend"
        | "navigate"
        | "open"
        | "install-provider"
        | "service"
        | "thinking"
        | "up"
        | "down"
        | "heartbeat"
        | "check"
        | "top"
        | "backfill-facet-ids"
        | "facet-candidates"
        | "spl"
        | "health"
        | "setup-copy"
        | "backup"
        | "maintenance"
        | "segment"
        | "streams"
        | "journal-stats"
        | "reprocess"
        | "backfill-processing-records"
        | "share"
        | "experiences" => &[],
        "talent" if word(0) == Some("worker") => return ENGLISH,
        "talent" => &[],
        JOURNAL_BRAIN_OWNER_SENTINEL => &["--expected-fingerprint"],
        _ => return ENGLISH,
    };
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        if matches!(verb, "grab" | "navigate" | "importer") && arg == "--" {
            break;
        }
        if matches!(arg.to_str(), Some("--json" | "--jsonl"))
            || (verb == "supervisor" && arg == "--windows-service")
            || (verb == "mcp"
                && word(0) == Some("activity")
                && arg.to_str().is_some_and(|v| v.starts_with("--json=")))
            || (verb == "open" && arg == "--print-url")
            || (verb == "think" && arg == "--updated")
        {
            return ENGLISH;
        }
        if arg.to_str().is_some_and(|arg| {
            if verb == "health" && word(0) == Some("logs") {
                return matches!(
                    health_logs_long_option(arg),
                    Ok(Some((
                        HealthLogsLongOption::Since
                            | HealthLogsLongOption::Service
                            | HealthLogsLongOption::Grep,
                        None
                    )))
                ) || arg
                    .strip_prefix('-')
                    .and_then(|value| value.strip_suffix('c'))
                    .is_some_and(|flags| flags.bytes().all(|v| matches!(v, b'f' | b'v' | b'd')));
            }
            options.contains(&arg)
        }) {
            iter.next();
        }
    }
    locale
}

/// Parse a command for library callers that consume canonical diagnostics.
pub fn evaluate_args(args: &[OsString]) -> Result<Command, UsageError> {
    evaluate_args_with_copy(ParserCopy::default(), args)
}

/// Render complete terminal errors at the point where the parser knows their cause.
pub fn evaluate_args_for(locale: &str, args: &[OsString]) -> Result<Command, UsageError> {
    let verb = args
        .first()
        .and_then(|word| word.to_str())
        .unwrap_or_default();
    let command = format!("solstone journal {verb}");
    evaluate_args_with_copy(
        ParserCopy {
            locale: Some(locale),
            command: &command,
        },
        args,
    )
}

fn evaluate_args_with_copy(copy: ParserCopy<'_>, args: &[OsString]) -> Result<Command, UsageError> {
    match args {
        [sentinel, command, rest @ ..]
            if sentinel == OsStr::new(JOURNAL_BRAIN_OWNER_SENTINEL)
                && command == OsStr::new("brain") =>
        {
            Ok(Command::JournalBrainOwner(parse_journal_brain_owner(rest)))
        }
        [command, rest @ ..] if command == OsStr::new("doctor") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                Ok(Command::DoctorHelp)
            } else {
                Ok(solstone_core_doctor::args::parse_doctor_args(rest)
                    .map_or_else(Command::DoctorUsage, Command::Doctor))
            }
        }
        [command, rest @ ..] if command == OsStr::new("setup") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                Ok(Command::SetupHelp)
            } else {
                Ok(
                    solstone_core_setup::args::parse_args_for(copy.language(), rest)
                        .map_or_else(Command::SetupUsage, Command::Setup),
                )
            }
        }
        [command, rest @ ..] if command == OsStr::new("setup-copy") => {
            Ok(Command::SetupCopy(rest.to_vec()))
        }
        [flag] if flag == OsStr::new("--version") => Ok(Command::Version),
        [command] if command == OsStr::new("assets") => Ok(Command::Assets),
        [command] if command == OsStr::new("warm") => Ok(Command::Warm { json: false }),
        [command, flag] if command == OsStr::new("warm") && flag == OsStr::new("--json") => {
            Ok(Command::Warm { json: true })
        }
        [command, rest @ ..] if command == OsStr::new("check") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                Ok(Command::CheckHelp)
            } else {
                match rest {
                    [] => Ok(Command::Check { json: false }),
                    [flag] if flag == OsStr::new("--json") => Ok(Command::Check { json: true }),
                    _ => Ok(Command::CheckUsage),
                }
            }
        }
        [command, rest @ ..] if command == OsStr::new("journal-path") => {
            parse_journal_path(rest).map(Command::JournalPath)
        }
        [command, rest @ ..] if command == OsStr::new("indexer") => {
            parse_indexer(rest).map(|command| Command::Indexer(Box::new(command)))
        }
        [command, rest @ ..] if command == OsStr::new("journal-config") => {
            parse_journal_config(rest).map(Command::JournalConfig)
        }
        [command, rest @ ..] if command == OsStr::new("config") => {
            let help = |arg: &OsString| arg == OsStr::new("-h") || arg == OsStr::new("--help");
            if rest.iter().any(help) {
                Ok(Command::ConfigHelp)
            } else {
                Ok(parse_config(rest).map_or(Command::ConfigUsage, Command::Config))
            }
        }
        [command] if command == OsStr::new("speaker-transcript-write") => {
            Ok(Command::SpeakerTranscriptWrite)
        }
        [command, rest @ ..] if command == OsStr::new("speaker-resolve") => {
            parse_speaker_resolve(rest).map(Command::SpeakerResolve)
        }
        [command, rest @ ..] if command == OsStr::new("local") => {
            parse_local(rest).map(Command::Local)
        }
        [command, rest @ ..] if command == OsStr::new("generate") => {
            Ok(Command::Generate(parse_generate(rest)))
        }
        [command, rest @ ..] if command == OsStr::new("brain") => {
            parse_brain(rest).map(Command::Brain)
        }
        [command, rest @ ..] if command == OsStr::new("navigate") => {
            let help = |a: &OsString| a == OsStr::new("--help") || a == OsStr::new("-h");
            let option_end = rest
                .iter()
                .position(|argument| argument == OsStr::new("--"))
                .unwrap_or(rest.len());
            if rest[..option_end].iter().any(help) {
                return Ok(Command::NavigateHelp);
            }
            Ok(parse_navigate(rest).unwrap_or(Command::NavigateUsage))
        }
        [command, rest @ ..] if command == OsStr::new("open") => Ok(parse_open(rest)),
        [command, rest @ ..] if command == OsStr::new("settings") => parse_settings(rest),
        [command, rest @ ..] if command == OsStr::new("contract") => parse_contract(rest),
        [command, rest @ ..] if command == OsStr::new("transcribe") => parse_transcribe(rest),
        [command, rest @ ..] if command == OsStr::new("think") => Ok(Command::Think(rest.to_vec())),
        [command, rest @ ..] if command == OsStr::new("thinking") => Ok(parse_thinking(rest)),
        [command, rest @ ..] if command == OsStr::new("streams") => {
            Ok(Command::Streams(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("importer") => {
            Ok(Command::Importer(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("segment") => {
            Ok(Command::Segment(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("backup") => {
            Ok(Command::Backup(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("maintenance") => {
            Ok(Command::Maintenance(rest.to_vec()))
        }
        [command, ..] if command == OsStr::new("__talent-worker") => {
            Ok(Command::TalentWorker(args.to_vec()))
        }
        [command, segment] if command == OsStr::new("__possible-names-packet") => {
            Ok(Command::PossibleNamesPacket(PathBuf::from(segment)))
        }
        [command, ..] if command == OsStr::new("__possible-names-packet") => Err(UsageError),
        [command, journal, day] if command == OsStr::new("__activity-media-packet") => {
            let day = day.to_str().ok_or(UsageError)?.to_owned();
            Ok(Command::ActivityMediaPacket {
                journal: PathBuf::from(journal),
                day,
                window_min: None,
            })
        }
        [command, journal, day, flag, value]
            if command == OsStr::new("__activity-media-packet")
                && flag == OsStr::new("--window-min") =>
        {
            let day = day.to_str().ok_or(UsageError)?.to_owned();
            let window_min = value
                .to_str()
                .ok_or(UsageError)?
                .parse::<u32>()
                .map_err(|_| UsageError)?;
            Ok(Command::ActivityMediaPacket {
                journal: PathBuf::from(journal),
                day,
                window_min: Some(window_min),
            })
        }
        [command, ..] if command == OsStr::new("__activity-media-packet") => Err(UsageError),
        [command, ..] if command == OsStr::new("__parent-loss-coordinator") => {
            Ok(Command::ParentLossCoordinator(args.to_vec()))
        }
        [command] if command == OsStr::new("__journal-route-inspect") => {
            Ok(Command::JournalRouteInspect)
        }
        [command, ..] if command == OsStr::new("__journal-route-inspect") => Err(UsageError),
        [command, flag, owner]
            if command == OsStr::new("__journal-route-repair")
                && flag == OsStr::new("--route-lock-owner")
                && owner.to_str().is_some_and(is_route_lock_owner_token) =>
        {
            Ok(Command::JournalRouteRepair {
                lock_owner: owner.to_string_lossy().into_owned(),
            })
        }
        [command, ..] if command == OsStr::new("__journal-route-repair") => Err(UsageError),
        [command, rest @ ..] if command == OsStr::new("reprocess") => {
            Ok(Command::Reprocess(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("journal-stats") => {
            Ok(Command::JournalStats(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("talent") => {
            Ok(Command::Talent(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("share") => Ok(Command::Share(rest.to_vec())),
        [command, rest @ ..] if command == OsStr::new("experiences") => {
            Ok(Command::Experiences(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("backfill-processing-records") => {
            Ok(Command::Backfill(rest.to_vec()))
        }
        [command, rest @ ..] if command == OsStr::new("backfill-facet-ids") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::BackfillFacetIdsHelp);
            }
            match parse_backfill_facet_ids(rest) {
                Ok(commit) => Ok(Command::BackfillFacetIds { commit }),
                Err(()) => Ok(Command::BackfillFacetIdsUsage),
            }
        }
        [command, rest @ ..] if command == OsStr::new("facet-candidates") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::FacetCandidatesHelp);
            }
            Ok(parse_facet_candidates(rest)
                .map_or(Command::FacetCandidatesUsage, |_| Command::FacetCandidates))
        }
        [command, rest @ ..] if command == OsStr::new("install-models") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::InstallModelsHelp);
            }
            Ok(parse_install_models(rest)
                .map_or(Command::InstallModelsUsage, Command::InstallModels))
        }
        [command, rest @ ..] if command == OsStr::new("install-provider") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::InstallProviderHelp);
            }
            Ok(parse_install_provider(rest)
                .map_or(Command::InstallProviderUsage, Command::InstallProvider))
        }
        [command, rest @ ..] if command == OsStr::new("convey") => match parse_convey(copy, rest) {
            Ok(ConveyParse::Run(options)) => Ok(Command::Convey(options)),
            Ok(ConveyParse::Help) => Ok(Command::ConveyHelp),
            Err(error) => Ok(Command::ConveyUsage(error)),
        },
        [command, rest @ ..] if command == OsStr::new("schedule") => {
            match parse_schedule(copy, rest) {
                Ok(ScheduleParse::Run(options)) => Ok(Command::Schedule(options)),
                Ok(ScheduleParse::Help) => Ok(Command::ScheduleHelp),
                Err(error) => Ok(Command::ScheduleUsage(error)),
            }
        }
        [command, rest @ ..] if command == OsStr::new("grab") => {
            Ok(Command::Grab(parse_grab(copy, rest)))
        }
        [command, rest @ ..] if command == OsStr::new("spl") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::SplHelp);
            }
            match parse_spl(copy, rest) {
                Ok(command) => Ok(Command::Spl(command)),
                Err(error) => Ok(Command::SplUsage(error)),
            }
        }
        [command, rest @ ..] if command == OsStr::new("mcp") => {
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::McpHelp(mcp_help(copy.language(), rest)));
            }
            match parse_mcp(copy, rest) {
                Ok(command) => Ok(Command::Mcp(command)),
                Err(error) => Ok(Command::McpUsage(error)),
            }
        }
        [command, mode, rest @ ..] if command == "sense" && mode == "--library-photo" => {
            let files: Vec<_> = rest
                .iter()
                .filter(|arg| *arg != "-v" && *arg != "-d")
                .map(PathBuf::from)
                .collect();
            if files.is_empty()
                || files.len() > solstone_core_format::content::LIBRARY_PHOTO_BATCH_MAX
                || files.iter().any(|file| !file.is_absolute())
            {
                Ok(Command::SenseUsage)
            } else {
                Ok(Command::SenseLibraryPhoto(files))
            }
        }
        [command, mode, rest @ ..] if command == "sense" && mode == "--email-attachment" => {
            let files: Vec<_> = rest
                .iter()
                .filter(|arg| *arg != "-v" && *arg != "-d")
                .map(PathBuf::from)
                .collect();
            if files.len() != 1 || !files[0].is_absolute() {
                Ok(Command::SenseUsage)
            } else {
                Ok(Command::SenseEmailAttachment(
                    files.into_iter().next().unwrap(),
                ))
            }
        }
        [command, rest @ ..] if command == OsStr::new("sense") => match parse_sense(rest) {
            Ok(SenseParse::Run(options)) => Ok(Command::Sense(options)),
            Ok(SenseParse::Help) => Ok(Command::SenseHelp),
            Err(()) => Ok(Command::SenseUsage),
        },
        [command, rest @ ..] if command == OsStr::new("cortex") => match parse_cortex(copy, rest) {
            Ok(CortexParse::Run(options)) => Ok(Command::Cortex(options)),
            Ok(CortexParse::Help) => Ok(Command::CortexHelp),
            Err(error) => Ok(Command::CortexUsage(error)),
        },
        [command, rest @ ..] if command == OsStr::new("supervisor") => {
            Ok(parse_supervisor_invocation(
                copy,
                rest,
                Command::SupervisorUsage,
                Command::SupervisorHelp,
            ))
        }
        [command, rest @ ..] if command == OsStr::new("start") => Ok(parse_supervisor_invocation(
            copy,
            rest,
            Command::StartUsage,
            Command::StartHelp,
        )),
        [command, rest @ ..] if command == OsStr::new("health") => {
            if let [first, logs @ ..] = rest
                && first == OsStr::new("logs")
            {
                return Ok(match parse_health_logs(logs) {
                    Ok(HealthLogsParse::Run(args)) => Command::HealthLogs(args),
                    Ok(HealthLogsParse::Help(args)) => Command::HealthLogsHelp(args),
                    Err(args) => Command::HealthLogsUsage(*args),
                });
            }
            let help = |argument: &OsString| {
                argument == OsStr::new("--help") || argument == OsStr::new("-h")
            };
            if rest.iter().any(help) {
                return Ok(Command::HealthHelp);
            }
            Ok(match parse_health(rest) {
                Ok((verbose, debug)) => Command::Health { verbose, debug },
                Err(()) => Command::HealthUsage,
            })
        }
        [command, rest @ ..] if command == OsStr::new("heartbeat") => {
            let option_end = rest
                .iter()
                .position(|argument| argument == OsStr::new("--"))
                .unwrap_or(rest.len());
            if rest[..option_end].iter().any(is_help) {
                return Ok(Command::HeartbeatHelp);
            }
            let trailing = if option_end == rest.len() {
                &rest[option_end..]
            } else {
                &rest[option_end + 1..]
            };
            Ok(
                if trailing.is_empty()
                    && rest[..option_end]
                        .iter()
                        .all(|argument| argument == OsStr::new("--force"))
                {
                    Command::Heartbeat {
                        force: option_end > 0,
                    }
                } else {
                    Command::HeartbeatUsage
                },
            )
        }
        [command, rest @ ..] if command == OsStr::new("top") => {
            if rest.iter().any(is_help) {
                return Ok(Command::TopHelp);
            }
            Ok(match parse_health(rest) {
                Ok((verbose, debug)) => Command::Top { verbose, debug },
                Err(()) => Command::TopUsage,
            })
        }
        [command, rest @ ..] if command == OsStr::new("service") => {
            Ok(Command::Service(parse_service_args_with_copy(copy, rest)))
        }
        [command, rest @ ..] if command == OsStr::new("up") => {
            Ok(Command::Service(parse_up_down_alias(
                copy,
                rest,
                ServiceAction::Up,
                solstone_core_cli_copy::render_for(
                    copy.language(),
                    "journal.cli.host.up.help",
                    &[],
                ),
            )))
        }
        [command, rest @ ..] if command == OsStr::new("down") => {
            Ok(Command::Service(parse_up_down_alias(
                copy,
                rest,
                ServiceAction::Down,
                solstone_core_cli_copy::render_for(
                    copy.language(),
                    "journal.cli.host.down.help",
                    &[],
                ),
            )))
        }
        _ => Err(UsageError),
    }
}

fn is_route_lock_owner_token(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn parse_journal_brain_owner(args: &[OsString]) -> JournalBrainOwnerCommand {
    let mut start = 0;
    // argparse attaches these parent options before selecting a subparser.
    while matches!(args.get(start).map(OsString::as_os_str), Some(value) if value == OsStr::new("-v") || value == OsStr::new("--verbose") || value == OsStr::new("-d") || value == OsStr::new("--debug"))
    {
        start += 1;
    }
    let args = &args[start..];
    if args.is_empty() {
        return JournalBrainOwnerCommand::Bare;
    }
    if matches!(args.first(), Some(argument) if argument == OsStr::new("-h") || argument == OsStr::new("--help"))
    {
        return JournalBrainOwnerCommand::Help;
    }
    match args {
        [command, rest @ ..] if command == OsStr::new("status") => {
            if rest.iter().any(is_help) {
                return JournalBrainOwnerCommand::StatusHelp;
            }
            let mut json = false;
            for arg in rest {
                if arg == OsStr::new("--json") {
                    json = true;
                } else {
                    return JournalBrainOwnerCommand::Usage;
                }
            }
            JournalBrainOwnerCommand::Status { json }
        }
        [command, rest @ ..] if command == OsStr::new("refresh") => {
            if rest.iter().any(is_help) {
                return JournalBrainOwnerCommand::RefreshHelp;
            }
            let mut options = JournalBrainRefreshOptions {
                json: false,
                expected_fingerprint: None,
                expected_active_fingerprint: false,
                expect_active_fingerprint_absent: false,
            };
            let mut index = 0;
            while index < rest.len() {
                match rest[index].to_str() {
                    Some("--json") => options.json = true,
                    Some("--expected-active-fingerprint") => {
                        options.expected_active_fingerprint = true
                    }
                    Some("--expect-active-fingerprint-absent") => {
                        options.expect_active_fingerprint_absent = true
                    }
                    Some("--expected-fingerprint") => {
                        let Some(value) = rest.get(index + 1) else {
                            return JournalBrainOwnerCommand::Usage;
                        };
                        // argparse accepts arbitrary argv bytes as an option
                        // value; the writer later treats a non-SHA value as
                        // stale rather than turning it into a usage error.
                        options.expected_fingerprint = Some(value.to_string_lossy().into_owned());
                        index += 1;
                    }
                    _ => return JournalBrainOwnerCommand::Usage,
                }
                index += 1;
            }
            JournalBrainOwnerCommand::Refresh(options)
        }
        [command, rest @ ..] if command == OsStr::new("renew-prerequisites") => {
            if rest.iter().any(is_help) {
                return JournalBrainOwnerCommand::RenewPrerequisitesHelp;
            }
            let mut json = false;
            let mut expected_fingerprint = None;
            let mut index = 0;
            while index < rest.len() {
                match rest[index].to_str() {
                    Some("--json") => json = true,
                    Some("--expected-fingerprint") => {
                        let Some(value) = rest.get(index + 1) else {
                            return JournalBrainOwnerCommand::Usage;
                        };
                        expected_fingerprint = Some(value.to_string_lossy().into_owned());
                        index += 1;
                    }
                    _ => return JournalBrainOwnerCommand::Usage,
                };
                index += 1;
            }
            JournalBrainOwnerCommand::RenewPrerequisites {
                json,
                expected_fingerprint,
            }
        }
        _ => JournalBrainOwnerCommand::Usage,
    }
}

fn parse_open(args: &[OsString]) -> Command {
    if args.iter().any(is_help) {
        return Command::OpenHelp;
    }
    let mut path = None;
    let mut print_url = false;
    for argument in args {
        match argument.to_str() {
            Some("--print-url") => print_url = true,
            Some(value) if !value.starts_with('-') && !value.is_empty() && path.is_none() => {
                path = Some(value.to_owned());
            }
            _ => return Command::OpenUsage,
        }
    }
    Command::Open {
        path: path.unwrap_or_else(|| "/".to_owned()),
        print_url,
    }
}

fn parse_settings(args: &[OsString]) -> Result<Command, UsageError> {
    let root_args_end = args
        .iter()
        .position(|argument| argument == OsStr::new("convey"))
        .unwrap_or(args.len());
    if args[..root_args_end].iter().any(is_help) {
        return Ok(Command::SettingsHelp);
    }

    let mut index = 0;
    while let Some(argument) = args.get(index) {
        if matches!(
            argument.as_os_str(),
            value if value == OsStr::new("-v")
                || value == OsStr::new("--verbose")
                || value == OsStr::new("-d")
                || value == OsStr::new("--debug")
        ) {
            index += 1;
            continue;
        }
        if argument == OsStr::new("convey") {
            return parse_settings_convey(&args[index + 1..]);
        }
        let value = argument.to_string_lossy().into_owned();
        return if value.starts_with('-') {
            Ok(Command::SettingsParseError(
                SettingsParseError::UnrecognizedArgument(value),
            ))
        } else {
            Ok(Command::SettingsParseError(
                SettingsParseError::InvalidSection(value),
            ))
        };
    }
    Ok(Command::Settings(SettingsCommand::RootFallbackHelp))
}

fn parse_settings_convey(args: &[OsString]) -> Result<Command, UsageError> {
    let convey_args_end = args
        .iter()
        .position(|argument| argument == OsStr::new("status"))
        .unwrap_or(args.len());
    if args[..convey_args_end].iter().any(is_help) {
        return Ok(Command::SettingsConveyHelp);
    }

    let Some((argument, rest)) = args.split_first() else {
        return Ok(Command::Settings(SettingsCommand::Convey(
            SettingsConveyCommand::FallbackHelp,
        )));
    };
    if argument == OsStr::new("status") {
        return parse_settings_status(rest);
    }
    let value = argument.to_string_lossy().into_owned();
    if value.starts_with('-') {
        Ok(Command::SettingsParseError(
            SettingsParseError::UnrecognizedArgument(value),
        ))
    } else {
        Ok(Command::SettingsParseError(
            SettingsParseError::InvalidConveyCommand(value),
        ))
    }
}

fn parse_settings_status(args: &[OsString]) -> Result<Command, UsageError> {
    if args.iter().any(is_help) {
        return Ok(Command::SettingsStatusHelp);
    }
    let mut json = false;
    for argument in args {
        if argument == OsStr::new("--json") {
            json = true;
        } else {
            return Ok(Command::SettingsParseError(
                SettingsParseError::UnrecognizedArgument(argument.to_string_lossy().into_owned()),
            ));
        }
    }
    Ok(Command::Settings(SettingsCommand::Convey(
        SettingsConveyCommand::Status { json },
    )))
}

fn parse_contract(args: &[OsString]) -> Result<Command, UsageError> {
    let Some((verb, rest)) = args.split_first() else {
        return Ok(Command::ContractUsage);
    };
    if verb == OsStr::new("--help") || verb == OsStr::new("-h") {
        return Ok(Command::ContractHelp);
    }
    match verb.to_str() {
        Some("build") => parse_contract_build(rest),
        Some("check") => parse_contract_check(rest),
        _ => Ok(Command::ContractUsage),
    }
}

fn parse_contract_build(args: &[OsString]) -> Result<Command, UsageError> {
    if args
        .iter()
        .any(|arg| arg == OsStr::new("--help") || arg == OsStr::new("-h"))
    {
        return Ok(Command::ContractBuildHelp);
    }
    let mut check = false;
    let mut root = None;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        if argument == OsStr::new("--check") {
            check = true;
            index += 1;
        } else if argument == OsStr::new("--root") {
            let value = args.get(index + 1).ok_or(UsageError)?;
            if value.to_string_lossy().starts_with('-') || root.is_some() {
                return Ok(Command::ContractBuildUsage);
            }
            root = Some(PathBuf::from(value));
            index += 2;
        } else if let Some(value) = argument
            .to_str()
            .and_then(|value| value.strip_prefix("--root="))
        {
            if value.is_empty() || root.is_some() {
                return Ok(Command::ContractBuildUsage);
            }
            root = Some(PathBuf::from(value));
            index += 1;
        } else {
            return Ok(Command::ContractBuildUsage);
        }
    }
    Ok(Command::Contract(ContractCommand::Build { check, root }))
}

fn parse_contract_check(args: &[OsString]) -> Result<Command, UsageError> {
    if args
        .iter()
        .any(|arg| arg == OsStr::new("--help") || arg == OsStr::new("-h"))
    {
        return Ok(Command::ContractCheckHelp);
    }
    let mut journals = Vec::new();
    let mut root = None;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        if argument == OsStr::new("--journal") {
            let value = args.get(index + 1).ok_or(UsageError)?;
            if value.to_string_lossy().starts_with('-') {
                return Ok(Command::ContractCheckUsage);
            }
            journals.push(PathBuf::from(value));
            index += 2;
        } else if argument == OsStr::new("--root") {
            let value = args.get(index + 1).ok_or(UsageError)?;
            if value.to_string_lossy().starts_with('-') || root.is_some() {
                return Ok(Command::ContractCheckUsage);
            }
            root = Some(PathBuf::from(value));
            index += 2;
        } else if let Some(value) = argument
            .to_str()
            .and_then(|value| value.strip_prefix("--journal="))
        {
            if value.is_empty() {
                return Ok(Command::ContractCheckUsage);
            }
            journals.push(PathBuf::from(value));
            index += 1;
        } else if let Some(value) = argument
            .to_str()
            .and_then(|value| value.strip_prefix("--root="))
        {
            if value.is_empty() || root.is_some() {
                return Ok(Command::ContractCheckUsage);
            }
            root = Some(PathBuf::from(value));
            index += 1;
        } else {
            return Ok(Command::ContractCheckUsage);
        }
    }
    Ok(Command::Contract(ContractCommand::Check { journals, root }))
}

fn is_help(argument: &OsString) -> bool {
    argument == OsStr::new("--help") || argument == OsStr::new("-h")
}

fn parse_navigate(args: &[OsString]) -> Result<Command, UsageError> {
    let mut path = None;
    let mut literal = false;
    let mut index = 0;

    while index < args.len() {
        let argument = &args[index];
        if !literal && argument == OsStr::new("--") {
            literal = true;
            index += 1;
            continue;
        }
        if !literal && let Some(option) = retired_navigate_facet_option(argument) {
            return Ok(Command::NavigateFacetRetired(option));
        }
        if !literal && argument.to_str().is_none_or(|value| value.starts_with('-')) {
            return Err(UsageError);
        }
        if path.is_some() {
            return Err(UsageError);
        }
        let value = argument.to_str().ok_or(UsageError)?;
        if value.is_empty() {
            return Err(UsageError);
        }
        path = Some(value.to_owned());
        index += 1;
    }

    path.map(|path| Command::Navigate { path })
        .ok_or(UsageError)
}

fn retired_navigate_facet_option(argument: &OsString) -> Option<&'static str> {
    let value = argument.to_str()?;
    if value == "--facet" || value.starts_with("--facet=") {
        Some("--facet")
    } else if value == "-f" || value.starts_with("-f") {
        Some("-f")
    } else {
        None
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum GrabParseState {
    LeadingOptions,
    Positionals,
    TrailingOptions,
}

fn parse_grab(copy: ParserCopy<'_>, args: &[OsString]) -> GrabCommand {
    let mut state = GrabParseState::LeadingOptions;
    let mut end_of_options = false;
    let mut tokens = Vec::new();
    let mut out = None;
    let mut force = false;
    let mut json = false;
    let mut verbose = false;
    let mut debug = false;
    let mut index = 0;

    while index < args.len() {
        let argument = args[index].as_os_str();
        if !end_of_options && argument == OsStr::new("--") {
            end_of_options = true;
            index += 1;
            continue;
        }
        if !end_of_options && is_grab_option(argument) {
            if argument == OsStr::new("-h") || argument == OsStr::new("--help") {
                return GrabCommand::Help;
            }
            if state == GrabParseState::Positionals {
                state = GrabParseState::TrailingOptions;
            }
            if argument == OsStr::new("--json") {
                json = true;
            } else if argument == OsStr::new("--force") {
                force = true;
            } else if argument == OsStr::new("-v") || argument == OsStr::new("--verbose") {
                verbose = true;
            } else if argument == OsStr::new("-d") || argument == OsStr::new("--debug") {
                debug = true;
            } else if argument == OsStr::new("--out") {
                let Some(value) = args.get(index + 1) else {
                    return grab_parse_error(copy.diagnostic(
                        "journal.cli.host.parser.grab.argument.out.expected.one.argument",
                        [("command", &copy.command)],
                        || "argument --out: expected one argument".to_owned(),
                    ));
                };
                if looks_like_grab_option(value.as_os_str()) {
                    return grab_parse_error(copy.diagnostic(
                        "journal.cli.host.parser.grab.argument.out.expected.one.argument",
                        [("command", &copy.command)],
                        || "argument --out: expected one argument".to_owned(),
                    ));
                }
                out = Some(value.clone());
                index += 1;
            } else if let Some(value) = argument
                .to_str()
                .and_then(|value| value.strip_prefix("--out="))
            {
                if value.is_empty() {
                    return grab_parse_error(copy.diagnostic(
                        "journal.cli.host.parser.grab.argument.out.expected.one.argument",
                        [("command", &copy.command)],
                        || "argument --out: expected one argument".to_owned(),
                    ));
                }
                out = Some(OsString::from(value));
            } else {
                return grab_parse_error(copy.diagnostic(
                    "journal.cli.host.parser.grab.unrecognized.arguments.arguments",
                    [
                        ("command", &copy.command),
                        ("arguments", &(argument.to_string_lossy())),
                    ],
                    || format!("unrecognized arguments: {}", argument.to_string_lossy()),
                ));
            }
            index += 1;
            continue;
        }
        if !end_of_options && looks_like_grab_option(argument) {
            return grab_parse_error(copy.diagnostic(
                "journal.cli.host.parser.grab.unrecognized.arguments.arguments",
                [
                    ("command", &copy.command),
                    ("arguments", &(argument.to_string_lossy())),
                ],
                || format!("unrecognized arguments: {}", argument.to_string_lossy()),
            ));
        }
        if state == GrabParseState::TrailingOptions {
            return grab_parse_error(copy.diagnostic(
                "journal.cli.host.parser.grab.unrecognized.arguments.arguments",
                [
                    ("command", &copy.command),
                    ("arguments", &(argument.to_string_lossy())),
                ],
                || format!("unrecognized arguments: {}", argument.to_string_lossy()),
            ));
        }
        let Some(token) = argument.to_str() else {
            return grab_parse_error(copy.diagnostic(
                "journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode",
                [("command", &copy.command)],
                || "path tokens must be valid Unicode".to_owned(),
            ));
        };
        tokens.push(token.to_owned());
        state = GrabParseState::Positionals;
        index += 1;
    }

    GrabCommand::Run(GrabOptions {
        tokens,
        out,
        force,
        json,
        verbose,
        debug,
    })
}

fn is_grab_option(argument: &OsStr) -> bool {
    matches!(
        argument.to_str(),
        Some(
            "-h" | "--help"
                | "--json"
                | "--force"
                | "-v"
                | "--verbose"
                | "-d"
                | "--debug"
                | "--out"
        )
    ) || argument
        .to_str()
        .is_some_and(|value| value.starts_with("--out="))
}

fn looks_like_grab_option(argument: &OsStr) -> bool {
    argument != OsStr::new("-")
        && argument
            .to_str()
            .is_some_and(|value| value.starts_with('-') && value.parse::<f64>().is_err())
}

fn grab_parse_error(message: String) -> GrabCommand {
    GrabCommand::ParseError(message)
}

fn parse_supervisor_invocation(
    copy: ParserCopy<'_>,
    rest: &[OsString],
    usage: Command,
    help: Command,
) -> Command {
    let is_start = matches!(usage, Command::StartUsage);
    if rest.iter().any(is_help) {
        return help;
    }
    match parse_supervisor(copy, rest, is_start) {
        Ok(options) => Command::Supervisor(options),
        Err(SupervisorParseError::Invalid(error)) => {
            if is_start {
                Command::StartInvalid(error)
            } else {
                Command::SupervisorInvalid(error)
            }
        }
        Err(SupervisorParseError::Usage) => {
            supervisor_lifecycle_redirect(rest).map_or(usage, Command::SupervisorLifecycleRedirect)
        }
    }
}

fn parse_up_down_alias(
    copy: ParserCopy<'_>,
    rest: &[OsString],
    action: ServiceAction,
    help: String,
) -> ServiceParseOutcome {
    if rest.iter().any(is_help) {
        return ServiceParseOutcome::Exit {
            code: 0,
            stdout: Some(help),
            stderr: None,
        };
    }
    if rest.is_empty() {
        ServiceParseOutcome::Dispatch(action)
    } else {
        ServiceParseOutcome::Exit {
            code: 1,
            stdout: None,
            stderr: Some(SafeServiceDiagnostic::unknown_subcommand(
                copy,
                rest[0].as_os_str(),
            )),
        }
    }
}

fn supervisor_lifecycle_redirect(args: &[OsString]) -> Option<&'static str> {
    args.iter().find_map(|argument| match argument.as_os_str() {
        value if value == OsStr::new("start") => Some("start"),
        value if value == OsStr::new("stop") => Some("stop"),
        value if value == OsStr::new("restart") => Some("restart"),
        value if value == OsStr::new("status") => Some("status"),
        value if value == OsStr::new("install") => Some("install"),
        value if value == OsStr::new("uninstall") => Some("uninstall"),
        value if value == OsStr::new("logs") => Some("logs"),
        _ => None,
    })
}

enum SupervisorParseError {
    Usage,
    Invalid(SupervisorUsageError),
}

fn parse_direct_port_value(copy: ParserCopy<'_>, value: &str) -> Result<u16, SupervisorParseError> {
    let parsed = value.parse::<i32>().map_err(|_| {
        SupervisorParseError::Invalid(SupervisorUsageError(copy.diagnostic(
            "journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value",
            [("command", &copy.command), ("value", &(value))],
            || format!(
                "argument --direct-port: invalid int value: '{value}'"
            ),
        )))
    })?;
    if !(1..=65535).contains(&parsed) {
        return Err(SupervisorParseError::Invalid(SupervisorUsageError(
            copy.diagnostic(
                "journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535",
                [("command", &copy.command)],
                || "argument --direct-port: must be between 1 and 65535".to_owned(),
            ),
        )));
    }
    Ok(parsed as u16)
}

fn parse_supervisor(
    copy: ParserCopy<'_>,
    args: &[OsString],
    is_start: bool,
) -> Result<SupervisorOptions, SupervisorParseError> {
    let mut port = 0;
    let mut port_consumed = false;
    let mut journal_override = None;
    let mut no_daily = false;
    let mut no_schedule = false;
    let mut no_convey = false;
    let mut no_cortex = false;
    let mut no_spl = false;
    let mut direct_port = None;
    let mut hosted_parent = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_os_str() {
            value if value == OsStr::new("--no-daily") => {
                if no_daily {
                    return Err(SupervisorParseError::Usage);
                }
                no_daily = true;
                index += 1;
            }
            value if value == OsStr::new("--no-schedule") => {
                if no_schedule {
                    return Err(SupervisorParseError::Usage);
                }
                no_schedule = true;
                index += 1;
            }
            value if value == OsStr::new("--no-convey") => {
                if no_convey {
                    return Err(SupervisorParseError::Usage);
                }
                no_convey = true;
                index += 1;
            }
            value if value == OsStr::new("--no-cortex") => {
                if no_cortex {
                    return Err(SupervisorParseError::Usage);
                }
                no_cortex = true;
                index += 1;
            }
            value if value == OsStr::new("--no-spl") => {
                if no_spl {
                    return Err(SupervisorParseError::Usage);
                }
                no_spl = true;
                index += 1;
            }
            value if is_start && value == OsStr::new("--hosted-parent") => {
                if hosted_parent {
                    return Err(SupervisorParseError::Usage);
                }
                hosted_parent = true;
                index += 1;
            }
            value if value == OsStr::new("--direct-port") => {
                if direct_port.is_some() {
                    return Err(SupervisorParseError::Invalid(SupervisorUsageError(
                        copy.diagnostic(
                            "journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated",
                            [("command", &copy.command)],
                            || "argument --direct-port: cannot be repeated".to_owned(),
                        ),
                    )));
                }
                let value = args.get(index + 1).ok_or_else(|| {
                    SupervisorParseError::Invalid(SupervisorUsageError(copy.diagnostic(
                        "journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument",
                        [("command", &copy.command)],
                        || "argument --direct-port: expected one argument".to_owned(),
                    )))
                })?;
                let value = value.to_str().ok_or_else(|| {
                    SupervisorParseError::Invalid(SupervisorUsageError(copy.diagnostic(
                        "journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value",
                        [("command", &copy.command)],
                        || "argument --direct-port: invalid int value".to_owned(),
                    )))
                })?;
                direct_port = Some(parse_direct_port_value(copy, value)?);
                index += 2;
            }
            value
                if value
                    .to_str()
                    .is_some_and(|item| item.starts_with("--direct-port=")) =>
            {
                if direct_port.is_some() {
                    return Err(SupervisorParseError::Invalid(SupervisorUsageError(
                        copy.diagnostic(
                            "journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated",
                            [("command", &copy.command)],
                            || "argument --direct-port: cannot be repeated".to_owned(),
                        ),
                    )));
                }
                let value = value
                    .to_str()
                    .and_then(|item| item.strip_prefix("--direct-port="))
                    .expect("prefix checked");
                direct_port = Some(parse_direct_port_value(copy, value)?);
                index += 1;
            }
            value if value == OsStr::new("--journal") => {
                if journal_override.is_some() {
                    return Err(SupervisorParseError::Usage);
                }
                let value = args.get(index + 1).ok_or(SupervisorParseError::Usage)?;
                if value.to_string_lossy().starts_with("--") {
                    return Err(SupervisorParseError::Usage);
                }
                journal_override = Some(value.clone());
                index += 2;
            }
            value if !port_consumed => {
                port = value
                    .to_str()
                    .ok_or(SupervisorParseError::Usage)?
                    .parse()
                    .map_err(|_| SupervisorParseError::Usage)?;
                port_consumed = true;
                index += 1;
            }
            _ => return Err(SupervisorParseError::Usage),
        }
    }
    Ok(SupervisorOptions {
        port,
        journal_override,
        no_daily,
        no_schedule,
        no_convey,
        no_cortex,
        no_spl,
        direct_port,
        hosted_parent,
    })
}

fn parse_transcribe(args: &[OsString]) -> Result<Command, UsageError> {
    let mut arguments = Vec::with_capacity(args.len());
    let mut iter = args.iter();
    while let Some(argument) = iter.next() {
        if argument == OsStr::new("--backend") {
            arguments.push(argument.clone().into_string().map_err(|_| UsageError)?);
            if let Some(value) = iter.next() {
                arguments.push(value.clone().into_string().map_err(|_| UsageError)?);
            }
            continue;
        }
        if argument == OsStr::new("-h") || argument == OsStr::new("--help") {
            return Ok(Command::TranscribeHelp);
        }
        if matches!(
            argument.as_os_str(),
            value
                if value == OsStr::new("-v")
                    || value == OsStr::new("--verbose")
                    || value == OsStr::new("-d")
                    || value == OsStr::new("--debug")
        ) {
            continue;
        }
        arguments.push(argument.clone().into_string().map_err(|_| UsageError)?);
    }
    Ok(Command::Transcribe(TranscribeOptions { arguments }))
}

fn parse_facet_candidates(args: &[OsString]) -> Result<(), UsageError> {
    for argument in args {
        match argument.to_str() {
            Some("-v") | Some("--verbose") | Some("-d") | Some("--debug") => {}
            _ => return Err(UsageError),
        }
    }
    Ok(())
}

enum ConveyParse {
    Run(ConveyOptions),
    Help,
}

fn parse_allow_host(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Err("argument --allow-host: must not be empty".to_owned());
    }
    if raw
        .bytes()
        .any(|b| b.is_ascii_control() || b.is_ascii_whitespace() || b == b'/' || b == b'@')
    {
        return Err(format!("argument --allow-host: invalid host: '{raw}'"));
    }
    if raw.starts_with('[') {
        let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
            return Err(format!(
                "argument --allow-host: bracketed IPv6 host must not include a port: '{raw}'"
            ));
        };
        if inner.parse::<std::net::Ipv6Addr>().is_err() {
            return Err(format!(
                "argument --allow-host: invalid bracketed IPv6 address: '{raw}'"
            ));
        }
        return Ok(raw.to_ascii_lowercase());
    }
    if raw.contains(':') || raw.contains('[') || raw.contains(']') {
        return Err(format!(
            "argument --allow-host: specify hostname without port (use [addr] for IPv6): '{raw}'"
        ));
    }
    Ok(raw.to_ascii_lowercase())
}

fn parse_convey(copy: ParserCopy<'_>, args: &[OsString]) -> Result<ConveyParse, ConveyUsageError> {
    let mut port = None;
    let mut journal_override = None;
    let mut read_only = false;
    let mut prepare_read_only = false;
    let mut bind = None;
    let mut clock = None;
    let mut allow_hosts = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        if argument == OsStr::new("-h") || argument == OsStr::new("--help") {
            return Ok(ConveyParse::Help);
        }
        if matches!(
            argument.to_str(),
            Some("-v" | "--verbose" | "-d" | "--debug")
        ) {
            index += 1;
            continue;
        }
        if argument == OsStr::new("--read-only") {
            read_only = true;
            index += 1;
            continue;
        }
        if argument == OsStr::new("--prepare-read-only") {
            prepare_read_only = true;
            index += 1;
            continue;
        }
        if argument == OsStr::new("--bind") {
            let value = args.get(index + 1).ok_or_else(|| {
                ConveyUsageError(format!(
                    "{}: error: argument --bind: expected one argument",
                    copy.command
                ))
            })?;
            let raw = value.to_str().ok_or_else(|| {
                ConveyUsageError(format!(
                    "{}: error: argument --bind: invalid IP address",
                    copy.command
                ))
            })?;
            let parsed = raw.parse::<std::net::IpAddr>().map_err(|_| {
                ConveyUsageError(format!(
                    "{}: error: argument --bind: invalid IP address: '{raw}'",
                    copy.command
                ))
            })?;
            bind = Some(parsed);
            index += 2;
            continue;
        }
        if let Some(raw) = argument
            .to_str()
            .and_then(|item| item.strip_prefix("--bind="))
        {
            let parsed = raw.parse::<std::net::IpAddr>().map_err(|_| {
                ConveyUsageError(format!(
                    "{}: error: argument --bind: invalid IP address: '{raw}'",
                    copy.command
                ))
            })?;
            bind = Some(parsed);
            index += 1;
            continue;
        }
        if argument == OsStr::new("--clock") {
            let value = args.get(index + 1).ok_or_else(|| {
                ConveyUsageError(format!(
                    "{}: error: argument --clock: expected one argument",
                    copy.command
                ))
            })?;
            let raw = value.to_str().ok_or_else(|| {
                ConveyUsageError(format!(
                    "{}: error: argument --clock: invalid UTF-8 timestamp",
                    copy.command
                ))
            })?;
            if raw.trim().is_empty() {
                return Err(ConveyUsageError(format!(
                    "{}: error: argument --clock: must not be empty",
                    copy.command
                )));
            }
            clock = Some(raw.to_owned());
            index += 2;
            continue;
        }
        if let Some(raw) = argument
            .to_str()
            .and_then(|item| item.strip_prefix("--clock="))
        {
            if raw.trim().is_empty() {
                return Err(ConveyUsageError(format!(
                    "{}: error: argument --clock: must not be empty",
                    copy.command
                )));
            }
            clock = Some(raw.to_owned());
            index += 1;
            continue;
        }
        if argument == OsStr::new("--allow-host") {
            let value = args.get(index + 1).ok_or_else(|| {
                ConveyUsageError(format!(
                    "{}: error: argument --allow-host: expected one argument",
                    copy.command
                ))
            })?;
            let raw = value.to_str().ok_or_else(|| {
                ConveyUsageError(format!(
                    "{}: error: argument --allow-host: invalid UTF-8 host",
                    copy.command
                ))
            })?;
            let normalized = parse_allow_host(raw)
                .map_err(|detail| ConveyUsageError(format!("{}: error: {detail}", copy.command)))?;
            allow_hosts.push(normalized);
            index += 2;
            continue;
        }
        if let Some(raw) = argument
            .to_str()
            .and_then(|item| item.strip_prefix("--allow-host="))
        {
            let normalized = parse_allow_host(raw)
                .map_err(|detail| ConveyUsageError(format!("{}: error: {detail}", copy.command)))?;
            allow_hosts.push(normalized);
            index += 1;
            continue;
        }
        if argument == OsStr::new("--port") {
            let value = args.get(index + 1).ok_or_else(|| {
                ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.port.expected.one.argument",
                    [("command", &copy.command)],
                    || "argument --port: expected one argument".to_owned(),
                ))
            })?;
            let value = value.to_str().ok_or_else(|| {
                ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.port.invalid.int.value",
                    [("command", &copy.command)],
                    || "argument --port: invalid int value".to_owned(),
                ))
            })?;
            let parsed = value.parse::<i32>().map_err(|_| {
                ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.port.invalid.int.value.value",
                    [("command", &copy.command), ("value", &(value))],
                    || format!("argument --port: invalid int value: '{value}'"),
                ))
            })?;
            if !(1..=65535).contains(&parsed) {
                return Err(ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535",
                    [("command", &copy.command)],
                    || "argument --port: must be between 1 and 65535".to_owned(),
                )));
            }
            port = Some(parsed as u16);
            index += 2;
            continue;
        }
        if let Some(value) = argument
            .to_str()
            .and_then(|item| item.strip_prefix("--port="))
        {
            let parsed = value.parse::<i32>().map_err(|_| {
                ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.port.invalid.int.value.value",
                    [("command", &copy.command), ("value", &(value))],
                    || format!("argument --port: invalid int value: '{value}'"),
                ))
            })?;
            if !(1..=65535).contains(&parsed) {
                return Err(ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535",
                    [("command", &copy.command)],
                    || "argument --port: must be between 1 and 65535".to_owned(),
                )));
            }
            port = Some(parsed as u16);
            index += 1;
            continue;
        }
        if argument == OsStr::new("--journal") {
            let value = args.get(index + 1).ok_or_else(|| {
                ConveyUsageError(copy.diagnostic(
                    "journal.cli.host.parser.convey.argument.journal.expected.one.argument",
                    [("command", &copy.command)],
                    || "argument --journal: expected one argument".to_owned(),
                ))
            })?;
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(ConveyUsageError(
            copy.diagnostic(
                "journal.cli.host.parser.convey.unrecognized.arguments.arguments",
                [
                    ("command", &copy.command),
                    (
                        "arguments",
                        &(args[index..]
                            .iter()
                            .map(|value| value.to_string_lossy())
                            .collect::<Vec<_>>()
                            .join(" ")),
                    ),
                ],
                || {
                    format!(
                        "unrecognized arguments: {}",
                        args[index..]
                            .iter()
                            .map(|value| value.to_string_lossy())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                },
            ),
        ));
    }
    if read_only && prepare_read_only {
        return Err(ConveyUsageError(format!(
            "{}: error: --read-only and --prepare-read-only cannot be used together",
            copy.command
        )));
    }
    if !read_only && (bind.is_some() || clock.is_some() || !allow_hosts.is_empty()) {
        return Err(ConveyUsageError(format!(
            "{}: error: --bind, --clock, and --allow-host require --read-only",
            copy.command
        )));
    }
    if prepare_read_only && port.is_some() {
        return Err(ConveyUsageError(format!(
            "{}: error: --port cannot be used with --prepare-read-only",
            copy.command
        )));
    }
    let resolved_port = if prepare_read_only {
        0
    } else {
        port.ok_or_else(|| {
            ConveyUsageError(copy.diagnostic(
                "journal.cli.host.parser.convey.the.following.arguments.are.required.port",
                [("command", &copy.command)],
                || "the following arguments are required: --port".to_owned(),
            ))
        })?
    };
    Ok(ConveyParse::Run(ConveyOptions {
        port: resolved_port,
        journal_override,
        read_only,
        prepare_read_only,
        bind,
        clock,
        allow_hosts,
    }))
}

enum ScheduleParse {
    Run(ScheduleOptions),
    Help,
}

fn parse_schedule(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<ScheduleParse, ScheduleUsageError> {
    let mut verbose = false;
    let mut debug = false;
    for (index, argument) in args.iter().enumerate() {
        match argument.to_str() {
            Some("-h" | "--help") => return Ok(ScheduleParse::Help),
            Some("-v" | "--verbose") => verbose = true,
            Some("-d" | "--debug") => debug = true,
            _ => {
                return Err(ScheduleUsageError(
                    copy.diagnostic(
                        "journal.cli.host.parser.schedule.unrecognized.arguments.arguments",
                        [
                            ("command", &copy.command),
                            (
                                "arguments",
                                &(args[index..]
                                    .iter()
                                    .map(|value| value.to_string_lossy())
                                    .collect::<Vec<_>>()
                                    .join(" ")),
                            ),
                        ],
                        || {
                            format!(
                                "unrecognized arguments: {}",
                                args[index..]
                                    .iter()
                                    .map(|value| value.to_string_lossy())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )
                        },
                    ),
                ));
            }
        }
    }
    Ok(ScheduleParse::Run(ScheduleOptions { verbose, debug }))
}

fn parse_speaker_resolve(args: &[OsString]) -> Result<SpeakerResolveCommand, UsageError> {
    match args {
        [command] if command == OsStr::new("accumulate-voiceprints") => {
            Ok(SpeakerResolveCommand::AccumulateVoiceprints)
        }
        [command] if command == OsStr::new("write-owner-centroid") => {
            Ok(SpeakerResolveCommand::WriteOwnerCentroid)
        }
        [command] if command == OsStr::new("rebuild-owner-centroid") => {
            Ok(SpeakerResolveCommand::RebuildOwnerCentroid)
        }
        [command] if command == OsStr::new("write-owner-candidate") => {
            Ok(SpeakerResolveCommand::WriteOwnerCandidate)
        }
        [command] if command == OsStr::new("read-owner-candidate") => {
            Ok(SpeakerResolveCommand::ReadOwnerCandidate)
        }
        [command] if command == OsStr::new("screen-owner-contamination") => {
            Ok(SpeakerResolveCommand::ScreenOwnerContamination)
        }
        [command] if command == OsStr::new("clear-owner-candidate") => {
            Ok(SpeakerResolveCommand::ClearOwnerCandidate)
        }
        [command] if command == OsStr::new("write-voiceprint") => {
            Ok(SpeakerResolveCommand::WriteVoiceprint)
        }
        [command] if command == OsStr::new("remove-voiceprint") => {
            Ok(SpeakerResolveCommand::RemoveVoiceprint)
        }
        [command] if command == OsStr::new("backfill-voiceprint-last-seen") => {
            Ok(SpeakerResolveCommand::BackfillVoiceprintLastSeen)
        }
        [command] if command == OsStr::new("write-stub-labels") => {
            Ok(SpeakerResolveCommand::WriteStubLabels)
        }
        [command] if command == OsStr::new("write-full-labels") => {
            Ok(SpeakerResolveCommand::WriteFullLabels)
        }
        [command] if command == OsStr::new("patch-labels") => {
            Ok(SpeakerResolveCommand::PatchLabels)
        }
        [command] if command == OsStr::new("restore-label-rows") => {
            Ok(SpeakerResolveCommand::RestoreLabelRows)
        }
        [command] if command == OsStr::new("append-correction") => {
            Ok(SpeakerResolveCommand::AppendCorrection)
        }
        [command] if command == OsStr::new("wipe-speaker-artifacts") => {
            Ok(SpeakerResolveCommand::WipeSpeakerArtifacts)
        }
        [command] if command == OsStr::new("identify") => Ok(SpeakerResolveCommand::Identify),
        [command] if command == OsStr::new("undo-identify") => {
            Ok(SpeakerResolveCommand::UndoIdentify)
        }
        [command] if command == OsStr::new("bootstrap-voiceprints") => {
            Ok(SpeakerResolveCommand::BootstrapVoiceprints)
        }
        [command] if command == OsStr::new("seed-from-imports") => {
            Ok(SpeakerResolveCommand::SeedFromImports)
        }
        [command] if command == OsStr::new("merge-names") => Ok(SpeakerResolveCommand::MergeNames),
        [command] if command == OsStr::new("backfill") => Ok(SpeakerResolveCommand::Backfill),
        [command] if command == OsStr::new("backfill-status") => {
            Ok(SpeakerResolveCommand::BackfillStatus)
        }
        _ => Err(UsageError),
    }
}

fn parse_generate(args: &[OsString]) -> GenerateCommand {
    match args {
        [arg] if arg == OsStr::new("--contract") => GenerateCommand::Contract,
        [arg] if arg == OsStr::new("--one-shot") => GenerateCommand::OneShot,
        [command, arguments @ ..] if command == OsStr::new("--session") => {
            GenerateCommand::Session(GenerateSessionOptions {
                arguments: arguments.to_vec(),
            })
        }
        _ => GenerateCommand::Malformed,
    }
}

fn parse_install_models(args: &[OsString]) -> Result<InstallModelsOptions, UsageError> {
    let mut check = false;
    let mut force = false;
    let mut required_only = false;
    let mut variant = InstallModelsVariant::Auto;
    let mut variant_seen = false;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        if argument == OsStr::new("--check") {
            if check || force {
                return Err(UsageError);
            }
            check = true;
        } else if argument == OsStr::new("--force") {
            if force || check {
                return Err(UsageError);
            }
            force = true;
        } else if argument == OsStr::new("--required-only") {
            if required_only {
                return Err(UsageError);
            }
            required_only = true;
        } else {
            let value = if argument == OsStr::new("--variant") {
                index += 1;
                args.get(index).and_then(|value| value.to_str())
            } else {
                argument
                    .to_str()
                    .and_then(|value| value.strip_prefix("--variant="))
            };
            let Some(value) = value else {
                return Err(UsageError);
            };
            if variant_seen {
                return Err(UsageError);
            }
            variant = match value {
                "auto" => InstallModelsVariant::Auto,
                "cpu" => InstallModelsVariant::Cpu,
                "cuda" => InstallModelsVariant::Cuda,
                "coreml" => InstallModelsVariant::Coreml,
                _ => return Err(UsageError),
            };
            variant_seen = true;
        }
        index += 1;
    }
    Ok(InstallModelsOptions {
        check,
        force,
        required_only,
        variant,
    })
}

fn parse_install_provider(args: &[OsString]) -> Result<InstallProviderOptions, UsageError> {
    let [name] = args else {
        return Err(UsageError);
    };
    if name.as_os_str().as_encoded_bytes().starts_with(b"-") {
        return Err(UsageError);
    }
    Ok(InstallProviderOptions {
        name: name.to_str().ok_or(UsageError)?.to_owned(),
    })
}

fn parse_thinking(args: &[OsString]) -> Command {
    let Some((first, rest)) = args.split_first() else {
        return Command::ThinkingUsage;
    };
    if first == OsStr::new("--help") || first == OsStr::new("-h") {
        return Command::ThinkingHelp;
    }
    if first == OsStr::new("set-lane") {
        return Command::Thinking(parse_thinking_set_lane(rest));
    }
    if first == OsStr::new("chatgpt") {
        return Command::Thinking(parse_thinking_chatgpt(rest));
    }
    Command::ThinkingUsage
}

fn parse_thinking_chatgpt(args: &[OsString]) -> ThinkingCommand {
    let Some((first, rest)) = args.split_first() else {
        return ThinkingCommand::ChatGptUsage;
    };
    if first == OsStr::new("--help") || first == OsStr::new("-h") {
        return ThinkingCommand::ChatGptHelp;
    }
    if first == OsStr::new("sign-in") {
        return ThinkingCommand::ChatGpt(parse_thinking_chatgpt_sign_in(rest));
    }
    if first == OsStr::new("sign-out") {
        return ThinkingCommand::ChatGpt(parse_thinking_chatgpt_sign_out(rest));
    }
    if first == OsStr::new("status") {
        return ThinkingCommand::ChatGpt(parse_thinking_chatgpt_status(rest));
    }
    if first == OsStr::new("models") {
        return ThinkingCommand::ChatGpt(parse_thinking_chatgpt_models(rest));
    }
    ThinkingCommand::ChatGptUsage
}

fn parse_thinking_chatgpt_sign_in(args: &[OsString]) -> ChatGptCommand {
    let help = |arg: &OsString| arg == OsStr::new("--help") || arg == OsStr::new("-h");
    if args.iter().any(help) {
        return ChatGptCommand::SignInHelp;
    }
    let mut journal_override = None;
    let mut no_browser = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            let Some(value) = args.get(index + 1) else {
                return ChatGptCommand::SignInUsage;
            };
            if value.to_str().is_some_and(|v| v.starts_with("--"))
                || journal_override.replace(value.clone()).is_some()
            {
                return ChatGptCommand::SignInUsage;
            }
            index += 2;
        } else if arg == OsStr::new("--no-browser") {
            if no_browser {
                return ChatGptCommand::SignInUsage;
            }
            no_browser = true;
            index += 1;
        } else {
            return ChatGptCommand::SignInUsage;
        }
    }
    ChatGptCommand::SignIn(ChatGptSignInOptions {
        journal_override,
        no_browser,
    })
}

fn parse_thinking_chatgpt_sign_out(args: &[OsString]) -> ChatGptCommand {
    let help = |arg: &OsString| arg == OsStr::new("--help") || arg == OsStr::new("-h");
    if args.iter().any(help) {
        return ChatGptCommand::SignOutHelp;
    }
    let mut journal_override = None;
    let mut forget = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            let Some(value) = args.get(index + 1) else {
                return ChatGptCommand::SignOutUsage;
            };
            if value.to_str().is_some_and(|v| v.starts_with("--"))
                || journal_override.replace(value.clone()).is_some()
            {
                return ChatGptCommand::SignOutUsage;
            }
            index += 2;
        } else if arg == OsStr::new("--forget") {
            if forget {
                return ChatGptCommand::SignOutUsage;
            }
            forget = true;
            index += 1;
        } else {
            return ChatGptCommand::SignOutUsage;
        }
    }
    ChatGptCommand::SignOut(ChatGptSignOutOptions {
        journal_override,
        forget,
    })
}

fn parse_thinking_chatgpt_status(args: &[OsString]) -> ChatGptCommand {
    let help = |arg: &OsString| arg == OsStr::new("--help") || arg == OsStr::new("-h");
    if args.iter().any(help) {
        return ChatGptCommand::StatusHelp;
    }
    let mut journal_override = None;
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            let Some(value) = args.get(index + 1) else {
                return ChatGptCommand::StatusUsage;
            };
            if value.to_str().is_some_and(|v| v.starts_with("--"))
                || journal_override.replace(value.clone()).is_some()
            {
                return ChatGptCommand::StatusUsage;
            }
            index += 2;
        } else if arg == OsStr::new("--json") {
            if json {
                return ChatGptCommand::StatusUsage;
            }
            json = true;
            index += 1;
        } else {
            return ChatGptCommand::StatusUsage;
        }
    }
    ChatGptCommand::Status(ChatGptStatusOptions {
        journal_override,
        json,
    })
}

fn parse_thinking_chatgpt_models(args: &[OsString]) -> ChatGptCommand {
    let help = |arg: &OsString| arg == OsStr::new("--help") || arg == OsStr::new("-h");
    if args.iter().any(help) {
        return ChatGptCommand::ModelsHelp;
    }
    let mut journal_override = None;
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            let Some(value) = args.get(index + 1) else {
                return ChatGptCommand::ModelsUsage;
            };
            if value.to_str().is_some_and(|v| v.starts_with("--"))
                || journal_override.replace(value.clone()).is_some()
            {
                return ChatGptCommand::ModelsUsage;
            }
            index += 2;
        } else if arg == OsStr::new("--json") {
            if json {
                return ChatGptCommand::ModelsUsage;
            }
            json = true;
            index += 1;
        } else {
            return ChatGptCommand::ModelsUsage;
        }
    }
    ChatGptCommand::Models(ChatGptModelsOptions {
        journal_override,
        json,
    })
}

fn parse_thinking_set_lane(args: &[OsString]) -> ThinkingCommand {
    let help =
        |argument: &OsString| argument == OsStr::new("--help") || argument == OsStr::new("-h");
    if args.iter().any(help) {
        return ThinkingCommand::SetLaneHelp;
    }
    let Some((lane_token, rest)) = args.split_first() else {
        return ThinkingCommand::SetLaneUsage;
    };
    if lane_token.as_os_str().as_encoded_bytes().starts_with(b"-") {
        return ThinkingCommand::SetLaneUsage;
    }
    let Some(lane) = lane_token.to_str() else {
        return ThinkingCommand::SetLaneUsage;
    };
    let mut provider = None;
    let mut model = None;
    let mut journal_override = None;
    let mut index = 0;
    while index < rest.len() {
        let argument = rest[index].as_os_str();
        if argument == OsStr::new("--provider")
            || argument == OsStr::new("--model")
            || argument == OsStr::new("--journal")
        {
            let Some(value) = rest.get(index + 1) else {
                return ThinkingCommand::SetLaneUsage;
            };
            if value.to_str().is_some_and(|value| value.starts_with("--")) {
                return ThinkingCommand::SetLaneUsage;
            }
            if argument == OsStr::new("--provider") {
                let Some(text) = value.to_str() else {
                    return ThinkingCommand::SetLaneUsage;
                };
                if provider.replace(text.to_owned()).is_some() {
                    return ThinkingCommand::SetLaneUsage;
                }
            } else if argument == OsStr::new("--model") {
                let Some(text) = value.to_str() else {
                    return ThinkingCommand::SetLaneUsage;
                };
                if model.replace(text.to_owned()).is_some() {
                    return ThinkingCommand::SetLaneUsage;
                }
            } else if journal_override.replace(value.clone()).is_some() {
                return ThinkingCommand::SetLaneUsage;
            }
            index += 2;
        } else {
            return ThinkingCommand::SetLaneUsage;
        }
    }
    ThinkingCommand::SetLane(ThinkingSetLaneOptions {
        lane: lane.to_owned(),
        provider,
        model,
        journal_override,
    })
}

fn parse_local(args: &[OsString]) -> Result<LocalCommand, UsageError> {
    match args {
        [command] if command == OsStr::new("probe-nvidia") => Ok(LocalCommand::ProbeNvidia),
        [command] if command == OsStr::new("plan") => Ok(LocalCommand::Plan),
        [command] if command == OsStr::new("connect") => Ok(LocalCommand::Connect),
        [command, rest @ ..] if command == OsStr::new("install") => {
            parse_local_install(rest).map(LocalCommand::Install)
        }
        [command] if command == OsStr::new("generate") => Ok(LocalCommand::Generate),
        _ => Err(UsageError),
    }
}

fn parse_local_install(args: &[OsString]) -> Result<InstallCommand, UsageError> {
    match args {
        [one, two] if one == OsStr::new("pins") && two == OsStr::new("local") => {
            Ok(InstallCommand::PinsLocal)
        }
        [one, two] if one == OsStr::new("paths") && two == OsStr::new("local") => {
            Ok(InstallCommand::PathsLocal)
        }
        [one, two] if one == OsStr::new("fingerprint") && two == OsStr::new("local") => {
            Ok(InstallCommand::FingerprintLocal)
        }
        [one, two] if one == OsStr::new("fingerprint") && two == OsStr::new("parakeet") => {
            Ok(InstallCommand::FingerprintParakeet)
        }
        [one, two] if one == OsStr::new("pins") && two == OsStr::new("parakeet") => {
            Ok(InstallCommand::PinsParakeet)
        }
        [one, two] if one == OsStr::new("paths") && two == OsStr::new("parakeet") => {
            Ok(InstallCommand::PathsParakeet)
        }
        [one, two] if one == OsStr::new("verify") && two == OsStr::new("sha256") => {
            Ok(InstallCommand::VerifySha256)
        }
        [one, two] if one == OsStr::new("cuda") && two == OsStr::new("trust") => {
            Ok(InstallCommand::CudaTrust)
        }
        [one, two] if one == OsStr::new("manifest") && two == OsStr::new("vulkan") => {
            Ok(InstallCommand::ManifestVulkan)
        }
        [one, two] if one == OsStr::new("manifest") && two == OsStr::new("cuda") => {
            Ok(InstallCommand::ManifestCuda)
        }
        [one, two] if one == OsStr::new("manifest") && two == OsStr::new("model") => {
            Ok(InstallCommand::ManifestModel)
        }
        [one, two] if one == OsStr::new("inspect") && two == OsStr::new("local") => {
            Ok(InstallCommand::InspectLocal)
        }
        [one, two] if one == OsStr::new("inspect") && two == OsStr::new("parakeet") => {
            Ok(InstallCommand::InspectParakeet)
        }
        [one] if one == OsStr::new("probe-binary") => Ok(InstallCommand::ProbeBinary),
        [one, two] if one == OsStr::new("run") && two == OsStr::new("local") => {
            Ok(InstallCommand::RunLocal)
        }
        [one, two] if one == OsStr::new("run") && two == OsStr::new("parakeet") => {
            Ok(InstallCommand::RunParakeet)
        }
        _ => Err(UsageError),
    }
}

fn parse_journal_config(args: &[OsString]) -> Result<JournalConfigCommand, UsageError> {
    match args {
        [command, rest @ ..] if command == OsStr::new("read") => {
            parse_journal_config_read(rest).map(JournalConfigCommand::Read)
        }
        [command, rest @ ..] if command == OsStr::new("commit") => {
            parse_journal_config_commit(rest).map(JournalConfigCommand::Commit)
        }
        _ => Err(UsageError),
    }
}

fn parse_config(args: &[OsString]) -> Result<ConfigCommand, UsageError> {
    match args {
        [show] if show == OsStr::new("show") => Ok(ConfigCommand::Show),
        [journal, path, rest @ ..]
            if journal == OsStr::new("journal")
                && path.to_str().is_some_and(|path| !path.starts_with('-')) =>
        {
            let path = path.to_str().ok_or(UsageError)?.to_owned();
            let mut action = None;
            let mut yes = false;
            let mut dry_run = false;
            for arg in rest {
                match arg.to_str() {
                    Some("--move") if action.is_none() => action = Some(ConfigAction::Move),
                    Some("--switch") if action.is_none() => action = Some(ConfigAction::Switch),
                    Some("--force") if action.is_none() => action = Some(ConfigAction::Force),
                    Some("--yes") if !dry_run => yes = true,
                    Some("--dry-run") if !yes => dry_run = true,
                    _ => return Err(UsageError),
                }
            }
            Ok(ConfigCommand::Journal(ConfigJournalOptions {
                path,
                action,
                yes,
                dry_run,
            }))
        }
        _ => Err(UsageError),
    }
}

fn parse_brain(args: &[OsString]) -> Result<BrainCommand, UsageError> {
    match args {
        [command, rest @ ..] if command == OsStr::new("refresh") => {
            parse_brain_refresh_session(rest).map(BrainCommand::RefreshSession)
        }
        [command, rest @ ..] if command == OsStr::new("prerequisite-renewal") => {
            parse_brain_prerequisite_renewal_session(rest)
                .map(BrainCommand::PrerequisiteRenewalSession)
        }
        [command, rest @ ..] if command == OsStr::new("record-runtime-failure") => {
            parse_brain_runtime_failure(rest).map(BrainCommand::RecordRuntimeFailure)
        }
        [command, rest @ ..] if command == OsStr::new("inspect") => {
            parse_brain_inspect(rest).map(BrainCommand::Inspect)
        }
        [command, rest @ ..] if command == OsStr::new("fingerprint") => {
            parse_brain_fingerprint(rest).map(|()| BrainCommand::Fingerprint)
        }
        _ => Err(UsageError),
    }
}

fn parse_brain_refresh_session(
    args: &[OsString],
) -> Result<BrainRefreshSessionOptions, UsageError> {
    let mut journal_override = None;
    let mut run_id = None;
    let mut expect = None;
    let mut bundled_runtime_fingerprint_sha256 = None;
    let mut session = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--session") {
            if session {
                return Err(UsageError);
            }
            session = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            journal_override = Some(brain_os_value(args, index)?);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--run-id") {
            if run_id.is_some() {
                return Err(UsageError);
            }
            run_id = Some(brain_string_value(args, index)?);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--expect-fingerprint") {
            if expect.is_some() {
                return Err(UsageError);
            }
            expect = Some(BrainRefreshExpectArg::Sha256(brain_sha256_value(
                args, index,
            )?));
            index += 2;
            continue;
        }
        if arg == OsStr::new("--expect-absent") {
            if expect.is_some() {
                return Err(UsageError);
            }
            expect = Some(BrainRefreshExpectArg::Absent);
            index += 1;
            continue;
        }
        if arg == OsStr::new("--bundled-runtime-fingerprint") {
            if bundled_runtime_fingerprint_sha256.is_some() {
                return Err(UsageError);
            }
            bundled_runtime_fingerprint_sha256 = Some(brain_sha256_value(args, index)?);
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    if !session {
        return Err(UsageError);
    }
    Ok(BrainRefreshSessionOptions {
        journal_override,
        run_id,
        expect,
        bundled_runtime_fingerprint_sha256,
    })
}

fn parse_brain_prerequisite_renewal_session(
    args: &[OsString],
) -> Result<BrainPrerequisiteRenewalSessionOptions, UsageError> {
    let mut journal_override = None;
    let mut run_id = None;
    let mut expected_fingerprint_sha256 = None;
    let mut bundled_runtime_fingerprint_sha256 = None;
    let mut session = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--session") {
            if session {
                return Err(UsageError);
            }
            session = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            journal_override = Some(brain_os_value(args, index)?);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--run-id") {
            if run_id.is_some() {
                return Err(UsageError);
            }
            run_id = Some(brain_string_value(args, index)?);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--expect-fingerprint") {
            if expected_fingerprint_sha256.is_some() {
                return Err(UsageError);
            }
            expected_fingerprint_sha256 = Some(brain_sha256_value(args, index)?);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--bundled-runtime-fingerprint") {
            if bundled_runtime_fingerprint_sha256.is_some() {
                return Err(UsageError);
            }
            bundled_runtime_fingerprint_sha256 = Some(brain_sha256_value(args, index)?);
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    if !session {
        return Err(UsageError);
    }
    Ok(BrainPrerequisiteRenewalSessionOptions {
        journal_override,
        run_id,
        expected_fingerprint_sha256,
        bundled_runtime_fingerprint_sha256,
    })
}

fn parse_brain_runtime_failure(
    args: &[OsString],
) -> Result<BrainRuntimeFailureOptions, UsageError> {
    let mut journal_override = None;
    let mut index = 0;
    while index < args.len() {
        if args[index].as_os_str() != OsStr::new("--journal") || journal_override.is_some() {
            return Err(UsageError);
        }
        journal_override = Some(brain_os_value(args, index)?);
        index += 2;
    }
    Ok(BrainRuntimeFailureOptions { journal_override })
}

fn parse_brain_inspect(args: &[OsString]) -> Result<BrainInspectOptions, UsageError> {
    let mut journal_override = None;
    let mut bundled_runtime_fingerprint_sha256 = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            journal_override = Some(brain_os_value(args, index)?);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--bundled-runtime-fingerprint") {
            if bundled_runtime_fingerprint_sha256.is_some() {
                return Err(UsageError);
            }
            bundled_runtime_fingerprint_sha256 = Some(brain_sha256_value(args, index)?);
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(BrainInspectOptions {
        journal_override,
        bundled_runtime_fingerprint_sha256,
    })
}

fn parse_brain_fingerprint(args: &[OsString]) -> Result<(), UsageError> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(UsageError)
    }
}

fn brain_os_value(args: &[OsString], index: usize) -> Result<OsString, UsageError> {
    let value = args.get(index + 1).ok_or(UsageError)?;
    if value.to_str().is_some_and(|value| value.starts_with('-')) {
        return Err(UsageError);
    }
    Ok(value.clone())
}

fn brain_string_value(args: &[OsString], index: usize) -> Result<String, UsageError> {
    let value = brain_os_value(args, index)?;
    let value = value.into_string().map_err(|_| UsageError)?;
    if value.is_empty() {
        return Err(UsageError);
    }
    Ok(value)
}

fn brain_sha256_value(args: &[OsString], index: usize) -> Result<String, UsageError> {
    let value = brain_string_value(args, index)?;
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(UsageError);
    }
    Ok(value)
}

fn parse_journal_config_read(args: &[OsString]) -> Result<JournalConfigReadOptions, UsageError> {
    let mut journal_override = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_journal_config_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(JournalConfigReadOptions { journal_override })
}

fn parse_journal_config_commit(
    args: &[OsString],
) -> Result<JournalConfigCommitOptions, UsageError> {
    let mut journal_override = None;
    let mut lock_timeout_ms = None;
    let mut expect = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_journal_config_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        if arg == OsStr::new("--lock-timeout-ms") {
            if lock_timeout_ms.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_journal_config_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            let value = value.to_str().ok_or(UsageError)?;
            if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(UsageError);
            }
            let timeout = value.parse::<u64>().map_err(|_| UsageError)?;
            if timeout == 0 {
                return Err(UsageError);
            }
            lock_timeout_ms = Some(timeout);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--expect") {
            if expect.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_journal_config_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            expect = Some(parse_journal_config_expect(value)?);
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(JournalConfigCommitOptions {
        journal_override,
        lock_timeout_ms,
        expect: expect.ok_or(UsageError)?,
    })
}

fn parse_journal_config_expect(value: &OsString) -> Result<JournalConfigExpectArg, UsageError> {
    if value == OsStr::new("absent") {
        return Ok(JournalConfigExpectArg::Absent);
    }
    let value = value.to_str().ok_or(UsageError)?;
    let Some(hex) = value.strip_prefix("sha256:") else {
        return Err(UsageError);
    };
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(UsageError);
    }
    Ok(JournalConfigExpectArg::Sha256(value.to_owned()))
}

fn is_journal_config_flag(value: &OsStr) -> bool {
    matches!(
        value.to_str(),
        Some("--journal" | "--lock-timeout-ms" | "--expect")
    )
}

fn parse_spl(copy: ParserCopy<'_>, args: &[OsString]) -> Result<SplCommand, SplUsageError> {
    let [command, rest @ ..] = args else {
        return Err(SplUsageError(copy.diagnostic(
            "journal.cli.host.parser.spl.the.following.arguments.are.required.service",
            [("command", &copy.command)],
            || "the following arguments are required: service".to_owned(),
        )));
    };
    if command != OsStr::new("service") {
        return Err(SplUsageError(copy.diagnostic(
            "journal.cli.host.parser.spl.invalid.choice.choose.from.service.value",
            [
                ("command", &copy.command),
                ("value", &(command.to_string_lossy())),
            ],
            || {
                format!(
                    "invalid choice: {} (choose from service)",
                    command.to_string_lossy()
                )
            },
        )));
    }
    parse_service(rest).map(SplCommand::Service).map_err(|_| {
        SplUsageError(
            copy.diagnostic(
                "journal.cli.host.parser.spl.unrecognized.arguments.arguments",
                [
                    ("command", &copy.command),
                    (
                        "arguments",
                        &(rest
                            .iter()
                            .map(|value| value.to_string_lossy())
                            .collect::<Vec<_>>()
                            .join(" ")),
                    ),
                ],
                || {
                    format!(
                        "unrecognized arguments: {}",
                        rest.iter()
                            .map(|value| value.to_string_lossy())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                },
            ),
        )
    })
}

fn parse_mcp(copy: ParserCopy<'_>, args: &[OsString]) -> Result<McpCommand, McpUsageError> {
    let [command, rest @ ..] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.required.v2",
            [("command", &copy.command)],
            || "the following arguments are required: connect, service, local-door, status, token, pairing, oauth, permission, activity, probe"
                .to_owned(),
        )));
    };
    match command.to_str() {
        Some("connect") => parse_mcp_connect(copy, rest),
        Some("service") if rest.is_empty() => Ok(McpCommand::Service),
        Some("local-door") if rest.is_empty() => Ok(McpCommand::LocalDoor),
        Some("status") if rest.is_empty() => Ok(McpCommand::Status),
        Some("token") => parse_mcp_token(copy, rest).map(McpCommand::Token),
        Some("pairing") => parse_mcp_pairing(copy, rest).map(McpCommand::Pairing),
        Some("oauth") => parse_mcp_oauth(copy, rest).map(McpCommand::Oauth),
        Some("permission") => parse_mcp_permission(copy, rest).map(McpCommand::Permission),
        Some("activity") => parse_mcp_activity(copy, rest).map(McpCommand::Activity),
        Some("probe") => parse_mcp_probe(copy, rest).map(McpCommand::Probe),
        _ => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.invalid.mcp.command.value",
            [
                ("command", &copy.command),
                ("value", &(command.to_string_lossy())),
            ],
            || format!("invalid MCP command: {}", command.to_string_lossy()),
        ))),
    }
}

fn parse_mcp_connect(copy: ParserCopy<'_>, args: &[OsString]) -> Result<McpCommand, McpUsageError> {
    match args {
        [] => Ok(McpCommand::Connect { json: false }),
        [flag] if flag == OsStr::new("--json") => Ok(McpCommand::Connect { json: true }),
        [flag, arg, ..] if flag == OsStr::new("--json") => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.connect.unexpected.arg",
            [
                ("command", &copy.command),
                ("value", &(arg.to_string_lossy())),
            ],
            || {
                format!(
                    "unrecognized argument for connect: {}",
                    arg.to_string_lossy()
                )
            },
        ))),
        [arg, ..] => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.connect.unexpected.arg",
            [
                ("command", &copy.command),
                ("value", &(arg.to_string_lossy())),
            ],
            || {
                format!(
                    "unrecognized argument for connect: {}",
                    arg.to_string_lossy()
                )
            },
        ))),
    }
}

fn parse_mcp_permission(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpPermissionCommand, McpUsageError> {
    let [subcommand, rest @ ..] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear",
            [("command", &copy.command)],
            || "the following arguments are required: show, set, clear".to_owned(),
        )));
    };
    match subcommand.to_str() {
        Some("show") => {
            if rest.is_empty() {
                Ok(McpPermissionCommand::Show { target: None })
            } else {
                let target = parse_mcp_target(copy, rest)?;
                Ok(McpPermissionCommand::Show {
                    target: Some(target),
                })
            }
        }
        Some("set") => parse_mcp_permission_set(copy, rest),
        Some("clear") => {
            let target = parse_mcp_target(copy, rest)?;
            Ok(McpPermissionCommand::Clear { target })
        }
        _ => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value",
            [
                ("command", &copy.command),
                ("value", &(subcommand.to_string_lossy())),
            ],
            || {
                format!(
                    "invalid MCP permission command: {}",
                    subcommand.to_string_lossy()
                )
            },
        ))),
    }
}

fn parse_mcp_permission_set(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpPermissionCommand, McpUsageError> {
    let mut target_args = Vec::new();
    let mut preset: Option<String> = None;
    let mut categories = Vec::new();
    let mut facets = Vec::new();
    let mut places_precision: Option<String> = None;
    let mut tiles: Option<bool> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == OsStr::new("--preset") {
            let value = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset",
                    [("command", &copy.command)],
                    || "expected argument after --preset".to_owned(),
                ))
            })?;
            let value = value
                .to_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    McpUsageError(copy.diagnostic(
                        "journal.cli.host.parser.mcp.permission.set.preset.nonempty",
                        [("command", &copy.command)],
                        || "preset must be valid UTF-8 and nonempty".to_owned(),
                    ))
                })?;
            if preset.is_some() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.preset.repeated",
                    [("command", &copy.command)],
                    || "--preset may only be given once".to_owned(),
                )));
            }
            preset = Some(value.to_owned());
        } else if let Some(value) = arg
            .to_str()
            .and_then(|value| value.strip_prefix("--preset="))
        {
            if value.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.preset.nonempty",
                    [("command", &copy.command)],
                    || "preset must be valid UTF-8 and nonempty".to_owned(),
                )));
            }
            if preset.is_some() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.preset.repeated",
                    [("command", &copy.command)],
                    || "--preset may only be given once".to_owned(),
                )));
            }
            preset = Some(value.to_owned());
        } else if arg == OsStr::new("--tiles") {
            if tiles == Some(false) {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.tiles.conflict",
                    [("command", &copy.command)],
                    || "--tiles and --no-tiles cannot be combined".to_owned(),
                )));
            }
            tiles = Some(true);
        } else if arg == OsStr::new("--no-tiles") {
            if tiles == Some(true) {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.tiles.conflict",
                    [("command", &copy.command)],
                    || "--tiles and --no-tiles cannot be combined".to_owned(),
                )));
            }
            tiles = Some(false);
        } else if arg == OsStr::new("--category") {
            let value = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.expected.argument.after.category",
                    [("command", &copy.command)],
                    || "expected argument after --category".to_owned(),
                ))
            })?;
            let value = value
                .to_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    McpUsageError(copy.diagnostic(
                        "journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty",
                        [("command", &copy.command)],
                        || "category must be valid UTF-8 and nonempty".to_owned(),
                    ))
                })?;
            categories.push(value.to_owned());
        } else if let Some(value) = arg
            .to_str()
            .and_then(|value| value.strip_prefix("--category="))
        {
            if value.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty",
                    [("command", &copy.command)],
                    || "category must be nonempty".to_owned(),
                )));
            }
            categories.push(value.to_owned());
        } else if arg == OsStr::new("--facet") {
            let value = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet",
                    [("command", &copy.command)],
                    || "expected argument after --facet".to_owned(),
                ))
            })?;
            let value = value
                .to_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    McpUsageError(copy.diagnostic(
                        "journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty",
                        [("command", &copy.command)],
                        || "facet name must be valid UTF-8 and nonempty".to_owned(),
                    ))
                })?;
            facets.push(value.to_owned());
        } else if let Some(value) = arg
            .to_str()
            .and_then(|value| value.strip_prefix("--facet="))
        {
            if value.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty",
                    [("command", &copy.command)],
                    || "facet name must be nonempty".to_owned(),
                )));
            }
            facets.push(value.to_owned());
        } else if arg == OsStr::new("--places-precision") {
            let value = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision",
                    [("command", &copy.command)],
                    || "expected argument after --places-precision".to_owned(),
                ))
            })?;
            let value = value
                .to_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    McpUsageError(copy.diagnostic(
                        "journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty",
                        [("command", &copy.command)],
                        || "places precision must be valid UTF-8 and nonempty".to_owned(),
                    ))
                })?;
            if places_precision.is_some() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.places.precision.repeated",
                    [("command", &copy.command)],
                    || "--places-precision may only be given once".to_owned(),
                )));
            }
            places_precision = Some(value.to_owned());
        } else if let Some(value) = arg
            .to_str()
            .and_then(|value| value.strip_prefix("--places-precision="))
        {
            if value.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty",
                    [("command", &copy.command)],
                    || "places precision must be nonempty".to_owned(),
                )));
            }
            if places_precision.is_some() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.places.precision.repeated",
                    [("command", &copy.command)],
                    || "--places-precision may only be given once".to_owned(),
                )));
            }
            places_precision = Some(value.to_owned());
        } else {
            target_args.push(arg.clone());
        }
    }
    let target = parse_mcp_target(copy, &target_args)?;
    if preset.is_none() && categories.is_empty() {
        match tiles {
            Some(true) => {}
            Some(false) => {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.notiles.alone",
                    [("command", &copy.command)],
                    || {
                        "--no-tiles requires --preset or at least one --category; use clear to remove all permissions"
                            .to_owned()
                    },
                )));
            }
            None => {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.permission.set.choice.required",
                    [("command", &copy.command)],
                    || "pass --preset, at least one --category, or --tiles".to_owned(),
                )));
            }
        }
    }
    Ok(McpPermissionCommand::Set {
        target,
        preset,
        categories,
        facets,
        places_precision,
        tiles,
    })
}

const DEFAULT_ACTIVITY_LIMIT: usize = 20;

fn parse_mcp_activity(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpActivityCommand, McpUsageError> {
    let mut target_args = Vec::new();
    let mut command = McpActivityCommand {
        limit: DEFAULT_ACTIVITY_LIMIT,
        ..McpActivityCommand::default()
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let (flag, inline) = match arg.to_str() {
            Some(value) => match value.split_once('=') {
                Some((flag, inline)) => (flag.to_owned(), Some(inline.to_owned())),
                None => (value.to_owned(), None),
            },
            None => {
                target_args.push(arg.clone());
                continue;
            }
        };
        let mut take = |name: &str| -> Result<String, McpUsageError> {
            match inline.clone() {
                Some(value) if !value.is_empty() => Ok(value),
                Some(_) => Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.activity.must.be.nonempty.name",
                    [("command", &copy.command), ("name", &(name))],
                    || format!("{name} must be nonempty"),
                ))),
                None => iter
                    .next()
                    .and_then(|value| value.to_str().map(str::to_owned))
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| {
                        McpUsageError(copy.diagnostic(
                            "journal.cli.host.parser.mcp.activity.expected.argument.after.name",
                            [("command", &copy.command), ("name", &(name))],
                            || format!("expected argument after {name}"),
                        ))
                    }),
            }
        };
        match flag.as_str() {
            "--tool" => command.tool = Some(take("--tool")?),
            "--outcome" => command.outcome = Some(take("--outcome")?),
            "--day-from" => command.day_from = Some(validate_day(copy, &take("--day-from")?)?),
            "--day-to" => command.day_to = Some(validate_day(copy, &take("--day-to")?)?),
            "--limit" => {
                let value = take("--limit")?;
                command.limit = value
                    .parse::<usize>()
                    .ok()
                    .filter(|limit| (1..=1000).contains(limit))
                    .ok_or_else(|| {
                        McpUsageError(copy.diagnostic(
                            "journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000",
                            [("command", &copy.command)],
                            || "--limit must be between 1 and 1000".to_owned(),
                        ))
                    })?;
            }
            "--json" => command.json = true,
            // The connection-target flags belong to `parse_mcp_target`, which
            // reads them from the leftovers. Both the `--flag value` and the
            // `--flag=value` forms pass through untouched.
            "--token" | "--oauth" | "--created" => target_args.push(arg.clone()),
            // ⚠ Every other unrecognized flag stops here rather than falling
            // through to the target: `--tools search` would otherwise be
            // reported as a bad connection target rather than as the typo it is.
            other if other.starts_with("--") => {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other",
                    [("command", &copy.command), ("other", &(other))],
                    || format!(
                        "unknown option {other}; accepted: --token, --oauth, --created, --tool, \
                        --outcome, --day-from, --day-to, --limit, --json"
                    ),
                )));
            }
            _ => target_args.push(arg.clone()),
        }
    }
    if !target_args.is_empty() {
        command.target = Some(parse_mcp_target(copy, &target_args)?);
    }
    Ok(command)
}

/// ⚠ A day bound is compared as bytes against an eight-digit chronicle
/// directory name, so anything else silently compares wrong rather than
/// failing. Reject it here instead.
fn validate_day(copy: ParserCopy<'_>, value: &str) -> Result<String, McpUsageError> {
    if value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(value.to_owned())
    } else {
        Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value",
            [
                ("command", &copy.command),
                ("value", &(format!("{value:?}"))),
            ],
            || format!("day must be eight digits (YYYYMMDD), got {value:?}"),
        )))
    }
}

fn parse_mcp_probe(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpProbeCommand, McpUsageError> {
    let mut target_args = Vec::new();
    let mut tool = None;
    let mut arguments = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == OsStr::new("--tool") {
            tool = Some(
                iter.next()
                    .ok_or_else(|| {
                        McpUsageError(copy.diagnostic(
                            "journal.cli.host.parser.mcp.probe.expected.argument.after.tool",
                            [("command", &copy.command)],
                            || "expected argument after --tool".to_owned(),
                        ))
                    })?
                    .to_string_lossy()
                    .into_owned(),
            );
        } else if let Some(value) = arg.to_str().and_then(|value| value.strip_prefix("--tool=")) {
            tool = Some(value.to_owned());
        } else if arg == OsStr::new("--arguments") {
            arguments = Some(
                iter.next()
                    .ok_or_else(|| {
                        McpUsageError(copy.diagnostic(
                            "journal.cli.host.parser.mcp.probe.expected.argument.after.arguments",
                            [("command", &copy.command)],
                            || "expected argument after --arguments".to_owned(),
                        ))
                    })?
                    .to_string_lossy()
                    .into_owned(),
            );
        } else if let Some(value) = arg
            .to_str()
            .and_then(|value| value.strip_prefix("--arguments="))
        {
            arguments = Some(value.to_owned());
        } else {
            target_args.push(arg.clone());
        }
    }
    let tool = tool.filter(|value| !value.is_empty()).ok_or_else(|| {
        McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.probe.tool.is.required",
            [("command", &copy.command)],
            || "--tool is required".to_owned(),
        ))
    })?;
    let arguments = arguments.filter(|value| !value.is_empty()).ok_or_else(|| {
        McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.probe.arguments.is.required",
            [("command", &copy.command)],
            || "--arguments is required".to_owned(),
        ))
    })?;
    Ok(McpProbeCommand {
        target: parse_mcp_target(copy, &target_args)?,
        tool,
        arguments,
    })
}

fn parse_mcp_target(copy: ParserCopy<'_>, args: &[OsString]) -> Result<McpTarget, McpUsageError> {
    let mut token_label: Option<String> = None;
    let mut oauth_client_id: Option<String> = None;
    let mut oauth_created: Option<String> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == OsStr::new("--token") {
            let val = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.expected.argument.after.token",
                    [("command", &copy.command)],
                    || "expected argument after --token".to_owned(),
                ))
            })?;
            let s = val.to_str().filter(|s| !s.is_empty()).ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty",
                    [("command", &copy.command)],
                    || "token label must be valid UTF-8 and nonempty".to_owned(),
                ))
            })?;
            token_label = Some(s.to_owned());
        } else if let Some(val) = arg.to_str().and_then(|s| s.strip_prefix("--token=")) {
            if val.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.token.label.must.be.nonempty",
                    [("command", &copy.command)],
                    || "token label must be nonempty".to_owned(),
                )));
            }
            token_label = Some(val.to_owned());
        } else if arg == OsStr::new("--oauth") {
            let val = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.expected.argument.after.oauth",
                    [("command", &copy.command)],
                    || "expected argument after --oauth".to_owned(),
                ))
            })?;
            let s = val.to_str().filter(|s| !s.is_empty()).ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty",
                    [("command", &copy.command)],
                    || "oauth client-id must be valid UTF-8 and nonempty".to_owned(),
                ))
            })?;
            oauth_client_id = Some(s.to_owned());
        } else if let Some(val) = arg.to_str().and_then(|s| s.strip_prefix("--oauth=")) {
            if val.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty",
                    [("command", &copy.command)],
                    || "oauth client-id must be nonempty".to_owned(),
                )));
            }
            oauth_client_id = Some(val.to_owned());
        } else if arg == OsStr::new("--created") {
            let val = iter.next().ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.expected.argument.after.created",
                    [("command", &copy.command)],
                    || "expected argument after --created".to_owned(),
                ))
            })?;
            let s = val.to_str().filter(|s| !s.is_empty()).ok_or_else(|| {
                McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty",
                    [("command", &copy.command)],
                    || "created timestamp must be valid UTF-8 and nonempty".to_owned(),
                ))
            })?;
            oauth_created = Some(s.to_owned());
        } else if let Some(val) = arg.to_str().and_then(|s| s.strip_prefix("--created=")) {
            if val.is_empty() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty",
                    [("command", &copy.command)],
                    || "created timestamp must be nonempty".to_owned(),
                )));
            }
            oauth_created = Some(val.to_owned());
        } else {
            return Err(McpUsageError(copy.diagnostic(
                "journal.cli.host.parser.mcp.target.unexpected.argument.option",
                [
                    ("command", &copy.command),
                    ("option", &(arg.to_string_lossy())),
                ],
                || format!("unexpected argument: {}", arg.to_string_lossy()),
            )));
        }
    }

    match (token_label, oauth_client_id) {
        (Some(label), None) => {
            if oauth_created.is_some() {
                return Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token",
                    [("command", &copy.command)],
                    || "--created cannot be used with --token".to_owned(),
                )));
            }
            Ok(McpTarget::Token { label })
        }
        (None, Some(client_id)) => Ok(McpTarget::Oauth {
            client_id,
            created_at: oauth_created,
        }),
        (Some(_), Some(_)) => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both",
            [("command", &copy.command)],
            || "specify either --token or --oauth, not both".to_owned(),
        ))),
        (None, None) => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required",
            [("command", &copy.command)],
            || "one of --token or --oauth is required".to_owned(),
        ))),
    }
}

fn parse_backfill_facet_ids(args: &[OsString]) -> Result<bool, ()> {
    match args {
        [] => Ok(false),
        [flag] if flag == OsStr::new("--commit") => Ok(true),
        _ => Err(()),
    }
}

fn parse_mcp_token(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpTokenCommand, McpUsageError> {
    let [command, rest @ ..] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke",
            [("command", &copy.command)],
            || "the following arguments are required: create, list, revoke".to_owned(),
        )));
    };
    match command.to_str() {
        Some("list") if rest.is_empty() => Ok(McpTokenCommand::List),
        Some("create") => {
            parse_mcp_token_label(copy, rest).map(|label| McpTokenCommand::Create { label })
        }
        Some("revoke") => {
            parse_mcp_token_label(copy, rest).map(|label| McpTokenCommand::Revoke { label })
        }
        _ => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value",
            [
                ("command", &copy.command),
                ("value", &(command.to_string_lossy())),
            ],
            || format!("invalid MCP token command: {}", command.to_string_lossy()),
        ))),
    }
}

fn parse_mcp_token_label(copy: ParserCopy<'_>, args: &[OsString]) -> Result<String, McpUsageError> {
    let [flag, label] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label",
            [("command", &copy.command)],
            || "the following arguments are required: --label LABEL".to_owned(),
        )));
    };
    if flag != OsStr::new("--label") || label.is_empty() {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument",
            [("command", &copy.command)],
            || "expected exactly one --label LABEL argument".to_owned(),
        )));
    }
    label
        .to_str()
        .filter(|label| !label.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            McpUsageError(copy.diagnostic(
                "journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty",
                [("command", &copy.command)],
                || "label must be valid UTF-8 and nonempty".to_owned(),
            ))
        })
}

fn parse_mcp_pairing(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpPairingCommand, McpUsageError> {
    let [command, rest @ ..] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke",
            [("command", &copy.command)],
            || "the following arguments are required: generate, revoke".to_owned(),
        )));
    };
    match command.to_str() {
        Some("generate") => {
            if rest.is_empty() {
                Ok(McpPairingCommand::Generate { door: None })
            } else if let [flag, door] = rest {
                if flag != OsStr::new("--door") {
                    return Err(McpUsageError(copy.diagnostic(
                        "journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument",
                        [("command", &copy.command)],
                        || {
                            "expected optional `--door local|lan|solstone.me|hostname` argument"
                            .to_owned()
                            },
                    )));
                }
                let door_str = door.to_str().unwrap_or("");
                match door_str {
                    "local" | "lan" | "solstone.me" | "hostname" => {
                        Ok(McpPairingCommand::Generate {
                            door: Some(door_str.to_owned()),
                        })
                    }
                    _ => Err(McpUsageError(copy.diagnostic(
                        "journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname",
                        [("command", &copy.command)],
                        || "unknown door, choose one of local, lan, solstone.me, hostname"
                            .to_owned(),
                    ))),
                }
            } else {
                Err(McpUsageError(copy.diagnostic(
                    "journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument",
                    [("command", &copy.command)],
                    || "expected optional `--door local|lan|solstone.me|hostname` argument"
                        .to_owned(),
                )))
            }
        }
        Some("revoke") if rest.is_empty() => Ok(McpPairingCommand::Revoke),
        _ => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value",
            [
                ("command", &copy.command),
                ("value", &(command.to_string_lossy())),
            ],
            || format!("invalid MCP pairing command: {}", command.to_string_lossy()),
        ))),
    }
}

fn parse_mcp_oauth(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<McpOauthCommand, McpUsageError> {
    let [command, rest @ ..] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke",
            [("command", &copy.command)],
            || "the following arguments are required: list, revoke".to_owned(),
        )));
    };
    match command.to_str() {
        Some("list") if rest.is_empty() => Ok(McpOauthCommand::List),
        Some("revoke") => parse_mcp_oauth_client_id(copy, rest)
            .map(|client_id| McpOauthCommand::Revoke { client_id }),
        _ => Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value",
            [
                ("command", &copy.command),
                ("value", &(command.to_string_lossy())),
            ],
            || format!("invalid MCP oauth command: {}", command.to_string_lossy()),
        ))),
    }
}

fn parse_mcp_oauth_client_id(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<String, McpUsageError> {
    let [flag, client_id] = args else {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id",
            [("command", &copy.command)],
            || "the following arguments are required: --client-id CLIENT_ID".to_owned(),
        )));
    };
    if flag != OsStr::new("--client-id") || client_id.is_empty() {
        return Err(McpUsageError(copy.diagnostic(
            "journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument",
            [("command", &copy.command)],
            || "expected exactly one --client-id CLIENT_ID argument".to_owned(),
        )));
    }
    client_id
        .to_str()
        .filter(|client_id| !client_id.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            McpUsageError(copy.diagnostic(
                "journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty",
                [("command", &copy.command)],
                || "client-id must be valid UTF-8 and nonempty".to_owned(),
            ))
        })
}

fn parse_service(args: &[OsString]) -> Result<ServiceOptions, UsageError> {
    let mut verbose = false;
    let mut debug = false;
    for argument in args {
        let argument = argument.as_os_str();
        if argument == OsStr::new("-v") || argument == OsStr::new("--verbose") {
            if verbose {
                return Err(UsageError);
            }
            verbose = true;
            continue;
        }
        if argument == OsStr::new("-d") || argument == OsStr::new("--debug") {
            if debug {
                return Err(UsageError);
            }
            debug = true;
            continue;
        }
        return Err(UsageError);
    }
    Ok(ServiceOptions { verbose, debug })
}

enum SenseParse {
    Run(SenseOptions),
    Help,
}

enum CortexParse {
    Run(ServiceOptions),
    Help,
}

fn parse_cortex(copy: ParserCopy<'_>, args: &[OsString]) -> Result<CortexParse, CortexUsageError> {
    let mut verbose = false;
    let mut debug = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].to_str() {
            Some("-h" | "--help") => return Ok(CortexParse::Help),
            Some("-v" | "--verbose") if !verbose => verbose = true,
            Some("-d" | "--debug") if !debug => debug = true,
            _ => {
                return Err(CortexUsageError(
                    copy.diagnostic(
                        "journal.cli.host.parser.cortex.unrecognized.arguments.arguments",
                        [
                            ("command", &copy.command),
                            (
                                "arguments",
                                &(args[index..]
                                    .iter()
                                    .map(|value| value.to_string_lossy())
                                    .collect::<Vec<_>>()
                                    .join(" ")),
                            ),
                        ],
                        || {
                            format!(
                                "unrecognized arguments: {}",
                                args[index..]
                                    .iter()
                                    .map(|value| value.to_string_lossy())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )
                        },
                    ),
                ));
            }
        }
        index += 1;
    }
    Ok(CortexParse::Run(ServiceOptions { verbose, debug }))
}

fn parse_sense(args: &[OsString]) -> Result<SenseParse, ()> {
    let mut day = None;
    let mut jobs = 1;
    let mut reprocess = None;
    let mut segment = None;
    let mut stream = None;
    let mut dry_run = false;
    let mut verbose = false;
    let mut debug = false;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        if matches!(argument.to_str(), Some("-h" | "--help")) {
            return Ok(SenseParse::Help);
        }
        match argument.to_str() {
            Some("-v" | "--verbose") => verbose = true,
            Some("-d" | "--debug") => debug = true,
            Some("--dry-run") => dry_run = true,
            Some("-j" | "--jobs") => {
                let value = sense_value(args, &mut index)?;
                jobs = value.parse::<i64>().map_err(|_| ())?;
            }
            Some("--day") => day = Some(sense_value(args, &mut index)?),
            Some("--segment") => segment = Some(sense_value(args, &mut index)?),
            Some("--stream") => stream = Some(sense_value(args, &mut index)?),
            Some("--reprocess") => {
                reprocess = Some(match sense_value(args, &mut index)?.as_str() {
                    "screen" => SenseReprocessKind::Screen,
                    "audio" => SenseReprocessKind::Audio,
                    "image" => SenseReprocessKind::Image,
                    "all" => SenseReprocessKind::All,
                    _ => return Err(()),
                });
            }
            Some(value) if value.starts_with("--day=") => {
                day = Some(value[6..].to_owned());
            }
            Some(value) if value.starts_with("--segment=") => {
                segment = Some(value[10..].to_owned());
            }
            Some(value) if value.starts_with("--stream=") => {
                stream = Some(value[9..].to_owned());
            }
            Some(value) if value.starts_with("--jobs=") => {
                jobs = value[7..].parse::<i64>().map_err(|_| ())?;
            }
            Some(value) if value.starts_with("--reprocess=") => {
                reprocess = Some(match &value[12..] {
                    "screen" => SenseReprocessKind::Screen,
                    "audio" => SenseReprocessKind::Audio,
                    "image" => SenseReprocessKind::Image,
                    "all" => SenseReprocessKind::All,
                    _ => return Err(()),
                });
            }
            _ => return Err(()),
        }
        index += 1;
    }
    // Match the reference's combination validation order before validating the
    // individual filter formats. This parser runs before journal resolution.
    if reprocess.is_some() && day.is_none()
        || segment.is_some() && day.is_none()
        || stream.is_some() && day.is_none()
        || dry_run && day.is_none()
    {
        return Err(());
    }
    if segment
        .as_deref()
        .is_some_and(|value| segment_key(value).is_none())
    {
        return Err(());
    }
    if stream
        .as_deref()
        .is_some_and(|value| value != "_default" && !valid_stream_name(value))
    {
        return Err(());
    }
    Ok(SenseParse::Run(SenseOptions {
        day,
        jobs,
        reprocess,
        segment,
        stream,
        dry_run,
        verbose,
        debug,
    }))
}

fn sense_value(args: &[OsString], index: &mut usize) -> Result<String, ()> {
    *index += 1;
    let value = args.get(*index).ok_or(())?;
    if value.to_string_lossy().starts_with('-') {
        return Err(());
    }
    value.clone().into_string().map_err(|_| ())
}

fn valid_stream_name(value: &str) -> bool {
    let mut bytes = value.bytes();
    matches!(bytes.next(), Some(byte) if byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

fn parse_health(args: &[OsString]) -> Result<(bool, bool), ()> {
    let mut verbose = false;
    let mut debug = false;
    for argument in args {
        let argument = argument.as_os_str();
        if argument == OsStr::new("-v") || argument == OsStr::new("--verbose") {
            if verbose {
                return Err(());
            }
            verbose = true;
            continue;
        }
        if argument == OsStr::new("-d") || argument == OsStr::new("--debug") {
            if debug {
                return Err(());
            }
            debug = true;
            continue;
        }
        return Err(());
    }
    Ok((verbose, debug))
}

fn parse_service_logs(args: &[OsString]) -> ServiceLogsArgs {
    ServiceLogsArgs {
        follow: args
            .iter()
            .any(|argument| argument == OsStr::new("-f") || argument == OsStr::new("--follow")),
    }
}

// SERVICE_ARGS_FOUNDATION_BEGIN
/// The usage text retained by the private service lifecycle grammar.
#[doc(hidden)]
pub const SERVICE_USAGE: &str = concat!(
    "Usage: solstone journal service <install|uninstall|start|stop|restart|status|logs>\n",
    "       solstone journal service install [--port PORT] [--initial-start-at-sign-in {on,off}]  (default: 5015; Windows only)\n",
    "       solstone journal service restart [--if-installed]  (restart; --if-installed noops if not installed)\n",
    "       solstone journal up                             (start + status; service must be installed)\n",
    "       solstone journal down                           (stop)\n",
);

/// The hidden service verb the Windows post-update hook runs.
#[doc(hidden)]
pub const SERVICE_RESUME_AFTER_UPDATE: &str = "__resume-after-update";
/// The hidden service verb run inside Velopack's before-uninstall hook.
#[doc(hidden)]
pub const SERVICE_BEFORE_UNINSTALL: &str = "__before-uninstall";
/// The hidden service verb the Windows journal app polls for one JSON line.
#[doc(hidden)]
pub const SERVICE_APP_STATUS: &str = "__app-status";
/// The hidden service verb the Windows journal app runs before applying an update.
#[doc(hidden)]
pub const SERVICE_STOP_FOR_UPDATE: &str = "__stop-for-update";
/// The hidden service verb the Windows journal app runs to restore owner intent if an apply fails.
#[doc(hidden)]
pub const SERVICE_RESTORE_UPDATE_INTENT: &str = "__restore-update-intent";
/// The hidden service verb the Windows journal app sets its sign-in switch with.
#[doc(hidden)]
pub const SERVICE_SIGN_IN: &str = "__sign-in";
/// The hidden service verb the Windows journal app uses to switch to another journal folder.
#[doc(hidden)]
pub const SERVICE_SWITCH: &str = "__switch";

/// A parsed service lifecycle action. This pure grammar is not executable.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceAction {
    Install {
        /// `None` when the owner named no `--port`. The platform then keeps
        /// the port the registration already carries, because re-registering
        /// an established journal onto the 5015 default silently moves it off
        /// its own port -- measured on Windows, true everywhere.
        port: Option<solstone_core_operational_logs::ServicePort>,
        installation_guard: Option<ServiceInstallationGuardArguments>,
        initial_start_at_sign_in: Option<solstone_core_setup::args::InitialStartAtSignIn>,
    },
    Uninstall,
    Start,
    Stop,
    Restart {
        if_installed: bool,
    },
    Status,
    Logs {
        follow: bool,
    },
    Up,
    Down,
    /// Hidden: started by the Windows build's post-update and post-install
    /// hook to put back the resident an update took down. Never in usage text.
    ResumeAfterUpdate,
    /// Hidden: remove the task before Velopack sweeps its executable.
    BeforeUninstall,
    /// Hidden: the Windows journal app's machine-readable status line.
    AppStatus,
    /// Hidden: the verb the Windows journal app uses to stop the service before an update, disabling it and recording owner intent.
    StopForUpdate,
    /// Hidden: the verb the Windows journal app uses to restore saved owner intent after an update or failed apply.
    RestoreUpdateIntent,
    /// Hidden: whether signing in starts the journal, set by the Windows
    /// journal app (`__sign-in on|off`).
    SignIn {
        on: bool,
    },
    /// Hidden: stop the active journal, coherently rebind installation identity,
    /// saved coordinates, and the Windows scheduled task to `journal`, and start it.
    Switch {
        journal: String,
    },
}

/// The hidden identity fields carried from `journal setup` to service rendering.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceInstallationGuardArguments {
    pub namespace: String,
    pub id: String,
    pub generation: String,
    pub journal_token: String,
}

/// A dynamic service diagnostic sanitized for exactly one terminal rendering.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeServiceDiagnostic(String);

/// Whether an argument is shaped like a port number, on the same axis the port
/// grammar reads: `parse_integer_text` strips one leading `+` or `-` before it
/// looks at digits, so the refusal has to as well. Underscores and non-ASCII
/// digits are deliberately out: the grammar takes them, but nobody types them
/// at a port and treating them as number-shaped would widen the range sentence
/// to arguments it does not describe.
fn is_port_shaped(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

impl SafeServiceDiagnostic {
    fn invalid_port_text(copy: ParserCopy<'_>, value: &str) -> Self {
        Self(solstone_core_cli_copy::display_for(
            copy.language(),
            "journal.cli.host.service.port.invalid",
            [(
                "value",
                &(solstone_core_system_health::sanitize_for_terminal(value)),
            )],
        ))
    }

    fn invalid_port_value(copy: ParserCopy<'_>, value: &OsStr) -> Self {
        Self(solstone_core_cli_copy::display_for(
            copy.language(),
            "journal.cli.host.service.port.invalid",
            [(
                "value",
                &(solstone_core_system_health::sanitize_os_bytes_for_terminal(
                    value.as_encoded_bytes(),
                )),
            )],
        ))
    }

    fn incomplete_installation_guard() -> Self {
        // Left capitalized on purpose, unlike every owner-reachable message in
        // this type. This branch is only reachable with an `--installation-*`
        // flag, which is the hidden field set `journal setup` passes; it is an
        // assertion about a programming error, not owner copy. The owner-facing
        // form of this failure is the lowercase
        // "this installation couldn't be verified." recovery.
        Self("Error: installation identity arguments must be supplied together".to_owned())
    }

    fn unexpected_install_argument(copy: ParserCopy<'_>, value: &OsStr) -> Self {
        // A bare port was accepted silently and then ignored, so
        // `journal service install 6123` re-registered the task on the default
        // and exited 0. Name the argument, then add a remedy that fits what the
        // owner actually typed. This is the catch-all arm for every
        // unrecognised argument, so one unconditional remedy is wrong three
        // different ways, and each arm below exists because of a specific way a
        // reader would be misled:
        //
        // One sentence in three fillings, not three sentences. Every arm is the
        // same imperative -- "pass ... as --port ..." -- and the arms differ
        // only in how much of it we can fill in from what the owner typed.
        //
        // The predicate is **what `service install` will actually accept**, not
        // what the port grammar will parse and not what a `u16` will hold.
        // Those three sets differ, and each gap is a way to hand someone a
        // remedy that fails at the next seam:
        //
        //   * `parse_service_port` parses integer text without imposing a
        //     machine range, so `--port 99999` is accepted here and refused
        //     further in.
        //   * a `u16` holds `0`, which `WindowsServiceAction::arguments`
        //     refuses outright with a message that also blames the journal
        //     path.
        //   * that grammar also strips one leading `+` or `-`, so `+99999` is
        //     number-shaped to an owner *and* to the parser, and only the
        //     accept set separates it from a real port.
        //
        // So: echo the owner's own literal when it is a port this command will
        // take; otherwise, if the argument is number-shaped at all, name the
        // range; otherwise name the flag. `is_port_shaped` deliberately allows
        // the sign the grammar allows, because the arm boundary has to sit on
        // the same axis the grammar does or the gap reopens one character to
        // the left.
        //
        // Echoing the LITERAL, not the parsed value: `007` is the owner's
        // value and `7` is ours. The arm exists to hand back what they typed.
        //
        // Casing is house lowercase: a leading `error:` is sentence prose, not
        // a field label.
        let text =
            solstone_core_system_health::sanitize_os_bytes_for_terminal(value.as_encoded_bytes());
        let literal = value.to_str();
        let accepted_port = literal
            .and_then(|text| text.parse::<u16>().ok())
            .is_some_and(|port| port != 0);
        Self(if let (true, Some(port)) = (accepted_port, literal) {
            solstone_core_cli_copy::display_for(
                copy.language(),
                "journal.cli.host.service.argument.port",
                [("text", &(text)), ("port", &(port))],
            )
        } else if literal.is_some_and(is_port_shaped) {
            solstone_core_cli_copy::display_for(
                copy.language(),
                "journal.cli.host.service.argument.range",
                [("text", &(text))],
            )
        } else {
            solstone_core_cli_copy::display_for(
                copy.language(),
                "journal.cli.host.service.argument.unexpected",
                [("text", &(text))],
            )
        })
    }

    fn invalid_initial_start_at_sign_in(copy: ParserCopy<'_>) -> Self {
        Self(solstone_core_cli_copy::render_for(
            copy.language(),
            "journal.cli.host.service.sign.in.invalid",
            &[],
        ))
    }

    fn unknown_subcommand(copy: ParserCopy<'_>, value: &OsStr) -> Self {
        // The retained Python owner prints this guidance on two lines. This pure
        // foundation deliberately keeps dynamic failures to one physical line.
        // Both tokens stay lowercase: the command list is part of the sentence,
        // not a title-cased list heading.
        Self(solstone_core_cli_copy::display_for(
            copy.language(),
            "journal.cli.host.service.subcommand.unknown",
            [(
                "value",
                &(solstone_core_system_health::sanitize_os_bytes_for_terminal(
                    value.as_encoded_bytes(),
                )),
            )],
        ))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Render a sanitized service diagnostic as exactly one physical stderr line.
#[doc(hidden)]
#[must_use]
pub fn render_service_diagnostic(diagnostic: &SafeServiceDiagnostic) -> String {
    format!("{}\n", diagnostic.as_str())
}

/// The outcome of parsing the service lifecycle argument grammar.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceParseOutcome {
    Dispatch(ServiceAction),
    Exit {
        code: u8,
        stdout: Option<String>,
        stderr: Option<SafeServiceDiagnostic>,
    },
}

/// Parse the retained `--port` argv grammar without converting argv lossily,
/// defaulting to 5015 when the owner named no port.
#[doc(hidden)]
pub fn parse_service_port_argv(
    args: &[OsString],
) -> Result<solstone_core_operational_logs::ServicePort, SafeServiceDiagnostic> {
    parse_service_port_argv_with_copy(ParserCopy::default(), args)
}
fn parse_service_port_argv_with_copy(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<solstone_core_operational_logs::ServicePort, SafeServiceDiagnostic> {
    match parse_service_port_argv_opt_with_copy(copy, args)? {
        Some(port) => Ok(port),
        None => {
            solstone_core_operational_logs::parse_service_port(SERVICE_DEFAULT_PORT).map_err(|_| {
                SafeServiceDiagnostic::invalid_port_value(copy, OsStr::new(SERVICE_DEFAULT_PORT))
            })
        }
    }
}

/// The port a fresh installation takes when nothing else names one.
const SERVICE_DEFAULT_PORT: &str = "5015";

/// Parse `--port` without substituting a default, so a caller can tell
/// "the owner asked for 5015" from "the owner asked for nothing".
#[doc(hidden)]
pub fn parse_service_port_argv_opt(
    args: &[OsString],
) -> Result<Option<solstone_core_operational_logs::ServicePort>, SafeServiceDiagnostic> {
    parse_service_port_argv_opt_with_copy(ParserCopy::default(), args)
}
fn parse_service_port_argv_opt_with_copy(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<Option<solstone_core_operational_logs::ServicePort>, SafeServiceDiagnostic> {
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        if argument == OsStr::new("--port") {
            let Some(value) = args.get(index + 1) else {
                break;
            };
            let Some(value_text) = value.to_str() else {
                return Err(SafeServiceDiagnostic::invalid_port_value(
                    copy,
                    value.as_os_str(),
                ));
            };
            return solstone_core_operational_logs::parse_service_port(value_text)
                .map(Some)
                .map_err(|_| SafeServiceDiagnostic::invalid_port_text(copy, value_text));
        }
        if let Some(argument_text) = argument.to_str()
            && let Some(value) = argument_text.strip_prefix("--port=")
        {
            return solstone_core_operational_logs::parse_service_port(value)
                .map(Some)
                .map_err(|_| SafeServiceDiagnostic::invalid_port_text(copy, argument_text));
        }
        index += 1;
    }
    Ok(None)
}

#[allow(clippy::type_complexity)]
fn parse_service_install_argv(
    copy: ParserCopy<'_>,
    args: &[OsString],
) -> Result<
    (
        Option<solstone_core_operational_logs::ServicePort>,
        Option<ServiceInstallationGuardArguments>,
        Option<solstone_core_setup::args::InitialStartAtSignIn>,
    ),
    SafeServiceDiagnostic,
> {
    let port = parse_service_port_argv_opt_with_copy(copy, args)?;
    let mut namespace = None;
    let mut id = None;
    let mut generation = None;
    let mut journal_token = None;
    let mut initial_start_at_sign_in = None;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_os_str();
        let Some(name) = argument.to_str() else {
            return Err(SafeServiceDiagnostic::unexpected_install_argument(
                copy, argument,
            ));
        };
        if name == "--port" {
            // Consumed by the port grammar above, value included.
            index += 2;
            continue;
        }
        if name.starts_with("--port=") {
            index += 1;
            continue;
        }
        if name == "--initial-start-at-sign-in" {
            if initial_start_at_sign_in.is_some() {
                return Err(SafeServiceDiagnostic::invalid_initial_start_at_sign_in(
                    copy,
                ));
            }
            let Some(value) = args.get(index + 1).and_then(|v| v.to_str()) else {
                return Err(SafeServiceDiagnostic::invalid_initial_start_at_sign_in(
                    copy,
                ));
            };
            let Some(choice) = solstone_core_setup::args::InitialStartAtSignIn::parse_token(value)
            else {
                return Err(SafeServiceDiagnostic::invalid_initial_start_at_sign_in(
                    copy,
                ));
            };
            initial_start_at_sign_in = Some(choice);
            index += 2;
            continue;
        }
        if let Some(value) = name.strip_prefix("--initial-start-at-sign-in=") {
            if initial_start_at_sign_in.is_some() {
                return Err(SafeServiceDiagnostic::invalid_initial_start_at_sign_in(
                    copy,
                ));
            }
            let Some(choice) = solstone_core_setup::args::InitialStartAtSignIn::parse_token(value)
            else {
                return Err(SafeServiceDiagnostic::invalid_initial_start_at_sign_in(
                    copy,
                ));
            };
            initial_start_at_sign_in = Some(choice);
            index += 1;
            continue;
        }
        let field = match name {
            "--installation-namespace" => Some(&mut namespace),
            "--installation-id" => Some(&mut id),
            "--installation-generation" => Some(&mut generation),
            "--installation-journal-token" => Some(&mut journal_token),
            // Everything else used to be skipped in silence, which is how a
            // bare positional port reached the default branch unnoticed.
            _ => {
                return Err(SafeServiceDiagnostic::unexpected_install_argument(
                    copy, argument,
                ));
            }
        };
        let Some(field) = field else {
            index += 1;
            continue;
        };
        let Some(value) = args.get(index + 1).and_then(|value| value.to_str()) else {
            return Err(SafeServiceDiagnostic::incomplete_installation_guard());
        };
        if field.replace(value.to_owned()).is_some() {
            return Err(SafeServiceDiagnostic::incomplete_installation_guard());
        }
        index += 2;
    }
    match (namespace, id, generation, journal_token) {
        (None, None, None, None) => Ok((port, None, initial_start_at_sign_in)),
        (Some(namespace), Some(id), Some(generation), Some(journal_token)) => Ok((
            port,
            Some(ServiceInstallationGuardArguments {
                namespace,
                id,
                generation,
                journal_token,
            }),
            initial_start_at_sign_in,
        )),
        _ => Err(SafeServiceDiagnostic::incomplete_installation_guard()),
    }
}

/// Parse the complete retained service lifecycle grammar without dispatching it.
#[doc(hidden)]
pub fn parse_service_args(args: &[OsString]) -> ServiceParseOutcome {
    parse_service_args_with_copy(ParserCopy::default(), args)
}
fn parse_service_args_with_copy(copy: ParserCopy<'_>, args: &[OsString]) -> ServiceParseOutcome {
    if let [command, rest @ ..] = args
        && command == OsStr::new("logs")
    {
        let parsed = parse_service_logs(rest);
        return ServiceParseOutcome::Dispatch(ServiceAction::Logs {
            follow: parsed.follow,
        });
    }
    if args
        .iter()
        .any(|argument| argument == OsStr::new("--help") || argument == OsStr::new("-h"))
    {
        return ServiceParseOutcome::Exit {
            code: 0,
            stdout: Some(solstone_core_cli_copy::render_for(
                copy.language(),
                "journal.cli.host.service.usage",
                &[],
            )),
            stderr: None,
        };
    }
    let Some(command) = args.first() else {
        return ServiceParseOutcome::Exit {
            code: 1,
            stdout: Some(solstone_core_cli_copy::render_for(
                copy.language(),
                "journal.cli.host.service.usage",
                &[],
            )),
            stderr: None,
        };
    };
    let rest = &args[1..];
    if command == OsStr::new("install") {
        return match parse_service_install_argv(copy, rest) {
            Ok((port, installation_guard, initial_start_at_sign_in)) => {
                ServiceParseOutcome::Dispatch(ServiceAction::Install {
                    port,
                    installation_guard,
                    initial_start_at_sign_in,
                })
            }
            Err(stderr) => ServiceParseOutcome::Exit {
                code: 1,
                stdout: None,
                stderr: Some(stderr),
            },
        };
    }
    if command == OsStr::new("up") {
        return ServiceParseOutcome::Dispatch(ServiceAction::Up);
    }
    if command == OsStr::new("restart") {
        return ServiceParseOutcome::Dispatch(ServiceAction::Restart {
            if_installed: rest.iter().any(|argument| argument == "--if-installed"),
        });
    }
    let action = if command == OsStr::new("uninstall") {
        Some(ServiceAction::Uninstall)
    } else if command == OsStr::new("start") {
        Some(ServiceAction::Start)
    } else if command == OsStr::new("stop") {
        Some(ServiceAction::Stop)
    } else if command == OsStr::new("status") {
        Some(ServiceAction::Status)
    } else if command == OsStr::new("down") {
        Some(ServiceAction::Down)
    } else if command == OsStr::new(SERVICE_RESUME_AFTER_UPDATE) && rest.is_empty() {
        Some(ServiceAction::ResumeAfterUpdate)
    } else if command == OsStr::new(SERVICE_BEFORE_UNINSTALL) && rest.is_empty() {
        Some(ServiceAction::BeforeUninstall)
    } else if command == OsStr::new(SERVICE_APP_STATUS) && rest.is_empty() {
        Some(ServiceAction::AppStatus)
    } else if command == OsStr::new(SERVICE_STOP_FOR_UPDATE) && rest.is_empty() {
        Some(ServiceAction::StopForUpdate)
    } else if command == OsStr::new(SERVICE_RESTORE_UPDATE_INTENT) && rest.is_empty() {
        Some(ServiceAction::RestoreUpdateIntent)
    } else if command == OsStr::new(SERVICE_SIGN_IN) {
        match rest {
            [switch] if switch == OsStr::new("on") => Some(ServiceAction::SignIn { on: true }),
            [switch] if switch == OsStr::new("off") => Some(ServiceAction::SignIn { on: false }),
            _ => None,
        }
    } else if command == OsStr::new(SERVICE_SWITCH) {
        match rest {
            [journal] => journal
                .to_str()
                .filter(|path| !path.is_empty())
                .map(|path| ServiceAction::Switch {
                    journal: path.to_owned(),
                }),
            _ => None,
        }
    } else {
        None
    };
    action.map_or_else(
        || ServiceParseOutcome::Exit {
            code: 1,
            stdout: None,
            stderr: Some(SafeServiceDiagnostic::unknown_subcommand(
                copy,
                command.as_os_str(),
            )),
        },
        ServiceParseOutcome::Dispatch,
    )
}
// SERVICE_ARGS_FOUNDATION_END

enum HealthLogsParse {
    Run(HealthLogsArgs),
    Help(HealthLogsArgs),
}

fn parse_health_logs(args: &[OsString]) -> Result<HealthLogsParse, Box<HealthLogsArgs>> {
    let mut result = HealthLogsArgs {
        count: "5".to_owned(),
        follow: false,
        since: None,
        service: None,
        grep: None,
        verbose: false,
        debug: false,
        value_checks: Vec::new(),
    };
    let mut index = 0;
    let mut saw_unknown = false;
    while index < args.len() {
        let argument = args[index]
            .to_str()
            .ok_or_else(|| Box::new(result.clone()))?;
        if argument == "-h" {
            return Ok(HealthLogsParse::Help(result));
        }
        if argument == "--" {
            return Err(Box::new(result));
        }
        if argument.starts_with("--") {
            match health_logs_long_option(argument).map_err(|_| Box::new(result.clone()))? {
                Some((HealthLogsLongOption::Help, None)) => {
                    return Ok(HealthLogsParse::Help(result));
                }
                Some((HealthLogsLongOption::Verbose, None)) => {
                    result.verbose = true;
                    index += 1;
                    continue;
                }
                Some((HealthLogsLongOption::Debug, None)) => {
                    result.debug = true;
                    index += 1;
                    continue;
                }
                Some((option, attached)) => {
                    let value = attached
                        .map(str::to_owned)
                        .map_or_else(|| detached_health_logs_value(args, index + 1), Ok)
                        .map_err(|_| Box::new(result.clone()))?;
                    match option {
                        HealthLogsLongOption::Since => {
                            result.since = Some(value.clone());
                            result.value_checks.push(HealthLogsValueCheck::Since(value));
                        }
                        HealthLogsLongOption::Service => result.service = Some(value),
                        HealthLogsLongOption::Grep => {
                            result.grep = Some(value.clone());
                            result.value_checks.push(HealthLogsValueCheck::Grep(value));
                        }
                        HealthLogsLongOption::Help
                        | HealthLogsLongOption::Verbose
                        | HealthLogsLongOption::Debug => return Err(Box::new(result)),
                    }
                    index += if attached.is_some() { 1 } else { 2 };
                    continue;
                }
                None => {}
            }
        }
        if argument.starts_with('-') && argument.len() > 2 {
            match parse_health_logs_short_cluster(argument, args, index, &mut result) {
                Err(()) => return Err(Box::new(result)),
                Ok(Some(HealthLogsShortCluster::Help)) => {
                    return Ok(HealthLogsParse::Help(result));
                }
                Ok(Some(HealthLogsShortCluster::Consumed(arguments))) => {
                    index += arguments;
                    continue;
                }
                Ok(None) => {}
            }
        }
        if matches!(argument, "-f") {
            result.follow = true;
            index += 1;
            continue;
        }
        if argument == "-v" {
            result.verbose = true;
            index += 1;
            continue;
        }
        if argument == "-d" {
            result.debug = true;
            index += 1;
            continue;
        }
        if argument == "-c" {
            result.count = detached_health_logs_value(args, index + 1)
                .map_err(|_| Box::new(result.clone()))?;
            result
                .value_checks
                .push(HealthLogsValueCheck::Count(result.count.clone()));
            index += 2;
            continue;
        }
        saw_unknown = true;
        index += 1;
    }
    if saw_unknown {
        Err(Box::new(result))
    } else {
        Ok(HealthLogsParse::Run(result))
    }
}

enum HealthLogsShortCluster {
    Help,
    Consumed(usize),
}

fn parse_health_logs_short_cluster(
    argument: &str,
    args: &[OsString],
    index: usize,
    result: &mut HealthLogsArgs,
) -> Result<Option<HealthLogsShortCluster>, ()> {
    let bytes = argument.as_bytes();
    let mut offset = 1;
    let mut follow = result.follow;
    let mut verbose = result.verbose;
    let mut debug = result.debug;
    while offset < bytes.len() {
        match bytes[offset] {
            b'h' => {
                result.follow = follow;
                result.verbose = verbose;
                result.debug = debug;
                return Ok(Some(HealthLogsShortCluster::Help));
            }
            b'f' => follow = true,
            b'v' => verbose = true,
            b'd' => debug = true,
            b'c' => {
                let attached = &argument[offset + 1..];
                let (value, arguments) = if attached.is_empty() {
                    (detached_health_logs_value(args, index + 1)?, 2)
                } else {
                    (attached.strip_prefix('=').unwrap_or(attached).to_owned(), 1)
                };
                result.count = value.clone();
                result.follow = follow;
                result.verbose = verbose;
                result.debug = debug;
                result.value_checks.push(HealthLogsValueCheck::Count(value));
                return Ok(Some(HealthLogsShortCluster::Consumed(arguments)));
            }
            _ => return Ok(None),
        }
        offset += 1;
    }
    result.follow = follow;
    result.verbose = verbose;
    result.debug = debug;
    Ok(Some(HealthLogsShortCluster::Consumed(1)))
}

#[derive(Clone, Copy)]
enum HealthLogsLongOption {
    Help,
    Since,
    Service,
    Grep,
    Verbose,
    Debug,
}

fn health_logs_long_option(
    argument: &str,
) -> Result<Option<(HealthLogsLongOption, Option<&str>)>, ()> {
    let (option, attached) = argument
        .split_once('=')
        .map_or((argument, None), |(option, value)| (option, Some(value)));
    let options = [
        ("--help", HealthLogsLongOption::Help),
        ("--since", HealthLogsLongOption::Since),
        ("--service", HealthLogsLongOption::Service),
        ("--grep", HealthLogsLongOption::Grep),
        ("--verbose", HealthLogsLongOption::Verbose),
        ("--debug", HealthLogsLongOption::Debug),
    ];
    if let Some((_, exact)) = options.iter().find(|(name, _)| *name == option) {
        return Ok(Some((*exact, attached)));
    }
    let mut matches = options
        .iter()
        .filter(|(name, _)| name.starts_with(option))
        .map(|(_, option)| *option);
    let Some(found) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(());
    }
    Ok(Some((found, attached)))
}

fn detached_health_logs_value(args: &[OsString], index: usize) -> Result<String, ()> {
    let value = args.get(index).and_then(|value| value.to_str()).ok_or(())?;
    if health_logs_detached_value(value) {
        Ok(value.to_owned())
    } else {
        Err(())
    }
}

fn health_logs_detached_value(value: &str) -> bool {
    !value.starts_with('-')
        || value == "-"
        || value.contains(' ')
        || health_logs_negative_number(value)
}

fn health_logs_negative_number(value: &str) -> bool {
    use unicode_general_category::{GeneralCategory, get_general_category};

    let Some(unsigned) = value.strip_prefix('-') else {
        return false;
    };
    let candidate = unsigned.strip_prefix('.').unwrap_or(unsigned);
    candidate
        .chars()
        .next()
        .is_some_and(|character| get_general_category(character) == GeneralCategory::DecimalNumber)
}

fn parse_journal_path(args: &[OsString]) -> Result<JournalPathOptions, UsageError> {
    let mut journal_override = None;
    let mut create = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--create") {
            if create {
                return Err(UsageError);
            }
            create = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if value == OsStr::new("--create") || value == OsStr::new("--journal") {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(JournalPathOptions {
        journal_override,
        create,
    })
}

fn parse_indexer(args: &[OsString]) -> Result<IndexerCommand, UsageError> {
    match args {
        [verb, rest @ ..] if verb == OsStr::new("search") => {
            parse_indexer_search(rest).map(IndexerCommand::Search)
        }
        [verb, rest @ ..] if verb == OsStr::new("counts") => {
            parse_indexer_counts(rest).map(IndexerCommand::Counts)
        }
        [verb, rest @ ..] if verb == OsStr::new("agents") => {
            parse_indexer_read(rest).map(IndexerCommand::Agents)
        }
        [verb, rest @ ..] if verb == OsStr::new("coverage") => {
            parse_indexer_read(rest).map(IndexerCommand::Coverage)
        }
        [verb, rest @ ..] if verb == OsStr::new("path-lookup") => {
            parse_indexer_path_lookup(rest).map(IndexerCommand::PathLookup)
        }
        [verb, rest @ ..] if verb == OsStr::new("classifications") => {
            parse_indexer_classifications(rest).map(IndexerCommand::Classifications)
        }
        [verb, rest @ ..] if verb == OsStr::new("prune-stream") => {
            parse_indexer_prune_stream(rest).map(IndexerCommand::PruneStream)
        }
        [verb, rest @ ..] if verb == OsStr::new("prune-paths") => {
            parse_indexer_prune_paths(rest).map(IndexerCommand::PrunePaths)
        }
        [verb, rest @ ..] if verb == OsStr::new("edge-fingerprint") => {
            parse_indexer_read(rest).map(IndexerCommand::EdgeFingerprint)
        }
        [verb, rest @ ..] if verb == OsStr::new("drain") => {
            parse_indexer_drain(rest).map(IndexerCommand::Drain)
        }
        _ => parse_indexer_maintenance(args).map(IndexerCommand::Maintenance),
    }
}

fn parse_indexer_maintenance(args: &[OsString]) -> Result<IndexerOptions, UsageError> {
    let mut journal_override = None;
    let mut json = false;
    let mut reset = false;
    let mut rebuild_edges = false;
    let mut rescan = false;
    let mut rescan_full = false;
    let mut rescan_file = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--reset") {
            if reset {
                return Err(UsageError);
            }
            reset = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--rebuild-edges") {
            if rebuild_edges {
                return Err(UsageError);
            }
            rebuild_edges = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--rescan") {
            if rescan {
                return Err(UsageError);
            }
            rescan = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--rescan-full") {
            if rescan_full {
                return Err(UsageError);
            }
            rescan_full = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_maintenance_indexer_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        if arg == OsStr::new("--rescan-file") {
            if rescan_file.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_maintenance_indexer_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            rescan_file = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }

    if rescan_file.is_some() && (rescan || rescan_full) {
        return Err(UsageError);
    }

    Ok(IndexerOptions {
        journal_override,
        json,
        reset,
        rebuild_edges,
        rescan,
        rescan_full,
        rescan_file,
    })
}

fn is_maintenance_indexer_flag(value: &OsStr) -> bool {
    matches!(
        value.to_str(),
        Some(
            "--journal"
                | "--json"
                | "--reset"
                | "--rebuild-edges"
                | "--rescan"
                | "--rescan-full"
                | "--rescan-file",
        )
    )
}

fn parse_indexer_prune_stream(args: &[OsString]) -> Result<IndexerPruneStreamOptions, UsageError> {
    let (values, journal_override, json) = parse_indexer_values(args, 1, Some(1))?;
    Ok(IndexerPruneStreamOptions {
        journal_override,
        json,
        stream: values[0].clone(),
    })
}

fn parse_indexer_prune_paths(args: &[OsString]) -> Result<IndexerPrunePathsOptions, UsageError> {
    let (paths, journal_override, json) = parse_indexer_values(args, 1, None)?;
    Ok(IndexerPrunePathsOptions {
        journal_override,
        json,
        paths,
    })
}

fn parse_indexer_values(
    args: &[OsString],
    minimum: usize,
    maximum: Option<usize>,
) -> Result<(Vec<String>, Option<OsString>, bool), UsageError> {
    let mut values = Vec::new();
    let mut journal_override = None;
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
        } else if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            journal_override = Some(args.get(index + 1).ok_or(UsageError)?.clone());
            index += 2;
        } else {
            let value = arg.to_str().ok_or(UsageError)?;
            if value.starts_with("--") {
                return Err(UsageError);
            }
            values.push(value.to_string());
            index += 1;
        }
    }
    if values.len() < minimum || maximum.is_some_and(|limit| values.len() > limit) {
        return Err(UsageError);
    }
    Ok((values, journal_override, json))
}

fn parse_indexer_search(args: &[OsString]) -> Result<IndexerSearchOptions, UsageError> {
    let parsed = parse_indexer_query(args, true)?;
    Ok(IndexerSearchOptions {
        query: parsed.query,
        limit: parsed.limit,
        offset: parsed.offset,
        counts: parsed.counts,
        order: parsed.order,
    })
}

fn parse_indexer_counts(args: &[OsString]) -> Result<IndexerCountsOptions, UsageError> {
    let parsed = parse_indexer_query(args, false)?;
    Ok(IndexerCountsOptions {
        query: parsed.query,
    })
}

fn parse_indexer_read(args: &[OsString]) -> Result<IndexerReadOptions, UsageError> {
    let mut journal_override = None;
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_query_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(IndexerReadOptions {
        journal_override,
        json,
    })
}

fn parse_indexer_path_lookup(args: &[OsString]) -> Result<IndexerPathLookupOptions, UsageError> {
    let mut journal_override = None;
    let mut json = false;
    let mut apply = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--apply") {
            if apply {
                return Err(UsageError);
            }
            apply = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_query_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(IndexerPathLookupOptions {
        journal_override,
        json,
        apply,
    })
}

fn parse_indexer_classifications(
    args: &[OsString],
) -> Result<IndexerClassificationsOptions, UsageError> {
    let mut journal_override = None;
    let mut json = false;
    let mut apply = false;
    let mut drain = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--apply") {
            if apply {
                return Err(UsageError);
            }
            apply = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--drain") {
            if drain {
                return Err(UsageError);
            }
            drain = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_query_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    if drain && !apply {
        return Err(UsageError);
    }
    Ok(IndexerClassificationsOptions {
        journal_override,
        json,
        apply,
        drain,
    })
}

fn parse_indexer_drain(args: &[OsString]) -> Result<IndexerDrainOptions, UsageError> {
    let mut journal_override = None;
    let mut json = false;
    let mut force = false;
    let mut budget_seconds = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--force") {
            if force {
                return Err(UsageError);
            }
            force = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--budget-seconds") {
            if budget_seconds.is_some() {
                return Err(UsageError);
            }
            let seconds = args
                .get(index + 1)
                .and_then(|value| value.to_str())
                .and_then(|value| value.parse::<u64>().ok())
                .filter(|seconds| *seconds > 0)
                .ok_or(UsageError)?;
            budget_seconds = Some(seconds);
            index += 2;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_query_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        return Err(UsageError);
    }
    Ok(IndexerDrainOptions {
        journal_override,
        json,
        force,
        budget_seconds,
    })
}

struct ParsedIndexerQuery {
    query: IndexerQueryOptions,
    limit: usize,
    offset: usize,
    counts: bool,
    order: String,
}

fn parse_indexer_query(
    args: &[OsString],
    allow_search_options: bool,
) -> Result<ParsedIndexerQuery, UsageError> {
    let mut query = None;
    let mut journal_override = None;
    let mut json = false;
    let mut day = None;
    let mut day_from = None;
    let mut day_to = None;
    let mut facet = None;
    let mut agent = None;
    let mut stream = None;
    let mut time_bucket = None;
    let mut relax = false;
    let mut limit = 10;
    let mut offset = 0;
    let mut counts = false;
    let mut order = "relevance".to_string();
    let mut limit_seen = false;
    let mut offset_seen = false;
    let mut order_seen = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_os_str();
        if arg == OsStr::new("--json") {
            if json {
                return Err(UsageError);
            }
            json = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--relax") {
            if relax {
                return Err(UsageError);
            }
            relax = true;
            index += 1;
            continue;
        }
        if arg == OsStr::new("--journal") {
            if journal_override.is_some() {
                return Err(UsageError);
            }
            let value = args.get(index + 1).ok_or(UsageError)?;
            if is_query_flag(value.as_os_str()) {
                return Err(UsageError);
            }
            journal_override = Some(value.clone());
            index += 2;
            continue;
        }
        let string_slot = match arg.to_str() {
            Some("--day") => Some(&mut day),
            Some("--day-from") => Some(&mut day_from),
            Some("--day-to") => Some(&mut day_to),
            Some("--facet") => Some(&mut facet),
            Some("--agent") => Some(&mut agent),
            Some("--stream") => Some(&mut stream),
            Some("--time-bucket") => Some(&mut time_bucket),
            _ => None,
        };
        if let Some(slot) = string_slot {
            if slot.is_some() {
                return Err(UsageError);
            }
            let value = query_value(args, index)?;
            *slot = Some(value);
            index += 2;
            continue;
        }
        if allow_search_options && arg == OsStr::new("--limit") {
            if limit_seen {
                return Err(UsageError);
            }
            limit = parse_usize_option(args, index)?;
            limit_seen = true;
            index += 2;
            continue;
        }
        if allow_search_options && arg == OsStr::new("--offset") {
            if offset_seen {
                return Err(UsageError);
            }
            offset = parse_usize_option(args, index)?;
            offset_seen = true;
            index += 2;
            continue;
        }
        if allow_search_options && arg == OsStr::new("--counts") {
            if counts {
                return Err(UsageError);
            }
            counts = true;
            index += 1;
            continue;
        }
        if allow_search_options && arg == OsStr::new("--order") {
            if order_seen {
                return Err(UsageError);
            }
            order = query_value(args, index)?;
            order_seen = true;
            index += 2;
            continue;
        }
        if arg.to_str().is_some_and(|value| value.starts_with('-')) || query.is_some() {
            return Err(UsageError);
        }
        query = Some(arg.to_str().ok_or(UsageError)?.to_string());
        index += 1;
    }
    Ok(ParsedIndexerQuery {
        query: IndexerQueryOptions {
            journal_override,
            json,
            query,
            day,
            day_from,
            day_to,
            facet,
            agent,
            stream,
            time_bucket,
            relax,
        },
        limit,
        offset,
        counts,
        order,
    })
}

fn query_value(args: &[OsString], index: usize) -> Result<String, UsageError> {
    let value = args.get(index + 1).ok_or(UsageError)?;
    if is_query_flag(value.as_os_str()) {
        return Err(UsageError);
    }
    value.to_str().map(str::to_string).ok_or(UsageError)
}

fn parse_usize_option(args: &[OsString], index: usize) -> Result<usize, UsageError> {
    query_value(args, index)?.parse().map_err(|_| UsageError)
}

fn is_query_flag(value: &OsStr) -> bool {
    value.to_str().is_some_and(|value| value.starts_with('-'))
}

pub fn version_line(version: &str) -> String {
    format!("solstone-core {version}\n")
}

#[cfg(test)]
mod tests {
    use super::health_text_fixture::{PortArgv, PortResult, ResultCase, ScalarRecipe};
    use super::*;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn mcp_activity_parses_its_filters_and_passes_target_flags_through() {
        // ⚠ The connection-target flags are read by `parse_mcp_target` from the
        // leftovers, so a stricter unknown-flag guard has to let exactly those
        // three past — rejecting them produced an error that listed `--token`
        // as accepted while refusing it.
        for target in [
            vec!["mcp", "activity", "--token", "probe"],
            vec!["mcp", "activity", "--token=probe"],
        ] {
            let Ok(Command::Mcp(McpCommand::Activity(command))) = evaluate_args(&args(&target))
            else {
                panic!("{target:?} parses as an activity command");
            };
            assert_eq!(
                command.target,
                Some(McpTarget::Token {
                    label: "probe".to_owned()
                })
            );
            assert_eq!(command.limit, DEFAULT_ACTIVITY_LIMIT);
        }

        let Ok(Command::Mcp(McpCommand::Activity(command))) = evaluate_args(&args(&[
            "mcp",
            "activity",
            "--tool",
            "search",
            "--outcome",
            "refused",
            "--day-from",
            "20260901",
            "--day-to=20260915",
            "--limit",
            "5",
            "--json",
        ])) else {
            panic!("the full filter set parses");
        };
        assert_eq!(command.tool.as_deref(), Some("search"));
        assert_eq!(command.outcome.as_deref(), Some("refused"));
        assert_eq!(command.day_from.as_deref(), Some("20260901"));
        assert_eq!(command.day_to.as_deref(), Some("20260915"));
        assert_eq!(command.limit, 5);
        assert!(command.json);
        assert_eq!(command.target, None);
    }

    #[test]
    fn mcp_activity_refuses_a_mistyped_flag_a_bad_day_and_an_out_of_range_limit() {
        for bad in [
            vec!["mcp", "activity", "--tools", "search"],
            vec!["mcp", "activity", "--day-from", "2026-09-01"],
            vec!["mcp", "activity", "--day-to", "202609"],
            vec!["mcp", "activity", "--limit", "0"],
            vec!["mcp", "activity", "--limit", "1001"],
            vec!["mcp", "activity", "--limit", "many"],
        ] {
            assert!(
                matches!(evaluate_args(&args(&bad)), Ok(Command::McpUsage(_))),
                "{bad:?} must be refused rather than silently reinterpreted"
            );
        }
    }

    #[test]
    fn mcp_connect_parses_optional_json_and_reports_extra_arguments_accurately() {
        assert_eq!(
            evaluate_args(&args(&["mcp", "connect"])),
            Ok(Command::Mcp(McpCommand::Connect { json: false }))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "connect", "--json"])),
            Ok(Command::Mcp(McpCommand::Connect { json: true }))
        );
        let Ok(Command::McpUsage(err)) =
            evaluate_args(&args(&["mcp", "connect", "--json", "--bogus"]))
        else {
            panic!("extra argument after --json must be rejected");
        };
        let rendered = &err.0;
        assert!(
            rendered.contains("--bogus"),
            "diagnostic should name --bogus, got: {rendered}"
        );
        assert!(
            !rendered.contains("--json"),
            "diagnostic must not misreport valid --json flag, got: {rendered}"
        );
    }

    #[test]
    fn config_help_and_missing_path_usage_name_the_required_path() {
        assert!(CONFIG_HELP.contains("solstone journal config journal PATH"));
        assert!(CONFIG_HELP.contains("journal PATH"));
        assert!(CONFIG_USAGE.contains("solstone journal config journal PATH"));
        assert_eq!(
            evaluate_args(&args(&["config", "journal"])),
            Ok(Command::ConfigUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["config", "journal", "--move"])),
            Ok(Command::ConfigUsage)
        );
    }

    fn scalar_input(recipe: &ScalarRecipe) -> Option<String> {
        match recipe {
            ScalarRecipe::Literal { text } => Some(text.clone()),
            ScalarRecipe::Codepoints { values } => values
                .iter()
                .copied()
                .map(char::from_u32)
                .collect::<Option<String>>(),
            ScalarRecipe::Repeat {
                codepoint,
                count,
                leading,
                separator,
                sign,
                trailing,
            } => {
                let digit = char::from_u32(*codepoint)?;
                let leading = leading
                    .iter()
                    .copied()
                    .map(char::from_u32)
                    .collect::<Option<String>>()?;
                let trailing = trailing
                    .iter()
                    .copied()
                    .map(char::from_u32)
                    .collect::<Option<String>>()?;
                Some(format!(
                    "{leading}{sign}{}{}",
                    std::iter::repeat_n(digit.to_string(), *count as usize)
                        .collect::<Vec<_>>()
                        .join(separator),
                    trailing
                ))
            }
        }
    }

    fn expected_health_count(value: &str) -> solstone_core_operational_logs::ParsedCount {
        match value.parse::<i64>() {
            Ok(value) => solstone_core_operational_logs::ParsedCount::Value(value),
            Err(_) if value.starts_with('-') => {
                solstone_core_operational_logs::ParsedCount::SaturatedNegative
            }
            Err(_) => solstone_core_operational_logs::ParsedCount::SaturatedPositive,
        }
    }

    fn materialize_port_argv(argv: &PortArgv) -> Option<Vec<OsString>> {
        match argv {
            PortArgv::Text { values } => Some(values.iter().map(OsString::from).collect()),
            PortArgv::Codepoints { prefix, values } => {
                let value = values
                    .iter()
                    .copied()
                    .map(char::from_u32)
                    .collect::<Option<String>>()?;
                Some(
                    prefix
                        .iter()
                        .map(OsString::from)
                        .chain(std::iter::once(OsString::from(value)))
                        .collect(),
                )
            }
            PortArgv::Surrogateescape { bytes_hex, prefix } => {
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;

                    let bytes = (0..bytes_hex.len())
                        .step_by(2)
                        .map(|index| u8::from_str_radix(&bytes_hex[index..index + 2], 16).unwrap())
                        .collect();
                    Some(
                        prefix
                            .iter()
                            .map(OsString::from)
                            .chain(std::iter::once(OsString::from_vec(bytes)))
                            .collect(),
                    )
                }
                #[cfg(not(unix))]
                {
                    let _ = (bytes_hex, prefix);
                    None
                }
            }
        }
    }

    enum PortDiagnosticInput<'a> {
        Separate(&'a OsStr),
        Attached(&'a OsStr),
    }

    fn first_complete_port_argument(args: &[OsString]) -> Option<PortDiagnosticInput<'_>> {
        for (index, argument) in args.iter().enumerate() {
            if argument == "--port" {
                return args
                    .get(index + 1)
                    .map(|value| PortDiagnosticInput::Separate(value.as_os_str()));
            }
            if argument
                .to_str()
                .is_some_and(|value| value.starts_with("--port="))
            {
                return Some(PortDiagnosticInput::Attached(argument.as_os_str()));
            }
        }
        None
    }

    #[test]
    fn canonical_integer_fixture_cases_drive_the_shared_parser_and_health_projection() {
        let fixture = health_text_fixture::health_text_fixture();
        for case in &fixture.scalar_cases {
            let input = scalar_input(&case.recipe);
            match (&case.result, input) {
                (ResultCase::Value { value }, Some(input)) => {
                    let parsed =
                        solstone_core_operational_logs::parse_integer_text(&input).unwrap();
                    assert_eq!(parsed.as_str(), value, "{} canonical", case.id);
                    assert_eq!(
                        solstone_core_operational_logs::parse_health_log_count(&input).unwrap(),
                        expected_health_count(value),
                        "{} health projection",
                        case.id
                    );
                    let argv = vec![OsString::from("--port"), OsString::from(input.as_str())];
                    assert_eq!(
                        parse_service_port_argv(&argv).unwrap().canonical_decimal(),
                        value,
                        "{} service projection",
                        case.id
                    );
                }
                (ResultCase::ValueError, Some(input)) => {
                    assert!(
                        solstone_core_operational_logs::parse_integer_text(&input).is_err(),
                        "{}",
                        case.id
                    );
                    assert!(
                        solstone_core_operational_logs::parse_health_log_count(&input).is_err(),
                        "{} health projection",
                        case.id
                    );
                    let argv = vec![OsString::from("--port"), OsString::from(input.as_str())];
                    assert!(
                        parse_service_port_argv(&argv).is_err(),
                        "{} service projection",
                        case.id
                    );
                }
                (ResultCase::ValueError, None) => assert_eq!(case.id, "lone-surrogate"),
                (ResultCase::Value { .. }, None) => panic!("{} must be materializable", case.id),
            }
        }
        for (scalar, _digit, single, mixed) in &fixture.decimal_cases {
            let scalar = char::from_u32(*scalar).unwrap();
            for (input, expected) in [(scalar.to_string(), single), (format!("1{scalar}2"), mixed)]
            {
                let ResultCase::Value { value } = expected else {
                    panic!("decimal fixture result");
                };
                assert_eq!(
                    solstone_core_operational_logs::parse_integer_text(&input)
                        .unwrap()
                        .as_str(),
                    value
                );
                assert_eq!(
                    solstone_core_operational_logs::parse_health_log_count(&input).unwrap(),
                    expected_health_count(value)
                );
            }
        }
        for (scalar, expected) in &fixture.whitespace_cases {
            let scalar = char::from_u32(*scalar).unwrap();
            let input = format!("{scalar}12{scalar}");
            match expected {
                ResultCase::Value { value } => assert_eq!(
                    solstone_core_operational_logs::parse_integer_text(&input)
                        .unwrap()
                        .as_str(),
                    value
                ),
                ResultCase::ValueError => {
                    assert!(solstone_core_operational_logs::parse_integer_text(&input).is_err())
                }
            }
            if let ResultCase::Value { value } = expected {
                assert_eq!(
                    solstone_core_operational_logs::parse_health_log_count(&input).unwrap(),
                    expected_health_count(value)
                );
            } else {
                assert!(solstone_core_operational_logs::parse_health_log_count(&input).is_err());
            }
        }
    }

    #[test]
    fn canonical_integer_preserves_beyond_i128_fixture_values() {
        let fixture = health_text_fixture::health_text_fixture();
        for case in &fixture.scalar_cases {
            if !matches!(
                case.id.as_str(),
                "beyond-i128-positive" | "beyond-i128-negative"
            ) {
                continue;
            }
            let ResultCase::Value { value } = &case.result else {
                panic!("{case:?}");
            };
            let input = scalar_input(&case.recipe).unwrap();
            assert_eq!(
                solstone_core_operational_logs::parse_integer_text(&input)
                    .unwrap()
                    .as_str(),
                value
            );
        }
    }

    #[test]
    fn health_count_projection_preserves_i64_boundaries() {
        use solstone_core_operational_logs::ParsedCount;

        for (input, expected) in [
            (i64::MAX.to_string(), ParsedCount::Value(i64::MAX)),
            (
                "9223372036854775808".to_owned(),
                ParsedCount::SaturatedPositive,
            ),
            (i64::MIN.to_string(), ParsedCount::Value(i64::MIN)),
            (
                "-9223372036854775809".to_owned(),
                ParsedCount::SaturatedNegative,
            ),
        ] {
            assert_eq!(
                solstone_core_operational_logs::parse_health_log_count(&input),
                Ok(expected)
            );
        }
    }

    #[test]
    fn service_port_fixture_rows_fail_at_first_complete_port() {
        let fixture = health_text_fixture::health_text_fixture();
        assert_eq!(fixture.port_cases.len(), 13);
        let mut non_materializable = 0;
        let mut replayed = 0;
        for case in &fixture.port_cases {
            let Some(argv) = materialize_port_argv(&case.argv) else {
                non_materializable += 1;
                continue;
            };
            replayed += 1;
            match &case.result {
                PortResult::Return { value } => assert_eq!(
                    parse_service_port_argv(&argv).unwrap().canonical_decimal(),
                    value.to_string(),
                    "{}",
                    case.id
                ),
                PortResult::Exit { code, .. } => {
                    let error = parse_service_port_argv(&argv).unwrap_err();
                    assert_eq!(*code, 1, "{}", case.id);
                    assert!(error.as_str().starts_with("error: invalid port '"));
                }
            }
        }
        // Windows cannot materialize Unix surrogateescaped bytes; the lone surrogate is provenance only everywhere.
        assert_eq!(non_materializable, if cfg!(unix) { 1 } else { 2 });
        assert_eq!(replayed + non_materializable, fixture.port_cases.len());
    }

    #[test]
    fn service_port_errors_are_derived_from_os_sanitization() {
        let fixture = health_text_fixture::health_text_fixture();
        assert_eq!(fixture.port_cases.len(), 13);
        let mut non_materializable = 0;
        let mut replayed = 0;
        for case in &fixture.port_cases {
            let Some(argv) = materialize_port_argv(&case.argv) else {
                non_materializable += 1;
                continue;
            };
            replayed += 1;
            if !matches!(&case.result, PortResult::Exit { .. }) {
                continue;
            }
            let error = parse_service_port_argv(&argv).unwrap_err();
            let selected = first_complete_port_argument(&argv).unwrap();
            let value = match selected {
                PortDiagnosticInput::Separate(value) | PortDiagnosticInput::Attached(value) => {
                    value
                }
            };
            let expected = format!(
                "error: invalid port '{}'\n",
                solstone_core_system_health::sanitize_os_bytes_for_terminal(
                    value.as_encoded_bytes()
                )
            );
            assert_eq!(render_service_diagnostic(&error), expected, "{}", case.id);
        }
        // Windows cannot materialize Unix surrogateescaped bytes; the lone surrogate is provenance only everywhere.
        assert_eq!(non_materializable, if cfg!(unix) { 1 } else { 2 });
        assert_eq!(replayed + non_materializable, fixture.port_cases.len());
        #[cfg(unix)]
        {
            let argv = vec![
                OsString::from("--port"),
                std::os::unix::ffi::OsStringExt::from_vec(vec![0xff]),
            ];
            assert_eq!(
                render_service_diagnostic(&parse_service_port_argv(&argv).unwrap_err()),
                "error: invalid port '\\xff'\n"
            );
        }
    }

    #[test]
    fn lone_surrogate_fixture_is_non_scalar_provenance_only() {
        assert!(char::from_u32(55296).is_none());
        let fixture = health_text_fixture::health_text_fixture();
        let case = fixture
            .port_cases
            .iter()
            .find(|case| case.id == "lone-surrogate")
            .unwrap();
        assert!(matches!(
            &case.argv,
            PortArgv::Codepoints { values, .. } if values == &[55296]
        ));
        assert!(materialize_port_argv(&case.argv).is_none());
    }

    #[test]
    fn service_args_logs_delegates_to_frozen_service_logs_parser() {
        assert_eq!(
            parse_service_args(&args(&["logs", "ignored", "--follow"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Logs { follow: true })
        );
        assert_eq!(
            parse_service_args(&args(&["logs", "--help"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Logs { follow: false })
        );
    }

    #[test]
    fn service_args_preserves_lifecycle_arm_order_and_streams() {
        assert!(matches!(
            parse_service_args(&args(&["logs", "--help"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Logs { .. })
        ));
        assert_eq!(
            parse_service_args(&args(&["install", "--help"])),
            ServiceParseOutcome::Exit {
                code: 0,
                stdout: Some(SERVICE_USAGE.to_owned()),
                stderr: None,
            }
        );
        assert_eq!(
            parse_service_args(&args(&[])),
            ServiceParseOutcome::Exit {
                code: 1,
                stdout: Some(SERVICE_USAGE.to_owned()),
                stderr: None,
            }
        );
        assert_eq!(
            parse_service_args(&args(&["restart", "ignored", "--if-installed"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Restart { if_installed: true })
        );
        assert_eq!(
            parse_service_args(&args(&["__resume-after-update"])),
            ServiceParseOutcome::Dispatch(ServiceAction::ResumeAfterUpdate)
        );
        assert!(matches!(
            parse_service_args(&args(&["__resume-after-update", "extra"])),
            ServiceParseOutcome::Exit { code: 1, .. }
        ));
        assert_eq!(
            parse_service_args(&args(&["__before-uninstall"])),
            ServiceParseOutcome::Dispatch(ServiceAction::BeforeUninstall)
        );
        assert!(matches!(
            parse_service_args(&args(&["__before-uninstall", "extra"])),
            ServiceParseOutcome::Exit { code: 1, .. }
        ));
        assert!(!SERVICE_USAGE.contains(SERVICE_RESUME_AFTER_UPDATE));
        assert!(!SERVICE_USAGE.contains(SERVICE_BEFORE_UNINSTALL));
        assert_eq!(
            parse_service_args(&args(&["__app-status"])),
            ServiceParseOutcome::Dispatch(ServiceAction::AppStatus)
        );
        assert!(matches!(
            parse_service_args(&args(&["__app-status", "extra"])),
            ServiceParseOutcome::Exit { code: 1, .. }
        ));
        assert_eq!(
            parse_service_args(&args(&["__stop-for-update"])),
            ServiceParseOutcome::Dispatch(ServiceAction::StopForUpdate)
        );
        assert!(matches!(
            parse_service_args(&args(&["__stop-for-update", "extra"])),
            ServiceParseOutcome::Exit { code: 1, .. }
        ));
        assert_eq!(
            parse_service_args(&args(&["__restore-update-intent"])),
            ServiceParseOutcome::Dispatch(ServiceAction::RestoreUpdateIntent)
        );
        assert!(matches!(
            parse_service_args(&args(&["__restore-update-intent", "extra"])),
            ServiceParseOutcome::Exit { code: 1, .. }
        ));
        assert_eq!(
            parse_service_args(&args(&["__sign-in", "on"])),
            ServiceParseOutcome::Dispatch(ServiceAction::SignIn { on: true })
        );
        assert_eq!(
            parse_service_args(&args(&["__sign-in", "off"])),
            ServiceParseOutcome::Dispatch(ServiceAction::SignIn { on: false })
        );
        for refused in [
            &["__sign-in"][..],
            &["__sign-in", "ON"],
            &["__sign-in", "yes"],
            &["__sign-in", "on", "extra"],
            &["__sign-in", "off", "off"],
        ] {
            assert!(
                matches!(
                    parse_service_args(&args(refused)),
                    ServiceParseOutcome::Exit { code: 1, .. }
                ),
                "accepted {refused:?}"
            );
        }
        assert_eq!(
            parse_service_args(&args(&["__switch", r"C:\Users\o\journal-2"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Switch {
                journal: r"C:\Users\o\journal-2".to_owned(),
            })
        );
        for refused in [
            &["__switch"][..],
            &["__switch", ""],
            &["__switch", r"C:\a", r"C:\b"],
        ] {
            assert!(
                matches!(
                    parse_service_args(&args(refused)),
                    ServiceParseOutcome::Exit { code: 1, .. }
                ),
                "accepted {refused:?}"
            );
        }
        assert!(!SERVICE_USAGE.contains(SERVICE_APP_STATUS));
        assert!(!SERVICE_USAGE.contains(SERVICE_STOP_FOR_UPDATE));
        assert!(!SERVICE_USAGE.contains(SERVICE_RESTORE_UPDATE_INTENT));
        assert!(!SERVICE_USAGE.contains(SERVICE_SIGN_IN));
        assert!(!SERVICE_USAGE.contains(SERVICE_SWITCH));
        let ServiceParseOutcome::Exit {
            code,
            stdout,
            stderr: Some(stderr),
        } = parse_service_args(&args(&["unknown"]))
        else {
            panic!("unknown outcome");
        };
        assert_eq!(code, 1);
        assert_eq!(stdout, None);
        assert_eq!(
            stderr.as_str(),
            "unknown subcommand: unknown; available: install, uninstall, start, stop, restart, status, logs"
        );
    }

    #[test]
    fn service_args_parses_all_closed_actions() {
        for (argv, expected) in [
            (
                args(&["install", "--port", "7"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Install {
                    port: Some(solstone_core_operational_logs::parse_service_port("7").unwrap()),
                    installation_guard: None,
                    initial_start_at_sign_in: None,
                }),
            ),
            (
                args(&["uninstall", "ignored"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Uninstall),
            ),
            (
                args(&["start", "ignored"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Start),
            ),
            (
                args(&["stop", "ignored"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Stop),
            ),
            (
                args(&["restart"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Restart {
                    if_installed: false,
                }),
            ),
            (
                args(&["status", "ignored"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Status),
            ),
            (
                args(&["logs"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Logs { follow: false }),
            ),
            (
                args(&["up", "ignored"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Up),
            ),
            (
                args(&["down", "ignored"]),
                ServiceParseOutcome::Dispatch(ServiceAction::Down),
            ),
        ] {
            assert_eq!(parse_service_args(&argv), expected);
        }
    }

    #[test]
    fn service_install_refuses_a_bare_port_instead_of_ignoring_it() {
        // `journal service install 6123` took the port positionally, fell
        // through to the 5015 default, re-registered an established journal
        // there and exited 0. Refusing names the argument and the spelling.
        let ServiceParseOutcome::Exit {
            code: 1,
            stdout: None,
            stderr: Some(stderr),
        } = parse_service_args(&args(&["install", "6123"]))
        else {
            panic!("a bare port must not dispatch");
        };
        assert_eq!(
            stderr.as_str(),
            "error: unexpected argument '6123'; pass the port as --port 6123"
        );
    }

    #[test]
    fn service_install_offers_the_port_remedy_only_when_the_argument_is_a_port() {
        // One imperative in three fillings. Every case here is a value whose
        // remedy would otherwise lead somewhere that fails again:
        //   0      -- a u16, refused by WindowsServiceAction::arguments
        //   99999  -- accepted by the port grammar, refused at registration
        //   +5015  -- the grammar strips the sign, so it IS a real port
        //   +99999 -- the grammar strips the sign and it is still out of range
        //   007    -- a real port; the echo must be the owner's text, not ours
        for (argv, expected) in [
            (
                args(&["install", "--nonsense"]),
                "error: unexpected argument '--nonsense'; pass the port as --port PORT",
            ),
            (
                args(&["install", "99999"]),
                "error: unexpected argument '99999'; pass a port between 1 and 65535 as --port PORT",
            ),
            (
                args(&["install", "65536"]),
                "error: unexpected argument '65536'; pass a port between 1 and 65535 as --port PORT",
            ),
            (
                args(&["install", "0"]),
                "error: unexpected argument '0'; pass a port between 1 and 65535 as --port PORT",
            ),
            (
                args(&["install", "+99999"]),
                "error: unexpected argument '+99999'; pass a port between 1 and 65535 as --port PORT",
            ),
            (
                args(&["install", "-5"]),
                "error: unexpected argument '-5'; pass a port between 1 and 65535 as --port PORT",
            ),
            (
                args(&["install", "5015"]),
                "error: unexpected argument '5015'; pass the port as --port 5015",
            ),
            (
                args(&["install", "65535"]),
                "error: unexpected argument '65535'; pass the port as --port 65535",
            ),
            (
                args(&["install", "007"]),
                "error: unexpected argument '007'; pass the port as --port 007",
            ),
            (
                args(&["install", "+5015"]),
                "error: unexpected argument '+5015'; pass the port as --port +5015",
            ),
            (
                args(&["install", "12x"]),
                "error: unexpected argument '12x'; pass the port as --port PORT",
            ),
        ] {
            let ServiceParseOutcome::Exit {
                code: 1,
                stderr: Some(stderr),
                ..
            } = parse_service_args(&argv)
            else {
                panic!("must not dispatch");
            };
            assert_eq!(stderr.as_str(), expected);
        }
    }

    #[test]
    fn service_install_without_a_port_asks_for_no_particular_port() {
        // The platform then keeps whatever the registration already carries.
        assert_eq!(
            parse_service_args(&args(&["install"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: None,
                installation_guard: None,
                initial_start_at_sign_in: None,
            })
        );
        assert_eq!(
            parse_service_args(&args(&["install", "--port=6123"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: Some(solstone_core_operational_logs::parse_service_port("6123").unwrap()),
                installation_guard: None,
                initial_start_at_sign_in: None,
            })
        );
    }

    #[test]
    fn service_install_refuses_an_unknown_flag_rather_than_skipping_it() {
        for argv in [
            args(&["install", "--nonsense"]),
            args(&["install", "--port", "6123", "--nonsense", "x"]),
        ] {
            let ServiceParseOutcome::Exit {
                code: 1,
                stderr: Some(stderr),
                ..
            } = parse_service_args(&argv)
            else {
                panic!("an unknown flag must not dispatch");
            };
            assert_eq!(
                stderr.as_str(),
                "error: unexpected argument '--nonsense'; pass the port as --port PORT",
                "an unknown flag must not be handed a port remedy naming itself"
            );
        }
    }

    #[test]
    fn service_install_identity_arguments_are_all_or_nothing() {
        let all = args(&[
            "install",
            "--installation-namespace",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "--installation-id",
            "0123456789abcdef0123456789abcdef",
            "--installation-generation",
            "1",
            "--installation-journal-token",
            "2f6a6f75726e616c",
        ]);
        assert!(matches!(
            parse_service_args(&all),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: None,
                installation_guard: Some(_),
                initial_start_at_sign_in: None,
            })
        ));

        let partial = args(&[
            "install",
            "--installation-id",
            "0123456789abcdef0123456789abcdef",
        ]);
        let ServiceParseOutcome::Exit {
            code: 1,
            stderr: Some(stderr),
            ..
        } = parse_service_args(&partial)
        else {
            panic!("partial guard should fail");
        };
        assert_eq!(
            stderr.as_str(),
            "Error: installation identity arguments must be supplied together"
        );
    }

    #[test]
    fn service_install_initial_start_at_sign_in_parsing_and_rejections() {
        use solstone_core_setup::args::InitialStartAtSignIn;

        assert_eq!(
            parse_service_args(&args(&["install"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: None,
                installation_guard: None,
                initial_start_at_sign_in: None,
            })
        );
        assert_eq!(
            parse_service_args(&args(&["install", "--initial-start-at-sign-in", "on"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: None,
                installation_guard: None,
                initial_start_at_sign_in: Some(InitialStartAtSignIn::On),
            })
        );
        assert_eq!(
            parse_service_args(&args(&["install", "--initial-start-at-sign-in=off"])),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: None,
                installation_guard: None,
                initial_start_at_sign_in: Some(InitialStartAtSignIn::Off),
            })
        );

        let full_all = args(&[
            "install",
            "--port",
            "6123",
            "--initial-start-at-sign-in",
            "on",
            "--installation-namespace",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "--installation-id",
            "0123456789abcdef0123456789abcdef",
            "--installation-generation",
            "1",
            "--installation-journal-token",
            "2f6a6f75726e616c",
        ]);
        assert_eq!(
            parse_service_args(&full_all),
            ServiceParseOutcome::Dispatch(ServiceAction::Install {
                port: Some(solstone_core_operational_logs::parse_service_port("6123").unwrap()),
                installation_guard: Some(ServiceInstallationGuardArguments {
                    namespace: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                        .to_owned(),
                    id: "0123456789abcdef0123456789abcdef".to_owned(),
                    generation: "1".to_owned(),
                    journal_token: "2f6a6f75726e616c".to_owned(),
                }),
                initial_start_at_sign_in: Some(InitialStartAtSignIn::On),
            })
        );

        for invalid in [
            args(&["install", "--initial-start-at-sign-in"]),
            args(&["install", "--initial-start-at-sign-in", "ON"]),
            args(&["install", "--initial-start-at-sign-in", "true"]),
            args(&["install", "--initial-start-at-sign-in", "yes"]),
            args(&["install", "--initial-start-at-sign-in", "0"]),
            args(&["install", "--initial-start-at-sign-in", "1"]),
            args(&["install", "--initial-start-at-sign-in="]),
            args(&[
                "install",
                "--initial-start-at-sign-in",
                "on",
                "--initial-start-at-sign-in",
                "off",
            ]),
            args(&[
                "install",
                "--initial-start-at-sign-in=on",
                "--initial-start-at-sign-in=on",
            ]),
        ] {
            assert!(
                matches!(
                    parse_service_args(&invalid),
                    ServiceParseOutcome::Exit { code: 1, .. }
                ),
                "expected exit 1 for {invalid:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn service_port_invalid_os_bytes_are_reversible() {
        use std::os::unix::ffi::OsStringExt;

        let argv = vec![OsString::from("--port"), OsString::from_vec(vec![0xff])];
        assert_eq!(
            render_service_diagnostic(&parse_service_port_argv(&argv).unwrap_err()),
            "error: invalid port '\\xff'\n"
        );
    }

    fn indexer(command: IndexerCommand) -> Command {
        Command::Indexer(Box::new(command))
    }

    #[test]
    fn accepts_version_flag() {
        assert_eq!(evaluate_args(&args(&["--version"])), Ok(Command::Version));
    }

    #[test]
    fn accepts_assets_command_without_arguments() {
        assert_eq!(evaluate_args(&args(&["assets"])), Ok(Command::Assets));
        assert_eq!(
            evaluate_args(&args(&["assets", "unexpected"])),
            Err(UsageError)
        );
    }

    #[test]
    fn rejects_empty_args() {
        assert_eq!(evaluate_args(&args(&[])), Err(UsageError));
    }

    #[test]
    fn parses_required_path_only_navigate_arguments() {
        for (values, expected_path) in [
            (&["navigate", "/home"][..], "/home"),
            (&["navigate", "--", "/home"][..], "/home"),
            (&["navigate", "--", "-weird"][..], "-weird"),
            (&["navigate", "--", "-fwork"][..], "-fwork"),
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Navigate {
                    path: expected_path.to_owned(),
                }),
                "{values:?}"
            );
        }
    }

    #[test]
    fn navigate_help_is_a_carrier_before_parsing() {
        for values in [
            &["navigate", "--help"][..],
            &["navigate", "-h"][..],
            &["navigate", "/home", "--help"][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Ok(Command::NavigateHelp));
        }
    }

    #[test]
    fn navigate_malformed_arguments_are_usage_carriers() {
        for values in [
            &["navigate"][..],
            &["navigate", "--"][..],
            &["navigate", "--nonsense"][..],
            &["navigate", "-x"][..],
            &["navigate", "-weird"][..],
            &["navigate", "/a", "/b"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::NavigateUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn navigate_facet_options_are_rejected_with_workspace_local_guidance() {
        for (values, option) in [
            (&["navigate", "--facet", "work"][..], "--facet"),
            (&["navigate", "/app/work", "--facet=work"][..], "--facet"),
            (&["navigate", "-f", "work"][..], "-f"),
            (&["navigate", "/app/work", "-fwork"][..], "-f"),
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::NavigateFacetRetired(option)),
                "{values:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn navigate_non_utf8_arguments_are_usage_carriers() {
        use std::os::unix::ffi::OsStringExt;

        assert_eq!(
            evaluate_args(&[OsString::from("navigate"), OsString::from_vec(vec![0xff]),]),
            Ok(Command::NavigateUsage)
        );
    }

    #[test]
    fn rejects_unknown_args() {
        assert_eq!(evaluate_args(&args(&["--unknown"])), Err(UsageError));
    }

    #[test]
    fn transcribe_intercepts_help_and_discards_logging_flags() {
        assert_eq!(
            evaluate_args(&args(&[
                "transcribe",
                "--all",
                "-v",
                "--debug",
                "--backend",
                "parakeet",
            ])),
            Ok(Command::Transcribe(TranscribeOptions {
                arguments: vec![
                    "--all".to_owned(),
                    "--backend".to_owned(),
                    "parakeet".to_owned(),
                ],
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["transcribe", "--nonsense", "-h"])),
            Ok(Command::TranscribeHelp)
        );
        assert_eq!(
            evaluate_args(&args(&[
                "transcribe",
                "--backend",
                "--debug",
                "parakeet",
                "--all",
            ])),
            Ok(Command::Transcribe(TranscribeOptions {
                arguments: vec![
                    "--backend".to_owned(),
                    "--debug".to_owned(),
                    "parakeet".to_owned(),
                    "--all".to_owned(),
                ],
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["transcribe", "--backend", "-h", "--all"])),
            Ok(Command::Transcribe(TranscribeOptions {
                arguments: vec!["--backend".to_owned(), "-h".to_owned(), "--all".to_owned()],
            }))
        );
    }

    #[test]
    fn rejects_extra_args() {
        assert_eq!(
            evaluate_args(&args(&["--version", "extra"])),
            Err(UsageError)
        );
    }

    #[test]
    fn parses_convey_options_and_rejects_invalid_ports() {
        assert_eq!(
            evaluate_args(&args(&[
                "convey",
                "--port",
                "5015",
                "--journal",
                "/tmp/journal",
            ])),
            Ok(Command::Convey(ConveyOptions {
                port: 5015,
                journal_override: Some("/tmp/journal".into()),
                read_only: false,
                prepare_read_only: false,
                bind: None,
                clock: None,
                allow_hosts: Vec::new(),
            }))
        );
        for values in [
            &["convey"][..],
            &["convey", "--port"][..],
            &["convey", "--port", "not-a-port"][..],
            &["convey", "--port", "65536"][..],
            &["convey", "--journal", "/tmp/journal", "--port", "--journal"][..],
        ] {
            assert!(
                matches!(evaluate_args(&args(values)), Ok(Command::ConveyUsage(_))),
                "{values:?}"
            );
        }
        assert_eq!(
            evaluate_args(&args(&["convey", "--port", "5015", "--port", "5016"])),
            Ok(Command::Convey(ConveyOptions {
                port: 5016,
                journal_override: None,
                read_only: false,
                prepare_read_only: false,
                bind: None,
                clock: None,
                allow_hosts: Vec::new(),
            }))
        );
    }

    #[test]
    fn parses_convey_read_only_and_prepare_options() {
        assert_eq!(
            evaluate_args(&args(&[
                "convey",
                "--read-only",
                "--port",
                "18442",
                "--bind",
                "0.0.0.0",
                "--clock",
                "2026-06-15T12:00:00Z",
                "--allow-host",
                "Demo.Solstone.App",
                "--allow-host=[2001:DB8::1]",
                "--journal",
                "/tmp/william",
            ])),
            Ok(Command::Convey(ConveyOptions {
                port: 18442,
                journal_override: Some("/tmp/william".into()),
                read_only: true,
                prepare_read_only: false,
                bind: Some("0.0.0.0".parse().unwrap()),
                clock: Some("2026-06-15T12:00:00Z".to_owned()),
                allow_hosts: vec!["demo.solstone.app".to_owned(), "[2001:db8::1]".to_owned(),],
            }))
        );

        assert_eq!(
            evaluate_args(&args(&[
                "convey",
                "--read-only",
                "--port=18443",
                "--bind=::1",
                "--clock=2026-06-15T12:00:00Z",
            ])),
            Ok(Command::Convey(ConveyOptions {
                port: 18443,
                journal_override: None,
                read_only: true,
                prepare_read_only: false,
                bind: Some("::1".parse().unwrap()),
                clock: Some("2026-06-15T12:00:00Z".to_owned()),
                allow_hosts: Vec::new(),
            }))
        );

        assert_eq!(
            evaluate_args(&args(&[
                "convey",
                "--prepare-read-only",
                "--journal",
                "/tmp/william",
            ])),
            Ok(Command::Convey(ConveyOptions {
                port: 0,
                journal_override: Some("/tmp/william".into()),
                read_only: false,
                prepare_read_only: true,
                bind: None,
                clock: None,
                allow_hosts: Vec::new(),
            }))
        );

        for invalid in [
            &["convey", "--read-only"][..],
            &[
                "convey",
                "--read-only",
                "--prepare-read-only",
                "--port",
                "8080",
            ][..],
            &["convey", "--prepare-read-only", "--port", "8080"][..],
            &["convey", "--port", "8080", "--bind", "0.0.0.0"][..],
            &[
                "convey",
                "--port",
                "8080",
                "--clock",
                "2026-06-15T12:00:00Z",
            ][..],
            &[
                "convey",
                "--port",
                "8080",
                "--allow-host",
                "demo.solstone.app",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--bind",
                "not-an-ip",
            ][..],
            &["convey", "--read-only", "--port", "8080", "--bind="][..],
            &["convey", "--read-only", "--port", "8080", "--clock", ""][..],
            &["convey", "--read-only", "--port", "8080", "--clock="][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "example.com:8080",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "[::1]:8080",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "2001:db8::1",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "[not-ipv6]",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "foo[bar",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "a/b",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "user@host",
            ][..],
            &[
                "convey",
                "--read-only",
                "--port",
                "8080",
                "--allow-host",
                "a b",
            ][..],
        ] {
            assert!(
                matches!(evaluate_args(&args(invalid)), Ok(Command::ConveyUsage(_))),
                "expected usage error for {invalid:?}"
            );
        }
    }

    #[test]
    fn accepts_local_probe_nvidia() {
        assert_eq!(
            evaluate_args(&args(&["local", "probe-nvidia"])),
            Ok(Command::Local(LocalCommand::ProbeNvidia))
        );
    }

    #[test]
    fn accepts_local_plan_connect_and_generate() {
        assert_eq!(
            evaluate_args(&args(&["local", "plan"])),
            Ok(Command::Local(LocalCommand::Plan))
        );
        assert_eq!(
            evaluate_args(&args(&["local", "connect"])),
            Ok(Command::Local(LocalCommand::Connect))
        );
        assert_eq!(
            evaluate_args(&args(&["local", "generate"])),
            Ok(Command::Local(LocalCommand::Generate))
        );
    }

    #[test]
    fn accepts_local_install_parakeet_verbs() {
        for (args_values, expected) in [
            (
                &["local", "install", "pins", "parakeet"][..],
                InstallCommand::PinsParakeet,
            ),
            (
                &["local", "install", "paths", "parakeet"][..],
                InstallCommand::PathsParakeet,
            ),
            (
                &["local", "install", "fingerprint", "parakeet"][..],
                InstallCommand::FingerprintParakeet,
            ),
            (
                &["local", "install", "inspect", "parakeet"][..],
                InstallCommand::InspectParakeet,
            ),
            (
                &["local", "install", "run", "parakeet"][..],
                InstallCommand::RunParakeet,
            ),
        ] {
            assert_eq!(
                evaluate_args(&args(args_values)),
                Ok(Command::Local(LocalCommand::Install(expected))),
                "{args_values:?}"
            );
        }
    }

    #[test]
    fn rejects_retired_mlx_install_verbs() {
        for values in [
            &["local", "install", "fingerprint", "mlx"][..],
            &["local", "install", "inspect", "mlx"][..],
            &["local", "install", "run", "mlx"][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError));
        }
    }

    #[test]
    fn classifies_generate_arguments_without_usage_errors() {
        for (values, expected) in [
            (&["generate", "--contract"][..], GenerateCommand::Contract),
            (&["generate", "--one-shot"][..], GenerateCommand::OneShot),
            (
                &["generate", "--session", "--max-in-flight", "3"][..],
                GenerateCommand::Session(GenerateSessionOptions {
                    arguments: vec!["--max-in-flight".into(), "3".into()],
                }),
            ),
            (
                &["generate", "--session"][..],
                GenerateCommand::Session(GenerateSessionOptions { arguments: vec![] }),
            ),
            (
                &["generate", "--session", "--max-in-flight"][..],
                GenerateCommand::Session(GenerateSessionOptions {
                    arguments: vec!["--max-in-flight".into()],
                }),
            ),
            (&["generate"][..], GenerateCommand::Malformed),
            (&["generate", "--bogus"][..], GenerateCommand::Malformed),
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Generate(expected)),
                "{values:?}"
            );
        }
    }

    #[test]
    fn rejects_unimplemented_or_extra_local_args() {
        for values in [&["local"][..], &["local", "probe-nvidia", "extra"][..]] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError), "{values:?}");
        }
    }

    #[test]
    fn accepts_journal_path() {
        assert_eq!(
            evaluate_args(&args(&["journal-path"])),
            Ok(Command::JournalPath(JournalPathOptions {
                journal_override: None,
                create: false,
            }))
        );
    }

    #[test]
    fn accepts_indexer_without_operation_flags() {
        assert_eq!(
            evaluate_args(&args(&["indexer"])),
            Ok(indexer(IndexerCommand::Maintenance(IndexerOptions {
                journal_override: None,
                json: false,
                reset: false,
                rebuild_edges: false,
                rescan: false,
                rescan_full: false,
                rescan_file: None,
            })))
        );
    }

    #[test]
    fn accepts_indexer_search_with_filters_and_options() {
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "search",
                "needle",
                "--journal",
                "/tmp/journal",
                "--json",
                "--limit",
                "12",
                "--offset",
                "3",
                "--day-from",
                "20260101",
                "--agent",
                "flow",
                "--relax",
                "--counts",
                "--order",
                "recency",
            ])),
            Ok(indexer(IndexerCommand::Search(IndexerSearchOptions {
                query: IndexerQueryOptions {
                    journal_override: Some(OsString::from("/tmp/journal")),
                    json: true,
                    query: Some("needle".to_string()),
                    day: None,
                    day_from: Some("20260101".to_string()),
                    day_to: None,
                    facet: None,
                    agent: Some("flow".to_string()),
                    stream: None,
                    time_bucket: None,
                    relax: true,
                },
                limit: 12,
                offset: 3,
                counts: true,
                order: "recency".to_string(),
            })))
        );
    }

    #[test]
    fn accepts_indexer_counts_and_read_verbs() {
        assert_eq!(
            evaluate_args(&args(&["indexer", "counts", "--facet", "work"])),
            Ok(indexer(IndexerCommand::Counts(IndexerCountsOptions {
                query: IndexerQueryOptions {
                    journal_override: None,
                    json: false,
                    query: None,
                    day: None,
                    day_from: None,
                    day_to: None,
                    facet: Some("work".to_string()),
                    agent: None,
                    stream: None,
                    time_bucket: None,
                    relax: false,
                },
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "agents", "--json"])),
            Ok(indexer(IndexerCommand::Agents(IndexerReadOptions {
                journal_override: None,
                json: true,
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "coverage"])),
            Ok(indexer(IndexerCommand::Coverage(IndexerReadOptions {
                journal_override: None,
                json: false,
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "path-lookup"])),
            Ok(indexer(IndexerCommand::PathLookup(
                IndexerPathLookupOptions {
                    journal_override: None,
                    json: false,
                    apply: false,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "path-lookup",
                "--apply",
                "--json",
                "--journal",
                "/tmp/j"
            ])),
            Ok(indexer(IndexerCommand::PathLookup(
                IndexerPathLookupOptions {
                    journal_override: Some(OsString::from("/tmp/j")),
                    json: true,
                    apply: true,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "classifications",
                "--apply",
                "--drain",
                "--json",
                "--journal",
                "/tmp/j"
            ])),
            Ok(indexer(IndexerCommand::Classifications(
                IndexerClassificationsOptions {
                    journal_override: Some(OsString::from("/tmp/j")),
                    json: true,
                    apply: true,
                    drain: true,
                }
            )))
        );
    }

    #[test]
    fn indexer_drain_cli_parser_contracts() {
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "drain",
                "--force",
                "--budget-seconds",
                "600"
            ])),
            Ok(indexer(IndexerCommand::Drain(IndexerDrainOptions {
                journal_override: None,
                json: false,
                force: true,
                budget_seconds: Some(600),
            })))
        );
        assert!(evaluate_args(&args(&["indexer", "drain", "--budget-seconds", "0"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "drain", "--budget-seconds"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "drain", "--force", "--force"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "drain", "--rescan"])).is_err());
    }

    #[test]
    fn indexer_classifications_cli_parser_contracts() {
        assert_eq!(
            evaluate_args(&args(&["indexer", "classifications", "--drain"])),
            Err(UsageError)
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "classifications", "--apply", "--apply"])),
            Err(UsageError)
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "classifications", "--rescan"])),
            Err(UsageError)
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "classifications", "--json"])),
            Ok(indexer(IndexerCommand::Classifications(
                IndexerClassificationsOptions {
                    journal_override: None,
                    json: true,
                    apply: false,
                    drain: false,
                }
            )))
        );
        assert!(evaluate_args(&args(&["indexer", "path-lookup", "--apply", "--apply"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "path-lookup", "--json", "--json"])).is_err());
        assert!(
            evaluate_args(&args(&[
                "indexer",
                "path-lookup",
                "--journal",
                "/tmp/a",
                "--journal",
                "/tmp/b"
            ]))
            .is_err()
        );
        assert!(evaluate_args(&args(&["indexer", "path-lookup", "--unknown"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "path-lookup", "extra-pos"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "path-lookup", "--journal"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "path-lookup", "--journal", "--apply"])).is_err());
        assert!(evaluate_args(&args(&["indexer", "--apply"])).is_err());
    }

    #[test]
    fn accepts_journal_config_read_and_commit() {
        assert_eq!(
            evaluate_args(&args(&[
                "journal-config",
                "read",
                "--journal",
                "/tmp/journal"
            ])),
            Ok(Command::JournalConfig(JournalConfigCommand::Read(
                JournalConfigReadOptions {
                    journal_override: Some(OsString::from("/tmp/journal")),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "journal-config",
                "commit",
                "--lock-timeout-ms",
                "25",
                "--expect",
                "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "--journal",
                "/tmp/journal",
            ])),
            Ok(Command::JournalConfig(JournalConfigCommand::Commit(
                JournalConfigCommitOptions {
                    journal_override: Some(OsString::from("/tmp/journal")),
                    lock_timeout_ms: Some(25),
                    expect: JournalConfigExpectArg::Sha256(
                        "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                            .to_owned()
                    ),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["journal-config", "commit", "--expect", "absent"])),
            Ok(Command::JournalConfig(JournalConfigCommand::Commit(
                JournalConfigCommitOptions {
                    journal_override: None,
                    lock_timeout_ms: None,
                    expect: JournalConfigExpectArg::Absent,
                }
            )))
        );
    }

    #[test]
    fn accepts_brain_verbs() {
        let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        assert_eq!(
            evaluate_args(&args(&[
                "brain",
                "refresh",
                "--session",
                "--journal",
                "/tmp/journal",
                "--run-id",
                "run-1",
                "--expect-fingerprint",
                hash,
                "--bundled-runtime-fingerprint",
                hash,
            ])),
            Ok(Command::Brain(BrainCommand::RefreshSession(
                BrainRefreshSessionOptions {
                    journal_override: Some(OsString::from("/tmp/journal")),
                    run_id: Some("run-1".to_owned()),
                    expect: Some(BrainRefreshExpectArg::Sha256(hash.to_owned())),
                    bundled_runtime_fingerprint_sha256: Some(hash.to_owned()),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(
                &["brain", "refresh", "--expect-absent", "--session",]
            )),
            Ok(Command::Brain(BrainCommand::RefreshSession(
                BrainRefreshSessionOptions {
                    journal_override: None,
                    run_id: None,
                    expect: Some(BrainRefreshExpectArg::Absent),
                    bundled_runtime_fingerprint_sha256: None,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "brain",
                "prerequisite-renewal",
                "--session",
                "--run-id",
                "renew-1",
                "--expect-fingerprint",
                hash,
                "--bundled-runtime-fingerprint",
                hash,
            ])),
            Ok(Command::Brain(BrainCommand::PrerequisiteRenewalSession(
                BrainPrerequisiteRenewalSessionOptions {
                    journal_override: None,
                    run_id: Some("renew-1".to_owned()),
                    expected_fingerprint_sha256: Some(hash.to_owned()),
                    bundled_runtime_fingerprint_sha256: Some(hash.to_owned()),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "brain",
                "record-runtime-failure",
                "--journal",
                "/tmp/journal",
            ])),
            Ok(Command::Brain(BrainCommand::RecordRuntimeFailure(
                BrainRuntimeFailureOptions {
                    journal_override: Some(OsString::from("/tmp/journal")),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "brain",
                "inspect",
                "--journal",
                "/tmp/journal",
                "--bundled-runtime-fingerprint",
                hash,
            ])),
            Ok(Command::Brain(BrainCommand::Inspect(BrainInspectOptions {
                journal_override: Some(OsString::from("/tmp/journal")),
                bundled_runtime_fingerprint_sha256: Some(hash.to_owned()),
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["brain", "inspect"])),
            Ok(Command::Brain(BrainCommand::Inspect(BrainInspectOptions {
                journal_override: None,
                bundled_runtime_fingerprint_sha256: None,
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["brain", "fingerprint"])),
            Ok(Command::Brain(BrainCommand::Fingerprint))
        );
        let owner = |tail: &[&str]| {
            let mut values = vec![
                OsString::from(JOURNAL_BRAIN_OWNER_SENTINEL),
                OsString::from("brain"),
            ];
            values.extend(tail.iter().map(OsString::from));
            evaluate_args(&values)
        };
        assert_eq!(
            owner(&["status", "--json"]),
            Ok(Command::JournalBrainOwner(
                JournalBrainOwnerCommand::Status { json: true }
            ))
        );
        assert_eq!(
            owner(&[
                "-v",
                "refresh",
                "--json",
                "--expected-fingerprint",
                hash,
                "--expected-fingerprint",
                "not-a-sha",
                "--expected-active-fingerprint",
                "--expect-active-fingerprint-absent"
            ]),
            Ok(Command::JournalBrainOwner(
                JournalBrainOwnerCommand::Refresh(JournalBrainRefreshOptions {
                    json: true,
                    expected_fingerprint: Some("not-a-sha".to_owned()),
                    expected_active_fingerprint: true,
                    expect_active_fingerprint_absent: true
                })
            ))
        );
        assert_eq!(
            owner(&[
                "renew-prerequisites",
                "--json",
                "--expected-fingerprint",
                hash
            ]),
            Ok(Command::JournalBrainOwner(
                JournalBrainOwnerCommand::RenewPrerequisites {
                    json: true,
                    expected_fingerprint: Some(hash.to_owned())
                }
            ))
        );
    }

    #[test]
    fn rejects_invalid_brain_args() {
        let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        assert_eq!(evaluate_args(&args(&["brain", "status"])), Err(UsageError));
        let owner_internal = vec![
            OsString::from(JOURNAL_BRAIN_OWNER_SENTINEL),
            OsString::from("brain"),
            OsString::from("inspect"),
        ];
        assert_eq!(
            evaluate_args(&owner_internal),
            Ok(Command::JournalBrainOwner(JournalBrainOwnerCommand::Usage))
        );
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let mut owner_non_utf8_name = vec![
                OsString::from(JOURNAL_BRAIN_OWNER_SENTINEL),
                OsString::from("brain"),
                OsString::from("status"),
            ];
            owner_non_utf8_name.push(OsString::from_vec(vec![b'-', b'-', 0xff]));
            assert_eq!(
                evaluate_args(&owner_non_utf8_name),
                Ok(Command::JournalBrainOwner(JournalBrainOwnerCommand::Usage))
            );
            let owner_non_utf8_value = vec![
                OsString::from(JOURNAL_BRAIN_OWNER_SENTINEL),
                OsString::from("brain"),
                OsString::from("refresh"),
                OsString::from("--expected-fingerprint"),
                OsString::from_vec(vec![0xff]),
            ];
            assert!(matches!(
                evaluate_args(&owner_non_utf8_value),
                Ok(Command::JournalBrainOwner(
                    JournalBrainOwnerCommand::Refresh(JournalBrainRefreshOptions {
                        expected_fingerprint: Some(_),
                        ..
                    })
                ))
            ));
        }
        for values in [
            &["brain"][..],
            &["brain", "unknown"][..],
            &["brain", "refresh"][..],
            &["brain", "prerequisite-renewal"][..],
            &[
                "brain",
                "refresh",
                "--session",
                "--expect-fingerprint",
                hash,
                "--expect-absent",
            ][..],
            &["brain", "refresh", "--session", "--session"][..],
            &["brain", "refresh", "--session", "--run-id"][..],
            &[
                "brain",
                "refresh",
                "--session",
                "--journal",
                "--run-id",
                "id",
            ][..],
            &[
                "brain",
                "refresh",
                "--session",
                "--bundled-runtime-fingerprint",
                "bad",
            ][..],
            &[
                "brain",
                "prerequisite-renewal",
                "--session",
                "--expect-absent",
            ][..],
            &[
                "brain",
                "prerequisite-renewal",
                "--session",
                "--expect-fingerprint",
                "bad",
            ][..],
            &[
                "brain",
                "prerequisite-renewal",
                "--session",
                "--expect-fingerprint",
                hash,
                "--expect-fingerprint",
                hash,
            ][..],
            &["brain", "record-runtime-failure", "--journal"][..],
            &["brain", "inspect", "--unknown"][..],
            &["brain", "fingerprint", "--journal", "/tmp/journal"][..],
            &["brain", "inspect", "--journal"][..],
            &["brain", "inspect", "--bundled-runtime-fingerprint", "bad"][..],
            &["brain", "inspect", "--journal", "/a", "--journal", "/b"][..],
            &[
                "brain",
                "record-runtime-failure",
                "--journal",
                "/a",
                "--journal",
                "/b",
            ][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError), "{values:?}");
        }
    }

    #[test]
    fn rejects_indexer_verb_unknown_duplicate_and_disallowed_options() {
        for values in [
            &["indexer", "search", "--limit", "10", "--limit", "10"][..],
            &["indexer", "search", "needle", "second"][..],
            &["indexer", "counts", "--limit", "10"][..],
            &["indexer", "agents", "needle"][..],
            &["indexer", "coverage", "--day", "20260101"][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError), "{values:?}");
        }
    }

    #[test]
    fn rejects_invalid_journal_config_args() {
        for values in [
            &["journal-config"][..],
            &["journal-config", "unknown"][..],
            &["journal-config", "read", "--expect", "absent"][..],
            &["journal-config", "read", "--journal"][..],
            &["journal-config", "read", "--journal", "--expect"][..],
            &["journal-config", "commit"][..],
            &["journal-config", "commit", "--expect"][..],
            &["journal-config", "commit", "--expect", "bogus"][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "sha256:ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
            ][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "absent",
                "--expect",
                "absent",
            ][..],
            &[
                "journal-config",
                "commit",
                "--journal",
                "/a",
                "--journal",
                "/b",
                "--expect",
                "absent",
            ][..],
            &[
                "journal-config",
                "commit",
                "--lock-timeout-ms",
                "10",
                "--lock-timeout-ms",
                "20",
                "--expect",
                "absent",
            ][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "absent",
                "--lock-timeout-ms",
                "0",
            ][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "absent",
                "--lock-timeout-ms",
                "-1",
            ][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "absent",
                "--lock-timeout-ms",
                "1ms",
            ][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "absent",
                "--lock-timeout-ms",
                "18446744073709551616",
            ][..],
            &[
                "journal-config",
                "commit",
                "--expect",
                "absent",
                "--journal",
                "--lock-timeout-ms",
            ][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError), "{values:?}");
        }
    }

    #[test]
    fn accepts_spl_service() {
        assert_eq!(
            evaluate_args(&args(&["spl", "service"])),
            Ok(Command::Spl(SplCommand::Service(ServiceOptions {
                verbose: false,
                debug: false,
            })))
        );
    }

    #[test]
    fn accepts_spl_service_verbose_and_debug_flags_in_either_order() {
        assert_eq!(
            evaluate_args(&args(&["spl", "service", "-v", "--debug"])),
            Ok(Command::Spl(SplCommand::Service(ServiceOptions {
                verbose: true,
                debug: true,
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["spl", "service", "-d", "--verbose"])),
            Ok(Command::Spl(SplCommand::Service(ServiceOptions {
                verbose: true,
                debug: true,
            })))
        );
    }

    #[test]
    fn accepts_each_spl_service_flag() {
        for (flag, expected) in [
            (
                "-v",
                ServiceOptions {
                    verbose: true,
                    debug: false,
                },
            ),
            (
                "--verbose",
                ServiceOptions {
                    verbose: true,
                    debug: false,
                },
            ),
            (
                "-d",
                ServiceOptions {
                    verbose: false,
                    debug: true,
                },
            ),
            (
                "--debug",
                ServiceOptions {
                    verbose: false,
                    debug: true,
                },
            ),
        ] {
            assert_eq!(
                evaluate_args(&args(&["spl", "service", flag])),
                Ok(Command::Spl(SplCommand::Service(expected))),
                "{flag}"
            );
        }
    }

    #[test]
    fn rejects_duplicate_or_unknown_spl_service_flags() {
        for values in [
            &["spl", "service", "-v", "-v"][..],
            &["spl", "service", "--verbose", "--verbose"][..],
            &["spl", "service", "-v", "--verbose"][..],
            &["spl", "service", "-d", "-d"][..],
            &["spl", "service", "--debug", "--debug"][..],
            &["spl", "service", "-d", "--debug"][..],
            &["spl", "service", "--unknown"][..],
        ] {
            assert!(
                matches!(evaluate_args(&args(values)), Ok(Command::SplUsage(_))),
                "{values:?}"
            );
        }
    }

    #[test]
    fn rejects_spl_service_extra_args() {
        for values in [
            &["spl", "service", "extra"][..],
            &["spl", "service", "service"][..],
        ] {
            assert!(
                matches!(evaluate_args(&args(values)), Ok(Command::SplUsage(_))),
                "{values:?}"
            );
        }
    }

    #[test]
    fn rejects_incomplete_unknown_and_extra_spl_args() {
        for values in [&["spl"][..], &["spl", "unknown"][..]] {
            assert!(
                matches!(evaluate_args(&args(values)), Ok(Command::SplUsage(_))),
                "{values:?}"
            );
        }
    }

    #[test]
    fn spl_help_flag_is_help_not_an_invalid_choice() {
        for values in [
            &["spl", "--help"][..],
            &["spl", "-h"][..],
            &["spl", "service", "--help"][..],
            &["spl", "service", "-h"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::SplHelp),
                "{values:?}"
            );
        }
    }

    #[test]
    fn accepts_indexer_rescan_full_reset_and_override() {
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "--journal",
                "/tmp/journal",
                "--reset",
                "--rescan-full",
            ])),
            Ok(indexer(IndexerCommand::Maintenance(IndexerOptions {
                journal_override: Some(OsString::from("/tmp/journal")),
                json: false,
                reset: true,
                rebuild_edges: false,
                rescan: false,
                rescan_full: true,
                rescan_file: None,
            })))
        );
    }

    #[test]
    fn accepts_indexer_rescan_file() {
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "--rescan-file",
                "20240101/talents/flow.md",
            ])),
            Ok(indexer(IndexerCommand::Maintenance(IndexerOptions {
                journal_override: None,
                json: false,
                reset: false,
                rebuild_edges: false,
                rescan: false,
                rescan_full: false,
                rescan_file: Some(OsString::from("20240101/talents/flow.md")),
            })))
        );
    }

    #[test]
    fn accepts_indexer_rebuild_edges_composed_with_rescan() {
        assert_eq!(
            evaluate_args(&args(&["indexer", "--rebuild-edges", "--rescan"])),
            Ok(indexer(IndexerCommand::Maintenance(IndexerOptions {
                journal_override: None,
                json: false,
                reset: false,
                rebuild_edges: true,
                rescan: true,
                rescan_full: false,
                rescan_file: None,
            })))
        );
    }

    #[test]
    fn accepts_native_indexer_mutation_verbs() {
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "prune-stream",
                "private",
                "--journal",
                "/tmp/journal",
                "--json",
            ])),
            Ok(indexer(IndexerCommand::PruneStream(
                IndexerPruneStreamOptions {
                    journal_override: Some(OsString::from("/tmp/journal")),
                    json: true,
                    stream: "private".to_string(),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "indexer",
                "prune-paths",
                "20260809/default/090000_300",
                "legacy/path.md",
                "--json",
            ])),
            Ok(indexer(IndexerCommand::PrunePaths(
                IndexerPrunePathsOptions {
                    journal_override: None,
                    json: true,
                    paths: vec![
                        "20260809/default/090000_300".to_string(),
                        "legacy/path.md".to_string(),
                    ],
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["indexer", "edge-fingerprint", "--json"])),
            Ok(indexer(IndexerCommand::EdgeFingerprint(
                IndexerReadOptions {
                    journal_override: None,
                    json: true,
                }
            )))
        );
    }

    #[test]
    fn rejects_malformed_native_indexer_mutations() {
        for values in [
            &["indexer", "prune-stream"][..],
            &["indexer", "prune-stream", "one", "two"][..],
            &["indexer", "prune-paths"][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError), "{values:?}");
        }
    }

    #[test]
    fn rejects_indexer_conflicts_missing_values_and_duplicates() {
        for values in [
            &["indexer", "--rescan-file"][..],
            &["indexer", "--journal"][..],
            &["indexer", "--rescan-file", "--rescan"][..],
            &["indexer", "--journal", "--reset"][..],
            &["indexer", "--reset", "--reset"][..],
            &["indexer", "--rebuild-edges", "--rebuild-edges"][..],
            &["indexer", "--rescan-file", "a.md", "--rescan"][..],
            &["indexer", "--rescan-file", "a.md", "--rescan-full"][..],
            &["indexer", "--unknown"][..],
        ] {
            assert_eq!(evaluate_args(&args(values)), Err(UsageError), "{values:?}");
        }
    }

    #[test]
    fn accepts_journal_path_create() {
        assert_eq!(
            evaluate_args(&args(&["journal-path", "--create"])),
            Ok(Command::JournalPath(JournalPathOptions {
                journal_override: None,
                create: true,
            }))
        );
    }

    #[test]
    fn accepts_journal_path_override() {
        assert_eq!(
            evaluate_args(&args(&["journal-path", "--journal", "/tmp/journal"])),
            Ok(Command::JournalPath(JournalPathOptions {
                journal_override: Some(OsString::from("/tmp/journal")),
                create: false,
            }))
        );
    }

    #[test]
    fn accepts_journal_path_override_create() {
        assert_eq!(
            evaluate_args(&args(&[
                "journal-path",
                "--journal",
                "/tmp/journal",
                "--create",
            ])),
            Ok(Command::JournalPath(JournalPathOptions {
                journal_override: Some(OsString::from("/tmp/journal")),
                create: true,
            }))
        );
    }

    #[test]
    fn accepts_journal_path_create_override() {
        assert_eq!(
            evaluate_args(&args(&[
                "journal-path",
                "--create",
                "--journal",
                "/tmp/journal",
            ])),
            Ok(Command::JournalPath(JournalPathOptions {
                journal_override: Some(OsString::from("/tmp/journal")),
                create: true,
            }))
        );
    }

    #[test]
    fn rejects_journal_missing_value() {
        assert_eq!(
            evaluate_args(&args(&["journal-path", "--journal"])),
            Err(UsageError)
        );
        assert_eq!(
            evaluate_args(&args(&["journal-path", "--journal", "--create"])),
            Err(UsageError)
        );
    }

    #[test]
    fn rejects_journal_path_unknown_flags() {
        assert_eq!(
            evaluate_args(&args(&["journal-path", "--unknown"])),
            Err(UsageError)
        );
    }

    #[test]
    fn rejects_journal_path_duplicate_flags() {
        assert_eq!(
            evaluate_args(&args(&["journal-path", "--create", "--create"])),
            Err(UsageError)
        );
        assert_eq!(
            evaluate_args(&args(&[
                "journal-path",
                "--journal",
                "/a",
                "--journal",
                "/b",
            ])),
            Err(UsageError)
        );
    }

    #[test]
    fn parses_speaker_transcript_write_without_arguments() {
        assert_eq!(
            evaluate_args(&args(&["speaker-transcript-write"])),
            Ok(Command::SpeakerTranscriptWrite)
        );
        assert_eq!(
            evaluate_args(&args(&["speaker-transcript-write", "--redo"])),
            Err(UsageError)
        );
    }

    #[test]
    fn parses_speaker_resolve_verbs() {
        for (verb, expected) in [
            ("write-stub-labels", SpeakerResolveCommand::WriteStubLabels),
            ("write-full-labels", SpeakerResolveCommand::WriteFullLabels),
            ("patch-labels", SpeakerResolveCommand::PatchLabels),
            (
                "restore-label-rows",
                SpeakerResolveCommand::RestoreLabelRows,
            ),
            ("append-correction", SpeakerResolveCommand::AppendCorrection),
            (
                "backfill-voiceprint-last-seen",
                SpeakerResolveCommand::BackfillVoiceprintLastSeen,
            ),
            ("write-voiceprint", SpeakerResolveCommand::WriteVoiceprint),
            ("remove-voiceprint", SpeakerResolveCommand::RemoveVoiceprint),
            (
                "wipe-speaker-artifacts",
                SpeakerResolveCommand::WipeSpeakerArtifacts,
            ),
            (
                "clear-owner-candidate",
                SpeakerResolveCommand::ClearOwnerCandidate,
            ),
            (
                "screen-owner-contamination",
                SpeakerResolveCommand::ScreenOwnerContamination,
            ),
            ("identify", SpeakerResolveCommand::Identify),
            ("undo-identify", SpeakerResolveCommand::UndoIdentify),
            (
                "bootstrap-voiceprints",
                SpeakerResolveCommand::BootstrapVoiceprints,
            ),
            ("seed-from-imports", SpeakerResolveCommand::SeedFromImports),
            ("merge-names", SpeakerResolveCommand::MergeNames),
            ("backfill", SpeakerResolveCommand::Backfill),
            ("backfill-status", SpeakerResolveCommand::BackfillStatus),
        ] {
            assert_eq!(
                evaluate_args(&args(&["speaker-resolve", verb])),
                Ok(Command::SpeakerResolve(expected)),
            );
        }
    }

    #[test]
    fn formats_version_line() {
        assert_eq!(version_line("1.2.3"), "solstone-core 1.2.3\n");
    }

    #[test]
    fn usage_lists_supported_commands() {
        // This was a frozen copy of USAGE and had already drifted from it --
        // red on main before this lane touched it, because a snapshot of prose
        // goes stale every time the prose is correctly edited. Assert the
        // invariant instead: every command the binary dispatches is listed.
        for command in [
            "--version",
            "assets",
            "warm",
            "check",
            "doctor",
            "journal-path",
            "indexer",
            "journal-config",
            "speaker-transcript-write",
            "speaker-resolve",
            "local",
            "generate",
            "brain",
            "grab",
            "spl",
            "supervisor",
            "navigate",
            "settings",
            "contract",
            "facet-candidates",
            "install-models",
            "install-provider",
            "thinking",
            "streams",
            "importer",
            "segment",
            "backup",
            "journal-stats",
            "share",
            "experiences",
            "reprocess",
            "backfill-processing-records",
            "setup-copy",
        ] {
            assert!(
                USAGE.contains(&format!("solstone-core {command}")),
                "USAGE does not list `{command}`"
            );
        }
        assert!(USAGE.contains("solstone journal convey"));
        assert!(USAGE.contains("solstone journal schedule"));
        assert!(USAGE.starts_with("Usage:\n"));
    }

    #[test]
    fn share_passes_its_arguments_through() {
        assert_eq!(
            evaluate_args(&args(&["share", "match", "--person", "jane_doe"])),
            Ok(Command::Share(args(&["match", "--person", "jane_doe"])))
        );
    }

    #[test]
    fn experiences_passes_its_arguments_through() {
        assert_eq!(
            evaluate_args(&args(&[
                "experiences",
                "list",
                "--day",
                "20260304",
                "--json"
            ])),
            Ok(Command::Experiences(args(&[
                "list", "--day", "20260304", "--json"
            ])))
        );
    }

    #[test]
    fn parses_contract_leaves_before_execution() {
        assert_eq!(
            evaluate_args(&args(&["contract", "build", "--check", "--root=/tmp/root"])),
            Ok(Command::Contract(ContractCommand::Build {
                check: true,
                root: Some(PathBuf::from("/tmp/root")),
            }))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "contract",
                "check",
                "--journal",
                "/one",
                "--journal=/two",
                "--root",
                "/root",
            ])),
            Ok(Command::Contract(ContractCommand::Check {
                journals: vec![PathBuf::from("/one"), PathBuf::from("/two")],
                root: Some(PathBuf::from("/root")),
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["contract", "--nonsense"])),
            Ok(Command::ContractUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["contract", "build", "--nonsense"])),
            Ok(Command::ContractBuildUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["contract", "check", "--nonsense"])),
            Ok(Command::ContractCheckUsage)
        );
    }

    #[test]
    fn parses_facet_candidates_arguments() {
        for values in [
            &["facet-candidates"][..],
            &["facet-candidates", "-v"][..],
            &["facet-candidates", "--verbose"][..],
            &["facet-candidates", "-d"][..],
            &["facet-candidates", "--debug"][..],
            &["facet-candidates", "-d", "-v"][..],
            &["facet-candidates", "--verbose", "--debug"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::FacetCandidates),
                "{values:?}"
            );
        }

        for values in [
            &["facet-candidates", "--help"][..],
            &["facet-candidates", "-h"][..],
            &["facet-candidates", "-v", "--help"][..],
            &["facet-candidates", "-d", "-h"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::FacetCandidatesHelp),
                "{values:?}"
            );
        }

        for values in [
            &["facet-candidates", "--nonsense"][..],
            &["facet-candidates", "extra-positional"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::FacetCandidatesUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_install_models_options_and_rejects_conflicts() {
        assert_eq!(
            evaluate_args(&args(&["install-models"])),
            Ok(Command::InstallModels(InstallModelsOptions {
                check: false,
                force: false,
                required_only: false,
                variant: InstallModelsVariant::Auto,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["install-models", "--check", "--variant=cpu"])),
            Ok(Command::InstallModels(InstallModelsOptions {
                check: true,
                force: false,
                required_only: false,
                variant: InstallModelsVariant::Cpu,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["install-models", "--force", "--variant", "coreml"])),
            Ok(Command::InstallModels(InstallModelsOptions {
                check: false,
                force: true,
                required_only: false,
                variant: InstallModelsVariant::Coreml,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["install-models", "--required-only"])),
            Ok(Command::InstallModels(InstallModelsOptions {
                check: false,
                force: false,
                required_only: true,
                variant: InstallModelsVariant::Auto,
            }))
        );
        for values in [
            &["install-models", "--check", "--force"][..],
            &["install-models", "--variant"][..],
            &["install-models", "--variant", "bad"][..],
            &["install-models", "--variant", "cpu", "--variant", "cuda"][..],
            &["install-models", "--required-only", "--required-only"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::InstallModelsUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn check_rejects_unknown_and_help_flags_with_verb_results() {
        assert_eq!(
            evaluate_args(&args(&["check", "--nonsense"])),
            Ok(Command::CheckUsage)
        );
        for values in [
            &["check", "--help"][..],
            &["check", "-h"][..],
            &["check", "--json", "--help"][..],
            &["check", "--nonsense", "--help"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::CheckHelp),
                "{values:?}"
            );
        }
    }

    #[test]
    fn doctor_rejects_unknown_and_help_flags_with_verb_results() {
        assert!(matches!(
            evaluate_args(&args(&["doctor", "--nonsense"])),
            Ok(Command::DoctorUsage(_))
        ));
        for values in [
            &["doctor", "--help"][..],
            &["doctor", "-h"][..],
            &["doctor", "--json", "--help"][..],
            &["doctor", "--nonsense", "--help"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::DoctorHelp),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_install_provider_name_without_validating_it() {
        for name in ["parakeet", "local", "bogus"] {
            assert_eq!(
                evaluate_args(&args(&["install-provider", name])),
                Ok(Command::InstallProvider(InstallProviderOptions {
                    name: name.to_owned(),
                })),
                "{name}"
            );
        }
        for values in [
            &["install-provider"][..],
            &["install-provider", "parakeet", "extra"][..],
            &["install-provider", "--wat"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::InstallProviderUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn install_provider_rejects_unknown_and_serves_help_with_verb_results() {
        for values in [
            &["install-provider", "--help"][..],
            &["install-provider", "-h"][..],
            &["install-provider", "bogus", "--help"][..],
            &["install-provider", "--wat", "--help"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::InstallProviderHelp),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_thinking_group_help_and_usage() {
        for values in [&["thinking", "--help"][..], &["thinking", "-h"][..]] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::ThinkingHelp),
                "{values:?}"
            );
        }
        for values in [&["thinking"][..], &["thinking", "bogus"][..]] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::ThinkingUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_thinking_set_lane_help_at_the_leaf() {
        for values in [
            &["thinking", "set-lane", "--help"][..],
            &["thinking", "set-lane", "local", "--help"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Thinking(ThinkingCommand::SetLaneHelp)),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_thinking_set_lane_usage_for_malformed_forms() {
        for values in [
            &["thinking", "set-lane"][..],
            &["thinking", "set-lane", "--journal", "/x"][..],
            &["thinking", "set-lane", "byo", "--provider"][..],
            &[
                "thinking",
                "set-lane",
                "byo",
                "--provider",
                "openai",
                "--provider",
                "google",
            ][..],
            &["thinking", "set-lane", "byo", "--wat"][..],
            &["thinking", "set-lane", "byo", "extra"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Thinking(ThinkingCommand::SetLaneUsage)),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_thinking_set_lane_without_validating_the_lane() {
        assert_eq!(
            evaluate_args(&args(&["thinking", "set-lane", "nope"])),
            Ok(Command::Thinking(ThinkingCommand::SetLane(
                ThinkingSetLaneOptions {
                    lane: "nope".to_owned(),
                    provider: None,
                    model: None,
                    journal_override: None,
                }
            )))
        );
    }

    #[test]
    fn parses_thinking_set_lane_provider_model_and_journal() {
        assert_eq!(
            evaluate_args(&args(&[
                "thinking",
                "set-lane",
                "byo",
                "--provider",
                "openai",
                "--model",
                "gpt-5",
                "--journal",
                "/j",
            ])),
            Ok(Command::Thinking(ThinkingCommand::SetLane(
                ThinkingSetLaneOptions {
                    lane: "byo".to_owned(),
                    provider: Some("openai".to_owned()),
                    model: Some("gpt-5".to_owned()),
                    journal_override: Some("/j".into()),
                }
            )))
        );
    }

    #[test]
    fn parses_thinking_chatgpt_subcommands() {
        for values in [
            &["thinking", "chatgpt", "--help"][..],
            &["thinking", "chatgpt", "-h"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Thinking(ThinkingCommand::ChatGptHelp)),
                "{values:?}"
            );
        }
        for values in [
            &["thinking", "chatgpt"][..],
            &["thinking", "chatgpt", "bogus"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Thinking(ThinkingCommand::ChatGptUsage)),
                "{values:?}"
            );
        }
        // sign-in
        assert_eq!(
            evaluate_args(&args(&[
                "thinking",
                "chatgpt",
                "sign-in",
                "--no-browser",
                "--journal",
                "/j"
            ])),
            Ok(Command::Thinking(ThinkingCommand::ChatGpt(
                ChatGptCommand::SignIn(ChatGptSignInOptions {
                    journal_override: Some("/j".into()),
                    no_browser: true,
                })
            )))
        );
        // sign-out
        assert_eq!(
            evaluate_args(&args(&["thinking", "chatgpt", "sign-out", "--forget"])),
            Ok(Command::Thinking(ThinkingCommand::ChatGpt(
                ChatGptCommand::SignOut(ChatGptSignOutOptions {
                    journal_override: None,
                    forget: true,
                })
            )))
        );
        // status
        assert_eq!(
            evaluate_args(&args(&["thinking", "chatgpt", "status", "--json"])),
            Ok(Command::Thinking(ThinkingCommand::ChatGpt(
                ChatGptCommand::Status(ChatGptStatusOptions {
                    journal_override: None,
                    json: true,
                })
            )))
        );
        // models
        assert_eq!(
            evaluate_args(&args(&["thinking", "chatgpt", "models", "--json"])),
            Ok(Command::Thinking(ThinkingCommand::ChatGpt(
                ChatGptCommand::Models(ChatGptModelsOptions {
                    journal_override: None,
                    json: true,
                })
            )))
        );
    }

    #[test]
    fn grab_usage_is_frozen() {
        assert_eq!(
            GRAB_USAGE,
            "usage: solstone journal grab [-h] [--out OUT] [--force] [--json] [-v] [-d] [args ...]\n"
        );
    }

    #[test]
    fn accepts_grab_zero_through_many_positional_tokens() {
        for count in 0..=7 {
            let mut values = vec!["grab"];
            let expected: Vec<_> = (0..count).map(|index| format!("token-{index}")).collect();
            values.extend(expected.iter().map(String::as_str));
            assert_eq!(
                evaluate_args(&args(&values)),
                Ok(Command::Grab(GrabCommand::Run(GrabOptions {
                    tokens: expected,
                    out: None,
                    force: false,
                    json: false,
                    verbose: false,
                    debug: false,
                }))),
                "{count} tokens"
            );
        }
    }

    #[test]
    fn accepts_grab_option_forms_duplicates_and_contiguous_trailing_options() {
        for values in [
            &[
                "grab",
                "--out",
                "frame.png",
                "--force",
                "--json",
                "-v",
                "--verbose",
                "-d",
                "--debug",
                "DAY",
                "STREAM",
            ][..],
            &[
                "grab",
                "--json",
                "DAY",
                "STREAM",
                "--out=frame.png",
                "--force",
            ][..],
            &["grab", "--json", "--json", "DAY"][..],
        ] {
            assert!(matches!(
                evaluate_args(&args(values)),
                Ok(Command::Grab(GrabCommand::Run(_)))
            ));
        }
        assert_eq!(
            evaluate_args(&args(&["grab", "--out=frame.png"])),
            Ok(Command::Grab(GrabCommand::Run(GrabOptions {
                tokens: vec![],
                out: Some(OsString::from("frame.png")),
                force: false,
                json: false,
                verbose: false,
                debug: false,
            })))
        );
    }

    #[test]
    fn accepts_each_grab_boolean_option_individually() {
        for (flag, force, json, verbose, debug) in [
            ("--force", true, false, false, false),
            ("--json", false, true, false, false),
            ("-v", false, false, true, false),
            ("--verbose", false, false, true, false),
            ("-d", false, false, false, true),
            ("--debug", false, false, false, true),
        ] {
            assert_eq!(
                evaluate_args(&args(&["grab", flag])),
                Ok(Command::Grab(GrabCommand::Run(GrabOptions {
                    tokens: vec![],
                    out: None,
                    force,
                    json,
                    verbose,
                    debug,
                }))),
                "{flag}"
            );
        }
    }

    #[test]
    fn grab_end_of_options_and_help_short_circuit() {
        assert_eq!(
            evaluate_args(&args(&["grab", "--", "--weird-day-name"])),
            Ok(Command::Grab(GrabCommand::Run(GrabOptions {
                tokens: vec!["--weird-day-name".to_owned()],
                out: None,
                force: false,
                json: false,
                verbose: false,
                debug: false,
            })))
        );
        for values in [
            &["grab", "--help"][..],
            &["grab", "DAY", "-h", "STREAM"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Grab(GrabCommand::Help))
            );
        }
    }

    #[test]
    fn rejects_grab_malformed_and_interspersed_argv() {
        assert_eq!(
            evaluate_args(&args(&["grab", "DAY", "--json", "STREAM"])),
            Ok(Command::Grab(GrabCommand::ParseError(
                "unrecognized arguments: STREAM".to_owned()
            )))
        );
        for values in [
            &["grab", "--bogus"][..],
            &["grab", "--out"][..],
            &["grab", "--out", "--json"][..],
            &["grab", "DAY", "--json", "--", "STREAM"][..],
        ] {
            assert!(
                matches!(
                    evaluate_args(&args(values)),
                    Ok(Command::Grab(GrabCommand::ParseError(_)))
                ),
                "{values:?}"
            );
        }
    }

    #[test]
    fn parses_supervisor_journal_override() {
        assert_eq!(
            evaluate_args(&args(&["supervisor", "--journal", "/tmp/journal"])),
            Ok(Command::Supervisor(SupervisorOptions {
                port: 0,
                journal_override: Some(OsString::from("/tmp/journal")),
                no_daily: false,
                no_schedule: false,
                no_convey: false,
                no_cortex: false,
                no_spl: false,
                direct_port: None,
                hosted_parent: false,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["supervisor", "--journal"])),
            Ok(Command::SupervisorUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["supervisor", "--wat"])),
            Ok(Command::SupervisorUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["start", "--journal", "/tmp/journal"])),
            Ok(Command::Supervisor(SupervisorOptions {
                port: 0,
                journal_override: Some(OsString::from("/tmp/journal")),
                no_daily: false,
                no_schedule: false,
                no_convey: false,
                no_cortex: false,
                no_spl: false,
                direct_port: None,
                hosted_parent: false,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["start", "--wat"])),
            Ok(Command::StartUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["start", "--help"])),
            Ok(Command::StartHelp)
        );
        assert_eq!(
            evaluate_args(&args(&["up", "--help"])),
            Ok(Command::Service(ServiceParseOutcome::Exit {
                code: 0,
                stdout: Some(UP_HELP.to_owned()),
                stderr: None,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["down", "-h"])),
            Ok(Command::Service(ServiceParseOutcome::Exit {
                code: 0,
                stdout: Some(DOWN_HELP.to_owned()),
                stderr: None,
            }))
        );
    }

    #[test]
    fn parses_bare_health_flags_and_health_logs_grammar() {
        assert_eq!(
            evaluate_args(&args(&["health", "-v", "--debug"])),
            Ok(Command::Health {
                verbose: true,
                debug: true,
            })
        );
        for values in [&["health", "--wat"][..], &["health", "-v", "--verbose"][..]] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::HealthUsage),
                "{values:?}"
            );
        }
        assert_eq!(
            evaluate_args(&args(&["health", "--help"])),
            Ok(Command::HealthHelp)
        );
        assert_eq!(
            evaluate_args(&args(&["health", "logs"])),
            Ok(Command::HealthLogs(HealthLogsArgs {
                count: "5".into(),
                follow: false,
                since: None,
                service: None,
                grep: None,
                verbose: false,
                debug: false,
                value_checks: Vec::new(),
            }))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "health",
                "logs",
                "-c",
                "10",
                "-f",
                "--since=30m",
                "--service",
                "observer",
                "--grep=error",
                "-v",
                "-d"
            ])),
            Ok(Command::HealthLogs(HealthLogsArgs {
                count: "10".into(),
                follow: true,
                since: Some("30m".into()),
                service: Some("observer".into()),
                grep: Some("error".into()),
                verbose: true,
                debug: true,
                value_checks: vec![
                    HealthLogsValueCheck::Count("10".into()),
                    HealthLogsValueCheck::Since("30m".into()),
                    HealthLogsValueCheck::Grep("error".into()),
                ],
            }))
        );
        for values in [
            ["health", "logs", "-c5"].as_slice(),
            ["health", "logs", "-c=5"].as_slice(),
        ] {
            assert!(
                matches!(evaluate_args(&args(values)), Ok(Command::HealthLogs(HealthLogsArgs { count, .. })) if count == "5")
            );
        }
        for values in [
            ["health", "logs", "--nonsense"].as_slice(),
            ["health", "logs", "--"].as_slice(),
            ["health", "logs", "--service"].as_slice(),
        ] {
            assert!(matches!(
                evaluate_args(&args(values)),
                Ok(Command::HealthLogsUsage(_))
            ));
        }
        for values in [
            ["health", "logs", "--help"].as_slice(),
            ["health", "logs", "-h"].as_slice(),
        ] {
            assert!(matches!(
                evaluate_args(&args(values)),
                Ok(Command::HealthLogsHelp(_))
            ));
        }
        assert!(
            matches!(evaluate_args(&args(&["health", "logs", "-c", "5", "-c", "10"])), Ok(Command::HealthLogs(HealthLogsArgs { count, .. })) if count == "10")
        );
        assert!(
            matches!(evaluate_args(&args(&["health", "logs", "--service=first", "--service", "last", "-f", "-f", "-v", "-v", "-d", "-d"])), Ok(Command::HealthLogs(HealthLogsArgs { service: Some(service), follow: true, verbose: true, debug: true, .. })) if service == "last")
        );
    }

    #[test]
    fn parses_top_flags_and_uses_command_specific_usage() {
        assert_eq!(
            evaluate_args(&args(&["top", "-v", "--debug"])),
            Ok(Command::Top {
                verbose: true,
                debug: true,
            })
        );
        assert_eq!(
            evaluate_args(&args(&["top", "--bogus"])),
            Ok(Command::TopUsage)
        );
        assert_eq!(
            evaluate_args(&args(&["top", "--help"])),
            Ok(Command::TopHelp)
        );
    }

    #[test]
    fn health_logs_preserves_value_order_and_argparse_help_precedence() {
        let command = evaluate_args(&args(&[
            "health", "logs", "-c", "bad", "-c", "5", "--since", "bad", "--grep", "(", "--help",
        ]))
        .unwrap();
        let Command::HealthLogsHelp(parsed) = command else {
            panic!("expected ordered health logs help carrier");
        };
        assert_eq!(
            parsed.value_checks,
            [
                HealthLogsValueCheck::Count("bad".into()),
                HealthLogsValueCheck::Count("5".into()),
                HealthLogsValueCheck::Since("bad".into()),
                HealthLogsValueCheck::Grep("(".into()),
            ]
        );

        let Command::HealthLogsHelp(parsed) =
            evaluate_args(&args(&["health", "logs", "--help", "-c", "bad"])).unwrap()
        else {
            panic!("help must stop parsing");
        };
        assert!(parsed.value_checks.is_empty());
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--bogus", "--help"])),
            Ok(Command::HealthLogsHelp(_))
        ));
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--bogus"])),
            Ok(Command::HealthLogsUsage(_))
        ));

        for values in [
            ["health", "logs", "-c", "bad", "--bogus"].as_slice(),
            ["health", "logs", "--bogus", "-c", "bad"].as_slice(),
            ["health", "logs", "-c", "bad", "--service"].as_slice(),
            ["health", "logs", "-c", "bad", "--s", "x"].as_slice(),
        ] {
            assert!(
                matches!(
                    evaluate_args(&args(values)),
                    Ok(Command::HealthLogsUsage(HealthLogsArgs { value_checks, .. }))
                        if value_checks == [HealthLogsValueCheck::Count("bad".into())]
                ),
                "{values:?}"
            );
        }
        assert!(matches!(
            evaluate_args(&args(&[
                "health", "logs", "--service", "-f", "-c", "bad"
            ])),
            Ok(Command::HealthLogsUsage(HealthLogsArgs { value_checks, .. }))
                if value_checks.is_empty()
        ));
    }

    #[test]
    fn health_logs_detached_values_match_argparse_optional_classification() {
        for value in [
            "plain", "-", "-1", "-.5", "-١", "- name", "-1e2", "-1.", "-0x1", "-.5x", "-.١x",
        ] {
            assert!(
                matches!(
                    evaluate_args(&args(&["health", "logs", "--service", value])),
                    Ok(Command::HealthLogs(HealthLogsArgs { service: Some(actual), .. })) if actual == value
                ),
                "{value:?}"
            );
        }
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--service=-f"])),
            Ok(Command::HealthLogs(HealthLogsArgs { service: Some(value), .. })) if value == "-f"
        ));
        for value in ["-f", "--bogus", "-name", "-.x", "--", "--help"] {
            assert!(
                matches!(
                    evaluate_args(&args(&["health", "logs", "--service", value])),
                    Ok(Command::HealthLogsUsage(_))
                ),
                "{value:?}"
            );
        }
    }

    #[test]
    fn health_logs_end_of_options_cannot_activate_later_help() {
        for values in [
            ["health", "logs", "--"].as_slice(),
            ["health", "logs", "--", "--help"].as_slice(),
            ["health", "logs", "--service", "--"].as_slice(),
        ] {
            assert!(
                matches!(
                    evaluate_args(&args(values)),
                    Ok(Command::HealthLogsUsage(_))
                ),
                "{values:?}"
            );
        }
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--help", "--"])),
            Ok(Command::HealthLogsHelp(_))
        ));
    }

    #[test]
    fn health_logs_long_options_use_argparse_unique_prefixes() {
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--serv=x"])),
            Ok(Command::HealthLogs(HealthLogsArgs { service: Some(value), .. })) if value == "x"
        ));
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--gre=x"])),
            Ok(Command::HealthLogs(HealthLogsArgs { grep: Some(value), .. })) if value == "x"
        ));
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--ver", "--deb"])),
            Ok(Command::HealthLogs(HealthLogsArgs {
                verbose: true,
                debug: true,
                ..
            }))
        ));
        for values in [
            ["health", "logs", "--s", "x", "--help"].as_slice(),
            ["health", "logs", "--s=x", "--help"].as_slice(),
            ["health", "logs", "--ver=x"].as_slice(),
        ] {
            assert!(
                matches!(
                    evaluate_args(&args(values)),
                    Ok(Command::HealthLogsUsage(_))
                ),
                "{values:?}"
            );
        }
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--help", "--s", "x"])),
            Ok(Command::HealthLogsHelp(_))
        ));
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "--fo", "--help"])),
            Ok(Command::HealthLogsHelp(_))
        ));
    }

    #[test]
    fn health_logs_short_clusters_match_argparse_consumption() {
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "-vf", "-df"])),
            Ok(Command::HealthLogs(HealthLogsArgs {
                follow: true,
                verbose: true,
                debug: true,
                ..
            }))
        ));
        for value in ["-fc5", "-vc5"] {
            assert!(matches!(
                evaluate_args(&args(&["health", "logs", value])),
                Ok(Command::HealthLogs(HealthLogsArgs { count, .. })) if count == "5"
            ));
        }
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "-vh"])),
            Ok(Command::HealthLogsHelp(HealthLogsArgs {
                verbose: true,
                ..
            }))
        ));
        assert!(matches!(
            evaluate_args(&args(&["health", "logs", "-x", "--help"])),
            Ok(Command::HealthLogsHelp(_))
        ));
        for values in [
            ["health", "logs", "-vx"].as_slice(),
            ["health", "logs", "-cv"].as_slice(),
        ] {
            let command = evaluate_args(&args(values)).unwrap();
            if values[2] == "-vx" {
                assert!(matches!(command, Command::HealthLogsUsage(_)));
            } else {
                assert!(matches!(
                    command,
                    Command::HealthLogs(HealthLogsArgs {
                        value_checks,
                        ..
                    }) if value_checks == [HealthLogsValueCheck::Count("v".into())]
                ));
            }
        }
        let Command::HealthLogsHelp(parsed) =
            evaluate_args(&args(&["health", "logs", "-vx", "--help"])).unwrap()
        else {
            panic!("unknown short cluster must defer to later help");
        };
        assert!(!parsed.verbose, "unknown cluster must be transactional");
        assert!(matches!(
            evaluate_args(&args(&[
                "health", "logs", "-vx", "-c", "bad", "--help"
            ])),
            Ok(Command::HealthLogsHelp(HealthLogsArgs { value_checks, .. }))
                if value_checks == [HealthLogsValueCheck::Count("bad".into())]
        ));
    }

    #[cfg(unix)]
    #[test]
    fn health_logs_non_utf8_arguments_are_usage_carriers() {
        use std::os::unix::ffi::OsStringExt;

        assert!(matches!(
            evaluate_args(&[
                OsString::from("health"),
                OsString::from("logs"),
                OsString::from_vec(vec![0xff]),
            ]),
            Ok(Command::HealthLogsUsage(_))
        ));
    }

    #[test]
    fn service_logs_selects_follow_anywhere_and_ignores_other_trailing_tokens() {
        assert_eq!(
            evaluate_args(&args(&["service", "logs"])),
            Ok(Command::Service(ServiceParseOutcome::Dispatch(
                ServiceAction::Logs { follow: false }
            )))
        );
        for values in [
            &["service", "logs", "--help"][..],
            &["service", "logs", "ignored", "-x"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Service(ServiceParseOutcome::Dispatch(
                    ServiceAction::Logs { follow: false }
                ))),
                "{values:?}"
            );
        }
        for values in [
            &["service", "logs", "-f"][..],
            &["service", "logs", "ignored", "--follow", "--help"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::Service(ServiceParseOutcome::Dispatch(
                    ServiceAction::Logs { follow: true }
                ))),
                "{values:?}"
            );
        }
        assert!(matches!(
            evaluate_args(&args(&["service"])),
            Ok(Command::Service(ServiceParseOutcome::Exit {
                code: 1,
                stdout: Some(help),
                stderr: None,
            })) if help == SERVICE_USAGE
        ));
        assert!(matches!(
            evaluate_args(&args(&["service", "--help"])),
            Ok(Command::Service(ServiceParseOutcome::Exit {
                code: 0,
                stdout: Some(help),
                stderr: None,
            })) if help == SERVICE_USAGE
        ));
        assert_eq!(
            evaluate_args(&args(&["service", "status"])),
            Ok(Command::Service(ServiceParseOutcome::Dispatch(
                ServiceAction::Status
            )))
        );
    }

    #[cfg(unix)]
    #[test]
    fn service_logs_keeps_ignored_non_utf8_opaque_but_rejects_route_bytes() {
        use std::os::unix::ffi::OsStringExt;

        assert_eq!(
            evaluate_args(&[
                OsString::from("service"),
                OsString::from("logs"),
                OsString::from_vec(vec![0xff]),
            ]),
            Ok(Command::Service(ServiceParseOutcome::Dispatch(
                ServiceAction::Logs { follow: false }
            )))
        );
        assert!(evaluate_args(&[OsString::from_vec(vec![0xff]), OsString::from("logs")]).is_err());
        assert!(matches!(
            evaluate_args(&[OsString::from("service"), OsString::from_vec(vec![0xff])]),
            Ok(Command::Service(ServiceParseOutcome::Exit {
                code: 1,
                stdout: None,
                stderr: Some(_),
            }))
        ));
    }

    #[test]
    fn parses_supervisor_stack_options_in_any_order() {
        assert_eq!(
            evaluate_args(&args(&[
                "supervisor",
                "5015",
                "--no-spl",
                "--journal",
                "/tmp/journal",
                "--no-convey",
                "--no-cortex",
                "--no-daily",
                "--no-schedule",
            ])),
            Ok(Command::Supervisor(SupervisorOptions {
                port: 5015,
                journal_override: Some(OsString::from("/tmp/journal")),
                no_daily: true,
                no_schedule: true,
                no_convey: true,
                no_cortex: true,
                no_spl: true,
                direct_port: None,
                hosted_parent: false,
            }))
        );
    }

    #[test]
    fn parses_supervisor_direct_port() {
        assert_eq!(
            evaluate_args(&args(&["supervisor"])),
            Ok(Command::Supervisor(SupervisorOptions {
                port: 0,
                journal_override: None,
                no_daily: false,
                no_schedule: false,
                no_convey: false,
                no_cortex: false,
                no_spl: false,
                direct_port: None,
                hosted_parent: false,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["supervisor", "--direct-port", "9000"])),
            Ok(Command::Supervisor(SupervisorOptions {
                port: 0,
                journal_override: None,
                no_daily: false,
                no_schedule: false,
                no_convey: false,
                no_cortex: false,
                no_spl: false,
                direct_port: Some(9000),
                hosted_parent: false,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["supervisor", "--direct-port=9000"])),
            Ok(Command::Supervisor(SupervisorOptions {
                port: 0,
                journal_override: None,
                no_daily: false,
                no_schedule: false,
                no_convey: false,
                no_cortex: false,
                no_spl: false,
                direct_port: Some(9000),
                hosted_parent: false,
            }))
        );
        for (values, needle) in [
            (
                &["supervisor", "--direct-port"][..],
                "expected one argument",
            ),
            (
                &["supervisor", "--direct-port", "not-a-port"][..],
                "invalid int value",
            ),
            (&["supervisor", "--direct-port", "0"][..], "must be between"),
            (
                &["supervisor", "--direct-port", "65536"][..],
                "must be between",
            ),
            (
                &[
                    "supervisor",
                    "--direct-port",
                    "9000",
                    "--direct-port",
                    "9001",
                ][..],
                "cannot be repeated",
            ),
        ] {
            match evaluate_args(&args(values)) {
                Ok(Command::SupervisorInvalid(error)) => {
                    assert!(error.0.contains("--direct-port"), "{values:?}: {}", error.0);
                    assert!(error.0.contains(needle), "{values:?}: {}", error.0);
                }
                other => panic!("{values:?}: {other:?}"),
            }
        }
    }

    #[test]
    fn start_hosted_parent_preserves_every_other_supervisor_option() {
        let no_flags = [
            (1, "--no-daily"),
            (2, "--no-schedule"),
            (4, "--no-convey"),
            (8, "--no-cortex"),
            (16, "--no-spl"),
        ];

        for no_flag_mask in 0..32 {
            for journal_override in [false, true] {
                for direct_port in [false, true] {
                    for convey_port in [None, Some("5015")] {
                        let mut plain = vec![OsString::from("start")];
                        for (mask, flag) in no_flags {
                            if no_flag_mask & mask != 0 {
                                plain.push(OsString::from(flag));
                            }
                        }
                        if journal_override {
                            plain.extend([
                                OsString::from("--journal"),
                                OsString::from("/tmp/journal"),
                            ]);
                        }
                        if direct_port {
                            plain.extend([OsString::from("--direct-port"), OsString::from("9000")]);
                        }
                        if let Some(port) = convey_port {
                            plain.push(OsString::from(port));
                        }

                        let plain_options = match evaluate_args(&plain) {
                            Ok(Command::Supervisor(options)) => options,
                            other => panic!("{plain:?}: {other:?}"),
                        };
                        let mut hosted = plain.clone();
                        hosted.insert(1, OsString::from("--hosted-parent"));
                        let hosted_options = match evaluate_args(&hosted) {
                            Ok(Command::Supervisor(options)) => options,
                            other => panic!("{hosted:?}: {other:?}"),
                        };

                        assert!(!plain_options.hosted_parent, "{plain:?}");
                        assert_eq!(
                            hosted_options,
                            SupervisorOptions {
                                hosted_parent: true,
                                ..plain_options
                            },
                            "{plain:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn start_hosted_parent_accepts_a_following_convey_port() {
        match evaluate_args(&args(&["start", "--hosted-parent", "5015"])) {
            Ok(Command::Supervisor(options)) => {
                assert_eq!(options.port, 5015);
                assert!(options.hosted_parent);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn hosted_parent_is_start_only_and_app_supervised_remains_unknown() {
        for values in [
            &["supervisor", "--hosted-parent"][..],
            &["supervisor", "--hosted-parent", "5015"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::SupervisorUsage),
                "{values:?}"
            );
        }
        for values in [
            &["start", "--hosted-parent", "--hosted-parent"][..],
            &["start", "--app-supervised", "5015"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::StartUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn hosted_parent_is_documented_only_for_start() {
        for text in [START_USAGE, START_HELP] {
            assert!(text.contains("--hosted-parent"));
        }
        for text in [SUPERVISOR_USAGE, SUPERVISOR_HELP] {
            assert!(!text.contains("--hosted-parent"));
        }
    }

    #[test]
    fn rejects_invalid_supervisor_stack_options() {
        for values in [
            &["supervisor", "--no-convey", "--no-convey"][..],
            &["supervisor", "--no-cortex", "--no-cortex"][..],
            &["supervisor", "--no-spl", "--no-spl"][..],
            &["supervisor", "--no-daily", "--no-daily"][..],
            &["supervisor", "--no-schedule", "--no-schedule"][..],
            &["supervisor", "--journal", "/a", "--journal", "/b"][..],
            &["supervisor", "5015", "6015"][..],
            &["supervisor", "nope-a-port"][..],
            &["supervisor", "--unknown"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::SupervisorUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn supervisor_lifecycle_parse_failures_return_redirect() {
        for verb in [
            "start",
            "stop",
            "restart",
            "status",
            "install",
            "uninstall",
            "logs",
        ] {
            assert_eq!(
                evaluate_args(&args(&["supervisor", verb])),
                Ok(Command::SupervisorLifecycleRedirect(verb)),
                "{verb}"
            );
        }
    }

    #[test]
    fn parses_schedule_arguments_before_execution() {
        assert_eq!(
            SCHEDULE_HELP,
            "usage: solstone journal schedule [-h] [-v] [-d]\n\nShow scheduled tasks\n\noptions:\n  -h, --help     show this help message and exit\n  -v, --verbose  Enable verbose output\n  -d, --debug    Enable debug logging\n"
        );
        assert_eq!(
            evaluate_args(&args(&["schedule"])),
            Ok(Command::Schedule(ScheduleOptions {
                verbose: false,
                debug: false,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["schedule", "-v", "--debug"])),
            Ok(Command::Schedule(ScheduleOptions {
                verbose: true,
                debug: true,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["schedule", "--help"])),
            Ok(Command::ScheduleHelp)
        );
        assert_eq!(
            evaluate_args(&args(&["schedule", "--nonsense"])),
            Ok(Command::ScheduleUsage(ScheduleUsageError(
                "unrecognized arguments: --nonsense".to_owned()
            )))
        );
    }

    #[test]
    fn parses_sense_batch_options_before_any_runtime_touch() {
        assert_eq!(
            evaluate_args(&args(&[
                "sense",
                "--day",
                "not-a-date",
                "-j",
                "9",
                "--reprocess",
                "screen",
                "--segment",
                "120000_1",
                "--stream",
                "capture.1",
                "--dry-run",
                "-v",
                "-d",
            ])),
            Ok(Command::Sense(SenseOptions {
                day: Some("not-a-date".into()),
                jobs: 9,
                reprocess: Some(SenseReprocessKind::Screen),
                segment: Some("120000_1".into()),
                stream: Some("capture.1".into()),
                dry_run: true,
                verbose: true,
                debug: true,
            }))
        );
    }

    #[test]
    fn sense_accepts_direct_layout_without_relaxing_named_stream_validation() {
        for stream_args in [&["--stream", "_default"][..], &["--stream=_default"][..]] {
            let mut values = vec![
                "sense",
                "--day",
                "20260929",
                "--segment",
                "140000_3",
                "--reprocess",
                "audio",
            ];
            values.extend_from_slice(stream_args);
            assert_eq!(
                evaluate_args(&args(&values)),
                Ok(Command::Sense(SenseOptions {
                    day: Some("20260929".into()),
                    jobs: 1,
                    reprocess: Some(SenseReprocessKind::Audio),
                    segment: Some("140000_3".into()),
                    stream: Some("_default".into()),
                    dry_run: false,
                    verbose: false,
                    debug: false,
                }))
            );
        }
        for stream in [
            "",
            "_other",
            "_default/child",
            "../_default",
            "Upper",
            "mic/child",
        ] {
            assert_eq!(
                evaluate_args(&args(&["sense", "--day", "20260929", "--stream", stream])),
                Ok(Command::SenseUsage),
                "{stream:?}"
            );
        }
    }

    #[test]
    fn parses_sense_image_reprocess() {
        assert_eq!(
            evaluate_args(&args(&[
                "sense",
                "--day",
                "20260812",
                "--reprocess",
                "image",
            ])),
            Ok(Command::Sense(SenseOptions {
                day: Some("20260812".into()),
                jobs: 1,
                reprocess: Some(SenseReprocessKind::Image),
                segment: None,
                stream: None,
                dry_run: false,
                verbose: false,
                debug: false,
            }))
        );
        assert_eq!(
            evaluate_args(&args(&["sense", "--day", "20260812", "--reprocess=image",])),
            Ok(Command::Sense(SenseOptions {
                day: Some("20260812".into()),
                jobs: 1,
                reprocess: Some(SenseReprocessKind::Image),
                segment: None,
                stream: None,
                dry_run: false,
                verbose: false,
                debug: false,
            }))
        );
    }

    #[test]
    fn sense_event_options_keep_jobs_as_an_inert_parse_value() {
        assert_eq!(
            evaluate_args(&args(&["sense", "--jobs", "99"])),
            Ok(Command::Sense(SenseOptions {
                day: None,
                jobs: 99,
                reprocess: None,
                segment: None,
                stream: None,
                dry_run: false,
                verbose: false,
                debug: false,
            }))
        );
    }

    #[test]
    fn sense_help_and_invalid_combinations_have_verb_owned_outcomes() {
        assert_eq!(
            evaluate_args(&args(&["sense", "--help"])),
            Ok(Command::SenseHelp)
        );
        for values in [
            &["sense", "--nonsense"][..],
            &["sense", "--reprocess", "bogus", "--day", "20260812"][..],
            &["sense", "--segment", "120000_1"][..],
            &["sense", "--stream", "Upper"][..],
            &["sense", "--dry-run"][..],
            &["sense", "--jobs", "not-an-int"][..],
        ] {
            assert_eq!(
                evaluate_args(&args(values)),
                Ok(Command::SenseUsage),
                "{values:?}"
            );
        }
    }

    #[test]
    fn cortex_nonsense_is_detail_carrying_usage_error() {
        assert_eq!(
            evaluate_args(&args(&["cortex", "--nonsense"])),
            Ok(Command::CortexUsage(CortexUsageError(
                "unrecognized arguments: --nonsense".into()
            )))
        );
    }

    #[test]
    fn cortex_help_matches_argparse_body_verbatim() {
        assert_eq!(
            evaluate_args(&args(&["cortex", "--help"])),
            Ok(Command::CortexHelp)
        );
        assert_eq!(
            CORTEX_HELP,
            "usage: solstone journal cortex [-h] [-v] [-d]\n\nsolstone Cortex Talent Manager\n\noptions:\n  -h, --help     show this help message and exit\n  -v, --verbose  Enable verbose output\n  -d, --debug    Enable debug logging\n"
        );
    }

    #[test]
    fn mcp_command_grammar_is_available_without_the_endpoint_feature() {
        assert_eq!(
            evaluate_args(&args(&["mcp", "connect"])),
            Ok(Command::Mcp(McpCommand::Connect { json: false }))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "connect", "--json"])),
            Ok(Command::Mcp(McpCommand::Connect { json: true }))
        );
        assert!(matches!(
            evaluate_args(&args(&["mcp", "connect", "--bogus"])),
            Ok(Command::McpUsage(McpUsageError(_)))
        ));
        assert_eq!(
            evaluate_args(&args(&["mcp", "service"])),
            Ok(Command::Mcp(McpCommand::Service))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "local-door"])),
            Ok(Command::Mcp(McpCommand::LocalDoor))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "status"])),
            Ok(Command::Mcp(McpCommand::Status))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "token", "create", "--label", "operator"])),
            Ok(Command::Mcp(McpCommand::Token(McpTokenCommand::Create {
                label: "operator".to_owned(),
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "token", "list"])),
            Ok(Command::Mcp(McpCommand::Token(McpTokenCommand::List)))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "token", "revoke", "--label", "operator"])),
            Ok(Command::Mcp(McpCommand::Token(McpTokenCommand::Revoke {
                label: "operator".to_owned(),
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "pairing", "generate"])),
            Ok(Command::Mcp(McpCommand::Pairing(
                McpPairingCommand::Generate { door: None }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "pairing", "generate", "--door", "local"])),
            Ok(Command::Mcp(McpCommand::Pairing(
                McpPairingCommand::Generate {
                    door: Some("local".to_owned())
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "pairing", "generate", "--door", "lan"])),
            Ok(Command::Mcp(McpCommand::Pairing(
                McpPairingCommand::Generate {
                    door: Some("lan".to_owned())
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "pairing",
                "generate",
                "--door",
                "solstone.me"
            ])),
            Ok(Command::Mcp(McpCommand::Pairing(
                McpPairingCommand::Generate {
                    door: Some("solstone.me".to_owned())
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "pairing", "generate", "--door", "hostname"])),
            Ok(Command::Mcp(McpCommand::Pairing(
                McpPairingCommand::Generate {
                    door: Some("hostname".to_owned())
                }
            )))
        );
        assert!(matches!(
            evaluate_args(&args(&["mcp", "pairing", "generate", "--door", "bad"])),
            Ok(Command::McpUsage(McpUsageError(_)))
        ));
        assert!(matches!(
            evaluate_args(&args(&["mcp", "pairing", "generate", "--bad", "local"])),
            Ok(Command::McpUsage(McpUsageError(_)))
        ));
        assert_eq!(
            evaluate_args(&args(&["mcp", "pairing", "revoke"])),
            Ok(Command::Mcp(McpCommand::Pairing(McpPairingCommand::Revoke)))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "oauth", "list"])),
            Ok(Command::Mcp(McpCommand::Oauth(McpOauthCommand::List)))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "oauth", "revoke", "--client-id", "X"])),
            Ok(Command::Mcp(McpCommand::Oauth(McpOauthCommand::Revoke {
                client_id: "X".to_owned(),
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "permission", "show"])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Show { target: None }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "show",
                "--token",
                "test-agent"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Show {
                    target: Some(McpTarget::Token {
                        label: "test-agent".to_owned(),
                    }),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--oauth",
                "client-1",
                "--created",
                "2026-09-13T18:00:00Z",
                "--category",
                "transcripts",
                "--facet",
                "work"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Set {
                    target: McpTarget::Oauth {
                        client_id: "client-1".to_owned(),
                        created_at: Some("2026-09-13T18:00:00Z".to_owned()),
                    },
                    preset: None,
                    categories: vec!["transcripts".to_owned()],
                    facets: vec!["work".to_owned()],
                    places_precision: None,
                    tiles: None,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--category",
                "places",
                "--places-precision",
                "approx"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Set {
                    target: McpTarget::Token {
                        label: "test-agent".to_owned(),
                    },
                    preset: None,
                    categories: vec!["places".to_owned()],
                    facets: Vec::new(),
                    places_precision: Some("approx".to_owned()),
                    tiles: None,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--category",
                "places",
                "--places-precision=names"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Set {
                    target: McpTarget::Token {
                        label: "test-agent".to_owned(),
                    },
                    preset: None,
                    categories: vec!["places".to_owned()],
                    facets: Vec::new(),
                    places_precision: Some("names".to_owned()),
                    tiles: None,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--category",
                "places",
                "--places-precision",
                "full",
                "--places-precision",
                "names"
            ])),
            Ok(Command::McpUsage(McpUsageError(
                "--places-precision may only be given once".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--preset",
                "everyday"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Set {
                    target: McpTarget::Token {
                        label: "test-agent".to_owned(),
                    },
                    preset: Some("everyday".to_owned()),
                    categories: Vec::new(),
                    facets: Vec::new(),
                    places_precision: None,
                    tiles: None,
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--preset=everything",
                "--no-tiles"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Set {
                    target: McpTarget::Token {
                        label: "test-agent".to_owned(),
                    },
                    preset: Some("everything".to_owned()),
                    categories: Vec::new(),
                    facets: Vec::new(),
                    places_precision: None,
                    tiles: Some(false),
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--tiles"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Set {
                    target: McpTarget::Token {
                        label: "test-agent".to_owned(),
                    },
                    preset: None,
                    categories: Vec::new(),
                    facets: Vec::new(),
                    places_precision: None,
                    tiles: Some(true),
                }
            )))
        );
        assert!(matches!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--tiles",
                "--no-tiles"
            ])),
            Ok(Command::McpUsage(_))
        ));
        assert!(matches!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--no-tiles"
            ])),
            Ok(Command::McpUsage(_))
        ));
        assert!(matches!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--preset",
                "everyday",
                "--preset",
                "everything"
            ])),
            Ok(Command::McpUsage(_))
        ));
        assert!(matches!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent"
            ])),
            Ok(Command::McpUsage(_))
        ));
        assert!(matches!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "set",
                "--token",
                "test-agent",
                "--preset="
            ])),
            Ok(Command::McpUsage(_))
        ));
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "probe",
                "--token",
                "test-agent",
                "--tool",
                "list_facets",
                "--arguments",
                "{}"
            ])),
            Ok(Command::Mcp(McpCommand::Probe(McpProbeCommand {
                target: McpTarget::Token {
                    label: "test-agent".to_owned()
                },
                tool: "list_facets".to_owned(),
                arguments: "{}".to_owned(),
            })))
        );
        assert_eq!(
            evaluate_args(&args(&[
                "mcp",
                "permission",
                "clear",
                "--token",
                "test-agent"
            ])),
            Ok(Command::Mcp(McpCommand::Permission(
                McpPermissionCommand::Clear {
                    target: McpTarget::Token {
                        label: "test-agent".to_owned(),
                    },
                }
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp"])),
            Ok(Command::McpUsage(McpUsageError(
                "the following arguments are required: connect, service, local-door, status, token, pairing, oauth, permission, activity, probe"
                    .to_owned()
            )))
        );
        // The activity grammar parses without the endpoint feature too; only
        // its implementation is gated.
        assert_eq!(
            evaluate_args(&args(&["mcp", "activity", "--outcome", "refused"])),
            Ok(Command::Mcp(McpCommand::Activity(McpActivityCommand {
                target: None,
                tool: None,
                outcome: Some("refused".to_owned()),
                day_from: None,
                day_to: None,
                limit: DEFAULT_ACTIVITY_LIMIT,
                json: false,
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "activity", "--tool", "get_week"])),
            Ok(Command::Mcp(McpCommand::Activity(McpActivityCommand {
                target: None,
                tool: Some("get_week".to_owned()),
                outcome: None,
                day_from: None,
                day_to: None,
                limit: DEFAULT_ACTIVITY_LIMIT,
                json: false,
            })))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "pairing"])),
            Ok(Command::McpUsage(McpUsageError(
                "the following arguments are required: generate, revoke".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "permission"])),
            Ok(Command::McpUsage(McpUsageError(
                "the following arguments are required: show, set, clear".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "permission", "set"])),
            Ok(Command::McpUsage(McpUsageError(
                "one of --token or --oauth is required".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "oauth"])),
            Ok(Command::McpUsage(McpUsageError(
                "the following arguments are required: list, revoke".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "oauth", "revoke"])),
            Ok(Command::McpUsage(McpUsageError(
                "the following arguments are required: --client-id CLIENT_ID".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "oauth", "revoke", "--client-id", ""])),
            Ok(Command::McpUsage(McpUsageError(
                "expected exactly one --client-id CLIENT_ID argument".to_owned()
            )))
        );
        assert_eq!(
            evaluate_args(&args(&["mcp", "--help"])),
            Ok(Command::McpHelp(MCP_HELP.to_owned()))
        );
    }

    #[test]
    fn mcp_subcommand_help_prints_that_subcommands_usage() {
        let cases: &[(&[&str], &str)] = &[
            (&["mcp", "-h"], "usage: solstone journal mcp [-h]"),
            (&["mcp", "-h", "token"], "usage: solstone journal mcp [-h]"),
            (
                &["mcp", "connect", "-h"],
                "usage: solstone journal mcp connect ",
            ),
            (
                &["mcp", "service", "-h"],
                "usage: solstone journal mcp service ",
            ),
            (
                &["mcp", "local-door", "--help"],
                "usage: solstone journal mcp local-door ",
            ),
            (
                &["mcp", "status", "-h"],
                "usage: solstone journal mcp status ",
            ),
            (
                &["mcp", "token", "-h"],
                "usage: solstone journal mcp token [-h] {",
            ),
            (
                &["mcp", "token", "create", "--help"],
                "usage: solstone journal mcp token create ",
            ),
            (
                &["mcp", "token", "create", "--label", "x", "-h"],
                "usage: solstone journal mcp token create ",
            ),
            (
                &["mcp", "token", "list", "-h"],
                "usage: solstone journal mcp token list ",
            ),
            (
                &["mcp", "token", "revoke", "-h"],
                "usage: solstone journal mcp token revoke ",
            ),
            (
                &["mcp", "pairing", "-h"],
                "usage: solstone journal mcp pairing [-h] {",
            ),
            (
                &["mcp", "pairing", "generate", "-h"],
                "usage: solstone journal mcp pairing generate ",
            ),
            (
                &["mcp", "pairing", "revoke", "-h"],
                "usage: solstone journal mcp pairing revoke ",
            ),
            (
                &["mcp", "oauth", "-h"],
                "usage: solstone journal mcp oauth [-h] {",
            ),
            (
                &["mcp", "oauth", "list", "-h"],
                "usage: solstone journal mcp oauth list ",
            ),
            (
                &["mcp", "oauth", "revoke", "-h"],
                "usage: solstone journal mcp oauth revoke ",
            ),
            (
                &["mcp", "permission", "-h"],
                "usage: solstone journal mcp permission [-h] {",
            ),
            (
                &["mcp", "permission", "show", "-h"],
                "usage: solstone journal mcp permission show ",
            ),
            (
                &["mcp", "permission", "set", "--token", "t", "-h"],
                "usage: solstone journal mcp permission set ",
            ),
            (
                &["mcp", "permission", "clear", "-h"],
                "usage: solstone journal mcp permission clear ",
            ),
            (
                &["mcp", "activity", "--tool", "search", "-h"],
                "usage: solstone journal mcp activity ",
            ),
            (
                &["mcp", "probe", "-h"],
                "usage: solstone journal mcp probe ",
            ),
        ];
        for (argv, prefix) in cases {
            match evaluate_args(&args(argv)) {
                Ok(Command::McpHelp(help)) => {
                    assert!(help.starts_with(prefix), "{argv:?} printed {help:?}");
                }
                other => panic!("{argv:?} parsed as {other:?}"),
            }
        }
    }

    #[test]
    fn backfill_facet_ids_grammar_tests() {
        assert_eq!(
            evaluate_args(&args(&["backfill-facet-ids"])),
            Ok(Command::BackfillFacetIds { commit: false })
        );
        assert_eq!(
            evaluate_args(&args(&["backfill-facet-ids", "--commit"])),
            Ok(Command::BackfillFacetIds { commit: true })
        );
        assert_eq!(
            evaluate_args(&args(&["backfill-facet-ids", "--help"])),
            Ok(Command::BackfillFacetIdsHelp)
        );
        assert_eq!(
            evaluate_args(&args(&["backfill-facet-ids", "--nonsense"])),
            Ok(Command::BackfillFacetIdsUsage)
        );
    }

    #[test]
    fn possible_names_packet_takes_exactly_one_segment_directory() {
        assert_eq!(
            evaluate_args(&args(&["__possible-names-packet", "/j/chronicle/d/s"])),
            Ok(Command::PossibleNamesPacket(PathBuf::from(
                "/j/chronicle/d/s"
            )))
        );
        assert!(evaluate_args(&args(&["__possible-names-packet"])).is_err());
        assert!(evaluate_args(&args(&["__possible-names-packet", "a", "b"])).is_err());
    }

    #[test]
    fn journal_route_inspect_is_hidden_and_accepts_no_arguments() {
        assert_eq!(
            evaluate_args(&args(&["__journal-route-inspect"])),
            Ok(Command::JournalRouteInspect)
        );
        assert!(evaluate_args(&args(&["__journal-route-inspect", "--help"])).is_err());
    }

    #[test]
    fn journal_route_repair_requires_one_lowercase_lock_owner() {
        assert_eq!(
            evaluate_args(&args(&[
                "__journal-route-repair",
                "--route-lock-owner",
                "0123456789abcdef0123456789abcdef",
            ])),
            Ok(Command::JournalRouteRepair {
                lock_owner: "0123456789abcdef0123456789abcdef".to_owned(),
            })
        );
        for invalid in [
            args(&["__journal-route-repair"]),
            args(&[
                "__journal-route-repair",
                "--route-lock-owner",
                "0123456789ABCDEF0123456789ABCDEF",
            ]),
            args(&[
                "__journal-route-repair",
                "--route-lock-owner",
                "0123456789abcdef0123456789abcdef",
                "extra",
            ]),
        ] {
            assert!(evaluate_args(&invalid).is_err());
        }
    }

    #[test]
    fn parser_locale_honors_service_sign_in_and_keeps_other_internal_service_verbs_english() {
        for cmd in [
            &["service", "start"][..],
            &["service", "stop"][..],
            &["service", "restart"][..],
            &["service", "__sign-in", "on"][..],
            &["service", "__sign-in", "off"][..],
            &["service", "__switch", r"C:\Users\o\journal-2"][..],
            &["install-models"][..],
        ] {
            assert_eq!(
                parser_locale_with(&args(cmd), Some("en-XA")),
                "en-XA",
                "{cmd:?}"
            );
            assert_eq!(
                parser_locale_with(&args(cmd), None),
                solstone_core_cli_copy::ENGLISH,
                "{cmd:?}"
            );
        }
        for cmd in [
            &["service", "__app-status"][..],
            &["service", "__stop-for-update"][..],
            &["service", "__restore-update-intent"][..],
        ] {
            assert_eq!(
                parser_locale_with(&args(cmd), Some("en-XA")),
                solstone_core_cli_copy::ENGLISH,
                "{cmd:?}"
            );
        }
    }

    #[test]
    fn mcp_permission_set_help_synopsis_includes_places_precision() {
        let help = mcp_subcommand_help(solstone_core_cli_copy::ENGLISH, &["permission", "set"]);
        let (synopsis, rest) = help
            .split_once("\n\n")
            .expect("mcp permission set help splits into synopsis and body");
        assert!(
            synopsis.contains("(--preset PRESET | --category CATEGORY [--category CATEGORY ...] [--places-precision LEVEL])"),
            "synopsis omitted preset/category alternative group: {synopsis}"
        );
        assert!(
            synopsis.contains("[--tiles | --no-tiles] [--facet FACET ...] | --tiles)"),
            "synopsis omitted tiles flags or standalone --tiles alternative: {synopsis}"
        );
        assert!(
            rest.contains("--places-precision LEVEL"),
            "options omitted --places-precision: {rest}"
        );
        assert!(
            rest.contains("--preset PRESET"),
            "options omitted --preset: {rest}"
        );
        assert!(rest.contains("--tiles"), "options omitted --tiles: {rest}");
        assert!(
            rest.contains("--no-tiles"),
            "options omitted --no-tiles: {rest}"
        );
    }
}
