#!/bin/sh
# shellcheck disable=SC2015,SC2016,SC2317
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
#
# POSIX bootstrap: detect → fetch → verify → extract → flip current → profile.
# Named refusals are the contract surface; keep them in sync with
# solstone-core-distribution ArchiveEscape plus the install-only names below.
#
# ARCHIVE_REFUSALS:
#   archive-absolute-path
#   archive-parent-traversal
#   archive-symlink-escape
#   archive-hardlink-escape
#   archive-symlink-then-child
# INSTALL_REFUSALS:
#   unsupported-platform
#   origin-refused
#   fetcher-missing
#   tmpdir-unusable
#   digest-mismatch
#   release-invalid
#   version-mismatch
#   installer-outdated
#   lane-invalid
#   latest-invalid
#   verifier-missing
#   signature-invalid
#   receipt-invalid
#   receipt-schema-unsupported
#   route-busy
#   route-unknown
#   package-route
#   upgrade-not-installed
#   lane-unknown
#   setup-failed
#   downgrade-epoch
#   downgrade-window
#   version-order-unknown
#   retention-policy-unsupported
#   prune-unsafe
#   role-invalid
#   role-conflict
#   transaction-policy-conflict
#   compatibility-unknown
#   candidate-invalid
#   glibc-too-old
#   cxx-runtime-missing
#   cxx-runtime-too-old
#   runtime-library-missing
#   libc-undetermined
#   standalone-retired
#   downgrade-refused
#   pq-invalid-args
#   pq-verifier-missing
#   pq-verification-failed

set -eu

PRODUCT=solstone-journal
ORIGIN_HOST=updates.solstone.app
MAX_HOPS=5
PROFILE_BEGIN="# BEGIN solstone-journal PATH"
PROFILE_END="# END solstone-journal PATH"
MINISIGN_KEY_ID=B44073BF49E0D944
MINISIGN_PUBLIC_KEY=RWRE2eBJv3NAtN0mF5+kqygYyP/ocYNw1Ng9yJhAKgyTflNV9NabMMjq
RECEIPT_SCHEMA_VERSION=1
SUPPORTED_UPGRADE_EPOCH=journal-v2
SUPPORTED_RETENTION_WINDOW=3
# shellcheck disable=SC2034
SUPPORTED_STATE_READER_MIN=1.0.0
# This installer script's own revision — bump it when install.sh changes in a
# way that would behave incorrectly against a release requiring the fix.
# Invariant: a promoted release's min_bootstrap_revision must never exceed the
# BOOTSTRAP_REVISION of the installer live at https://solstone.app/install.sh
# at promotion time (solstone-core-distribution's inspect.rs::MIN_BOOTSTRAP_REVISION
# mirrors this floor).
BOOTSTRAP_REVISION=6
BOOTSTRAP_CONTRACT_VERSION=2
# Read by the platform installer before delegating a skipped tree recovery.
# shellcheck disable=SC2034
BOOTSTRAP_RECOVERS_SKIPPED=1
# Read by the platform installer before it takes over a journal this script
# installed by itself: the journal it delivers finds that journal's own prefix
# on the platform's receipt when solstone update runs.
# shellcheck disable=SC2034
BOOTSTRAP_PLATFORM_TAKEOVER=1

refuse() {
	_name=$1
	shift
	if [ "$#" -gt 0 ]; then
		_detail=$*
		[ -z "${REFUSAL_HINT:-}" ] || _detail="${_detail}; ${REFUSAL_HINT}"
		printf '%s\n' "${_name}: ${_detail}" >&2
	elif [ -n "${REFUSAL_HINT:-}" ]; then
		printf '%s\n' "${_name}: ${REFUSAL_HINT}" >&2
	else
		printf '%s\n' "${_name}" >&2
	fi
	exit 2
}

usage() {
	printf '%s\n' "usage: install.sh [--prefix DIR] [--version VER] [--lane LANE] [--origin URL] [--archive FILE] [--sha256 FILE] [--release FILE] [--manifest FILE] [--minisig FILE] [--upgrade] [--prune] [--no-path] [--role ROLE] [--no-start]"
}

PREFIX=
PREFIX_EXPLICIT=0
VERSION=
LANE=release
LANE_EXPLICIT=0
ORIGIN=
ORIGIN_EXPLICIT=0
ARCHIVE=
SHA256_FILE=
RELEASE_FILE=
MANIFEST_FILE=
MINISIG_FILE=
UPGRADE=0
PRUNE=0
PROFILE_WRITTEN=
PROFILE_RC=0
NO_PATH=0
ROLE=journal
ROLE_EXPLICIT=0
NO_START=0
PQ_VERIFIER=
PQ_TRUST=
PQ_OFFER=
PQ_STATE_DIR=
PQ_EXPLICIT_SEEN=0
PQ_REQUIRED=0
PQ_DD_IFLAGS_SUPPORTED=unknown
TRUSTED_ROOT_PATH="/usr/sbin:/usr/bin:/sbin:/bin"
TRUSTED_ROOT_LOCAL_MINISIGN="/usr/local/bin/minisign"
MINISIGN_MODE=cli
MINISIGN_FROM_ROOT_LOCAL=0
MINISIGN_ROOT_LOCAL_REJECTED=0
INSTALLED_LANE=
INSTALLED_ORIGIN=
INSTALLED_BOOTSTRAP_REV=0
INSTALLED_MIN_BOOTSTRAP_REV=0
INSTALLED_ARCHIVE_SHA256=
INSTALLED_ROLE=journal
INSTALLED_JOURNAL_STATE=unknown
INSTALLED_SERVICE_POLICY=start
INSTALLED_SETUP_STATUS=pending
INSTALLED_SIGNATURE=unknown
INSTALLED_PQ_VERIFIED=unknown
INSTALLED_STATE_READER_MIN=
INSTALLED_STATE_READER_MAX=
RELEASE_MIN_BOOTSTRAP=0
RELEASE_STATE_READER_MIN=
RELEASE_STATE_READER_MAX=
WORK=
PARTIAL=
RECEIPT_PARTIAL=
ROUTE_LOCK=
ROUTE_LOCK_TOKEN=
ROUTE_LOCK_HELD=0
PREFIX_CREATED=0
REFUSAL_HINT=
SETUP_TRANSACTION_ACTIVE=0
DEST_CREATED=0
DEST_MOVE_PENDING=0
DEST_OWNER_FILE=
DEST_NESTED_PARTIAL=
DEST_NESTED_MARKER=

cleanup() {
	if [ -n "$RECEIPT_PARTIAL" ]; then
		_receipt_partial=$RECEIPT_PARTIAL
		RECEIPT_PARTIAL=
		rm -f -- "$_receipt_partial"
	fi
	if [ -n "$PARTIAL" ]; then
		_partial=$PARTIAL
		PARTIAL=
		rm -rf -- "$_partial"
	fi
	if [ -n "$WORK" ]; then
		_work=$WORK
		WORK=
		rm -rf -- "$_work"
	fi
	if [ "$ROUTE_LOCK_HELD" -eq 1 ]; then
		rm -f -- "$ROUTE_LOCK/pid" "$ROUTE_LOCK/owner"
		rmdir -- "$ROUTE_LOCK" 2>/dev/null || true
		ROUTE_LOCK_HELD=0
	fi
	if [ "$DEST_MOVE_PENDING" -eq 1 ]; then
		if destination_is_transaction_owned; then
			DEST_CREATED=1
		elif path_is_transaction_owned "$DEST_NESTED_PARTIAL" "$DEST_NESTED_MARKER"; then
			rm -rf -- "$DEST_NESTED_PARTIAL" || true
		fi
	fi
	DEST_MOVE_PENDING=0
	if [ "$DEST_CREATED" -eq 1 ]; then
		if ! current_selects_destination; then
			if destination_is_transaction_owned; then
				rm -rf -- "$DEST" || true
			fi
		elif destination_is_transaction_owned; then
			rm -f -- "$DEST_OWNER_FILE" || true
		fi
		DEST_CREATED=0
	fi
	DEST_NESTED_PARTIAL=
	DEST_NESTED_MARKER=
	if [ "$PREFIX_CREATED" -eq 1 ]; then
		rmdir -- "$PREFIX/versions" 2>/dev/null || true
		rmdir -- "$PREFIX" 2>/dev/null || true
		PREFIX_CREATED=0
	fi
}

handle_signal() {
	_status=$1
	trap - 0 1 2 15
	if [ "$SETUP_TRANSACTION_ACTIVE" -eq 1 ]; then
		publish_signal_receipt || true
	fi
	cleanup
	exit "$_status"
}

publish_signal_receipt() {
	[ -n "$RECEIPT_PARTIAL" ] && [ -f "$RECEIPT_PARTIAL" ] && [ ! -L "$RECEIPT_PARTIAL" ] \
		|| return 1
	current_selects_destination || return 1
	grep -Fqx 'setup_status=pending' "$RECEIPT_PARTIAL" \
		|| grep -Fqx 'setup_status=complete' "$RECEIPT_PARTIAL" \
		|| grep -Fqx 'setup_status=not-applicable' "$RECEIPT_PARTIAL" \
		|| return 1
	mv -f "$RECEIPT_PARTIAL" "$PREFIX/install-receipt" || return 1
	RECEIPT_PARTIAL=
	return 0
}

current_selects_destination() {
	[ -n "${CURRENT:-}" ] && [ -n "${DEST:-}" ] && [ -L "$CURRENT" ] || return 1
	_selected_current=$(readlink "$CURRENT") || return 1
	[ "$_selected_current" = "versions/${DEST##*/versions/}" ]
}

destination_is_transaction_owned() {
	path_is_transaction_owned "${DEST:-}" "$DEST_OWNER_FILE"
}

path_is_transaction_owned() {
	_owned_path=$1
	_owned_marker=$2
	[ -n "$_owned_path" ] && [ -n "$_owned_marker" ] \
		&& [ -d "$_owned_path" ] && [ ! -L "$_owned_path" ] \
		&& [ -f "$_owned_marker" ] && [ ! -L "$_owned_marker" ] \
		|| return 1
	grep -Fqx "token=${ROUTE_LOCK_TOKEN}" "$_owned_marker" >/dev/null 2>&1
}

parse_args() {
	while [ "$#" -gt 0 ]; do
		case $1 in
		--prefix)
			[ "$#" -ge 2 ] || refuse release-invalid "--prefix requires a value"
			PREFIX=$2
			PREFIX_EXPLICIT=1
			shift 2
			;;
		--version)
			[ "$#" -ge 2 ] || refuse release-invalid "--version requires a value"
			VERSION=$2
			shift 2
			;;
		--lane)
			[ "$#" -ge 2 ] || refuse release-invalid "--lane requires a value"
			LANE=$2
			LANE_EXPLICIT=1
			shift 2
			;;
		--origin)
			[ "$#" -ge 2 ] || refuse release-invalid "--origin requires a value"
			ORIGIN=$2
			ORIGIN_EXPLICIT=1
			shift 2
			;;
		--archive)
			[ "$#" -ge 2 ] || refuse release-invalid "--archive requires a value"
			ARCHIVE=$2
			shift 2
			;;
		--sha256)
			[ "$#" -ge 2 ] || refuse release-invalid "--sha256 requires a value"
			SHA256_FILE=$2
			shift 2
			;;
		--release)
			[ "$#" -ge 2 ] || refuse release-invalid "--release requires a value"
			RELEASE_FILE=$2
			shift 2
			;;
		--manifest)
			[ "$#" -ge 2 ] || refuse release-invalid "--manifest requires a value"
			MANIFEST_FILE=$2
			shift 2
			;;
		--minisig)
			[ "$#" -ge 2 ] || refuse release-invalid "--minisig requires a value"
			MINISIG_FILE=$2
			shift 2
			;;
		--upgrade)
			UPGRADE=1
			shift
			;;
		--prune)
			PRUNE=1
			shift
			;;
		--no-path)
			NO_PATH=1
			shift
			;;
		--role)
			[ "$#" -ge 2 ] || refuse role-invalid "--role requires a value"
			ROLE=$2
			ROLE_EXPLICIT=1
			shift 2
			;;
		--no-start)
			NO_START=1
			shift
			;;
		--pq-verifier)
			PQ_EXPLICIT_SEEN=1
			[ "$#" -ge 2 ] || refuse pq-invalid-args "--pq-verifier requires a value"
			pq_check_safe_path_arg "$2" "--pq-verifier"
			PQ_VERIFIER=$(strip_trailing_slashes "$2")
			shift 2
			;;
		--pq-verifier=*)
			PQ_EXPLICIT_SEEN=1
			_pq_v=${1#--pq-verifier=}
			pq_check_safe_path_arg "$_pq_v" "--pq-verifier"
			PQ_VERIFIER=$(strip_trailing_slashes "$_pq_v")
			shift
			;;
		--pq-trust)
			PQ_EXPLICIT_SEEN=1
			[ "$#" -ge 2 ] || refuse pq-invalid-args "--pq-trust requires a value"
			pq_check_safe_path_arg "$2" "--pq-trust"
			PQ_TRUST=$(strip_trailing_slashes "$2")
			shift 2
			;;
		--pq-trust=*)
			PQ_EXPLICIT_SEEN=1
			_pq_v=${1#--pq-trust=}
			pq_check_safe_path_arg "$_pq_v" "--pq-trust"
			PQ_TRUST=$(strip_trailing_slashes "$_pq_v")
			shift
			;;
		--pq-offer)
			PQ_EXPLICIT_SEEN=1
			[ "$#" -ge 2 ] || refuse pq-invalid-args "--pq-offer requires a value"
			pq_check_safe_path_arg "$2" "--pq-offer"
			PQ_OFFER=$(strip_trailing_slashes "$2")
			shift 2
			;;
		--pq-offer=*)
			PQ_EXPLICIT_SEEN=1
			_pq_v=${1#--pq-offer=}
			pq_check_safe_path_arg "$_pq_v" "--pq-offer"
			PQ_OFFER=$(strip_trailing_slashes "$_pq_v")
			shift
			;;
		--pq-state-dir)
			PQ_EXPLICIT_SEEN=1
			[ "$#" -ge 2 ] || refuse pq-invalid-args "--pq-state-dir requires a value"
			pq_check_safe_path_arg "$2" "--pq-state-dir"
			PQ_STATE_DIR=$(strip_trailing_slashes "$2")
			shift 2
			;;
		--pq-state-dir=*)
			PQ_EXPLICIT_SEEN=1
			_pq_v=${1#--pq-state-dir=}
			pq_check_safe_path_arg "$_pq_v" "--pq-state-dir"
			PQ_STATE_DIR=$(strip_trailing_slashes "$_pq_v")
			shift
			;;
		--help | -h)
			usage
			exit 0
			;;
		*)
			refuse release-invalid "unknown argument $1"
			;;
		esac
	done

	case $ROLE in
	journal | cli) ;;
	*) refuse role-invalid "$ROLE" ;;
	esac
	# --no-start changes journal setup only. Canonicalize it away for CLI
	# installs so interrupted CLI transactions can be retried with either
	# spelling of the same effective policy.
	[ "$ROLE" != cli ] || NO_START=0

	case $LANE in
	release | staging | dev) ;;
	*) refuse lane-invalid "$LANE" ;;
	esac

	HOME=${HOME:-}
	if [ -z "$HOME" ]; then
		refuse unsupported-platform "HOME is unset"
	fi
	HOME=$(strip_trailing_slashes "$HOME")
	if [ -z "$PREFIX" ]; then
		if [ "$HOME" = "/" ]; then
			PREFIX=/.local/solstone-journal
		else
			PREFIX=$HOME/.local/solstone-journal
		fi
	else
		PREFIX=$(strip_trailing_slashes "$PREFIX")
	fi
	[ -z "$ARCHIVE" ] || ARCHIVE=$(strip_trailing_slashes "$ARCHIVE")
	[ -z "$SHA256_FILE" ] || SHA256_FILE=$(strip_trailing_slashes "$SHA256_FILE")
	[ -z "$RELEASE_FILE" ] || RELEASE_FILE=$(strip_trailing_slashes "$RELEASE_FILE")
	[ -z "$MANIFEST_FILE" ] || MANIFEST_FILE=$(strip_trailing_slashes "$MANIFEST_FILE")
	[ -z "$MINISIG_FILE" ] || MINISIG_FILE=$(strip_trailing_slashes "$MINISIG_FILE")
	if [ -z "$ORIGIN" ]; then
		ORIGIN=https://${ORIGIN_HOST}
	fi
	if [ "$PQ_EXPLICIT_SEEN" -eq 1 ]; then
		[ -n "$PQ_VERIFIER" ] && [ -n "$PQ_TRUST" ] && [ -n "$PQ_OFFER" ] \
			|| refuse pq-invalid-args "--pq-verifier, --pq-trust, and --pq-offer must all be supplied together"
		PQ_REQUIRED=1
	fi
}

detect_target() {
	_os=${SOLSTONE_UNAME_S:-$(uname -s)}
	_arch=${SOLSTONE_UNAME_M:-$(uname -m)}
	_os_lc=$(printf '%s' "$_os" | tr '[:upper:]' '[:lower:]')
	_arch_lc=$(printf '%s' "$_arch" | tr '[:upper:]' '[:lower:]')
	case ${_os_lc} in
	linux)
		case ${_arch_lc} in
		x86_64 | amd64) TARGET=linux-x86_64 ;;
		aarch64 | arm64) TARGET=linux-aarch64 ;;
		*) refuse unsupported-platform "arch=${_arch}" ;;
		esac
		;;
	darwin)
		refuse unsupported-platform "macos uses journal.app; install it with https://solstone.app/install.sh"
		;;
	*) refuse unsupported-platform "os=${_os}" ;;
	esac
}

acquire_route_lock() {
	if [ -e "$PREFIX" ] || [ -L "$PREFIX" ]; then
		[ -d "$PREFIX" ] && [ ! -L "$PREFIX" ] \
			|| refuse route-unknown "the selected prefix is not a real directory; leave it untouched and choose another --prefix"
	else
		mkdir -p "$PREFIX" || refuse route-unknown "could not create the selected prefix; choose a writable --prefix"
		PREFIX_CREATED=1
	fi
	ROUTE_LOCK_TOKEN=$(LC_ALL=C od -An -tx1 -N16 /dev/urandom | tr -d ' \n') \
		|| refuse route-busy "could not generate a route-lock owner token; retry after checking /dev/urandom"
	is_hex "$ROUTE_LOCK_TOKEN" 32 \
		|| refuse route-busy "could not generate a valid route-lock owner token; retry"
	ROUTE_LOCK=$PREFIX/.solstone-route.lock
	_old_umask=$(umask)
	umask 077
	if ! mkdir "$ROUTE_LOCK" 2>/dev/null; then
		if route_lock_owner_is_stale; then
			rm -f -- "$ROUTE_LOCK/pid" "$ROUTE_LOCK/owner"
			rmdir -- "$ROUTE_LOCK" 2>/dev/null \
				|| {
					umask "$_old_umask"
					refuse route-busy "a stale route lock could not be removed; if no install.sh is running, remove $ROUTE_LOCK and retry"
				}
			mkdir "$ROUTE_LOCK" 2>/dev/null \
				|| {
					umask "$_old_umask"
					refuse route-busy "another install transaction acquired $ROUTE_LOCK; wait for it to finish, then retry"
				}
		else
			umask "$_old_umask"
			refuse route-busy "another install transaction may own $ROUTE_LOCK; wait for it to finish, or if no install.sh is running remove that exact lock directory and retry"
		fi
	fi
	ROUTE_LOCK_HELD=1
	printf 'solstone-route-lock-v1\n%s\n' "$ROUTE_LOCK_TOKEN" >"$ROUTE_LOCK/owner" \
		|| refuse route-busy "could not write route-lock ownership; retry"
	printf '%s\n' "$$" >"$ROUTE_LOCK/pid" \
		|| refuse route-busy "could not write route-lock process identity; retry"
	chmod 700 "$ROUTE_LOCK" || refuse route-busy "could not secure the route lock; retry"
	chmod 600 "$ROUTE_LOCK/owner" || refuse route-busy "could not secure route-lock ownership; retry"
	chmod 600 "$ROUTE_LOCK/pid" || refuse route-busy "could not secure route-lock process identity; retry"
	umask "$_old_umask"
}

route_lock_owner_is_stale() {
	[ -d "$ROUTE_LOCK" ] && [ ! -L "$ROUTE_LOCK" ] || return 1
	[ -f "$ROUTE_LOCK/owner" ] && [ ! -L "$ROUTE_LOCK/owner" ] || return 1
	[ -f "$ROUTE_LOCK/pid" ] && [ ! -L "$ROUTE_LOCK/pid" ] || return 1
	_owner_text=$(cat "$ROUTE_LOCK/owner") || return 1
	_owner_magic=${_owner_text%%
*}
	_owner_token=${_owner_text#*
}
	[ "$_owner_magic" = solstone-route-lock-v1 ] || return 1
	is_hex "$_owner_token" 32 || return 1
	_owner_pid=$(cat "$ROUTE_LOCK/pid") || return 1
	case $_owner_pid in
	'' | *[!0-9]*) return 1 ;;
	esac
	if kill -0 "$_owner_pid" 2>/dev/null \
		|| [ -d "/proc/$_owner_pid" ] \
		|| { command -v ps >/dev/null 2>&1 && ps -p "$_owner_pid" >/dev/null 2>&1; }; then
		return 1
	fi
	return 0
}

origin_authority() {
	_url=$1
	_rest=${_url#*://}
	_auth=${_rest%%/*}
	printf '%s' "${_auth%%@*}"
}

origin_host() {
	_auth=$(origin_authority "$1")
	printf '%s' "${_auth%%:*}"
}

origin_scheme() {
	_url=$1
	printf '%s' "${_url%%://*}"
}

check_origin_url() {
	_url=$1
	case $_url in
	*\?*) refuse origin-refused "query string" ;;
	*://*@*) refuse origin-refused "userinfo" ;;
	esac
	_scheme=$(origin_scheme "$_url")
	_host=$(origin_host "$_url")
	case ${_scheme}://${_host} in
	https://"$ORIGIN_HOST") return 0 ;;
	http://127.0.0.1 | https://127.0.0.1) return 0 ;;
	*) refuse origin-refused "${_scheme}://${_host}" ;;
	esac
}

canonicalize_path() {
	_target=$1
	if command -v readlink >/dev/null 2>&1 && _resolved=$(readlink -f -- "$_target" 2>/dev/null) && [ -n "$_resolved" ]; then
		printf '%s' "$_resolved"
		return 0
	fi
	if command -v realpath >/dev/null 2>&1 && _resolved=$(realpath -- "$_target" 2>/dev/null) && [ -n "$_resolved" ]; then
		printf '%s' "$_resolved"
		return 0
	fi
	_cp_dir=$(dirname -- "$_target")
	_cp_base=$(basename -- "$_target")
	_cp_pdir=$(CDPATH='' cd -P -- "$_cp_dir" 2>/dev/null && pwd -P) || return 1
	printf '%s/%s' "$_cp_pdir" "$_cp_base"
}

strip_trailing_slashes() {
	_sts_p=$1
	while :; do
		case $_sts_p in
		/) break ;;
		*/) _sts_p=${_sts_p%/} ;;
		*) break ;;
		esac
	done
	printf '%s' "$_sts_p"
}

pq_path_has_dot_segments() {
	case "/$1/" in
	*/./* | */../*) return 0 ;;
	esac
	return 1
}

pq_check_safe_path_arg() {
	_pcsp_val=$1
	_pcsp_flag=$2
	[ -n "$_pcsp_val" ] || refuse pq-invalid-args "${_pcsp_flag} must be a non-empty single-line path"
	case $_pcsp_val in
	-*) refuse pq-invalid-args "${_pcsp_flag} must not start with '-'" ;;
	esac
	_pcsp_cr=$(printf '\r')
	_pcsp_nl='
'
	case $_pcsp_val in
	*"$_pcsp_cr"* | *"$_pcsp_nl"*)
		refuse pq-invalid-args "${_pcsp_flag} must be a non-empty single-line path"
		;;
	esac
}

pq_is_root() {
	[ "$(PATH="$TRUSTED_ROOT_PATH" id -u 2>/dev/null || echo 0)" -eq 0 ]
}

pq_run_verifier() {
	if pq_is_root; then
		PATH="$TRUSTED_ROOT_PATH" LC_ALL=C LANG=C SOL_SUPERVISOR_SPAWNED=1 "$@"
	else
		LC_ALL=C LANG=C SOL_SUPERVISOR_SPAWNED=1 "$@"
	fi
}

pq_check_root_mode_uid() {
	_pcrm_path=$1
	_pcrm_allow_sticky=${2:-0}
	_pcrm_stat=$(PATH="$TRUSTED_ROOT_PATH" stat -c '%u %a' "$_pcrm_path" 2>/dev/null) || return 1
	case $_pcrm_stat in
	*' '*) ;;
	*) return 1 ;;
	esac
	_pcrm_uid=${_pcrm_stat%% *}
	_pcrm_mode=${_pcrm_stat#* }
	[ "$_pcrm_uid" = "0" ] || return 1
	case $_pcrm_mode in
	'' | *[!0-7]*) return 1 ;;
	esac
	_pcrm_oct="0${_pcrm_mode}"
	if [ $((_pcrm_oct & 0022)) -eq 0 ]; then
		return 0
	fi
	if [ "$_pcrm_allow_sticky" -eq 1 ] && [ $((_pcrm_oct & 01000)) -ne 0 ]; then
		return 0
	fi
	return 1
}

pq_check_root_dir_provenance() {
	pq_is_root || return 0
	_pcrd_cur=$(strip_trailing_slashes "$1")
	_pcrd_allow_sticky_parent=${2:-0}
	case $_pcrd_cur in
	/*) ;;
	*) return 1 ;;
	esac
	! pq_path_has_dot_segments "$_pcrd_cur" || return 1
	_pcrd_hops=0
	_pcrd_is_ancestor=0
	while [ "$_pcrd_hops" -lt 64 ] && [ ! -e "$_pcrd_cur" ]; do
		[ ! -L "$_pcrd_cur" ] || return 1
		[ "$_pcrd_cur" != "/" ] || return 1
		_pcrd_parent=$(dirname -- "$_pcrd_cur")
		[ "$_pcrd_parent" != "$_pcrd_cur" ] || return 1
		_pcrd_cur=$_pcrd_parent
		_pcrd_is_ancestor=1
		_pcrd_hops=$((_pcrd_hops + 1))
	done
	[ -e "$_pcrd_cur" ] || return 1
	_pcrd_reached_root=0
	while [ "$_pcrd_hops" -lt 64 ]; do
		[ ! -L "$_pcrd_cur" ] && [ -d "$_pcrd_cur" ] || return 1
		_pcrd_sticky_ok=0
		if [ "$_pcrd_allow_sticky_parent" -eq 1 ] && [ "$_pcrd_is_ancestor" -eq 1 ]; then
			_pcrd_sticky_ok=1
		fi
		pq_check_root_mode_uid "$_pcrd_cur" "$_pcrd_sticky_ok" || return 1
		if [ "$_pcrd_cur" = "/" ]; then
			_pcrd_reached_root=1
			break
		fi
		_pcrd_parent=$(dirname -- "$_pcrd_cur")
		[ "$_pcrd_parent" != "$_pcrd_cur" ] || return 1
		_pcrd_cur=$_pcrd_parent
		_pcrd_is_ancestor=1
		_pcrd_hops=$((_pcrd_hops + 1))
	done
	[ "$_pcrd_reached_root" -eq 1 ]
}

pq_check_root_tmp_provenance() {
	pq_is_root || return 0
	_pcrt_cur=$(strip_trailing_slashes "$1")
	case $_pcrt_cur in
	/*) ;;
	*) return 1 ;;
	esac
	! pq_path_has_dot_segments "$_pcrt_cur" || return 1
	_pcrt_hops=0
	_pcrt_reached_root=0
	while [ "$_pcrt_hops" -lt 64 ]; do
		[ ! -L "$_pcrt_cur" ] && [ -d "$_pcrt_cur" ] || return 1
		pq_check_root_mode_uid "$_pcrt_cur" 1 || return 1
		if [ "$_pcrt_cur" = "/" ]; then
			_pcrt_reached_root=1
			break
		fi
		_pcrt_parent=$(dirname -- "$_pcrt_cur")
		[ "$_pcrt_parent" != "$_pcrt_cur" ] || return 1
		_pcrt_cur=$_pcrt_parent
		_pcrt_hops=$((_pcrt_hops + 1))
	done
	[ "$_pcrt_reached_root" -eq 1 ]
}

pq_check_root_file_provenance() {
	pq_is_root || return 0
	_pcrf_target=$(strip_trailing_slashes "$1")
	case $_pcrf_target in
	/*) ;;
	*) return 1 ;;
	esac
	! pq_path_has_dot_segments "$_pcrf_target" || return 1
	[ ! -L "$_pcrf_target" ] && [ -f "$_pcrf_target" ] && [ -x "$_pcrf_target" ] || return 1
	pq_check_root_mode_uid "$_pcrf_target" 0 || return 1
	pq_check_root_dir_provenance "$(dirname -- "$_pcrf_target")" 0 || return 1
	case $_pcrf_target in
	*/solstone)
		_pcrf_sib="$(dirname -- "$_pcrf_target")/solstone-core-sol"
		if [ -e "$_pcrf_sib" ] || [ -L "$_pcrf_sib" ]; then
			[ ! -L "$_pcrf_sib" ] && [ -f "$_pcrf_sib" ] && [ -x "$_pcrf_sib" ] || return 1
			pq_check_root_mode_uid "$_pcrf_sib" 0 || return 1
		fi
		;;
	esac
	return 0
}

pq_canonical_dir_target() {
	_pcdt_cur=$(strip_trailing_slashes "$1")
	[ -n "$_pcdt_cur" ] || return 1
	case $_pcdt_cur in
	/*) ;;
	*) return 1 ;;
	esac
	! pq_path_has_dot_segments "$_pcdt_cur" || return 1
	_pcdt_suffix=""
	_pcdt_hops=0
	while [ "$_pcdt_hops" -lt 64 ] && [ ! -e "$_pcdt_cur" ]; do
		[ ! -L "$_pcdt_cur" ] || return 1
		[ "$_pcdt_cur" != "/" ] || return 1
		_pcdt_base=$(basename -- "$_pcdt_cur")
		_pcdt_suffix="/${_pcdt_base}${_pcdt_suffix}"
		_pcdt_parent=$(dirname -- "$_pcdt_cur")
		[ "$_pcdt_parent" != "$_pcdt_cur" ] || return 1
		_pcdt_cur=$_pcdt_parent
		_pcdt_hops=$((_pcdt_hops + 1))
	done
	[ -e "$_pcdt_cur" ] && [ -d "$_pcdt_cur" ] && [ ! -L "$_pcdt_cur" ] || return 1
	_pcdt_base_canon=$(canonicalize_path "$_pcdt_cur") || return 1
	_pcdt_base_canon=$(strip_trailing_slashes "$_pcdt_base_canon")
	if [ "$_pcdt_base_canon" = "/" ]; then
		if [ -z "$_pcdt_suffix" ]; then
			printf '/'
		else
			printf '%s' "$_pcdt_suffix"
		fi
	else
		printf '%s%s' "$_pcdt_base_canon" "$_pcdt_suffix"
	fi
}

pq_check_state_tree_safety() {
	_pcst_dir=$(strip_trailing_slashes "$1")
	_pcst_root=${2:-0}
	case $_pcst_dir in
	/*) ;;
	*) return 1 ;;
	esac
	! pq_path_has_dot_segments "$_pcst_dir" || return 1
	[ ! -L "$_pcst_dir" ] || return 1
	if [ "$_pcst_root" -eq 1 ]; then
		pq_check_root_dir_provenance "$_pcst_dir" 0 || return 1
	fi
	if [ -e "$_pcst_dir" ]; then
		[ -d "$_pcst_dir" ] || return 1
		if [ "$_pcst_root" -eq 1 ]; then
			pq_check_root_mode_uid "$_pcst_dir" 0 || return 1
		fi
	fi
	_pcst_auth="${_pcst_dir}/update-auth"
	[ ! -L "$_pcst_auth" ] || return 1
	if [ -e "$_pcst_auth" ]; then
		[ -d "$_pcst_auth" ] || return 1
		if [ "$_pcst_root" -eq 1 ]; then
			pq_check_root_mode_uid "$_pcst_auth" 0 || return 1
		fi
		for _pcst_fname in state.json offline-offer-floor.json update-auth.lock install.lock; do
			_pcst_f="${_pcst_auth}/${_pcst_fname}"
			[ ! -L "$_pcst_f" ] || return 1
			if [ -e "$_pcst_f" ]; then
				[ -f "$_pcst_f" ] || return 1
				if [ "$_pcst_root" -eq 1 ]; then
					pq_check_root_mode_uid "$_pcst_f" 0 || return 1
				fi
			fi
		done
		for _pcst_subname in cache staging staged offline-offers; do
			_pcst_sub="${_pcst_auth}/${_pcst_subname}"
			[ ! -L "$_pcst_sub" ] || return 1
			if [ -e "$_pcst_sub" ]; then
				[ -d "$_pcst_sub" ] || return 1
				if [ "$_pcst_root" -eq 1 ]; then
					pq_check_root_mode_uid "$_pcst_sub" 0 || return 1
				fi
				for _pcst_cf in "${_pcst_sub}"/* "${_pcst_sub}"/.[!.]* "${_pcst_sub}"/..?*; do
					[ -e "$_pcst_cf" ] || [ -L "$_pcst_cf" ] || continue
					[ ! -L "$_pcst_cf" ] && [ -f "$_pcst_cf" ] || return 1
					if [ "$_pcst_root" -eq 1 ]; then
						pq_check_root_mode_uid "$_pcst_cf" 0 || return 1
					fi
				done
			fi
		done
	fi
	return 0
}

pq_validate_tree_verifier() {
	_pvtv_raw=$(strip_trailing_slashes "$1")
	_pvtv_dest=$(strip_trailing_slashes "$2")
	[ -n "$_pvtv_raw" ] && [ -n "$_pvtv_dest" ] || return 1
	[ ! -L "$_pvtv_dest" ] && [ -d "$_pvtv_dest" ] || return 1
	_pvtv_bin="${_pvtv_dest}/bin"
	[ ! -L "$_pvtv_bin" ] && [ -d "$_pvtv_bin" ] || return 1
	[ ! -L "$_pvtv_raw" ] && [ -f "$_pvtv_raw" ] && [ -x "$_pvtv_raw" ] || return 1
	_pvtv_canon_bin=$(canonicalize_path "$_pvtv_bin") || return 1
	_pvtv_canon_bin=$(strip_trailing_slashes "$_pvtv_canon_bin")
	_pvtv_canon_cand=$(canonicalize_path "$_pvtv_raw") || return 1
	_pvtv_canon_cand=$(strip_trailing_slashes "$_pvtv_canon_cand")
	[ ! -L "$_pvtv_canon_cand" ] && [ -f "$_pvtv_canon_cand" ] && [ -x "$_pvtv_canon_cand" ] || return 1
	_pvtv_matched=""
	for _pvtv_name in solstone solstone-core-sol; do
		_pvtv_direct="${_pvtv_bin}/${_pvtv_name}"
		if [ -L "$_pvtv_direct" ] || [ ! -f "$_pvtv_direct" ] || [ ! -x "$_pvtv_direct" ]; then
			continue
		fi
		_pvtv_dcanon=$(canonicalize_path "$_pvtv_direct") || continue
		_pvtv_dcanon=$(strip_trailing_slashes "$_pvtv_dcanon")
		[ "$_pvtv_dcanon" = "${_pvtv_canon_bin}/${_pvtv_name}" ] || continue
		if [ "$_pvtv_canon_cand" = "$_pvtv_dcanon" ]; then
			_pvtv_matched=$_pvtv_name
			break
		fi
	done
	[ -n "$_pvtv_matched" ] || return 1
	if [ "$_pvtv_matched" = "solstone" ]; then
		_pvtv_sib="${_pvtv_bin}/solstone-core-sol"
		_pvtv_sib_ok=0
		if [ -e "$_pvtv_sib" ] || [ -L "$_pvtv_sib" ]; then
			[ ! -L "$_pvtv_sib" ] && [ -f "$_pvtv_sib" ] && [ -x "$_pvtv_sib" ] || return 1
			_pvtv_sib_canon=$(canonicalize_path "$_pvtv_sib") || return 1
			_pvtv_sib_canon=$(strip_trailing_slashes "$_pvtv_sib_canon")
			[ "$_pvtv_sib_canon" = "${_pvtv_canon_bin}/solstone-core-sol" ] || return 1
			pq_check_root_file_provenance "$_pvtv_sib_canon" || return 1
			_pvtv_sib_ok=1
		fi
		_pvtv_hdr=$(LC_ALL=C dd if="$_pvtv_canon_cand" bs=2 count=1 2>/dev/null | tr -d '\0' || true)
		if [ "$_pvtv_hdr" = "#!" ] && grep -Fq 'solstone-core-sol' "$_pvtv_canon_cand" 2>/dev/null; then
			[ "$_pvtv_sib_ok" -eq 1 ] || return 1
		fi
	fi
	pq_check_root_file_provenance "$_pvtv_canon_cand" || return 1
	printf '%s' "$_pvtv_canon_cand"
	return 0
}

pq_stage_input_file() {
	_psif_src=$(strip_trailing_slashes "$1")
	_psif_dst=$2
	_psif_max=$3
	_psif_label=$4
	_psif_code=$5
	if [ -z "$_psif_src" ] || [ -L "$_psif_src" ] || [ ! -f "$_psif_src" ] || [ ! -r "$_psif_src" ]; then
		refuse "$_psif_code" "${_psif_label} is not a readable regular file"
	fi
	rm -f -- "$_psif_dst"
	if [ "$_psif_max" -gt 0 ]; then
		if [ "$PQ_DD_IFLAGS_SUPPORTED" = "unknown" ]; then
			if dd if=/dev/null of=/dev/null bs=1 count=0 iflag=nofollow,nonblock,fullblock 2>/dev/null; then
				PQ_DD_IFLAGS_SUPPORTED=yes
			else
				PQ_DD_IFLAGS_SUPPORTED=no
			fi
		fi
		if [ "$PQ_DD_IFLAGS_SUPPORTED" = "yes" ]; then
			_psif_blocks=$(((_psif_max / 4096) + 2))
			if ! (umask 077 && dd if="$_psif_src" of="$_psif_dst" bs=4096 count="$_psif_blocks" iflag=nofollow,nonblock,fullblock 2>/dev/null); then
				rm -f -- "$_psif_dst"
				refuse "$_psif_code" "cannot stage ${_psif_label}"
			fi
		else
			if ! (umask 077 && cp -P -- "$_psif_src" "$_psif_dst" 2>/dev/null); then
				rm -f -- "$_psif_dst"
				refuse "$_psif_code" "cannot stage ${_psif_label}"
			fi
		fi
	else
		if ! (umask 077 && cp -P -- "$_psif_src" "$_psif_dst" 2>/dev/null); then
			rm -f -- "$_psif_dst"
			refuse "$_psif_code" "cannot stage ${_psif_label}"
		fi
	fi
	if [ -L "$_psif_dst" ] || [ ! -f "$_psif_dst" ]; then
		rm -f -- "$_psif_dst"
		refuse "$_psif_code" "${_psif_label} is not a regular file"
	fi
	chmod 0600 "$_psif_dst" 2>/dev/null || {
		rm -f -- "$_psif_dst"
		refuse "$_psif_code" "cannot secure staged ${_psif_label}"
	}
	if [ "$_psif_max" -gt 0 ]; then
		_psif_sz=$(wc -c <"$_psif_dst" 2>/dev/null | tr -d '[:space:]') || _psif_sz=""
		case $_psif_sz in
		'' | *[!0123456789]*)
			rm -f -- "$_psif_dst"
			refuse "$_psif_code" "cannot measure ${_psif_label}"
			;;
		esac
		if [ "$_psif_sz" -gt "$_psif_max" ]; then
			rm -f -- "$_psif_dst"
			refuse "$_psif_code" "${_psif_label} exceeds size limit"
		fi
	fi
}

pq_extract_tar() {
	_pet_archive=$1
	_pet_dir=$2
	if pq_is_root; then
		if PATH="$TRUSTED_ROOT_PATH" tar --help 2>/dev/null | grep -Fq -- '--no-same-owner'; then
			(umask 022 && PATH="$TRUSTED_ROOT_PATH" tar --no-same-owner -xzf "$_pet_archive" -C "$_pet_dir")
		else
			(umask 022 && PATH="$TRUSTED_ROOT_PATH" tar -xozf "$_pet_archive" -C "$_pet_dir")
		fi
	else
		tar -xzf "$_pet_archive" -C "$_pet_dir"
	fi
}

preflight_root_provenance() {
	pq_is_root || return 0
	case $PREFIX in
	/*) ;;
	*)
		_prp_rel=$PREFIX
		while :; do
			case $_prp_rel in
			./*) _prp_rel=${_prp_rel#./} ;;
			*) break ;;
			esac
		done
		_prp_pwd=$(pwd -P 2>/dev/null) || refuse route-unknown "cannot resolve working directory"
		_prp_pwd=$(strip_trailing_slashes "$_prp_pwd")
		if [ "$_prp_rel" = "." ] || [ -z "$_prp_rel" ]; then
			PREFIX=$_prp_pwd
		elif [ "$_prp_pwd" = "/" ]; then
			PREFIX="/${_prp_rel}"
		else
			PREFIX="${_prp_pwd}/${_prp_rel}"
		fi
		;;
	esac
	PREFIX=$(strip_trailing_slashes "$PREFIX")
	! pq_path_has_dot_segments "$PREFIX" \
		|| refuse route-unknown "the selected prefix contains dot segments; choose a canonical --prefix"
	[ ! -L "$PREFIX" ] \
		|| refuse route-unknown "the selected prefix is not a real directory; leave it untouched and choose another --prefix"
	_prp_data=$(owner_auth_data_dir)
	_prp_strict_pq="$PQ_REQUIRED"
	if [ -n "$_prp_data" ]; then
		if [ -L "$_prp_data" ] || [ -L "${_prp_data}/update-auth" ] || [ -e "${_prp_data}/update-auth" ]; then
			_prp_strict_pq=1
		fi
	fi
	if [ "$_prp_strict_pq" -eq 1 ]; then
		pq_check_root_dir_provenance "$PREFIX" 0 \
			|| refuse pq-verification-failed "prefix failed root provenance check: ${PREFIX}"
		[ -n "$_prp_data" ] && pq_check_state_tree_safety "$_prp_data" 1 \
			|| refuse pq-verification-failed "trust state directory failed root safety check"
		if [ -n "$PQ_STATE_DIR" ]; then
			pq_check_root_dir_provenance "$PQ_STATE_DIR" 0 \
				|| refuse pq-verification-failed "invalid --pq-state-dir under root execution"
		fi
		if [ -n "$PQ_VERIFIER" ]; then
			[ ! -L "$PQ_VERIFIER" ] \
				|| refuse pq-verifier-missing "verifier path must not be a symlink"
			_prp_vcanon=$(canonicalize_path "$PQ_VERIFIER") \
				|| refuse pq-verifier-missing "cannot resolve --pq-verifier"
			pq_check_root_file_provenance "$_prp_vcanon" \
				|| refuse pq-verifier-missing "verifier failed root provenance check"
		fi
	else
		pq_check_root_dir_provenance "$PREFIX" 1 \
			|| refuse pq-verification-failed "prefix failed root provenance check: ${PREFIX}"
	fi
	_prp_tmp=$(strip_trailing_slashes "${TMPDIR:-/var/tmp}")
	pq_check_root_tmp_provenance "$_prp_tmp" \
		|| refuse tmpdir-unusable "$_prp_tmp"
}

owner_auth_data_dir() {
	case ${XDG_DATA_HOME:-} in
	/*)
		_oad_base=$(strip_trailing_slashes "$XDG_DATA_HOME")
		if [ "$_oad_base" = "/" ]; then
			printf '/solstone'
		else
			printf '%s/solstone' "$_oad_base"
		fi
		;;
	*)
		case ${HOME:-} in
		/*)
			_oad_base=$(strip_trailing_slashes "$HOME")
			if [ "$_oad_base" = "/" ]; then
				printf '/.local/share/solstone'
			else
				printf '%s/.local/share/solstone' "$_oad_base"
			fi
			;;
		*) printf '' ;;
		esac
		;;
	esac
}

# Return 0 if binary supports --verify-target (bridge), 1 if it emits the exact
# pre-bridge unrecognized-flag usage error (exit 64), or 2 for any other outcome
# (unreadable, crashed, wrong exit code, unexpected output -> fail closed).
pq_probe_verifier_capability() {
	_pv_bin=$1
	_pv_rc=0
	_pv_out=$(pq_run_verifier "$_pv_bin" update --verify-target 2>&1) || _pv_rc=$?
	if [ "$_pv_rc" -eq 2 ]; then
		case $_pv_out in
		*"--verify-target --trust"*) return 0 ;;
		esac
	fi
	if [ "$_pv_rc" -eq 64 ]; then
		case $_pv_out in
		*"unrecognized flag: --verify-target"*) return 1 ;;
		esac
	fi
	return 2
}

pq_select_default_verifier() {
	_psdv_dest=$1
	if [ -e "${_psdv_dest}/bin/solstone" ] || [ -L "${_psdv_dest}/bin/solstone" ]; then
		printf '%s/bin/solstone' "$_psdv_dest"
	else
		printf '%s/bin/solstone-core-sol' "$_psdv_dest"
	fi
}

prepare_pq_context() {
	_data_dir=$(owner_auth_data_dir)
	_is_root=0
	if pq_is_root; then
		_is_root=1
	fi
	if [ "$PQ_REQUIRED" -eq 0 ] && [ "$ROUTE" = tree ]; then
		_pq_hard=0
		_pq_soft=0
		if [ "$INSTALLED_PQ_VERIFIED" = verified ]; then
			_pq_hard=1
		elif [ -n "$_data_dir" ] && {
			[ -L "$_data_dir" ] \
				|| [ -L "$_data_dir/update-auth" ] \
				|| [ -e "$_data_dir/update-auth/state.json" ] \
				|| [ -L "$_data_dir/update-auth/state.json" ] \
				|| [ -e "$_data_dir/update-auth/offline-offer-floor.json" ] \
				|| [ -L "$_data_dir/update-auth/offline-offer-floor.json" ] \
				|| [ -e "$_data_dir/update-auth/offline-offers" ] \
				|| [ -L "$_data_dir/update-auth/offline-offers" ]
		}; then
			_pq_hard=1
		fi
		if [ "$INSTALLED_SIGNATURE" != skipped ]; then
			case $INSTALLED_BOOTSTRAP_REV in
			'' | *[!0-9]*) _boot_num=0 ;;
			*) _boot_num=$INSTALLED_BOOTSTRAP_REV ;;
			esac
			case $INSTALLED_MIN_BOOTSTRAP_REV in
			'' | *[!0-9]*) _min_boot_num=0 ;;
			*) _min_boot_num=$INSTALLED_MIN_BOOTSTRAP_REV ;;
			esac
			if [ "$_boot_num" -ge 5 ] || [ "$_min_boot_num" -ge 5 ]; then
				_pq_soft=1
			fi
		fi
		if [ "$_pq_hard" -eq 1 ]; then
			PQ_REQUIRED=1
		elif [ "$_pq_soft" -eq 1 ]; then
			# A pre-deployed revision-5 script can install a pre-bridge binary
			# that lacks --verify-target. Only engage PQ on a soft receipt or
			# release signal when the installed binary supports it; hard triggers
			# never degrade, and signature_verification=skipped never probes.
			if [ "$_is_root" -eq 1 ]; then
				pq_check_root_dir_provenance "$PREFIX" 0 \
					|| refuse pq-verification-failed "prefix failed root provenance check: ${PREFIX}"
				[ -n "$_data_dir" ] && pq_check_state_tree_safety "$_data_dir" 1 \
					|| refuse pq-verification-failed "trust state directory failed root safety check"
			fi
			_candidate=$(pq_select_default_verifier "$INSTALLED_DEST")
			_canon_verifier=$(pq_validate_tree_verifier "$_candidate" "$INSTALLED_DEST") \
				|| refuse pq-verifier-missing "installed verifier missing or invalid at $_candidate"
			_pv_cap=0
			pq_probe_verifier_capability "$_canon_verifier" || _pv_cap=$?
			case $_pv_cap in
			0) PQ_REQUIRED=1 ;;
			1) return 0 ;;
			*) refuse pq-verification-failed "installed verifier failed capability probe at $_candidate" ;;
			esac
		fi
	fi
	if [ "$PQ_REQUIRED" -eq 0 ]; then
		return 0
	fi
	_real_arch=$(uname -m | tr '[:upper:]' '[:lower:]')
	case $_real_arch in
	x86_64 | amd64) _real_arch=x86_64 ;;
	aarch64 | arm64) _real_arch=aarch64 ;;
	*) refuse unsupported-platform "arch=${_real_arch}" ;;
	esac
	if [ "${TARGET#linux-}" != "$_real_arch" ]; then
		refuse pq-invalid-args "target arch ${TARGET#linux-} does not match host ${_real_arch}"
	fi
	case ${INSTALLED_ORIGIN:-} in
	"https://${ORIGIN_HOST}" | "https://${ORIGIN_HOST}"/*)
		case $ORIGIN in
		"https://${ORIGIN_HOST}" | "https://${ORIGIN_HOST}"/*) ;;
		*) refuse origin-refused "cannot switch an existing ${ORIGIN_HOST} installation to ${ORIGIN}" ;;
		esac
		;;
	esac
	if [ "$LANE" = unknown ]; then
		refuse lane-unknown "the adopted tree has no lane receipt; rerun with --lane release, staging, or dev"
	fi
	if [ "$ROUTE" = tree ] && [ "${RECEIPT_FOUND:-0}" -eq 1 ]; then
		case ${RECEIPT_LANE:-} in
		release | staging | dev)
			if [ "$LANE" != "$RECEIPT_LANE" ]; then
				refuse lane-invalid "explicit --lane ${LANE} does not match installed lane ${RECEIPT_LANE}"
			fi
			;;
		esac
	fi
	if [ "$ROUTE" != tree ]; then
		refuse pq-verifier-missing "explicit ML-DSA-65 flags require an existing verified installation at ${PREFIX}"
	fi
	if [ "$INSTALLED_SIGNATURE" = skipped ]; then
		refuse pq-verifier-missing "cannot execute verifier from an unverified installation"
	fi
	if [ "$_is_root" -eq 1 ]; then
		pq_check_root_dir_provenance "$PREFIX" 0 \
			|| refuse pq-verification-failed "prefix failed root provenance check: ${PREFIX}"
	fi
	if [ -n "$PQ_VERIFIER" ]; then
		_canon_verifier=$(pq_validate_tree_verifier "$PQ_VERIFIER" "$INSTALLED_DEST") \
			|| refuse pq-verifier-missing "verifier is missing, invalid, or outside the active installation at ${INSTALLED_DEST}"
		PQ_VERIFIER=$_canon_verifier
	else
		_candidate=$(pq_select_default_verifier "$INSTALLED_DEST")
		_canon_verifier=$(pq_validate_tree_verifier "$_candidate" "$INSTALLED_DEST") \
			|| refuse pq-verifier-missing "installed verifier missing or invalid at $_candidate"
		PQ_VERIFIER=$_canon_verifier
		if [ -n "$ARCHIVE" ]; then
			refuse pq-verification-failed "offline --archive over an installation with ML-DSA-65 verification enabled requires --pq-verifier, --pq-trust, and --pq-offer"
		fi
	fi

	# Bind durable owner state before staging trust or opening offer.
	[ -n "$_data_dir" ] && pq_check_state_tree_safety "$_data_dir" "$_is_root" \
		|| refuse pq-verification-failed "invalid trust state directory"
	_canon_owner=$(pq_canonical_dir_target "$_data_dir") \
		|| refuse pq-verification-failed "cannot resolve trust state directory"
	if [ -n "$PQ_STATE_DIR" ]; then
		_raw_sdir=$(strip_trailing_slashes "$PQ_STATE_DIR")
		[ -n "$_raw_sdir" ] && [ ! -L "$_raw_sdir" ] && [ -d "$_raw_sdir" ] \
			&& pq_check_state_tree_safety "$_raw_sdir" "$_is_root" \
			|| refuse pq-verification-failed "invalid --pq-state-dir"
		_canon_opt=$(canonicalize_path "$_raw_sdir") \
			|| refuse pq-verification-failed "cannot resolve --pq-state-dir"
		_canon_opt=$(strip_trailing_slashes "$_canon_opt")
		[ "$_canon_opt" = "$_canon_owner" ] \
			|| refuse pq-verification-failed "invalid --pq-state-dir"
	fi
	if [ ! -e "$_data_dir" ]; then
		(umask 077 && mkdir -p -- "$_data_dir") \
			|| refuse pq-verification-failed "cannot create trust state directory"
	fi
	pq_check_state_tree_safety "$_data_dir" "$_is_root" \
		|| refuse pq-verification-failed "invalid trust state directory"
	PQ_STATE_DIR=$(canonicalize_path "$_data_dir") \
		|| refuse pq-verification-failed "cannot resolve trust state directory"
	PQ_STATE_DIR=$(strip_trailing_slashes "$PQ_STATE_DIR")

	# Snapshot and durably commit trust BEFORE opening or fetching offer.
	if [ "$PQ_EXPLICIT_SEEN" -eq 1 ]; then
		pq_stage_input_file "$PQ_TRUST" "$WORK/pq-trust.cbor" 1048576 "trust.cbor" pq-verification-failed
	else
		_pq_origin=${ORIGIN%/}
		fetch_url "${_pq_origin}/solstone/update-auth/v1/trust.cbor" "$WORK/pq-trust.cbor" pq-verification-failed
		_trust_size=$(wc -c <"$WORK/pq-trust.cbor" | tr -d '[:space:]')
		[ "$_trust_size" -le 1048576 ] || refuse pq-verification-failed "trust bundle exceeds 1 MiB"
		chmod 0600 "$WORK/pq-trust.cbor" 2>/dev/null || true
	fi
	pq_check_root_file_provenance "$PQ_VERIFIER" \
		|| refuse pq-verifier-missing "verifier failed root provenance check"
	_pq_err="$WORK/pq-verify.err"
	if ! pq_run_verifier "$PQ_VERIFIER" update --verify-trust \
		--trust "$WORK/pq-trust.cbor" \
		--state-dir "$PQ_STATE_DIR" >/dev/null 2>"$_pq_err"; then
		_pq_msg=$(tr '\n' ' ' <"$_pq_err" 2>/dev/null || true)
		refuse pq-verification-failed "trust.cbor: ${_pq_msg}"
	fi
	pq_check_state_tree_safety "$PQ_STATE_DIR" "$_is_root" \
		|| refuse pq-verification-failed "invalid trust state directory"
	PQ_TRUST=$WORK/pq-trust.cbor

	# Stage offer only AFTER trust commit succeeds.
	if [ "$PQ_EXPLICIT_SEEN" -eq 1 ]; then
		pq_stage_input_file "$PQ_OFFER" "$WORK/pq-offer.cose" 131072 "offer.cose" pq-verification-failed
	else
		fetch_url "${_pq_origin}/solstone/update-auth/v1/solstone-linux-tree/${LANE}/offer.cose" "$WORK/pq-offer.cose" pq-verification-failed
		_offer_size=$(wc -c <"$WORK/pq-offer.cose" | tr -d '[:space:]')
		[ "$_offer_size" -le 131072 ] || refuse pq-verification-failed "offer exceeds 128 KiB"
		chmod 0600 "$WORK/pq-offer.cose" 2>/dev/null || true
	fi
	PQ_OFFER=$WORK/pq-offer.cose
}

verify_pq_target() {
	_rel_path=$1
	_local_file=$2
	_pq_arch=${TARGET#linux-}
	_pq_err="$WORK/pq-verify.err"
	_vpt_root=0
	if pq_is_root; then
		_vpt_root=1
	fi
	[ -n "$PQ_STATE_DIR" ] \
		|| refuse pq-verification-failed "missing durable trust state directory"
	[ ! -L "$_local_file" ] && [ -f "$_local_file" ] \
		|| refuse pq-verification-failed "${_rel_path}: staged file is not regular"
	pq_check_root_file_provenance "$PQ_VERIFIER" \
		|| refuse pq-verifier-missing "verifier failed root provenance check"
	pq_check_state_tree_safety "$PQ_STATE_DIR" "$_vpt_root" \
		|| refuse pq-verification-failed "invalid trust state directory"
	if ! pq_run_verifier "$PQ_VERIFIER" update --verify-target \
		--trust "$PQ_TRUST" --offer "$PQ_OFFER" \
		--lane "$LANE" --arch "$_pq_arch" \
		--path "$_rel_path" --file "$_local_file" \
		--state-dir "$PQ_STATE_DIR" >/dev/null 2>"$_pq_err"; then
		_pq_msg=$(tr '\n' ' ' <"$_pq_err" 2>/dev/null || true)
		refuse pq-verification-failed "${_rel_path}: ${_pq_msg}"
	fi
}

commit_pq_offline_offer() {
	[ "$PQ_REQUIRED" -eq 1 ] || return 0
	_co_cand_dir=$(strip_trailing_slashes "$1")
	_co_arch=${TARGET#linux-}
	_co_rel="solstone-journal/${LANE}/${VERSION}/${PRODUCT}-${VERSION}-${TARGET}.tar.gz"
	_co_err="$WORK/pq-commit.err"
	_co_root=0
	if pq_is_root; then
		_co_root=1
	fi
	[ -n "$PQ_STATE_DIR" ] \
		|| refuse pq-verification-failed "missing durable trust state directory"
	pq_check_root_file_provenance "$PQ_VERIFIER" \
		|| refuse pq-verifier-missing "verifier failed root provenance check"
	pq_check_state_tree_safety "$PQ_STATE_DIR" "$_co_root" \
		|| refuse pq-verification-failed "invalid trust state directory"

	_co_same_ver=0
	_co_active_sha=""
	if [ "$ROUTE" = tree ] && [ "$VERSION" = "$INSTALLED_VERSION" ] && [ "$DEST" != "$INSTALLED_DEST" ]; then
		_co_same_ver=1
		_co_sha_file="${INSTALLED_DEST}/.archive-sha256"
		[ ! -L "$_co_sha_file" ] && [ -f "$_co_sha_file" ] && [ -r "$_co_sha_file" ] \
			|| refuse pq-verification-failed "active installation archive digest is not a readable regular file"
		_co_active_sha=$(cat "$_co_sha_file" 2>/dev/null || true)
		case $_co_active_sha in
		'' | *[!0123456789abcdef]*)
			refuse pq-verification-failed "active installation archive digest is malformed"
			;;
		esac
		[ "${#_co_active_sha}" -eq 64 ] \
			&& { [ -z "${INSTALLED_ARCHIVE_SHA256:-}" ] || [ "$_co_active_sha" = "$INSTALLED_ARCHIVE_SHA256" ]; } \
			|| refuse pq-verification-failed "active installation archive digest is malformed or does not match installed tree"
	fi

	set -- update --commit-offer \
		--trust "$PQ_TRUST" --offer "$PQ_OFFER" \
		--lane "$LANE" --arch "$_co_arch" \
		--path "$_co_rel" --file "$WORK/tree.tar.gz" \
		--state-dir "$PQ_STATE_DIR"
	if [ "$_co_same_ver" -eq 1 ]; then
		set -- "$@" --same-version-replace --active-archive-sha256 "$_co_active_sha"
	fi

	_co_rc=0
	pq_run_verifier "$PQ_VERIFIER" "$@" >/dev/null 2>"$_co_err" || _co_rc=$?
	if [ "$_co_rc" -eq 0 ]; then
		pq_check_state_tree_safety "$PQ_STATE_DIR" "$_co_root" \
			|| refuse pq-verification-failed "invalid trust state directory"
		return 0
	fi
	_co_msg=$(tr '\n' ' ' <"$_co_err" 2>/dev/null || true)
	if [ "$_co_rc" -eq 64 ]; then
		case $_co_msg in
		*"unrecognized flag: --commit-offer"*) ;;
		*) refuse pq-verification-failed "commit-offer: ${_co_msg}" ;;
		esac
	else
		refuse pq-verification-failed "commit-offer: ${_co_msg}"
	fi

	# Legacy 2.0.102 bridge verifier lacks --commit-offer: delegate to the
	# already-authenticated candidate tree verifier before activation.
	if [ -e "${_co_cand_dir}/bin/solstone-core-sol" ] || [ -L "${_co_cand_dir}/bin/solstone-core-sol" ]; then
		_co_cand_raw="${_co_cand_dir}/bin/solstone-core-sol"
	else
		_co_cand_raw="${_co_cand_dir}/bin/solstone"
	fi
	_co_cand_bin=$(pq_validate_tree_verifier "$_co_cand_raw" "$_co_cand_dir") \
		|| refuse pq-verification-failed "candidate verifier invalid during offer floor commit"
	_co_crc=0
	pq_run_verifier "$_co_cand_bin" "$@" >/dev/null 2>"$_co_err" || _co_crc=$?
	if [ "$_co_crc" -eq 0 ]; then
		pq_check_state_tree_safety "$PQ_STATE_DIR" "$_co_root" \
			|| refuse pq-verification-failed "invalid trust state directory"
		return 0
	fi
	_co_cmsg=$(tr '\n' ' ' <"$_co_err" 2>/dev/null || true)
	if [ "$_co_crc" -eq 64 ]; then
		case $_co_cmsg in
		*"unrecognized flag: --commit-offer"*)
			if [ -e "${PQ_STATE_DIR}/update-auth/offline-offer-floor.json" ] \
				|| [ -L "${PQ_STATE_DIR}/update-auth/offline-offer-floor.json" ] \
				|| [ -e "${PQ_STATE_DIR}/update-auth/offline-offers" ] \
				|| [ -L "${PQ_STATE_DIR}/update-auth/offline-offers" ]; then
				refuse pq-verification-failed "legacy verifiers cannot bypass an existing offline offer floor"
			fi
			if [ "$_co_same_ver" -eq 1 ]; then
				refuse pq-verification-failed "same-version replacement cannot establish offer order with legacy verifiers"
			fi
			return 0
			;;
		esac
	fi
	refuse pq-verification-failed "commit-offer: ${_co_cmsg}"
}

verify_pq_release_set() {
	[ "$PQ_REQUIRED" -eq 1 ] || return 0
	_pq_ver=$VERSION
	if [ -z "$_pq_ver" ]; then
		_pq_ver=$(awk -F= '$1=="version"{print $2; exit}' "$WORK/tree.release" 2>/dev/null || true)
	fi
	case $_pq_ver in
	'' | *[!0-9.]* | *..* | .* | *.)
		refuse pq-verification-failed "cannot determine canonical release version for verification"
		;;
	esac
	_pq_prefix="solstone-journal/${LANE}/${_pq_ver}/${PRODUCT}-${_pq_ver}-${TARGET}"
	verify_pq_target "${_pq_prefix}.manifest.json" "$WORK/tree.manifest.json"
	verify_pq_target "${_pq_prefix}.manifest.json.minisig" "$WORK/tree.manifest.json.minisig"
	verify_pq_target "${_pq_prefix}.release" "$WORK/tree.release"
	verify_pq_target "${_pq_prefix}.sha256" "$WORK/tree.sha256"
	verify_pq_target "${_pq_prefix}.tar.gz" "$WORK/tree.tar.gz"
}

hex_len() {
	printf '%s' "$1" | wc -c | tr -d ' '
}

is_hex() {
	_val=$1
	_len=$2
	[ "$(hex_len "$_val")" -eq "$_len" ] || return 1
	case $_val in
	*[!0-9a-f]*) return 1 ;;
	esac
	return 0
}

digest_file() {
	_path=$1
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$_path" | awk '{print $1}'
		return 0
	fi
	if command -v openssl >/dev/null 2>&1; then
		openssl dgst -sha256 "$_path" | awk '{print $NF}'
		return 0
	fi
	refuse fetcher-missing "sha256"
}

parse_sha256_file() {
	_path=$1
	_want=$2
	[ -n "$_want" ] || refuse digest-mismatch "sha256 sidecar"
	_line=$(awk -v w="$_want" '
		NF < 2 { next }
		{
			name = $2
			base = name
			sub(/^.*\//, "", base)
			if (name == w || base == w) {
				print
				exit
			}
		}
	' "$_path")
	[ -n "$_line" ] || refuse digest-mismatch "sha256 sidecar"
	_digest=${_line%% *}
	is_hex "$_digest" 64 || refuse digest-mismatch "sha256 sidecar"
	printf '%s' "$_digest"
}

# BEGIN shared install_hint
# One copy lives in solstone helpers/install-hint.sh (embedded into install.sh),
# the other in solstone-journal core/distribution/install.sh. Keep the two
# byte-identical: both repositories pin the same SHA-256 of this block.
install_hint() {
	_hint_pkg=$1
	_hint_file=${2:-/etc/os-release}
	_hint_id=
	_hint_like=
	_hint_version=
	if [ -r "$_hint_file" ]; then
		_hint_id=$(awk -F= '$1 == "ID" {gsub(/^"|"$/, "", $2); print $2; exit}' "$_hint_file")
		_hint_like=$(awk -F= '$1 == "ID_LIKE" {gsub(/^"|"$/, "", $2); print $2; exit}' "$_hint_file")
		_hint_version=$(awk -F= '$1 == "VERSION_ID" {gsub(/^"|"$/, "", $2); print $2; exit}' "$_hint_file")
	fi
	case "${_hint_id}:${_hint_version}:${_hint_pkg}" in
	ubuntu:22.04:minisign)
		printf '%s' 'install minisign from https://jedisct1.github.io/minisign/'
		return
		;;
	esac
	case " ${_hint_id} " in
	" fedora ") _hint_family=fedora ;;
	" rhel ") _hint_family=rhel ;;
	*)
		case " ${_hint_id} ${_hint_like} " in
		*" debian "* | *" ubuntu "*) _hint_family=debian ;;
		*" rhel "* | *" centos "*) _hint_family=el ;;
		*" fedora "*) _hint_family=fedora ;;
		*" arch "*) _hint_family=arch ;;
		*" suse "* | *" opensuse "*) _hint_family=suse ;;
		*) _hint_family= ;;
		esac
		;;
	esac
	case "${_hint_family}:${_hint_pkg}" in
	debian:*) printf 'sudo apt install %s' "$_hint_pkg" ;;
	fedora:*) printf 'sudo dnf install %s' "$_hint_pkg" ;;
	el:minisign) printf '%s' "sudo dnf install epel-release && sudo dnf install minisign" ;;
	rhel:minisign) printf '%s' "enable EPEL (https://docs.fedoraproject.org/en-US/epel/) and run sudo dnf install minisign" ;;
	el:* | rhel:*) printf 'sudo dnf install %s' "$_hint_pkg" ;;
	arch:*) printf 'sudo pacman -S %s' "$_hint_pkg" ;;
	suse:*) printf 'sudo zypper install %s' "$_hint_pkg" ;;
	*) printf 'install %s from your distribution'"'"'s packages' "$_hint_pkg" ;;
	esac
}
# END shared install_hint

# BEGIN shared install_verifier
# Keep this block in sync with solstone-journal core/distribution/install.sh.
# The pins cover the unmodified Linux executables from minisign 0.12.
select_minisign() {
	MINISIGN=$(command -v minisign 2>/dev/null) && [ -x "$MINISIGN" ] && return 0
	[ "$3" = online ] || return 1

	case "$1" in
	x86_64) _ms_sha=2c74dffcc1c9a5ee55957c60971998ace2b89f22585631594ec2152c588af8db ;;
	aarch64) _ms_sha=cec9f88be8c975af76854a53b4d49c3d257feae38d916edb0d16fb55aacd3000 ;;
	*) return 1 ;;
	esac
	_ms_dir="$2/verifier"
	_ms_file="$_ms_dir/minisign"
	_ms_url="https://solstone.app/install-tools/minisign/0.12/$1/minisign"
	mkdir -m 0700 "$_ms_dir" || return 1
	# Cap the write even if the server omits a content length.
	(
		ulimit -f 1024 || exit 1
		if command -v curl >/dev/null 2>&1; then
			_ms_status=$(curl -q --proto '=https' -fsS --connect-timeout 10 --max-time 60 \
				-o "$_ms_file" -w '%{http_code}' "$_ms_url") && [ "$_ms_status" = 200 ]
		else
			wget --no-config --https-only --max-redirect=0 --tries=2 --timeout=30 -q -O "$_ms_file" "$_ms_url"
		fi
	) || return 1
	_ms_actual=$(digest_file "$_ms_file") || return 1
	[ "$_ms_actual" = "$_ms_sha" ] || return 1
	chmod 0700 "$_ms_file" || return 1
	MINISIGN=$_ms_file
	# A catalogue can delegate to an older signed journal bootstrap.
	PATH="$_ms_dir:$PATH"
	export PATH
}
# END shared install_verifier

resolve_root_local_minisign() {
	MINISIGN_FROM_ROOT_LOCAL=0
	MINISIGN_ROOT_LOCAL_REJECTED=0
	# pq_check_root_file_provenance returns 0 for non-root; gate explicitly.
	pq_is_root || return 1
	if [ ! -e "$TRUSTED_ROOT_LOCAL_MINISIGN" ] && [ ! -L "$TRUSTED_ROOT_LOCAL_MINISIGN" ]; then
		return 1
	fi
	if pq_check_root_file_provenance "$TRUSTED_ROOT_LOCAL_MINISIGN"; then
		MINISIGN=$TRUSTED_ROOT_LOCAL_MINISIGN
		MINISIGN_FROM_ROOT_LOCAL=1
		return 0
	fi
	MINISIGN_ROOT_LOCAL_REJECTED=1
	return 1
}

manifest_member_digest() {
	_manifest=$1
	_member=$2
	_digest=$(awk -v want="$_member" '
		BEGIN { RS="\""; count=0 }
		$0 == want {
			if ((getline separator) <= 0 || (getline value) <= 0 || separator !~ /^[[:space:]]*:[[:space:]]*$/) next
			count++
			found=value
		}
		END { if (count == 1) print found }
	' "$_manifest")
	is_hex "$_digest" 64 || refuse signature-invalid "signed manifest member ${_member}"
	printf '%s' "$_digest"
}

verify_signed_release_set() {
	_manifest=$1
	_signature=$2
	_archive_name=$3
	_sha_name=$4
	_release_name=$5
	if [ ! -f "$_manifest" ] || [ -L "$_manifest" ]; then
		refuse signature-invalid "manifest missing or not a regular file"
	fi
	if [ ! -f "$_signature" ] || [ -L "$_signature" ]; then
		refuse signature-invalid "signature missing or not a regular file"
	fi
	if [ "$MINISIGN_MODE" = builtin ]; then
		pq_check_root_file_provenance "$PQ_VERIFIER" \
			|| refuse pq-verifier-missing "verifier failed root provenance check"
		if ! pq_run_verifier "$PQ_VERIFIER" update --verify-minisig \
			--pubkey "$MINISIGN_PUBLIC_KEY" \
			--file "$_manifest" \
			--sig "$_signature" >/dev/null 2>&1; then
			refuse signature-invalid "manifest signature"
		fi
	else
		if [ "$MINISIGN_FROM_ROOT_LOCAL" -eq 1 ]; then
			pq_is_root && pq_check_root_file_provenance "$MINISIGN" \
				|| refuse verifier-missing "local minisign at ${MINISIGN} failed root provenance check"
		fi
		_pin=$WORK/solstone-journal-release.pub
		printf '%s\n%s\n' "untrusted comment: minisign public key ${MINISIGN_KEY_ID}" "$MINISIGN_PUBLIC_KEY" >"$_pin"
		if ! "$MINISIGN" -Vm "$_manifest" -x "$_signature" -p "$_pin" >/dev/null 2>&1; then
			refuse signature-invalid "manifest signature"
		fi
	fi
	for _member in "$_archive_name:$WORK/tree.tar.gz" "$_sha_name:$WORK/tree.sha256" "$_release_name:$WORK/tree.release"; do
		_name=${_member%%:*}
		_path=${_member#*:}
		_expected=$(manifest_member_digest "$_manifest" "$_name")
		_actual=$(digest_file "$_path")
		[ "$_expected" = "$_actual" ] || refuse signature-invalid "signed manifest digest for ${_name}"
	done
}

fetch_url() {
	_url=$1
	_dest=$2
	_on_fail=${3:-origin-refused}
	check_origin_url "$_url"
	_hops=0
	_current=$_url
	while [ "$_hops" -le "$MAX_HOPS" ]; do
		check_origin_url "$_current"
		if command -v curl >/dev/null 2>&1; then
			_hdrs=$(mktemp "$WORK/solstone-install-headers-XXXXXX")
			# A stalled transfer times out, not a long one: the journal archive is
			# hundreds of megabytes, so a whole-transfer cap fails slower links.
			_code=$(curl -q -sS --http1.1 --connect-timeout 10 --speed-limit 1 --speed-time 120 --retry 2 --retry-all-errors --retry-delay 1 -D "$_hdrs" -o "$_dest" -w '%{http_code}' "$_current") || _code=000
			_location=$(awk '/^[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]:/{sub(/\r$/,""); sub(/^[^:]*:[[:space:]]*/,""); print; exit}' "$_hdrs")
			rm -f "$_hdrs"
		elif command -v wget >/dev/null 2>&1; then
			_hdrs=$(mktemp "$WORK/solstone-install-headers-XXXXXX")
			# The shell validates each Location before the next request. wget's
			# default redirect following would bypass that origin check.
			if wget --no-config --tries=3 --waitretry=1 --retry-on-http-error=500,502,503,504 --connect-timeout=10 --timeout=120 --max-redirect=0 -qS -O "$_dest" "$_current" 2>"$_hdrs"; then
				_code=200
			else
				_code=$(awk '/^  HTTP\//{print $2; exit}' "$_hdrs")
				# A 200 header does not mean the body finished downloading.
				[ "$_code" != 200 ] || _code=000
			fi
			_location=$(awk '/^[[:space:]]*[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]:/{sub(/\r$/,""); sub(/^[[:space:]]*[^:]*:[[:space:]]*/,""); print; exit}' "$_hdrs")
			rm -f "$_hdrs"
		else
			refuse fetcher-missing
		fi
		case $_code in
		200)
			return 0
			;;
		301 | 302 | 303 | 307 | 308)
			[ -n "$_location" ] || refuse "$_on_fail" "redirect without Location"
			_hops=$((_hops + 1))
			[ "$_hops" -le "$MAX_HOPS" ] || refuse "$_on_fail" "too many redirects"
			case $_location in
			*\?*) refuse origin-refused "redirect with query string" ;;
			http://* | https://*) _next=$_location ;;
			/*)
				_scheme=$(origin_scheme "$_current")
				_auth=$(origin_authority "$_current")
				_next=${_scheme}://${_auth}${_location}
				;;
			*) refuse "$_on_fail" "relative redirect" ;;
			esac
			check_origin_url "$_next"
			[ "$(origin_scheme "$_next")" = "$(origin_scheme "$_current")" ] \
				|| refuse origin-refused "redirect scheme change"
			[ "$(origin_authority "$_next")" = "$(origin_authority "$_current")" ] \
				|| refuse origin-refused "redirect authority change"
			_current=$_next
			;;
		*)
			refuse "$_on_fail" "http ${_code}"
			;;
		esac
	done
	refuse "$_on_fail" "too many redirects"
}

validate_release() {
	_text=$1
	_want_version=$2
	_want_target=$3
	_lines=$(printf '%s\n' "$_text" | awk 'NF{c++} END{print c+0}')
	case $_lines in
	5 | 8 | 11 | 12 | 15) ;;
	*) refuse release-invalid "expected 5 legacy, 8/11 v1, or 12/15 v2 fields" ;;
	esac
	_product=
	_version=
	_target=
	_commit=
	_lock=
	_epoch=
	_window=
	_min_bootstrap=
	_bootstrap_contract=
	_bootstrap_filename=
	_state_reader_min=
	_state_reader_max=
	_archive_prebuild=
	_archive_delivery=
	_archive_invocation=
	_oldifs=$IFS
	IFS=
	while read -r _line; do
		[ -n "$_line" ] || continue
		case $_line in
		*=*) ;;
		*)
			IFS=$_oldifs
			refuse release-invalid "not key=value"
			;;
		esac
		_key=${_line%%=*}
		_val=${_line#*=}
		case $_key in
		product) _product=$_val ;;
		version) _version=$_val ;;
		target) _target=$_val ;;
		commit) _commit=$_val ;;
		lock_sha256) _lock=$_val ;;
		upgrade_epoch) _epoch=$_val ;;
		retention_window) _window=$_val ;;
		min_bootstrap_revision) _min_bootstrap=$_val ;;
		bootstrap_contract_version) _bootstrap_contract=$_val ;;
		bootstrap_filename) _bootstrap_filename=$_val ;;
		state_reader_min) _state_reader_min=$_val ;;
		state_reader_max) _state_reader_max=$_val ;;
		archive_prebuild_input_sha256) _archive_prebuild=$_val ;;
		archive_delivery_contract_sha256) _archive_delivery=$_val ;;
		archive_final_invocation_sha256) _archive_invocation=$_val ;;
		*)
			IFS=$_oldifs
			refuse release-invalid "unexpected key ${_key}"
			;;
		esac
	done <<EOF
$_text
EOF
	IFS=$_oldifs
	[ "$_product" = "$PRODUCT" ] || refuse release-invalid "product"
	case $_version in
	[0-9]*.[0-9]*.[0-9]*) ;;
	*) refuse release-invalid "version must be numeric MAJOR.MINOR.PATCH" ;;
	esac
	[ "$(printf '%s' "$_version" | awk -F. 'NF == 3 && $1 ~ /^[0-9]+$/ && $2 ~ /^[0-9]+$/ && $3 ~ /^[0-9]+$/ { print "yes" }')" = yes ] \
		|| refuse release-invalid "version must be numeric MAJOR.MINOR.PATCH"
	is_hex "$_commit" 40 || refuse release-invalid "commit"
	is_hex "$_lock" 64 || refuse release-invalid "lock_sha256"
	if [ "$_lines" -eq 5 ]; then
		_epoch=unknown
		_window=unknown
		_min_bootstrap=0
	else
		[ -n "$_epoch" ] || refuse release-invalid "upgrade_epoch"
		case $_window in
		'' | *[!0-9]*) refuse release-invalid "retention_window" ;;
		esac
		[ "$_window" -gt 0 ] || refuse release-invalid "retention_window"
		case $_min_bootstrap in
		'' | *[!0-9]*) refuse release-invalid "min_bootstrap_revision" ;;
		esac
	fi
	if [ "$_lines" -ge 12 ]; then
		[ "$_bootstrap_contract" = "$BOOTSTRAP_CONTRACT_VERSION" ] \
			|| refuse release-invalid "bootstrap_contract_version"
		[ "$_bootstrap_filename" = "solstone-journal-${_version}-install.sh" ] \
			|| refuse release-invalid "bootstrap_filename"
		[ "$(printf '%s' "$_state_reader_min" | awk -F. 'NF == 3 && $1 ~ /^[0-9]+$/ && $2 ~ /^[0-9]+$/ && $3 ~ /^[0-9]+$/ { print "yes" }')" = yes ] \
			|| refuse release-invalid "state_reader_min must be numeric MAJOR.MINOR.PATCH"
		[ "$(printf '%s' "$_state_reader_max" | awk -F. 'NF == 3 && $1 ~ /^[0-9]+$/ && $2 ~ /^[0-9]+$/ && $3 ~ /^[0-9]+$/ { print "yes" }')" = yes ] \
			|| refuse release-invalid "state_reader_max must be numeric MAJOR.MINOR.PATCH"
		if version_is_older "$_state_reader_max" "$_state_reader_min"; then
			refuse release-invalid "state_reader_min cannot exceed state_reader_max"
		fi
		if version_is_older "$_version" "$_state_reader_min" || version_is_older "$_state_reader_max" "$_version"; then
			refuse release-invalid "version must fall within state_reader range"
		fi
	fi
	[ "$_target" = "$_want_target" ] || refuse release-invalid "target"
	if [ "$_lines" -eq 11 ] || [ "$_lines" -eq 15 ]; then
		[ "$_target" = macos-arm64 ] \
			|| refuse release-invalid "archive-chain fields are macos-only"
		is_hex "$_archive_prebuild" 64 || refuse release-invalid "archive_prebuild_input_sha256"
		is_hex "$_archive_delivery" 64 || refuse release-invalid "archive_delivery_contract_sha256"
		is_hex "$_archive_invocation" 64 || refuse release-invalid "archive_final_invocation_sha256"
	fi
	if [ -n "$_want_version" ] && [ "$_version" != "$_want_version" ]; then
		refuse version-mismatch "$_version"
	fi
	if [ "$BOOTSTRAP_REVISION" -lt "$_min_bootstrap" ]; then
		REFUSAL_HINT=
		refuse installer-outdated "this install.sh (revision ${BOOTSTRAP_REVISION}) is older than the release's minimum installer revision (${_min_bootstrap}); get the current installer: https://solstone.app/install.sh"
	fi
	RELEASE_VERSION=$_version
	RELEASE_COMMIT=$_commit
	RELEASE_EPOCH=$_epoch
	RELEASE_RETENTION_WINDOW=$_window
	RELEASE_MIN_BOOTSTRAP=$_min_bootstrap
	RELEASE_STATE_READER_MIN=$_state_reader_min
	RELEASE_STATE_READER_MAX=$_state_reader_max
}

member_has_dotdot() {
	_path=$1
	_mhd_oldifs=$IFS
	IFS=/
	# shellcheck disable=SC2086
	set -- $_path
	IFS=$_mhd_oldifs
	for _part in "$@"; do
		[ "$_part" = ".." ] && return 0
	done
	return 1
}

scan_archive() {
	_archive=$1
	_names=$(tar -tzf "$_archive") || refuse release-invalid "unreadable archive"
	_listing=$(tar -tvzf "$_archive") || refuse release-invalid "unreadable archive"
	_oldifs=$IFS
	IFS=
	while read -r _name; do
		[ -n "$_name" ] || continue
		_name=${_name%/}
		case $_name in
		/*) refuse archive-absolute-path "$_name" ;;
		esac
		member_has_dotdot "$_name" && refuse archive-parent-traversal "$_name"
	done <<EOF
$_names
EOF
	IFS=$_oldifs
	_symlinks=$(printf '%s\n' "$_listing" | awk '
		substr($0,1,1)=="l" {
			for (i=1;i<=NF;i++) if ($i=="->") { print $(i-1); break }
		}
	')
	_hardlinks=$(printf '%s\n' "$_listing" | awk 'substr($0,1,1)=="h" {print $NF}')
	if [ -n "$_hardlinks" ]; then
		refuse archive-hardlink-escape "$_hardlinks"
	fi
	IFS=
	while read -r _line; do
		[ -n "$_line" ] || continue
		case $(printf '%s' "$_line" | awk '{print substr($0,1,1)}') in
		l)
			_name=$(printf '%s' "$_line" | awk '{for (i=1;i<=NF;i++) if ($i=="->") {print $(i-1); exit}}')
			_target=$(printf '%s' "$_line" | awk '{for (i=1;i<=NF;i++) if ($i=="->") {print $(i+1); exit}}')
			case $_target in
			/*) refuse archive-symlink-escape "$_name" ;;
			esac
			member_has_dotdot "$_target" && refuse archive-symlink-escape "$_name"
			;;
		esac
	done <<EOF
$_listing
EOF
	IFS=$_oldifs
	IFS=
	while read -r _name; do
		[ -n "$_name" ] || continue
		_name=${_name%/}
		IFS=
		while read -r _link; do
			[ -n "$_link" ] || continue
			case $_name in
			"${_link}"/*) refuse archive-symlink-then-child "$_name" ;;
			esac
		done <<EOF2
$_symlinks
EOF2
	done <<EOF
$_names
EOF
	IFS=$_oldifs
}

flip_current() {
	_prefix=$1
	_dest=$2
	_current=${_prefix}/current
	_rel=versions/${_dest##*/versions/}
	# Not `ln -s "$_rel" "$_tmp"; mv -f "$_tmp" "$_current"`: once an install
	# already exists, `$_current` is a symlink that resolves to a directory,
	# and POSIX `mv` stats its destination -- following the symlink -- to
	# decide whether to move the source INTO that directory rather than
	# replace the link itself. On every upgrade over an existing install (not
	# just a same-version respin) that silently left `current` pointed at the
	# old build while reporting success. `ln -sfn` never dereferences
	# `$_current` to decide that, so it replaces the link itself -- the same
	# primitive this file's own failure-path already trusts to restore
	# `$OLD_CURRENT` below.
	ln -sfn "$_rel" "$_current"
}

restore_previous_current() {
	if [ -n "$OLD_CURRENT" ]; then
		ln -sfn "$OLD_CURRENT" "$CURRENT" || return 1
	else
		rm -f -- "$CURRENT" || return 1
	fi
	if [ "$DEST_CREATED" -eq 1 ]; then
		destination_is_transaction_owned || return 1
		rm -rf -- "$DEST" || return 1
		[ ! -e "$DEST" ] && [ ! -L "$DEST" ] || return 1
		DEST_CREATED=0
	fi
	return 0
}

refuse_after_rollback_failure() {
	_reason=$1
	publish_signal_receipt || true
	SETUP_TRANSACTION_ACTIVE=0
	refuse setup-failed "${_reason}; the previous current target could not be restored; inspect ${CURRENT}, then rerun this same install.sh command"
}

# ~/.profile is read only by login shells: a new terminal window on most
# desktops is not one, zsh never reads it, and bash skips it when
# ~/.bash_profile exists. The journal role's setup installs the managed
# ~/.local/bin/solstone wrapper and puts ~/.local/bin on PATH in those shells'
# own files, so only the cli role, which has no wrapper, also writes this block
# into ~/.bashrc and ~/.zshrc. It writes the ones that exist, as setup does.
# Every copy is the same marked block, and uninstall removes it by its markers.
write_profile() {
	_prefix=$1
	if [ -n "${SOLSTONE_PROFILE:-}" ]; then
		write_one_profile "$_prefix" "$SOLSTONE_PROFILE"
		PROFILE_WRITTEN=$SOLSTONE_PROFILE
		return 0
	fi
	write_one_profile "$_prefix" "$HOME/.profile"
	# shellcheck disable=SC2088
	PROFILE_WRITTEN='~/.profile'
	for _rc in .bashrc .zshrc; do
		[ -f "$HOME/$_rc" ] || continue
		if [ "$ROLE" = cli ]; then
			write_one_profile "$_prefix" "$HOME/$_rc" guarded
			PROFILE_WRITTEN="${PROFILE_WRITTEN}, ~/${_rc}"
			PROFILE_RC=1
		elif grep -Fqx "$PROFILE_BEGIN" "$HOME/$_rc" 2>/dev/null; then
			# A journal install over a cli one: its wrapper is the command now.
			remove_profile_block "$HOME/$_rc"
		fi
	done
}

remove_profile_block() {
	_profile=$1
	_tmp=$(mktemp "$WORK/solstone-install-profile-XXXXXX")
	awk -v begin="$PROFILE_BEGIN" -v end="$PROFILE_END" '
		$0 == begin {skip=1; next}
		$0 == end {skip=0; next}
		skip != 1 {print}
	' "$_profile" >"$_tmp"
	cat "$_tmp" >"$_profile"
	rm -f "$_tmp"
}

write_one_profile() {
	_prefix=$1
	_profile=$2
	_guarded=${3:-}
	_dir=$(dirname "$_profile")
	mkdir -p "$_dir"
	_tmp=$(mktemp "$WORK/solstone-install-profile-XXXXXX")
	if [ -f "$_profile" ]; then
		awk -v begin="$PROFILE_BEGIN" -v end="$PROFILE_END" '
			$0 == begin {skip=1; next}
			$0 == end {skip=0; next}
			skip != 1 {print}
		' "$_profile" >"$_tmp"
	else
		: >"$_tmp"
	fi
	{
		cat "$_tmp"
		printf '%s\n' "$PROFILE_BEGIN"
		if [ -n "$_guarded" ]; then
			# An interactive shell can read this after ~/.profile already did.
			printf 'case ":${PATH}:" in *":%s/current/bin:"*) ;; *) PATH="%s/current/bin${PATH:+:$PATH}" ;; esac\n' "$_prefix" "$_prefix"
		else
			printf 'PATH="%s/current/bin${PATH:+:$PATH}"\n' "$_prefix"
		fi
		printf '%s\n' "export PATH"
		printf '%s\n' "$PROFILE_END"
	} >"${_tmp}.out"
	if [ -f "$_profile" ]; then
		cat "${_tmp}.out" >"$_profile"
	else
		cp "${_tmp}.out" "$_profile"
	fi
	rm -f "$_tmp" "${_tmp}.out"
}

# The umbrella installer owns the handoff when it delegates this bootstrap.
# The journal opens itself with a one-time link (solstone journal open); the
# bare browser address only works while local access is open, so none is printed.
finish_journal_install() {
	[ "$ROLE" = journal ] && [ "$UPGRADE" -eq 0 ] && [ "$NO_START" -eq 0 ] || return 0
	[ "${SOLSTONE_INSTALLER_NO_HANDOFF:-0}" != 1 ] || return 0
	_handoff_port=
	if _handoff_status=$(run_journal_at "$CURRENT" "$VERSION" settings convey status --json); then
		_handoff_url=$(printf '%s\n' "$_handoff_status" | sed -n 's/^[[:space:]]*"dashboard_url"[[:space:]]*:[[:space:]]*"\(http:\/\/localhost:[0-9][0-9]*\)"[[:space:]]*$/\1/p')
		_handoff_port=${_handoff_url##*:}
		case "$_handoff_port" in ''|*[!0-9]*|??????*) _handoff_port= ;; esac
		if [ -n "$_handoff_port" ] && { [ "$_handoff_port" -lt 1 ] || [ "$_handoff_port" -gt 65535 ]; }; then
			_handoff_port=
		fi
	fi
	if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
		if run_journal_at "$CURRENT" "$VERSION" open /init </dev/null >/dev/null 2>&1; then
			printf 'finish setup in the browser that just opened. if you close it, run: solstone journal open /init\n'
		else
			printf 'finish setup: solstone journal open /init\n'
			printf 'the browser could not open. run the command above.\n'
		fi
	else
		printf 'finish setup: solstone journal open /init\n'
		if [ -n "$_handoff_port" ]; then
			# The agent door is 7659 because convey status does not report it.
			printf "from another computer, forward the journal's ports over SSH:\n"
			printf '  ssh -N -L %s:127.0.0.1:%s -L 7659:127.0.0.1:7659 YOUR_LOGIN@JOURNAL_COMPUTER\n' "$_handoff_port" "$_handoff_port"
			printf 'replace YOUR_LOGIN and JOURNAL_COMPUTER with this computer\047s SSH login and address, and keep that terminal open.\n'
			printf 'then run solstone journal open /init --print-url on this computer, and open the link it prints on the other computer within a minute.\n'
		fi
	fi
	printf 'next: add the solstone app on this computer.\n'
	if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
		printf 'after setup, run solstone journal open /app/network/ and choose pair a device to make its pairing link.\n'
	else
		printf 'after setup, run solstone journal open /app/network/ --print-url on this computer, open the link on the other computer within a minute, and choose pair a device to make its pairing link.\n'
	fi
	printf 'linux app setup: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md\n'
}

report_success() {
	_prefix=$1
	printf 'installed %s %s at %s\n' "$PRODUCT" "$VERSION" "$_prefix"
	printf 'lane=%s\n' "$LANE"
	printf 'current -> %s\n' "$(readlink "$_prefix/current")"
	if [ "$NO_PATH" -eq 1 ]; then
		printf 'PATH not updated (--no-path)\n'
	elif [ -n "${SOLSTONE_PROFILE:-}" ]; then
		printf 'PATH updated in %s\n' "$SOLSTONE_PROFILE"
		printf 'to use solstone in this terminal: . %s\n' "$SOLSTONE_PROFILE"
	else
		printf 'PATH updated in %s\n' "${PROFILE_WRITTEN:-~/.profile}"
		# A cli install with no shell rc file has only ~/.profile, which a new
		# terminal window does not read.
		if [ "$ROLE" = journal ] || [ "$PROFILE_RC" -eq 1 ]; then
			printf 'new terminals find solstone. to use it in this one: . ~/.profile\n'
		else
			printf 'to use solstone in this terminal: . ~/.profile\n'
		fi
	fi
	printf 'then: %s --version\n' "$(journal_command_for_version "$VERSION")"
	finish_journal_install
}

package_upgrade_command() {
	if command -v dpkg-query >/dev/null 2>&1 \
		&& dpkg-query -W -f='${Status}' solstone-journal 2>/dev/null | grep -F 'install ok installed' >/dev/null 2>&1; then
		printf '%s' "sudo apt upgrade solstone-journal"
		return 0
	fi
	if command -v rpm >/dev/null 2>&1 && rpm -q solstone-journal >/dev/null 2>&1; then
		printf '%s' "sudo dnf upgrade solstone-journal"
		return 0
	fi
	return 1
}

positive_tree_release() {
	[ -d "$PREFIX/versions" ] && [ ! -L "$PREFIX/versions" ] || return 1
	[ -L "$PREFIX/current" ] || return 1
	_link=$(readlink "$PREFIX/current") || return 1
	case $_link in
	versions/*) _entry=${_link#versions/} ;;
	*) return 1 ;;
	esac
	case $_entry in
	"" | . | .. | */*) return 1 ;;
	esac
	_dest=$PREFIX/versions/$_entry
	[ -d "$_dest" ] && [ ! -L "$_dest" ] || return 1
	[ -f "$_dest/.release" ] && [ ! -L "$_dest/.release" ] || return 1
	[ -f "$_dest/.archive-sha256" ] && [ ! -L "$_dest/.archive-sha256" ] || return 1
	_recorded_digest=$(cat "$_dest/.archive-sha256")
	is_hex "$_recorded_digest" 64 || return 1
	_digest12=$(printf '%s' "$_recorded_digest" | cut -c1-12)
	case $_entry in
	*-"$_digest12") _installed_version=${_entry%"-$_digest12"} ;;
	*) return 1 ;;
	esac
	REFUSAL_HINT="leave the existing tree untouched and run solstone journal setup; if it remains refused, choose a different --prefix"
	validate_release "$(cat "$_dest/.release")" "$_installed_version" "$TARGET"
	REFUSAL_HINT=
	INSTALLED_VERSION=$RELEASE_VERSION
	INSTALLED_DEST=$_dest
	INSTALLED_ARCHIVE_SHA256=$_recorded_digest
	INSTALLED_EPOCH=$RELEASE_EPOCH
	INSTALLED_RETENTION_WINDOW=$RELEASE_RETENTION_WINDOW
	INSTALLED_MIN_BOOTSTRAP_REV=$RELEASE_MIN_BOOTSTRAP
	# shellcheck disable=SC2034
	INSTALLED_STATE_READER_MIN=$RELEASE_STATE_READER_MIN
	# shellcheck disable=SC2034
	INSTALLED_STATE_READER_MAX=$RELEASE_STATE_READER_MAX
	return 0
}

version_is_older() {
	_left=$1
	_right=$2
	awk -v left="$_left" -v right="$_right" '
		function compare_component(a, b, i, ai, bi) {
			sub(/^0+/, "", a)
			sub(/^0+/, "", b)
			if (a == "") a = "0"
			if (b == "") b = "0"
			if (length(a) < length(b)) return -1
			if (length(a) > length(b)) return 1
			for (i = 1; i <= length(a); i++) {
				ai = index("0123456789", substr(a, i, 1))
				bi = index("0123456789", substr(b, i, 1))
				if (ai < bi) return -1
				if (ai > bi) return 1
			}
			return 0
		}
		BEGIN {
			if (split(left, l, ".") != 3 || split(right, r, ".") != 3) exit 2
			for (i = 1; i <= 3; i++) {
				if (l[i] !~ /^[0-9]+$/ || r[i] !~ /^[0-9]+$/) exit 2
				comparison = compare_component(l[i], r[i])
				if (comparison < 0) exit 0
				if (comparison > 0) exit 1
			}
			exit 1
		}' </dev/null
}

validate_installed_destination() {
	_dest=$1
	_digest=$2
	_release_text=$3
	if [ ! -d "$_dest" ] || [ -L "$_dest" ]; then
		refuse route-unknown "the selected version path is not a real directory; leave it untouched and run solstone journal setup"
	fi
	if [ ! -f "$_dest/.release" ] || [ -L "$_dest/.release" ] \
		|| [ ! -f "$_dest/.archive-sha256" ] || [ -L "$_dest/.archive-sha256" ]; then
		refuse route-unknown "the selected version has incomplete provenance; leave it untouched and run solstone journal setup"
	fi
	[ "$(cat "$_dest/.archive-sha256")" = "$_digest" ] \
		|| refuse digest-mismatch "installed destination provenance"
	[ "$(cat "$_dest/.release")" = "$_release_text" ] \
		|| refuse release-invalid "installed destination provenance"
}

validate_prunable_version_dir() {
	_dir=$1
	[ -d "$_dir" ] && [ ! -L "$_dir" ] \
		|| refuse prune-unsafe "not a real version directory: $_dir"
	_name=${_dir##*/}
	case $_name in
	"" | . | .. | */*) refuse prune-unsafe "unsafe version directory name" ;;
	esac
	[ -f "$_dir/.release" ] && [ ! -L "$_dir/.release" ] \
		|| refuse prune-unsafe "missing release provenance: $_name"
	[ -f "$_dir/.archive-sha256" ] && [ ! -L "$_dir/.archive-sha256" ] \
		|| refuse prune-unsafe "missing archive provenance: $_name"
	_digest=$(cat "$_dir/.archive-sha256")
	is_hex "$_digest" 64 || refuse prune-unsafe "invalid archive provenance: $_name"
	_digest12=$(printf '%s' "$_digest" | cut -c1-12)
	case $_name in
	*-"$_digest12") _version=${_name%"-$_digest12"} ;;
	*) refuse prune-unsafe "version directory does not match its archive provenance: $_name" ;;
	esac
	validate_release "$(cat "$_dir/.release")" "$_version" "$TARGET"
	[ "$RELEASE_EPOCH" = "$PRUNE_EPOCH" ] \
		|| refuse prune-unsafe "mixed upgrade epochs under versions/: $_name"
}

# A version directory that something still runs from stays, whatever its age:
# the managed wrapper's SOL_BIN or a service unit naming it, or a running
# program started from it.
version_dir_in_use() {
	_dir=$1
	_real=$(cd "$_dir" 2>/dev/null && pwd -P) || return 0
	for _file in "$HOME/.local/bin/solstone" "$HOME/.local/bin/journal" \
		"${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/solstone.service"; do
		[ -f "$_file" ] || continue
		grep -F -e "$_dir/" -e "$_real/" "$_file" >/dev/null 2>&1 && return 0
	done
	for _exe in /proc/[0-9]*/exe; do
		_target=$(readlink "$_exe" 2>/dev/null) || continue
		case $_target in
		"$_real"/*) return 0 ;;
		esac
	done
	return 1
}

# Run after a successful install or update: the same checks as --prune, in a
# subshell, so a directory they cannot positively identify leaves every version
# in place and the install still succeeds.
prune_after_install() {
	[ "$ROUTE" = tree ] || return 0
	if (
		validate_release "$(cat "$DEST/.release")" "$VERSION" "$TARGET"
		prune_versions after-install "$DEST" "$RELEASE_EPOCH" "$RELEASE_RETENTION_WINDOW"
	) 2>"$WORK/prune.err"; then
		return 0
	fi
	printf 'older versions were left in place: %s\n' "$(tail -n 1 "$WORK/prune.err")"
}

# prune_versions [after-install DEST EPOCH WINDOW]: with no arguments, --prune
# keeps the installed version's window; after an install, the new one's.
prune_versions() {
	_prune_mode=${1:-}
	PRUNE_DEST=${2:-$INSTALLED_DEST}
	PRUNE_EPOCH=${3:-$INSTALLED_EPOCH}
	_prune_window=${4:-$INSTALLED_RETENTION_WINDOW}
	_removed=0
	[ "$ROUTE" = tree ] || refuse prune-unsafe "only a positively identified tree install can be pruned"
	[ "$PRUNE_EPOCH" = "$SUPPORTED_UPGRADE_EPOCH" ] \
		|| refuse retention-policy-unsupported "the current release has no supported retention policy"
	[ "$_prune_window" = "$SUPPORTED_RETENTION_WINDOW" ] \
		|| refuse retention-policy-unsupported "retention_window=${_prune_window}"
	for _candidate in "$PREFIX"/versions/*; do
		validate_prunable_version_dir "$_candidate"
	done
	_kept=1
	_oldifs=$IFS
	IFS='
'
	# shellcheck disable=SC2045
	for _candidate in $(ls -1dt -- "$PREFIX"/versions/* 2>/dev/null); do
		[ "$_candidate" = "$PRUNE_DEST" ] && continue
		if [ "$_kept" -lt "$SUPPORTED_RETENTION_WINDOW" ]; then
			_kept=$((_kept + 1))
			continue
		fi
		# Every candidate was positively identified above, and the current
		# directory is excluded by exact path before this destructive step.
		_live_link=$(readlink "$PREFIX/current") \
			|| refuse prune-unsafe "current changed while pruning; retry"
		_live_current=$PREFIX/$_live_link
		[ "$_candidate" != "$_live_current" ] \
			|| refuse prune-unsafe "current changed while pruning; retry"
		version_dir_in_use "$_candidate" && continue
		rm -rf -- "$_candidate"
		_removed=$((_removed + 1))
	done
	IFS=$_oldifs
	if [ "$_prune_mode" = after-install ]; then
		case $_removed in
		0) ;;
		1) printf 'removed 1 older version; %s and the two installed before it stay\n' "$VERSION" ;;
		*) printf 'removed %s older versions; %s and the two installed before it stay\n' "$_removed" "$VERSION" ;;
		esac
		return 0
	fi
	_count=$(find "$PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
	printf 'retained %s version directories; current -> %s\n' \
		"$_count" "$(readlink "$PREFIX/current")"
}
DEST_IS_INTERRUPTED_CLI_RETRY=0

check_journal_to_cli_transition() {
	_prefix=$1
	[ "$ROUTE" = tree ] || return 0
	if [ "$DEST_IS_INTERRUPTED_CLI_RETRY" -eq 1 ]; then
		return 0
	fi
	if [ "$RECEIPT_FOUND" -eq 0 ]; then
		refuse role-conflict "adopted receipt-less tree cannot transition to role=cli; run 'solstone journal setup --clean-uninstall' then install with --role cli (clean-uninstall removes setup/service ownership without deleting journal records or the verified payload tree)"
	fi
	if [ "$RECEIPT_HAS_ROLE" -eq 0 ]; then
		refuse role-conflict "legacy installation cannot transition to role=cli; run 'solstone journal setup --clean-uninstall' then install with --role cli (clean-uninstall removes setup/service ownership without deleting journal records or the verified payload tree)"
	fi
	for _bin in "$HOME/.local/bin/journal" "$HOME/.local/bin/solstone"; do
		if [ -e "$_bin" ] || [ -L "$_bin" ]; then
			if [ ! -f "$_bin" ] || [ -L "$_bin" ]; then
				refuse role-conflict "wrapper $_bin is not a regular file; leave the artifacts in place and include these diagnostic details in a support request"
			fi
			if grep -F "$_prefix" "$_bin" >/dev/null 2>&1; then
				refuse role-conflict "wrapper $_bin remains bound to this prefix; run 'solstone journal setup --clean-uninstall' then install with --role cli (clean-uninstall removes setup/service ownership without deleting journal records or the verified payload tree)"
			fi
			if grep -E '(SOL_BIN=|exec )' "$_bin" >/dev/null 2>&1; then
				: # foreign wrapper
			else
				refuse role-conflict "ambiguous or malformed wrapper at $_bin; leave the artifacts in place and include these diagnostic details in a support request"
			fi
		fi
	done
	_systemd_svc="$HOME/.config/systemd/user/solstone.service"
	if [ -e "$_systemd_svc" ] || [ -L "$_systemd_svc" ]; then
		if [ -f "$_systemd_svc" ] && grep -F "$_prefix" "$_systemd_svc" >/dev/null 2>&1; then
			refuse role-conflict "systemd service $_systemd_svc remains bound to this prefix; run 'solstone journal setup --clean-uninstall' then install with --role cli (clean-uninstall removes setup/service ownership without deleting journal records or the verified payload tree)"
		fi
	fi
	_launch_agent="$HOME/Library/LaunchAgents/org.solpbc.solstone.plist"
	if [ -e "$_launch_agent" ] || [ -L "$_launch_agent" ]; then
		if [ -f "$_launch_agent" ] && grep -F "$_prefix" "$_launch_agent" >/dev/null 2>&1; then
			refuse role-conflict "launchd unit $_launch_agent remains bound to this prefix; run 'solstone journal setup --clean-uninstall' then install with --role cli (clean-uninstall removes setup/service ownership without deleting journal records or the verified payload tree)"
		fi
	fi
}

verify_candidate_launchers() {
	_dest=$1
	_ver=$2
	[ -x "$_dest/bin/solstone" ] || refuse candidate-invalid "missing or non-executable bin/solstone"
	if pq_is_root; then
		_j_out=$(PATH="$TRUSTED_ROOT_PATH" run_journal_at "$_dest" "$_ver" --version 2>&1) || refuse candidate-invalid "journal version command failed"
	else
		_j_out=$(run_journal_at "$_dest" "$_ver" --version 2>&1) || refuse candidate-invalid "journal version command failed"
	fi
	[ "$_j_out" = "journal (solstone) ${_ver}" ] || refuse candidate-invalid "journal version mismatch: expected 'journal (solstone) ${_ver}', got '${_j_out}'"
	if pq_is_root; then
		_s_out=$(PATH="$TRUSTED_ROOT_PATH" "$_dest/bin/solstone" --version 2>&1) || refuse candidate-invalid "bin/solstone --version failed"
	else
		_s_out=$("$_dest/bin/solstone" --version 2>&1) || refuse candidate-invalid "bin/solstone --version failed"
	fi
	[ "$_s_out" = "solstone ${_ver}" ] || refuse candidate-invalid "bin/solstone version mismatch: expected 'solstone ${_ver}', got '${_s_out}'"
}

check_existing_destination_marker() {
	_dest=$1
	DEST_IS_INTERRUPTED_CLI_RETRY=0
	for _m in "$_dest"/.install-transaction-*; do
		[ -f "$_m" ] || continue
		_marker_role=$(awk -F= '$1=="requested_role"{print $2}' "$_m")
		_marker_no_start=$(awk -F= '$1=="requested_no_start"{print $2}' "$_m")
		[ "$_marker_role" != cli ] || _marker_no_start=0
		if [ -n "$_marker_role" ] && [ "$_marker_role" != "$ROLE" ]; then
			refuse transaction-policy-conflict "prior transaction was for role ${_marker_role}, but requested role is ${ROLE}"
		fi
		if [ -n "$_marker_no_start" ] && [ "$_marker_no_start" != "$NO_START" ]; then
			refuse transaction-policy-conflict "prior transaction requested_no_start was ${_marker_no_start}, but requested no-start is ${NO_START}"
		fi
		if [ "$_marker_role" = "cli" ]; then
			DEST_IS_INTERRUPTED_CLI_RETRY=1
		fi
	done
}

read_receipt() {
	_receipt=$1
	if [ ! -f "$_receipt" ] || [ -L "$_receipt" ]; then
		refuse receipt-invalid "not a regular file: $_receipt"
	fi
	_size=$(wc -c <"$_receipt" | tr -d ' ')
	[ "$_size" -le 4096 ] || refuse receipt-invalid "exceeds 4096 bytes"
	RECEIPT_SCHEMA=
	RECEIPT_LANE=
	RECEIPT_ORIGIN=
	RECEIPT_BOOTSTRAP_REV=0
	RECEIPT_ROUTE=
	RECEIPT_ROLE=
	RECEIPT_JOURNAL_STATE=
	RECEIPT_SERVICE_POLICY=
	RECEIPT_SETUP_STATUS=
	RECEIPT_HAS_ROLE=0
	RECEIPT_SIGNATURE=unknown
	RECEIPT_PQ_VERIFIED=unknown

	_seen_schema=0
	_seen_version=0
	_seen_lane=0
	_seen_origin=0
	_seen_arch=0
	_seen_installer_rev=0
	_seen_bootstrap_rev=0
	_seen_route=0
	_seen_sig=0
	_seen_pq_verif=0
	_seen_role=0
	_seen_journal_state=0
	_seen_service_policy=0
	_seen_setup_status=0

	while IFS= read -r _line || [ -n "$_line" ]; do
		case $_line in
		*=*) ;;
		*) refuse receipt-invalid "not key=value" ;;
		esac
		_key=${_line%%=*}
		_value=${_line#*=}
		case $_key in
		schema_version)
			[ "$_seen_schema" -eq 0 ] || refuse receipt-invalid "duplicate schema_version"
			RECEIPT_SCHEMA=$_value
			_seen_schema=1
			;;
		journal_version)
			[ "$_seen_version" -eq 0 ] || refuse receipt-invalid "duplicate journal_version"
			_seen_version=1
			;;
		lane)
			[ "$_seen_lane" -eq 0 ] || refuse receipt-invalid "duplicate lane"
			RECEIPT_LANE=$_value
			_seen_lane=1
			;;
		origin)
			[ "$_seen_origin" -eq 0 ] || refuse receipt-invalid "duplicate origin"
			RECEIPT_ORIGIN=$_value
			_seen_origin=1
			;;
		architecture)
			[ "$_seen_arch" -eq 0 ] || refuse receipt-invalid "duplicate architecture"
			_seen_arch=1
			;;
		installer_revision)
			[ "$_seen_installer_rev" -eq 0 ] || refuse receipt-invalid "duplicate installer_revision"
			_seen_installer_rev=1
			;;
		bootstrap_revision)
			[ "$_seen_bootstrap_rev" -eq 0 ] || refuse receipt-invalid "duplicate bootstrap_revision"
			RECEIPT_BOOTSTRAP_REV=$_value
			_seen_bootstrap_rev=1
			;;
		route)
			[ "$_seen_route" -eq 0 ] || refuse receipt-invalid "duplicate route"
			RECEIPT_ROUTE=$_value
			_seen_route=1
			;;
		signature_verification)
			[ "$_seen_sig" -eq 0 ] || refuse receipt-invalid "duplicate signature_verification"
			RECEIPT_SIGNATURE=$_value
			_seen_sig=1
			;;
		pq_verification)
			[ "$_seen_pq_verif" -eq 0 ] || refuse receipt-invalid "duplicate pq_verification"
			RECEIPT_PQ_VERIFIED=$_value
			_seen_pq_verif=1
			;;
		role)
			[ "$_seen_role" -eq 0 ] || refuse receipt-invalid "duplicate role"
			RECEIPT_ROLE=$_value
			_seen_role=1
			RECEIPT_HAS_ROLE=1
			;;
		journal_state)
			[ "$_seen_journal_state" -eq 0 ] || refuse receipt-invalid "duplicate journal_state"
			RECEIPT_JOURNAL_STATE=$_value
			_seen_journal_state=1
			;;
		service_policy)
			[ "$_seen_service_policy" -eq 0 ] || refuse receipt-invalid "duplicate service_policy"
			RECEIPT_SERVICE_POLICY=$_value
			_seen_service_policy=1
			;;
		setup_status)
			[ "$_seen_setup_status" -eq 0 ] || refuse receipt-invalid "duplicate setup_status"
			RECEIPT_SETUP_STATUS=$_value
			_seen_setup_status=1
			;;
		*)
			refuse receipt-invalid "unexpected key ${_key}"
			;;
		esac
	done <"$_receipt"

	[ "$_seen_schema" -eq 1 ] || refuse receipt-invalid "schema_version missing"
	[ "$RECEIPT_SCHEMA" = "$RECEIPT_SCHEMA_VERSION" ] \
		|| refuse receipt-schema-unsupported "schema_version=${RECEIPT_SCHEMA}"
	[ "$RECEIPT_ROUTE" = tree ] || refuse receipt-invalid "route=${RECEIPT_ROUTE}"

	case $RECEIPT_LANE in
	release | staging | dev | unknown) ;;
	*) refuse receipt-invalid "lane=${RECEIPT_LANE}" ;;
	esac

	if [ "$_seen_role" -eq 0 ]; then
		RECEIPT_ROLE=journal
	fi
	if [ "$_seen_journal_state" -eq 0 ]; then
		RECEIPT_JOURNAL_STATE=unknown
	fi
	if [ "$_seen_service_policy" -eq 0 ]; then
		RECEIPT_SERVICE_POLICY=start
	fi
	if [ "$_seen_setup_status" -eq 0 ]; then
		RECEIPT_SETUP_STATUS=pending
	fi

	case $RECEIPT_ROLE in
	journal | cli) ;;
	*) refuse receipt-invalid "role=${RECEIPT_ROLE}" ;;
	esac

	case $RECEIPT_JOURNAL_STATE in
	present | unknown) ;;
	*) refuse receipt-invalid "journal_state=${RECEIPT_JOURNAL_STATE}" ;;
	esac

	case $RECEIPT_SERVICE_POLICY in
	start | no-start | none) ;;
	*) refuse receipt-invalid "service_policy=${RECEIPT_SERVICE_POLICY}" ;;
	esac

	case $RECEIPT_SETUP_STATUS in
	complete | pending | not-applicable) ;;
	*) refuse receipt-invalid "setup_status=${RECEIPT_SETUP_STATUS}" ;;
	esac

	case "${RECEIPT_ROLE}:${RECEIPT_SETUP_STATUS}:${RECEIPT_SERVICE_POLICY}" in
	cli:not-applicable:none) ;;
	journal:pending:none | journal:pending:start | journal:pending:no-start) ;;
	journal:complete:start | journal:complete:no-start) ;;
	*)
		refuse receipt-invalid "invalid role/setup_status/service_policy combination: ${RECEIPT_ROLE}/${RECEIPT_SETUP_STATUS}/${RECEIPT_SERVICE_POLICY}"
		;;
	esac

	if [ "$_seen_pq_verif" -eq 1 ] && [ "$RECEIPT_PQ_VERIFIED" != verified ]; then
		refuse receipt-invalid "pq_verification=${RECEIPT_PQ_VERIFIED}"
	fi

	INSTALLED_LANE=$RECEIPT_LANE
	INSTALLED_ORIGIN=$RECEIPT_ORIGIN
	INSTALLED_BOOTSTRAP_REV=$RECEIPT_BOOTSTRAP_REV
	INSTALLED_ROLE=$RECEIPT_ROLE
	INSTALLED_JOURNAL_STATE=$RECEIPT_JOURNAL_STATE
	INSTALLED_SERVICE_POLICY=$RECEIPT_SERVICE_POLICY
	INSTALLED_SETUP_STATUS=$RECEIPT_SETUP_STATUS
	INSTALLED_SIGNATURE=$RECEIPT_SIGNATURE
	INSTALLED_PQ_VERIFIED=$RECEIPT_PQ_VERIFIED
}

# A first install that stops before it publishes `current` (Ctrl-C, a closed
# terminal, a killed process, a failed extract, a declined setup) leaves only
# its own uncommitted work under versions/: `.partial-*` extraction
# directories, or version directories still carrying their
# `.install-transaction-*` marker. The prefix is often a directory that
# already existed, such as ~/.local, so nothing removes versions/ itself. With
# no `current` and no receipt nothing selects that work, and treating it as an
# unknown tree refused every rerun of the same command.
versions_hold_only_unfinished_installs() {
	[ -d "$PREFIX/versions" ] && [ ! -L "$PREFIX/versions" ] || return 1
	for _entry in "$PREFIX/versions"/* "$PREFIX/versions"/.[!.]* "$PREFIX/versions"/..?*; do
		[ -e "$_entry" ] || [ -L "$_entry" ] || continue
		[ -d "$_entry" ] && [ ! -L "$_entry" ] || return 1
		case ${_entry##*/} in
		.partial-*) ;;
		*)
			set -- "$_entry"/.install-transaction-*
			[ -f "$1" ] && [ ! -L "$1" ] || return 1
			;;
		esac
	done
	return 0
}

detect_existing_route() {
	ROUTE=fresh
	RECEIPT_FOUND=0
	_package_command=
	if _package_command=$(package_upgrade_command); then
		_package_present=1
	else
		_package_present=0
	fi
	_tree_shape=0
	if [ -e "$PREFIX/current" ] || [ -L "$PREFIX/current" ] || [ -e "$PREFIX/install-receipt" ] || [ -L "$PREFIX/install-receipt" ]; then
		_tree_shape=1
	elif { [ -e "$PREFIX/versions" ] || [ -L "$PREFIX/versions" ]; } && ! versions_hold_only_unfinished_installs; then
		_tree_shape=1
	fi
	if [ "$_tree_shape" -eq 1 ]; then
		positive_tree_release || refuse route-unknown "$PREFIX/current, $PREFIX/versions or $PREFIX/install-receipt is not from a verified solstone-journal install, so nothing was changed. If any of them are left from an earlier install, move those aside and run this command again; otherwise choose a different --prefix"
		[ "$_package_present" -eq 0 ] || refuse route-unknown "both tree and package routes are present; leave both untouched and choose one"
		ROUTE=tree
		if [ -e "$PREFIX/install-receipt" ] || [ -L "$PREFIX/install-receipt" ]; then
			RECEIPT_FOUND=1
			read_receipt "$PREFIX/install-receipt"
			if [ "$LANE_EXPLICIT" -eq 0 ]; then
				LANE=$RECEIPT_LANE
			fi
		else
			if [ "$LANE_EXPLICIT" -eq 0 ]; then
				LANE=unknown
			fi
		fi
	elif [ "$_package_present" -eq 1 ]; then
		ROUTE=package
		refuse package-route "this install is owned by the package database; run: ${_package_command}"
	elif [ "$UPGRADE" -eq 1 ]; then
		refuse upgrade-not-installed "no installed journal route was detected; run the documented install command without --upgrade"
	fi
	# Run by itself with its default prefix, this installer only updates a
	# journal it installed before. New installs come from the main installer,
	# which runs this one with a prefix of its own.
	if [ "$ROUTE" = fresh ] && [ "$PREFIX_EXPLICIT" -eq 0 ] && [ -z "$ARCHIVE" ]; then
		refuse standalone-retired "to install the journal, run: curl -fsSL https://solstone.app/install.sh | sh -s -- --components ${ROLE}. nothing was changed"
	fi
	case $LANE in
	release | staging | dev | unknown) ;;
	*) refuse lane-invalid "$LANE" ;;
	esac
	[ "$PRUNE" -eq 0 ] || return 0
	if [ "$LANE" = unknown ] && [ -z "$ARCHIVE" ]; then
		refuse lane-unknown "the adopted tree has no lane receipt; rerun with --lane release, staging, or dev"
	fi
}

# Releases before 2.0.30 carry no journal namespace on their solstone command.
# Select by authenticated release version, never retry a failed setup via alias.
journal_command_for_version() {
	case ${1%%-*} in
	'' | 0.* | 1.* | 2.0.[0-9] | 2.0.[12][0-9]) printf '%s' journal ;;
	*) printf '%s' 'solstone journal' ;;
	esac
}

run_journal_at() (
	_rja_dest=$1
	_rja_command=$(journal_command_for_version "$2")
	shift 2
	case $_rja_command in
	journal) exec "$_rja_dest/bin/journal" "$@" ;;
	*) exec "$_rja_dest/bin/solstone" journal "$@" ;;
	esac
)

run_setup() {
	_dest=$1
	[ -x "$_dest/bin/solstone" ] || return 1
	# Build argv structurally. Archive validation intentionally changes IFS while
	# inspecting member names, so a whitespace-packed scalar can become one
	# literal argument if a caller's IFS is empty.
	set -- --yes --installer-transaction
	[ "$NO_START" -eq 0 ] || set -- "$@" --skip-service
	[ "$NO_PATH" -eq 0 ] || set -- "$@" --skip-path
	# The child omits its browser link because this shell prints the handoff, and the assignment stays on this command so this shell still prints it.
	if [ "$ROLE" = journal ] && [ "$UPGRADE" -eq 0 ] && [ "$NO_START" -eq 0 ] && [ "${SOLSTONE_INSTALLER_NO_HANDOFF:-0}" != 1 ]; then
		SOLSTONE_INSTALLER_NO_HANDOFF=1 PATH="$_dest/bin:$PATH" run_journal_at "$_dest" "$VERSION" setup "$@"
	else
		PATH="$_dest/bin:$PATH" run_journal_at "$_dest" "$VERSION" setup "$@"
	fi
}

stage_receipt() {
	_prefix=$1
	_setup_status=${2:-pending}
	_role=${3:-$ROLE}
	_service_policy=${4:-start}
	_journal_state=${5:-unknown}

	_origin=${ORIGIN%/}
	if [ -n "$ARCHIVE" ]; then
		case ${ROUTE}:${INSTALLED_ORIGIN:-} in
		"tree:https://${ORIGIN_HOST}" | "tree:https://${ORIGIN_HOST}"/*)
			_origin=${INSTALLED_ORIGIN%/}
			;;
		*)
			_origin=local
			;;
		esac
	fi
	_line_count=$(printf '%s' "${VERSION}${LANE}${_origin}${TARGET}${RELEASE_COMMIT}${_role}${_journal_state}${_service_policy}${_setup_status}" | wc -l | tr -d ' ')
	[ "$_line_count" -eq 0 ] || refuse receipt-invalid "receipt fields contain a newline"
	RECEIPT_PARTIAL=$(mktemp "$_prefix/.install-receipt-XXXXXX") \
		|| refuse receipt-invalid "cannot stage receipt"
	{
		printf 'schema_version=%s\n' "$RECEIPT_SCHEMA_VERSION"
		printf 'journal_version=%s\n' "$VERSION"
		printf 'lane=%s\n' "$LANE"
		printf 'origin=%s\n' "$_origin"
		printf 'architecture=%s\n' "$TARGET"
		printf 'installer_revision=%s\n' "$RELEASE_COMMIT"
		printf 'bootstrap_revision=%s\n' "$BOOTSTRAP_REVISION"
		printf 'route=tree\n'
		printf 'signature_verification=verified\n'
		if [ "$PQ_REQUIRED" -eq 1 ]; then
			printf 'pq_verification=verified\n'
		fi
		printf 'role=%s\n' "$_role"
		printf 'journal_state=%s\n' "$_journal_state"
		printf 'service_policy=%s\n' "$_service_policy"
		printf 'setup_status=%s\n' "$_setup_status"
	} >"$RECEIPT_PARTIAL" || refuse receipt-invalid "could not stage receipt"
}

mark_receipt_complete() {
	_prefix=$1
	_final_service_policy=$2
	[ -n "$RECEIPT_PARTIAL" ] && [ -f "$RECEIPT_PARTIAL" ] && [ ! -L "$RECEIPT_PARTIAL" ] \
		|| return 1
	_complete_receipt=$(mktemp "$_prefix/.install-receipt-complete-XXXXXX") || return 1
	if ! sed -e 's/^setup_status=pending$/setup_status=complete/' \
		-e "s/^service_policy=.*/service_policy=${_final_service_policy}/" \
		"$RECEIPT_PARTIAL" >"$_complete_receipt" \
		|| ! grep -Fqx 'setup_status=complete' "$_complete_receipt"; then
		rm -f -- "$_complete_receipt"
		return 1
	fi
	if ! mv -f "$_complete_receipt" "$RECEIPT_PARTIAL"; then
		rm -f -- "$_complete_receipt"
		return 1
	fi
	return 0
}

record_reverified_install() {
	RECEIPT_PARTIAL=$(mktemp "$PREFIX/.install-receipt-XXXXXX") \
		|| refuse receipt-invalid "cannot stage receipt"
	sed 's/^signature_verification=skipped$/signature_verification=verified/' \
		"$PREFIX/install-receipt" >"$RECEIPT_PARTIAL" \
		&& grep -Fqx 'signature_verification=verified' "$RECEIPT_PARTIAL" \
		|| refuse receipt-invalid "could not stage reverified receipt"
	if [ "$PQ_REQUIRED" -eq 1 ] && ! grep -Fqx 'pq_verification=verified' "$RECEIPT_PARTIAL"; then
		printf 'pq_verification=verified\n' >>"$RECEIPT_PARTIAL" \
			|| refuse receipt-invalid "could not stage reverified receipt"
	fi
	publish_receipt "$PREFIX"
}

publish_receipt() {
	_prefix=$1
	[ -n "$RECEIPT_PARTIAL" ] && [ -f "$RECEIPT_PARTIAL" ] && [ ! -L "$RECEIPT_PARTIAL" ] \
		|| refuse receipt-invalid "staged receipt is unavailable"
	mv -f "$RECEIPT_PARTIAL" "$_prefix/install-receipt" \
		|| refuse receipt-invalid "could not publish receipt"
	RECEIPT_PARTIAL=
}

compare_dotted_ge() {
	_v1=$1
	_v2=$2
	while [ -n "$_v1" ] || [ -n "$_v2" ]; do
		_c1=${_v1%%.*}
		_c2=${_v2%%.*}
		[ -n "$_c1" ] || _c1=0
		[ -n "$_c2" ] || _c2=0
		if [ "$_c1" -gt "$_c2" ]; then
			return 0
		elif [ "$_c1" -lt "$_c2" ]; then
			return 1
		fi
		case $_v1 in
		*.*) _v1=${_v1#*.} ;;
		*) _v1= ;;
		esac
		case $_v2 in
		*.*) _v2=${_v2#*.} ;;
		*) _v2= ;;
		esac
	done
	return 0
}

find_host_library() {
	_lib_target=$1
	# ldconfig lives in /sbin or /usr/sbin, which a normal user's PATH may lack (Debian).
	for _ldconfig in "$(command -v ldconfig 2>/dev/null || true)" /sbin/ldconfig /usr/sbin/ldconfig; do
		[ -n "$_ldconfig" ] && [ -x "$_ldconfig" ] || continue
		_found=$("$_ldconfig" -p 2>/dev/null | awk -v name="$_lib_target" '$1 == name && /=>/ { print $NF; exit }')
		if [ -n "$_found" ] && [ -f "$_found" ]; then
			printf '%s\n' "$_found"
			return 0
		fi
	done
	for _dir in /lib /lib64 /usr/lib /usr/lib64; do
		if [ -f "$_dir/$_lib_target" ]; then
			printf '%s\n' "$_dir/$_lib_target"
			return 0
		fi
	done
	for _dir in /lib /lib64 /usr/lib /usr/lib64; do
		if [ -d "$_dir" ]; then
			# Multiarch libraries are usually symlinks; accept one only if a regular file is behind it.
			_found=$(find "$_dir" -name "$_lib_target" \( -type f -o -type l \) -exec test -f {} \; -print 2>/dev/null | head -n 1)
			if [ -n "$_found" ] && [ -f "$_found" ]; then
				printf '%s\n' "$_found"
				return 0
			fi
		fi
	done
	return 1
}

refuse_floor() {
	_rf_name=$1
	_rf_detail=$2
	if [ "${UPGRADE:-0}" -eq 1 ]; then
		_rf_detail="${_rf_detail} The current install is untouched and keeps running."
	fi
	refuse "$_rf_name" "$_rf_detail"
}

require_linux_floor() {
	case ${TARGET:-} in
	linux-*) ;;
	*) return 0 ;;
	esac

	_libc_version=
	_libstdcxx_symbols=
	_has_libgomp=0
	_has_libgcc_s=0
	_has_libz=0

	if [ -n "${SOLSTONE_UNAME_S:-}" ] || [ -n "${SOLSTONE_OS_RELEASE:-}" ]; then
		if [ -z "${SOLSTONE_LIBC_VERSION:-}" ]; then
			refuse_floor libc-undetermined "the glibc version could not be determined, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: run the installer on a glibc-based linux such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release."
		fi
		case $SOLSTONE_LIBC_VERSION in
		*[!0-9.]* | .* | *. | *..* | "")
			refuse_floor libc-undetermined "the glibc version could not be determined, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: run the installer on a glibc-based linux such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release."
			;;
		esac
		_libc_version=$SOLSTONE_LIBC_VERSION

		if [ -z "${SOLSTONE_LIBSTDCXX_GLIBCXX:-}" ] || [ "$SOLSTONE_LIBSTDCXX_GLIBCXX" = "missing" ]; then
			_libstdcxx_symbols=missing
		else
			_libstdcxx_symbols=" $SOLSTONE_LIBSTDCXX_GLIBCXX "
		fi

		if [ "${SOLSTONE_LIBGOMP:-}" = "present" ]; then
			_has_libgomp=1
		fi
		if [ "${SOLSTONE_LIBGCC_S:-}" = "present" ]; then
			_has_libgcc_s=1
		fi
		if [ "${SOLSTONE_LIBZ:-}" = "present" ]; then
			_has_libz=1
		fi
	else
		_raw_libc=$(getconf GNU_LIBC_VERSION 2>/dev/null || true)
		_libc_version=${_raw_libc##* }
		if [ -z "$_libc_version" ]; then
			refuse_floor libc-undetermined "the glibc version could not be determined, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: run the installer on a glibc-based linux such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release."
		fi
		case $_libc_version in
		*[!0-9.]* | .* | *. | *..* | "")
			refuse_floor libc-undetermined "the glibc version could not be determined, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: run the installer on a glibc-based linux such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release."
			;;
		esac

		_stdcxx_file=$(find_host_library "libstdc++.so.6" || true)
		if [ -n "$_stdcxx_file" ] && [ -f "$_stdcxx_file" ]; then
			_syms=$(grep -a -o 'GLIBCXX_[0-9.]*' "$_stdcxx_file" 2>/dev/null || true)
			_libstdcxx_symbols=" $(printf '%s' "$_syms" | tr '\n' ' ') "
		else
			_libstdcxx_symbols=missing
		fi

		if find_host_library "libgomp.so.1" >/dev/null 2>&1; then
			_has_libgomp=1
		fi
		if find_host_library "libgcc_s.so.1" >/dev/null 2>&1; then
			_has_libgcc_s=1
		fi
		if find_host_library "libz.so.1" >/dev/null 2>&1; then
			_has_libz=1
		fi
	fi

	if ! compare_dotted_ge "$_libc_version" "2.34"; then
		refuse_floor glibc-too-old "this system has glibc ${_libc_version}, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: move to a release that includes it, such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release, then run this command again."
	fi

	if [ "$_libstdcxx_symbols" = "missing" ]; then
		refuse_floor cxx-runtime-missing "libstdc++.so.6 was not found, and the journal needs the GCC 11 C++ runtime. Nothing was changed. To fix: install libstdc++6 (Debian, Ubuntu) or libstdc++ (Fedora, RHEL), then run this command again."
	fi

	case $_libstdcxx_symbols in
	*" GLIBCXX_3.4.29 "*) ;;
	*)
		refuse_floor cxx-runtime-too-old "the C++ runtime on this system (libstdc++.so.6) is older than GCC 11 (no GLIBCXX_3.4.29), and the journal needs GCC 11 or newer. Nothing was changed. To fix: update libstdc++6 (Debian, Ubuntu) or libstdc++ (Fedora, RHEL), then run this command again."
		;;
	esac

	if [ "$_has_libgomp" -ne 1 ]; then
		refuse_floor runtime-library-missing "libgomp.so.1 was not found, and the journal needs it. Nothing was changed. To fix: install libgomp1 (Debian, Ubuntu) or libgomp (Fedora, RHEL), then run this command again."
	fi

	if [ "$_has_libgcc_s" -ne 1 ]; then
		refuse_floor runtime-library-missing "libgcc_s.so.1 was not found, and the journal needs it. Nothing was changed. To fix: install libgcc-s1 (Debian, Ubuntu) or libgcc (Fedora, RHEL), then run this command again."
	fi

	if [ "$_has_libz" -ne 1 ]; then
		refuse_floor runtime-library-missing "libz.so.1 is missing; install that library"
	fi
}

main() {
	if pq_is_root; then
		PATH="$TRUSTED_ROOT_PATH"
		export PATH
	fi
	parse_args "$@"
	detect_target
	require_linux_floor
	trap cleanup 0
	trap 'handle_signal 129' 1
	trap 'handle_signal 130' 2
	trap 'handle_signal 143' 15
	preflight_root_provenance
	acquire_route_lock
	detect_existing_route
	if [ "$PRUNE" -eq 1 ]; then
		[ -z "$ARCHIVE" ] && [ -z "$SHA256_FILE" ] && [ -z "$RELEASE_FILE" ] \
			&& [ -z "$MANIFEST_FILE" ] && [ -z "$MINISIG_FILE" ] && [ -z "$VERSION" ] \
			&& [ "$UPGRADE" -eq 0 ] && [ "$LANE_EXPLICIT" -eq 0 ] \
			&& [ "$ORIGIN_EXPLICIT" -eq 0 ] \
			&& [ "$NO_PATH" -eq 0 ] && [ "$ROLE_EXPLICIT" -eq 0 ] \
			&& [ "$NO_START" -eq 0 ] \
			&& [ "$PQ_REQUIRED" -eq 0 ] \
			|| refuse prune-unsafe "--prune must be used by itself (plus --prefix if needed)"
		prune_versions
		exit 0
	fi

TMP_ROOT=$(strip_trailing_slashes "${TMPDIR:-/var/tmp}")
if [ ! -d "$TMP_ROOT" ] || [ -L "$TMP_ROOT" ] || [ ! -w "$TMP_ROOT" ]; then
	refuse tmpdir-unusable "$TMP_ROOT"
fi
WORK=$(mktemp -d "$TMP_ROOT/solstone-install-work-XXXXXX") || refuse tmpdir-unusable "$TMP_ROOT"
chmod 0700 "$WORK" || refuse tmpdir-unusable "$TMP_ROOT"

_verifier_mode=offline
if [ -z "$ARCHIVE" ]; then
	if ! command -v curl >/dev/null 2>&1 && ! command -v wget >/dev/null 2>&1; then
		refuse fetcher-missing
	fi
	_verifier_mode=online
fi
prepare_pq_context
if [ "$PQ_REQUIRED" -eq 1 ]; then
	# When minisign is absent on PATH during a bridge update, accept a
	# provenance-verified root local-bin binary before delegating native
	# signature verification to the already-installed static verifier.
	if MINISIGN=$(command -v minisign 2>/dev/null) && [ -x "$MINISIGN" ]; then
		MINISIGN_MODE=cli
	elif resolve_root_local_minisign; then
		MINISIGN_MODE=cli
	else
		MINISIGN_MODE=builtin
	fi
else
	MINISIGN_MODE=cli
	if MINISIGN=$(command -v minisign 2>/dev/null) && [ -x "$MINISIGN" ]; then
		:
	elif resolve_root_local_minisign; then
		:
	elif select_minisign "${TARGET#linux-}" "$WORK" "$_verifier_mode"; then
		:
	else
		_hint="minisign is required to verify this release. To fix: $(install_hint minisign "${SOLSTONE_OS_RELEASE:-/etc/os-release}"), then retry."
		if [ "$MINISIGN_ROOT_LOCAL_REJECTED" -eq 1 ]; then
			_hint="found ${TRUSTED_ROOT_LOCAL_MINISIGN} but rejected it for root provenance (must be a root-owned, non-symlink, non-group/world-writable file under root-owned, non-symlink, non-group/world-writable directories). ${_hint}"
		fi
		refuse verifier-missing "$_hint"
	fi
fi

if [ -n "$ARCHIVE" ]; then
	pq_stage_input_file "$ARCHIVE" "$WORK/tree.tar.gz" 0 "archive" digest-mismatch
	[ -n "$SHA256_FILE" ] || refuse digest-mismatch "sha256 sidecar missing"
	[ -n "$RELEASE_FILE" ] || refuse release-invalid "release sidecar missing"
	pq_stage_input_file "$SHA256_FILE" "$WORK/tree.sha256" 16384 "sha256 sidecar" digest-mismatch
	pq_stage_input_file "$RELEASE_FILE" "$WORK/tree.release" 65536 "release sidecar" release-invalid
	_archive_name=${ARCHIVE##*/}
	_sha_name=${SHA256_FILE##*/}
	_release_name=${RELEASE_FILE##*/}
	[ -n "$MANIFEST_FILE" ] || refuse signature-invalid "manifest sidecar missing"
	[ -n "$MINISIG_FILE" ] || refuse signature-invalid "minisign sidecar missing"
	pq_stage_input_file "$MANIFEST_FILE" "$WORK/tree.manifest.json" 4194304 "manifest sidecar" signature-invalid
	pq_stage_input_file "$MINISIG_FILE" "$WORK/tree.manifest.json.minisig" 16384 "minisign sidecar" signature-invalid
else
	_origin=${ORIGIN%/}
	if [ -z "$VERSION" ]; then
		_latest=$(mktemp "$WORK/solstone-install-latest-XXXXXX")
		fetch_url "${_origin}/solstone-journal/${LANE}/latest" "$_latest" latest-invalid
		_nlines=$(wc -l <"$_latest" | tr -d ' ')
		[ "$_nlines" -eq 1 ] || refuse latest-invalid
		_line=$(cat "$_latest")
		case $_line in
		version=*) ;;
		*) refuse latest-invalid ;;
		esac
		_token=${_line#version=}
		case $_token in
		"" | . | .. | */*) refuse latest-invalid "$_token" ;;
		esac
		VERSION=$_token
	fi
	_base=${PRODUCT}-${VERSION}-${TARGET}
	_object_base="${_origin}/solstone-journal/${LANE}/${VERSION}"
	check_origin_url "${_object_base}/${_base}.tar.gz"
	fetch_url "${_object_base}/${_base}.tar.gz" "$WORK/tree.tar.gz"
	fetch_url "${_object_base}/${_base}.sha256" "$WORK/tree.sha256"
	fetch_url "${_object_base}/${_base}.release" "$WORK/tree.release"
	_archive_name=${_base}.tar.gz
	_sha_name=${_base}.sha256
	_release_name=${_base}.release
	fetch_url "${_object_base}/${_base}.manifest.json" "$WORK/tree.manifest.json"
	fetch_url "${_object_base}/${_base}.manifest.json.minisig" "$WORK/tree.manifest.json.minisig"
fi

verify_pq_release_set

verify_signed_release_set \
	"$WORK/tree.manifest.json" \
	"$WORK/tree.manifest.json.minisig" \
	"$_archive_name" \
	"$_sha_name" \
	"$_release_name"

EXPECTED=$(parse_sha256_file "$WORK/tree.sha256" "$_archive_name")
ACTUAL=$(digest_file "$WORK/tree.tar.gz")
[ "$EXPECTED" = "$ACTUAL" ] || refuse digest-mismatch
DIGEST12=$(printf '%s' "$ACTUAL" | cut -c1-12)

RELEASE_TEXT=$(cat "$WORK/tree.release")
validate_release "$RELEASE_TEXT" "$VERSION" "$TARGET"
VERSION=$RELEASE_VERSION

scan_archive "$WORK/tree.tar.gz"

# A fresh route over an existing versions/ means it holds only an earlier
# unfinished install; this run holds the route lock, so clear it and start over.
if [ "$ROUTE" = fresh ] && { [ -e "$PREFIX/versions" ] || [ -L "$PREFIX/versions" ]; }; then
	versions_hold_only_unfinished_installs \
		|| refuse route-busy "$PREFIX/versions changed during installation; retry"
	rm -rf -- "$PREFIX/versions" \
		|| refuse route-busy "could not clear an unfinished earlier install from $PREFIX/versions; retry"
fi
mkdir -p "$PREFIX/versions"
DEST=$PREFIX/versions/${VERSION}-${DIGEST12}
CURRENT=$PREFIX/current

if [ -e "$DEST" ] || [ -L "$DEST" ]; then
	validate_installed_destination "$DEST" "$ACTUAL" "$RELEASE_TEXT"
	check_existing_destination_marker "$DEST"
	if [ "$PQ_REQUIRED" -eq 1 ] || [ "$INSTALLED_SIGNATURE" = skipped ] || [ "$DEST" != "${INSTALLED_DEST:-}" ]; then
		# Authenticate a retained tree before its launchers can run.
		_checked_tree="$WORK/reverify"
		mkdir "$_checked_tree"
		pq_extract_tar "$WORK/tree.tar.gz" "$_checked_tree" \
			|| refuse release-invalid "could not extract the verified archive"
		printf '%s\n' "$RELEASE_TEXT" >"$_checked_tree/.release"
		printf '%s\n' "$ACTUAL" >"$_checked_tree/.archive-sha256"
		# The bootstrap owns these root-level transaction records.
		for _marker in "$DEST"/.install-transaction-*; do
			[ -f "$_marker" ] && [ ! -L "$_marker" ] || continue
			cp -- "$_marker" "$_checked_tree/${_marker##*/}"
		done
		diff -qr --no-dereference -- "$_checked_tree" "$DEST" >/dev/null 2>&1 \
			|| refuse candidate-invalid "could not verify the installed files against the signed release. Install a newer release."
	fi
fi

DOWNGRADE=0
if [ "$ROUTE" = tree ] && [ "$VERSION" != "$INSTALLED_VERSION" ]; then
	if version_is_older "$VERSION" "$INSTALLED_VERSION"; then
		DOWNGRADE=1
	else
		_version_order=$?
		[ "$_version_order" -eq 1 ] \
			|| refuse version-order-unknown "cannot compare ${VERSION} with ${INSTALLED_VERSION}; reinstall the current version"
	fi
fi
if [ "$DOWNGRADE" -eq 1 ]; then
	refuse downgrade-refused "downgrades and rollbacks are not supported; updates move forward only (${VERSION} < ${INSTALLED_VERSION})"
fi

# A version directory is named `${VERSION}-${DIGEST12}`, so it is already
# content-addressed: a rebuilt archive for the same version that carries
# different bytes lands at a different, brand-new DEST rather than colliding
# with one that exists. Two builds of one version living side by side under
# `versions/` is therefore not a conflict to refuse -- it is exactly what a
# respin before release looks like, and the documented upgrade route (this
# script, then `solstone journal setup`) depends on being able to install it. Refusing
# it here is what made a legitimate newer build of an already-installed
# version un-installable; the digest/release-record checks above this block
# are what still catch a genuinely bad or foreign artifact, and neither one
# is touched by removing this.
#
# The only case handled specially is a true no-op: this exact digest is
# already installed AND `current` already points at it, so nothing on disk
# needs to change.
if [ -e "$DEST" ] && [ -L "$CURRENT" ]; then
	_now=$(readlink "$CURRENT")
	_want=versions/${VERSION}-${DIGEST12}
	if [ "$_now" = "$_want" ] && [ "$ROUTE" = tree ] && [ "$LANE" = "$INSTALLED_LANE" ]; then
		# Validated no-op: re-read release, do not rewrite current.
		validate_release "$(cat "$DEST/.release")" "$VERSION" "$TARGET"
		verify_candidate_launchers "$DEST" "$VERSION"
		if [ "$INSTALLED_SIGNATURE" = skipped ] && [ "$INSTALLED_ROLE" = "$ROLE" ]; then
			case "$INSTALLED_SETUP_STATUS" in
			complete | not-applicable)
				record_reverified_install
				printf 'verified installed %s %s at %s\n' "$PRODUCT" "$VERSION" "$PREFIX"
				exit 0
				;;
			esac
		fi
		if [ "$ROLE" = cli ]; then
			if [ "$INSTALLED_ROLE" = cli ] && [ "$INSTALLED_SETUP_STATUS" = not-applicable ]; then
				commit_pq_offline_offer "$DEST"
				if [ "$NO_PATH" -eq 0 ]; then
					write_profile "$PREFIX"
				fi
				report_success "$PREFIX"
				exit 0
			fi
		elif [ "$ROLE" = journal ]; then
			if [ "$INSTALLED_ROLE" = journal ] && [ "$INSTALLED_SETUP_STATUS" = complete ]; then
				if [ "$INSTALLED_SERVICE_POLICY" = start ]; then
					commit_pq_offline_offer "$DEST"
					if [ "$NO_PATH" -eq 0 ]; then
						write_profile "$PREFIX"
					fi
					report_success "$PREFIX"
					exit 0
				elif [ "$INSTALLED_SERVICE_POLICY" = no-start ] && [ "$NO_START" -eq 1 ]; then
					commit_pq_offline_offer "$DEST"
					if [ "$NO_PATH" -eq 0 ]; then
						write_profile "$PREFIX"
					fi
					report_success "$PREFIX"
					exit 0
				fi
			fi
		fi
	fi
fi

PARTIAL=$PREFIX/versions/.partial-${VERSION}-${DIGEST12}
rm -rf "$PARTIAL"
mkdir -p "$PARTIAL"
if ! pq_extract_tar "$WORK/tree.tar.gz" "$PARTIAL"; then
	rm -rf "$PARTIAL"
	PARTIAL=
	refuse release-invalid "extract failed"
fi
printf '%s\n' "$RELEASE_TEXT" >"$PARTIAL/.release"
printf '%s\n' "$ACTUAL" >"$PARTIAL/.archive-sha256"

if [ "$ROLE" = cli ]; then
	check_journal_to_cli_transition "$PREFIX"
fi
if [ -e "$DEST" ]; then
	_cand_dir=$DEST
else
	_cand_dir=$PARTIAL
fi
verify_candidate_launchers "$_cand_dir" "$VERSION"
commit_pq_offline_offer "$_cand_dir"

OLD_CURRENT=
if [ -L "$CURRENT" ]; then
	OLD_CURRENT=$(readlink "$CURRENT")
fi

if [ -e "$DEST" ]; then
	rm -rf "$PARTIAL"
else
	DEST_OWNER_FILE=$DEST/.install-transaction-${ROUTE_LOCK_TOKEN}
	{
		printf 'token=%s\n' "$ROUTE_LOCK_TOKEN"
		printf 'old_current=%s\n' "${OLD_CURRENT:-}"
		printf 'old_receipt_role=%s\n' "$INSTALLED_ROLE"
		printf 'old_receipt_status=%s\n' "$INSTALLED_SETUP_STATUS"
		printf 'candidate_dest=%s\n' "$DEST"
		printf 'candidate_digest=%s\n' "$ACTUAL"
		printf 'requested_role=%s\n' "$ROLE"
		printf 'requested_no_start=%s\n' "$NO_START"
		printf 'prior_service_policy=%s\n' "$INSTALLED_SERVICE_POLICY"
		printf 'phase=%s\n' "extract"
	} >"$PARTIAL/.install-transaction-${ROUTE_LOCK_TOKEN}"
	_partial_name=${PARTIAL##*/}
	DEST_NESTED_PARTIAL=$DEST/$_partial_name
	DEST_NESTED_MARKER=$DEST_NESTED_PARTIAL/.install-transaction-${ROUTE_LOCK_TOKEN}
	DEST_MOVE_PENDING=1
	if ! mv "$PARTIAL" "$DEST"; then
		if destination_is_transaction_owned; then
			DEST_CREATED=1
		elif path_is_transaction_owned "$DEST_NESTED_PARTIAL" "$DEST_NESTED_MARKER"; then
			rm -rf -- "$DEST_NESTED_PARTIAL"
		fi
		DEST_MOVE_PENDING=0
		refuse route-busy "the selected version path changed during installation; retry"
	fi
	if ! destination_is_transaction_owned; then
		if path_is_transaction_owned "$DEST_NESTED_PARTIAL" "$DEST_NESTED_MARKER"; then
			rm -rf -- "$DEST_NESTED_PARTIAL"
		fi
		PARTIAL=
		DEST_MOVE_PENDING=0
		refuse route-busy "the selected version path changed during installation; leave it untouched and retry"
	fi
	DEST_CREATED=1
	DEST_MOVE_PENDING=0
fi
PARTIAL=

if [ "$ROLE" = cli ]; then
	check_journal_to_cli_transition "$PREFIX"
	verify_candidate_launchers "$DEST" "$VERSION"
	_final_journal_state=$INSTALLED_JOURNAL_STATE
	stage_receipt "$PREFIX" "not-applicable" "cli" "none" "$_final_journal_state"
	if ! flip_current "$PREFIX" "$DEST"; then
		if ! restore_previous_current; then
			refuse_after_rollback_failure "the current flip failed"
		fi
		refuse release-invalid "current flip failed"
	fi
	publish_receipt "$PREFIX"
	rm -f -- "$DEST"/.install-transaction-*
	prune_after_install
	if [ "$NO_PATH" -eq 0 ]; then
		write_profile "$PREFIX"
	fi
	report_success "$PREFIX"
	exit 0
fi

verify_candidate_launchers "$DEST" "$VERSION"
_init_journal_state=present
stage_receipt "$PREFIX" "pending" "journal" "none" "$_init_journal_state"
SETUP_TRANSACTION_ACTIVE=1
if ! flip_current "$PREFIX" "$DEST"; then
	if ! restore_previous_current; then
		refuse_after_rollback_failure "the current flip failed"
	fi
	SETUP_TRANSACTION_ACTIVE=0
	refuse release-invalid "current flip failed"
fi
if run_setup "$DEST"; then
	:
else
	_setup_status=$?
	case $_setup_status in
	1 | 2)
		if ! restore_previous_current; then
			refuse_after_rollback_failure "setup refused before mutation"
		fi
		SETUP_TRANSACTION_ACTIVE=0
		refuse setup-failed "setup refused before mutation and the previous current target was restored; correct the refusal, then rerun this same install.sh command"
		;;
	esac
	publish_receipt "$PREFIX"
	SETUP_TRANSACTION_ACTIVE=0
	if [ "$_setup_status" -eq 80 ]; then
		printf 'setup-failed: model installation did not finish; run %s/bin/%s install-models --variant auto, then rerun this same install.sh command to finish setup\n' "$CURRENT" "$(journal_command_for_version "$VERSION")" >&2
		exit 80
	fi
	refuse setup-failed "current remains on the candidate and its receipt marks setup pending; rerun this same install.sh command"
fi
_final_service_policy=start
[ "$NO_START" -eq 0 ] || _final_service_policy=no-start
if ! mark_receipt_complete "$PREFIX" "$_final_service_policy"; then
	publish_receipt "$PREFIX"
	SETUP_TRANSACTION_ACTIVE=0
	refuse receipt-invalid "setup completed but its receipt remains pending; rerun this same install.sh command"
fi
publish_receipt "$PREFIX"
rm -f -- "$DEST"/.install-transaction-*
SETUP_TRANSACTION_ACTIVE=0
prune_after_install
if [ "$NO_PATH" -eq 0 ]; then
	write_profile "$PREFIX"
fi
report_success "$PREFIX"
exit 0
}

main "$@"
