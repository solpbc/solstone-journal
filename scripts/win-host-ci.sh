#!/usr/bin/env sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

set -eu

GIT=${GIT:-git}
SCP=${SCP:-scp}
SSH=${SSH:-ssh}
ssh_output_file=
cloud_sync_test=${JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST:-}
backup_test=${JOURNAL_WIN_CI_RUN_BACKUP:-0}
backup_restic=${SOLSTONE_NATIVE_RESTIC:-}
backup_rclone=${SOLSTONE_NATIVE_RCLONE:-}
refs_root=${SOLSTONE_JOURNAL_WIN_REFS_ROOT:-}
owner_account=${SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT:-}
sync_shallow=${WIN_SYNC_SHALLOW:-0}
refs_publication=1

case "$sync_shallow" in
  ''|0) sync_shallow=0 ;;
  1) ;;
  *) echo "ERROR: win-host-ci: WIN_SYNC_SHALLOW must be unset, empty, 0, or 1" >&2; exit 1 ;;
esac
sync_format_environment=
if [ "$sync_shallow" -eq 1 ]; then
  sync_format_environment="\$env:JOURNAL_WIN_CI_SYNC_FORMAT = 'shallow'
"
fi

case "$backup_test" in
  '') backup_test=0 ;;
  0|1) ;;
  *) echo "ERROR: win-host-ci: JOURNAL_WIN_CI_RUN_BACKUP must be 0 or 1" >&2; exit 1 ;;
esac
backup_environment="\$env:JOURNAL_WIN_CI_RUN_BACKUP = '$backup_test'"
if [ "$backup_test" -eq 1 ]; then
  for backup_path in "$backup_restic" "$backup_rclone"; do
    case "$backup_path" in
      *'
'*|*"$(printf '\r')"*) echo "ERROR: win-host-ci: backup tool paths must be single-line" >&2; exit 1 ;;
      [A-Za-z]:[\\/]*) ;;
      *) echo "ERROR: win-host-ci: backup tool paths must be absolute Windows paths" >&2; exit 1 ;;
    esac
  done
  # PowerShell single-quoted literals preserve spaces, Unicode and metacharacters.
  backup_restic_literal=$(printf '%s' "$backup_restic" | sed "s/'/''/g")
  backup_rclone_literal=$(printf '%s' "$backup_rclone" | sed "s/'/''/g")
  backup_environment="$backup_environment
\$env:SOLSTONE_NATIVE_RESTIC = '$backup_restic_literal'
\$env:SOLSTONE_NATIVE_RCLONE = '$backup_rclone_literal'"
fi

case "$cloud_sync_test" in
  '') cloud_sync_test=1 ;;
  0|1) ;;
  *)
    echo "ERROR: win-host-ci: JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST must be unset, empty, 0, or 1" >&2
    exit 1
    ;;
esac

if [ -z "$refs_root" ] || ! printf '%s\n' "$refs_root" | grep -Eq '^[A-Za-z]:[\\/][A-Za-z0-9_. ()\\/:=-]*$'; then
  echo "ERROR: win-host-ci: SOLSTONE_JOURNAL_WIN_REFS_ROOT must be a non-blank safe absolute Windows path for mandatory ReFS receipts" >&2
  exit 1
fi

if [ -z "$owner_account" ]; then
  echo "ERROR: win-host-ci: SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT is required" >&2
  exit 1
fi
if ! printf '%s\n' "$owner_account" | grep -Eq '^[A-Za-z0-9_.\\-]+$'; then
  echo "ERROR: win-host-ci: SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT must be a safe local or domain account name" >&2
  exit 1
fi

# A reserved build box admits a release run's commands only when they carry the
# reservation's exact name. Set SOLPBC_WINBUILD_TRAIN on the driver to pass it
# into the remote process; unset or empty, nothing is added. It bypasses the
# reservation only, never another hold.
winbuild_train=${SOLPBC_WINBUILD_TRAIN:-}
train_environment=
if [ -n "$winbuild_train" ]; then
  case "$winbuild_train" in
    *[!ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-]*)
      echo "ERROR: win-host-ci: SOLPBC_WINBUILD_TRAIN must be letters, digits, '.', '_' or '-'" >&2
      exit 1
      ;;
  esac
  train_environment="\$env:SOLPBC_WINBUILD_TRAIN = '$winbuild_train'
"
fi

# Caller metadata for remote build-fence attribution and local lock diagnostics.
# Explicit SOLPBC_BOOTSTRAP_HOLDER wins; otherwise fall back to an ambient
# session/job identifier if present, or an explicit untracked local label.
bootstrap_holder=${SOLPBC_BOOTSTRAP_HOLDER:-${SOLPBC_CI_CALLER:-${EXTRO_SESSION:-${HOPPER_LID:+job:$HOPPER_LID}}}}
if [ -z "$bootstrap_holder" ]; then
  local_user=${USER:-$(id -un 2>/dev/null || printf 'unknown')}
  local_host=$(uname -n 2>/dev/null || printf 'unknown')
  bootstrap_holder="untracked:${local_user}@${local_host}"
fi
case "$bootstrap_holder" in
  *[!ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._:@-]*)
    echo "ERROR: win-host-ci: SOLPBC_BOOTSTRAP_HOLDER must be letters, digits, '.', '_', ':', '@' or '-'" >&2
    exit 1
    ;;
esac
bootstrap_operator_host=${SOLPBC_BOOTSTRAP_OPERATOR_HOST:-${SOLPBC_CI_OPERATOR_HOST:-$(uname -n 2>/dev/null || printf 'unknown')}}
case "$bootstrap_operator_host" in
  ''|*[!ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-]*)
    echo "ERROR: win-host-ci: SOLPBC_BOOTSTRAP_OPERATOR_HOST must be letters, digits, '.', '_' or '-'" >&2
    exit 1
    ;;
esac
host_lock_held=0
sync_lock_held=0

cleanup() {
  original_status=$1
  trap - EXIT HUP INT TERM
  set +e
  if [ "$sync_lock_held" -eq 1 ] && [ -n "${sync_lock_path:-}" ]; then
    : > "$sync_lock_path"
  fi
  if [ "$host_lock_held" -eq 1 ] && [ -n "${host_lock_path:-}" ]; then
    : > "$host_lock_path"
  fi
  if [ -n "$ssh_output_file" ]; then
    rm -f "$ssh_output_file"
  fi
  exit "$original_status"
}

trap 'cleanup $?' EXIT
trap 'cleanup 129' HUP
trap 'cleanup 130' INT
trap 'cleanup 143' TERM

is_lower_hex() {
  candidate=$1
  expected_length=$2
  [ "${#candidate}" -eq "$expected_length" ] || return 1
  # Spelled out: a bracket range such as a-f follows the locale's collation
  # order and can admit uppercase letters.
  case "$candidate" in
    *[!0123456789abcdef]*) return 1 ;;
  esac
}

if ! command -v flock >/dev/null 2>&1; then
  echo "ERROR: win-host-ci: flock is required on the driver host but was not found" >&2
  exit 1
fi

script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo_root=$(CDPATH= cd -- "$script_dir/.." && pwd)
WIN_CI_BINDING_FILE=${WIN_CI_BINDING_FILE:-"$repo_root/target/win-host-ci-source-binding.json"}
cd "$repo_root"

if git_common_dir=$("$GIT" rev-parse --git-common-dir); then
  :
else
  echo "ERROR: win-host-ci: unable to resolve git common directory" >&2
  exit 1
fi
case "$git_common_dir" in
  /*) ;;
  *) git_common_dir=$repo_root/$git_common_dir ;;
esac
if git_common_dir=$(CDPATH= cd -- "$git_common_dir" && pwd); then
  :
else
  echo "ERROR: win-host-ci: unable to resolve git common directory" >&2
  exit 1
fi
# Two locks, each scoped to what it protects. The host lock serializes every
# run against one build host for the whole remote session, because a host keeps
# one build tree and one transferred bundle. The sync lock covers only the local
# work every worktree of this repository shares: the transient
# refs/heads/__sjwsync ref and the bundle made from it. Runs against different
# hosts, such as two disposable VMs, then only share the few seconds of sync.
# Both are taken in this order and nowhere else, so they cannot deadlock.
case "${WIN_REMOTE_HOST:-}" in
  ''|*[!A-Za-z0-9_.@-]*)
    echo 'ERROR: win-host-ci: WIN_REMOTE_HOST must be a safe user@host value' >&2
    exit 1
    ;;
esac
host_key=$(printf '%s' "$WIN_REMOTE_HOST" | tr '@' '_')
host_lock_path=$git_common_dir/solstone-journal-win-host-ci.$host_key.lock
sync_lock_path=$git_common_dir/solstone-journal-win-host-ci.lock

if exec 9>>"$host_lock_path"; then
  :
else
  echo "ERROR: win-host-ci: lock file open failed: $host_lock_path" >&2
  exit 1
fi
if flock -n 9; then
  echo "win-host-ci: waiting for lock $host_lock_path"
else
  existing_holder=$(tr '\r\n' '  ' < "$host_lock_path" 2>/dev/null || true)
  if [ -n "$existing_holder" ]; then
    echo "win-host-ci: waiting for lock $host_lock_path (held by $existing_holder)"
  else
    echo "win-host-ci: waiting for lock $host_lock_path (held by unknown)"
  fi
  if flock 9; then
    :
  else
    echo "ERROR: win-host-ci: lock acquisition failed: $host_lock_path" >&2
    exit 1
  fi
fi
host_lock_held=1
printf 'holder=%s operator_host=%s pid=%s started=%s\n' \
  "$bootstrap_holder" "$bootstrap_operator_host" "$$" "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" > "$host_lock_path"
echo "win-host-ci: acquired lock $host_lock_path"

if exec 8>>"$sync_lock_path"; then
  :
else
  echo "ERROR: win-host-ci: lock file open failed: $sync_lock_path" >&2
  exit 1
fi
if flock -n 8; then
  echo "win-host-ci: waiting for lock $sync_lock_path"
else
  existing_holder=$(tr '\r\n' '  ' < "$sync_lock_path" 2>/dev/null || true)
  if [ -n "$existing_holder" ]; then
    echo "win-host-ci: waiting for lock $sync_lock_path (held by $existing_holder)"
  else
    echo "win-host-ci: waiting for lock $sync_lock_path (held by unknown)"
  fi
  if flock 8; then
    :
  else
    echo "ERROR: win-host-ci: lock acquisition failed: $sync_lock_path" >&2
    exit 1
  fi
fi
sync_lock_held=1
printf 'holder=%s operator_host=%s pid=%s started=%s\n' \
  "$bootstrap_holder" "$bootstrap_operator_host" "$$" "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" > "$sync_lock_path"
echo "win-host-ci: acquired lock $sync_lock_path"

if WIN_REMOTE_HOST="${WIN_REMOTE_HOST:-}" \
  WIN_CI_BINDING_FILE="$WIN_CI_BINDING_FILE" \
  EXPECTED_WIN_COMMIT="${EXPECTED_WIN_COMMIT:-}" \
  WIN_SYNC_SHALLOW="$sync_shallow" \
  GIT="$GIT" \
  SCP="$SCP" \
  sh "$script_dir/sync-win-host.sh"; then
  :
else
  sync_status=$?
  echo "ERROR: win-host-ci: sync failed" >&2
  exit "$sync_status"
fi

binding_valid=1
if [ -f "$WIN_CI_BINDING_FILE" ]; then
  binding_line_count=$(awk 'END { print NR + 0 }' "$WIN_CI_BINDING_FILE")
  schema_line=$(sed -n '2p' "$WIN_CI_BINDING_FILE")
  snapshot_sha=$(sed -n 's/^  "commit": "\([0-9a-f]*\)",$/\1/p' "$WIN_CI_BINDING_FILE")
  cargo_lock_sha256=$(sed -n 's/^  "cargo_lock_sha256": "\([0-9a-f]*\)"$/\1/p' "$WIN_CI_BINDING_FILE")
  [ "$(sed -n '1p' "$WIN_CI_BINDING_FILE")" = "{" ] || binding_valid=0
  [ "$schema_line" = '  "schema": "solstone.journal.win-source-binding.v1",' ] || binding_valid=0
  [ "$(sed -n '5p' "$WIN_CI_BINDING_FILE")" = "}" ] || binding_valid=0
else
  binding_line_count=0
  snapshot_sha=
  cargo_lock_sha256=
  binding_valid=0
fi
if [ "$binding_line_count" -ne 5 ] ||
  ! is_lower_hex "$snapshot_sha" 40 ||
  ! is_lower_hex "$cargo_lock_sha256" 64; then
  binding_valid=0
fi
if [ "$binding_valid" -ne 1 ]; then
  echo "ERROR: win-host-ci: local source binding is missing or malformed; rerun sync-win-host and do not invoke the box until it succeeds" >&2
  exit 1
fi
# The binding is read; nothing local is shared from here on.
: > "$sync_lock_path"
sync_lock_held=0
flock -u 8
exec 8>&-
echo "win-host-ci: released lock $sync_lock_path"

if ssh_output_file=$(mktemp "$repo_root/target/win-host-ci.ssh.XXXXXX"); then
  :
else
  echo "ERROR: win-host-ci: SSH output file creation failed" >&2
  exit 1
fi
remote_command="$sync_format_environment$train_environment\$env:EXPECTED_JOURNAL_COMMIT = '$snapshot_sha'
\$env:EXPECTED_JOURNAL_CARGO_LOCK_SHA256 = '$cargo_lock_sha256'
$backup_environment
\$env:JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST = '$cloud_sync_test'
\$env:SOLSTONE_JOURNAL_WIN_REFS_ROOT = '$refs_root'
\$env:SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT = '$owner_account'
\$env:SOLPBC_BOOTSTRAP_HOLDER = '$bootstrap_holder'
\$env:SOLPBC_BOOTSTRAP_OPERATOR_HOST = '$bootstrap_operator_host'
& 'C:\\sol\\sj-ci.cmd'
exit \$LASTEXITCODE"
if "$SSH" \
  -o ControlMaster=auto \
  -o "ControlPath=/tmp/sj-%r@%h:%p" \
  -o ControlPersist=60s \
  "${WIN_REMOTE_HOST:-}" \
  "$remote_command" >"$ssh_output_file"; then
  ssh_status=0
else
  ssh_status=$?
fi
cat "$ssh_output_file"
if [ "$ssh_status" -ne 0 ]; then
  echo "ERROR: win-host-ci: ssh failed (exit $ssh_status)" >&2
  exit "$ssh_status"
fi

normalized_output=$(awk '{ sub(/\r$/, ""); print }' "$ssh_output_file")
runtime_components_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_RUNTIME_COMPONENTS=executed\/pass$/ { count++ } END { print count + 0 }')
runtime_components_key_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_RUNTIME_COMPONENTS=/ { count++ } END { print count + 0 }')
if [ "$runtime_components_count" -ne 1 ] || [ "$runtime_components_key_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: missing exact runtime component receipt" >&2
  exit 1
fi

ok_count=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_OK:/ { count++ } END { print count + 0 }')
if [ "$ok_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_OK acknowledgement, found $ok_count; rerun the complete box gate" >&2
  exit 1
fi
ok_line=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_OK:/ { print NR }')
runtime_components_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_RUNTIME_COMPONENTS=executed\/pass$/ { print NR }')
if [ "$runtime_components_line" -ge "$ok_line" ]; then
  echo "ERROR: win-host-ci: runtime component receipt must precede completion" >&2
  exit 1
fi

require_native_receipt() {
  receipt_key=$1
  receipt_filesystem=$2
  pass_line="$receipt_key=executed/pass"
  filesystem_line="${receipt_key}_FILESYSTEM=$receipt_filesystem"
  key_count=$(printf '%s\n' "$normalized_output" | awk -v key="$receipt_key" 'index($0, key "=") == 1 { count++ } END { print count + 0 }')
  filesystem_key_count=$(printf '%s\n' "$normalized_output" | awk -v key="${receipt_key}_FILESYSTEM" 'index($0, key "=") == 1 { count++ } END { print count + 0 }')
  pass_count=$(printf '%s\n' "$normalized_output" | awk -v expected="$pass_line" '$0 == expected { count++ } END { print count + 0 }')
  filesystem_count=$(printf '%s\n' "$normalized_output" | awk -v expected="$filesystem_line" '$0 == expected { count++ } END { print count + 0 }')
  pass_position=$(printf '%s\n' "$normalized_output" | awk -v expected="$pass_line" '$0 == expected { print NR }')
  filesystem_position=$(printf '%s\n' "$normalized_output" | awk -v expected="$filesystem_line" '$0 == expected { print NR }')
  if [ "$key_count" -ne 1 ] || [ "$filesystem_key_count" -ne 1 ] || [ "$pass_count" -ne 1 ] || [ "$filesystem_count" -ne 1 ] ||
    [ "$pass_position" -ge "$ok_line" ] || [ "$filesystem_position" -ge "$ok_line" ]; then
    echo "ERROR: win-host-ci: $receipt_key requires exactly one source-originated pass and $receipt_filesystem filesystem marker before JOURNAL_WIN_CI_OK" >&2
    exit 1
  fi
}
require_cortex_namespace_receipts() {
  receipt_token=$1
  receipt_filesystem=$2
  for receipt_category in CREATE_ADMIT WRONG_KIND_REPARSE RETAINED_ROOT RETAINED_HEALTH FAILURE_MAPPING PRESERVATION LOCK; do
    require_native_receipt "JOURNAL_WIN_CI_CORTEX_NAMESPACE_${receipt_token}_${receipt_category}" "$receipt_filesystem"
  done
}
require_platform_receipt() {
  receipt_key=$1
  pass_line="$receipt_key=executed/pass"
  key_count=$(printf '%s\n' "$normalized_output" | awk -v key="$receipt_key" 'index($0, key "=") == 1 { count++ } END { print count + 0 }')
  pass_count=$(printf '%s\n' "$normalized_output" | awk -v expected="$pass_line" '$0 == expected { count++ } END { print count + 0 }')
  pass_position=$(printf '%s\n' "$normalized_output" | awk -v expected="$pass_line" '$0 == expected { print NR }')
  if [ "$key_count" -ne 1 ] || [ "$pass_count" -ne 1 ] || [ "$pass_position" -ge "$ok_line" ]; then
    echo "ERROR: win-host-ci: $receipt_key requires exactly one source-originated pass marker before JOURNAL_WIN_CI_OK" >&2
    exit 1
  fi
}
require_ffmpeg_tool_receipts() {
  for receipt_key in MSYS2_BASE MAKE NASM LLVM; do
    key_count=$(printf '%s\n' "$normalized_output" |
      awk -v key="JOURNAL_WIN_CI_FFMPEG_TOOL_$receipt_key" 'index($0, key "=") == 1 { count++ } END { print count + 0 }')
    digest_count=$(printf '%s\n' "$normalized_output" |
      awk -v key="JOURNAL_WIN_CI_FFMPEG_TOOL_$receipt_key" 'index($0, key "=") == 1 && $0 ~ / sha256=[0-9a-f]{64} size=[0-9]+$/ { count++ } END { print count + 0 }')
    key_position=$(printf '%s\n' "$normalized_output" |
      awk -v key="JOURNAL_WIN_CI_FFMPEG_TOOL_$receipt_key" 'index($0, key "=") == 1 { print NR }')
    if [ "$key_count" -ne 1 ] || [ "$digest_count" -ne 1 ] || [ "$key_position" -ge "$ok_line" ]; then
      echo "ERROR: win-host-ci: JOURNAL_WIN_CI_FFMPEG_TOOL_$receipt_key requires exactly one staged archive identity before JOURNAL_WIN_CI_OK" >&2
      exit 1
    fi
  done
}
require_platform_receipt JOURNAL_WIN_CI_FFMPEG_TOOLS
require_ffmpeg_tool_receipts
require_platform_receipt JOURNAL_WIN_CI_LAUNCH_ENVIRONMENT_PREPARATION
require_platform_receipt JOURNAL_WIN_CI_LAUNCH_PATH_PREPARATION
require_platform_receipt JOURNAL_WIN_CI_JOB_LIST_NO_HANDLE_INHERITANCE
require_platform_receipt JOURNAL_WIN_CI_JOB_PROCESS_OWNER
require_platform_receipt JOURNAL_WIN_CI_JOB_LAST_HANDLE_NEGATIVE
require_platform_receipt JOURNAL_WIN_CI_MANAGED_PROCESS_FACADE
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_PAYLOAD
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_CREATE_ONLY
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_CREATE_ONLY_PROTOCOL
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_INSTALL_FILE
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_INSTALL_FILE_PROTOCOL
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_OPLOG_NAMESPACE
require_platform_receipt JOURNAL_WIN_CI_TARGET_WINDOWS_OPLOG_LIVENESS
if [ "$backup_test" -eq 1 ]; then
  require_platform_receipt JOURNAL_WIN_CI_BACKUP_ROUND_TRIP
  require_platform_receipt JOURNAL_WIN_CI_BACKUP_JOB_CLEANUP
  expected_backup_evidence=executed/pass
else
  expected_backup_evidence=not-run
  if printf '%s\n' "$normalized_output" | grep -Eq '^JOURNAL_WIN_CI_BACKUP_(ROUND_TRIP|JOB_CLEANUP)='; then
    echo "ERROR: win-host-ci: unrequested backup execution receipt" >&2
    exit 1
  fi
fi
backup_evidence_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_BACKUP_EVIDENCE=/ { count++ } END { print count + 0 }')
backup_expected_count=$(printf '%s\n' "$normalized_output" | awk -v value="$expected_backup_evidence" '$0 == "JOURNAL_WIN_CI_BACKUP_EVIDENCE=" value { count++ } END { print count + 0 }')
backup_evidence_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_BACKUP_EVIDENCE=/ { print NR }')
if [ "$backup_evidence_count" -ne 1 ] || [ "$backup_expected_count" -ne 1 ] || [ "$backup_evidence_line" -ge "$ok_line" ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_BACKUP_EVIDENCE=$expected_backup_evidence before JOURNAL_WIN_CI_OK" >&2
  exit 1
fi
require_native_receipt JOURNAL_WIN_CI_NTFS_PUBLICATION NTFS
require_native_receipt JOURNAL_WIN_CI_REFS_PUBLICATION ReFS
require_native_receipt JOURNAL_WIN_CI_CORTEX_USE_NTFS NTFS
require_native_receipt JOURNAL_WIN_CI_CORTEX_USE_REFS ReFS
require_cortex_namespace_receipts NTFS NTFS
require_cortex_namespace_receipts REFS ReFS
require_native_receipt JOURNAL_WIN_CI_NTFS_OPERATIONAL_LOG_DISCOVERY NTFS
require_native_receipt JOURNAL_WIN_CI_REFS_OPERATIONAL_LOG_DISCOVERY ReFS
require_native_receipt JOURNAL_WIN_CI_NTFS_STALE_HEARTBEAT_CLEANUP NTFS
require_native_receipt JOURNAL_WIN_CI_REFS_STALE_HEARTBEAT_CLEANUP ReFS
head_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_HEAD=/ { count++ } END { print count + 0 }')
cargo_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_CARGO_LOCK_SHA256=/ { count++ } END { print count + 0 }')
cloud_evidence_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=/ { count++ } END { print count + 0 }')
ordinary_owner_evidence_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=/ { count++ } END { print count + 0 }')
ordinary_owner_refs_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=/ { count++ } END { print count + 0 }')
refs_publication_evidence_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_REFS_PUBLICATION=/ { count++ } END { print count + 0 }')
refs_publication_filesystem_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_REFS_PUBLICATION_FILESYSTEM=/ { count++ } END { print count + 0 }')
if [ "$cloud_sync_test" -eq 1 ]; then
  expected_cloud_evidence=passed
else
  expected_cloud_evidence=skipped
fi
expected_cloud_evidence_count=$(printf '%s\n' "$normalized_output" | awk -v expected="$expected_cloud_evidence" '$0 == "JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=" expected { count++ } END { print count + 0 }')
ordinary_owner_passed_count=$(printf '%s\n' "$normalized_output" | awk '$0 == "JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=passed" { count++ } END { print count + 0 }')
ordinary_owner_refs_passed_count=$(printf '%s\n' "$normalized_output" | awk '$0 == "JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=passed" { count++ } END { print count + 0 }')
refs_publication_passed_count=$(printf '%s\n' "$normalized_output" | awk '$0 == "JOURNAL_WIN_CI_REFS_PUBLICATION=executed/pass" { count++ } END { print count + 0 }')
refs_publication_refs_count=$(printf '%s\n' "$normalized_output" | awk '$0 == "JOURNAL_WIN_CI_REFS_PUBLICATION_FILESYSTEM=ReFS" { count++ } END { print count + 0 }')
ok_count=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_OK:/ { count++ } END { print count + 0 }')
if [ "$head_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_HEAD line, found $head_count; rerun the box gate for the transferred binding" >&2
  exit 1
fi
if [ "$cargo_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_CARGO_LOCK_SHA256 line, found $cargo_count; rerun the box gate for the transferred binding" >&2
  exit 1
fi
if [ "$cloud_evidence_count" -ne 1 ] || [ "$expected_cloud_evidence_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=$expected_cloud_evidence line, found $cloud_evidence_count evidence-key lines and $expected_cloud_evidence_count exact matches; rerun the complete box gate" >&2
  exit 1
fi
if [ "$ordinary_owner_evidence_count" -ne 1 ] || [ "$ordinary_owner_passed_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=passed line, found $ordinary_owner_evidence_count evidence-key lines and $ordinary_owner_passed_count exact matches; rerun the complete box gate" >&2
  exit 1
fi
if [ "$refs_publication" -eq 1 ]; then
  if [ "$ordinary_owner_refs_count" -ne 1 ] || [ "$ordinary_owner_refs_passed_count" -ne 1 ] ||
    [ "$refs_publication_evidence_count" -ne 1 ] || [ "$refs_publication_passed_count" -ne 1 ] ||
    [ "$refs_publication_filesystem_count" -ne 1 ] || [ "$refs_publication_refs_count" -ne 1 ]; then
    echo "ERROR: win-host-ci: required ReFS publication receipt needs exactly one ordinary-owner, publication, and runtime filesystem marker; rerun the complete box gate" >&2
    exit 1
  fi
elif [ "$refs_publication_evidence_count" -ne 0 ] || [ "$refs_publication_filesystem_count" -ne 0 ]; then
  echo "ERROR: win-host-ci: unrequested ReFS publication receipt must not emit publication markers; rerun the complete box gate" >&2
  exit 1
fi
if [ "$refs_publication" -eq 1 ]; then
  refs_publication_evidence=$(printf '%s\n' "$normalized_output" | sed -n 's/^JOURNAL_WIN_CI_REFS_PUBLICATION=//p')
  refs_publication_filesystem=$(printf '%s\n' "$normalized_output" | sed -n 's/^JOURNAL_WIN_CI_REFS_PUBLICATION_FILESYSTEM=//p')
fi
if [ "$ok_count" -ne 1 ]; then
  echo "ERROR: win-host-ci: expected exactly one JOURNAL_WIN_CI_OK acknowledgement, found $ok_count; rerun the complete box gate" >&2
  exit 1
fi

remote_head=$(printf '%s\n' "$normalized_output" | sed -n 's/^JOURNAL_WIN_CI_HEAD=//p')
remote_cargo_lock_sha256=$(printf '%s\n' "$normalized_output" | sed -n 's/^JOURNAL_WIN_CI_CARGO_LOCK_SHA256=//p')
if [ "$remote_head" != "$snapshot_sha" ]; then
  echo "ERROR: win-host-ci: remote HEAD mismatch: expected $snapshot_sha, actual $remote_head; restore the transferred snapshot and rerun" >&2
  exit 1
fi
if [ "$remote_cargo_lock_sha256" != "$cargo_lock_sha256" ]; then
  echo "ERROR: win-host-ci: remote Cargo.lock SHA-256 mismatch: expected $cargo_lock_sha256, actual $remote_cargo_lock_sha256; restore the transferred lockfile and rerun" >&2
  exit 1
fi

head_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_HEAD=/ { print NR }')
cargo_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_CARGO_LOCK_SHA256=/ { print NR }')
cloud_evidence_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=/ { print NR }')
ordinary_owner_evidence_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=/ { print NR }')
ordinary_owner_refs_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=/ { print NR }')
refs_publication_evidence_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_REFS_PUBLICATION=/ { print NR }')
refs_publication_filesystem_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_REFS_PUBLICATION_FILESYSTEM=/ { print NR }')
ok_line=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_OK:/ { print NR }')
if [ "$head_line" -ge "$ok_line" ] ||
  [ "$cargo_line" -ge "$ok_line" ] ||
  [ "$cloud_evidence_line" -ge "$ok_line" ] ||
  [ "$ordinary_owner_evidence_line" -ge "$ok_line" ]; then
  echo "ERROR: win-host-ci: source-binding, Cloud Files, and ordinary-owner evidence acknowledgements must precede JOURNAL_WIN_CI_OK; rerun the current box gate" >&2
  exit 1
fi
if [ "$refs_publication" -eq 1 ]; then
  if [ "$ordinary_owner_refs_line" -ge "$ok_line" ] ||
    [ "$refs_publication_evidence_line" -ge "$ok_line" ] ||
    [ "$refs_publication_filesystem_line" -ge "$ok_line" ]; then
    echo "ERROR: win-host-ci: required ReFS publication receipt acknowledgements must precede JOURNAL_WIN_CI_OK; rerun the current box gate" >&2
    exit 1
  fi
fi

echo "JOURNAL_WIN_HOST_CI_VERIFIED commit=$snapshot_sha cargo_lock_sha256=$cargo_lock_sha256 cloud_sync_evidence=$expected_cloud_evidence backup_evidence=$expected_backup_evidence ordinary_owner_evidence=passed ffmpeg_build_toolchain=executed/pass runtime_components=executed/pass launch_environment_preparation=executed/pass launch_path_preparation=executed/pass job_list_no_handle_inheritance=executed/pass job_process_owner=executed/pass job_last_handle_negative=executed/pass managed_process_facade=executed/pass windows_payload=executed/pass windows_create_only=executed/pass windows_create_only_protocol=executed/pass windows_install_file=executed/pass windows_install_file_protocol=executed/pass windows_oplog_namespace=executed/pass windows_oplog_liveness=executed/pass ntfs_publication=executed/pass refs_publication=executed/pass ntfs_cortex_use=executed/pass refs_cortex_use=executed/pass ntfs_operational_log_discovery=executed/pass refs_operational_log_discovery=executed/pass ntfs_stale_heartbeat_cleanup=executed/pass refs_stale_heartbeat_cleanup=executed/pass"
