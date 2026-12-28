#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
#
# `make dev`: run a journal from this checkout on a copy of the fixture journal.
# The copy and its own home folder live under tmp/dev/, so your journal, your
# ~/.config/solstone and the tracked fixtures are left alone.
set -eu

bin=${1:?usage: dev_journal.sh <directory of built binaries>}
root=$(cd "$(dirname "$0")/.." && pwd)
dev=$root/tmp/dev

# The journal keeps a Unix socket inside it, and socket paths are capped.
socket=$dev/journal/health/callosum.sock
limit=108
[ "$(uname -s)" != Darwin ] || limit=104
if [ "$(printf %s "$socket" | wc -c)" -ge "$limit" ]; then
	echo "make dev: this checkout's path is too long. $socket must be under $limit bytes." >&2
	echo "Move the checkout to a shorter path and run it again." >&2
	exit 1
fi

mkdir -p "$dev/home"
# Kept between runs: the first start downloads a speech model into the journal.
[ -d "$dev/journal" ] || cp -R "$root/tests/fixtures/journal" "$dev/journal"

export HOME="$dev/home"
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME
# Any of these would route this run to a journal that's already running.
unset SOLSTONE_JOURNAL_SOCKET SOLSTONE_CONVEY_PORT SOLSTONE_CONVEY_GENERATION
unset SOLSTONE_LOCAL_JOURNAL_ROOT SOLSTONE_LOCAL_CONVEY_PORT
export SOLSTONE_JOURNAL="$dev/journal"
export PATH="$bin:$PATH"

# The supervisor won't start until setup has recorded this checkout in the home
# folder. Everything that would change the machine is skipped.
if ! "$bin/solstone-core-sol" journal setup -y --skip-models --skip-brain \
	--skip-skills --skip-service --skip-wrapper --accept-existing-journal \
	>"$dev/setup.log" 2>&1; then
	# Setup doesn't say which readiness check failed; the doctor does.
	"$bin/solstone" journal doctor --readiness >&2 || true
	cat "$dev/setup.log" >&2
	exit 1
fi

echo "journal: $dev/journal"
echo "web app: http://localhost:<port>, with the port in $dev/journal/health/convey.port"
exec "$bin/solstone-core-sol" journal supervisor 0 --no-daily
