#!/usr/bin/env sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

set -eu

GIT=${GIT:-git}
SCP=${SCP:-scp}
SSH=${SSH:-ssh}
ssh_output_file=
ssh_output_shown=0
packages_raw=${WIN_CI_PACKAGES:-}
test_filter=${WIN_CI_TEST_FILTER:-}
sync_shallow=${WIN_SYNC_SHALLOW:-0}
refs_root=${SOLSTONE_JOURNAL_WIN_REFS_ROOT:-}
owner_account=${SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT:-}

if [ -z "$packages_raw" ]; then
  echo "ERROR: win-host-ci-landing: WIN_CI_PACKAGES is required (comma-separated workspace crate names)" >&2
  exit 1
fi

canonical_packages=$(printf '%s\n' "$packages_raw" | tr ',' '\n' | LC_ALL=C awk '
  {
    if ($0 == "" || $0 !~ /^[a-z0-9][a-z0-9_-]*$/) {
      bad = 1
      exit 1
    }
    seen[$0] = 1
  }
  END {
    if (bad) exit 1
    n = 0
    for (k in seen) keys[++n] = k
    if (n == 0) exit 1
    for (i = 1; i <= n; i++) {
      for (j = i + 1; j <= n; j++) {
        if (keys[j] < keys[i]) {
          t = keys[i]; keys[i] = keys[j]; keys[j] = t
        }
      }
    }
    for (i = 1; i <= n; i++) {
      printf "%s%s", (i > 1 ? "," : ""), keys[i]
    }
  }
') || {
  echo "ERROR: win-host-ci-landing: WIN_CI_PACKAGES must be a comma-separated list of lowercase crate names" >&2
  exit 1
}

if [ -n "$test_filter" ]; then
  if ! printf '%s\n' "$test_filter" | grep -Eq '^[A-Za-z0-9_.:/-]+$'; then
    echo "ERROR: win-host-ci-landing: WIN_CI_TEST_FILTER must match ^[A-Za-z0-9_.:/-]+$" >&2
    exit 1
  fi
fi

case "$sync_shallow" in
  ''|0) sync_shallow=0 ;;
  1) ;;
  *)
    echo "ERROR: win-host-ci-landing: WIN_SYNC_SHALLOW must be unset, empty, 0, or 1" >&2
    exit 1
    ;;
esac

optional_environment=
if [ "$sync_shallow" -eq 1 ]; then
  optional_environment="${optional_environment}\$env:JOURNAL_WIN_CI_SYNC_FORMAT = 'shallow'
"
fi
if [ -n "$test_filter" ]; then
  optional_environment="${optional_environment}\$env:JOURNAL_WIN_CI_TEST_FILTER = '$test_filter'
"
fi
if [ -n "$refs_root" ]; then
  if ! printf '%s\n' "$refs_root" | grep -Eq '^[A-Za-z]:[\\/][A-Za-z0-9_. ()\\/:=-]*$'; then
    echo "ERROR: win-host-ci-landing: SOLSTONE_JOURNAL_WIN_REFS_ROOT must be a safe absolute Windows path" >&2
    exit 1
  fi
  optional_environment="${optional_environment}\$env:SOLSTONE_JOURNAL_WIN_REFS_ROOT = '$refs_root'
"
fi
if [ -n "$owner_account" ]; then
  if ! printf '%s\n' "$owner_account" | grep -Eq '^[A-Za-z0-9_.\\-]+$'; then
    echo "ERROR: win-host-ci-landing: SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT must be a safe local or domain account name" >&2
    exit 1
  fi
  optional_environment="${optional_environment}\$env:SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT = '$owner_account'
"
fi

winbuild_train=${SOLPBC_WINBUILD_TRAIN:-}
train_environment=
if [ -n "$winbuild_train" ]; then
  case "$winbuild_train" in
    *[!ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-]*)
      echo "ERROR: win-host-ci-landing: SOLPBC_WINBUILD_TRAIN must be letters, digits, '.', '_' or '-'" >&2
      exit 1
      ;;
  esac
  train_environment="\$env:SOLPBC_WINBUILD_TRAIN = '$winbuild_train'
"
fi

bootstrap_holder=${SOLPBC_BOOTSTRAP_HOLDER:-${SOLPBC_CI_CALLER:-${EXTRO_SESSION:-${HOPPER_LID:+job:$HOPPER_LID}}}}
if [ -z "$bootstrap_holder" ]; then
  local_user=${USER:-$(id -un 2>/dev/null || printf 'unknown')}
  local_host=$(uname -n 2>/dev/null || printf 'unknown')
  bootstrap_holder="untracked:${local_user}@${local_host}"
fi
case "$bootstrap_holder" in
  *[!ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._:@-]*)
    echo "ERROR: win-host-ci-landing: SOLPBC_BOOTSTRAP_HOLDER must be letters, digits, '.', '_', ':', '@' or '-'" >&2
    exit 1
    ;;
esac
bootstrap_operator_host=${SOLPBC_BOOTSTRAP_OPERATOR_HOST:-${SOLPBC_CI_OPERATOR_HOST:-$(uname -n 2>/dev/null || printf 'unknown')}}
case "$bootstrap_operator_host" in
  ''|*[!ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-]*)
    echo "ERROR: win-host-ci-landing: SOLPBC_BOOTSTRAP_OPERATOR_HOST must be letters, digits, '.', '_' or '-'" >&2
    exit 1
    ;;
esac

host_lock_held=0
sync_lock_held=0

cleanup() {
  original_status=$1
  # Stopping the run signals this script more than once; finish cleaning up.
  trap - EXIT
  trap '' HUP INT TERM
  set +e
  if [ "$sync_lock_held" -eq 1 ] && [ -n "${sync_lock_path:-}" ]; then
    : > "$sync_lock_path"
  fi
  if [ "$host_lock_held" -eq 1 ] && [ -n "${host_lock_path:-}" ]; then
    : > "$host_lock_path"
  fi
  if [ -n "$ssh_output_file" ]; then
    # A run stopped at its time limit still says which tests were red.
    [ "$ssh_output_shown" -eq 1 ] || cat "$ssh_output_file"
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
  case "$candidate" in
    *[!0123456789abcdef]*) return 1 ;;
  esac
}

if ! command -v flock >/dev/null 2>&1; then
  echo "ERROR: win-host-ci-landing: flock is required on the driver host but was not found" >&2
  exit 1
fi

script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo_root=$(CDPATH= cd -- "$script_dir/.." && pwd)
WIN_CI_BINDING_FILE=${WIN_CI_BINDING_FILE:-"$repo_root/target/win-host-ci-source-binding.json"}
cd "$repo_root"

if git_common_dir=$("$GIT" rev-parse --git-common-dir); then
  :
else
  echo "ERROR: win-host-ci-landing: unable to resolve git common directory" >&2
  exit 1
fi
case "$git_common_dir" in
  /*) ;;
  *) git_common_dir=$repo_root/$git_common_dir ;;
esac
if git_common_dir=$(CDPATH= cd -- "$git_common_dir" && pwd); then
  :
else
  echo "ERROR: win-host-ci-landing: unable to resolve git common directory" >&2
  exit 1
fi

case "${WIN_REMOTE_HOST:-}" in
  ''|*[!A-Za-z0-9_.@-]*)
    echo 'ERROR: win-host-ci-landing: WIN_REMOTE_HOST must be a safe user@host value' >&2
    exit 1
    ;;
esac
# Share exact lock filenames and acquisition order with win-host-ci.sh so full
# and landing runs never race on refs/heads/__sjwsync or the same remote host.
host_key=$(printf '%s' "$WIN_REMOTE_HOST" | tr '@' '_')
host_lock_path=$git_common_dir/solstone-journal-win-host-ci.$host_key.lock
sync_lock_path=$git_common_dir/solstone-journal-win-host-ci.lock

if exec 9>>"$host_lock_path"; then
  :
else
  echo "ERROR: win-host-ci-landing: lock file open failed: $host_lock_path" >&2
  exit 1
fi
if flock -n 9; then
  echo "win-host-ci-landing: waiting for lock $host_lock_path"
else
  existing_holder=$(tr '\r\n' '  ' < "$host_lock_path" 2>/dev/null || true)
  echo "win-host-ci-landing: waiting for lock $host_lock_path (held by ${existing_holder:-unknown})"
  flock 9 || { echo "ERROR: win-host-ci-landing: lock acquisition failed: $host_lock_path" >&2; exit 1; }
fi
host_lock_held=1
printf 'holder=%s operator_host=%s pid=%s started=%s\n' \
  "$bootstrap_holder" "$bootstrap_operator_host" "$$" "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" > "$host_lock_path"
echo "win-host-ci-landing: acquired lock $host_lock_path"

if exec 8>>"$sync_lock_path"; then
  :
else
  echo "ERROR: win-host-ci-landing: lock file open failed: $sync_lock_path" >&2
  exit 1
fi
if flock -n 8; then
  echo "win-host-ci-landing: waiting for lock $sync_lock_path"
else
  existing_holder=$(tr '\r\n' '  ' < "$sync_lock_path" 2>/dev/null || true)
  echo "win-host-ci-landing: waiting for lock $sync_lock_path (held by ${existing_holder:-unknown})"
  flock 8 || { echo "ERROR: win-host-ci-landing: lock acquisition failed: $sync_lock_path" >&2; exit 1; }
fi
sync_lock_held=1
printf 'holder=%s operator_host=%s pid=%s started=%s\n' \
  "$bootstrap_holder" "$bootstrap_operator_host" "$$" "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" > "$sync_lock_path"
echo "win-host-ci-landing: acquired lock $sync_lock_path"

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
  echo "ERROR: win-host-ci-landing: sync failed" >&2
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
  echo "ERROR: win-host-ci-landing: local source binding is missing or malformed" >&2
  exit 1
fi

: > "$sync_lock_path"
sync_lock_held=0
flock -u 8
exec 8>&-
echo "win-host-ci-landing: released lock $sync_lock_path"

ssh_output_file=$(mktemp "$repo_root/target/win-host-ci-landing.ssh.XXXXXX") || {
  echo "ERROR: win-host-ci-landing: SSH output file creation failed" >&2
  exit 1
}

remote_command="${optional_environment}${train_environment}\$env:JOURNAL_WIN_CI_MODE = 'landing'
\$env:JOURNAL_WIN_CI_PACKAGES = '$canonical_packages'
\$env:EXPECTED_JOURNAL_COMMIT = '$snapshot_sha'
\$env:EXPECTED_JOURNAL_CARGO_LOCK_SHA256 = '$cargo_lock_sha256'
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
ssh_output_shown=1
if [ "$ssh_status" -ne 0 ]; then
  echo "ERROR: win-host-ci-landing: ssh failed (exit $ssh_status)" >&2
  exit "$ssh_status"
fi

normalized_output=$(awk '{ sub(/\r$/, ""); print }' "$ssh_output_file")

full_ok_count=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_OK:/ { count++ } END { print count + 0 }')
if [ "$full_ok_count" -ne 0 ]; then
  echo "ERROR: win-host-ci-landing: full-gate marker JOURNAL_WIN_CI_OK must never appear in a landing run" >&2
  exit 1
fi

ok_count=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_LANDING_OK:/ { count++ } END { print count + 0 }')
if [ "$ok_count" -ne 1 ]; then
  echo "ERROR: win-host-ci-landing: expected exactly one JOURNAL_WIN_CI_LANDING_OK acknowledgement, found $ok_count" >&2
  exit 1
fi
ok_line=$(printf '%s\n' "$normalized_output" | awk '/^=== JOURNAL_WIN_CI_LANDING_OK:/ { print NR }')

require_single_value_before_ok() {
  key=$1
  expected=$2
  key_count=$(printf '%s\n' "$normalized_output" | awk -v k="$key" 'index($0, k "=") == 1 { count++ } END { print count + 0 }')
  exact_count=$(printf '%s\n' "$normalized_output" | awk -v line="$key=$expected" '$0 == line { count++ } END { print count + 0 }')
  line_no=$(printf '%s\n' "$normalized_output" | awk -v k="$key" 'index($0, k "=") == 1 { print NR }')
  if [ "$key_count" -ne 1 ] || [ "$exact_count" -ne 1 ] || [ "$line_no" -ge "$ok_line" ]; then
    echo "ERROR: win-host-ci-landing: expected exactly one $key=$expected preceding JOURNAL_WIN_CI_LANDING_OK" >&2
    exit 1
  fi
}

require_single_value_before_ok JOURNAL_WIN_CI_HEAD "$snapshot_sha"
require_single_value_before_ok JOURNAL_WIN_CI_CARGO_LOCK_SHA256 "$cargo_lock_sha256"
require_single_value_before_ok JOURNAL_WIN_CI_LANDING_PACKAGES "$canonical_packages"

passed_key_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_LANDING_TESTS_PASSED=/ { count++ } END { print count + 0 }')
passed_line=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_LANDING_TESTS_PASSED=/ { print NR }')
tests_passed=$(printf '%s\n' "$normalized_output" | sed -n 's/^JOURNAL_WIN_CI_LANDING_TESTS_PASSED=//p')
if [ "$passed_key_count" -ne 1 ] || [ "$passed_line" -ge "$ok_line" ] || ! printf '%s\n' "$tests_passed" | grep -Eq '^[1-9][0-9]*$'; then
  echo "ERROR: win-host-ci-landing: expected exactly one positive JOURNAL_WIN_CI_LANDING_TESTS_PASSED preceding JOURNAL_WIN_CI_LANDING_OK" >&2
  exit 1
fi

filter_key_count=$(printf '%s\n' "$normalized_output" | awk '/^JOURNAL_WIN_CI_TEST_FILTER=/ { count++ } END { print count + 0 }')
if [ -n "$test_filter" ]; then
  require_single_value_before_ok JOURNAL_WIN_CI_TEST_FILTER "$test_filter"
  echo "JOURNAL_WIN_HOST_CI_LANDING_VERIFIED commit=$snapshot_sha cargo_lock_sha256=$cargo_lock_sha256 packages=$canonical_packages tests_passed=$tests_passed test_filter=$test_filter"
else
  if [ "$filter_key_count" -ne 0 ]; then
    echo "ERROR: win-host-ci-landing: unexpected JOURNAL_WIN_CI_TEST_FILTER marker in unfiltered landing run" >&2
    exit 1
  fi
  echo "JOURNAL_WIN_HOST_CI_LANDING_VERIFIED commit=$snapshot_sha cargo_lock_sha256=$cargo_lock_sha256 packages=$canonical_packages tests_passed=$tests_passed"
fi
