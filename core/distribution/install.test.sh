#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
#
# POSIX tests for core/distribution/install.sh.

set -eu

# Browser-launch tests use an explicit stub, never the host desktop.
DISPLAY=
WAYLAND_DISPLAY=
export DISPLAY WAYLAND_DISPLAY

# Isolate XDG directories so per-test HOME overrides never read host state
# (for example, a live XDG_DATA_HOME/solstone/update-auth/state.json PQ trigger).
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME XDG_STATE_HOME

SOLSTONE_LIBC_VERSION=2.34
SOLSTONE_LIBSTDCXX_GLIBCXX="GLIBCXX_3.4.29 GLIBCXX_3.4.30"
SOLSTONE_LIBGOMP=present
SOLSTONE_LIBGCC_S=present
SOLSTONE_LIBZ=present
export SOLSTONE_LIBC_VERSION SOLSTONE_LIBSTDCXX_GLIBCXX SOLSTONE_LIBGOMP SOLSTONE_LIBGCC_S SOLSTONE_LIBZ

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
INSTALL_SOURCE=$ROOT/core/distribution/install.sh
INSTALL=
FAILS=0
PASSES=0

say() {
	printf '%s\n' "$*"
}

fail() {
	FAILS=$((FAILS + 1))
	printf 'FAIL %s\n' "$*" >&2
}

pass() {
	PASSES=$((PASSES + 1))
	printf 'ok %s\n' "$*"
}

expect_refuse() {
	_want=$1
	_name=$2
	shift 2
	_out=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
	_status=0
	"$@" >"$_out" 2>&1 || _status=$?
	_text=$(cat "$_out")
	rm -f "$_out"
	if [ "$_status" -eq 0 ]; then
		fail "$_name: expected refusal $_want, succeeded"
		return
	fi
	case $_text in
	*${_want}*) pass "$_name" ;;
	*) fail "$_name: wanted $_want in: $_text" ;;
	esac
}

expect_refuse_exit2() {
	_want=$1
	_name=$2
	shift 2
	_out=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
	_status=0
	"$@" >"$_out" 2>&1 || _status=$?
	_text=$(cat "$_out")
	rm -f "$_out"
	if [ "$_status" -ne 2 ]; then
		fail "$_name: expected exit 2 with $_want, got exit $_status: $_text"
		return
	fi
	case $_text in
	*${_want}*) pass "$_name" ;;
	*) fail "$_name: wanted $_want in: $_text" ;;
	esac
}

make_release() {
	_dest=$1
	_version=$2
	_target=$3
	_min=${4:-1.0.0}
	_max=${5:-$_version}
	printf '%s\n' \
		"product=solstone-journal" \
		"version=${_version}" \
		"target=${_target}" \
		"commit=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" \
		"lock_sha256=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" \
		"upgrade_epoch=journal-v2" \
		"retention_window=3" \
		"min_bootstrap_revision=6" \
		"bootstrap_contract_version=2" \
		"bootstrap_filename=solstone-journal-${_version}-install.sh" \
		"state_reader_min=${_min}" \
		"state_reader_max=${_max}" \
		>"$_dest"
}

make_legacy_release() {
	_dest=$1
	_version=$2
	_target=$3
	printf '%s\n' \
		"product=solstone-journal" \
		"version=${_version}" \
		"target=${_target}" \
		"commit=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" \
		"lock_sha256=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" \
		"upgrade_epoch=journal-v2" \
		"retention_window=3" \
		"min_bootstrap_revision=3" \
		>"$_dest"
}

make_tree_tar() {
	_dest=$1
	_stage=$2
	_setup_script=${3:-"exit 0"}
	_tree_version=${4:-1.0.22}
	case $_tree_version in
	''|0.*|1.*|2.0.[0-9]|2.0.[12][0-9]) _ship_journal=1 ;;
	*) _ship_journal=0 ;;
	esac
	mkdir -p "$_stage/bin"
	if [ "$_ship_journal" = 1 ]; then
		cat <<EOF >"$_stage/bin/journal"
#!/bin/sh
# fixture-build: ok
if [ "\${1:-}" = "--version" ]; then
	_dir=\$(CDPATH= cd -- "\$(dirname "\$0")/.." && pwd)
	_ver=1.0.22
	if [ -f "\$_dir/.release" ]; then
		_ver=\$(awk -F= '\$1=="version"{print \$2}' "\$_dir/.release")
	fi
	printf 'journal (solstone) %s\n' "\$_ver"
	exit 0
fi
if [ "\${1:-}" = settings ]; then
    printf '{\n  "dashboard_url": "http://localhost:%s"\n}\n' "\${SOLSTONE_FIXTURE_PORT:-6123}"
    exit 0
fi
if [ "\${1:-}" = open ]; then
    [ -z "\${SOLSTONE_OPEN_LOG:-}" ] || printf "%s\n" "\$@" >>"\$SOLSTONE_OPEN_LOG"
    exit "\${SOLSTONE_OPEN_EXIT:-0}"
fi
[ -z "\${SOLSTONE_HANDOFF_FLAG_LOG:-}" ] || printf "%s\n" "\${SOLSTONE_INSTALLER_NO_HANDOFF:-}" >"\$SOLSTONE_HANDOFF_FLAG_LOG"
[ -z "\${SOLSTONE_SETUP_ARGS_LOG:-}" ] || printf "%s\n" "\$@" >"\$SOLSTONE_SETUP_ARGS_LOG"
[ -z "\${SOLSTONE_SETUP_PATH_LOG:-}" ] || printf "%s\n" "\$PATH" >"\$SOLSTONE_SETUP_PATH_LOG"
${_setup_script}
EOF
		cat <<EOF >"$_stage/bin/solstone"
#!/bin/sh
# fixture-build: ok
if [ "\${1:-}" = "--version" ]; then
	_dir=\$(CDPATH= cd -- "\$(dirname "\$0")/.." && pwd)
	_ver=1.0.22
	if [ -f "\$_dir/.release" ]; then
		_ver=\$(awk -F= '\$1=="version"{print \$2}' "\$_dir/.release")
	fi
	printf 'solstone %s\n' "\$_ver"
	exit 0
fi
if [ "\${1:-}" = update ]; then
	case "\${2:-}" in
	--verify-trust)
		shift 2
		_tf= _sd= _prev=
		for _a do
			case \$_prev in
			--trust) _tf=\$_a ;;
			--state-dir) _sd=\$_a ;;
			esac
			_prev=\$_a
		done
		[ -f "\$_tf" ] && [ ! -L "\$_tf" ] && [ -n "\$_sd" ] || exit 1
		mkdir -p "\$_sd/update-auth"
		cp -- "\$_tf" "\$_sd/update-auth/state.json"
		exit 0
		;;
	--verify-target)
		[ "\$#" -gt 2 ] || { printf 'usage: solstone update --verify-target --trust FILE --offer FILE\n' >&2; exit 2; }
		shift 2
		_of= _pa= _fi= _sd= _prev=
		for _a do
			case \$_prev in
			--offer) _of=\$_a ;;
			--path) _pa=\$_a ;;
			--file) _fi=\$_a ;;
			--state-dir) _sd=\$_a ;;
			esac
			_prev=\$_a
		done
		[ -f "\$_of" ] && [ -f "\$_fi" ] && [ ! -L "\$_fi" ] && [ -n "\$_sd" ] || { printf 'refused: target-missing\n' >&2; exit 1; }
		_want=\$(awk -v p="\$_pa" '\$1==p{print \$2; exit}' "\$_of")
		[ -n "\$_want" ] || { printf 'refused: target-missing: %s\n' "\$_pa" >&2; exit 1; }
		_got=\$(sha256sum "\$_fi")
		[ "\${_got%% *}" = "\$_want" ] || { printf 'refused: target-mismatch: %s\n' "\$_pa" >&2; exit 1; }
		exit 0
		;;
	--commit-offer)
		shift 2
		_of= _sd= _prev=
		for _a do
			case \$_prev in
			--offer) _of=\$_a ;;
			--state-dir) _sd=\$_a ;;
			esac
			_prev=\$_a
		done
		[ -f "\$_of" ] && [ -n "\$_sd" ] || exit 1
		mkdir -p "\$_sd/update-auth"
		printf '%s\n' "\$(sha256sum "\$_of" | awk '{print \$1}')" >"\$_sd/update-auth/offline-offer-floor.json"
		exit 0
		;;
	esac
fi
if [ "\${1:-}" = journal ]; then
    [ -z "\${SOLSTONE_ROOT_ARGS_LOG:-}" ] || printf "%s\n" "\$@" >"\$SOLSTONE_ROOT_ARGS_LOG"
    shift
    exec "\$(dirname "\$0")/journal" "\$@"
fi
exit 0
EOF
		chmod 755 "$_stage/bin/journal" "$_stage/bin/solstone"
	else
		cat <<EOF >"$_stage/bin/solstone"
#!/bin/sh
# fixture-build: ok
if [ "\${1:-}" = "--version" ]; then
	_dir=\$(CDPATH= cd -- "\$(dirname "\$0")/.." && pwd)
	_ver=1.0.22
	if [ -f "\$_dir/.release" ]; then
		_ver=\$(awk -F= '\$1=="version"{print \$2}' "\$_dir/.release")
	fi
	printf 'solstone %s\n' "\$_ver"
	exit 0
fi
if [ "\${1:-}" = update ]; then
	case "\${2:-}" in
	--verify-trust)
		shift 2
		_tf= _sd= _prev=
		for _a do
			case \$_prev in
			--trust) _tf=\$_a ;;
			--state-dir) _sd=\$_a ;;
			esac
			_prev=\$_a
		done
		[ -f "\$_tf" ] && [ ! -L "\$_tf" ] && [ -n "\$_sd" ] || exit 1
		mkdir -p "\$_sd/update-auth"
		cp -- "\$_tf" "\$_sd/update-auth/state.json"
		exit 0
		;;
	--verify-target)
		[ "\$#" -gt 2 ] || { printf 'usage: solstone update --verify-target --trust FILE --offer FILE\n' >&2; exit 2; }
		shift 2
		_of= _pa= _fi= _sd= _prev=
		for _a do
			case \$_prev in
			--offer) _of=\$_a ;;
			--path) _pa=\$_a ;;
			--file) _fi=\$_a ;;
			--state-dir) _sd=\$_a ;;
			esac
			_prev=\$_a
		done
		[ -f "\$_of" ] && [ -f "\$_fi" ] && [ ! -L "\$_fi" ] && [ -n "\$_sd" ] || { printf 'refused: target-missing\n' >&2; exit 1; }
		_want=\$(awk -v p="\$_pa" '\$1==p{print \$2; exit}' "\$_of")
		[ -n "\$_want" ] || { printf 'refused: target-missing: %s\n' "\$_pa" >&2; exit 1; }
		_got=\$(sha256sum "\$_fi")
		[ "\${_got%% *}" = "\$_want" ] || { printf 'refused: target-mismatch: %s\n' "\$_pa" >&2; exit 1; }
		exit 0
		;;
	--commit-offer)
		shift 2
		_of= _sd= _prev=
		for _a do
			case \$_prev in
			--offer) _of=\$_a ;;
			--state-dir) _sd=\$_a ;;
			esac
			_prev=\$_a
		done
		[ -f "\$_of" ] && [ -n "\$_sd" ] || exit 1
		mkdir -p "\$_sd/update-auth"
		printf '%s\n' "\$(sha256sum "\$_of" | awk '{print \$1}')" >"\$_sd/update-auth/offline-offer-floor.json"
		exit 0
		;;
	esac
fi
if [ "\${1:-}" = journal ]; then
    [ -z "\${SOLSTONE_ROOT_ARGS_LOG:-}" ] || printf "%s\n" "\$@" >"\$SOLSTONE_ROOT_ARGS_LOG"
    shift
    if [ "\${1:-}" = "--version" ]; then
	_dir=\$(CDPATH= cd -- "\$(dirname "\$0")/.." && pwd)
	_ver=1.0.22
	if [ -f "\$_dir/.release" ]; then
		_ver=\$(awk -F= '\$1=="version"{print \$2}' "\$_dir/.release")
	fi
	printf 'journal (solstone) %s\n' "\$_ver"
	exit 0
    fi
    if [ "\${1:-}" = settings ]; then
	printf '{\n  "dashboard_url": "http://localhost:%s"\n}\n' "\${SOLSTONE_FIXTURE_PORT:-6123}"
	exit 0
    fi
    if [ "\${1:-}" = open ]; then
	[ -z "\${SOLSTONE_OPEN_LOG:-}" ] || printf "%s\n" "\$@" >>"\$SOLSTONE_OPEN_LOG"
	exit "\${SOLSTONE_OPEN_EXIT:-0}"
    fi
    [ -z "\${SOLSTONE_HANDOFF_FLAG_LOG:-}" ] || printf "%s\n" "\${SOLSTONE_INSTALLER_NO_HANDOFF:-}" >"\$SOLSTONE_HANDOFF_FLAG_LOG"
    [ -z "\${SOLSTONE_SETUP_ARGS_LOG:-}" ] || printf "%s\n" "\$@" >"\$SOLSTONE_SETUP_ARGS_LOG"
    [ -z "\${SOLSTONE_SETUP_PATH_LOG:-}" ] || printf "%s\n" "\$PATH" >"\$SOLSTONE_SETUP_PATH_LOG"
${_setup_script}
    exit 0
fi
exit 0
EOF
		chmod 755 "$_stage/bin/solstone"
	fi
	tar -C "$_stage" -czf "$_dest" bin
}

sha_sidecar() {
	_archive=$1
	_dest=$2
	sha256sum "$_archive" >"$_dest"
}

make_manifest() {
	_dest=$1
	_archive=$2
	_sha=$3
	_release=$4
	printf '{\n  "product": "solstone-journal",\n  "version": "1.0.22",\n  "target": "%s",\n  "files": {\n    "%s": "%s",\n    "%s": "%s",\n    "%s": "%s"\n  }\n}\n' \
		"$TARGET" \
		"${_archive##*/}" "$(sha256sum "$_archive" | awk '{print $1}')" \
		"${_sha##*/}" "$(sha256sum "$_sha" | awk '{print $1}')" \
		"${_release##*/}" "$(sha256sum "$_release" | awk '{print $1}')" \
		>"$_dest"
}

TMP_ROOT=${TMPDIR:-/var/tmp}
if [ ! -d "$TMP_ROOT" ] || [ ! -w "$TMP_ROOT" ]; then
	printf '%s\n' "tmpdir-unusable: $TMP_ROOT" >&2
	exit 1
fi
BASE=$(mktemp -d "$TMP_ROOT/solstone-install-test-XXXXXX") || {
	printf '%s\n' "tmpdir-unusable: $TMP_ROOT" >&2
	exit 1
}
trap 'rm -rf "$BASE"' 0 1 2 15

# Exercise the release path with a fresh test key and real signatures.
# Isolate the machine-wide package receipt from the build host too.
TEST_SECRET=$BASE/fixture.key
TEST_PUBLIC=$BASE/fixture.pub
TEST_BOOTSTRAP=$BASE/install-test-pins.sh
minisign -G -W -p "$TEST_PUBLIC" -s "$TEST_SECRET" >/dev/null
test_key=$(sed -n '2p' "$TEST_PUBLIC")
test_key_id=$(sed -n '1s/.* //p' "$TEST_PUBLIC")
sed -e 's|/etc/solstone/install.conf|"$HOME/etc/solstone/install.conf"|g' \
	-e "s|^MINISIGN_PUBLIC_KEY=.*|MINISIGN_PUBLIC_KEY=$test_key|" \
	-e "s|^MINISIGN_KEY_ID=.*|MINISIGN_KEY_ID=$test_key_id|" "$INSTALL_SOURCE" >"$TEST_BOOTSTRAP"
chmod 755 "$TEST_BOOTSTRAP"

INSTALL=$BASE/install-fixtures.sh
cat >"$INSTALL" <<EOF
#!/bin/sh
set -eu
TEST_BASE='$BASE'
TEST_SECRET='$TEST_SECRET'
TEST_BOOTSTRAP='$TEST_BOOTSTRAP'
TEST_MINISIGN='$(command -v minisign)'
EOF
cat >>"$INSTALL" <<'EOF'
archive= sha= release= prefix= lane= opt_ver= has_pq=0 prev=
for arg do
	case $prev in
	--archive) archive=$arg ;;
	--sha256) sha=$arg ;;
	--release) release=$arg ;;
	--prefix) prefix=$arg ;;
	--lane) lane=$arg ;;
	--version) opt_ver=$arg ;;
	--pq-verifier|--pq-trust|--pq-offer|--pq-state-dir) has_pq=1 ;;
	esac
	case $arg in
	--pq-verifier=*|--pq-trust=*|--pq-offer=*|--pq-state-dir=*) has_pq=1 ;;
	esac
	prev=$arg
done
if [ -z "$prefix" ] && [ -n "${HOME:-}" ]; then
	prefix="$HOME/.local/solstone-journal"
fi
if [ -f "$archive" ] && [ -f "$sha" ] && [ -f "$release" ]; then
	fixture=$(/usr/bin/mktemp -d "$TEST_BASE/signed-fixture-XXXXXX")
	archive_digest=$(/usr/bin/sha256sum "$archive")
	sha_digest=$(/usr/bin/sha256sum "$sha")
	release_digest=$(/usr/bin/sha256sum "$release")
	printf '{"files":{"%s":"%s","%s":"%s","%s":"%s"}}\n' \
		"${archive##*/}" "${archive_digest%% *}" "${sha##*/}" "${sha_digest%% *}" \
		"${release##*/}" "${release_digest%% *}" >"$fixture/manifest"
	"$TEST_MINISIGN" -S -s "$TEST_SECRET" -m "$fixture/manifest" >/dev/null
	set -- "$@" --manifest "$fixture/manifest" --minisig "$fixture/manifest.minisig"
	if [ "$has_pq" -eq 0 ] && [ -n "$prefix" ]; then
		_sigv=""
		_brev=""
		_pqv=""
		_mbrev=""
		if [ -f "$prefix/install-receipt" ] && [ ! -L "$prefix/install-receipt" ]; then
			_sigv=$(/usr/bin/awk -F= '$1=="signature_verification"{print $2; exit}' "$prefix/install-receipt" 2>/dev/null || true)
			_brev=$(/usr/bin/awk -F= '$1=="bootstrap_revision"{print $2; exit}' "$prefix/install-receipt" 2>/dev/null || true)
			_pqv=$(/usr/bin/awk -F= '$1=="pq_verification"{print $2; exit}' "$prefix/install-receipt" 2>/dev/null || true)
		elif [ -n "$lane" ] && [ -f "$prefix/current/.release" ] && [ ! -L "$prefix/current/.release" ]; then
			_mbrev=$(/usr/bin/awk -F= '$1=="min_bootstrap_revision"{print $2; exit}' "$prefix/current/.release" 2>/dev/null || true)
		fi
		_need_pq=0
		case $_brev in
		[5-9]|[1-9][0-9]*) _need_pq=1 ;;
		esac
		case $_mbrev in
		[5-9]|[1-9][0-9]*) _need_pq=1 ;;
		esac
		[ "$_pqv" != verified ] || _need_pq=1
		_odata=""
		case ${XDG_DATA_HOME:-} in
		/*) _odata="${XDG_DATA_HOME%/}/solstone" ;;
		*)
			case ${HOME:-} in
			/*) _odata="${HOME%/}/.local/share/solstone" ;;
			esac
			;;
		esac
		if [ -n "$_odata" ] && [ -d "$prefix/current" ] && { [ -e "$_odata/update-auth/state.json" ] || [ -e "$_odata/update-auth/offline-offer-floor.json" ]; }; then
			_need_pq=1
		fi
		if [ "$_sigv" != skipped ] && [ "$_need_pq" -eq 1 ]; then
			_iv=$(/usr/bin/readlink -f -- "$prefix/current/bin/solstone" 2>/dev/null || true)
			if [ -n "$_iv" ] && [ -f "$_iv" ] && [ -x "$_iv" ]; then
				_rlane=$lane
				if [ -z "$_rlane" ]; then
					_rlane=$(/usr/bin/awk -F= '$1=="lane"{print $2; exit}' "$prefix/install-receipt" 2>/dev/null || true)
				fi
				[ -n "$_rlane" ] || _rlane=release
				_rver=$opt_ver
				if [ -z "$_rver" ]; then
					_rver=$(/usr/bin/awk -F= '$1=="version"{print $2; exit}' "$release" 2>/dev/null || true)
				fi
				_rtgt=$(/usr/bin/awk -F= '$1=="target"{print $2; exit}' "$release" 2>/dev/null || true)
				_m_digest=$(/usr/bin/sha256sum "$fixture/manifest")
				_ms_digest=$(/usr/bin/sha256sum "$fixture/manifest.minisig")
				_pfx="solstone-journal/${_rlane}/${_rver}/solstone-journal-${_rver}-${_rtgt}"
				printf '%s %s\n%s %s\n%s %s\n%s %s\n%s %s\n' \
					"${_pfx}.manifest.json" "${_m_digest%% *}" \
					"${_pfx}.manifest.json.minisig" "${_ms_digest%% *}" \
					"${_pfx}.release" "${release_digest%% *}" \
					"${_pfx}.sha256" "${sha_digest%% *}" \
					"${_pfx}.tar.gz" "${archive_digest%% *}" >"$fixture/offer"
				printf 'trust-fixture\n' >"$fixture/trust"
				set -- "$@" --pq-verifier "$_iv" --pq-trust "$fixture/trust" --pq-offer "$fixture/offer"
			fi
		fi
	fi
fi
exec "$TEST_BOOTSTRAP" "$@"
EOF
chmod 755 "$INSTALL"

HOST_ARCH=$(uname -m)
case $HOST_ARCH in
x86_64 | amd64) TARGET=linux-x86_64 ;;
aarch64 | arm64) TARGET=linux-aarch64 ;;
*)
	say "skip: unsupported host arch $HOST_ARCH"
	exit 0
	;;
esac
MINISIGN_PUBLIC_KEY_EXPECTED=$(sed -n '2p' "$ROOT/packaging/keys/solstone-journal-release.pub")
if grep -F "MINISIGN_PUBLIC_KEY=$MINISIGN_PUBLIC_KEY_EXPECTED" "$INSTALL_SOURCE" >/dev/null \
	&& grep -F 'MINISIGN_KEY_ID=B44073BF49E0D944' "$INSTALL_SOURCE" >/dev/null; then
	pass "installer pin matches the canonical product key"
else
	fail "installer pin drifted from the canonical product key"
fi

# unsupported-platform
# First native installation after a desktop-only automatic update.
if [ "$(id -u)" -ne 0 ]; then
	da_home="$BASE/desktop-owner"
	da_prefix="$da_home/.local"
	da_data="$da_prefix/share/solstone"
	da_root="$da_prefix/opt/solstone/desktop"
	da_target=2.0.90-0123456789ab
	da_app="$da_root/$da_target/bin/solstone-linux"
	mkdir -p "$da_data" "$da_root/$da_target/bin" "$da_prefix/bin"
	ln -s "$da_target" "$da_root/current"
	ln -s "$da_root/current/bin/solstone-linux" "$da_prefix/bin/solstone-linux"
	cat >"$da_app" <<'EOF_DA_APP'
#!/bin/sh
printf '%s\n' "$2" >> "$HOME/calls"
exit 1
EOF_DA_APP
	chmod +x "$da_app"
	da_digest=$(sha256sum <"$da_app")
	da_digest=${da_digest%% *}
	printf 'test\n' >"$da_home/trust"
	printf 'test\n' >"$da_home/offer"
	for da_role in journal cli; do
		da_receipt="$da_data/install.conf"
		{
			for da_section in solstone component:desktop "component:$da_role"; do
				da_coordinate=2.0.120-r2
				if [ "$da_section" = component:desktop ]; then da_coordinate=2.0.120-r1; fi
				printf '[%s]\nprefix=%s\narch=%s\nroute=tree\norigin=https://updates.solstone.app\nlane=release\nplatform_version=%s\ninstaller_revision=37\n' "$da_section" "$da_prefix" "${TARGET#linux-}" "$da_coordinate"
				case $da_section in
				solstone) printf 'schema_version=1\nphase=complete\nverification=minisign+ml-dsa-65\n' ;;
				component:desktop)
					printf 'role=desktop\nstatus=installed\nversion=2.0.90\nno_start=0\nno_path=1\nverification=minisign\n'
					printf 'archive_sha256=0123456789abaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\npublic_path=%s/bin/solstone-linux\ncurrent=%s/current\ncurrent_target=%s\nexecutable_relpath=bin/solstone-linux\nexecutable_sha256=%s\n' "$da_prefix" "$da_root" "$da_target" "$da_digest"
					;;
				*) printf 'role=%s\nprior_version=\nversion=2.0.120\nstatus=pending\n' "$da_role" ;;
				esac
			done
		} >"$da_receipt"
		da_run() {
			expect_refuse "$1" "$da_role desktop admission $2" env HOME="$da_home" "$TEST_BOOTSTRAP" \
				--role "$da_role" --prefix "$da_prefix" --version 2.0.120 --lane release \
				--pq-verifier "$da_app" --pq-state-dir "$da_data" --pq-trust "$da_home/trust" --pq-offer "$da_home/offer"
		}
		rm -f "$da_home/calls"
		da_run pq-verification-failed bound
		if [ "$(cat "$da_home/calls" 2>/dev/null || true)" = --verify-trust ]; then
			pass "$da_role desktop trust refusal stops before fetch"
		else
			fail "$da_role desktop verifier did not receive exactly one trust request"
		fi
		rm -f "$da_home/calls"
		cp "$da_receipt" "$da_home/good"
		for da_change in 's/archive_sha256=0/archive_sha256=9/' '/^archive_sha256=/d' 's/installer_revision=37/installer_revision=36/' 's/2.0.120-r1/2.0.120-r3/' 's/prior_version=$/prior_version=2.0.119/' 's/status=pending/status=installed/' 's/2.0.120$/2.0.121/' 's/executable_sha256=./executable_sha256=zz/'; do
			sed "$da_change" "$da_home/good" >"$da_receipt"
			da_run pq-verifier-missing bad-record
		done
		cp "$da_home/good" "$da_receipt"
		printf 'status=pending\n' >>"$da_receipt"
		da_run pq-verifier-missing duplicate
		cp "$da_home/good" "$da_receipt"
		mkdir -p "$da_home/etc/solstone"
		: >"$da_home/etc/solstone/install.conf"
		da_run pq-verifier-missing package
		rm "$da_home/etc/solstone/install.conf"
		cp "$da_home/good" "$da_receipt"
		rm "$da_prefix/bin/solstone-linux"
		ln -s "$da_app" "$da_prefix/bin/solstone-linux"
		da_run pq-verifier-missing wrong-link
		rm "$da_prefix/bin/solstone-linux"
		ln -s "$da_root/current/bin/solstone-linux" "$da_prefix/bin/solstone-linux"
		[ ! -e "$da_home/calls" ] || fail "$da_role executed an unbound verifier"
	done
fi

expect_refuse unsupported-platform platform-os \
	env SOLSTONE_UNAME_S=Darwin SOLSTONE_UNAME_M=x86_64 HOME="$BASE/home" \
	"$INSTALL" --prefix "$BASE/p" --version 1.0.22 --archive /nope --sha256 /nope --release /nope

expect_refuse unsupported-platform platform-macos-app-only \
	env SOLSTONE_UNAME_S=Darwin SOLSTONE_UNAME_M=arm64 HOME="$BASE/home" \
	"$INSTALL" --prefix "$BASE/p" --version 1.0.22 --archive /nope --sha256 /nope --release /nope

expect_refuse unsupported-platform platform-arch \
	env SOLSTONE_UNAME_S=Linux SOLSTONE_UNAME_M=ppc64 HOME="$BASE/home" \
	"$INSTALL" --prefix "$BASE/p" --version 1.0.22 --archive /nope --sha256 /nope --release /nope

expect_refuse lane-invalid lane-invalid \
	env HOME="$BASE/home" "$INSTALL" --lane nightly --prefix "$BASE/p" --version 1.0.22 --archive /nope --sha256 /nope --release /nope

# The route lock covers detection, extraction, selection, setup, receipt, and
# pruning. A live owner is never removed by a contender's cleanup.
BUSY_PREFIX=$BASE/busy-prefix
mkdir -p "$BUSY_PREFIX/.solstone-route.lock"
chmod 700 "$BUSY_PREFIX/.solstone-route.lock"
printf '%s\n' 'solstone-route-lock-v1' '0123456789abcdef0123456789abcdef' \
	>"$BUSY_PREFIX/.solstone-route.lock/owner"
chmod 600 "$BUSY_PREFIX/.solstone-route.lock/owner"
expect_refuse route-busy route-lock-is-exclusive \
	env HOME="$BASE/busy-home" "$INSTALL" --prefix "$BUSY_PREFIX" --archive /nope --sha256 /nope --release /nope
if [ -f "$BUSY_PREFIX/.solstone-route.lock/owner" ]; then
	pass "route-lock contender preserves the live owner"
else
	fail "route-lock contender removed the live owner"
fi

STALE_PREFIX=$BASE/stale-prefix
mkdir -p "$STALE_PREFIX/.solstone-route.lock"
chmod 700 "$STALE_PREFIX/.solstone-route.lock"
printf '%s\n' 'solstone-route-lock-v1' 'fedcba9876543210fedcba9876543210' \
	>"$STALE_PREFIX/.solstone-route.lock/owner"
printf '%s\n' '2147483647' >"$STALE_PREFIX/.solstone-route.lock/pid"
chmod 600 "$STALE_PREFIX/.solstone-route.lock/owner" "$STALE_PREFIX/.solstone-route.lock/pid"
expect_refuse digest-mismatch stale-route-lock-is-recovered \
	env HOME="$BASE/stale-home" "$INSTALL" --prefix "$STALE_PREFIX" --archive /nope --sha256 /nope --release /nope
if [ ! -e "$STALE_PREFIX/.solstone-route.lock" ]; then
	pass "recovered stale route lock is released"
else
	fail "stale route lock remained after recovery"
fi

# Run by itself with no prefix, the journal installer no longer starts a new
# installation; the main installer does, and passes its own prefix.
expect_refuse standalone-retired standalone-fresh-install-points-at-the-main-installer \
	env HOME="$BASE/retired-home" \
	"$INSTALL" --version 1.0.22 --role cli
if [ -e "$BASE/retired-home/.local/solstone-journal" ]; then
	fail "a refused standalone install left its prefix behind"
else
	pass "a refused standalone install leaves nothing behind"
fi

# origin-refused
expect_refuse origin-refused origin-http-public \
	env HOME="$BASE/home" \
	"$INSTALL" --prefix "$BASE/p" --version 1.0.22 --origin http://updates.solstone.app

expect_refuse origin-refused origin-other-host \
	env HOME="$BASE/home" \
	"$INSTALL" --prefix "$BASE/p" --version 1.0.22 --origin https://example.com

# Latest-token validation and redirect-hop exhaustion use a deterministic curl
# seam; neither case reaches artifact fetching or installation.
HTTP_BIN=$BASE/http-bin
mkdir -p "$HTTP_BIN"
{
	printf '%s\n' '#!/bin/sh'
	printf '%s\n' 'headers=' 'dest=' 'while [ "$#" -gt 0 ]; do' '  case $1 in' '    -D) headers=$2; shift 2 ;;' '    -o) dest=$2; shift 2 ;;' '    -w) shift 2 ;;' '    -sS|--http1.1) shift ;;' '    *) shift ;;' '  esac' 'done'
	printf '%s\n' 'case ${SOLSTONE_CURL_MODE:-latest-invalid} in'
	printf '%s\n' '  latest-invalid)' "    printf 'HTTP/1.1 200 OK\\r\\n' >\"\$headers\"" "    printf 'not-a-version-token\\n' >\"\$dest\"" "    printf '200'" '    ;;'
	printf '%s\n' '  partial)' "    printf 'HTTP/1.1 200 OK\\r\\n' >\"\$headers\"" "    printf 'partial' >\"\$dest\"" "    printf '200'" '    exit 56' '    ;;'
	printf '%s\n' '  redirect)' "    printf 'HTTP/1.1 302 Found\\r\\nLocation: http://127.0.0.1/again\\r\\n' >\"\$headers\"" "    : >\"\$dest\"" "    printf '302'" '    ;;' 'esac'
} >"$HTTP_BIN/curl"
chmod 755 "$HTTP_BIN/curl"
expect_refuse latest-invalid latest-invalid \
	env PATH="$HTTP_BIN:$PATH" SOLSTONE_CURL_MODE=latest-invalid HOME="$BASE/latest-home" \
	"$INSTALL" --prefix "$BASE/latest-prefix" --origin http://127.0.0.1
expect_refuse latest-invalid redirect-hop-exhaustion \
	env PATH="$HTTP_BIN:$PATH" SOLSTONE_CURL_MODE=redirect HOME="$BASE/redirect-home" \
	"$INSTALL" --prefix "$BASE/redirect-prefix" --origin http://127.0.0.1

expect_refuse origin-refused incomplete-http-200-refuses-before-verification \
	env PATH="$HTTP_BIN:$PATH" SOLSTONE_CURL_MODE=partial HOME="$BASE/partial-home" \
	"$INSTALL" --prefix "$BASE/partial-prefix" --version 1.0.22 --origin http://127.0.0.1

# No curl on PATH: wget must return the redirect to our origin check before
# it can make another request. The stub models wget's automatic-follow default.
WGET_BIN=$BASE/wget-bin
mkdir -p "$WGET_BIN"
for cmd in sh tar sha256sum uname mktemp mkdir cp mv ln cat awk chmod wc tr cut printf dirname rm rmdir ls env od minisign; do
	_path=$(command -v "$cmd" || true)
	[ -n "$_path" ] && ln -s "$_path" "$WGET_BIN/$cmd"
done
cat >"$WGET_BIN/wget" <<'EOF'
#!/bin/sh
if [ "${SOLSTONE_WGET_PARTIAL:-0}" = 1 ]; then
	printf '  HTTP/1.1 200 OK\n' >&2
	exit 4
fi
for arg in "$@"; do
	if [ "$arg" = --max-redirect=0 ]; then
		printf '  HTTP/1.1 302 Found\n  Location: https://outside.invalid/bytes\n' >&2
		exit 8
	fi
done
: >"$SOLSTONE_WGET_LEAK"
exit 0
EOF
chmod 755 "$WGET_BIN/wget"
expect_refuse origin-refused wget-incomplete-http-200-refuses-before-verification \
	env PATH="$WGET_BIN" SOLSTONE_UNAME_S=Linux SOLSTONE_UNAME_M="$HOST_ARCH" \
	SOLSTONE_WGET_PARTIAL=1 HOME="$BASE/wget-partial-home" \
	"$INSTALL" --prefix "$BASE/wget-partial-prefix" --version 1.0.22 --origin http://127.0.0.1
expect_refuse origin-refused wget-redirect-origin-checked \
	env PATH="$WGET_BIN" SOLSTONE_UNAME_S=Linux SOLSTONE_UNAME_M="$HOST_ARCH" \
	SOLSTONE_WGET_LEAK="$BASE/wget-leak" HOME="$BASE/wget-home" \
	"$INSTALL" --prefix "$BASE/wget-prefix" --origin http://127.0.0.1
if [ ! -e "$BASE/wget-leak" ]; then
	pass "wget did not follow the refused redirect"
else
	fail "wget contacted the redirect before the origin check"
fi

# fetcher-missing
BINDIR=$BASE/nofetch
mkdir -p "$BINDIR"
for cmd in sh tar sha256sum uname mktemp mkdir cp mv ln cat awk chmod wc tr cut printf dirname rm rmdir ls env od; do
	_path=$(command -v "$cmd" || true)
	[ -n "$_path" ] && ln -s "$_path" "$BINDIR/$cmd"
done
expect_refuse fetcher-missing fetcher-absent \
	env PATH="$BINDIR" HOME="$BASE/home" SOLSTONE_UNAME_S=Linux SOLSTONE_UNAME_M="$HOST_ARCH" \
	"$INSTALL" --prefix "$BASE/p" --version 1.0.22 --origin https://updates.solstone.app

# good local archive
STAGE=$BASE/stage
ARCHIVE=$BASE/good.tar.gz
SHA=$BASE/good.sha256
REL=$BASE/good.release
make_tree_tar "$ARCHIVE" "$STAGE"
sha_sidecar "$ARCHIVE" "$SHA"
make_release "$REL" 1.0.22 "$TARGET"

# The loopback case below builds with cargo, which finds its toolchain and
# offline registry under the real home.
REAL_CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
REAL_RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
HOME=$BASE/home
mkdir -p "$HOME"
PREFIX=$BASE/prefix
mkdir -p "$PREFIX"
printf 'keep\n' >"$PREFIX/unrelated"
chmod 640 "$PREFIX/unrelated"

# Signature verification binds the fetched archive, checksum sidecar, and
# release record to the signed manifest and uses the product pin embedded in
# the standalone installer.
SIGNED_ARCHIVE=$BASE/signed.tar.gz
SIGNED_SHA=$BASE/signed.sha256
SIGNED_REL=$BASE/signed.release
SIGNED_MANIFEST=$BASE/signed.manifest.json
SIGNED_MINISIG=$BASE/signed.manifest.json.minisig
cp "$ARCHIVE" "$SIGNED_ARCHIVE"
sha_sidecar "$SIGNED_ARCHIVE" "$SIGNED_SHA"
cp "$REL" "$SIGNED_REL"
make_manifest "$SIGNED_MANIFEST" "$SIGNED_ARCHIVE" "$SIGNED_SHA" "$SIGNED_REL"
printf 'fixture signature\n' >"$SIGNED_MINISIG"

VERIFY_BIN=$BASE/verify-bin
mkdir -p "$VERIFY_BIN"
{
	printf '%s\n' '#!/bin/sh'
	printf '%s\n' 'pin=' 'while [ "$#" -gt 0 ]; do' '  case $1 in' '    -p) pin=$2; shift 2 ;;' '    *) shift ;;' '  esac' 'done'
	printf '%s\n' '[ -n "$pin" ] || exit 1'
	printf '%s\n' "grep -F '$MINISIGN_PUBLIC_KEY_EXPECTED' \"\$pin\" >/dev/null || exit 1"
	printf '%s\n' 'exit 0'
} >"$VERIFY_BIN/minisign"
chmod 755 "$VERIFY_BIN/minisign"
if env PATH="$VERIFY_BIN:$PATH" HOME="$BASE/signed-home" \
	"$INSTALL_SOURCE" --prefix "$BASE/signed-prefix" --archive "$SIGNED_ARCHIVE" --sha256 "$SIGNED_SHA" --release "$SIGNED_REL" --manifest "$SIGNED_MANIFEST" --minisig "$SIGNED_MINISIG" >/dev/null; then
	pass "installer verifies the signed release manifest with the pinned key"
else
	fail "signed release manifest verification"
fi

cp "$SIGNED_ARCHIVE" "$BASE/signed-original.tar.gz"
printf 'tamper\n' >>"$SIGNED_ARCHIVE"
sha_sidecar "$SIGNED_ARCHIVE" "$SIGNED_SHA"
expect_refuse signature-invalid signature-binds-archive \
	env PATH="$VERIFY_BIN:$PATH" HOME="$BASE/tampered-archive-home" \
	"$INSTALL_SOURCE" --prefix "$BASE/tampered-archive-prefix" --archive "$SIGNED_ARCHIVE" --sha256 "$SIGNED_SHA" --release "$SIGNED_REL" --manifest "$SIGNED_MANIFEST" --minisig "$SIGNED_MINISIG"
cp "$BASE/signed-original.tar.gz" "$SIGNED_ARCHIVE"
sha_sidecar "$SIGNED_ARCHIVE" "$SIGNED_SHA"

FAIL_VERIFY_BIN=$BASE/fail-verify-bin
mkdir -p "$FAIL_VERIFY_BIN"
printf '%s\n' '#!/bin/sh' 'exit 1' >"$FAIL_VERIFY_BIN/minisign"
chmod 755 "$FAIL_VERIFY_BIN/minisign"
expect_refuse signature-invalid signature-refuses-tampered-manifest \
	env PATH="$FAIL_VERIFY_BIN:$PATH" HOME="$BASE/tampered-manifest-home" \
	"$INSTALL_SOURCE" --prefix "$BASE/tampered-manifest-prefix" --archive "$SIGNED_ARCHIVE" --sha256 "$SIGNED_SHA" --release "$SIGNED_REL" --manifest "$SIGNED_MANIFEST" --minisig "$SIGNED_MINISIG"

# Current releases enter setup through the owned canonical binary, preserving
# the namespace exactly once and each option as a separate argument.
CANONICAL_ARCHIVE=$BASE/canonical.tar.gz
CANONICAL_SHA=$BASE/canonical.sha256
CANONICAL_REL=$BASE/canonical.release
CANONICAL_ARGS=$BASE/canonical-args
make_tree_tar "$CANONICAL_ARCHIVE" "$BASE/canonical-stage" "exit 0" "2.0.30"
sha_sidecar "$CANONICAL_ARCHIVE" "$CANONICAL_SHA"
make_release "$CANONICAL_REL" 2.0.30 "$TARGET"
if env HOME="$BASE/canonical-home" SOLSTONE_ROOT_ARGS_LOG="$CANONICAL_ARGS" \
    "$INSTALL" --prefix "$BASE/canonical prefix" --no-path --no-start \
    --archive "$CANONICAL_ARCHIVE" --sha256 "$CANONICAL_SHA" --release "$CANONICAL_REL" \
    >"$BASE/canonical.out" 2>&1; then
    printf '%s\n' journal setup --yes --installer-transaction --skip-service --skip-path >"$BASE/canonical-expected"
    if cmp "$CANONICAL_ARGS" "$BASE/canonical-expected" \
        && grep -F 'then: solstone journal --version' "$BASE/canonical.out" >/dev/null \
        && [ -x "$BASE/canonical prefix/current/bin/solstone" ] \
        && [ ! -e "$BASE/canonical prefix/current/bin/journal" ]; then
        pass "current installer invokes canonical setup with separate namespace and option arguments"
    else
        fail "canonical setup arguments or next command changed"
    fi
else
    fail "canonical install failed: $(cat "$BASE/canonical.out")"
fi

# The install_hint block is shared byte-for-byte with solstone helpers/install-hint.sh,
# which pins the same digest. Change both copies and both pins together.
SHARED_INSTALL_HINT_SHA256=04cfc9ebb8d4a4c5f786399b50a8582d7f197d26b9cdd06543a3be78d412842e
HINT_BLOCK=$BASE/install-hint.sh
sed -n '/^# BEGIN shared install_hint$/,/^# END shared install_hint$/p' "$INSTALL_SOURCE" >"$HINT_BLOCK"
if [ "$(sha256sum "$HINT_BLOCK" | awk '{print $1}')" = "$SHARED_INSTALL_HINT_SHA256" ]; then
	pass "install_hint block matches the platform installer's pinned copy"
else
	fail "install_hint block drifted from the pinned shared copy"
fi
for _hint_case in \
	'ID=fedora|sudo dnf install minisign' \
	'ID="almalinux" ID_LIKE="rhel centos fedora"|sudo dnf install epel-release \&\& sudo dnf install minisign' \
	'ID=ubuntu ID_LIKE=debian|sudo apt install minisign' \
	'ID=ubuntu ID_LIKE=debian VERSION_ID=22.04|install minisign from https://jedisct1.github.io/minisign/' \
	'ID=arch|sudo pacman -S minisign' \
	'ID=nixos|install minisign from your distribution'"'"'s packages'; do
	_hint_os=${_hint_case%%|*}
	_hint_want=$(printf '%s' "${_hint_case#*|}" | sed 's/\\&/\&/g')
	printf '%s\n' $_hint_os >"$BASE/os-release-case"
	_hint_got=$(sh -c '. "$1"; install_hint minisign "$2"' sh "$HINT_BLOCK" "$BASE/os-release-case")
	if [ "$_hint_got" = "$_hint_want" ]; then
		pass "install_hint: $_hint_os"
	else
		fail "install_hint: $_hint_os gave '$_hint_got', wanted '$_hint_want'"
	fi
done
printf '%s\n' 'ID=arch' >"$BASE/os-release-arch"
expect_refuse "verifier-missing: minisign is required to verify this release. To fix: sudo pacman -S minisign, then retry." verifier-missing-names-install-command \
	env PATH="$BINDIR" HOME="$BASE/verifier-home" SOLSTONE_UNAME_S=Linux SOLSTONE_UNAME_M="$HOST_ARCH" SOLSTONE_OS_RELEASE="$BASE/os-release-arch" \
	"$INSTALL_SOURCE" --prefix "$BASE/verifier-prefix" --archive "$SIGNED_ARCHIVE" --sha256 "$SIGNED_SHA" --release "$SIGNED_REL" --manifest "$SIGNED_MANIFEST" --minisig "$SIGNED_MINISIG"

HAPPY_OUT=$BASE/happy.out
SETUP_PATH_LOG=$BASE/happy-setup-path
AMBIENT_PRODUCT_BIN=$BASE/ambient-product-bin
mkdir -p "$AMBIENT_PRODUCT_BIN"
printf '%s\n' '#!/bin/sh' 'exit 99' >"$AMBIENT_PRODUCT_BIN/journal"
cp "$AMBIENT_PRODUCT_BIN/journal" "$AMBIENT_PRODUCT_BIN/solstone"
chmod 755 "$AMBIENT_PRODUCT_BIN/journal" "$AMBIENT_PRODUCT_BIN/solstone"
if ! env PATH="$AMBIENT_PRODUCT_BIN:$PATH" HOME="$HOME" SOLSTONE_PROFILE="$HOME/.profile" \
	SOLSTONE_SETUP_PATH_LOG="$SETUP_PATH_LOG" \
	"$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$HAPPY_OUT"; then
	fail "happy-path install"
else
	pass "happy-path install"
fi
SETUP_VERSION_DIR=$(readlink "$PREFIX/current")
case $(cat "$SETUP_PATH_LOG" 2>/dev/null) in
"$PREFIX/$SETUP_VERSION_DIR/bin:"*) pass "setup PATH selects candidate before ambient product commands" ;;
*) fail "setup PATH did not select candidate first: $(cat "$SETUP_PATH_LOG" 2>/dev/null)" ;;
esac
if grep -F "installed solstone-journal 1.0.22 at $PREFIX" "$HAPPY_OUT" >/dev/null \
	&& grep -F "lane=release" "$HAPPY_OUT" >/dev/null \
	&& grep -F "current ->" "$HAPPY_OUT" >/dev/null \
	&& grep -F "PATH updated in $HOME/.profile" "$HAPPY_OUT" >/dev/null \
	&& grep -F "then: journal --version" "$HAPPY_OUT" >/dev/null; then
	pass "success prints version, prefix, and PATH"
else
	fail "success prints version, prefix, and PATH: $(cat "$HAPPY_OUT")"
fi
if grep -F 'schema_version=1' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'journal_version=1.0.22' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'lane=release' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'origin=local' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F "architecture=$TARGET" "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'installer_revision=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'bootstrap_revision=6' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'route=tree' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'signature_verification=verified' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'role=journal' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'journal_state=present' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=start' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=complete' "$PREFIX/install-receipt" >/dev/null; then
	pass "tree install writes the forward-readable receipt"
else
	fail "tree install receipt: $(cat "$PREFIX/install-receipt" 2>/dev/null)"
fi
if [ ! -e "$PREFIX/.solstone-route.lock" ]; then
	pass "successful install releases the route lock"
else
	fail "successful install left the route lock"
fi

# A skipped tree can earn a verified receipt at the same digest. Changed
# files must fail before the installed launcher runs or the receipt changes.
REVERIFY_PREFIX=$BASE/reverify-prefix
REVERIFY_HOME=$BASE/reverify-home
reverify_install() {
	env HOME="$REVERIFY_HOME" "$INSTALL" --prefix "$REVERIFY_PREFIX" --role cli --no-path \
		--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
}
reverify_install >/dev/null
sed 's/^signature_verification=verified$/signature_verification=skipped/' \
	"$REVERIFY_PREFIX/install-receipt" >"$BASE/skipped-receipt"
cp "$BASE/skipped-receipt" "$REVERIFY_PREFIX/install-receipt"
REVERIFY_CURRENT=$(readlink "$REVERIFY_PREFIX/current")
REVERIFY_LAUNCHER=$REVERIFY_PREFIX/current/bin/solstone
cp "$REVERIFY_LAUNCHER" "$BASE/reverify-launcher"
printf '#!/bin/sh\ntouch "%s"\nexit 99\n' "$BASE/unverified-launch" >"$REVERIFY_LAUNCHER"
expect_refuse candidate-invalid skipped-recovery-refuses-changed-launcher reverify_install
if [ ! -e "$BASE/unverified-launch" ] && cmp -s "$BASE/skipped-receipt" "$REVERIFY_PREFIX/install-receipt"; then
	pass "failed verification preserves the skipped receipt and runs no launcher"
else
	fail "failed verification executed an unverified launcher or changed its receipt"
fi
cp "$BASE/reverify-launcher" "$REVERIFY_LAUNCHER"
if reverify_install >/dev/null \
	&& [ "$(readlink "$REVERIFY_PREFIX/current")" = "$REVERIFY_CURRENT" ] \
	&& grep -Fqx 'signature_verification=verified' "$REVERIFY_PREFIX/install-receipt" \
	&& grep -Fqx 'origin=local' "$REVERIFY_PREFIX/install-receipt"; then
	pass "same-digest recovery verifies the tree and preserves its origin"
else
	fail "same-digest recovery did not preserve the current tree and origin"
fi

RECOVERY_SERVICE_PREFIX=$BASE/reverify-service-prefix
env HOME="$REVERIFY_HOME" "$INSTALL" --prefix "$RECOVERY_SERVICE_PREFIX" --no-path --no-start \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
sed 's/^signature_verification=verified$/signature_verification=skipped/' \
	"$RECOVERY_SERVICE_PREFIX/install-receipt" >"$BASE/skipped-service-receipt"
cp "$BASE/skipped-service-receipt" "$RECOVERY_SERVICE_PREFIX/install-receipt"
env HOME="$REVERIFY_HOME" SOLSTONE_SETUP_PATH_LOG="$BASE/recovery-service-setup" "$INSTALL" \
	--prefix "$RECOVERY_SERVICE_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
if [ ! -e "$BASE/recovery-service-setup" ] && [ ! -e "$REVERIFY_HOME/.profile" ] \
	&& grep -Fqx 'service_policy=no-start' "$RECOVERY_SERVICE_PREFIX/install-receipt" \
	&& grep -Fqx 'signature_verification=verified' "$RECOVERY_SERVICE_PREFIX/install-receipt"; then
	pass "same-digest recovery preserves service and PATH choices"
else
	fail "same-digest recovery changed service or PATH choices"
fi

# A nondefault journal port is carried through desktop and headless setup.
HANDOFF_BIN=$BASE/handoff-bin
HANDOFF_OPENED=$BASE/handoff-opened
HANDOFF_FLAG_LOG=$BASE/handoff-flag.log
mkdir -p "$HANDOFF_BIN"
printf '%s\n' '#!/bin/sh' 'printf "%s\n" "$@" >> "$HANDOFF_OPENED"' 'exit "${HANDOFF_OPEN_EXIT:-0}"' >"$HANDOFF_BIN/xdg-open"
chmod 755 "$HANDOFF_BIN/xdg-open"
HANDOFF_OPEN_LOG=$BASE/handoff-open.log
export HANDOFF_OPENED
rm -f "$HANDOFF_OPENED" "$HANDOFF_FLAG_LOG" "$HANDOFF_OPEN_LOG"
if env PATH="$HANDOFF_BIN:$PATH" DISPLAY=:1 HOME="$BASE/handoff-home" \
	SOLSTONE_HANDOFF_FLAG_LOG="$HANDOFF_FLAG_LOG" SOLSTONE_OPEN_LOG="$HANDOFF_OPEN_LOG" \
	"$INSTALL" --prefix "$BASE/handoff-prefix" --no-path --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$BASE/handoff.out" \
	&& [ "$(cat "$HANDOFF_OPEN_LOG")" = "$(printf 'open\n/init')" ] \
	&& [ ! -e "$HANDOFF_OPENED" ] \
	&& ! grep -F 'http://localhost' "$BASE/handoff.out" >/dev/null \
	&& [ "$(grep -c -F 'finish setup in the browser' "$BASE/handoff.out" || true)" -eq 1 ] \
	&& [ "$(cat "$HANDOFF_FLAG_LOG")" = '1' ]; then
	pass "graphical install opens setup once through the journal's one-time link"
else
	fail "graphical install did not open setup once through the journal"
fi
rm -f "$HANDOFF_OPENED" "$HANDOFF_FLAG_LOG" "$HANDOFF_OPEN_LOG"
if env PATH="$HANDOFF_BIN:$PATH" DISPLAY=:1 HOME="$BASE/handoff-home" \
	SOLSTONE_HANDOFF_FLAG_LOG="$HANDOFF_FLAG_LOG" SOLSTONE_OPEN_LOG="$HANDOFF_OPEN_LOG" SOLSTONE_OPEN_EXIT=69 \
	"$INSTALL" --prefix "$BASE/handoff-failed-prefix" --no-path --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$BASE/handoff-failed.out" \
	&& grep -F 'finish setup: solstone journal open /init' "$BASE/handoff-failed.out" >/dev/null \
	&& ! grep -F 'http://localhost' "$BASE/handoff-failed.out" >/dev/null \
	&& [ ! -e "$HANDOFF_OPENED" ]; then
	pass "a browser that cannot open leaves the open command, never a bare address"
else
	fail "a failed browser open fell back to a bare address"
fi
rm -f "$HANDOFF_OPENED" "$HANDOFF_FLAG_LOG" "$HANDOFF_OPEN_LOG"
if env PATH="$HANDOFF_BIN:$PATH" HOME="$BASE/handoff-headless-home" \
	SOLSTONE_HANDOFF_FLAG_LOG="$HANDOFF_FLAG_LOG" SOLSTONE_OPEN_LOG="$HANDOFF_OPEN_LOG" \
	"$INSTALL" --prefix "$BASE/handoff-headless-prefix" --no-path --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$BASE/handoff-headless.out" \
	&& grep -F -- '-L 6123:127.0.0.1:6123' "$BASE/handoff-headless.out" >/dev/null \
	&& grep -F -- '-L 7659:127.0.0.1:7659' "$BASE/handoff-headless.out" >/dev/null \
	&& grep -F 'solstone journal open /init --print-url' "$BASE/handoff-headless.out" >/dev/null \
	&& grep -F 'solstone journal open /app/network/' "$BASE/handoff-headless.out" >/dev/null \
	&& ! grep -F 'http://localhost' "$BASE/handoff-headless.out" >/dev/null \
	&& [ "$(grep -c -F 'finish setup:' "$BASE/handoff-headless.out" || true)" -eq 1 ] \
	&& [ "$(cat "$HANDOFF_FLAG_LOG")" = '1' ] \
	&& [ ! -e "$HANDOFF_OPENED" ] && [ ! -e "$HANDOFF_OPEN_LOG" ]; then
	pass "headless install prints the setup tunnel and pairing next step"
else
	fail "headless install lost its next step"
fi
for _handoff_flag in --no-start --upgrade; do
	rm -f "$HANDOFF_FLAG_LOG"
	if env PATH="$HANDOFF_BIN:$PATH" DISPLAY=:1 HOME="$BASE/handoff-home" \
		SOLSTONE_HANDOFF_FLAG_LOG="$HANDOFF_FLAG_LOG" \
		"$INSTALL" --prefix "$BASE/handoff-prefix" "$_handoff_flag" --no-path --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$BASE/handoff-excluded.out" \
		&& [ ! -e "$HANDOFF_OPENED" ] \
		&& [ -z "$(cat "$HANDOFF_FLAG_LOG" 2>/dev/null)" ]; then
		pass "$_handoff_flag does not open a browser"
	else
		fail "$_handoff_flag opened a browser"
	fi
done
rm -f "$HANDOFF_FLAG_LOG"
if env PATH="$HANDOFF_BIN:$PATH" DISPLAY=:1 SOLSTONE_INSTALLER_NO_HANDOFF=1 HOME="$BASE/handoff-home" \
	SOLSTONE_HANDOFF_FLAG_LOG="$HANDOFF_FLAG_LOG" \
	"$INSTALL" --prefix "$BASE/handoff-delegated-prefix" --no-path --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$BASE/handoff-delegated.out" \
	&& [ ! -e "$HANDOFF_OPENED" ] \
	&& [ "$(cat "$HANDOFF_FLAG_LOG")" = '1' ] \
	&& [ "$(grep -c -F 'finish setup:' "$BASE/handoff-delegated.out" || true)" -eq 0 ]; then
	pass "delegated bootstrap leaves the browser to the umbrella installer"
else
	fail "delegated bootstrap opened a second browser"
fi

# A caught termination signal after the route flip must leave the candidate
# active with a pending receipt, release the lock, and make the exact same
# command retryable. It must not return to the success path.
SIGNAL_STAGE=$BASE/signal-stage
SIGNAL_ARCHIVE=$BASE/signal.tar.gz
SIGNAL_SHA=$BASE/signal.sha256
SIGNAL_REL=$BASE/signal.release
make_tree_tar "$SIGNAL_ARCHIVE" "$SIGNAL_STAGE" 'if [ ! -e "$HOME/.signal-fired" ]; then : >"$HOME/.signal-fired"; kill -TERM "$PPID"; fi; exit 0'
sha_sidecar "$SIGNAL_ARCHIVE" "$SIGNAL_SHA"
make_release "$SIGNAL_REL" 1.0.25 "$TARGET"
mkdir -p "$BASE/signal-home"
_signal_status=0
env HOME="$BASE/signal-home" "$INSTALL" --no-path --prefix "$BASE/signal-prefix" \
	--archive "$SIGNAL_ARCHIVE" --sha256 "$SIGNAL_SHA" --release "$SIGNAL_REL" \
	>"$BASE/signal.out" 2>&1 || _signal_status=$?
if [ "$_signal_status" -eq 143 ] \
	&& [ ! -e "$BASE/signal-prefix/.solstone-route.lock" ] \
	&& [ -L "$BASE/signal-prefix/current" ] \
	&& grep -F 'setup_status=pending' "$BASE/signal-prefix/install-receipt" >/dev/null \
	&& ! grep -F 'installed solstone-journal' "$BASE/signal.out" >/dev/null; then
	pass "termination preserves a retryable pending route transaction"
else
	fail "termination status=$_signal_status output=$(cat "$BASE/signal.out")"
fi
if env HOME="$BASE/signal-home" "$INSTALL" --no-path --prefix "$BASE/signal-prefix" \
	--archive "$SIGNAL_ARCHIVE" --sha256 "$SIGNAL_SHA" --release "$SIGNAL_REL" \
	>"$BASE/signal-retry.out" 2>&1 \
	&& grep -F 'setup_status=complete' "$BASE/signal-prefix/install-receipt" >/dev/null; then
	pass "the same command completes setup after an interrupted route flip"
else
	fail "signal retry did not complete: $(cat "$BASE/signal-retry.out")"
fi

# If the signal arrives before `current` reaches the candidate, the prior
# route and its completed receipt remain authoritative. The handler must not
# publish a pending receipt for a candidate that never became current.
PRE_FLIP_STAGE=$BASE/pre-flip-stage
PRE_FLIP_ARCHIVE=$BASE/pre-flip.tar.gz
PRE_FLIP_SHA=$BASE/pre-flip.sha256
PRE_FLIP_REL=$BASE/pre-flip.release
make_tree_tar "$PRE_FLIP_ARCHIVE" "$PRE_FLIP_STAGE"
sha_sidecar "$PRE_FLIP_ARCHIVE" "$PRE_FLIP_SHA"
make_release "$PRE_FLIP_REL" 1.0.26 "$TARGET"
PRE_FLIP_BIN=$BASE/pre-flip-bin
mkdir -p "$PRE_FLIP_BIN"
printf '%s\n' '#!/bin/sh' 'kill -TERM "$PPID"' 'exit 143' >"$PRE_FLIP_BIN/ln"
chmod 755 "$PRE_FLIP_BIN/ln"
_pre_flip_current=$(readlink "$PREFIX/current")
_pre_flip_receipt=$(sha256sum "$PREFIX/install-receipt" | awk '{print $1}')
_pre_flip_status=0
env PATH="$PRE_FLIP_BIN:$PATH" HOME="$HOME" "$INSTALL" --no-path --prefix "$PREFIX" \
	--archive "$PRE_FLIP_ARCHIVE" --sha256 "$PRE_FLIP_SHA" --release "$PRE_FLIP_REL" \
	>"$BASE/pre-flip.out" 2>&1 || _pre_flip_status=$?
if [ "$_pre_flip_status" -eq 143 ] \
	&& [ "$(readlink "$PREFIX/current")" = "$_pre_flip_current" ] \
	&& [ "$(sha256sum "$PREFIX/install-receipt" | awk '{print $1}')" = "$_pre_flip_receipt" ] \
	&& [ ! -e "$PREFIX/.solstone-route.lock" ]; then
	pass "termination before the flip preserves the prior route receipt"
else
	fail "pre-flip termination changed the prior route: status=$_pre_flip_status"
fi

# If pending-to-complete promotion cannot allocate its temporary file, the
# already-staged pending receipt is published before refusal. The exact retry
# can then finish without losing the selected route.
PROMOTE_FAIL_BIN=$BASE/promote-fail-bin
PROMOTE_FAIL_PREFIX=$BASE/promote-fail-prefix
PROMOTE_FAIL_HOME=$BASE/promote-fail-home
mkdir -p "$PROMOTE_FAIL_BIN" "$PROMOTE_FAIL_HOME"
_real_mktemp=$(command -v mktemp)
{
	printf '%s\n' '#!/bin/sh' 'case $* in'
	printf '%s\n' "*install-receipt-complete*) exit 1 ;;" 'esac'
	printf 'exec "%s" "$@"\n' "$_real_mktemp"
} >"$PROMOTE_FAIL_BIN/mktemp"
chmod 755 "$PROMOTE_FAIL_BIN/mktemp"
_promote_status=0
env PATH="$PROMOTE_FAIL_BIN:$PATH" HOME="$PROMOTE_FAIL_HOME" "$INSTALL" --no-path \
	--prefix "$PROMOTE_FAIL_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/promote-fail.out" 2>&1 || _promote_status=$?
if [ "$_promote_status" -ne 0 ] \
	&& [ -L "$PROMOTE_FAIL_PREFIX/current" ] \
	&& grep -F 'setup_status=pending' "$PROMOTE_FAIL_PREFIX/install-receipt" >/dev/null \
	&& [ ! -e "$PROMOTE_FAIL_PREFIX/.solstone-route.lock" ]; then
	pass "receipt promotion failure preserves the selected pending route"
else
	fail "receipt promotion failure lost route state: status=$_promote_status"
fi
if env HOME="$PROMOTE_FAIL_HOME" "$INSTALL" --no-path --prefix "$PROMOTE_FAIL_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/promote-retry.out" 2>&1 \
	&& grep -F 'setup_status=complete' "$PROMOTE_FAIL_PREFIX/install-receipt" >/dev/null; then
	pass "the same command completes a receipt left pending during promotion"
else
	fail "receipt promotion retry did not complete: $(cat "$BASE/promote-retry.out")"
fi

# A signal immediately after the complete-state swap must publish that staged
# complete receipt instead of deleting it in cleanup.
PROMOTE_SIGNAL_BIN=$BASE/promote-signal-bin
PROMOTE_SIGNAL_PREFIX=$BASE/promote-signal-prefix
PROMOTE_SIGNAL_HOME=$BASE/promote-signal-home
mkdir -p "$PROMOTE_SIGNAL_BIN" "$PROMOTE_SIGNAL_HOME"
_real_mv=$(command -v mv)
{
	printf '%s\n' '#!/bin/sh'
	printf '"%s" "$@" || exit $?\n' "$_real_mv"
	printf '%s\n' 'case $* in' '*install-receipt-complete-*) kill -TERM "$PPID" ;;' 'esac' 'exit 0'
} >"$PROMOTE_SIGNAL_BIN/mv"
chmod 755 "$PROMOTE_SIGNAL_BIN/mv"
_promote_signal_status=0
env PATH="$PROMOTE_SIGNAL_BIN:$PATH" HOME="$PROMOTE_SIGNAL_HOME" "$INSTALL" --no-path \
	--prefix "$PROMOTE_SIGNAL_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/promote-signal.out" 2>&1 || _promote_signal_status=$?
if [ "$_promote_signal_status" -eq 143 ] \
	&& [ -L "$PROMOTE_SIGNAL_PREFIX/current" ] \
	&& grep -F 'setup_status=complete' "$PROMOTE_SIGNAL_PREFIX/install-receipt" >/dev/null \
	&& [ ! -e "$PROMOTE_SIGNAL_PREFIX/.solstone-route.lock" ]; then
	pass "termination after receipt promotion publishes the complete route"
else
	fail "post-promotion termination lost route state: status=$_promote_signal_status"
fi

# A failed rollback after setup's pre-mutation refusal must not let `set -e`
# discard the candidate's only pending receipt.
ROLLBACK_HOME=$BASE/rollback-home
ROLLBACK_PREFIX=$BASE/rollback-prefix
mkdir -p "$ROLLBACK_HOME"
env HOME="$ROLLBACK_HOME" "$INSTALL" --no-path --prefix "$ROLLBACK_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
ROLLBACK_STAGE=$BASE/rollback-stage
ROLLBACK_ARCHIVE=$BASE/rollback.tar.gz
ROLLBACK_SHA=$BASE/rollback.sha256
ROLLBACK_REL=$BASE/rollback.release
make_tree_tar "$ROLLBACK_ARCHIVE" "$ROLLBACK_STAGE" 'if [ ! -e "$HOME/.setup-refused-once" ]; then : >"$HOME/.setup-refused-once"; exit 1; fi; exit 0'
sha_sidecar "$ROLLBACK_ARCHIVE" "$ROLLBACK_SHA"
make_release "$ROLLBACK_REL" 1.0.27 "$TARGET"
ROLLBACK_BIN=$BASE/rollback-bin
ROLLBACK_LN_MARKER=$BASE/rollback-ln-first
mkdir -p "$ROLLBACK_BIN"
_real_ln=$(command -v ln)
{
	printf '%s\n' '#!/bin/sh'
	printf 'if [ ! -e "%s" ]; then\n' "$ROLLBACK_LN_MARKER"
	printf '  : >"%s"\n' "$ROLLBACK_LN_MARKER"
	printf '  exec "%s" "$@"\n' "$_real_ln"
	printf '%s\n' 'fi' 'exit 1'
} >"$ROLLBACK_BIN/ln"
chmod 755 "$ROLLBACK_BIN/ln"
_rollback_status=0
env PATH="$ROLLBACK_BIN:$PATH" HOME="$ROLLBACK_HOME" "$INSTALL" --no-path \
	--prefix "$ROLLBACK_PREFIX" --archive "$ROLLBACK_ARCHIVE" --sha256 "$ROLLBACK_SHA" --release "$ROLLBACK_REL" \
	>"$BASE/rollback.out" 2>&1 || _rollback_status=$?
if [ "$_rollback_status" -ne 0 ] \
	&& grep -F 'previous current target could not be restored' "$BASE/rollback.out" >/dev/null \
	&& grep -F 'setup_status=pending' "$ROLLBACK_PREFIX/install-receipt" >/dev/null \
	&& [ ! -e "$ROLLBACK_PREFIX/.solstone-route.lock" ]; then
	pass "setup rollback failure preserves the selected pending route"
else
	fail "setup rollback failure lost route state: status=$_rollback_status"
fi
if env HOME="$ROLLBACK_HOME" "$INSTALL" --no-path --prefix "$ROLLBACK_PREFIX" \
	--archive "$ROLLBACK_ARCHIVE" --sha256 "$ROLLBACK_SHA" --release "$ROLLBACK_REL" \
	>"$BASE/rollback-retry.out" 2>&1 \
	&& grep -F 'setup_status=complete' "$ROLLBACK_PREFIX/install-receipt" >/dev/null; then
	pass "the same command completes after setup rollback failure"
else
	fail "setup rollback retry did not complete: $(cat "$BASE/rollback-retry.out")"
fi

# The initial flip can itself replace `current` and still report failure. If
# restoring the prior target then also fails, the now-selected candidate gets
# the same pending receipt and retry contract.
FLIP_FAIL_HOME=$BASE/flip-fail-home
FLIP_FAIL_PREFIX=$BASE/flip-fail-prefix
mkdir -p "$FLIP_FAIL_HOME"
env HOME="$FLIP_FAIL_HOME" "$INSTALL" --no-path --prefix "$FLIP_FAIL_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
FLIP_FAIL_STAGE=$BASE/flip-fail-stage
FLIP_FAIL_ARCHIVE=$BASE/flip-fail.tar.gz
FLIP_FAIL_SHA=$BASE/flip-fail.sha256
FLIP_FAIL_REL=$BASE/flip-fail.release
make_tree_tar "$FLIP_FAIL_ARCHIVE" "$FLIP_FAIL_STAGE"
sha_sidecar "$FLIP_FAIL_ARCHIVE" "$FLIP_FAIL_SHA"
make_release "$FLIP_FAIL_REL" 1.0.28 "$TARGET"
FLIP_FAIL_BIN=$BASE/flip-fail-bin
FLIP_FAIL_LN_MARKER=$BASE/flip-fail-ln-first
mkdir -p "$FLIP_FAIL_BIN"
{
	printf '%s\n' '#!/bin/sh'
	printf 'if [ ! -e "%s" ]; then\n' "$FLIP_FAIL_LN_MARKER"
	printf '  : >"%s"\n' "$FLIP_FAIL_LN_MARKER"
	printf '  "%s" "$@" || exit $?\n' "$_real_ln"
	printf '%s\n' '  exit 1' 'fi' 'exit 1'
} >"$FLIP_FAIL_BIN/ln"
chmod 755 "$FLIP_FAIL_BIN/ln"
_flip_fail_status=0
env PATH="$FLIP_FAIL_BIN:$PATH" HOME="$FLIP_FAIL_HOME" "$INSTALL" --no-path \
	--prefix "$FLIP_FAIL_PREFIX" --archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/flip-fail.out" 2>&1 || _flip_fail_status=$?
if [ "$_flip_fail_status" -ne 0 ] \
	&& grep -F 'previous current target could not be restored' "$BASE/flip-fail.out" >/dev/null \
	&& grep -F 'setup_status=pending' "$FLIP_FAIL_PREFIX/install-receipt" >/dev/null \
	&& [ ! -e "$FLIP_FAIL_PREFIX/.solstone-route.lock" ]; then
	pass "flip rollback failure preserves the selected pending route"
else
	fail "flip rollback failure lost route state: status=$_flip_fail_status"
fi
if env HOME="$FLIP_FAIL_HOME" "$INSTALL" --no-path --prefix "$FLIP_FAIL_PREFIX" \
	--archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/flip-fail-retry.out" 2>&1 \
	&& grep -F 'setup_status=complete' "$FLIP_FAIL_PREFIX/install-receipt" >/dev/null; then
	pass "the same command completes after flip rollback failure"
else
	fail "flip rollback retry did not complete: $(cat "$BASE/flip-fail-retry.out")"
fi

# On a first install, a flip that fails before creating `current` rolls back to
# an empty route. The transaction-owned candidate and empty scaffold must go
# with it so the exact command remains a valid first-install retry.
FRESH_FLIP_FAIL_BIN=$BASE/fresh-flip-fail-bin
FRESH_FLIP_FAIL_PREFIX=$BASE/fresh-flip-fail-prefix
FRESH_FLIP_FAIL_HOME=$BASE/fresh-flip-fail-home
mkdir -p "$FRESH_FLIP_FAIL_BIN" "$FRESH_FLIP_FAIL_HOME"
printf '%s\n' '#!/bin/sh' 'exit 1' >"$FRESH_FLIP_FAIL_BIN/ln"
chmod 755 "$FRESH_FLIP_FAIL_BIN/ln"
_fresh_flip_status=0
env PATH="$FRESH_FLIP_FAIL_BIN:$PATH" HOME="$FRESH_FLIP_FAIL_HOME" "$INSTALL" --no-path \
	--prefix "$FRESH_FLIP_FAIL_PREFIX" --archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/fresh-flip-fail.out" 2>&1 || _fresh_flip_status=$?
if [ "$_fresh_flip_status" -ne 0 ] && [ ! -e "$FRESH_FLIP_FAIL_PREFIX" ]; then
	pass "failed first-install flip removes its transaction-owned tree"
else
	fail "failed first-install flip left an orphaned route: status=$_fresh_flip_status"
fi
if env HOME="$FRESH_FLIP_FAIL_HOME" "$INSTALL" --no-path --prefix "$FRESH_FLIP_FAIL_PREFIX" \
	--archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/fresh-flip-retry.out" 2>&1 \
	&& grep -F 'setup_status=complete' "$FRESH_FLIP_FAIL_PREFIX/install-receipt" >/dev/null; then
	pass "the same first-install command succeeds after a failed flip"
else
	fail "failed first-install flip was not retryable: $(cat "$BASE/fresh-flip-retry.out")"
fi

# Ownership is recorded before the candidate rename, so a signal delivered by
# that rename cannot strand an orphaned version directory without `current`.
DEST_MOVE_SIGNAL_BIN=$BASE/dest-move-signal-bin
DEST_MOVE_SIGNAL_PREFIX=$BASE/dest-move-signal-prefix
DEST_MOVE_SIGNAL_HOME=$BASE/dest-move-signal-home
mkdir -p "$DEST_MOVE_SIGNAL_BIN" "$DEST_MOVE_SIGNAL_HOME"
{
	printf '%s\n' '#!/bin/sh'
	printf '"%s" "$@" || exit $?\n' "$_real_mv"
	printf '%s\n' 'case $* in' '*/versions/.partial-*) kill -TERM "$PPID" ;;' 'esac' 'exit 0'
} >"$DEST_MOVE_SIGNAL_BIN/mv"
chmod 755 "$DEST_MOVE_SIGNAL_BIN/mv"
_dest_move_status=0
env PATH="$DEST_MOVE_SIGNAL_BIN:$PATH" HOME="$DEST_MOVE_SIGNAL_HOME" "$INSTALL" --no-path \
	--prefix "$DEST_MOVE_SIGNAL_PREFIX" --archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/dest-move-signal.out" 2>&1 || _dest_move_status=$?
if [ "$_dest_move_status" -eq 143 ] && [ ! -e "$DEST_MOVE_SIGNAL_PREFIX" ]; then
	pass "termination after the candidate move removes the orphaned tree"
else
	fail "candidate-move termination left an orphaned route: status=$_dest_move_status"
fi
if env HOME="$DEST_MOVE_SIGNAL_HOME" "$INSTALL" --no-path --prefix "$DEST_MOVE_SIGNAL_PREFIX" \
	--archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/dest-move-retry.out" 2>&1 \
	&& grep -F 'setup_status=complete' "$DEST_MOVE_SIGNAL_PREFIX/install-receipt" >/dev/null; then
	pass "the same first-install command succeeds after candidate-move termination"
else
	fail "candidate-move termination was not retryable: $(cat "$BASE/dest-move-retry.out")"
fi

# A foreign directory raced into the destination makes POSIX mv place the
# partial tree inside it. The transaction marker must prevent cleanup from
# claiming or recursively deleting that raced-in directory.
DEST_RACE_BIN=$BASE/dest-race-bin
DEST_RACE_PREFIX=$BASE/dest-race-prefix
DEST_RACE_HOME=$BASE/dest-race-home
mkdir -p "$DEST_RACE_BIN" "$DEST_RACE_HOME"
{
	printf '%s\n' '#!/bin/sh' 'case $* in' '*/versions/.partial-*)'
	printf '%s\n' '  mkdir -p "$2"' '  printf "%s\n" foreign >"$2/foreign-sentinel"'
	printf '  exec "%s" "$@"\n' "$_real_mv"
	printf '%s\n' '  ;;' 'esac'
	printf 'exec "%s" "$@"\n' "$_real_mv"
} >"$DEST_RACE_BIN/mv"
chmod 755 "$DEST_RACE_BIN/mv"
expect_refuse route-busy destination-race-is-named \
	env PATH="$DEST_RACE_BIN:$PATH" HOME="$DEST_RACE_HOME" "$INSTALL" --no-path \
	--prefix "$DEST_RACE_PREFIX" --archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL"
if find "$DEST_RACE_PREFIX/versions" -name foreign-sentinel -type f | grep . >/dev/null \
	&& ! find "$DEST_RACE_PREFIX/versions" -name '.partial-*' -type d | grep . >/dev/null; then
	pass "destination-race cleanup preserves foreign data and removes only its own nested tree"
else
	fail "destination-race cleanup crossed ownership or leaked its nested tree"
fi

DEST_RACE_SIGNAL_BIN=$BASE/dest-race-signal-bin
DEST_RACE_SIGNAL_PREFIX=$BASE/dest-race-signal-prefix
DEST_RACE_SIGNAL_HOME=$BASE/dest-race-signal-home
mkdir -p "$DEST_RACE_SIGNAL_BIN" "$DEST_RACE_SIGNAL_HOME"
{
	printf '%s\n' '#!/bin/sh' 'case $* in' '*/versions/.partial-*)'
	printf '%s\n' '  mkdir -p "$2"' '  printf "%s\n" foreign >"$2/foreign-sentinel"'
	printf '  "%s" "$@" || exit $?\n' "$_real_mv"
	printf '%s\n' '  kill -TERM "$PPID"' '  exit 0' '  ;;' 'esac'
	printf 'exec "%s" "$@"\n' "$_real_mv"
} >"$DEST_RACE_SIGNAL_BIN/mv"
chmod 755 "$DEST_RACE_SIGNAL_BIN/mv"
_dest_race_signal_status=0
env PATH="$DEST_RACE_SIGNAL_BIN:$PATH" HOME="$DEST_RACE_SIGNAL_HOME" "$INSTALL" --no-path \
	--prefix "$DEST_RACE_SIGNAL_PREFIX" --archive "$FLIP_FAIL_ARCHIVE" --sha256 "$FLIP_FAIL_SHA" --release "$FLIP_FAIL_REL" \
	>"$BASE/dest-race-signal.out" 2>&1 || _dest_race_signal_status=$?
if [ "$_dest_race_signal_status" -eq 143 ] \
	&& find "$DEST_RACE_SIGNAL_PREFIX/versions" -name foreign-sentinel -type f | grep . >/dev/null \
	&& ! find "$DEST_RACE_SIGNAL_PREFIX/versions" -name '.partial-*' -type d | grep . >/dev/null; then
	pass "termination during a destination race removes only the owned nested tree"
else
	fail "destination-race termination crossed ownership or leaked its nested tree"
fi

# Setup is complete before PATH publication. If the latter fails, the selected
# tree retains an honest completed receipt instead of a stale or absent one.
PROFILE_FAIL_HOME=$BASE/profile-fail-home
PROFILE_FAIL_PREFIX=$BASE/profile-fail-prefix
mkdir -p "$PROFILE_FAIL_HOME"
printf '%s\n' 'not a directory' >"$PROFILE_FAIL_HOME/not-a-directory"
_profile_status=0
env HOME="$PROFILE_FAIL_HOME" SOLSTONE_PROFILE="$PROFILE_FAIL_HOME/not-a-directory/profile" \
	"$INSTALL" --prefix "$PROFILE_FAIL_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/profile-fail.out" 2>&1 || _profile_status=$?
if [ "$_profile_status" -ne 0 ] \
	&& [ -L "$PROFILE_FAIL_PREFIX/current" ] \
	&& grep -F 'setup_status=complete' "$PROFILE_FAIL_PREFIX/install-receipt" >/dev/null \
	&& [ ! -e "$PROFILE_FAIL_PREFIX/.solstone-route.lock" ]; then
	pass "profile failure retains the completed install receipt"
else
	fail "profile failure lost transaction state: status=$_profile_status"
fi

# A tree-shaped prefix with malformed provenance is not positively identified.
# Its refusal must name both the class and the owner's concrete next step.
MALFORMED_PREFIX=$BASE/malformed-owned-prefix
MALFORMED_DIGEST=0000000000000000000000000000000000000000000000000000000000000000
mkdir -p "$MALFORMED_PREFIX/versions/1.0.22-000000000000/bin"
printf '%s\n' "$MALFORMED_DIGEST" >"$MALFORMED_PREFIX/versions/1.0.22-000000000000/.archive-sha256"
printf '%s\n' 'not-a-release-record' >"$MALFORMED_PREFIX/versions/1.0.22-000000000000/.release"
printf '%s\n' '#!/bin/sh' 'exit 0' >"$MALFORMED_PREFIX/versions/1.0.22-000000000000/bin/journal"
chmod 755 "$MALFORMED_PREFIX/versions/1.0.22-000000000000/bin/journal"
ln -s versions/1.0.22-000000000000 "$MALFORMED_PREFIX/current"
expect_refuse release-invalid malformed-owned-release-is-named \
	env HOME="$BASE/malformed-home" "$INSTALL" --upgrade --prefix "$MALFORMED_PREFIX" --archive /nope --sha256 /nope --release /nope
expect_refuse 'leave the existing tree untouched and run solstone journal setup' malformed-owned-release-has-next-step \
	env HOME="$BASE/malformed-home" "$INSTALL" --upgrade --prefix "$MALFORMED_PREFIX" --archive /nope --sha256 /nope --release /nope

# A positively identified existing tree whose release declares a higher
# min_bootstrap_revision than this installer's own BOOTSTRAP_REVISION refuses
# by name, without positive_tree_release's generic "leave it untouched" hint.
OUTDATED_PREFIX=$BASE/outdated-owned-prefix
OUTDATED_DIGEST=0000000000000000000000000000000000000000000000000000000000000000
mkdir -p "$OUTDATED_PREFIX/versions/1.0.22-000000000000/bin"
printf '%s\n' "$OUTDATED_DIGEST" >"$OUTDATED_PREFIX/versions/1.0.22-000000000000/.archive-sha256"
make_release "$BASE/outdated-owned-base.release" 1.0.22 "$TARGET"
sed 's/^min_bootstrap_revision=6$/min_bootstrap_revision=99/' "$BASE/outdated-owned-base.release" >"$OUTDATED_PREFIX/versions/1.0.22-000000000000/.release"
printf '%s\n' '#!/bin/sh' 'exit 0' >"$OUTDATED_PREFIX/versions/1.0.22-000000000000/bin/journal"
chmod 755 "$OUTDATED_PREFIX/versions/1.0.22-000000000000/bin/journal"
ln -s versions/1.0.22-000000000000 "$OUTDATED_PREFIX/current"
_outdated_out=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_outdated_status=0
env HOME="$BASE/outdated-home" "$INSTALL" --upgrade --prefix "$OUTDATED_PREFIX" --archive /nope --sha256 /nope --release /nope \
	>"$_outdated_out" 2>&1 || _outdated_status=$?
_outdated_text=$(cat "$_outdated_out")
rm -f "$_outdated_out"
case $_outdated_text in
*installer-outdated*)
	if [ "$_outdated_status" -ne 0 ]; then
		pass "existing tree with a higher min_bootstrap_revision is named installer-outdated"
	else
		fail "existing tree installer-outdated: succeeded unexpectedly"
	fi
	;;
*) fail "existing tree installer-outdated: wanted installer-outdated in: $_outdated_text" ;;
esac
case $_outdated_text in
*"leave the existing tree untouched"* | *"run solstone journal setup"*)
	fail "existing tree installer-outdated must not inherit the generic tree-refusal hint: $_outdated_text"
	;;
*) pass "existing tree installer-outdated omits the generic tree-refusal hint" ;;
esac

# temp-root resolution and cleanup
REAL_MKTEMP=$(command -v mktemp)
case $REAL_MKTEMP in
/*) ;;
*)
	fail "mktemp shim requires an absolute mktemp path: $REAL_MKTEMP"
	exit 1
	;;
esac
MKTEMP_SHIM_DIR=$BASE/mktemp-shim
mkdir -p "$MKTEMP_SHIM_DIR"
{
	printf '%s\n' '#!/bin/sh'
	printf '%s\n' "[ -z \"\${SOLSTONE_MKTEMP_LOG:-}\" ] || printf '%s\\n' \"\$*\" >>\"\$SOLSTONE_MKTEMP_LOG\""
	printf 'exec "%s" "$@"\n' "$REAL_MKTEMP"
} >"$MKTEMP_SHIM_DIR/mktemp"
chmod 755 "$MKTEMP_SHIM_DIR/mktemp"

DEFAULT_TMP_LOG=$BASE/default-tmp.log
DEFAULT_TMP_HOME=$BASE/default-tmp-home
mkdir -p "$DEFAULT_TMP_HOME"
if (
	unset TMPDIR
	SOLSTONE_MKTEMP_LOG="$DEFAULT_TMP_LOG" PATH="$MKTEMP_SHIM_DIR:$PATH" \
		HOME="$DEFAULT_TMP_HOME" SOLSTONE_PROFILE="$DEFAULT_TMP_HOME/.profile" \
		"$INSTALL" --prefix "$BASE/default-tmp-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
); then
	if awk '$0 ~ /^-d \/var\/tmp\/solstone-install-work-/ { found=1 } END { exit !found }' "$DEFAULT_TMP_LOG"; then
		pass "default TMPDIR uses var tmp work template"
	else
		fail "default TMPDIR uses var tmp work template"
	fi
else
	fail "default TMPDIR install"
fi

TMPDIR_PROBE=$BASE/tmpdir-probe
mkdir -p "$TMPDIR_PROBE"
PROBE_TMP_LOG=$BASE/probe-tmp.log
PROBE_TMP_HOME=$BASE/probe-tmp-home
mkdir -p "$PROBE_TMP_HOME"
if TMPDIR="$TMPDIR_PROBE" SOLSTONE_MKTEMP_LOG="$PROBE_TMP_LOG" PATH="$MKTEMP_SHIM_DIR:$PATH" \
	HOME="$PROBE_TMP_HOME" SOLSTONE_PROFILE="$PROBE_TMP_HOME/.profile" \
	"$INSTALL" --prefix "$BASE/probe-tmp-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"; then
	if awk -v prefix="-d $TMPDIR_PROBE/solstone-install-work-" 'index($0, prefix) == 1 { found=1 } END { exit !found }' "$PROBE_TMP_LOG"; then
		pass "explicit TMPDIR uses probe work template"
	else
		fail "explicit TMPDIR uses probe work template"
	fi
else
	fail "explicit TMPDIR install"
fi

if [ -z "$(ls "$TMPDIR_PROBE")" ]; then
	pass "successful install cleans TMPDIR probe"
else
	fail "successful install leaves TMPDIR probe contents"
fi

UNUSABLE_TMPDIR=$BASE/tmpdir-not-a-directory
printf 'not a directory\n' >"$UNUSABLE_TMPDIR"
expect_refuse tmpdir-unusable tmpdir-unusable \
	env TMPDIR="$UNUSABLE_TMPDIR" HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/unusable-tmp-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"

if [ -L "$PREFIX/current" ] && [ -x "$PREFIX/current/bin/journal" ]; then
	pass "current symlink and bin"
else
	fail "current symlink and bin"
fi

if [ -x "$PREFIX/current/bin/journal" ] \
	&& [ -x "$BASE/canonical prefix/current/bin/solstone" ] \
	&& [ ! -e "$BASE/canonical prefix/current/bin/journal" ]; then
	pass "current candidate without bin/journal is accepted and an older candidate with bin/journal still is"
else
	fail "launcher generation by release age"
fi

if [ "$(cat "$PREFIX/unrelated")" = "keep" ]; then
	pass "unrelated content preserved"
else
	fail "unrelated content preserved"
fi
_mode=$(ls -l "$PREFIX/unrelated" | awk '{print $1}')
case $_mode in
*rw-r-----* | -rw-r-----*) pass "unrelated mode preserved" ;;
*) fail "unrelated mode preserved: $_mode" ;;
esac

# reordered sidecar: match the archive filename, not the first line
_digest=$(sha256sum "$ARCHIVE" | awk '{print $1}')
printf '%s\n' \
	"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  other.deb" \
	"${_digest}  good.tar.gz" \
	"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  other.rpm" \
	>"$BASE/reordered.sha256"
REORDER_HOME=$BASE/reorder-home
mkdir -p "$REORDER_HOME"
if env HOME="$REORDER_HOME" SOLSTONE_PROFILE="$REORDER_HOME/.profile" \
	"$INSTALL" --prefix "$BASE/reorder-prefix" --archive "$ARCHIVE" --sha256 "$BASE/reordered.sha256" --release "$REL"; then
	pass "reordered sidecar"
else
	fail "reordered sidecar"
fi
printf '%s\n' \
	"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  other.deb" \
	"${_digest}  other.tar.gz" \
	>"$BASE/wrong-name.sha256"
expect_refuse digest-mismatch sidecar-filename \
	env HOME="$REORDER_HOME" \
	"$INSTALL" --prefix "$BASE/wrong-prefix" --archive "$ARCHIVE" --sha256 "$BASE/wrong-name.sha256" --release "$REL"

# profile block
if grep -q 'BEGIN solstone-journal PATH' "$HOME/.profile"; then
	pass "profile marked block"
else
	fail "profile marked block"
fi
_oldpath=$PATH
PATH=/usr/bin:/bin
# shellcheck disable=SC1090
. "$HOME/.profile"
case $PATH in
*"$PREFIX/current/bin"*) pass "fresh-login PATH" ;;
*) fail "fresh-login PATH: $PATH" ;;
esac
PATH=$_oldpath

_count=$(grep -c 'BEGIN solstone-journal PATH' "$HOME/.profile")
# idempotent reinstall
_before=$(readlink "$PREFIX/current")
if ! env HOME="$HOME" SOLSTONE_PROFILE="$HOME/.profile" \
	"$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/idempotent.out"; then
	fail "idempotent reinstall"
else
	pass "idempotent reinstall"
fi
_after=$(readlink "$PREFIX/current")
if [ "$_before" = "$_after" ]; then
	pass "idempotent current unchanged"
else
	fail "idempotent current rewritten"
fi
if grep -F 'installed solstone-journal 1.0.22' "$BASE/idempotent.out" >/dev/null \
	&& grep -F 'lane=release' "$BASE/idempotent.out" >/dev/null; then
	pass "identical-digest no-op reports version and lane"
else
	fail "identical-digest no-op omitted version or lane"
fi

# Unknown receipt keys are rejected under receipt-invalid
cp "$PREFIX/install-receipt" "$BASE/receipt.good"
printf '%s\n' 'future_dispatch_hint=rejected' >>"$PREFIX/install-receipt"
expect_refuse receipt-invalid receipt-unknown-key \
	env HOME="$HOME" "$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
cp "$BASE/receipt.good" "$PREFIX/install-receipt"

sed 's/^schema_version=1$/schema_version=99/' "$BASE/receipt.good" >"$PREFIX/install-receipt"
_receipt_current=$(readlink "$PREFIX/current")
expect_refuse receipt-schema-unsupported receipt-schema-newer \
	env HOME="$HOME" "$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if [ "$(readlink "$PREFIX/current")" = "$_receipt_current" ]; then
	pass "unsupported receipt schema leaves current unchanged"
else
	fail "unsupported receipt schema changed current"
fi
cp "$BASE/receipt.good" "$PREFIX/install-receipt"

# Lane persists by default. Under PQ_REQUIRED=1, cross-lane override is refused
# (lane-invalid, exit 2); genuine pre-bridge legacy trees retain explicit override.
LANE_HOME=$BASE/lane-home
LANE_PREFIX=$BASE/lane-prefix
mkdir -p "$LANE_HOME"
env HOME="$LANE_HOME" "$INSTALL" --lane staging --prefix "$LANE_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
env HOME="$LANE_HOME" "$INSTALL" --prefix "$LANE_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
if grep -F 'lane=staging' "$LANE_PREFIX/install-receipt" >/dev/null; then
	pass "plain upgrade preserves staging lane"
else
	fail "plain upgrade lost staging lane"
fi
expect_refuse_exit2 lane-invalid pq-cross-lane-override-refused \
	env HOME="$LANE_HOME" "$INSTALL" --lane dev --prefix "$LANE_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if grep -F 'lane=staging' "$LANE_PREFIX/install-receipt" >/dev/null; then
	pass "refused cross-lane PQ upgrade keeps staging receipt"
else
	fail "refused cross-lane PQ upgrade mutated receipt"
fi
LANE_LEGACY_HOME=$BASE/lane-legacy-home
LANE_LEGACY_PREFIX=$BASE/lane-legacy-prefix
mkdir -p "$LANE_LEGACY_HOME"
LANE_LEGACY_MAN=$BASE/lane-legacy.manifest.json
make_manifest "$LANE_LEGACY_MAN" "$ARCHIVE" "$SHA" "$REL"
minisign -S -s "$TEST_SECRET" -m "$LANE_LEGACY_MAN" >/dev/null
env HOME="$LANE_LEGACY_HOME" "$TEST_BOOTSTRAP" --lane staging --prefix "$LANE_LEGACY_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	--manifest "$LANE_LEGACY_MAN" --minisig "$LANE_LEGACY_MAN.minisig" >/dev/null
_lane_leg_dest="$LANE_LEGACY_PREFIX/$(readlink "$LANE_LEGACY_PREFIX/current")"
cat >"$_lane_leg_dest/bin/solstone" <<'LLEOF'
#!/bin/sh
if [ "${1:-}" = update ] && [ "${2:-}" = --verify-target ]; then
	printf 'unrecognized flag: --verify-target\n' >&2
	exit 64
fi
exit 0
LLEOF
chmod 755 "$_lane_leg_dest/bin/solstone"
LANE_LEGACY_REL2=$BASE/lane-legacy-2.release
make_tree_tar "$BASE/lane-legacy-2.tar.gz" "$BASE/lane-legacy-2-stage" "exit 0" 1.0.23
sha_sidecar "$BASE/lane-legacy-2.tar.gz" "$BASE/lane-legacy-2.sha256"
make_release "$LANE_LEGACY_REL2" 1.0.23 "$TARGET"
LANE_LEGACY_MAN2=$BASE/lane-legacy-2.manifest.json
make_manifest "$LANE_LEGACY_MAN2" "$BASE/lane-legacy-2.tar.gz" "$BASE/lane-legacy-2.sha256" "$LANE_LEGACY_REL2"
minisign -S -s "$TEST_SECRET" -m "$LANE_LEGACY_MAN2" >/dev/null
env HOME="$LANE_LEGACY_HOME" "$TEST_BOOTSTRAP" --lane dev --prefix "$LANE_LEGACY_PREFIX" \
	--archive "$BASE/lane-legacy-2.tar.gz" --sha256 "$BASE/lane-legacy-2.sha256" --release "$LANE_LEGACY_REL2" \
	--manifest "$LANE_LEGACY_MAN2" --minisig "$LANE_LEGACY_MAN2.minisig" >/dev/null
if grep -F 'lane=dev' "$LANE_LEGACY_PREFIX/install-receipt" >/dev/null; then
	pass "explicit lane overrides receipt on genuine pre-bridge legacy tree"
else
	fail "explicit lane did not override receipt on pre-bridge legacy tree"
fi

# A positively identified receipt-less tree is adopted. Its unknowable lane is
# retained as unknown rather than guessed to be release.
ADOPT_HOME=$BASE/adopt-home
ADOPT_PREFIX=$BASE/adopt-prefix
mkdir -p "$ADOPT_HOME"
env HOME="$ADOPT_HOME" "$INSTALL" --prefix "$ADOPT_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
rm -f "$ADOPT_PREFIX/install-receipt"

# Today's receipt-less installs also carry the five-field pre-epoch release
# record. Positive identification accepts that legacy shape for adoption, but
# does not invent an epoch or lane for it.
_adopt_current=$ADOPT_PREFIX/$(readlink "$ADOPT_PREFIX/current")
head -n 5 "$_adopt_current/.release" >"$BASE/adopt-legacy.release"
mv "$BASE/adopt-legacy.release" "$_adopt_current/.release"
ADOPT_UPGRADE_REL=$BASE/adopt-upgrade.release
make_release "$ADOPT_UPGRADE_REL" 1.0.23 "$TARGET"
if env HOME="$ADOPT_HOME" "$INSTALL" --upgrade --prefix "$ADOPT_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$ADOPT_UPGRADE_REL" >/dev/null \
	&& grep -F 'lane=unknown' "$ADOPT_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'journal_version=1.0.23' "$ADOPT_PREFIX/install-receipt" >/dev/null; then
	pass "receipt-less owned tree is adopted with unknown lane"
else
	fail "receipt-less owned tree adoption"
fi

UNKNOWN_PREFIX=$BASE/unknown-prefix
mkdir -p "$UNKNOWN_PREFIX/versions/1.0.22-000000000000"
printf 'owner data\n' >"$UNKNOWN_PREFIX/sentinel"
printf 'owner data\n' >"$UNKNOWN_PREFIX/versions/1.0.22-000000000000/sentinel"
expect_refuse route-unknown unknown-tree-not-adopted \
	env HOME="$BASE/unknown-home" "$INSTALL" --upgrade --prefix "$UNKNOWN_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
expect_refuse route-unknown unknown-tree-not-replaced-by-fresh-install \
	env HOME="$BASE/unknown-home" SOLSTONE_PROFILE="$BASE/unknown-home/.profile" "$INSTALL" --prefix "$UNKNOWN_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if [ "$(cat "$UNKNOWN_PREFIX/sentinel")" = 'owner data' ] \
	&& [ "$(cat "$UNKNOWN_PREFIX/versions/1.0.22-000000000000/sentinel")" = 'owner data' ] \
	&& [ ! -e "$UNKNOWN_PREFIX/current" ]; then
	pass "unknown tree refusal mutates nothing"
else
	fail "unknown tree refusal mutated the prefix"
fi

# A first install stopped before `current` was published leaves only its own
# uncommitted work under versions/, in a prefix that already existed. The
# same command must start over rather than refuse every rerun.
LEFTOVER_HOME=$BASE/leftover-home
LEFTOVER_PREFIX=$BASE/leftover-prefix
mkdir -p "$LEFTOVER_HOME" \
	"$LEFTOVER_PREFIX/versions/.partial-1.0.21-aaaaaaaaaaaa/bin" \
	"$LEFTOVER_PREFIX/versions/1.0.21-bbbbbbbbbbbb/bin"
printf 'token=0\n' >"$LEFTOVER_PREFIX/versions/1.0.21-bbbbbbbbbbbb/.install-transaction-00000000000000000000000000000000"
printf 'owner data\n' >"$LEFTOVER_PREFIX/sentinel"
expect_refuse upgrade-not-installed unfinished-first-install-is-not-an-upgrade-route \
	env HOME="$LEFTOVER_HOME" "$INSTALL" --upgrade --prefix "$LEFTOVER_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if [ -d "$LEFTOVER_PREFIX/versions/.partial-1.0.21-aaaaaaaaaaaa" ] && [ ! -e "$LEFTOVER_PREFIX/current" ]; then
	pass "upgrade refusal over an unfinished first install mutates nothing"
else
	fail "upgrade refusal over an unfinished first install mutated the prefix"
fi
if env HOME="$LEFTOVER_HOME" SOLSTONE_PROFILE="$LEFTOVER_HOME/.profile" \
	"$INSTALL" --prefix "$LEFTOVER_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null 2>&1 \
	&& [ -L "$LEFTOVER_PREFIX/current" ] && [ -f "$LEFTOVER_PREFIX/install-receipt" ] \
	&& [ ! -e "$LEFTOVER_PREFIX/versions/.partial-1.0.21-aaaaaaaaaaaa" ] \
	&& [ ! -e "$LEFTOVER_PREFIX/versions/1.0.21-bbbbbbbbbbbb" ] \
	&& [ "$(cat "$LEFTOVER_PREFIX/sentinel")" = 'owner data' ]; then
	pass "the same command installs over an unfinished first install"
else
	fail "the same command installs over an unfinished first install"
fi
EMPTY_VERSIONS_PREFIX=$BASE/empty-versions-prefix
mkdir -p "$EMPTY_VERSIONS_PREFIX/versions"
if env HOME="$LEFTOVER_HOME" SOLSTONE_PROFILE="$LEFTOVER_HOME/.profile" \
	"$INSTALL" --prefix "$EMPTY_VERSIONS_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null 2>&1 \
	&& [ -L "$EMPTY_VERSIONS_PREFIX/current" ]; then
	pass "the same command installs over an interrupted first install's empty versions directory"
else
	fail "the same command installs over an interrupted first install's empty versions directory"
fi

expect_refuse upgrade-not-installed upgrade-requires-existing-route \
	env HOME="$BASE/fresh-upgrade-home" "$INSTALL" --upgrade --prefix "$BASE/fresh-upgrade-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"

V1_HOME=$BASE/v1-home
mkdir -p "$V1_HOME/.local/bin"
printf '%s\n' '#!/usr/bin/python3' 'from solstone.think.sol_cli import journal_main' >"$V1_HOME/.local/bin/journal"
chmod 755 "$V1_HOME/.local/bin/journal"
expect_refuse upgrade-not-installed v1-upgrade-names-the-plain-install \
	env HOME="$V1_HOME" "$INSTALL" --upgrade --prefix "$BASE/v1-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
# A Python journal launcher is not a route: the plain install fetches the tree and
# runs its own setup by absolute path, which is what replaces the old install.
V1_ARGS=$BASE/v1-setup-args
if env HOME="$V1_HOME" SOLSTONE_SETUP_ARGS_LOG="$V1_ARGS" \
	"$INSTALL" --no-path --prefix "$BASE/v1-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/v1-install.out" 2>&1; then
	if [ -x "$BASE/v1-prefix/current/bin/journal" ] \
		&& [ "$(sed -n '1p' "$V1_ARGS")" = setup ] \
		&& [ "$(sed -n '3p' "$V1_ARGS")" = --installer-transaction ]; then
		pass "python journal launcher installs the tree and runs its setup"
	else
		fail "python journal launcher install did not run the tree's setup: $(cat "$V1_ARGS" 2>/dev/null)"
	fi
else
	fail "python journal launcher blocked the install: $(cat "$BASE/v1-install.out")"
fi

PACKAGE_BIN=$BASE/package-bin
mkdir -p "$PACKAGE_BIN"
printf '%s\n' '#!/bin/sh' "printf '%s' 'install ok installed'" >"$PACKAGE_BIN/dpkg-query"
chmod 755 "$PACKAGE_BIN/dpkg-query"
expect_refuse 'sudo apt upgrade solstone-journal' package-route-names-apt \
	env PATH="$PACKAGE_BIN:$PATH" HOME="$BASE/package-home" "$INSTALL" --upgrade --prefix "$BASE/package-prefix" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
_count2=$(grep -c 'BEGIN solstone-journal PATH' "$HOME/.profile")
if [ "$_count" -eq 1 ] && [ "$_count2" -eq 1 ]; then
	pass "profile block not duplicated"
else
	fail "profile block count $_count -> $_count2"
fi

_help=$("$INSTALL" --help)
case $_help in
*--no-path*) pass "usage names --no-path" ;;
*) fail "usage names --no-path: $_help" ;;
esac

NO_PATH_HOME=$BASE/nopath-home
mkdir -p "$NO_PATH_HOME"
printf 'keep-profile\n' >"$NO_PATH_HOME/.profile"
NO_PATH_PREFIX=$BASE/nopath-prefix
NO_PATH_ARGS=$BASE/nopath-setup-args
if env HOME="$NO_PATH_HOME" SOLSTONE_SETUP_ARGS_LOG="$NO_PATH_ARGS" \
	"$INSTALL" --no-path --prefix "$NO_PATH_PREFIX" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$BASE/nopath.out" 2>&1; then
	if [ -x "$NO_PATH_PREFIX/current/bin/journal" ]; then
		pass "no-path install tree"
	else
		fail "no-path install tree"
	fi
	if grep -q 'BEGIN solstone-journal PATH' "$NO_PATH_HOME/.profile"; then
		fail "no-path left PATH block"
	elif [ "$(cat "$NO_PATH_HOME/.profile")" = "keep-profile" ]; then
		pass "no-path preserves profile"
	else
		fail "no-path mutated profile"
	fi
	if grep -q 'PATH not updated (--no-path)' "$BASE/nopath.out"; then
		pass "no-path reports skip"
	else
		fail "no-path reports skip: $(cat "$BASE/nopath.out")"
	fi
	if [ "$(sed -n '1p' "$NO_PATH_ARGS")" = setup ] \
		&& [ "$(sed -n '2p' "$NO_PATH_ARGS")" = --yes ] \
		&& [ "$(sed -n '3p' "$NO_PATH_ARGS")" = --installer-transaction ] \
		&& [ "$(sed -n '4p' "$NO_PATH_ARGS")" = --skip-path ] \
		&& [ "$(wc -l <"$NO_PATH_ARGS" | tr -d ' ')" -eq 4 ]; then
		pass "no-path is carried through setup"
	else
		fail "no-path setup arguments: $(cat "$NO_PATH_ARGS" 2>/dev/null)"
	fi
else
	fail "no-path install: $(cat "$BASE/nopath.out")"
fi

# digest-mismatch
printf '%s\n' "0000000000000000000000000000000000000000000000000000000000000000  good.tar.gz" >"$BASE/bad.sha256"
expect_refuse digest-mismatch digest-bad \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE" --sha256 "$BASE/bad.sha256" --release "$REL"

# a refusal must never touch the existing install
if [ -x "$PREFIX/current/bin/journal" ] && grep -F '# fixture-build: ok' "$PREFIX/current/bin/journal" >/dev/null; then
	pass "digest-mismatch refusal left previous current usable"
else
	fail "digest-mismatch refusal left previous current usable"
fi

REFUSAL_TMPDIR_PROBE=$BASE/tmpdir-refusal-probe
mkdir -p "$REFUSAL_TMPDIR_PROBE"
_status=0
TMPDIR="$REFUSAL_TMPDIR_PROBE" SOLSTONE_PROFILE="$HOME/.profile" \
	"$INSTALL" --prefix "$BASE/refusal-tmp-prefix" --archive "$ARCHIVE" --sha256 "$BASE/bad.sha256" --release "$REL" \
	>"$BASE/tmpdir-refusal.out" 2>&1 || _status=$?
_text=$(cat "$BASE/tmpdir-refusal.out")
if [ "$_status" -eq 0 ]; then
	fail "refusal cleanup TMPDIR probe: expected digest-mismatch, succeeded"
elif [ -n "$(ls "$REFUSAL_TMPDIR_PROBE")" ]; then
	fail "refusal cleanup TMPDIR probe: probe not empty"
else
	case $_text in
	*digest-mismatch*) pass "refusal cleans TMPDIR probe" ;;
	*) fail "refusal cleanup TMPDIR probe: wanted digest-mismatch in: $_text" ;;
	esac
fi

# release-invalid
printf '%s\n' "product=solstone-journal" >"$BASE/short.release"
expect_refuse release-invalid release-short \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/other" --archive "$ARCHIVE" --sha256 "$SHA" --release "$BASE/short.release"

# version-mismatch
make_release "$BASE/other.release" 9.9.9 "$TARGET"
expect_refuse version-mismatch version-other \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/other" --version 1.0.22 --archive "$ARCHIVE" --sha256 "$SHA" --release "$BASE/other.release"

# installer-outdated (fresh-fetch route)
make_release "$BASE/outdated-fetch-base.release" 1.0.22 "$TARGET"
sed 's/^min_bootstrap_revision=6$/min_bootstrap_revision=99/' "$BASE/outdated-fetch-base.release" >"$BASE/outdated-fetch.release"
expect_refuse installer-outdated installer-outdated-fresh-fetch \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/other" --archive "$ARCHIVE" --sha256 "$SHA" --release "$BASE/outdated-fetch.release"

# same version, different bytes: a respin before release, which install.sh
# must accept as an upgrade in place -- not refuse. This used to be the
# `conflicting-digest` refusal, and refusing it was the ship blocker: a
# legitimate rebuild of the version already on disk could never be installed
# by the documented route. install.sh's directories are content-addressed by
# `${VERSION}-${DIGEST12}` (see DEST above), so two builds of one version are
# never actually a collision on disk -- only a policy refusal that treated
# them as one. The digest/release-record checks earlier in this file (see the
# digest-mismatch and version-mismatch tests above) are what keep verifying a
# tampered or foreign artifact; neither is touched by this change.
_prev_current=$(readlink "$PREFIX/current")
STAGE2=$BASE/stage2
ARCHIVE2=$BASE/other.tar.gz
SHA2=$BASE/other.sha256
REL2=$BASE/other2.release
make_tree_tar "$ARCHIVE2" "$STAGE2" 'echo "# fixture-build: other" >/dev/null; exit 0'
sha_sidecar "$ARCHIVE2" "$SHA2"
make_release "$REL2" 1.0.22 "$TARGET"
if env HOME="$HOME" \
	"$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE2" --sha256 "$SHA2" --release "$REL2" \
	>"$BASE/respin.out" 2>&1; then
	pass "same-version respin installs"
else
	fail "same-version respin installs: $(cat "$BASE/respin.out")"
fi
if grep -F '# fixture-build: other' "$PREFIX/current/bin/journal" >/dev/null 2>&1; then
	pass "same-version respin flips current to the new build"
else
	fail "same-version respin flips current to the new build"
fi
if [ -x "$PREFIX/$_prev_current/bin/journal" ] && grep -F '# fixture-build: ok' "$PREFIX/$_prev_current/bin/journal" >/dev/null; then
	pass "same-version respin keeps the prior build's version directory"
else
	fail "same-version respin keeps the prior build's version directory"
fi

# The installer flips `current` before invoking the newly installed setup so
# setup observes the stable versioned-prefix identity. Exit 1 or 2 is setup's
# explicit pre-mutation refusal contract in installer-transaction mode, so
# only those statuses can safely restore the
# previous current target. Any other failure may follow a partial wrapper or
# service repoint and must leave current on the candidate for a safe retry.
FAIL_STAGE=$BASE/setup-fail-stage
FAIL_ARCHIVE=$BASE/setup-fail.tar.gz
FAIL_SHA=$BASE/setup-fail.sha256
FAIL_REL=$BASE/setup-fail.release
make_tree_tar "$FAIL_ARCHIVE" "$FAIL_STAGE" 'exit 2'
sha_sidecar "$FAIL_ARCHIVE" "$FAIL_SHA"
make_release "$FAIL_REL" 1.0.23 "$TARGET"
_before_failed_setup=$(readlink "$PREFIX/current")
cp "$PREFIX/install-receipt" "$BASE/receipt-before-setup-failure"
expect_refuse setup-failed setup-failure-is-named \
	env HOME="$HOME" "$INSTALL" --prefix "$PREFIX" --archive "$FAIL_ARCHIVE" --sha256 "$FAIL_SHA" --release "$FAIL_REL"
if [ "$(readlink "$PREFIX/current")" = "$_before_failed_setup" ]; then
	pass "setup failure restores previous current"
else
	fail "setup failure left current on the failed candidate"
fi
if cmp -s "$PREFIX/install-receipt" "$BASE/receipt-before-setup-failure"; then
	pass "setup failure preserves previous receipt"
else
	fail "setup failure rewrote the receipt"
fi
if find "$PREFIX" -maxdepth 1 -name '.install-receipt-*' | grep . >/dev/null; then
	fail "setup refusal left a staged receipt"
else
	pass "setup refusal removes its staged receipt"
fi

PARTIAL_FAIL_STAGE=$BASE/setup-partial-fail-stage
PARTIAL_FAIL_ARCHIVE=$BASE/setup-partial-fail.tar.gz
PARTIAL_FAIL_SHA=$BASE/setup-partial-fail.sha256
PARTIAL_FAIL_REL=$BASE/setup-partial-fail.release
make_tree_tar "$PARTIAL_FAIL_ARCHIVE" "$PARTIAL_FAIL_STAGE" '[ "${SOLSTONE_SETUP_RETRY:-0}" -eq 1 ] && exit 0; exit 3'
sha_sidecar "$PARTIAL_FAIL_ARCHIVE" "$PARTIAL_FAIL_SHA"
make_release "$PARTIAL_FAIL_REL" 1.0.24 "$TARGET"
_before_partial_failure=$(readlink "$PREFIX/current")
expect_refuse setup-failed setup-partial-failure-is-named \
	env HOME="$HOME" "$INSTALL" --prefix "$PREFIX" --archive "$PARTIAL_FAIL_ARCHIVE" --sha256 "$PARTIAL_FAIL_SHA" --release "$PARTIAL_FAIL_REL"
if [ "$(readlink "$PREFIX/current")" != "$_before_partial_failure" ] \
	&& grep -F 'exit 3' "$PREFIX/current/bin/journal" >/dev/null; then
	pass "post-mutation setup failure leaves current on the retryable candidate"
else
	fail "post-mutation setup failure restored an unsafe mixed installation"
fi
if grep -F 'journal_version=1.0.24' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'lane=release' "$PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=pending' "$PREFIX/install-receipt" >/dev/null; then
	pass "post-mutation setup failure publishes a retryable pending receipt"
else
	fail "post-mutation setup failure receipt: $(cat "$PREFIX/install-receipt" 2>/dev/null)"
fi
if find "$PREFIX" -maxdepth 1 -name '.install-receipt-*' | grep . >/dev/null; then
	fail "post-mutation setup failure left a staged receipt"
else
	pass "post-mutation setup failure removes its staged receipt"
fi
if env HOME="$HOME" SOLSTONE_SETUP_RETRY=1 "$INSTALL" --prefix "$PREFIX" \
	--archive "$PARTIAL_FAIL_ARCHIVE" --sha256 "$PARTIAL_FAIL_SHA" --release "$PARTIAL_FAIL_REL" >/dev/null \
	&& grep -F 'setup_status=complete' "$PREFIX/install-receipt" >/dev/null \
	&& ! grep -F 'setup_status=pending' "$PREFIX/install-receipt" >/dev/null; then
	pass "rerunning the same installer command completes pending setup"
else
	fail "same-command setup retry did not complete"
fi

# The root installer recognizes exit 80 from this bootstrap, so preserve the
# model-only status after publishing the candidate's pending receipt.
MODEL_FAIL_PREFIX=$BASE/model-fail-prefix
MODEL_FAIL_STAGE=$BASE/model-fail-stage
MODEL_FAIL_ARCHIVE=$BASE/model-fail.tar.gz
MODEL_FAIL_SHA=$BASE/model-fail.sha256
MODEL_FAIL_REL=$BASE/model-fail.release
make_tree_tar "$MODEL_FAIL_ARCHIVE" "$MODEL_FAIL_STAGE" 'exit 80'
sha_sidecar "$MODEL_FAIL_ARCHIVE" "$MODEL_FAIL_SHA"
make_release "$MODEL_FAIL_REL" 1.0.25 "$TARGET"
_model_status=0
env HOME="$HOME" "$INSTALL" --prefix "$MODEL_FAIL_PREFIX" \
	--archive "$MODEL_FAIL_ARCHIVE" --sha256 "$MODEL_FAIL_SHA" --release "$MODEL_FAIL_REL" \
	>"$BASE/model-fail.out" 2>&1 || _model_status=$?
if [ "$_model_status" -eq 80 ] \
	&& grep -F "${MODEL_FAIL_PREFIX}/current/bin/journal install-models --variant auto" "$BASE/model-fail.out" >/dev/null \
	&& grep -F 'setup_status=pending' "$MODEL_FAIL_PREFIX/install-receipt" >/dev/null \
	&& [ -x "$MODEL_FAIL_PREFIX/current/bin/journal" ]; then
	pass "model setup failure preserves exit 80 and names the installed binary"
else
	fail "model setup failure did not preserve the recovery contract: $(cat "$BASE/model-fail.out")"
fi

# Downgrades are only permitted to a retained directory in the signed epoch.
# Four distinct fixtures make the three-directory boundary observable.
DOWNGRADE_HOME=$BASE/downgrade-home
DOWNGRADE_PREFIX=$BASE/downgrade-prefix
mkdir -p "$DOWNGRADE_HOME"

# Component comparison must remain exact beyond awk/IEEE-754 integer precision.
HUGE_HOME=$BASE/huge-version-home
HUGE_PREFIX=$BASE/huge-version-prefix
mkdir -p "$HUGE_HOME"
for _huge_version in 2.0.9007199254740993 2.0.9007199254740992; do
	_huge_stage=$BASE/huge-${_huge_version}-stage
	_huge_archive=$BASE/huge-${_huge_version}.tar.gz
	_huge_sha=$BASE/huge-${_huge_version}.sha256
	_huge_release=$BASE/huge-${_huge_version}.release
	make_tree_tar "$_huge_archive" "$_huge_stage" "exit 0" "$_huge_version"
	sha_sidecar "$_huge_archive" "$_huge_sha"
	make_release "$_huge_release" "$_huge_version" "$TARGET"
done
env HOME="$HUGE_HOME" "$INSTALL" --prefix "$HUGE_PREFIX" \
	--archive "$BASE/huge-2.0.9007199254740993.tar.gz" \
	--sha256 "$BASE/huge-2.0.9007199254740993.sha256" \
	--release "$BASE/huge-2.0.9007199254740993.release" >/dev/null
_huge_current=$(readlink "$HUGE_PREFIX/current")
expect_refuse downgrade-refused huge-semver-downgrade-is-exact \
	env HOME="$HUGE_HOME" "$INSTALL" --prefix "$HUGE_PREFIX" \
	--archive "$BASE/huge-2.0.9007199254740992.tar.gz" \
	--sha256 "$BASE/huge-2.0.9007199254740992.sha256" \
	--release "$BASE/huge-2.0.9007199254740992.release"
if [ "$(readlink "$HUGE_PREFIX/current")" = "$_huge_current" ]; then
	pass "huge semver downgrade leaves current unchanged"
else
	fail "huge semver downgrade changed current"
fi

_patch=0
while [ "$_patch" -le 3 ]; do
	_version=2.0.${_patch}
	_stage=$BASE/downgrade-stage-${_patch}
	_archive=$BASE/downgrade-${_patch}.tar.gz
	_sha=$BASE/downgrade-${_patch}.sha256
	_release=$BASE/downgrade-${_patch}.release
	make_tree_tar "$_archive" "$_stage" "echo '# fixture-version: $_version' >/dev/null; exit 0"
	sha_sidecar "$_archive" "$_sha"
	make_release "$_release" "$_version" "$TARGET"
	env HOME="$DOWNGRADE_HOME" "$INSTALL" --prefix "$DOWNGRADE_PREFIX" \
		--archive "$_archive" --sha256 "$_sha" --release "$_release" >/dev/null
	# Deterministic order for the explicit retention-window checks.
	touch -t "20260903010${_patch}.00" "$DOWNGRADE_PREFIX/$(readlink "$DOWNGRADE_PREFIX/current")"
	_patch=$((_patch + 1))
done

_before_downgrade=$(readlink "$DOWNGRADE_PREFIX/current")
expect_refuse downgrade-refused downgrade-inside-window-refused \
	env HOME="$DOWNGRADE_HOME" "$INSTALL" --prefix "$DOWNGRADE_PREFIX" \
	--archive "$BASE/downgrade-2.tar.gz" --sha256 "$BASE/downgrade-2.sha256" \
	--release "$BASE/downgrade-2.release"
if [ "$(readlink "$DOWNGRADE_PREFIX/current")" = "$_before_downgrade" ] \
	&& grep -F '# fixture-version: 2.0.3' "$DOWNGRADE_PREFIX/current/bin/journal" >/dev/null; then
	pass "forward-only refuses downgrade even inside three-directory window"
else
	fail "downgrade inside window mutated current"
fi

_before_outside_window=$(readlink "$DOWNGRADE_PREFIX/current")
expect_refuse downgrade-refused downgrade-outside-window \
	env HOME="$DOWNGRADE_HOME" "$INSTALL" --prefix "$DOWNGRADE_PREFIX" \
	--archive "$BASE/downgrade-0.tar.gz" --sha256 "$BASE/downgrade-0.sha256" \
	--release "$BASE/downgrade-0.release"
if [ "$(readlink "$DOWNGRADE_PREFIX/current")" = "$_before_outside_window" ]; then
	pass "outside-window downgrade mutates no current target"
else
	fail "outside-window downgrade changed current"
fi

EPOCH_STAGE=$BASE/downgrade-epoch-stage
EPOCH_ARCHIVE=$BASE/downgrade-epoch.tar.gz
EPOCH_SHA=$BASE/downgrade-epoch.sha256
EPOCH_REL=$BASE/downgrade-epoch.release
make_tree_tar "$EPOCH_ARCHIVE" "$EPOCH_STAGE" 'exit 0'
sha_sidecar "$EPOCH_ARCHIVE" "$EPOCH_SHA"
make_release "$EPOCH_REL" 1.9.9 "$TARGET"
sed 's/^upgrade_epoch=journal-v2$/upgrade_epoch=journal-v3/' "$EPOCH_REL" >"$BASE/downgrade-epoch-other.release"
expect_refuse downgrade-refused downgrade-crosses-epoch \
	env HOME="$DOWNGRADE_HOME" "$INSTALL" --prefix "$DOWNGRADE_PREFIX" \
	--archive "$EPOCH_ARCHIVE" --sha256 "$EPOCH_SHA" \
	--release "$BASE/downgrade-epoch-other.release"

if env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune \
	>"$BASE/prune.out" 2>&1; then
	_version_dir_count=$(find "$DOWNGRADE_PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
	if [ "$_version_dir_count" -eq 3 ] && [ -d "$DOWNGRADE_PREFIX/$_before_outside_window" ]; then
		pass "explicit prune keeps three directories including current"
	else
		fail "explicit prune retained $_version_dir_count directories or removed current"
	fi
else
	fail "explicit prune: $(cat "$BASE/prune.out")"
fi

expect_refuse prune-unsafe prune-rejects-lane \
	env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune --lane release
expect_refuse prune-unsafe prune-rejects-origin \
	env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune --origin https://updates.solstone.app
expect_refuse "unknown argument --skip-signature" removed-signature-flag \
	env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune --skip-signature
expect_refuse prune-unsafe prune-rejects-path-flag \
	env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune --no-path
expect_refuse prune-unsafe prune-rejects-role-flag \
	env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune --role journal
expect_refuse prune-unsafe prune-rejects-no-start-flag \
	env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune --no-start

rm -f "$DOWNGRADE_PREFIX/install-receipt"
if env HOME="$DOWNGRADE_HOME" "$INSTALL_SOURCE" --prefix "$DOWNGRADE_PREFIX" --prune \
	>"$BASE/prune-receiptless.out" 2>&1; then
	pass "receipt-less verified tree can be pruned without a lane"
else
	fail "receipt-less prune: $(cat "$BASE/prune-receiptless.out")"
fi

# A successful install or update removes version directories outside the
# window, exactly as --prune would, except one something still runs from; and
# a directory the checks can't identify leaves every version in place.
AUTO_HOME=$BASE/autoprune-home
AUTO_PREFIX=$BASE/autoprune-prefix
mkdir -p "$AUTO_HOME/.local/bin"
_patch=0
while [ "$_patch" -le 2 ]; do
	env HOME="$AUTO_HOME" "$INSTALL" --prefix "$AUTO_PREFIX" \
		--archive "$BASE/downgrade-${_patch}.tar.gz" --sha256 "$BASE/downgrade-${_patch}.sha256" \
		--release "$BASE/downgrade-${_patch}.release" >/dev/null
	touch -t "20260903010${_patch}.00" "$AUTO_PREFIX/$(readlink "$AUTO_PREFIX/current")"
	_patch=$((_patch + 1))
done
_auto_oldest=$AUTO_PREFIX/$(ls -1t "$AUTO_PREFIX/versions" | tail -n 1 | sed 's|^|versions/|')
printf "#!/bin/bash\nSOL_BIN='%s/bin/solstone'\nexec \"\$SOL_BIN\" \"\$@\"\n" "$_auto_oldest" >"$AUTO_HOME/.local/bin/solstone"
if env HOME="$AUTO_HOME" "$INSTALL" --prefix "$AUTO_PREFIX" \
	--archive "$BASE/downgrade-3.tar.gz" --sha256 "$BASE/downgrade-3.sha256" \
	--release "$BASE/downgrade-3.release" >"$BASE/autoprune-inuse.out" 2>&1 \
	&& [ -d "$_auto_oldest" ] \
	&& [ "$(find "$AUTO_PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')" -eq 4 ]; then
	pass "an update keeps an old version the wrapper still names"
else
	fail "an update removed a version the wrapper names: $(cat "$BASE/autoprune-inuse.out")"
fi
touch -t "202609030103.00" "$AUTO_PREFIX/$(readlink "$AUTO_PREFIX/current")"
rm -f "$AUTO_HOME/.local/bin/solstone"
make_tree_tar "$BASE/autoprune-4.tar.gz" "$BASE/autoprune-4-stage" "echo '# fixture-version: 2.0.4' >/dev/null; exit 0"
sha_sidecar "$BASE/autoprune-4.tar.gz" "$BASE/autoprune-4.sha256"
make_release "$BASE/autoprune-4.release" 2.0.4 "$TARGET"
_auto_before=$(readlink "$AUTO_PREFIX/current")
if env HOME="$AUTO_HOME" "$INSTALL" --prefix "$AUTO_PREFIX" \
	--archive "$BASE/autoprune-4.tar.gz" --sha256 "$BASE/autoprune-4.sha256" \
	--release "$BASE/autoprune-4.release" >"$BASE/autoprune.out" 2>&1 \
	&& [ ! -d "$_auto_oldest" ] && [ -d "$AUTO_PREFIX/$_auto_before" ] \
	&& [ "$(find "$AUTO_PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')" -eq 3 ]; then
	pass "an update keeps the current version and the two before it"
else
	fail "an update did not prune to the window: $(cat "$BASE/autoprune.out")"
fi
expect_refuse downgrade-refused rollback-after-prune-refused \
	env HOME="$AUTO_HOME" "$INSTALL" --prefix "$AUTO_PREFIX" \
	--archive "$BASE/downgrade-3.tar.gz" --sha256 "$BASE/downgrade-3.sha256" \
	--release "$BASE/downgrade-3.release"
mkdir -p "$AUTO_PREFIX/versions/not-ours"
_auto_count=$(find "$AUTO_PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
make_tree_tar "$BASE/autoprune-5.tar.gz" "$BASE/autoprune-5-stage" "echo '# fixture-version: 2.0.5' >/dev/null; exit 0"
sha_sidecar "$BASE/autoprune-5.tar.gz" "$BASE/autoprune-5.sha256"
make_release "$BASE/autoprune-5.release" 2.0.5 "$TARGET"
if env HOME="$AUTO_HOME" "$INSTALL" --prefix "$AUTO_PREFIX" \
	--archive "$BASE/autoprune-5.tar.gz" --sha256 "$BASE/autoprune-5.sha256" \
	--release "$BASE/autoprune-5.release" >"$BASE/autoprune-foreign.out" 2>&1 \
	&& [ -d "$AUTO_PREFIX/versions/not-ours" ] \
	&& [ "$(find "$AUTO_PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')" -eq $((_auto_count + 1)) ]; then
	pass "an unidentified version directory leaves every version in place and the update succeeds"
else
	fail "an unidentified version directory: $(cat "$BASE/autoprune-foreign.out")"
fi

# negative twin: a tarball whose digest does not match its own .sha256 must
# still be refused, even when it is a same-version respin sitting right next
# to an installable one.
printf '%s\n' "0000000000000000000000000000000000000000000000000000000000000000  other.tar.gz" >"$BASE/respin-bad.sha256"
expect_refuse digest-mismatch respin-digest-bad \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$PREFIX" --archive "$ARCHIVE2" --sha256 "$BASE/respin-bad.sha256" --release "$REL2"

# negative twin: a .release record whose version disagrees with what was
# requested must still be refused, even for a same-version respin.
make_release "$BASE/respin-wrong-version.release" 9.9.9 "$TARGET"
expect_refuse version-mismatch respin-version-mismatch \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$PREFIX" --version 1.0.22 --archive "$ARCHIVE2" --sha256 "$SHA2" \
	--release "$BASE/respin-wrong-version.release"

# archive-absolute-path
ABS=$BASE/abs
mkdir -p "$ABS"
printf 'x\n' >"$ABS/file"
tar --absolute-names -czf "$BASE/abs.tar.gz" -C / "$(echo "$ABS/file" | sed 's|^/||')" 2>/dev/null || \
	tar -P -czf "$BASE/abs.tar.gz" "$ABS/file"
if tar -tzf "$BASE/abs.tar.gz" | grep -q '^/'; then
	sha_sidecar "$BASE/abs.tar.gz" "$BASE/abs.sha256"
	make_release "$BASE/abs.release" 2.0.0 "$TARGET"
	expect_refuse archive-absolute-path abs-member \
		env HOME="$HOME" \
		"$INSTALL" --prefix "$BASE/abs-prefix" --archive "$BASE/abs.tar.gz" --sha256 "$BASE/abs.sha256" --release "$BASE/abs.release"
else
	# GNU tar may strip; synthesize a header name with a leading slash via --transform
	tar -C "$ABS" --transform='s|^file|/etc/solstone-abs|' -czf "$BASE/abs.tar.gz" file
	if tar -tzf "$BASE/abs.tar.gz" | grep -q '^/'; then
		sha_sidecar "$BASE/abs.tar.gz" "$BASE/abs.sha256"
		make_release "$BASE/abs.release" 2.0.0 "$TARGET"
		expect_refuse archive-absolute-path abs-member \
			env HOME="$HOME" \
			"$INSTALL" --prefix "$BASE/abs-prefix" --archive "$BASE/abs.tar.gz" --sha256 "$BASE/abs.sha256" --release "$BASE/abs.release"
	else
		fail "archive-absolute-path: could not craft absolute member"
	fi
fi

# archive-parent-traversal
tar -C "$STAGE" --transform='s|^bin|../bin|' -czf "$BASE/dotdot.tar.gz" bin
sha_sidecar "$BASE/dotdot.tar.gz" "$BASE/dotdot.sha256"
make_release "$BASE/dotdot.release" 2.0.1 "$TARGET"
expect_refuse archive-parent-traversal parent-member \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/dot-prefix" --archive "$BASE/dotdot.tar.gz" --sha256 "$BASE/dotdot.sha256" --release "$BASE/dotdot.release"

# archive-symlink-escape
SYM=$BASE/sym
mkdir -p "$SYM"
ln -s /etc/passwd "$SYM/link"
tar -C "$SYM" -czf "$BASE/sym.tar.gz" link
sha_sidecar "$BASE/sym.tar.gz" "$BASE/sym.sha256"
make_release "$BASE/sym.release" 2.0.2 "$TARGET"
expect_refuse archive-symlink-escape symlink-abs \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/sym-prefix" --archive "$BASE/sym.tar.gz" --sha256 "$BASE/sym.sha256" --release "$BASE/sym.release"

# archive-hardlink-escape
HL=$BASE/hl
mkdir -p "$HL"
printf 'x\n' >"$HL/a"
ln "$HL/a" "$HL/b"
tar -C "$HL" -czf "$BASE/hl.tar.gz" a b
sha_sidecar "$BASE/hl.tar.gz" "$BASE/hl.sha256"
make_release "$BASE/hl.release" 2.0.3 "$TARGET"
expect_refuse archive-hardlink-escape hardlink \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/hl-prefix" --archive "$BASE/hl.tar.gz" --sha256 "$BASE/hl.sha256" --release "$BASE/hl.release"

# archive-symlink-then-child
SC=$BASE/sc
mkdir -p "$SC"
ln -s target "$SC/dir"
printf 'z\n' >"$SC/file"
tar -C "$SC" -czf "$BASE/sc.tar.gz" dir --transform='s|^file|dir/file|' file
sha_sidecar "$BASE/sc.tar.gz" "$BASE/sc.sha256"
make_release "$BASE/sc.release" 2.0.4 "$TARGET"
expect_refuse archive-symlink-then-child symlink-child \
	env HOME="$HOME" \
	"$INSTALL" --prefix "$BASE/sc-prefix" --archive "$BASE/sc.tar.gz" --sha256 "$BASE/sc.sha256" --release "$BASE/sc.release"

# A response truncated anywhere before the last `main "$@"` line may parse or
# fail to parse, but it must not execute an install action. Exercise cuts before
# the function, inside it, and immediately before its EOF call.
_main_line=$(awk '/^main\(\) \{/ { print NR; exit }' "$INSTALL_SOURCE")
_call_line=$(awk '/^main "\$@"$/ { print NR; exit }' "$INSTALL_SOURCE")
if [ -z "$_main_line" ] || [ -z "$_call_line" ] || [ "$_call_line" -le "$_main_line" ]; then
	fail "installer main-at-EOF structure"
else
	_cut_index=0
	for _cut_line in "$((_main_line - 1))" "$((_main_line + 8))" "$((_call_line - 1))"; do
		_cut_index=$((_cut_index + 1))
		_cut_script=$BASE/install-truncated-${_cut_index}.sh
		_cut_home=$BASE/truncated-home-${_cut_index}
		_cut_prefix=$BASE/truncated-prefix-${_cut_index}
		head -n "$_cut_line" "$INSTALL_SOURCE" >"$_cut_script"
		chmod 755 "$_cut_script"
		mkdir -p "$_cut_home"
		printf 'profile sentinel\n' >"$_cut_home/.profile"
		env HOME="$_cut_home" "$_cut_script" --prefix "$_cut_prefix" \
			--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null 2>&1 || true
		if [ ! -e "$_cut_prefix" ] && [ "$(cat "$_cut_home/.profile")" = "profile sentinel" ]; then
			pass "truncated installer cut ${_cut_index} executes no action"
		else
			fail "truncated installer cut ${_cut_index} mutated install or profile"
		fi
	done
fi

# --- Role & No-Start Contract v2 Test Suites ---

# Role flag validation
expect_refuse role-invalid role-flag-invalid \
	env HOME="$HOME" "$INSTALL" --role invalid --prefix "$BASE/invalid-role-prefix" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"

# Fresh CLI installation
CLI_HOME=$BASE/cli-home
CLI_PREFIX=$BASE/cli-prefix
CLI_SETUP_LOG=$BASE/cli-setup.log
mkdir -p "$CLI_HOME"
if env HOME="$CLI_HOME" SOLSTONE_SETUP_ARGS_LOG="$CLI_SETUP_LOG" \
	"$INSTALL" --role cli --prefix "$CLI_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=cli' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'journal_state=unknown' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=none' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=not-applicable' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& [ ! -f "$CLI_SETUP_LOG" ]; then
	pass "role=cli installs without running setup"
else
	fail "role=cli installation failed or invoked setup: $(cat "$CLI_PREFIX/install-receipt" 2>/dev/null)"
fi

# A cli install has no managed wrapper, so interactive shells get the PATH
# block too: in each of ~/.bashrc and ~/.zshrc that exists, guarded so a shell
# reading both files adds the directory once.
CLIRC_HOME=$BASE/clirc-home
CLIRC_PREFIX=$BASE/clirc-prefix
mkdir -p "$CLIRC_HOME"
printf '# owner bashrc\n' >"$CLIRC_HOME/.bashrc"
printf '# owner zshrc\n' >"$CLIRC_HOME/.zshrc"
if env HOME="$CLIRC_HOME" "$INSTALL" --role cli --prefix "$CLIRC_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >"$BASE/clirc.out" 2>&1 \
	&& [ "$(grep -c -Fx '# BEGIN solstone-journal PATH' "$CLIRC_HOME/.bashrc")" -eq 1 ] \
	&& [ "$(grep -c -Fx '# BEGIN solstone-journal PATH' "$CLIRC_HOME/.zshrc")" -eq 1 ] \
	&& grep -Fx '# owner zshrc' "$CLIRC_HOME/.zshrc" >/dev/null \
	&& [ "$(env -i HOME="$CLIRC_HOME" PATH=/usr/bin:/bin sh -c '. "$HOME/.profile"; . "$HOME/.bashrc"; printf %s "$PATH"' | tr ':' '\n' | grep -c -Fx "$CLIRC_PREFIX/current/bin")" -eq 1 ]; then
	pass "role=cli writes one guarded PATH block to each existing shell rc"
else
	fail "role=cli shell rc PATH blocks: $(cat "$BASE/clirc.out")"
fi
CLIRC_NONE_HOME=$BASE/clirc-none-home
mkdir -p "$CLIRC_NONE_HOME"
if env HOME="$CLIRC_NONE_HOME" "$INSTALL" --role cli --prefix "$BASE/clirc-none-prefix" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null 2>&1 \
	&& [ ! -e "$CLIRC_NONE_HOME/.bashrc" ] && [ ! -e "$CLIRC_NONE_HOME/.zshrc" ]; then
	pass "role=cli creates no shell rc file that did not exist"
else
	fail "role=cli created a shell rc file"
fi
# A journal install owns the command through its wrapper, so it takes a cli
# install's block back out of the shell rc files and leaves the owner's lines.
JRC_HOME=$BASE/jrc-home
mkdir -p "$JRC_HOME"
printf '# owner bashrc\n# BEGIN solstone-journal PATH\nPATH="/old/current/bin${PATH:+:$PATH}"\nexport PATH\n# END solstone-journal PATH\n' >"$JRC_HOME/.bashrc"
if env HOME="$JRC_HOME" "$INSTALL" --role journal --prefix "$BASE/jrc-prefix" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null 2>&1 \
	&& ! grep -F 'solstone-journal PATH' "$JRC_HOME/.bashrc" >/dev/null \
	&& grep -Fx '# owner bashrc' "$JRC_HOME/.bashrc" >/dev/null \
	&& grep -Fx '# BEGIN solstone-journal PATH' "$JRC_HOME/.profile" >/dev/null; then
	pass "role=journal removes a cli PATH block from shell rc files"
else
	fail "role=journal left a PATH block in ~/.bashrc"
fi

# Fresh journal installation with --no-start
NOSTART_HOME=$BASE/nostart-home
NOSTART_PREFIX=$BASE/nostart-prefix
NOSTART_SETUP_LOG=$BASE/nostart-setup.log
mkdir -p "$NOSTART_HOME"
if env HOME="$NOSTART_HOME" SOLSTONE_SETUP_ARGS_LOG="$NOSTART_SETUP_LOG" \
	"$INSTALL" --role journal --no-start --prefix "$NOSTART_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=journal' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'journal_state=present' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=no-start' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=complete' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F -- '--skip-service' "$NOSTART_SETUP_LOG" >/dev/null; then
	pass "role=journal with --no-start passes --skip-service and records service_policy=no-start"
else
	fail "role=journal --no-start failed: $(cat "$NOSTART_PREFIX/install-receipt" 2>/dev/null)"
fi

# CLI installation with --no-start
CLINOSTART_HOME=$BASE/clinostart-home
CLINOSTART_PREFIX=$BASE/clinostart-prefix
mkdir -p "$CLINOSTART_HOME"
if env HOME="$CLINOSTART_HOME" \
	"$INSTALL" --role cli --no-start --prefix "$CLINOSTART_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=cli' "$CLINOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=none' "$CLINOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=not-applicable' "$CLINOSTART_PREFIX/install-receipt" >/dev/null; then
	pass "role=cli with --no-start records service_policy=none"
else
	fail "role=cli --no-start failed"
fi

# Plain upgrade of CLI install with --role cli preserves role=cli
if env HOME="$CLI_HOME" \
	"$INSTALL" --role cli --prefix "$CLI_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=cli' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=none' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=not-applicable' "$CLI_PREFIX/install-receipt" >/dev/null; then
	pass "plain upgrade of cli install with --role cli preserves role=cli"
else
	fail "plain upgrade of cli install with --role cli lost role=cli"
fi

# Default upgrade (absent --role) over complete CLI install promotes CLI -> journal and runs setup
CLI_PROMOTE_SETUP_LOG=$BASE/cli-promote-setup.log
if env HOME="$CLI_HOME" SOLSTONE_SETUP_ARGS_LOG="$CLI_PROMOTE_SETUP_LOG" \
	"$INSTALL" --prefix "$CLI_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=journal' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=start' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=complete' "$CLI_PREFIX/install-receipt" >/dev/null \
	&& [ -s "$CLI_PROMOTE_SETUP_LOG" ]; then
	pass "default install over CLI prefix promotes to role=journal and runs setup"
else
	fail "default install over CLI prefix failed to promote to journal or run setup"
fi

# Journal complete + start + --no-start on same digest is a no-op: keeps start, no setup run, receipt byte-identical
NOOP_START_HOME=$BASE/noop-start-home
NOOP_START_PREFIX=$BASE/noop-start-prefix
NOOP_START_SETUP_LOG=$BASE/noop-start-setup.log
mkdir -p "$NOOP_START_HOME"
env HOME="$NOOP_START_HOME" SOLSTONE_SETUP_ARGS_LOG="$NOOP_START_SETUP_LOG" \
	"$INSTALL" --role journal --prefix "$NOOP_START_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
cp "$NOOP_START_PREFIX/install-receipt" "$BASE/noop-start-receipt.saved"
_log_size_before=$(wc -c <"$NOOP_START_SETUP_LOG" | tr -d ' ')
if env HOME="$NOOP_START_HOME" SOLSTONE_SETUP_ARGS_LOG="$NOOP_START_SETUP_LOG" \
	"$INSTALL" --role journal --no-start --prefix "$NOOP_START_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& cmp "$NOOP_START_PREFIX/install-receipt" "$BASE/noop-start-receipt.saved" >/dev/null \
	&& [ "$(wc -c <"$NOOP_START_SETUP_LOG" | tr -d ' ')" = "$_log_size_before" ]; then
	pass "journal complete+start with --no-start is a no-op preserving start without running setup or rewriting receipt"
else
	fail "journal complete+start with --no-start failed no-op test"
fi

# Journal complete + no-start + default over same digest is NOT a no-op: runs setup without --skip-service and records start
NOOP_PROMOTE_SETUP_LOG=$BASE/noop-promote-setup.log
if env HOME="$NOSTART_HOME" SOLSTONE_SETUP_ARGS_LOG="$NOOP_PROMOTE_SETUP_LOG" \
	"$INSTALL" --prefix "$NOSTART_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=journal' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'service_policy=start' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& grep -F 'setup_status=complete' "$NOSTART_PREFIX/install-receipt" >/dev/null \
	&& [ -s "$NOOP_PROMOTE_SETUP_LOG" ] \
	&& ! grep -F -- '--skip-service' "$NOOP_PROMOTE_SETUP_LOG" >/dev/null; then
	pass "default install over complete no-start runs setup without --skip-service and updates service_policy=start"
else
	fail "default install over complete no-start promotion failed"
fi

# CLI complete + --role cli identical digest is a no-op: receipt byte-identical
CLI_NOOP_HOME=$BASE/cli-noop-home
CLI_NOOP_PREFIX=$BASE/cli-noop-prefix
mkdir -p "$CLI_NOOP_HOME"
env HOME="$CLI_NOOP_HOME" \
	"$INSTALL" --role cli --prefix "$CLI_NOOP_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
cp "$CLI_NOOP_PREFIX/install-receipt" "$BASE/cli-noop-receipt.saved"
if env HOME="$CLI_NOOP_HOME" \
	"$INSTALL" --role cli --prefix "$CLI_NOOP_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& cmp "$CLI_NOOP_PREFIX/install-receipt" "$BASE/cli-noop-receipt.saved" >/dev/null; then
	pass "cli with --role cli on identical digest is a no-op without rewriting receipt"
else
	fail "cli with --role cli identical digest no-op failed"
fi

# Broken solstone --version candidate refuses candidate-invalid before displacement/receipt rewrite
BROKEN_LAUNCH_HOME=$BASE/broken-launch-home
BROKEN_LAUNCH_PREFIX=$BASE/broken-launch-prefix
mkdir -p "$BROKEN_LAUNCH_HOME"
env HOME="$BROKEN_LAUNCH_HOME" \
	"$INSTALL" --role cli --prefix "$BROKEN_LAUNCH_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
cp "$BROKEN_LAUNCH_PREFIX/install-receipt" "$BASE/broken-launch-receipt.saved"
_broken_current_target=$(readlink "$BROKEN_LAUNCH_PREFIX/current")

BROKEN_ARCHIVE=$BASE/broken-launch.tar.gz
BROKEN_SHA=$BASE/broken-launch.sha256
BROKEN_REL=$BASE/broken-launch.release
BROKEN_STAGE=$BASE/broken-launch-stage
mkdir -p "$BROKEN_STAGE/bin"
cat <<EOF >"$BROKEN_STAGE/bin/journal"
#!/bin/sh
if [ "\${1:-}" = "--version" ]; then
	printf 'journal (solstone) 1.0.24\n'
	exit 0
fi
exit 0
EOF
cat <<EOF >"$BROKEN_STAGE/bin/solstone"
#!/bin/sh
if [ "\${1:-}" = "--version" ]; then
	printf 'solstone wrong-version\n'
	exit 0
fi
exit 0
EOF
chmod 755 "$BROKEN_STAGE/bin/journal" "$BROKEN_STAGE/bin/solstone"
tar -C "$BROKEN_STAGE" -czf "$BROKEN_ARCHIVE" bin
sha_sidecar "$BROKEN_ARCHIVE" "$BROKEN_SHA"
make_release "$BROKEN_REL" 1.0.24 "$TARGET"

expect_refuse candidate-invalid broken-launcher-version-refused \
	env HOME="$BROKEN_LAUNCH_HOME" "$INSTALL" --role cli --prefix "$BROKEN_LAUNCH_PREFIX" \
	--archive "$BROKEN_ARCHIVE" --sha256 "$BROKEN_SHA" --release "$BROKEN_REL"

if [ "$(readlink "$BROKEN_LAUNCH_PREFIX/current")" = "$_broken_current_target" ] \
	&& cmp "$BROKEN_LAUNCH_PREFIX/install-receipt" "$BASE/broken-launch-receipt.saved" >/dev/null; then
	pass "candidate launcher failure leaves current symlink and receipt untouched"
else
	fail "candidate launcher failure modified current symlink or receipt"
fi

# bash warns on stderr when LC_ALL names a locale the machine lacks; the launchers' versions still match
LOCALE_HOME=$BASE/locale-home
LOCALE_PREFIX=$BASE/locale-prefix
LOCALE_STAGE=$BASE/locale-stage
LOCALE_ARCHIVE=$BASE/locale.tar.gz
LOCALE_SHA=$BASE/locale.sha256
mkdir -p "$LOCALE_HOME" "$BASE/bash-as-sh"
ln -s "$(command -v bash)" "$BASE/bash-as-sh/sh"
make_tree_tar "$LOCALE_ARCHIVE" "$LOCALE_STAGE"
sed -i "1s|.*|#!$BASE/bash-as-sh/sh|" "$LOCALE_STAGE/bin/journal" "$LOCALE_STAGE/bin/solstone"
tar -C "$LOCALE_STAGE" -czf "$LOCALE_ARCHIVE" bin
sha_sidecar "$LOCALE_ARCHIVE" "$LOCALE_SHA"
if LC_ALL=xx_XX.UTF-8 "$LOCALE_STAGE/bin/solstone" --version 2>&1 >/dev/null | grep -F xx_XX.UTF-8 >/dev/null; then
	pass "bash launcher warns on stderr for an uninstalled LC_ALL locale"
else
	fail "bash launcher printed no warning, so the uninstalled-locale install below proves nothing"
fi
if env HOME="$LOCALE_HOME" LC_ALL=xx_XX.UTF-8 \
	"$INSTALL" --role cli --prefix "$LOCALE_PREFIX" \
	--archive "$LOCALE_ARCHIVE" --sha256 "$LOCALE_SHA" --release "$REL" >"$BASE/locale.out" 2>&1 \
	&& [ -x "$LOCALE_PREFIX/current/bin/solstone" ]; then
	pass "installs when LC_ALL names a locale the machine lacks"
else
	fail "uninstalled LC_ALL locale refused the install: $(cat "$BASE/locale.out")"
fi

# 8-field release installs cleanly
LEGACY_REL_PREFIX=$BASE/legacy-rel-prefix
LEGACY_REL_HOME=$BASE/legacy-rel-home
mkdir -p "$LEGACY_REL_HOME"
LEGACY_REL=$BASE/legacy-8field.release
make_legacy_release "$LEGACY_REL" 1.0.22 "$TARGET"
if env HOME="$LEGACY_REL_HOME" \
	"$INSTALL" --prefix "$LEGACY_REL_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$LEGACY_REL" >/dev/null \
	&& [ -x "$LEGACY_REL_PREFIX/current/bin/journal" ]; then
	pass "legacy 8-field release installs cleanly"
else
	fail "legacy 8-field release install failed"
fi

# Legacy receipt without role fields maps journal/unknown/start and refuses --role cli
sed '/^role=/d; /^journal_state=/d; /^service_policy=/d; /^setup_status=/d' "$LEGACY_REL_PREFIX/install-receipt" >"$BASE/legacy-no-role.receipt"
cp "$BASE/legacy-no-role.receipt" "$LEGACY_REL_PREFIX/install-receipt"
expect_refuse role-conflict legacy-receipt-refuses-cli \
	env HOME="$LEGACY_REL_HOME" "$INSTALL" --role cli --prefix "$LEGACY_REL_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$LEGACY_REL"

# Receipt-less adopted tree + --role cli -> role-conflict
ADOPTED_PREFIX=$BASE/adopted-prefix
ADOPTED_HOME=$BASE/adopted-home
mkdir -p "$ADOPTED_HOME"
env HOME="$ADOPTED_HOME" "$INSTALL" --prefix "$ADOPTED_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
rm -f "$ADOPTED_PREFIX/install-receipt"
expect_refuse role-conflict adopted-tree-refuses-cli \
	env HOME="$ADOPTED_HOME" "$INSTALL" --role cli --lane release --prefix "$ADOPTED_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"

# Transition journal to cli with existing wrapper triggers role-conflict
CONFLICT_HOME=$BASE/conflict-home
CONFLICT_PREFIX=$BASE/conflict-prefix
mkdir -p "$CONFLICT_HOME/.local/bin"
if env HOME="$CONFLICT_HOME" "$INSTALL" --prefix "$CONFLICT_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null; then
	printf '#!/bin/sh\nexec "%s/current/bin/journal" "$@"\n' "$CONFLICT_PREFIX" >"$CONFLICT_HOME/.local/bin/journal"
	chmod 755 "$CONFLICT_HOME/.local/bin/journal"
	expect_refuse role-conflict journal-to-cli-with-wrapper-conflicts \
		env HOME="$CONFLICT_HOME" "$INSTALL" --role cli --prefix "$CONFLICT_PREFIX" \
		--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
	rm -f "$CONFLICT_HOME/.local/bin/journal"
	if env HOME="$CONFLICT_HOME" "$INSTALL" --role cli --prefix "$CONFLICT_PREFIX" \
		--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
		&& grep -F 'role=cli' "$CONFLICT_PREFIX/install-receipt" >/dev/null \
		&& grep -F 'journal_state=present' "$CONFLICT_PREFIX/install-receipt" >/dev/null \
		&& grep -F 'service_policy=none' "$CONFLICT_PREFIX/install-receipt" >/dev/null; then
		pass "journal-to-cli transition succeeds once wrapper is cleared, preserving journal_state=present"
	else
		fail "journal-to-cli transition without wrapper failed"
	fi
else
	fail "conflict test base setup failed"
fi

# Journal -> CLI transition succeeds when wrapper for this prefix is removed, even with foreign wrapper and config.toml present
FOREIGN_HOME=$BASE/foreign-home
FOREIGN_PREFIX=$BASE/foreign-prefix
FOREIGN_OTHER_PREFIX=$BASE/other-prefix
mkdir -p "$FOREIGN_HOME/.local/bin" "$FOREIGN_HOME/.config/solstone"
touch "$FOREIGN_HOME/.config/solstone/config.toml"
env HOME="$FOREIGN_HOME" "$INSTALL" --prefix "$FOREIGN_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
# Set wrapper pointing to foreign other prefix
printf '#!/bin/sh\nSOL_BIN="%s/current/bin/journal"\nexec "$SOL_BIN" "$@"\n' "$FOREIGN_OTHER_PREFIX" >"$FOREIGN_HOME/.local/bin/journal"
printf '#!/bin/sh\nSOL_BIN="%s/current/bin/solstone"\nexec "$SOL_BIN" "$@"\n' "$FOREIGN_OTHER_PREFIX" >"$FOREIGN_HOME/.local/bin/solstone"
chmod 755 "$FOREIGN_HOME/.local/bin/journal" "$FOREIGN_HOME/.local/bin/solstone"

if env HOME="$FOREIGN_HOME" "$INSTALL" --role cli --prefix "$FOREIGN_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null \
	&& grep -F 'role=cli' "$FOREIGN_PREFIX/install-receipt" >/dev/null; then
	pass "journal-to-cli succeeds with foreign wrapper and config.toml present"
else
	fail "journal-to-cli with foreign wrapper failed"
fi

# Malformed / ambiguous wrapper refuses role-conflict
MAL_WRAP_HOME=$BASE/mal-wrap-home
MAL_WRAP_PREFIX=$BASE/mal-wrap-prefix
mkdir -p "$MAL_WRAP_HOME/.local/bin"
env HOME="$MAL_WRAP_HOME" "$INSTALL" --prefix "$MAL_WRAP_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
printf 'garbage wrapper content without SOL_BIN or prefix\n' >"$MAL_WRAP_HOME/.local/bin/journal"
chmod 755 "$MAL_WRAP_HOME/.local/bin/journal"
expect_refuse role-conflict malformed-wrapper-refused \
	env HOME="$MAL_WRAP_HOME" "$INSTALL" --role cli --prefix "$MAL_WRAP_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
case $_text in
*--clean-uninstall*) fail "uncertain wrapper refusal recommends cleanup" ;;
*"leave the artifacts in place"*"support request"*)
	if [ "$(cat "$MAL_WRAP_HOME/.local/bin/journal")" = 'garbage wrapper content without SOL_BIN or prefix' ]; then
		pass "uncertain wrapper refusal leaves artifact untouched and names support recovery"
	else
		fail "uncertain wrapper refusal changed the artifact"
	fi
	;;
*) fail "uncertain wrapper refusal lacks leave-in-place recovery: $_text" ;;
esac

# Leftover transaction marker policy conflict
MARKER_HOME=$BASE/marker-home
MARKER_PREFIX=$BASE/marker-prefix
mkdir -p "$MARKER_HOME"
env HOME="$MARKER_HOME" "$INSTALL" --prefix "$MARKER_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
MARKER_ARCHIVE=$BASE/marker-cand.tar.gz
MARKER_SHA=$BASE/marker-cand.sha256
MARKER_REL=$BASE/marker-cand.release
make_tree_tar "$MARKER_ARCHIVE" "$BASE/marker-stage"
sha_sidecar "$MARKER_ARCHIVE" "$MARKER_SHA"
make_release "$MARKER_REL" 1.0.23 "$TARGET"
MARKER_DIGEST=$(sha256sum "$MARKER_ARCHIVE" | awk '{print $1}')
MARKER_DIGEST_12=$(printf '%s' "$MARKER_DIGEST" | cut -c1-12)
MARKER_DEST=$MARKER_PREFIX/versions/1.0.23-${MARKER_DIGEST_12}
mkdir -p "$MARKER_DEST"
printf '%s\n' "$MARKER_DIGEST" >"$MARKER_DEST/.archive-sha256"
cp "$MARKER_REL" "$MARKER_DEST/.release"
printf '%s\n' \
	'token=testtoken' \
	'old_current=' \
	'old_receipt_role=' \
	'old_receipt_status=' \
	"candidate_dest=$MARKER_DEST" \
	"candidate_digest=$MARKER_DIGEST" \
	'requested_role=journal' \
	'requested_no_start=0' \
	'prior_service_policy=' \
	'phase=candidate-extracted' \
	>"$MARKER_DEST/.install-transaction-testtoken"
expect_refuse transaction-policy-conflict transaction-marker-role-conflict \
	env HOME="$MARKER_HOME" "$INSTALL" --role cli --prefix "$MARKER_PREFIX" \
	--archive "$MARKER_ARCHIVE" --sha256 "$MARKER_SHA" --release "$MARKER_REL"
expect_refuse transaction-policy-conflict transaction-marker-no-start-conflict \
	env HOME="$MARKER_HOME" "$INSTALL" --role journal --no-start --prefix "$MARKER_PREFIX" \
	--archive "$MARKER_ARCHIVE" --sha256 "$MARKER_SHA" --release "$MARKER_REL"
rm -f "$MARKER_DEST/.install-transaction-testtoken"
rm -rf "$MARKER_PREFIX"

# Interrupted-CLI candidate retry exception:
# Journal prefix with wrapper bound to this prefix + transaction marker requested_role=cli
# on candidate DEST permits retry with --role cli without role-conflict.
INTR_CLI_HOME=$BASE/intr-cli-home
INTR_CLI_PREFIX=$BASE/intr-cli-prefix
mkdir -p "$INTR_CLI_HOME/.local/bin"
env HOME="$INTR_CLI_HOME" "$INSTALL" --prefix "$INTR_CLI_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
INTR_CAND_ARCHIVE=$BASE/intr-cand.tar.gz
INTR_CAND_SHA=$BASE/intr-cand.sha256
INTR_CAND_REL=$BASE/intr-cand.release
make_tree_tar "$INTR_CAND_ARCHIVE" "$BASE/intr-cand-stage"
sha_sidecar "$INTR_CAND_ARCHIVE" "$INTR_CAND_SHA"
make_release "$INTR_CAND_REL" 1.0.25 "$TARGET"
INTR_CAND_DIGEST=$(awk '{print $1}' "$INTR_CAND_SHA")
INTR_CAND_DIG12=$(printf '%s' "$INTR_CAND_DIGEST" | cut -c1-12)
INTR_CAND_DEST=$INTR_CLI_PREFIX/versions/1.0.25-${INTR_CAND_DIG12}
mkdir -p "$INTR_CAND_DEST"
tar -xzf "$INTR_CAND_ARCHIVE" -C "$INTR_CAND_DEST"
printf '%s\n' "$(cat "$INTR_CAND_REL")" >"$INTR_CAND_DEST/.release"
printf '%s\n' "$INTR_CAND_DIGEST" >"$INTR_CAND_DEST/.archive-sha256"
printf '%s\n' \
	'token=testtoken' \
	'old_current=versions/1.0.22-3cbea66bdfed' \
	'old_receipt_role=journal' \
	'old_receipt_status=complete' \
	"candidate_dest=$INTR_CAND_DEST" \
	"candidate_digest=$INTR_CAND_DIGEST" \
	'requested_role=cli' \
	'requested_no_start=1' \
	'prior_service_policy=start' \
	'phase=extract' \
	>"$INTR_CAND_DEST/.install-transaction-testtoken"
if env HOME="$INTR_CLI_HOME" "$INSTALL" --role cli --prefix "$INTR_CLI_PREFIX" \
	--archive "$INTR_CAND_ARCHIVE" --sha256 "$INTR_CAND_SHA" --release "$INTR_CAND_REL" >/dev/null \
	&& grep -F 'role=cli' "$INTR_CLI_PREFIX/install-receipt" >/dev/null; then
	pass "interrupted CLI candidate treats --no-start as no effect on retry"
else
	fail "interrupted CLI candidate retry failed"
fi

# A hard stop (power loss, SIGKILL) gives the installer no chance to publish a
# pending receipt or clean up. Each stub kills the installer at one point, so
# what stays on disk is what a stop there leaves. Every case first checks that
# state, then repeats the command.
HS_AFTER_FLIP=$BASE/hs-after-flip-bin
HS_BEFORE_MARKER=$BASE/hs-before-marker-bin
mkdir -p "$HS_AFTER_FLIP" "$HS_BEFORE_MARKER" "$BASE/hs-tmp"
printf '%s\n' '#!/bin/sh' "\"$(command -v ln)\" \"\$@\" || exit" \
	'[ "${1:-}" != -sfn ] || kill -KILL "$PPID"' >"$HS_AFTER_FLIP/ln"
printf '%s\n' '#!/bin/sh' 'case "$*" in' \
	'*/.install-transaction-*) kill -KILL "$PPID"; exit 1 ;;' 'esac' \
	"exec \"$(command -v rm)\" \"\$@\"" >"$HS_BEFORE_MARKER/rm"
chmod 755 "$HS_AFTER_FLIP/ln" "$HS_BEFORE_MARKER/rm"

hs_build() {
	make_tree_tar "$BASE/hs-$1.tar.gz" "$BASE/hs-$1-stage" "# build $1
printf 'run\n' >>\"\$HOME/setup-runs\"
exit \"\${HS_SETUP_EXIT:-0}\""
	sha_sidecar "$BASE/hs-$1.tar.gz" "$BASE/hs-$1.sha256"
	make_release "$BASE/hs-$1.release" "$2" "$TARGET"
}

hs_tree() {
	printf 'versions/%s-%s' "$(awk -F= '$1=="version"{print $2}' "$BASE/hs-$1.release")" \
		"$(cut -c1-12 "$BASE/hs-$1.sha256")"
}

# hs_run BUILD [installer options]. HS_STOP names a stub directory, or nothing.
hs_run() {
	_hs_build=$1
	shift
	HS_STATUS=0
	env HOME="$HS_HOME" TMPDIR="$BASE/hs-tmp" PATH="${HS_STOP:+$HS_STOP:}$PATH" \
		HS_SETUP_EXIT="$HS_SETUP_EXIT" SOLSTONE_SETUP_ARGS_LOG="$HS_HOME/setup-args" \
		"$INSTALL" --no-path --prefix "$HS_PREFIX" --archive "$BASE/hs-$_hs_build.tar.gz" \
		--sha256 "$BASE/hs-$_hs_build.sha256" --release "$BASE/hs-$_hs_build.release" "$@" \
		>"$HS_HOME/out" 2>&1 || HS_STATUS=$?
}

hs_field() {
	awk -F= -v key="$1" '$1==key{print $2}' "$HS_PREFIX/install-receipt"
}

hs_state() {
	_hs_markers=0
	for _hs_marker in "$HS_PREFIX/current"/.install-transaction-*; do
		[ ! -f "$_hs_marker" ] || _hs_markers=$((_hs_markers + 1))
	done
	_hs_setups=0
	[ ! -f "$HS_HOME/setup-runs" ] || _hs_setups=$(wc -l <"$HS_HOME/setup-runs" | tr -d ' ')
	printf '%s receipt=%s/%s/%s/%s markers=%s setups=%s' "$(readlink "$HS_PREFIX/current")" \
		"$(hs_field journal_version)" "$(hs_field role)" "$(hs_field service_policy)" \
		"$(hs_field setup_status)" "$_hs_markers" "$_hs_setups"
}

hs_expect() {
	_hs_got=$(hs_state)
	if [ "$_hs_got" = "$2" ]; then
		pass "$1"
	else
		fail "$1: wanted [$2], got [$_hs_got]: $(tail -n 3 "$HS_HOME/out")"
	fi
}

hs_done() {
	if [ "$HS_STATUS" -eq 0 ]; then
		hs_expect "$1" "$2"
	else
		fail "$1: exit $HS_STATUS: $(tail -n 3 "$HS_HOME/out")"
	fi
}

hs_refused() {
	if [ "$HS_STATUS" -ne 0 ] && grep -F "$1" "$HS_HOME/out" >/dev/null; then
		hs_expect "$2" "$3"
	else
		fail "$2: wanted refusal $1, exit $HS_STATUS: $(tail -n 3 "$HS_HOME/out")"
	fi
}

# hs_begin CASE [installer options]: a finished install of build a.
hs_begin() {
	HS_HOME=$BASE/hs-$1-home
	HS_PREFIX=$BASE/hs-$1-prefix
	shift
	mkdir -p "$HS_HOME"
	HS_STOP=
	HS_SETUP_EXIT=0
	hs_run a "$@"
	[ "$HS_STATUS" -eq 0 ] || fail "hard-stop fixture install: $(cat "$HS_HOME/out")"
}

# hs_stop STUBS BUILD [installer options]
hs_stop() {
	HS_STOP=$1
	shift
	hs_run "$@"
	HS_STOP=
	[ "$HS_STATUS" -eq 137 ] || fail "hard stop did not kill the installer: exit $HS_STATUS"
}

hs_build a 1.0.22
hs_build b 1.0.23
hs_build rebuilt 1.0.22
hs_build c 1.0.24

for _hs_next in b rebuilt; do
	_hs_version=$(awk -F= '$1=="version"{print $2}' "$BASE/hs-$_hs_next.release")
	hs_begin "upgrade-$_hs_next"
	hs_stop "$HS_AFTER_FLIP" "$_hs_next"
	hs_expect "hard stop during an upgrade to $_hs_next leaves the old complete receipt" \
		"$(hs_tree $_hs_next) receipt=1.0.22/journal/start/complete markers=1 setups=1"
	hs_run "$_hs_next"
	hs_done "the same command finishes a hard-stopped upgrade to $_hs_next" \
		"$(hs_tree $_hs_next) receipt=$_hs_version/journal/start/complete markers=0 setups=2"
	cp "$HS_PREFIX/install-receipt" "$HS_HOME/receipt.saved"
	hs_run "$_hs_next"
	if cmp -s "$HS_PREFIX/install-receipt" "$HS_HOME/receipt.saved"; then
		hs_done "a finished upgrade to $_hs_next is not set up again" \
			"$(hs_tree $_hs_next) receipt=$_hs_version/journal/start/complete markers=0 setups=2"
	else
		fail "a finished upgrade to $_hs_next rewrote its receipt"
	fi
done
if [ "$("$BASE/hs-upgrade-b-prefix/current/bin/solstone" --version)" = 'solstone 1.0.23' ]; then
	pass "the launcher runs the finished upgrade"
else
	fail "the launcher does not run the finished upgrade"
fi

hs_begin no-start --no-start
hs_stop "$HS_AFTER_FLIP" b --no-start
hs_expect "hard stop during a no-start upgrade leaves the old complete receipt" \
	"$(hs_tree b) receipt=1.0.22/journal/no-start/complete markers=1 setups=1"
rm -f "$HS_HOME/setup-args"
hs_run b --no-start
hs_done "the same command finishes a hard-stopped no-start upgrade" \
	"$(hs_tree b) receipt=1.0.23/journal/no-start/complete markers=0 setups=2"
if grep -Fx -- '--skip-service' "$HS_HOME/setup-args" >/dev/null 2>&1; then
	pass "a finished no-start upgrade keeps --skip-service"
else
	fail "a finished no-start upgrade dropped --skip-service"
fi

hs_begin skipped-signature
sed 's/^signature_verification=verified$/signature_verification=skipped/' \
	"$HS_PREFIX/install-receipt" >"$HS_HOME/receipt.skipped"
cp "$HS_HOME/receipt.skipped" "$HS_PREFIX/install-receipt"
hs_stop "$HS_AFTER_FLIP" b
hs_run b
hs_done "a hard-stopped upgrade from an unverified install is finished, not only verified" \
	"$(hs_tree b) receipt=1.0.23/journal/start/complete markers=0 setups=2"

hs_begin cli --role cli
hs_stop "$HS_AFTER_FLIP" b --role cli
hs_expect "hard stop during a cli upgrade leaves the old receipt" \
	"$(hs_tree b) receipt=1.0.22/cli/none/not-applicable markers=1 setups=0"
hs_run b --role cli
hs_done "the same command finishes a hard-stopped cli upgrade" \
	"$(hs_tree b) receipt=1.0.23/cli/none/not-applicable markers=0 setups=0"

hs_begin late
hs_stop "$HS_BEFORE_MARKER" b
hs_expect "hard stop after the receipt leaves only the marker" \
	"$(hs_tree b) receipt=1.0.23/journal/start/complete markers=1 setups=2"
hs_run b
hs_done "the same command clears a leftover marker" \
	"$(hs_tree b) receipt=1.0.23/journal/start/complete markers=0 setups=3"

# Setup refusing a first attempt goes back to the old install. After a hard stop
# there is no finished install to go back to, so the new build stays, pending.
hs_begin refused
hs_stop "$HS_AFTER_FLIP" b
HS_SETUP_EXIT=2
hs_run b
hs_refused setup-failed "setup refusing after a hard stop leaves the new build pending" \
	"$(hs_tree b) receipt=1.0.23/journal/start/pending markers=1 setups=2"
HS_SETUP_EXIT=0
hs_run b
hs_done "the pending build finishes once setup accepts it" \
	"$(hs_tree b) receipt=1.0.23/journal/start/complete markers=0 setups=3"

hs_begin third
hs_stop "$HS_AFTER_FLIP" b
HS_SETUP_EXIT=2
hs_run c
hs_refused setup-failed "setup refusing a third build does not go back to an unfinished one" \
	"$(hs_tree c) receipt=1.0.24/journal/start/pending markers=0 setups=2"
HS_SETUP_EXIT=80
hs_run c
if [ "$HS_STATUS" -eq 80 ]; then
	hs_expect "a second unfinished try keeps the start policy" \
		"$(hs_tree c) receipt=1.0.24/journal/start/pending markers=0 setups=3"
else
	fail "a second unfinished try: wanted exit 80, got $HS_STATUS: $(tail -n 3 "$HS_HOME/out")"
fi
HS_SETUP_EXIT=0
hs_run c
hs_done "the third build finishes once setup accepts it" \
	"$(hs_tree c) receipt=1.0.24/journal/start/complete markers=0 setups=4"

# A rebuild shares its version with the receipt, so only its marker shows here
# that it isn't a finished install either.
hs_begin rebuilt-third
hs_stop "$HS_AFTER_FLIP" rebuilt
HS_SETUP_EXIT=2
hs_run c
hs_refused setup-failed "setup refusing a later build does not go back to an unfinished rebuild" \
	"$(hs_tree c) receipt=1.0.24/journal/start/pending markers=0 setups=2"

hs_begin no-start-refused --no-start
hs_stop "$HS_AFTER_FLIP" b --no-start
HS_SETUP_EXIT=2
hs_run b --no-start
hs_refused setup-failed "a pending no-start upgrade keeps its policy" \
	"$(hs_tree b) receipt=1.0.23/journal/no-start/pending markers=1 setups=2"

# A first install has no earlier receipt to be mistaken for its own. With none,
# the lane has to be named.
HS_HOME=$BASE/hs-first-home
HS_PREFIX=$BASE/hs-first-prefix
HS_SETUP_EXIT=0
mkdir -p "$HS_HOME"
hs_stop "$HS_AFTER_FLIP" a
hs_run a --lane release
hs_done "a hard-stopped first install finishes once its lane is named" \
	"$(hs_tree a) receipt=1.0.22/journal/start/complete markers=0 setups=1"

hs_begin conflict
hs_stop "$HS_AFTER_FLIP" b
_hs_stopped=$(hs_state)
hs_run b --role cli
hs_refused transaction-policy-conflict "a hard-stopped upgrade refuses another role" "$_hs_stopped"
hs_run b --no-start
hs_refused transaction-policy-conflict "a hard-stopped upgrade refuses another start policy" "$_hs_stopped"
mkdir -p "$BASE/hs-outside"
printf '%s\n' keep >"$BASE/hs-outside/file"
for _hs_marker in "$HS_PREFIX/current"/.install-transaction-*; do
	sed "s|^old_current=.*|old_current=$BASE/hs-outside|" "$_hs_marker" >"$HS_HOME/marker"
	cp "$HS_HOME/marker" "$_hs_marker"
done
HS_SETUP_EXIT=2
hs_run b
if [ "$(cat "$BASE/hs-outside/file")" = keep ]; then
	hs_refused setup-failed "a path written in a marker is never selected" \
		"$(hs_tree b) receipt=1.0.23/journal/start/pending markers=1 setups=2"
else
	fail "a path written in a marker was changed"
fi

hs_begin duplicate
hs_stop "$HS_AFTER_FLIP" b
printf '%s\n' 'journal_version=1.0.23' >>"$HS_PREFIX/install-receipt"
_hs_stopped=$(hs_state)
hs_run b
hs_refused receipt-invalid "a hard-stopped upgrade still refuses a duplicate receipt field" "$_hs_stopped"

# A receipt that names no version says nothing about the selected tree.
hs_begin versionless
sed '/^journal_version=/d' "$HS_PREFIX/install-receipt" >"$HS_HOME/receipt.versionless"
cp "$HS_HOME/receipt.versionless" "$HS_PREFIX/install-receipt"
hs_run a
hs_done "a finished install whose receipt names no version is not set up again" \
	"$(hs_tree a) receipt=/journal/start/complete markers=0 setups=1"

# Downgrade compatibility-unknown checks
COMPAT_HOME=$BASE/compat-home
COMPAT_PREFIX=$BASE/compat-prefix
mkdir -p "$COMPAT_HOME"
# 1. Install 2.0.2 as role=cli (so journal_state=unknown)
make_tree_tar "$BASE/compat-2.0.2.tar.gz" "$BASE/compat-2.0.2-stage"
sha_sidecar "$BASE/compat-2.0.2.tar.gz" "$BASE/compat-2.0.2.sha256"
make_release "$BASE/compat-2.0.2.release" 2.0.2 "$TARGET" 1.0.0 2.0.2
env HOME="$COMPAT_HOME" "$INSTALL" --role cli --prefix "$COMPAT_PREFIX" \
	--archive "$BASE/compat-2.0.2.tar.gz" --sha256 "$BASE/compat-2.0.2.sha256" \
	--release "$BASE/compat-2.0.2.release" >/dev/null
# Also stage a 2.0.1 candidate
make_tree_tar "$BASE/compat-2.0.1.tar.gz" "$BASE/compat-2.0.1-stage"
sha_sidecar "$BASE/compat-2.0.1.tar.gz" "$BASE/compat-2.0.1.sha256"
make_release "$BASE/compat-2.0.1.release" 2.0.1 "$TARGET" 1.0.0 2.0.1
# Downgrade with journal_state=unknown must refuse compatibility-unknown
expect_refuse downgrade-refused downgrade-with-unknown-state-refused \
	env HOME="$COMPAT_HOME" "$INSTALL" --prefix "$COMPAT_PREFIX" \
	--archive "$BASE/compat-2.0.1.tar.gz" --sha256 "$BASE/compat-2.0.1.sha256" \
	--release "$BASE/compat-2.0.1.release"

# Receipt malformation and invalid triple checks
MALFORM_HOME=$BASE/malform-home
MALFORM_PREFIX=$BASE/malform-receipt-prefix
mkdir -p "$MALFORM_HOME"
env HOME="$MALFORM_HOME" "$INSTALL" --prefix "$MALFORM_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" >/dev/null
cp "$MALFORM_PREFIX/install-receipt" "$BASE/malform.receipt.good"

# Duplicate key
printf 'role=journal\n' >>"$MALFORM_PREFIX/install-receipt"
expect_refuse receipt-invalid receipt-duplicate-key \
	env HOME="$MALFORM_HOME" "$INSTALL" --prefix "$MALFORM_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
cp "$BASE/malform.receipt.good" "$MALFORM_PREFIX/install-receipt"

# Invalid triple: cli + start
sed '/^role=/d; /^service_policy=/d; /^setup_status=/d' "$BASE/malform.receipt.good" >"$MALFORM_PREFIX/install-receipt"
printf 'role=cli\nservice_policy=start\nsetup_status=not-applicable\n' >>"$MALFORM_PREFIX/install-receipt"
expect_refuse receipt-invalid receipt-invalid-triple-cli-start \
	env HOME="$MALFORM_HOME" "$INSTALL" --prefix "$MALFORM_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
cp "$BASE/malform.receipt.good" "$MALFORM_PREFIX/install-receipt"

# Invalid triple: journal + complete + none
sed '/^role=/d; /^service_policy=/d; /^setup_status=/d' "$BASE/malform.receipt.good" >"$MALFORM_PREFIX/install-receipt"
printf 'role=journal\nservice_policy=none\nsetup_status=complete\n' >>"$MALFORM_PREFIX/install-receipt"
expect_refuse receipt-invalid receipt-invalid-triple-journal-none \
	env HOME="$MALFORM_HOME" "$INSTALL" --prefix "$MALFORM_PREFIX" \
	--archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"

rm -rf "$MALFORM_PREFIX"

# loopback serve + fetch (not a second origin; digest still verified)
BIN=$ROOT/core/target/debug/solstone-distribution
BUILD_LOG=$BASE/solstone-dist-build.log
if [ ! -x "$BIN" ]; then
	CARGO_HOME=$REAL_CARGO_HOME RUSTUP_HOME=$REAL_RUSTUP_HOME \
		cargo build --manifest-path "$ROOT/core/Cargo.toml" -p solstone-core-distribution --bin solstone-distribution --offline >"$BUILD_LOG" 2>&1 || true
fi
if [ -x "$BIN" ]; then
	SERVE=$BASE/origin
	_base=solstone-journal-3.0.0-${TARGET}
	_object=$SERVE/solstone-journal/release/3.0.0
	mkdir -p "$_object"
	cp "$ARCHIVE" "$_object/${_base}.tar.gz"
	make_release "$_object/${_base}.release" 3.0.0 "$TARGET"
	sha_sidecar "$_object/${_base}.tar.gz" "$_object/${_base}.sha256"
	make_manifest "$_object/${_base}.manifest.json" "$_object/${_base}.tar.gz" "$_object/${_base}.sha256" "$_object/${_base}.release"
	minisign -S -s "$TEST_SECRET" -m "$_object/${_base}.manifest.json" >/dev/null
	printf 'version=3.0.0\n' >"$SERVE/solstone-journal/release/latest"
	"$BIN" cleanroom-serve "$SERVE" >"$BASE/serve.out" 2>"$BASE/serve.err" &
	_srv=$!
	_i=0
	while [ "$_i" -lt 50 ]; do
		[ -s "$BASE/serve.out" ] && break
		_i=$((_i + 1))
		sleep 1
	done
	_addr=$(head -1 "$BASE/serve.out")
	if [ -n "$_addr" ]; then
		if env HOME="$HOME" \
			"$INSTALL" --prefix "$BASE/net-prefix" --origin "http://${_addr}"; then
			if [ -x "$BASE/net-prefix/current/bin/journal" ]; then
				pass "loopback fetch install"
			else
				fail "loopback fetch install: missing bin"
			fi
		else
			fail "loopback fetch install"
		fi
	else
		fail "loopback serve produced no address: $(cat "$BASE/serve.err")"
	fi
	kill "$_srv" 2>/dev/null || true
	wait "$_srv" 2>/dev/null || true
else
	fail "loopback fetch install: distribution binary missing"
	tail -n 20 "$BUILD_LOG" >&2 || true
fi

# --- Linux Floor Contract Test Suite ---

for _name in glibc-too-old cxx-runtime-missing cxx-runtime-too-old runtime-library-missing libc-undetermined; do
	if grep -F "#   $_name" "$INSTALL_SOURCE" >/dev/null; then
		pass "INSTALL_REFUSALS comment lists $_name"
	else
		fail "INSTALL_REFUSALS comment missing $_name"
	fi
done

FLOOR_PREFIX_1=$BASE/floor-prefix-1
expect_refuse glibc-too-old floor-glibc-too-old \
	env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBC_VERSION=2.31 \
	"$INSTALL" --prefix "$FLOOR_PREFIX_1" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if [ ! -e "$FLOOR_PREFIX_1" ]; then
	pass "floor glibc-too-old does not create prefix"
else
	fail "floor glibc-too-old created prefix"
fi

FLOOR_PREFIX_2=$BASE/floor-prefix-2
expect_refuse cxx-runtime-missing floor-cxx-runtime-missing \
	env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBSTDCXX_GLIBCXX=missing \
	"$INSTALL" --prefix "$FLOOR_PREFIX_2" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if [ ! -e "$FLOOR_PREFIX_2" ]; then
	pass "floor cxx-runtime-missing does not create prefix"
else
	fail "floor cxx-runtime-missing created prefix"
fi

FLOOR_PREFIX_3=$BASE/floor-prefix-3
expect_refuse cxx-runtime-too-old floor-cxx-runtime-too-old \
	env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBSTDCXX_GLIBCXX="GLIBCXX_3.4.28" \
	"$INSTALL" --prefix "$FLOOR_PREFIX_3" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL"
if [ ! -e "$FLOOR_PREFIX_3" ]; then
	pass "floor cxx-runtime-too-old does not create prefix"
else
	fail "floor cxx-runtime-too-old created prefix"
fi

FLOOR_PREFIX_4=$BASE/floor-prefix-4
_out_4=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_4=0
env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBGOMP=missing \
	"$INSTALL" --prefix "$FLOOR_PREFIX_4" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$_out_4" 2>&1 || _st_4=$?
_text_4=$(cat "$_out_4")
rm -f "$_out_4"
if [ "$_st_4" -ne 0 ] && [ ! -e "$FLOOR_PREFIX_4" ]; then
	case $_text_4 in
	*runtime-library-missing*libgomp.so.1*) pass "floor runtime-library-missing libgomp.so.1" ;;
	*) fail "floor runtime-library-missing libgomp.so.1: wanted runtime-library-missing and libgomp.so.1 in: $_text_4" ;;
	esac
else
	fail "floor runtime-library-missing libgomp.so.1 succeeded or created prefix"
fi

FLOOR_PREFIX_5=$BASE/floor-prefix-5
_out_5=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_5=0
env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBGCC_S=missing \
	"$INSTALL" --prefix "$FLOOR_PREFIX_5" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$_out_5" 2>&1 || _st_5=$?
_text_5=$(cat "$_out_5")
rm -f "$_out_5"
if [ "$_st_5" -ne 0 ] && [ ! -e "$FLOOR_PREFIX_5" ]; then
	case $_text_5 in
	*runtime-library-missing*libgcc_s.so.1*) pass "floor runtime-library-missing libgcc_s.so.1" ;;
	*) fail "floor runtime-library-missing libgcc_s.so.1: wanted runtime-library-missing and libgcc_s.so.1 in: $_text_5" ;;
	esac
else
	fail "floor runtime-library-missing libgcc_s.so.1 succeeded or created prefix"
fi

FLOOR_PREFIX_5Z=$BASE/floor-prefix-5z
_out_5z=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_5z=0
env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBZ=missing \
	"$INSTALL" --prefix "$FLOOR_PREFIX_5Z" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$_out_5z" 2>&1 || _st_5z=$?
_text_5z=$(cat "$_out_5z")
rm -f "$_out_5z"
if [ "$_st_5z" -ne 0 ] && [ ! -e "$FLOOR_PREFIX_5Z" ]; then
	case $_text_5z in
	*runtime-library-missing*libz.so.1*) pass "floor runtime-library-missing libz.so.1" ;;
	*) fail "floor runtime-library-missing libz.so.1: wanted runtime-library-missing and libz.so.1 in: $_text_5z" ;;
	esac
else
	fail "floor runtime-library-missing libz.so.1 succeeded or created prefix"
fi

FLOOR_PREFIX_6=$BASE/floor-prefix-6
_out_6=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_6=0
(
	unset SOLSTONE_LIBC_VERSION
	env HOME="$HOME" SOLSTONE_UNAME_S=Linux \
		"$INSTALL" --prefix "$FLOOR_PREFIX_6" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
		>"$_out_6" 2>&1
) || _st_6=$?
_text_6=$(cat "$_out_6")
rm -f "$_out_6"
if [ "$_st_6" -ne 0 ] && [ ! -e "$FLOOR_PREFIX_6" ]; then
	case $_text_6 in
	*libc-undetermined*) pass "floor libc-undetermined when unset" ;;
	*) fail "floor libc-undetermined: wanted libc-undetermined in: $_text_6" ;;
	esac
else
	fail "floor libc-undetermined succeeded or created prefix"
fi

FLOOR_PREFIX_7=$BASE/floor-prefix-7
_out_7=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_7=0
env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBC_VERSION=2.31 \
	"$INSTALL" --upgrade --prefix "$FLOOR_PREFIX_7" --archive "$ARCHIVE" --sha256 "$SHA" --release "$REL" \
	>"$_out_7" 2>&1 || _st_7=$?
_text_7=$(cat "$_out_7")
rm -f "$_out_7"
if [ "$_st_7" -ne 0 ] && [ ! -e "$FLOOR_PREFIX_7" ]; then
	case $_text_7 in
	*glibc-too-old*The\ current\ install\ is\ untouched*keeps\ running*) pass "floor upgrade refusal preserves running install" ;;
	*) fail "floor upgrade refusal: wanted glibc-too-old, untouched, keeps running in: $_text_7" ;;
	esac
else
	fail "floor upgrade refusal succeeded or created prefix"
fi

_out_8=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_8=0
env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBC_VERSION=2.34 SOLSTONE_LIBSTDCXX_GLIBCXX="GLIBCXX_3.4.29 GLIBCXX_3.4.30" \
	"$INSTALL" --prefix "$BASE/floor-prefix-8" --archive /nope --sha256 /nope --release /nope \
	>"$_out_8" 2>&1 || _st_8=$?
_text_8=$(cat "$_out_8")
rm -f "$_out_8"
case $_text_8 in
*"warning: local transcription"* | *glibc-too-old* | *cxx-runtime-missing* | *cxx-runtime-too-old*)
	fail "floor passing glibc 2.34 with 3.4.30: had unexpected warning or refusal: $_text_8"
	;;
*)
	pass "floor passing glibc 2.34 with 3.4.30 produces no transcription warning"
	;;
esac

_out_9=$(mktemp "$BASE/solstone-install-test-output-XXXXXX")
_st_9=0
env HOME="$HOME" SOLSTONE_UNAME_S=Linux SOLSTONE_LIBC_VERSION=2.34 SOLSTONE_LIBSTDCXX_GLIBCXX="GLIBCXX_3.4.29" \
	"$INSTALL" --prefix "$BASE/floor-prefix-9" --archive /nope --sha256 /nope --release /nope \
	>"$_out_9" 2>&1 || _st_9=$?
_text_9=$(cat "$_out_9")
rm -f "$_out_9"
case $_text_9 in
*glibc-too-old* | *cxx-runtime-missing* | *cxx-runtime-too-old* | *"GCC 12"*)
	fail "floor passing glibc 2.34 without 3.4.30 had unexpected warning or refusal: $_text_9"
	;;
*)
	pass "floor passing glibc 2.34 without 3.4.30 passes with no GCC 12 warning"
	;;
esac

# Post-quantum verification bridge contracts (bootstrap revision 5).
PQ_HOME=$BASE/pq-home
PQ_PREFIX=$BASE/pq-prefix
mkdir -p "$PQ_HOME"
make_tree_tar "$BASE/pq-2.0.10.tar.gz" "$BASE/pq-2.0.10-stage" "exit 0" 2.0.10
sha_sidecar "$BASE/pq-2.0.10.tar.gz" "$BASE/pq-2.0.10.sha256"
make_release "$BASE/pq-2.0.10.release" 2.0.10 "$TARGET"
make_manifest "$BASE/pq-2.0.10.manifest.json" "$BASE/pq-2.0.10.tar.gz" "$BASE/pq-2.0.10.sha256" "$BASE/pq-2.0.10.release"
minisign -S -s "$TEST_SECRET" -m "$BASE/pq-2.0.10.manifest.json" >/dev/null

# Partial --pq-* flag set fails closed.
expect_refuse pq-invalid-args pq-partial-flags \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--pq-verifier /bin/true \
	--archive "$BASE/pq-2.0.10.tar.gz" --sha256 "$BASE/pq-2.0.10.sha256" \
	--release "$BASE/pq-2.0.10.release" \
	--manifest "$BASE/pq-2.0.10.manifest.json" --minisig "$BASE/pq-2.0.10.manifest.json.minisig"

# Fresh install writes bootstrap_revision=6 without pq_verification when PQ_REQUIRED=0.
env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--archive "$BASE/pq-2.0.10.tar.gz" --sha256 "$BASE/pq-2.0.10.sha256" \
	--release "$BASE/pq-2.0.10.release" \
	--manifest "$BASE/pq-2.0.10.manifest.json" --minisig "$BASE/pq-2.0.10.manifest.json.minisig" >/dev/null
if grep -Fqx 'bootstrap_revision=6' "$PQ_PREFIX/install-receipt" \
	&& ! grep -Fq 'pq_verification=' "$PQ_PREFIX/install-receipt"; then
	pass "fresh non-PQ install writes bootstrap_revision=6 without pq_verification"
else
	fail "unexpected receipt after fresh non-PQ install: $(cat "$PQ_PREFIX/install-receipt")"
fi

# F11/F17: Pre-deployed rev-5 script installing an authentic pre-bridge binary
# (exact exit 64 + "unrecognized flag: --verify-target") must NOT strand the owner
# when no hard PQ trigger is present, whereas a broken/crashing binary fails closed!
make_tree_tar "$BASE/pq-2.0.11.tar.gz" "$BASE/pq-2.0.11-stage" "exit 0" 2.0.11
sha_sidecar "$BASE/pq-2.0.11.tar.gz" "$BASE/pq-2.0.11.sha256"
make_release "$BASE/pq-2.0.11.release" 2.0.11 "$TARGET"
make_manifest "$BASE/pq-2.0.11.manifest.json" "$BASE/pq-2.0.11.tar.gz" "$BASE/pq-2.0.11.sha256" "$BASE/pq-2.0.11.release"
minisign -S -s "$TEST_SECRET" -m "$BASE/pq-2.0.11.manifest.json" >/dev/null
PQ_PREDEPLOY_PREFIX=$BASE/pq-predeploy-prefix
env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" \
	--archive "$BASE/pq-2.0.10.tar.gz" --sha256 "$BASE/pq-2.0.10.sha256" \
	--release "$BASE/pq-2.0.10.release" \
	--manifest "$BASE/pq-2.0.10.manifest.json" --minisig "$BASE/pq-2.0.10.manifest.json.minisig" >/dev/null
_pq_pre_dest="$PQ_PREDEPLOY_PREFIX/$(readlink "$PQ_PREDEPLOY_PREFIX/current")"
# First: broken/unreadable/crashing stub (exit 126 / unexpected output) MUST fail closed!
cat >"$_pq_pre_dest/bin/solstone" <<'BROKENEOF'
#!/bin/sh
echo "exec failure" >&2
exit 126
BROKENEOF
chmod 755 "$_pq_pre_dest/bin/solstone"
expect_refuse "pq-verification-failed: installed verifier failed capability probe" pq-broken-verifier-fails-closed-on-soft-receipt \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" --upgrade \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"
# Also exit 0 stub (not authentic pre-bridge exit 64 + unrecognized flag) MUST fail closed!
printf '#!/bin/sh\nexit 0\n' >"$_pq_pre_dest/bin/solstone"
chmod 755 "$_pq_pre_dest/bin/solstone"
expect_refuse "pq-verification-failed: installed verifier failed capability probe" pq-exit0-verifier-fails-closed-on-soft-receipt \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" --upgrade \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"
# Authentic pre-bridge response (exit 64 + "unrecognized flag: --verify-target") succeeds!
cat >"$_pq_pre_dest/bin/solstone" <<'PREEOF'
#!/bin/sh
if [ "${1:-}" = update ] && [ "${2:-}" = --verify-target ]; then
	printf 'unrecognized flag: --verify-target\n' >&2
	exit 64
fi
exit 0
PREEOF
chmod 755 "$_pq_pre_dest/bin/solstone"
if env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" --upgrade \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig" >/dev/null 2>&1; then
	pass "pre-deployed rev-5 over authentic pre-bridge binary (exit 64) is not stranded"
else
	fail "pre-deployed rev-5 over authentic pre-bridge binary stranded owner"
fi
_pq_pre_dest11="$PQ_PREDEPLOY_PREFIX/$(readlink "$PQ_PREDEPLOY_PREFIX/current")"
cat >"$_pq_pre_dest11/bin/solstone" <<'PREEOF2'
#!/bin/sh
if [ "${1:-}" = update ] && [ "${2:-}" = --verify-target ]; then
	printf 'unrecognized flag: --verify-target\n' >&2
	exit 64
fi
exit 0
PREEOF2
chmod 755 "$_pq_pre_dest11/bin/solstone"

# F11 hard triggers: pq_verification=verified and update-auth/state.json NEVER degrade
# even when the installed binary lacks --verify-target.
cp "$PQ_PREDEPLOY_PREFIX/install-receipt" "$BASE/pq-predeploy.receipt.orig"
printf 'pq_verification=verified\n' >>"$PQ_PREDEPLOY_PREFIX/install-receipt"
expect_refuse pq-verification-failed pq-hard-receipt-never-degrades \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" --upgrade \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"
cp "$BASE/pq-predeploy.receipt.orig" "$PQ_PREDEPLOY_PREFIX/install-receipt"
PQ_HARD_XDG=$BASE/pq-hard-xdg
mkdir -p "$PQ_HARD_XDG/solstone/update-auth"
printf '{"v":1}\n' >"$PQ_HARD_XDG/solstone/update-auth/state.json"
expect_refuse pq-verification-failed pq-hard-state-never-degrades \
	env HOME="$PQ_HOME" XDG_DATA_HOME="$PQ_HARD_XDG" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" --upgrade \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"

# Malformed pq_verification receipt value refused.
printf 'pq_verification=bogus\n' >>"$PQ_PREDEPLOY_PREFIX/install-receipt"
expect_refuse receipt-invalid pq-receipt-invalid-value \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREDEPLOY_PREFIX" --upgrade \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"
cp "$BASE/pq-predeploy.receipt.orig" "$PQ_PREDEPLOY_PREFIX/install-receipt"

# Offline --archive over a revision-5 bridge tree (binary supports --verify-target) without --pq-* self-detects and refuses.
_pq_dest_10="$PQ_PREFIX/$(readlink "$PQ_PREFIX/current")"
cp "$_pq_dest_10/bin/solstone" "$BASE/pq-2.0.10-solstone.orig"
cat >"$_pq_dest_10/bin/solstone" <<'BEOF'
#!/bin/sh
if [ "${1:-}" = update ] && [ "${2:-}" = --verify-target ] && [ "$#" -eq 2 ]; then
	printf 'usage: solstone update --verify-target --trust FILE --offer FILE\n' >&2
	exit 2
fi
exit 0
BEOF
chmod 755 "$_pq_dest_10/bin/solstone"
expect_refuse pq-verification-failed pq-self-detect-offline-archive-refused \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"

# Origin downgrade from https://updates.solstone.app to http://127.0.0.1 refused.
cp "$PQ_PREFIX/install-receipt" "$BASE/pq-receipt.orig"
sed 's|^origin=.*|origin=https://updates.solstone.app|' "$BASE/pq-receipt.orig" >"$PQ_PREFIX/install-receipt"
expect_refuse origin-refused pq-origin-switch-refused \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--origin http://127.0.0.1:9 \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"
cp "$BASE/pq-receipt.orig" "$PQ_PREFIX/install-receipt"

# Verifier rejecting an unoffered target aborts before mutating current.
cp "$_pq_dest_10/bin/solstone" "$BASE/pq-2.0.10-solstone.bridge"
cat >"$_pq_dest_10/bin/solstone" <<'EOF'
#!/bin/sh
if [ "${1:-}" = update ] && [ "${2:-}" = --verify-trust ]; then
	exit 0
fi
printf 'refused: target-missing: unoffered\n' >&2
exit 1
EOF
chmod 755 "$_pq_dest_10/bin/solstone"
printf 't\n' >"$BASE/pq.trust"
printf 'o\n' >"$BASE/pq.offer"
expect_refuse_exit2 pq-verification-failed pq-unoffered-archive-refused \
	env HOME="$PQ_HOME" "$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--pq-verifier "$_pq_dest_10/bin/solstone" --pq-trust "$BASE/pq.trust" --pq-offer "$BASE/pq.offer" \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"
cp "$BASE/pq-2.0.10-solstone.bridge" "$_pq_dest_10/bin/solstone"
chmod 755 "$_pq_dest_10/bin/solstone"

# Spoofed SOLSTONE_UNAME_M refused in PQ mode.
_other_arch=aarch64
[ "$HOST_ARCH" = x86_64 ] || _other_arch=x86_64
expect_refuse_exit2 pq-invalid-args pq-spoofed-arch-refused \
	env HOME="$PQ_HOME" SOLSTONE_UNAME_M="$_other_arch" "$TEST_BOOTSTRAP" --prefix "$BASE/pq-spoof-prefix" \
	--pq-verifier "$_pq_dest_10/bin/solstone" --pq-trust "$BASE/pq.trust" --pq-offer "$BASE/pq.offer" \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig"

# Existing DEST with 1 modified byte is unconditionally reverified and refused under PQ mode.
_pq_dest="$PQ_PREFIX/$(readlink "$PQ_PREFIX/current")"
printf '# tampered\n' >>"$_pq_dest/bin/solstone"
expect_refuse candidate-invalid pq-tampered-dest-refused \
	env HOME="$PQ_HOME" "$INSTALL" --prefix "$PQ_PREFIX" \
	--archive "$BASE/pq-2.0.10.tar.gz" --sha256 "$BASE/pq-2.0.10.sha256" \
	--release "$BASE/pq-2.0.10.release"

# Without minisign on PATH in PQ mode, bootstrap delegates native signature
# verification to "$PQ_VERIFIER" update --verify-minisig (never solstone.app/install-tools).
PQ_NOMS_BIN=$BASE/pq-no-minisign-bin
mkdir -p "$PQ_NOMS_BIN"
for _tool in sh awk basename cat chmod cp cut date dd diff dirname env false find grep gzip head id kill ln ls mkdir mktemp mv od printf ps readlink realpath rm rmdir sed sha256sum sleep sort stat tail tar tee test touch tr true uname wc; do
	_found=$(command -v "$_tool" 2>/dev/null || true)
	[ -n "$_found" ] && ln -sf "$_found" "$PQ_NOMS_BIN/$_tool"
done
_real_minisign=$(command -v minisign)
PQ_BUILTIN_LOG=$BASE/pq-builtin-minisig.log
_pq_builtin_dest="$PQ_PREFIX/$(readlink "$PQ_PREFIX/current")"
cat >"$_pq_builtin_dest/bin/solstone" <<EOF
#!/bin/sh
set -eu
[ "\${1:-}" = update ] || exit 2
case "\${2:-}" in
--verify-trust|--verify-target|--commit-offer) exit 0 ;;
--verify-minisig)
	shift 2
	pk= f= s= prev=
	for a do
		case \$prev in
		--pubkey) pk=\$a ;;
		--file) f=\$a ;;
		--sig) s=\$a ;;
		esac
		prev=\$a
	done
	printf 'minisig:%s\n' "\$f" >>"$PQ_BUILTIN_LOG"
	exec "$_real_minisign" -V -P "\$pk" -m "\$f" -x "\$s"
	;;
*) exit 2 ;;
esac
EOF
chmod 755 "$_pq_builtin_dest/bin/solstone"
if env -i HOME="$PQ_HOME" PATH="$PQ_NOMS_BIN" \
	SOLSTONE_UNAME_S=Linux \
	SOLSTONE_LIBC_VERSION="$SOLSTONE_LIBC_VERSION" \
	SOLSTONE_LIBSTDCXX_GLIBCXX="$SOLSTONE_LIBSTDCXX_GLIBCXX" \
	SOLSTONE_LIBGOMP="$SOLSTONE_LIBGOMP" \
	SOLSTONE_LIBGCC_S="$SOLSTONE_LIBGCC_S" \
	SOLSTONE_LIBZ="$SOLSTONE_LIBZ" \
	"$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--pq-verifier "$_pq_builtin_dest/bin/solstone" --pq-trust "$BASE/pq.trust" --pq-offer "$BASE/pq.offer" \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.manifest.json.minisig" \
	>"$BASE/pq-builtin.out" 2>&1 \
	&& grep -Fq 'minisig:' "$PQ_BUILTIN_LOG" \
	&& grep -Fqx 'pq_verification=verified' "$PQ_PREFIX/install-receipt"; then
	pass "PQ mode without minisign on PATH delegates to --verify-minisig and records pq_verification=verified"
else
	fail "PQ mode without minisign on PATH failed: $(cat "$BASE/pq-builtin.out")"
fi
_pq_builtin_dest11="$PQ_PREFIX/$(readlink "$PQ_PREFIX/current")"
cp "$_pq_builtin_dest/bin/solstone" "$_pq_builtin_dest11/bin/solstone"
chmod 755 "$_pq_builtin_dest11/bin/solstone"
printf 'bad\n' >"$BASE/pq-2.0.11.bad.minisig"
expect_refuse_exit2 signature-invalid pq-builtin-minisig-rejects-bad-sig \
	env -i HOME="$PQ_HOME" PATH="$PQ_NOMS_BIN" \
	SOLSTONE_UNAME_S=Linux \
	SOLSTONE_LIBC_VERSION="$SOLSTONE_LIBC_VERSION" \
	SOLSTONE_LIBSTDCXX_GLIBCXX="$SOLSTONE_LIBSTDCXX_GLIBCXX" \
	SOLSTONE_LIBGOMP="$SOLSTONE_LIBGOMP" \
	SOLSTONE_LIBGCC_S="$SOLSTONE_LIBGCC_S" \
	SOLSTONE_LIBZ="$SOLSTONE_LIBZ" \
	"$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" \
	--pq-verifier "$_pq_builtin_dest11/bin/solstone" --pq-trust "$BASE/pq.trust" --pq-offer "$BASE/pq.offer" \
	--archive "$BASE/pq-2.0.11.tar.gz" --sha256 "$BASE/pq-2.0.11.sha256" \
	--release "$BASE/pq-2.0.11.release" \
	--manifest "$BASE/pq-2.0.11.manifest.json" --minisig "$BASE/pq-2.0.11.bad.minisig"

# F12: Self-detected bootstrap commits trust.cbor via --verify-trust BEFORE fetching
# offer.cose, including on first use with no existing XDG_DATA_HOME/solstone dir.
PQ_TF_XDG=$BASE/pq-trust-first-xdg
PQ_TF_BIN=$BASE/pq-trust-first-bin
PQ_TF_LOG=$BASE/pq-trust-first.log
mkdir -p "$PQ_TF_BIN"
_pq_dest_11="$PQ_PREFIX/$(readlink "$PQ_PREFIX/current")"
cat >"$_pq_dest_11/bin/solstone" <<EOF
#!/bin/sh
set -eu
[ "\${1:-}" = update ] || exit 2
case "\${2:-}" in
--verify-target)
	printf 'usage: solstone update --verify-target --trust FILE --offer FILE\\n' >&2
	exit 2
	;;
--verify-trust)
	shift 2
	tf= sd= prev=
	for a do
		case \$prev in
		--trust) tf=\$a ;;
		--state-dir) sd=\$a ;;
		esac
		prev=\$a
	done
	gen=\$(cat "\$tf")
	printf 'verify-trust:gen=%s:sd=%s\\n' "\$gen" "\$sd" >>"$PQ_TF_LOG"
	st="\$sd/update-auth/state.json"
	old=0
	[ -f "\$st" ] && old=\$(cat "\$st")
	if [ "\$gen" -lt "\$old" ]; then
		printf 'refused: policy-rollback: %s < %s\\n' "\$gen" "\$old" >&2
		exit 1
	fi
	mkdir -p "\$sd/update-auth"
	printf '%s\\n' "\$gen" >"\$st"
	exit 0
	;;
*) exit 2 ;;
esac
EOF
chmod 755 "$_pq_dest_11/bin/solstone"
cat >"$PQ_TF_BIN/curl" <<EOF
#!/bin/sh
headers= dest= url=
while [ "\$#" -gt 0 ]; do
	case \$1 in
	-D) headers=\$2; shift 2 ;;
	-o) dest=\$2; shift 2 ;;
	-w) shift 2 ;;
	-sS|--http1.1) shift ;;
	http://*|https://*) url=\$1; shift ;;
	*) shift ;;
	esac
done
printf 'curl:%s\\n' "\$url" >>"$PQ_TF_LOG"
case \$url in
*/trust.cbor)
	printf 'HTTP/1.1 200 OK\\r\\n' >"\$headers"
	printf '%s\\n' "\${SOLSTONE_TEST_TRUST_GEN:-2}" >"\$dest"
	printf '200'
	;;
*/offer.cose)
	printf 'HTTP/1.1 404 Not Found\\r\\n' >"\$headers"
	: >"\$dest"
	printf '404'
	;;
*)
	printf 'HTTP/1.1 500 Err\\r\\n' >"\$headers"
	: >"\$dest"
	printf '500'
	;;
esac
EOF
chmod 755 "$PQ_TF_BIN/curl"
expect_refuse pq-verification-failed pq-self-detect-commits-trust-before-missing-offer \
	env PATH="$PQ_TF_BIN:$PATH" HOME="$PQ_HOME" XDG_DATA_HOME="$PQ_TF_XDG" SOLSTONE_TEST_TRUST_GEN=2 \
	"$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" --upgrade --origin http://127.0.0.1:19999
if [ -f "$PQ_TF_XDG/solstone/update-auth/state.json" ] \
	&& [ "$(cat "$PQ_TF_XDG/solstone/update-auth/state.json")" = "2" ] \
	&& [ ! -e "$PQ_TF_XDG/solstone/update-auth/update-auth/state.json" ] \
	&& awk '/verify-trust:gen=2:/{vt=NR} /offer\.cose/{of=NR} END{exit !(vt>0 && of>0 && vt<of)}' "$PQ_TF_LOG"; then
	pass "self-detected bootstrap persists gen-2 trust before 404 offer.cose on first use"
else
	fail "self-detected bootstrap trust-first ordering failed: $(cat "$PQ_TF_LOG" 2>/dev/null || true)"
fi
: >"$PQ_TF_LOG"
expect_refuse pq-verification-failed pq-self-detect-refuses-gen1-after-gen2-committed \
	env PATH="$PQ_TF_BIN:$PATH" HOME="$PQ_HOME" XDG_DATA_HOME="$PQ_TF_XDG" SOLSTONE_TEST_TRUST_GEN=1 \
	"$TEST_BOOTSTRAP" --prefix "$PQ_PREFIX" --upgrade --origin http://127.0.0.1:19999
if ! grep -Fq 'offer.cose' "$PQ_TF_LOG"; then
	pass "replayed gen-1 trust refused before fetching offer.cose"
else
	fail "replayed gen-1 trust still fetched offer.cose: $(cat "$PQ_TF_LOG")"
fi

# ---------------------------------------------------------------------------
# Offline archive PQ hardening (G1-G4, G6, G8) & Option C pre-activation floor
# ---------------------------------------------------------------------------
PQH_ROOT=$BASE/pqh
mkdir -p "$PQH_ROOT"

make_signed_archive_set() {
	_msa_tag=$1
	_msa_ver=$2
	_msa_setup=${3:-"exit 0"}
	_msa_d="$PQH_ROOT/$_msa_tag"
	mkdir -p "$_msa_d"
	make_tree_tar "$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.tar.gz" "$_msa_d/stage" "$_msa_setup" "$_msa_ver"
	sha_sidecar "$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.tar.gz" "$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.sha256"
	make_release "$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.release" "$_msa_ver" "$TARGET"
	make_manifest "$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.manifest.json" \
		"$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.tar.gz" \
		"$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.sha256" \
		"$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.release"
	minisign -S -s "$TEST_SECRET" -m "$_msa_d/solstone-journal-${_msa_ver}-${TARGET}.manifest.json" >/dev/null
}

write_pqh_mock_core() {
	_wmc_path=$1
	_wmc_log=$2
	_wmc_tag=${3:-core}
	cat >"$_wmc_path" <<EOF
#!/bin/sh
set -eu
if [ "\${1:-}" = "--version" ]; then
	_d=\$(CDPATH= cd -- "\$(dirname "\$0")/.." && pwd)
	printf 'solstone %s\n' "\$(awk -F= '\$1=="version"{print \$2}' "\$_d/.release")"
	exit 0
fi
if [ "\${1:-}" = journal ] && [ "\${2:-}" = "--version" ]; then
	_d=\$(CDPATH= cd -- "\$(dirname "\$0")/.." && pwd)
	printf 'journal (solstone) %s\n' "\$(awk -F= '\$1=="version"{print \$2}' "\$_d/.release")"
	exit 0
fi
if [ "\${1:-}" = journal ]; then
	exit 0
fi
[ "\${1:-}" = update ] || exit 2
_sub=\${2:-}
shift 2
printf 'tag=%s sub=%s lc=%s lang=%s sup=%s args=%s\n' \
	"$_wmc_tag" "\$_sub" "\${LC_ALL:-}" "\${LANG:-}" "\${SOL_SUPERVISOR_SPAWNED:-}" "\$*" >>"$_wmc_log"
case "\$_sub" in
--verify-trust)
	tf= sd= prev=
	for a do
		case \$prev in
		--trust) tf=\$a ;;
		--state-dir) sd=\$a ;;
		esac
		prev=\$a
	done
	[ -n "\$sd" ] && [ -f "\$tf" ] && [ ! -L "\$tf" ] || { printf 'refused: policy-invalid: bad trust\n' >&2; exit 1; }
	gen=\$(cat "\$tf")
	case \$gen in ''|*[!0-9]*) printf 'refused: policy-invalid: malformed trust\n' >&2; exit 1 ;; esac
	st="\$sd/update-auth/state.json"
	old=0
	[ -f "\$st" ] && old=\$(cat "\$st")
	if [ "\$gen" -lt "\$old" ]; then
		printf 'refused: policy-rollback: %s < %s\n' "\$gen" "\$old" >&2
		exit 1
	fi
	if [ -n "\${PQH_TOCTOU_HOOK:-}" ] && [ -x "\${PQH_TOCTOU_HOOK}" ]; then
		"\${PQH_TOCTOU_HOOK}" trust "\$tf"
	fi
	mkdir -p "\$sd/update-auth"
	printf '%s\n' "\$gen" >"\$st"
	exit 0
	;;
--verify-target)
	if [ "\$#" -eq 0 ]; then
		printf 'usage: solstone update --verify-target --trust FILE --offer FILE\n' >&2
		exit 2
	fi
	tf= of= pa= fi= sd= prev=
	for a do
		case \$prev in
		--trust) tf=\$a ;;
		--offer) of=\$a ;;
		--path) pa=\$a ;;
		--file) fi=\$a ;;
		--state-dir) sd=\$a ;;
		esac
		prev=\$a
	done
	[ -n "\$sd" ] || { printf 'refused: pq-missing: no state-dir\n' >&2; exit 1; }
	[ -f "\$of" ] && [ ! -L "\$of" ] && [ -f "\$fi" ] && [ ! -L "\$fi" ] || { printf 'refused: target-missing\n' >&2; exit 1; }
	if [ -n "\${PQH_TOCTOU_HOOK:-}" ] && [ -x "\${PQH_TOCTOU_HOOK}" ]; then
		"\${PQH_TOCTOU_HOOK}" target "\$tf" "\$of" "\$fi"
	fi
	_of_txt=\$(cat "\$of")
	case \$_of_txt in
	BAD*|REVOKED*) printf 'refused: signer-revoked: bad offer\n' >&2; exit 1 ;;
	esac
	exit 0
	;;
--commit-offer)
	if [ "\${PQH_COMMIT_MODE:-ok}" = "legacy64" ]; then
		printf 'unrecognized flag: --commit-offer\n' >&2
		exit 64
	fi
	if [ "\${PQH_COMMIT_MODE:-ok}" = "bad64" ]; then
		printf 'unexpected error 64\n' >&2
		exit 64
	fi
	if [ "\${PQH_COMMIT_MODE:-ok}" = "fail1" ]; then
		printf 'refused: offer-rollback: injected refusal\n' >&2
		exit 1
	fi
	of= sd= svr=0 asha= fi= pa= prev=
	for a do
		if [ "\$a" = "--same-version-replace" ]; then
			svr=1
			prev=""
			continue
		fi
		case \$prev in
		--offer) of=\$a ;;
		--state-dir) sd=\$a ;;
		--active-archive-sha256) asha=\$a ;;
		--file) fi=\$a ;;
		--path) pa=\$a ;;
		esac
		prev=\$a
	done
	[ -n "\$sd" ] && [ -f "\$of" ] && [ -f "\$fi" ] || { printf 'refused: pq-missing\n' >&2; exit 1; }
	seq=\$(awk -F= '\$1=="seq"{print \$2; exit}' "\$of" 2>/dev/null || true)
	[ -n "\$seq" ] || seq=1
	csha=\$(sha256sum "\$fi" | awk '{print \$1}')
	ff="\$sd/update-auth/offline-offer-floor.json"
	if [ -f "\$ff" ]; then
		oseq=\$(awk -F= '\$1=="seq"{print \$2; exit}' "\$ff")
		ocsha=\$(awk -F= '\$1=="target"{print \$2; exit}' "\$ff")
		oprior=\$(awk -F= '\$1=="prior"{print \$2; exit}' "\$ff")
		if [ "\$seq" -lt "\$oseq" ]; then
			printf 'refused: offer-rollback: %s < %s\n' "\$seq" "\$oseq" >&2
			exit 1
		fi
		if [ "\$seq" -eq "\$oseq" ] && [ "\$csha" != "\$ocsha" ]; then
			printf 'refused: offer-conflict\n' >&2
			exit 1
		fi
		if [ "\$svr" -eq 1 ]; then
			if [ "\$seq" -eq "\$oseq" ] && [ "\$asha" != "\$oprior" ]; then
				printf 'refused: offer-order-unknown: retry mismatch\n' >&2
				exit 1
			fi
			if [ "\$seq" -gt "\$oseq" ] && [ "\$asha" != "\$ocsha" ] && [ "\$asha" != "\$oprior" ]; then
				printf 'refused: offer-order-unknown: unanchored active\n' >&2
				exit 1
			fi
		fi
	elif [ "\$svr" -eq 1 ]; then
		printf 'refused: offer-order-unknown: no prior floor\n' >&2
		exit 1
	fi
	mkdir -p "\$sd/update-auth/offline-offers"
	_osha=\$(sha256sum "\$of" | awk '{print \$1}')
	cp -- "\$of" "\$sd/update-auth/offline-offers/\${_osha}.cose"
	printf 'seq=%s\ntarget=%s\nprior=%s\npath=%s\n' "\$seq" "\$csha" "\$asha" "\$pa" >"\$ff"
	if [ -n "\${PQH_KILL_AFTER_COMMIT:-}" ]; then
		printf 'injected-interrupt\n' >&2
		exit 99
	fi
	exit 0
	;;
--verify-minisig)
	exit 0
	;;
*) exit 2 ;;
esac
EOF
	chmod 755 "$_wmc_path"
}

make_signed_archive_set a102 2.0.102 "exit 0"
make_signed_archive_set a103a 2.0.103 "# respin-a
exit 0"
make_signed_archive_set a103b 2.0.103 "# respin-b
exit 0"
make_signed_archive_set a103c 2.0.103 "# respin-c
exit 0"
make_signed_archive_set a103d 2.0.103 "# respin-d
exit 0"
make_signed_archive_set a104 2.0.104 "exit 0"
make_pqh_embedded_archive() {
	_mea_dir=$PQH_ROOT/$1
	_mea_ver=$2
	_mea_tag=$3
	_mea_log=$4
	mkdir -p "$_mea_dir/stage/bin"
	write_pqh_mock_core "$_mea_dir/stage/bin/solstone-core-sol" "$_mea_log" "$_mea_tag"
	cat >"$_mea_dir/stage/bin/solstone" <<MEWEOF
#!/bin/sh
if [ "\${1:-}" = "--version" ]; then printf 'solstone %s\n' "$_mea_ver"; exit 0; fi
if [ "\${1:-}" = journal ] && [ "\${2:-}" = "--version" ]; then printf 'journal (solstone) %s\n' "$_mea_ver"; exit 0; fi
_d=\$(CDPATH= cd -P -- "\$(dirname -- "\$0")" && pwd)
exec "\$_d/solstone-core-sol" "\$@"
MEWEOF
	chmod 755 "$_mea_dir/stage/bin/solstone"
	tar -C "$_mea_dir/stage" -czf "$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.tar.gz" bin
	sha_sidecar "$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.tar.gz" "$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.sha256"
	make_release "$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.release" "$_mea_ver" "$TARGET"
	make_manifest "$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.manifest.json" \
		"$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.tar.gz" \
		"$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.sha256" \
		"$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.release"
	minisign -S -s "$TEST_SECRET" -m "$_mea_dir/solstone-journal-${_mea_ver}-${TARGET}.manifest.json" >/dev/null
}
make_pqh_embedded_archive a103c-emb 2.0.103 v103c "$PQH_ROOT/log1.txt"
make_pqh_embedded_archive a104-emb 2.0.104 on104 "$PQH_ROOT/leg.log"

A102_DIR=$PQH_ROOT/a102
A103A_DIR=$PQH_ROOT/a103a
A103B_DIR=$PQH_ROOT/a103b
A103C_DIR=$PQH_ROOT/a103c-emb
A103D_DIR=$PQH_ROOT/a103d
A104_DIR=$PQH_ROOT/a104
A104_EMB_DIR=$PQH_ROOT/a104-emb

printf '1\n' >"$PQH_ROOT/trust-g1.cbor"
printf '2\n' >"$PQH_ROOT/trust-g2.cbor"
printf '3\n' >"$PQH_ROOT/trust-g3.cbor"
printf 'not-a-number\n' >"$PQH_ROOT/trust-bad.cbor"
printf 'seq=10\n' >"$PQH_ROOT/offer-10.cose"
printf 'seq=11\n' >"$PQH_ROOT/offer-11.cose"
printf 'seq=12\n' >"$PQH_ROOT/offer-12.cose"
printf 'seq=13\n' >"$PQH_ROOT/offer-13.cose"
printf 'REVOKED\n' >"$PQH_ROOT/offer-revoked.cose"

# G1 + Row 2 / Row 3: fresh prefix with & without state.json
PQH_H1=$PQH_ROOT/h1
PQH_X1=$PQH_ROOT/x1
PQH_P1=$PQH_ROOT/p1
PQH_LOG1=$PQH_ROOT/log1.txt
mkdir -p "$PQH_H1" "$PQH_X1/solstone/update-auth"
printf '2\n' >"$PQH_X1/solstone/update-auth/state.json"
_st_before=$(sha256sum "$PQH_X1/solstone/update-auth/state.json")
# Row 3: ROUTE=fresh with explicit --pq-* beside state.json refused (exit 2), state untouched
expect_refuse_exit2 pq-verifier-missing pqh-g1-fresh-with-explicit-pq-refused \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier /bin/true --pq-trust "$PQH_ROOT/trust-g3.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig"
# Row 2: ROUTE=fresh without --pq-* beside existing state.json keeps native Minisign boundary & state untouched
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
if [ "$(sha256sum "$PQH_X1/solstone/update-auth/state.json")" = "$_st_before" ] \
	&& grep -Fqx 'origin=local' "$PQH_P1/install-receipt"; then
	pass "Row 2 fresh archive install preserves existing state.json and origin=local"
else
	fail "Row 2 fresh archive install unexpectedly touched state.json or origin"
fi

# Install wrapper + solstone-core-sol into active version dir and keep an older retained version dir
_d102="$PQH_P1/$(readlink "$PQH_P1/current")"
write_pqh_mock_core "$_d102/bin/solstone-core-sol" "$PQH_LOG1" v102
cat >"$_d102/bin/solstone" <<'WEOF'
#!/bin/sh
_d=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd)
[ -z "${PQH_WRAP_SENTINEL:-}" ] || printf 'ran\n' >"$PQH_WRAP_SENTINEL"
exec "$_d/solstone-core-sol" "$@"
WEOF
chmod 755 "$_d102/bin/solstone"
mkdir -p "$PQH_P1/versions/2.0.101-111111111111/bin"
cp "$_d102/bin/solstone-core-sol" "$PQH_P1/versions/2.0.101-111111111111/bin/solstone-core-sol"
cp "$_d102/bin/solstone-core-sol" "$PQH_ROOT/external-copy"
ln -s "$_d102/bin/solstone-core-sol" "$PQH_ROOT/raw-leaf-link"

for _bad_v in /bin/true "$PQH_ROOT/external-copy" "$PQH_P1/versions/2.0.101-111111111111/bin/solstone-core-sol" "$PQH_ROOT/raw-leaf-link"; do
	expect_refuse_exit2 pq-verifier-missing "pqh-g1-reject-${_bad_v##*/}" \
		env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
		--pq-verifier "$_bad_v" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
		--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
		--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
		--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
		--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
		--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
done

# Wrapper sibling checks: symlinked, non-executable, and missing sibling -> sentinel NEVER created
_wsent=$PQH_ROOT/wrap-sentinel
mv "$_d102/bin/solstone-core-sol" "$PQH_ROOT/core-saved"
ln -s "$PQH_ROOT/core-saved" "$_d102/bin/solstone-core-sol"
expect_refuse_exit2 pq-verifier-missing pqh-g1-wrapper-symlink-sibling \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" PQH_WRAP_SENTINEL="$_wsent" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
rm -f "$_d102/bin/solstone-core-sol"
expect_refuse_exit2 pq-verifier-missing pqh-g1-wrapper-missing-sibling \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" PQH_WRAP_SENTINEL="$_wsent" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
cp "$PQH_ROOT/core-saved" "$_d102/bin/solstone-core-sol"
chmod 644 "$_d102/bin/solstone-core-sol"
expect_refuse_exit2 pq-verifier-missing pqh-g1-wrapper-nonexec-sibling \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" PQH_WRAP_SENTINEL="$_wsent" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
chmod 755 "$_d102/bin/solstone-core-sol"
# Dangling symlink bin/solstone must NOT fall back to bin/solstone-core-sol in implicit detection
mv "$_d102/bin/solstone" "$PQH_ROOT/wrap-saved"
ln -s "$PQH_ROOT/does-not-exist" "$_d102/bin/solstone"
expect_refuse_exit2 pq-verifier-missing pqh-g1-dangling-solstone-no-fallback \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
rm -f "$_d102/bin/solstone"
mv "$PQH_ROOT/wrap-saved" "$_d102/bin/solstone"
if [ ! -e "$_wsent" ] && [ ! -e "$PQH_LOG1" ]; then
	pass "G1 wrapper & dangling symlink refusals execute zero verifiers"
else
	fail "G1 refusal unexpectedly invoked verifier"
fi

# G1 skipped tree under hard PQ refuses pq-verifier-missing without running unverified launcher
cp "$PQH_P1/install-receipt" "$PQH_ROOT/p1.receipt.orig"
sed 's/^signature_verification=verified$/signature_verification=skipped/' "$PQH_ROOT/p1.receipt.orig" >"$PQH_P1/install-receipt"
expect_refuse_exit2 pq-verifier-missing pqh-g1-skipped-hard-pq-refused \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X1" PQH_WRAP_SENTINEL="$_wsent" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
[ ! -e "$_wsent" ] && pass "G1 skipped tree never executes launcher under hard PQ" || fail "G1 skipped tree ran launcher"
mv "$PQH_ROOT/p1.receipt.orig" "$PQH_P1/install-receipt"

# G2 + G3: owner state binding, diverging state-dir before mkdir, dangling/dotfile symlinks, trust-before-offer
PQH_X2=$PQH_ROOT/x2
PQH_ALT=$PQH_ROOT/alt-state
mkdir -p "$PQH_ALT"
ln -s "$PQH_ALT" "$PQH_ROOT/alt-link"
ln -s "$PQH_P1" "$PQH_ROOT/pfx-link"
expect_refuse_exit2 pq-verification-failed pqh-g2-diverging-state-dir \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X2" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/MISSING.cose" \
	--pq-state-dir "$PQH_ALT" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
[ ! -e "$PQH_X2/solstone" ] && pass "G2 diverging --pq-state-dir does not create owner data dir" || fail "G2 created owner data dir on diverging --pq-state-dir"
expect_refuse_exit2 pq-verification-failed pqh-g2-trailing-slash-symlink-state-dir \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X2" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--pq-state-dir "$PQH_ROOT/alt-link/" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
expect_refuse_exit2 route-unknown pqh-g2-trailing-slash-symlink-prefix \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_X2" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_ROOT/pfx-link/" --role cli --no-path \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"

# G2 dangling symlink at owner_auth_data_dir() triggers hard PQ and fails closed
PQH_XDANG=$PQH_ROOT/xdang
mkdir -p "$PQH_XDANG"
ln -s "$PQH_ROOT/no-such-dir" "$PQH_XDANG/solstone"
expect_refuse_exit2 pq-verification-failed pqh-g2-dangling-owner-data-dir \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_XDANG" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"

# G3 trust committed before missing, symlinked, oversized (>131072 B), and revoked offer
ln -s "$PQH_ROOT/offer-10.cose" "$PQH_ROOT/offer-link.cose"
dd if=/dev/zero of="$PQH_ROOT/offer-big.cose" bs=1024 count=130 2>/dev/null
dd if=/dev/zero of="$PQH_ROOT/trust-big.cbor" bs=1024 count=1030 2>/dev/null
for _bad_of in "$PQH_ROOT/MISSING.cose" "$PQH_ROOT/offer-link.cose" "$PQH_ROOT/offer-big.cose" "$PQH_ROOT/offer-revoked.cose"; do
	_xt="$PQH_ROOT/xg3-$(printf '%s' "$_bad_of" | tr '/.' '__')"
	expect_refuse_exit2 pq-verification-failed "pqh-g3-commit-before-${_bad_of##*/}" \
		env HOME="$PQH_H1" XDG_DATA_HOME="$_xt" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
		--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$_bad_of" \
		--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
		--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
		--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
		--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
		--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
	if [ -f "$_xt/solstone/update-auth/state.json" ] && [ "$(cat "$_xt/solstone/update-auth/state.json")" = "2" ]; then
		pass "G3 persisted gen-2 trust before ${_bad_of##*/} refusal"
	else
		fail "G3 failed to persist gen-2 trust before ${_bad_of##*/}"
	fi
done
# Gen-1 replay refused with --pq-state-dir omitted, and bad trust keeps state.json untouched
_xg3_keep="$PQH_ROOT/xg3-$(printf '%s' "$PQH_ROOT/MISSING.cose" | tr '/.' '__')"
expect_refuse_exit2 policy-rollback pqh-g3-gen1-replay-refused-omitted-state-dir \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g1.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
expect_refuse_exit2 pq-verification-failed pqh-g3-bad-trust-keeps-state \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-bad.cbor" --pq-offer "$PQH_ROOT/MISSING.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
[ "$(cat "$_xg3_keep/solstone/update-auth/state.json")" = "2" ] && pass "G3 malformed trust leaves state.json untouched" || fail "G3 malformed trust altered state.json"

# G2 dotfile symlinks inside cache/, staging/, staged/, offline-offers/ and symlinked offline-offer-floor.json
for _sub in cache staging staged offline-offers; do
	mkdir -p "$_xg3_keep/solstone/update-auth/$_sub"
	ln -s "$PQH_ROOT/trust-g2.cbor" "$_xg3_keep/solstone/update-auth/$_sub/.evil"
	expect_refuse_exit2 pq-verification-failed "pqh-g2-dotfile-symlink-$_sub" \
		env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
		--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
		--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
		--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
		--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
		--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
		--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
	rm -f "$_xg3_keep/solstone/update-auth/$_sub/.evil"
done
_xoff_sym=$PQH_ROOT/xoff-sym
mkdir -p "$_xoff_sym/solstone/update-auth"
ln -s "$PQH_ROOT/offer-10.cose" "$_xoff_sym/solstone/update-auth/offline-offer-floor.json"
expect_refuse_exit2 pq-verification-failed pqh-optionc-symlink-offline-floor-hard-trigger \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xoff_sym" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"

# G4 arg hardening: empty values, --pq-state-dir "" alone, leading '-', CR/LF, oversized trust, symlink sidecars
expect_refuse_exit2 pq-invalid-args pqh-g4-empty-state-dir-alone \
	env HOME="$PQH_H1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --pq-state-dir ""
expect_refuse_exit2 pq-invalid-args pqh-g4-empty-verifier \
	env HOME="$PQH_H1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --pq-verifier ""
expect_refuse_exit2 pq-invalid-args pqh-g4-leading-dash \
	env HOME="$PQH_H1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --pq-trust "-bad"
_nl_val=$(printf 'a\nb')
_cr_val=$(printf 'a\rb')
expect_refuse_exit2 pq-invalid-args pqh-g4-newline-arg \
	env HOME="$PQH_H1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --pq-offer "$_nl_val"
expect_refuse_exit2 pq-invalid-args pqh-g4-cr-arg \
	env HOME="$PQH_H1" "$TEST_BOOTSTRAP" --prefix "$PQH_P1" --pq-offer "$_cr_val"
expect_refuse_exit2 pq-verification-failed pqh-g4-oversized-trust \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-big.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
ln -s "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" "$PQH_ROOT/sha-link"
expect_refuse_exit2 digest-mismatch pqh-g4-symlink-sha-sidecar-exit2 \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$PQH_ROOT/sha-link" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
expect_refuse_exit2 release-invalid pqh-g4-missing-release-sidecar-exit2 \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$PQH_ROOT/missing.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"

# G4 in-hook TOCTOU + G8 origin=https://updates.solstone.app continuity + omitted --pq-state-dir
PQH_TOC=$PQH_ROOT/toctou-in
mkdir -p "$PQH_TOC"
cp "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" "$PQH_TOC/"
cp "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" "$PQH_TOC/"
cp "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" "$PQH_TOC/"
cp "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" "$PQH_TOC/"
cp "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig" "$PQH_TOC/"
cp "$PQH_ROOT/trust-g2.cbor" "$PQH_TOC/trust.cbor"
cp "$PQH_ROOT/offer-10.cose" "$PQH_TOC/offer.cose"
_pre_tar_sha=$(sha256sum "$PQH_TOC/solstone-journal-2.0.103-${TARGET}.tar.gz" | awk '{print $1}')
PQH_TOC_AUDIT=$PQH_ROOT/toctou-audit.txt
cat >"$PQH_ROOT/toctou-hook.sh" <<EOF
#!/bin/sh
set -eu
_kind=\$1; shift
for _p in "\$@"; do
	_m=\$(stat -c '%a' "\$_p")
	_dm=\$(stat -c '%a' "\$(dirname "\$_p")")
	printf '%s:%s:mode=%s:dir=%s\n' "\$_kind" "\$_p" "\$_m" "\$_dm" >>"$PQH_TOC_AUDIT"
	case \$_p in
	"$PQH_TOC"/*) printf 'caller path leaked!\n' >&2; exit 1 ;;
	esac
done
if [ "\$_kind" = "target" ]; then
	for _f in "$PQH_TOC"/*; do
		printf 'CORRUPTED-AFTER-CAPTURE\n' >"\$_f"
	done
fi
EOF
chmod 755 "$PQH_ROOT/toctou-hook.sh"
sed 's|^origin=local$|origin=https://updates.solstone.app|' "$PQH_P1/install-receipt" >"$PQH_P1/install-receipt.tmp"
mv "$PQH_P1/install-receipt.tmp" "$PQH_P1/install-receipt"
: >"$PQH_LOG1"
env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" PQH_TOCTOU_HOOK="$PQH_ROOT/toctou-hook.sh" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d102/bin/solstone" --pq-trust "$PQH_TOC/trust.cbor" --pq-offer "$PQH_TOC/offer.cose" \
	--archive "$PQH_TOC/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$PQH_TOC/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$PQH_TOC/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$PQH_TOC/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$PQH_TOC/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig" >/dev/null
_vt_sd_count=$(grep -c "sub=--verify-target.*--state-dir ${_xg3_keep}/solstone" "$PQH_LOG1" || true)
_d103a="$PQH_P1/$(readlink "$PQH_P1/current")"
if [ "$_vt_sd_count" -eq 5 ] \
	&& [ "$(cat "$_d103a/.archive-sha256")" = "$_pre_tar_sha" ] \
	&& grep -Fqx 'origin=https://updates.solstone.app' "$PQH_P1/install-receipt" \
	&& ! grep -Ev ':mode=600:dir=700$' "$PQH_TOC_AUDIT" >/dev/null; then
	pass "G4 in-hook TOCTOU (700/600 private copies), G2 5x --state-dir, and G8 production origin preserved"
else
	fail "TOCTOU/G2/G8 check failed: vt_sd=$_vt_sd_count receipt=$(cat "$PQH_P1/install-receipt")"
fi

# G6 receipt-less bridge (min_bootstrap_revision=5) probes verifier -> lane-unknown without --lane
PQH_RL_P=$PQH_ROOT/rl-pfx
PQH_RL_X=$PQH_ROOT/rl-xdg
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_RL_X" "$TEST_BOOTSTRAP" --prefix "$PQH_RL_P" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
rm -f "$PQH_RL_P/install-receipt"
expect_refuse_exit2 lane-unknown pqh-g6-receiptless-bridge-lane-unknown \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_RL_X" "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_RL_P" --role cli --no-path \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"

# Option C shell tests: role-conflict before commit, pre-activation commit failure keeps prior current,
# interrupted activation before & after mv $PARTIAL $DEST (retry 11 & supersede 12), no-op floor bump,
# legacy 2.0.102 exit-64 under German locale, wrong exit-64/exit-1 twin, dual-exit-64 w/ existing floor & same-version.
write_pqh_mock_core "$_d103a/bin/solstone-core-sol" "$PQH_LOG1" v103a
cat >"$_d103a/bin/solstone" <<'WEOF'
#!/bin/sh
_d=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd)
exec "$_d/solstone-core-sol" "$@"
WEOF
chmod 755 "$_d103a/bin/solstone"
_cur_before=$(readlink "$PQH_P1/current")
_floor_before=$(cat "$_xg3_keep/solstone/update-auth/offline-offer-floor.json")

# (a1) Failing --commit-offer keeps prior current & floor untouched
expect_refuse_exit2 pq-verification-failed pqh-optionc-commit-fail-keeps-current \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" PQH_COMMIT_MODE=fail1 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103a/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
[ "$(readlink "$PQH_P1/current")" = "$_cur_before" ] \
	&& [ "$(cat "$_xg3_keep/solstone/update-auth/offline-offer-floor.json")" = "$_floor_before" ] \
	&& pass "Option C commit refusal leaves current and offline floor unchanged" \
	|| fail "Option C commit refusal mutated current or floor"

# (a2) role-conflict checked BEFORE --commit-offer (floor stays at seq=10)
mkdir -p "$PQH_H1/.config/systemd/user"
printf 'ExecStart=%s/current/bin/solstone\n' "$PQH_P1" >"$PQH_H1/.config/systemd/user/solstone.service"
expect_refuse_exit2 role-conflict pqh-optionc-role-conflict-before-commit \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103a/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
rm -f "$PQH_H1/.config/systemd/user/solstone.service"
grep -Fqx 'seq=10' "$_xg3_keep/solstone/update-auth/offline-offer-floor.json" \
	&& pass "Option C role-conflict refuses before advancing offline floor" \
	|| fail "Option C role-conflict advanced offline floor"

# (b1) Interrupted activation BEFORE mv $PARTIAL $DEST: commit writes seq=11, kill exits before flip;
# exact retry with offer-11 succeeds; replay of offer-10 refused!
expect_refuse_exit2 pq-verification-failed pqh-optionc-interrupt-before-mv \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" PQH_KILL_AFTER_COMMIT=1 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103a/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
[ "$(readlink "$PQH_P1/current")" = "$_cur_before" ] \
	&& grep -Fqx 'seq=11' "$_xg3_keep/solstone/update-auth/offline-offer-floor.json" \
	&& pass "Option C interrupted pre-mv committed seq=11 while keeping prior current" \
	|| fail "Option C interrupted pre-mv state unexpected"

# Simulate retained $DEST with .install-transaction-* (interrupted AFTER mv $PARTIAL $DEST)
_b_sha=$(sha256sum "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" | awk '{print $1}')
_b_dest="$PQH_P1/versions/2.0.103-$(printf '%s' "$_b_sha" | cut -c1-12)"
mkdir -p "$_b_dest"
tar -xzf "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" -C "$_b_dest"
cp "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.release" "$_b_dest/.release"
printf '%s\n' "$_b_sha" >"$_b_dest/.archive-sha256"
printf 'token=00000000000000000000000000000000\nrequested_role=cli\nrequested_no_start=0\n' >"$_b_dest/.install-transaction-00000000000000000000000000000000"
env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103a/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103B_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig" >/dev/null
[ "$(readlink "$PQH_P1/current")" = "versions/2.0.103-$(printf '%s' "$_b_sha" | cut -c1-12)" ] \
	&& pass "Option C exact retry after post-mv interrupted activation succeeded idempotently" \
	|| fail "Option C exact retry failed"

# (b2) 11 -> (interrupted 12) -> supersede with 13 on same version while 103b stays active
_d103b="$PQH_P1/$(readlink "$PQH_P1/current")"
write_pqh_mock_core "$_d103b/bin/solstone-core-sol" "$PQH_LOG1" v103b
expect_refuse_exit2 pq-verification-failed pqh-optionc-interrupt-12 \
	env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" PQH_KILL_AFTER_COMMIT=1 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103b/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-12.cose" \
	--archive "$A103D_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103D_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103D_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103D_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103D_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig"
env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103b/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-13.cose" \
	--archive "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig" >/dev/null
grep -Fqx 'seq=13' "$_xg3_keep/solstone/update-auth/offline-offer-floor.json" \
	&& pass "Option C superseding interrupted 12 with 13 succeeded transitively" \
	|| fail "Option C supersession failed"

# (e) Exact same-digest no-op persists higher-sequence offer (a103c-emb already embeds solstone-core-sol untouched)
_d103c="$PQH_P1/$(readlink "$PQH_P1/current")"
printf 'seq=14\n' >"$PQH_ROOT/offer-14.cose"
env HOME="$PQH_H1" XDG_DATA_HOME="$_xg3_keep" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_P1" --role cli --no-path \
	--pq-verifier "$_d103c/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-14.cose" \
	--archive "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103C_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig" >/dev/null
grep -Fqx 'seq=14' "$_xg3_keep/solstone/update-auth/offline-offer-floor.json" \
	&& pass "Option C same-digest no-op persisted higher offer seq=14" \
	|| fail "Option C same-digest no-op skipped commit-offer"

# (c) Legacy 2.0.102 exit-64 transition under non-English locale + negative twins (bad64, dual-64 w/ floor, dual-64 same-ver)
PQH_LEG_LOG=$PQH_ROOT/leg.log
PQH_LEG_P=$PQH_ROOT/leg-p
PQH_LEG_X=$PQH_ROOT/leg-x
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_LEG_X" "$TEST_BOOTSTRAP" --prefix "$PQH_LEG_P" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
_leg_d="$PQH_LEG_P/$(readlink "$PQH_LEG_P/current")"
write_pqh_mock_core "$_leg_d/bin/solstone-core-sol" "$PQH_LEG_LOG" leg102
# Twin 1: exit 64 with unexpected stderr refuses WITHOUT running candidate
expect_refuse_exit2 pq-verification-failed pqh-optionc-legacy-bad64-refused \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_LEG_X" PQH_COMMIT_MODE=bad64 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_LEG_P" --role cli --no-path \
	--pq-verifier "$_leg_d/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A104_DIR/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	--sha256 "$A104_DIR/solstone-journal-2.0.104-${TARGET}.sha256" \
	--release "$A104_DIR/solstone-journal-2.0.104-${TARGET}.release" \
	--manifest "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	--minisig "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig"
# Positive: German locale pinned to LC_ALL=C LANG=C SOL_SUPERVISOR_SPAWNED=1 delegates to capable 2.0.104 candidate
: >"$PQH_LEG_LOG"
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_LEG_X" LC_ALL=de_DE.UTF-8 LANG=de_DE.UTF-8 PQH_COMMIT_MODE=legacy64 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_LEG_P" --role cli --no-path \
	--pq-verifier "$_leg_d/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A104_DIR/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	--sha256 "$A104_DIR/solstone-journal-2.0.104-${TARGET}.sha256" \
	--release "$A104_DIR/solstone-journal-2.0.104-${TARGET}.release" \
	--manifest "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	--minisig "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig" >/dev/null
if grep -Fq 'sub=--commit-offer lc=C lang=C sup=1' "$PQH_LEG_LOG" \
	&& [ -f "$PQH_LEG_X/solstone/update-auth/offline-offer-floor.json" ]; then
	pass "Option C legacy exit-64 under de_DE.UTF-8 pinned to C locale and persisted via capable candidate"
else
	fail "Option C legacy exit-64 transition failed: $(cat "$PQH_LEG_LOG")"
fi

# Dual-exit-64 twin: build an archive whose bin/solstone also returns exit 64 unrecognized flag
_d64_dir=$PQH_ROOT/d64-cand
mkdir -p "$_d64_dir/stage/bin"
cat >"$_d64_dir/stage/bin/solstone" <<'D64EOF'
#!/bin/sh
if [ "${1:-}" = "--version" ]; then printf 'solstone 2.0.105\n'; exit 0; fi
if [ "${1:-}" = journal ] && [ "${2:-}" = "--version" ]; then printf 'journal (solstone) 2.0.105\n'; exit 0; fi
if [ "${1:-}" = update ] && [ "${2:-}" = --commit-offer ]; then
	printf 'unrecognized flag: --commit-offer\n' >&2
	exit 64
fi
exit 0
D64EOF
chmod 755 "$_d64_dir/stage/bin/solstone"
tar -C "$_d64_dir/stage" -czf "$_d64_dir/solstone-journal-2.0.105-${TARGET}.tar.gz" bin
sha_sidecar "$_d64_dir/solstone-journal-2.0.105-${TARGET}.tar.gz" "$_d64_dir/solstone-journal-2.0.105-${TARGET}.sha256"
make_release "$_d64_dir/solstone-journal-2.0.105-${TARGET}.release" 2.0.105 "$TARGET"
make_manifest "$_d64_dir/solstone-journal-2.0.105-${TARGET}.manifest.json" \
	"$_d64_dir/solstone-journal-2.0.105-${TARGET}.tar.gz" \
	"$_d64_dir/solstone-journal-2.0.105-${TARGET}.sha256" \
	"$_d64_dir/solstone-journal-2.0.105-${TARGET}.release"
minisign -S -s "$TEST_SECRET" -m "$_d64_dir/solstone-journal-2.0.105-${TARGET}.manifest.json" >/dev/null
_leg_d104="$PQH_LEG_P/$(readlink "$PQH_LEG_P/current")"
write_pqh_mock_core "$_leg_d104/bin/solstone-core-sol" "$PQH_LEG_LOG" leg104
# Existing offline-offer-floor.json blocks dual-exit-64 bypass even when VERSION > INSTALLED_VERSION!
expect_refuse_exit2 pq-verification-failed pqh-optionc-dual-exit64-blocked-by-existing-floor \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_LEG_X" PQH_COMMIT_MODE=legacy64 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_LEG_P" --role cli --no-path \
	--pq-verifier "$_leg_d104/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$_d64_dir/solstone-journal-2.0.105-${TARGET}.tar.gz" \
	--sha256 "$_d64_dir/solstone-journal-2.0.105-${TARGET}.sha256" \
	--release "$_d64_dir/solstone-journal-2.0.105-${TARGET}.release" \
	--manifest "$_d64_dir/solstone-journal-2.0.105-${TARGET}.manifest.json" \
	--minisig "$_d64_dir/solstone-journal-2.0.105-${TARGET}.manifest.json.minisig"
# Same-version dual-exit-64 (even with NO offline-offer-floor.json) refuses pre-activation!
_d64s_dir=$PQH_ROOT/d64-same
mkdir -p "$_d64s_dir/stage/bin"
sed 's/2\.0\.105/2.0.104/g' "$_d64_dir/stage/bin/solstone" >"$_d64s_dir/stage/bin/solstone"
chmod 755 "$_d64s_dir/stage/bin/solstone"
tar -C "$_d64s_dir/stage" -czf "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.tar.gz" bin
sha_sidecar "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.tar.gz" "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.sha256"
make_release "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.release" 2.0.104 "$TARGET"
make_manifest "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	"$_d64s_dir/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	"$_d64s_dir/solstone-journal-2.0.104-${TARGET}.sha256" \
	"$_d64s_dir/solstone-journal-2.0.104-${TARGET}.release"
minisign -S -s "$TEST_SECRET" -m "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.manifest.json" >/dev/null
rm -rf "$PQH_LEG_X/solstone/update-auth/offline-offer-floor.json" "$PQH_LEG_X/solstone/update-auth/offline-offers"
expect_refuse_exit2 pq-verification-failed pqh-optionc-dual-exit64-same-version-refused \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_LEG_X" PQH_COMMIT_MODE=legacy64 \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_LEG_P" --role cli --no-path \
	--pq-verifier "$_leg_d104/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	--sha256 "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.sha256" \
	--release "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.release" \
	--manifest "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	--minisig "$_d64s_dir/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig"

# (f) Direct online self-detected & delegated online install.sh persist offline-offer-floor.json
PQH_ON_BIN=$PQH_ROOT/on-bin
PQH_ON_X=$PQH_ROOT/on-xdg
mkdir -p "$PQH_ON_BIN"
cat >"$PQH_ON_BIN/curl" <<EOF
#!/bin/sh
headers= dest= url=
while [ "\$#" -gt 0 ]; do
	case \$1 in
	-D) headers=\$2; shift 2 ;;
	-o) dest=\$2; shift 2 ;;
	-w) shift 2 ;;
	-sS|--http1.1) shift ;;
	http://*|https://*) url=\$1; shift ;;
	*) shift ;;
	esac
done
printf 'HTTP/1.1 200 OK\\r\\n' >"\$headers"
case \$url in
*/trust.cbor) cp "$PQH_ROOT/trust-g2.cbor" "\$dest" ;;
*/offer.cose) cp "$PQH_ROOT/offer-11.cose" "\$dest" ;;
*.tar.gz) cp "$A104_EMB_DIR/solstone-journal-2.0.104-${TARGET}.tar.gz" "\$dest" ;;
*.sha256) cp "$A104_EMB_DIR/solstone-journal-2.0.104-${TARGET}.sha256" "\$dest" ;;
*.release) cp "$A104_EMB_DIR/solstone-journal-2.0.104-${TARGET}.release" "\$dest" ;;
*.manifest.json) cp "$A104_EMB_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json" "\$dest" ;;
*.manifest.json.minisig) cp "$A104_EMB_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig" "\$dest" ;;
*) printf 'HTTP/1.1 404 Not Found\\r\\n' >"\$headers"; : >"\$dest"; printf '404'; exit 0 ;;
esac
printf '200'
EOF
chmod 755 "$PQH_ON_BIN/curl"
PQH_ON_P=$PQH_ROOT/on-p
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_ON_X" "$TEST_BOOTSTRAP" --prefix "$PQH_ON_P" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
_on_d="$PQH_ON_P/$(readlink "$PQH_ON_P/current")"
write_pqh_mock_core "$_on_d/bin/solstone-core-sol" "$PQH_LEG_LOG" on102
cat >"$_on_d/bin/solstone" <<'WEOF'
#!/bin/sh
_d=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd)
exec "$_d/solstone-core-sol" "$@"
WEOF
chmod 755 "$_on_d/bin/solstone"
env PATH="$PQH_ON_BIN:$PATH" HOME="$PQH_H1" XDG_DATA_HOME="$PQH_ON_X" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_ON_P" --version 2.0.104 --lane release --role cli --no-path --origin http://127.0.0.1:19998 >/dev/null
grep -Fqx 'seq=11' "$PQH_ON_X/solstone/update-auth/offline-offer-floor.json" \
	&& pass "Option C direct online self-detected install.sh persisted offline offer floor" \
	|| fail "Option C direct online self-detected install.sh skipped commit-offer"
_on_d104="$PQH_ON_P/$(readlink "$PQH_ON_P/current")"
env PATH="$PQH_ON_BIN:$PATH" HOME="$PQH_H1" XDG_DATA_HOME="$PQH_ON_X" \
	"$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_ON_P" --version 2.0.104 --lane release --role cli --no-path --origin http://127.0.0.1:19998 \
	--pq-verifier "$_on_d104/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-12.cose" --pq-state-dir "$PQH_ON_X/solstone" >/dev/null
grep -Fqx 'seq=12' "$PQH_ON_X/solstone/update-auth/offline-offer-floor.json" \
	&& pass "Option C delegated online install.sh persisted offline offer floor" \
	|| fail "Option C delegated online install.sh skipped commit-offer"

# An app can be the only installed verifier for a first journal or CLI.
# Exercise the complete online path with the signed archive and fixture curl.
if [ "$(id -u)" -ne 0 ]; then
	for role in journal cli; do
		ad_home="$PQH_ROOT/add-$role"
		ad_prefix="$ad_home/.local"
		ad_data="$ad_prefix/share/solstone"
		ad_app="$ad_prefix/opt/solstone/desktop/$da_target/bin/solstone-linux"
		ad_log="$ad_home/checks"
		mkdir -p "$ad_data" "$ad_prefix/bin" "${ad_app%/*}"
		ln -s "$da_target" "$ad_prefix/opt/solstone/desktop/current"
		ln -s "$ad_prefix/opt/solstone/desktop/current/bin/solstone-linux" "$ad_prefix/bin/solstone-linux"
		write_pqh_mock_core "$ad_app" "$ad_log" desktop
		ad_digest=$(sha256sum <"$ad_app")
		sed "s|$da_home|$ad_home|g;s/component:cli/component:$role/;s/role=cli/role=$role/;s/2.0.120/2.0.104/g;s/^executable_sha256=.*/executable_sha256=${ad_digest%% *}/" "$da_home/good" >"$ad_data/install.conf"
		set -- env PATH="$PQH_ON_BIN:$PATH" HOME="$ad_home" XDG_DATA_HOME="$ad_prefix/share" \
			"$TEST_BOOTSTRAP" --prefix "$ad_prefix" --version 2.0.104 --lane release --role "$role" --no-path --no-start \
			--pq-verifier "$ad_app" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-12.cose" --pq-state-dir "$ad_data"
		expect_refuse_exit2 pq-verification-failed "$role first desktop commit refusal" env PQH_COMMIT_MODE=fail1 "$@"
		if [ ! -L "$ad_prefix/current" ] && [ ! -e "$ad_prefix/install-receipt" ] \
			&& [ ! -e "$ad_data/update-auth/offline-offer-floor.json" ] && grep -Fq 'tag=desktop sub=--commit-offer' "$ad_log"; then
			pass "$role desktop commit refusal left no installation"
		else
			fail "$role commit refusal activated or used another verifier"
		fi
		: >"$ad_log"
		if "$@" >/dev/null && grep -Fq 'tag=desktop sub=--commit-offer' "$ad_log" \
			&& grep -Fqx 'seq=12' "$ad_data/update-auth/offline-offer-floor.json" \
			&& grep -Fqx "role=$role" "$ad_prefix/install-receipt" && [ -L "$ad_prefix/current" ]; then
			pass "$role first desktop commit and activation"
		else
			fail "$role desktop commit did not finish"
		fi
	done
fi

# Rev-5 -> Rev-6 transition contract:
# 1. A rev-5 installer refuses a min_bootstrap_revision=6 archive with installer-outdated
#    before activation, leaving the active 2.0.102 tree and trust state untouched.
# 2. The rev-6 installer detects a shipped rev-5 2.0.102 tree (bootstrap_revision=5,
#    min_bootstrap_revision=5), upgrades it to min_bootstrap_revision=6, writes
#    bootstrap_revision=6 in install-receipt, and commits the offline offer floor.
PQH_REV5_BOOT=$PQH_ROOT/install-rev5.sh
sed 's/^BOOTSTRAP_REVISION=6$/BOOTSTRAP_REVISION=5/' "$TEST_BOOTSTRAP" >"$PQH_REV5_BOOT"
chmod 755 "$PQH_REV5_BOOT"
PQH_R5_P=$PQH_ROOT/rev5-pfx
PQH_R5_X=$PQH_ROOT/rev5-xdg
A102_R5_DIR=$PQH_ROOT/a102-r5
mkdir -p "$A102_R5_DIR"
cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" "$A102_R5_DIR/"
cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" "$A102_R5_DIR/"
sed 's/^min_bootstrap_revision=6$/min_bootstrap_revision=5/' \
	"$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	>"$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.release"
make_manifest "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	"$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	"$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	"$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.release"
minisign -S -s "$TEST_SECRET" -m "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" >/dev/null
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_R5_X" "$PQH_REV5_BOOT" --prefix "$PQH_R5_P" --role cli --no-path \
	--archive "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_R5_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
_r5_cur_before=$(readlink "$PQH_R5_P/current")
_r5_d="$PQH_R5_P/$_r5_cur_before"
write_pqh_mock_core "$_r5_d/bin/solstone-core-sol" "$PQH_LEG_LOG" r5_102
cat >"$_r5_d/bin/solstone" <<'WEOF'
#!/bin/sh
_d=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd)
exec "$_d/solstone-core-sol" "$@"
WEOF
chmod 755 "$_r5_d/bin/solstone"
expect_refuse installer-outdated pqh-rev5-refuses-rev6-archive \
	env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_R5_X" "$PQH_REV5_BOOT" --upgrade --prefix "$PQH_R5_P" --role cli --no-path \
	--pq-verifier "$_r5_d/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A104_DIR/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	--sha256 "$A104_DIR/solstone-journal-2.0.104-${TARGET}.sha256" \
	--release "$A104_DIR/solstone-journal-2.0.104-${TARGET}.release" \
	--manifest "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	--minisig "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig"
if [ "$(readlink "$PQH_R5_P/current")" = "$_r5_cur_before" ] \
	&& grep -Fqx 'bootstrap_revision=5' "$PQH_R5_P/install-receipt" \
	&& [ ! -e "$PQH_R5_X/solstone/update-auth/offline-offer-floor.json" ]; then
	pass "rev-5 installer refuses min_bootstrap_revision=6 archive before activation"
else
	fail "rev-5 refusal mutated tree or state"
fi
env HOME="$PQH_H1" XDG_DATA_HOME="$PQH_R5_X" PQH_COMMIT_MODE=legacy64 "$TEST_BOOTSTRAP" --upgrade --prefix "$PQH_R5_P" --role cli --no-path \
	--pq-verifier "$_r5_d/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A104_DIR/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	--sha256 "$A104_DIR/solstone-journal-2.0.104-${TARGET}.sha256" \
	--release "$A104_DIR/solstone-journal-2.0.104-${TARGET}.release" \
	--manifest "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	--minisig "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig" >/dev/null
_r5_o11_sha=$(sha256sum "$PQH_ROOT/offer-11.cose" | awk '{print $1}')
if [ "$(readlink "$PQH_R5_P/current")" != "$_r5_cur_before" ] \
	&& grep -Fqx 'bootstrap_revision=6' "$PQH_R5_P/install-receipt" \
	&& grep -Fqx 'pq_verification=verified' "$PQH_R5_P/install-receipt" \
	&& grep -Fqx "$_r5_o11_sha" "$PQH_R5_X/solstone/update-auth/offline-offer-floor.json"; then
	pass "rev-6 installer upgrades rev-5 2.0.102 tree to rev-6 archive and commits floor"
else
	fail "rev-6 upgrade of rev-5 2.0.102 tree failed: $(cat "$PQH_R5_P/install-receipt")"
fi

# Root local-bin minisign provenance fallback (TRUSTED_ROOT_PATH stays /usr/sbin:/usr/bin:/sbin:/bin;
# /usr/local/bin/minisign is accepted for root ONLY when it passes strict root file provenance,
# without ever adding /usr/local/bin to PATH).
RLM_ROOT=$BASE/rlm
RLM_TRUSTED=$RLM_ROOT/trusted-bin
RLM_LOCAL_BASE=$RLM_ROOT/gp/local
RLM_LOCAL_BIN=$RLM_LOCAL_BASE/bin
RLM_LOCAL_MINISIGN=$RLM_LOCAL_BIN/minisign
RLM_TMP=$RLM_ROOT/scratch
mkdir -p "$RLM_TRUSTED" "$RLM_LOCAL_BIN" "$RLM_TMP"
chmod 755 "$RLM_ROOT" "$RLM_ROOT/gp" "$RLM_LOCAL_BASE" "$RLM_LOCAL_BIN" "$RLM_TMP"
# Populate a clean TRUSTED_ROOT_PATH mirror of system directories without minisign, id, stat, curl, or wget.
for _dir in /usr/sbin /usr/bin /sbin /bin; do
	[ -d "$_dir" ] || continue
	for _src in "$_dir"/*; do
		_base=${_src##*/}
		case "$_base" in
		minisign|id|stat|curl|wget) continue ;;
		esac
		if [ -x "$_src" ] && [ ! -d "$_src" ] && [ ! -e "$RLM_TRUSTED/$_base" ]; then
			ln -s "$_src" "$RLM_TRUSTED/$_base"
		fi
	done
done
_REAL_ID=$(PATH="/usr/sbin:/usr/bin:/sbin:/bin" command -v id)
_REAL_STAT=$(PATH="/usr/sbin:/usr/bin:/sbin:/bin" command -v stat)
_REAL_MINISIGN=$(command -v minisign)
cat >"$RLM_TRUSTED/id" <<EOF
#!/bin/sh
if [ "\${RLM_FAKE_ROOT:-0}" = "1" ] && [ "\${1:-}" = "-u" ]; then
	echo 0
	exit 0
fi
exec "$_REAL_ID" "\$@"
EOF
chmod 755 "$RLM_TRUSTED/id"
cat >"$RLM_TRUSTED/stat" <<EOF
#!/bin/sh
if [ "\${RLM_FAKE_ROOT:-0}" = "1" ] && [ "\${1:-}" = "-c" ] && [ "\${2:-}" = "%u %a" ]; then
	_p=\$3
	_out=\$($_REAL_STAT -c '%u %a' "\$_p") || exit \$?
	_mode=\${_out#* }
	case "\$_p" in
	"$RLM_ROOT"|"$RLM_ROOT"/*)
		_uid=0
		if [ -n "\${RLM_NONROOT_PATH:-}" ] && [ "\$_p" = "\$RLM_NONROOT_PATH" ]; then
			_uid=1000
		fi
		printf '%s %s\n' "\$_uid" "\$_mode"
		exit 0
		;;
	*)
		# Ancestors strictly above RLM_ROOT (such as /var/tmp) normalize to clean root 755.
		printf '0 755\n'
		exit 0
		;;
	esac
fi
exec "$_REAL_STAT" "\$@"
EOF
chmod 755 "$RLM_TRUSTED/stat"
RLM_CURL_LOG=$RLM_ROOT/curl.log
RLM_ONLINE_SRV=$RLM_ROOT/online-srv
mkdir -p "$RLM_ONLINE_SRV"
chmod 755 "$RLM_ONLINE_SRV"
cat >"$RLM_TRUSTED/curl" <<EOF
#!/bin/sh
_out=""
_url=""
_w=""
while [ \$# -gt 0 ]; do
	case "\$1" in
	-o) _out=\$2; shift 2 ;;
	-w) _w=\$2; shift 2 ;;
	http://*|https://*) _url=\$1; shift ;;
	*) shift ;;
	esac
done
printf '%s\n' "\$_url" >>"$RLM_CURL_LOG"
case "\$_url" in
*/install-tools/minisign/*)
	if [ -n "\${RLM_PINNED_MINISIGN_SRC:-}" ] && [ -f "\$RLM_PINNED_MINISIGN_SRC" ]; then
		cp "\$RLM_PINNED_MINISIGN_SRC" "\$_out"
		[ -z "\$_w" ] || printf '200'
		exit 0
	fi
	[ -z "\$_w" ] || printf '404'
	exit 1
	;;
*/latest)
	printf 'version=2.0.102\n' >"\$_out"
	[ -z "\$_w" ] || printf '200'
	exit 0
	;;
*.tar.gz) cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" "\$_out" ;;
*.sha256) cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" "\$_out" ;;
*.release) cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" "\$_out" ;;
*.manifest.json) cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" "\$_out" ;;
*.manifest.json.minisig) cp "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" "\$_out" ;;
*) [ -z "\$_w" ] || printf '404'; exit 1 ;;
esac
[ -z "\$_w" ] || printf '200'
exit 0
EOF
chmod 755 "$RLM_TRUSTED/curl"

RLM_BOOT=$RLM_ROOT/install-rlm.sh
sed -e "s|^TRUSTED_ROOT_PATH=.*|TRUSTED_ROOT_PATH=\"$RLM_TRUSTED\"|" \
	-e "s|^TRUSTED_ROOT_LOCAL_MINISIGN=.*|TRUSTED_ROOT_LOCAL_MINISIGN=\"$RLM_LOCAL_MINISIGN\"|" \
	"$TEST_BOOTSTRAP" >"$RLM_BOOT"
chmod 755 "$RLM_BOOT"

RLM_SENTINEL=$RLM_ROOT/local-minisign.ran
RLM_PATH_LOG=$RLM_ROOT/local-minisign.path
RLM_DECOY_SENTINEL=$RLM_ROOT/decoy-awk.ran
write_rlm_local_minisign() {
	_dst=$1
	cat >"$_dst" <<EOF
#!/bin/sh
printf 'ran\n' >"$RLM_SENTINEL"
printf '%s\n' "\$PATH" >"$RLM_PATH_LOG"
exec "$_REAL_MINISIGN" "\$@"
EOF
	chmod 755 "$_dst"
}
cat >"$RLM_LOCAL_BIN/awk" <<EOF
#!/bin/sh
printf 'decoy\n' >"$RLM_DECOY_SENTINEL"
exit 99
EOF
chmod 755 "$RLM_LOCAL_BIN/awk"
write_rlm_local_minisign "$RLM_LOCAL_MINISIGN"

# AC1: Root offline --archive succeeds via provenance-verified local-bin minisign;
# PATH inside executed minisign equals TRUSTED_ROOT_PATH verbatim and decoy awk never runs.
RLM_P1=$RLM_ROOT/pfx1
RLM_H1=$RLM_ROOT/home1
mkdir -p "$RLM_H1"
chmod 755 "$RLM_H1"
rm -f "$RLM_SENTINEL" "$RLM_PATH_LOG" "$RLM_DECOY_SENTINEL"
env RLM_FAKE_ROOT=1 TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_H1/xdg" \
	"$RLM_BOOT" --prefix "$RLM_P1" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
if [ -f "$RLM_SENTINEL" ] && [ "$(cat "$RLM_PATH_LOG")" = "$RLM_TRUSTED" ] && [ ! -e "$RLM_DECOY_SENTINEL" ]; then
	pass "root local-bin minisign verifies offline archive while keeping PATH=TRUSTED_ROOT_PATH"
else
	fail "root local-bin positive/PATH check failed (sentinel=$( [ -f "$RLM_SENTINEL" ] && echo yes || echo no ), path=$(cat "$RLM_PATH_LOG" 2>/dev/null), decoy=$( [ -e "$RLM_DECOY_SENTINEL" ] && echo yes || echo no ))"
fi

# AC3.1: Non-root isolation (offline & PQ_REQUIRED=1) never triggers root-only local-bin fallback.
rm -f "$RLM_SENTINEL"
expect_refuse verifier-missing rlm-nonroot-offline-no-local-fallback \
	env RLM_FAKE_ROOT=0 PATH="$RLM_TRUSTED" TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_H1/xdg" \
	"$RLM_BOOT" --prefix "$RLM_ROOT/pfx-nr" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig"
if [ ! -e "$RLM_SENTINEL" ]; then
	pass "non-root offline install ignores root-only local-bin minisign"
else
	fail "non-root offline install unexpectedly executed local-bin minisign"
fi

# AC2: All 9 negative provenance rejection classes fail closed with zero execution + rejected diagnostic.
rlm_expect_rejected() {
	_case_name=$1
	shift
	rm -f "$RLM_SENTINEL"
	_err_file=$RLM_ROOT/err-${_case_name}.txt
	if env "$@" TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_H1/xdg" \
		"$RLM_BOOT" --prefix "$RLM_ROOT/pfx-neg-${_case_name}" --role cli --no-path \
		--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
		--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
		--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
		--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
		--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" \
		>"$_err_file" 2>&1; then
		fail "rlm negative ${_case_name} unexpectedly succeeded"
	elif [ -e "$RLM_SENTINEL" ]; then
		fail "rlm negative ${_case_name} executed rejected local-bin minisign"
	elif grep -Fq "verifier-missing:" "$_err_file" && grep -Fq "rejected it for root provenance" "$_err_file"; then
		pass "rlm negative ${_case_name} refused closed with provenance diagnostic"
	else
		fail "rlm negative ${_case_name} gave unexpected error: $(cat "$_err_file")"
	fi
}

# 1. Symlink candidate
write_rlm_local_minisign "$RLM_ROOT/real-minisign-target"
rm -f "$RLM_LOCAL_MINISIGN"
ln -s "$RLM_ROOT/real-minisign-target" "$RLM_LOCAL_MINISIGN"
rlm_expect_rejected symlink-candidate RLM_FAKE_ROOT=1
rm -f "$RLM_LOCAL_MINISIGN"
write_rlm_local_minisign "$RLM_LOCAL_MINISIGN"

# 2. Non-root uid candidate
rlm_expect_rejected nonroot-uid-candidate RLM_FAKE_ROOT=1 "RLM_NONROOT_PATH=$RLM_LOCAL_MINISIGN"

# 3. Group-writable (0775) & world-writable (0757) candidate
chmod 0775 "$RLM_LOCAL_MINISIGN"
rlm_expect_rejected group-writable-candidate RLM_FAKE_ROOT=1
chmod 0757 "$RLM_LOCAL_MINISIGN"
rlm_expect_rejected world-writable-candidate RLM_FAKE_ROOT=1
chmod 0755 "$RLM_LOCAL_MINISIGN"

# 4. Parent dir group-writable (0775) & world-writable sticky (1777)
chmod 0775 "$RLM_LOCAL_BIN"
rlm_expect_rejected group-writable-parent RLM_FAKE_ROOT=1
chmod 1777 "$RLM_LOCAL_BIN"
rlm_expect_rejected sticky-world-writable-parent RLM_FAKE_ROOT=1
chmod 0755 "$RLM_LOCAL_BIN"

# 5. Grandparent dir sticky world-writable (1777) -> proves allow_sticky_parent=0
chmod 1777 "$RLM_LOCAL_BASE"
rlm_expect_rejected sticky-grandparent RLM_FAKE_ROOT=1
chmod 0755 "$RLM_LOCAL_BASE"

# 6. Ancestor dir owned by non-root uid (0755)
rlm_expect_rejected nonroot-ancestor-dir RLM_FAKE_ROOT=1 "RLM_NONROOT_PATH=$RLM_LOCAL_BIN"

# 7. Ancestor dir is a symlink
mv "$RLM_LOCAL_BASE" "$RLM_ROOT/local-real"
ln -s "$RLM_ROOT/local-real" "$RLM_LOCAL_BASE"
rlm_expect_rejected symlink-ancestor-dir RLM_FAKE_ROOT=1
rm -f "$RLM_LOCAL_BASE"
mv "$RLM_ROOT/local-real" "$RLM_LOCAL_BASE"

# 8. Candidate non-executable (0644)
chmod 0644 "$RLM_LOCAL_MINISIGN"
rlm_expect_rejected nonexec-candidate RLM_FAKE_ROOT=1
chmod 0755 "$RLM_LOCAL_MINISIGN"

# 9. Candidate is a 0755 directory (passes -x, fails -f)
rm -f "$RLM_LOCAL_MINISIGN"
mkdir -m 0755 "$RLM_LOCAL_MINISIGN"
rlm_expect_rejected dir-candidate RLM_FAKE_ROOT=1
rmdir "$RLM_LOCAL_MINISIGN"
write_rlm_local_minisign "$RLM_LOCAL_MINISIGN"

# AC3.2: TRUSTED_ROOT_PATH minisign takes precedence over local-bin minisign.
RLM_TRUSTED_SENTINEL=$RLM_ROOT/trusted-minisign.ran
cat >"$RLM_TRUSTED/minisign" <<EOF
#!/bin/sh
printf 'trusted\n' >"$RLM_TRUSTED_SENTINEL"
exec "$_REAL_MINISIGN" "\$@"
EOF
chmod 755 "$RLM_TRUSTED/minisign"
rm -f "$RLM_SENTINEL" "$RLM_TRUSTED_SENTINEL"
env RLM_FAKE_ROOT=1 TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_H1/xdg" \
	"$RLM_BOOT" --prefix "$RLM_ROOT/pfx-prec" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
if [ -f "$RLM_TRUSTED_SENTINEL" ] && [ ! -e "$RLM_SENTINEL" ]; then
	pass "TRUSTED_ROOT_PATH minisign wins precedence over local-bin minisign"
else
	fail "TRUSTED_ROOT_PATH precedence check failed"
fi
rm -f "$RLM_TRUSTED/minisign"

# AC3.3: Online root mode — valid local-bin wins before pinned download; invalid local-bin falls through.
rm -f "$RLM_SENTINEL" "$RLM_CURL_LOG"
env RLM_FAKE_ROOT=1 TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_H1/xdg" \
	"$RLM_BOOT" --prefix "$RLM_ROOT/pfx-online-ok" --origin https://updates.solstone.app --role cli --no-path >/dev/null
if [ -f "$RLM_SENTINEL" ] && ! grep -Fq "/install-tools/minisign/" "$RLM_CURL_LOG"; then
	pass "online root install uses valid local-bin minisign without downloading install-tools"
else
	fail "online root valid local-bin check failed (curl log: $(cat "$RLM_CURL_LOG" 2>/dev/null))"
fi

# Online invalid local-bin falls through to select_minisign pinned download without executing local-bin.
RLM_PINNED_SH=$RLM_ROOT/pinned-minisign
RLM_PINNED_SENTINEL=$RLM_ROOT/pinned-minisign.ran
cat >"$RLM_PINNED_SH" <<EOF
#!/bin/sh
printf 'pinned\n' >"$RLM_PINNED_SENTINEL"
exec "$_REAL_MINISIGN" "\$@"
EOF
chmod 755 "$RLM_PINNED_SH"
_rlm_pinned_sha=$(sha256sum "$RLM_PINNED_SH" | awk '{print $1}')
RLM_BOOT_ONLINE=$RLM_ROOT/install-rlm-online.sh
sed -e "s|2c74dffcc1c9a5ee55957c60971998ace2b89f22585631594ec2152c588af8db|$_rlm_pinned_sha|" \
	-e "s|cec9f88be8c975af76854a53b4d49c3d257feae38d916edb0d16fb55aacd3000|$_rlm_pinned_sha|" \
	"$RLM_BOOT" >"$RLM_BOOT_ONLINE"
chmod 755 "$RLM_BOOT_ONLINE"
chmod 0775 "$RLM_LOCAL_MINISIGN"
rm -f "$RLM_SENTINEL" "$RLM_PINNED_SENTINEL" "$RLM_CURL_LOG"
env RLM_FAKE_ROOT=1 RLM_PINNED_MINISIGN_SRC="$RLM_PINNED_SH" TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_H1/xdg" \
	"$RLM_BOOT_ONLINE" --prefix "$RLM_ROOT/pfx-online-fb" --origin https://updates.solstone.app --role cli --no-path >/dev/null
if [ ! -e "$RLM_SENTINEL" ] && [ -f "$RLM_PINNED_SENTINEL" ] && grep -Fq "/install-tools/minisign/" "$RLM_CURL_LOG"; then
	pass "online root install with invalid local-bin falls through to pinned download without executing local-bin"
else
	fail "online root invalid local-bin fallthrough failed"
fi
chmod 0755 "$RLM_LOCAL_MINISIGN"

# AC4: PQ_REQUIRED=1 bridge path — valid local-bin uses cli; invalid local-bin falls back to builtin.
RLM_PQ_P=$RLM_ROOT/pfx-pq
RLM_PQ_X=$RLM_ROOT/xdg-pq
RLM_PQ_LOG=$RLM_ROOT/pq-verifier.log
mkdir -p "$RLM_PQ_X"
chmod 755 "$RLM_PQ_X"
env RLM_FAKE_ROOT=1 TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_PQ_X" \
	"$RLM_BOOT" --prefix "$RLM_PQ_P" --role cli --no-path \
	--archive "$A102_DIR/solstone-journal-2.0.102-${TARGET}.tar.gz" \
	--sha256 "$A102_DIR/solstone-journal-2.0.102-${TARGET}.sha256" \
	--release "$A102_DIR/solstone-journal-2.0.102-${TARGET}.release" \
	--manifest "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json" \
	--minisig "$A102_DIR/solstone-journal-2.0.102-${TARGET}.manifest.json.minisig" >/dev/null
_rlm_pq_d="$RLM_PQ_P/$(readlink "$RLM_PQ_P/current")"
write_pqh_mock_core "$_rlm_pq_d/bin/solstone-core-sol" "$RLM_PQ_LOG" rlm_102
chmod 755 "$_rlm_pq_d/bin/solstone-core-sol"
rm -f "$RLM_SENTINEL" "$RLM_PQ_LOG"
env RLM_FAKE_ROOT=1 TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_PQ_X" \
	"$RLM_BOOT" --upgrade --prefix "$RLM_PQ_P" --role cli --no-path \
	--pq-verifier "$_rlm_pq_d/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-10.cose" \
	--archive "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.tar.gz" \
	--sha256 "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.sha256" \
	--release "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.release" \
	--manifest "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json" \
	--minisig "$A103A_DIR/solstone-journal-2.0.103-${TARGET}.manifest.json.minisig" >/dev/null
if [ -f "$RLM_SENTINEL" ] && ! grep -Fq -- '--verify-minisig' "$RLM_PQ_LOG" && grep -Fqx 'pq_verification=verified' "$RLM_PQ_P/install-receipt"; then
	pass "PQ bridge root upgrade uses provenance-valid local-bin minisign (cli mode)"
else
	fail "PQ bridge valid local-bin check failed"
fi

_rlm_pq_d2="$RLM_PQ_P/$(readlink "$RLM_PQ_P/current")"
write_pqh_mock_core "$_rlm_pq_d2/bin/solstone-core-sol" "$RLM_PQ_LOG" rlm_103
chmod 755 "$_rlm_pq_d2/bin/solstone-core-sol"
chmod 0775 "$RLM_LOCAL_MINISIGN"
rm -f "$RLM_SENTINEL" "$RLM_PQ_LOG"
env RLM_FAKE_ROOT=1 TMPDIR="$RLM_TMP" HOME="$RLM_H1" XDG_DATA_HOME="$RLM_PQ_X" PQH_COMMIT_MODE=legacy64 \
	"$RLM_BOOT" --upgrade --prefix "$RLM_PQ_P" --role cli --no-path \
	--pq-verifier "$_rlm_pq_d2/bin/solstone-core-sol" --pq-trust "$PQH_ROOT/trust-g2.cbor" --pq-offer "$PQH_ROOT/offer-11.cose" \
	--archive "$A104_DIR/solstone-journal-2.0.104-${TARGET}.tar.gz" \
	--sha256 "$A104_DIR/solstone-journal-2.0.104-${TARGET}.sha256" \
	--release "$A104_DIR/solstone-journal-2.0.104-${TARGET}.release" \
	--manifest "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json" \
	--minisig "$A104_DIR/solstone-journal-2.0.104-${TARGET}.manifest.json.minisig" >/dev/null
if [ ! -e "$RLM_SENTINEL" ] && grep -Fq -- '--verify-minisig' "$RLM_PQ_LOG" && grep -Fqx 'pq_verification=verified' "$RLM_PQ_P/install-receipt"; then
	pass "PQ bridge root upgrade with invalid local-bin falls back to builtin without executing local-bin"
else
	fail "PQ bridge invalid local-bin builtin fallback failed (log: $(cat "$RLM_PQ_LOG" 2>/dev/null))"
fi
chmod 0755 "$RLM_LOCAL_MINISIGN"

# Language catalog. Real installs and refusals run on a pty.
_cat_out=$BASE/catalog-driver.out
_cat_status=0
python3 -B "$ROOT/core/distribution/bootstrap-catalog/catalog_test.py" \
	--root "$ROOT" \
	--base "$BASE" \
	--install "$INSTALL" \
	--bootstrap "$TEST_BOOTSTRAP" \
	--archive "$ARCHIVE" \
	--sha "$SHA" \
	--release "$REL" \
	--rlm-trusted "$RLM_TRUSTED" \
	--target "$TARGET" \
	--secret "$TEST_SECRET" \
	--minisign "$(command -v minisign)" \
	>"$_cat_out" 2>"$BASE/catalog-driver.err" || _cat_status=$?
while IFS= read -r _cat_line; do
	case $_cat_line in
	ok\ *) pass "${_cat_line#ok }" ;;
	FAIL\ *) fail "${_cat_line#FAIL }" ;;
	*) fail "catalog driver: $_cat_line" ;;
	esac
done <"$_cat_out"
if [ "$_cat_status" -ne 0 ]; then
	fail "catalog driver exited $_cat_status"
	cat "$BASE/catalog-driver.err" >&2
fi

say "passed=$PASSES failed=$FAILS"
[ "$FAILS" -eq 0 ]
