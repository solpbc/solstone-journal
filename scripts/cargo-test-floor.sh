#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

# Run `cargo test` with the given arguments and fail when it executed no test.
#
# A filter that matches nothing makes Cargo print `0 passed; 0 failed` and exit
# 0, so a targeted run can read green without running the test it was meant to.
# The usual causes here are a module behind the crate's `full-tests` feature
# and an `--exact` filter that leaves out the module path. This wrapper keeps Cargo's own
# exit status when Cargo fails, and otherwise exits 1 unless at least one test
# passed or failed. Ignored tests do not count as executed.
#
#   scripts/cargo-test-floor.sh --manifest-path core/Cargo.toml -p <package> \
#       [--features full-tests] -- <filter>
set -u

if [ "$#" -eq 0 ]; then
	echo "usage: $0 <cargo test arguments>" >&2
	exit 2
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/cargo-test-floor.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT
log="$work/log"
status="$work/status"

# Stream the run as it happens. The status comes back through a file because a
# pipeline reports the status of its last command, not Cargo's.
{
	cargo test "$@" 2>&1
	echo "$?" >"$status"
} | tee "$log"

rc=$(cat "$status" 2>/dev/null || echo 2)
if [ "$rc" -ne 0 ]; then
	exit "$rc"
fi

executed=0
filtered=0
summaries=$(sed -n 's/^test result: [^.]*\. \([0-9]*\) passed; \([0-9]*\) failed; [0-9]* ignored; [0-9]* measured; \([0-9]*\) filtered out.*/\1 \2 \3/p' "$log")
while read -r passed failed out; do
	[ -n "$passed" ] || continue
	executed=$((executed + passed + failed))
	filtered=$((filtered + out))
done <<EOF
$summaries
EOF

if [ "$executed" -eq 0 ]; then
	{
		echo
		echo "cargo-test-floor: FAIL: cargo test exited 0 but executed 0 tests ($filtered filtered out)."
		echo "  If the test sits behind the crate's full-tests feature, add --features full-tests"
		echo "  (and test-hooks where the crate's package suite in core/ci/suites.toml names it)."
		echo "  A filter is a substring of the full test path (module::test); with --exact it must be the whole path."
	} >&2
	exit 1
fi
echo "cargo-test-floor: executed $executed tests."
