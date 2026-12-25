#!/usr/bin/env bash
# A journal installed over SSH keeps running after its owner logs out, and starts
# after a restart with nobody logged in. See README.md.
#
# Usage:
#   ./run-after-logout.sh new       # setup turns lingering on
#   ./run-after-logout.sh refused   # the system doesn't let the account choose:
#                                   # setup succeeds and prints a command that works
#   ./run-after-logout.sh existing  # PREVIOUS_DIST_DIR's journal, then an update:
#                                   # the account's setting stays, and its owner is told
#
# Environment: IMAGE, TEST_USER, CONTAINER_ENGINE and SOLSTONE_DIST_DIR as in run-test.sh.

set -euo pipefail

mode="${1:-new}"
IMAGE="${IMAGE:-solstone-systemd-test:after-logout}"
TEST_USER="${TEST_USER:-solstone}"
CONTAINER_ENGINE="${CONTAINER_ENGINE:-docker}"
CONTAINER="${CONTAINER:-solstone-after-logout-$mode}"
SOLSTONE_DIST_DIR="${SOLSTONE_DIST_DIR:-}"
PREVIOUS_DIST_DIR="${PREVIOUS_DIST_DIR:-}"
PORT=5015
# systemd waits 10 s after the last logout before it stops an account's services.
LOGOUT_SECONDS=20

die() { printf 'error: %s\n' "$*" >&2; exit 2; }
fail() { printf 'FAIL (%s): %s\n' "$mode" "$*" >&2; exit 1; }
log() { printf '[%s] %s\n' "$(date -u +%H:%M:%S)" "$*" >&2; }

case "$mode" in
    new|refused|existing) ;;
    *) die "unknown mode: $mode (expected: new | refused | existing)" ;;
esac
mounts=()
add_packages() {
    compgen -G "$1/solstone-journal-*-linux-x86_64.deb" >/dev/null || die "no .deb under $1"
    mounts+=(-v "$(realpath "$1"):$2:ro,z")
}
[ -n "$SOLSTONE_DIST_DIR" ] || die "SOLSTONE_DIST_DIR is required"
add_packages "$SOLSTONE_DIST_DIR" /artifacts
if [ "$mode" = existing ]; then
    [ -n "$PREVIOUS_DIST_DIR" ] || die "PREVIOUS_DIST_DIR is required"
    add_packages "$PREVIOUS_DIST_DIR" /previous
fi
flags=(--privileged --tmpfs /run --tmpfs /run/lock)
if [ "$CONTAINER_ENGINE" = podman ]; then
    flags=(--privileged --systemd=always)
fi

engine() { "$CONTAINER_ENGINE" "$@"; }
# As root, with no login session for the owner.
inside() { engine exec "$CONTAINER" "$@"; }
# As the owner, in a login that ends when the command does.
owner() {
    inside ssh -o StrictHostKeyChecking=no -o LogLevel=ERROR -o BatchMode=yes \
        "$TEST_USER@localhost" "$@"
}
cleanup() { engine rm -fv "$CONTAINER" >/dev/null 2>&1 || true; }
trap cleanup EXIT

boot() {
    for _ in $(seq 60); do
        case "$(inside systemctl is-system-running 2>/dev/null || true)" in
            running|degraded) inside systemctl start ssh && return ;;
        esac
        sleep 1
    done
    fail "the container never finished starting"
}
install_package() {
    inside sh -c "apt-get update -qq && apt-get install -y -qq $1/solstone-journal-*-linux-x86_64.deb" >/dev/null
}
lingering() { inside sh -c "test -e /var/lib/systemd/linger/$TEST_USER && echo yes || echo no"; }
answers() { inside curl -s -o /dev/null --max-time 5 "http://localhost:$PORT/"; }
expect_running() {
    for _ in $(seq 60); do
        if answers; then
            [ -z "$(inside loginctl list-sessions --no-legend)" ] || fail "somebody is still logged in"
            log "$1: running"
            return
        fi
        sleep 1
    done
    fail "$1: the journal isn't running"
}
log_out() {
    for _ in $(seq 30); do
        [ -n "$(inside loginctl list-sessions --no-legend)" ] || break
        sleep 1
    done
    sleep "$LOGOUT_SECONDS"
}
# Runs setup and prints what it said.
setup() {
    local said
    said=$(owner "solstone journal setup -y --skip-models --skip-skills") || fail "setup failed: $said"
    printf '%s\n' "$said"
}

engine rm -fv "$CONTAINER" >/dev/null 2>&1 || true
engine run -d --name "$CONTAINER" "${flags[@]}" "${mounts[@]}" "$IMAGE" >/dev/null
boot
[ "$(lingering)" = no ] || fail "lingering was already on"

case "$mode" in
    new)
        install_package /artifacts
        setup >/dev/null
        ;;
    refused)
        inside systemctl mask --now polkit.service
        install_package /artifacts
        output=$(setup)
        [ "$(lingering)" = no ] || fail "the system allowed it, so this proved nothing"
        command=$(grep -o 'sudo loginctl enable-linger [^ ]*' <<<"$output" | tail -1) \
            || fail "setup didn't say how to keep the journal running"
        log "running what setup printed: $command"
        owner "$command"
        ;;
    existing)
        install_package /previous
        setup >/dev/null
        log_out
        ! answers || fail "the earlier journal kept running, so this proved nothing"
        install_package /artifacts
        for told in "$(setup)" "$(owner 'solstone journal service status' || true)"; do
            grep -q 'sudo loginctl enable-linger' <<<"$told" || fail "its owner wasn't told"
        done
        [ "$(lingering)" = no ] || fail "an update changed the account's setting"
        log "after-logout $mode: PASS"
        exit 0
        ;;
esac

log_out
expect_running "after logging out"
engine restart "$CONTAINER" >/dev/null
boot
expect_running "after a restart, with nobody logged in"
log "after-logout $mode: PASS"
