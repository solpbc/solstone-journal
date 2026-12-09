#!/usr/bin/env sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

set -eu

GIT=${GIT:-git}
SCP=${SCP:-scp}
WIN_SYNC_SHALLOW=${WIN_SYNC_SHALLOW:-0}

phase=initialize
snapshot_sha=
cargo_lock_sha256=
did_create_sync_ref=0
bundle_file=
tar_file=
bare_dir=
binding_temp_file=
cargo_lock_temp_file=
status_temp_file=

case "$WIN_SYNC_SHALLOW" in
  ''|0) WIN_SYNC_SHALLOW=0 ;;
  1) ;;
  *)
    echo "ERROR: sync-win-host: WIN_SYNC_SHALLOW must be unset, empty, 0, or 1" >&2
    exit 1
    ;;
esac

cleanup() {
  original_status=$1
  trap - EXIT HUP INT TERM
  set +e

  if [ "$did_create_sync_ref" -eq 1 ]; then
    if ! "$GIT" update-ref -d refs/heads/__sjwsync "$snapshot_sha"; then
      echo "WARNING: sync-win-host: cleanup failed for refs/heads/__sjwsync; preserving $phase exit $original_status" >&2
    fi
  fi
  for cleanup_file in \
    "$bundle_file" \
    "$tar_file" \
    "$binding_temp_file" \
    "$cargo_lock_temp_file" \
    "$status_temp_file"
  do
    if [ -n "$cleanup_file" ] && ! rm -f "$cleanup_file"; then
      echo "WARNING: sync-win-host: cleanup failed for $cleanup_file; preserving $phase exit $original_status" >&2
    fi
  done
  if [ -n "$bare_dir" ] && ! rm -rf "$bare_dir"; then
    echo "WARNING: sync-win-host: cleanup failed for $bare_dir; preserving $phase exit $original_status" >&2
  fi

  exit "$original_status"
}

trap 'cleanup $?' EXIT
trap 'cleanup 129' HUP
trap 'cleanup 130' INT
trap 'cleanup 143' TERM

fail_phase() {
  failed_phase=$1
  failed_status=$2
  echo "ERROR: sync-win-host: $failed_phase failed" >&2
  if [ "$failed_status" -eq 0 ]; then
    exit 1
  fi
  exit "$failed_status"
}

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

path_to_file_uri() {
  printf 'file://'
  printf '%s' "$1" | od -An -tx1 -v | LC_ALL=C awk '
    BEGIN {
      chars = "0123456789abcdef"
      for (i = 0; i < 16; i++) hex[substr(chars, i + 1, 1)] = i
    }
    {
      for (i = 1; i <= NF; i++) {
        h = tolower($i)
        v = hex[substr(h, 1, 1)] * 16 + hex[substr(h, 2, 1)]
        if (v == 45 || v == 46 || v == 47 || v == 95 || v == 126 ||
            (v >= 48 && v <= 57) || (v >= 65 && v <= 90) || (v >= 97 && v <= 122)) {
          printf "%c", v
        } else {
          printf "%%%s", toupper(h)
        }
      }
    }
  '
}

if script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd) &&
  repo_root=$(CDPATH= cd -- "$script_dir/.." && pwd); then
  :
else
  fail_phase "$phase" "$?"
fi
WIN_CI_BINDING_FILE=${WIN_CI_BINDING_FILE:-"$repo_root/target/win-host-ci-source-binding.json"}
binding_dir=$(dirname -- "$WIN_CI_BINDING_FILE")

if [ -z "${WIN_REMOTE_HOST:-}" ]; then
  echo "WIN_REMOTE_HOST is required" >&2
  fail_phase "$phase" 1
fi
if mkdir -p "$repo_root/target" "$binding_dir" && rm -f "$WIN_CI_BINDING_FILE"; then
  :
else
  fail_phase "$phase" "$?"
fi
cd "$repo_root"

phase=guard
if GIT="$GIT" sh "$script_dir/check-win-sync-tree.sh"; then
  :
else
  fail_phase "$phase" "$?"
fi

phase=resolve-sha
if [ -n "${EXPECTED_WIN_COMMIT:-}" ]; then
  if ! is_lower_hex "$EXPECTED_WIN_COMMIT" 40; then
    echo "ERROR: sync-win-host: EXPECTED_WIN_COMMIT must be the full lowercase 40-hex commit; correct it and retry" >&2
    fail_phase "$phase" 1
  fi
  if status_temp_file=$(mktemp "$repo_root/target/win-host-ci.status.XXXXXX") &&
    "$GIT" status --porcelain=v1 -z --untracked-files=all --ignore-submodules=none >"$status_temp_file"; then
    :
  else
    fail_phase "$phase" "$?"
  fi
  if [ -s "$status_temp_file" ]; then
    echo "ERROR: sync-win-host: pinned mode refuses a synthetic or dirty snapshot; restore a clean checkout at EXPECTED_WIN_COMMIT and retry" >&2
    fail_phase "$phase" 1
  fi
  if snapshot_sha=$("$GIT" rev-parse HEAD); then
    :
  else
    fail_phase "$phase" "$?"
  fi
  if [ "$snapshot_sha" != "$EXPECTED_WIN_COMMIT" ]; then
    echo "ERROR: sync-win-host: HEAD does not equal EXPECTED_WIN_COMMIT; check out the exact commit and retry" >&2
    fail_phase "$phase" 1
  fi
else
  if snapshot_sha=$("$GIT" stash create); then
    :
  else
    fail_phase "$phase" "$?"
  fi
  if [ -z "$snapshot_sha" ]; then
    if snapshot_sha=$("$GIT" rev-parse HEAD); then
      :
    else
      fail_phase "$phase" "$?"
    fi
  fi
fi
if ! is_lower_hex "$snapshot_sha" 40; then
  echo "ERROR: sync-win-host: snapshot commit is not full lowercase 40-hex; repair the local Git checkout and retry" >&2
  fail_phase "$phase" 1
fi

phase=resolve-binding
if cargo_lock_temp_file=$(mktemp "$repo_root/target/win-host-ci.cargo-lock.XXXXXX") &&
  "$GIT" show "$snapshot_sha:core/Cargo.lock" >"$cargo_lock_temp_file"; then
  :
else
  echo "ERROR: sync-win-host: exact snapshot core/Cargo.lock is unavailable; restore the tracked lockfile and retry" >&2
  fail_phase "$phase" "$?"
fi
if cargo_lock_sha256=$(sha256sum "$cargo_lock_temp_file" | awk '{ print $1 }'); then
  :
else
  fail_phase "$phase" "$?"
fi
if ! is_lower_hex "$cargo_lock_sha256" 64; then
  echo "ERROR: sync-win-host: snapshot Cargo.lock digest is not lowercase SHA-256; repair sha256sum and retry" >&2
  fail_phase "$phase" 1
fi

phase=create-temp-ref
if "$GIT" update-ref refs/heads/__sjwsync "$snapshot_sha" ""; then
  did_create_sync_ref=1
else
  fail_phase "$phase" "$?"
fi

if [ "$WIN_SYNC_SHALLOW" -eq 1 ]; then
  phase=create-shallow
  if bare_dir=$(mktemp -d "$repo_root/target/win-host-ci.shallow-bare.XXXXXX") &&
    repo_uri=$(path_to_file_uri "$repo_root") &&
    "$GIT" init --quiet --bare "$bare_dir" &&
    "$GIT" -C "$bare_dir" fetch --quiet --no-tags --depth=1 "$repo_uri" "refs/heads/__sjwsync:refs/heads/__sjwsync" &&
    "$GIT" -C "$bare_dir" symbolic-ref HEAD refs/heads/__sjwsync; then
    :
  else
    fail_phase "$phase" "$?"
  fi

  phase=verify-shallow
  if shallow_head=$("$GIT" -C "$bare_dir" rev-parse refs/heads/__sjwsync) &&
    shallow_tags=$("$GIT" -C "$bare_dir" tag -l) &&
    shallow_lock_sha=$("$GIT" -C "$bare_dir" show "$snapshot_sha:core/Cargo.lock" | sha256sum | awk '{ print $1 }'); then
    :
  else
    fail_phase "$phase" "$?"
  fi
  if [ "$shallow_head" != "$snapshot_sha" ] || [ -n "$shallow_tags" ] || [ "$shallow_lock_sha" != "$cargo_lock_sha256" ]; then
    fail_phase "$phase" 1
  fi

  phase=pack-shallow
  if tar_file=$(mktemp "$repo_root/target/win-host-ci.shallow.tar.XXXXXX") &&
    tar -cf "$tar_file" -C "$bare_dir" .; then
    :
  else
    fail_phase "$phase" "$?"
  fi
  rm -rf "$bare_dir"
  bare_dir=
  transfer_file=$tar_file
  remote_artifact=sjbuild.shallow.tar
else
  phase=create-bundle
  if bundle_file=$(mktemp "$repo_root/target/win-host-ci.bundle.XXXXXX") &&
    "$GIT" bundle create "$bundle_file" refs/heads/__sjwsync; then
    :
  else
    fail_phase "$phase" "$?"
  fi

  phase=verify-bundle
  if "$GIT" bundle verify "$bundle_file"; then
    :
  else
    fail_phase "$phase" "$?"
  fi
  if bundle_heads=$("$GIT" bundle list-heads "$bundle_file"); then
    :
  else
    fail_phase "$phase" "$?"
  fi
  if [ "$bundle_heads" != "$snapshot_sha refs/heads/__sjwsync" ]; then
    fail_phase "$phase" 1
  fi
  transfer_file=$bundle_file
  remote_artifact=sjbuild.bundle
fi

phase=delete-temp-ref
if "$GIT" update-ref -d refs/heads/__sjwsync "$snapshot_sha"; then
  did_create_sync_ref=0
else
  fail_phase "$phase" "$?"
fi

phase=materialize-binding
if binding_temp_file=$(mktemp "$binding_dir/.win-host-ci-source-binding.json.XXXXXX") &&
  printf '{\n  "schema": "solstone.journal.win-source-binding.v1",\n  "commit": "%s",\n  "cargo_lock_sha256": "%s"\n}\n' \
    "$snapshot_sha" \
    "$cargo_lock_sha256" >"$binding_temp_file"; then
  :
else
  fail_phase "$phase" "$?"
fi

phase=write-binding
if mv "$binding_temp_file" "$WIN_CI_BINDING_FILE"; then
  binding_temp_file=
else
  fail_phase "$phase" "$?"
fi

phase=scp
if "$SCP" \
  -o ControlMaster=auto \
  -o "ControlPath=/tmp/sj-%r@%h:%p" \
  -o ControlPersist=60s \
  "$transfer_file" \
  "$WIN_REMOTE_HOST:$remote_artifact"; then
  :
else
  fail_phase "$phase" "$?"
fi

phase=scp-binding
if "$SCP" \
  -o ControlMaster=auto \
  -o "ControlPath=/tmp/sj-%r@%h:%p" \
  -o ControlPersist=60s \
  "$WIN_CI_BINDING_FILE" \
  "$WIN_REMOTE_HOST:journal-win-host-ci-source-binding.json"; then
  :
else
  fail_phase "$phase" "$?"
fi

phase=success
if [ "$WIN_SYNC_SHALLOW" -eq 1 ]; then
  echo "SYNC_WIN_HOST_OK commit=$snapshot_sha cargo_lock_sha256=$cargo_lock_sha256 remote=$remote_artifact binding=journal-win-host-ci-source-binding.json format=shallow"
else
  echo "SYNC_WIN_HOST_OK commit=$snapshot_sha cargo_lock_sha256=$cargo_lock_sha256 remote=$remote_artifact binding=journal-win-host-ci-source-binding.json"
fi
