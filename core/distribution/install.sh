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

# Owner sentences for the selected language are data in the catalog below.
# SOLSTONE_INSTALL_LANG is copied and unset before id or locale run, so neither sees it.
# BEGIN bootstrap runtime
bootstrap_init_lang() {
	_bs_tag=${_bs_requested-}
	case "$_bs_tag" in
	en-US|es-419|de|it|te|th|hi|my|zh-Hans|fr|pt-BR|id|ja|ko|mr|vi) ;;
	*) _bs_tag=en-US ;;
	esac
	if [ "$_bs_tag" != en-US ]; then
		if bootstrap_utf8_ok && bootstrap_stderr_tty; then
			:
		else
			_bs_tag=en-US
		fi
	fi
	BOOTSTRAP_LANG="$_bs_tag"
	# Kept only when the caller named a tag and that tag is the one we show.
	_bs_setup_locale=
	if [ -n "${_bs_requested-}" ] && [ "$_bs_requested" = "$BOOTSTRAP_LANG" ]; then
		_bs_setup_locale=$BOOTSTRAP_LANG
	fi
	unset SOLSTONE_INSTALL_LANG
}

bootstrap_stderr_tty() {
	if [ -t 2 ]; then
		return 0
	fi
	return 1
}

bootstrap_utf8_ok() {
	_bs_charmap=
	if command -v locale >/dev/null 2>&1; then
		_bs_charmap=$(locale charmap 2>/dev/null || true)
		if [ "$_bs_charmap" = UTF-8 ]; then
			return 0
		fi
		# An empty charmap is not UTF-8, and the environment is not consulted.
		return 1
	fi
	# Without locale(1), the encoding is the first nonempty of these three.
	_bs_enc=${LC_ALL-}
	if [ -z "$_bs_enc" ]; then
		_bs_enc=${LC_CTYPE-}
	fi
	if [ -z "$_bs_enc" ]; then
		_bs_enc=${LANG-}
	fi
	case "$_bs_enc" in
	*UTF-8*|*utf8*) return 0 ;;
	esac
	return 1
}

bootstrap_count() {
	_bs_count_src=$1
	_bs_count_tok=$2
	_bs_count_n=0
	while :; do
		case "$_bs_count_src" in
		*"$_bs_count_tok"*)
			_bs_count_n=$((_bs_count_n + 1))
			_bs_count_src=${_bs_count_src#*"$_bs_count_tok"}
			;;
		*)
			break
			;;
		esac
	done
	printf '%s' "$_bs_count_n"
}

bootstrap_ph_sig() {
	_bs_sig_a=$(bootstrap_count "$1" '{1}')
	_bs_sig_b=$(bootstrap_count "$1" '{2}')
	_bs_sig_c=$(bootstrap_count "$1" '{3}')
	printf '%s,%s,%s' "$_bs_sig_a" "$_bs_sig_b" "$_bs_sig_c"
}

bootstrap_fill() {
	_bs_fill_src=$1
	_bs_fill_a=${2-}
	_bs_fill_b=${3-}
	_bs_fill_c=${4-}
	_bs_fill_out=
	while :; do
		_bs_pick=
		_bs_rest=
		case "$_bs_fill_src" in
		*'{1}'*)
			_bs_pick=1
			_bs_rest=${_bs_fill_src#*'{1}'}
			;;
		esac
		case "$_bs_fill_src" in
		*'{2}'*)
			_bs_try=${_bs_fill_src#*'{2}'}
			if [ -z "$_bs_pick" ] || [ "${#_bs_try}" -gt "${#_bs_rest}" ]; then
				_bs_pick=2
				_bs_rest=$_bs_try
			fi
			;;
		esac
		case "$_bs_fill_src" in
		*'{3}'*)
			_bs_try=${_bs_fill_src#*'{3}'}
			if [ -z "$_bs_pick" ] || [ "${#_bs_try}" -gt "${#_bs_rest}" ]; then
				_bs_pick=3
				_bs_rest=$_bs_try
			fi
			;;
		esac
		[ -n "$_bs_pick" ] || break
		case "$_bs_pick" in
		1) _bs_tok='{1}'; _bs_val=$_bs_fill_a ;;
		2) _bs_tok='{2}'; _bs_val=$_bs_fill_b ;;
		3) _bs_tok='{3}'; _bs_val=$_bs_fill_c ;;
		esac
		_bs_head=${_bs_fill_src%%"$_bs_tok"*}
		_bs_fill_out="${_bs_fill_out}${_bs_head}${_bs_val}"
		_bs_fill_src=$_bs_rest
	done
	_bs_fill_out="${_bs_fill_out}${_bs_fill_src}"
	printf '%s' "$_bs_fill_out"
}

bootstrap_text() {
	_bs_id=$1
	shift
	_bs_msg=
	_bs_en=
	if bootstrap_lookup "$BOOTSTRAP_LANG" "$_bs_id"; then
		_bs_msg="$_bs_lookup"
	fi
	if bootstrap_lookup en-US "$_bs_id"; then
		_bs_en="$_bs_lookup"
	fi
	if [ -z "$_bs_msg" ]; then
		_bs_msg="$_bs_en"
	fi
	if [ -n "$_bs_en" ]; then
		_bs_sig_msg=$(bootstrap_ph_sig "$_bs_msg")
		_bs_sig_en=$(bootstrap_ph_sig "$_bs_en")
		if [ "$_bs_sig_msg" != "$_bs_sig_en" ]; then
			_bs_msg="$_bs_en"
		fi
	fi
	case $# in
	0) bootstrap_fill "$_bs_msg" ;;
	1) bootstrap_fill "$_bs_msg" "$1" ;;
	2) bootstrap_fill "$_bs_msg" "$1" "$2" ;;
	*) bootstrap_fill "$_bs_msg" "$1" "$2" "$3" ;;
	esac
}

bootstrap_line() {
	_bs_stream=$1
	shift
	_bs_id=$1
	shift
	# Each line follows the stream it is printed on, so a redirected log stays English.
	_bs_saved=$BOOTSTRAP_LANG
	case "$_bs_stream" in
	out) [ -t 1 ] || BOOTSTRAP_LANG=en-US ;;
	err) [ -t 2 ] || BOOTSTRAP_LANG=en-US ;;
	esac
	_bs_rendered=$(bootstrap_text "$_bs_id" "$@") || _bs_rendered=
	BOOTSTRAP_LANG="$_bs_saved"
	case "$_bs_stream" in
	out) printf '%s\n' "$_bs_rendered" ;;
	err) printf '%s\n' "$_bs_rendered" >&2 ;;
	esac
}
# END bootstrap runtime
# BEGIN bootstrap catalog
# generated; do not edit
bootstrap_lookup() {
	_bs_lookup=
	case "$1:$2" in
	en-US:installed)
		_bs_lookup='installed {1} {2} at {3}'
		;;
	en-US:path-not-updated)
		_bs_lookup='PATH not updated (--no-path)'
		;;
	en-US:path-updated)
		_bs_lookup='PATH updated in {1}'
		;;
	en-US:use-terminal-file)
		_bs_lookup='to use solstone in this terminal: . {1}'
		;;
	en-US:new-terminals)
		_bs_lookup='new terminals find solstone. to use it in this one: . ~/.profile'
		;;
	en-US:use-terminal-profile)
		_bs_lookup='to use solstone in this terminal: . ~/.profile'
		;;
	en-US:then-version)
		_bs_lookup='then: {1} --version'
		;;
	en-US:finish-browser)
		_bs_lookup='finish setup in the browser that just opened. if you close it, run: solstone journal open /init'
		;;
	en-US:finish-command)
		_bs_lookup='finish setup: solstone journal open /init'
		;;
	en-US:browser-failed)
		_bs_lookup='the browser could not open. run the command above.'
		;;
	en-US:forward-ports)
		_bs_lookup='from another computer, forward the journal'\''s ports over SSH:'
		;;
	en-US:replace-login)
		_bs_lookup='replace YOUR_LOGIN and JOURNAL_COMPUTER with this computer'\''s SSH login and address, and keep that terminal open.'
		;;
	en-US:print-url-init)
		_bs_lookup='then run solstone journal open /init --print-url on this computer, and open the link it prints on the other computer within a minute.'
		;;
	en-US:next-app)
		_bs_lookup='next: add the solstone app on this computer.'
		;;
	en-US:after-setup-gui)
		_bs_lookup='after setup, run solstone journal open /app/network/ and choose pair a device to make its pairing link.'
		;;
	en-US:after-setup-headless)
		_bs_lookup='after setup, run solstone journal open /app/network/ --print-url on this computer, open the link on the other computer within a minute, and choose pair a device to make its pairing link.'
		;;
	en-US:linux-app)
		_bs_lookup='linux app setup: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	en-US:verified-installed)
		_bs_lookup='verified installed {1} {2} at {3}'
		;;
	en-US:prune-left)
		_bs_lookup='older versions were left in place: {1}'
		;;
	en-US:prune-one)
		_bs_lookup='removed 1 older version; {1} and the two installed before it stay'
		;;
	en-US:prune-many)
		_bs_lookup='removed {1} older versions; {2} and the two installed before it stay'
		;;
	en-US:prune-retained)
		_bs_lookup='retained {1} version directories; current -> {2}'
		;;
	en-US:prune-retry)
		_bs_lookup='current changed while pruning; retry'
		;;
	en-US:models-unfinished)
		_bs_lookup='setup-failed: model installation did not finish; run {1}/bin/{2} install-models --variant auto, then rerun this same install.sh command to finish setup'
		;;
	en-US:setup-refused)
		_bs_lookup='setup refused before mutation and the previous current target was restored; correct the refusal, then rerun this same install.sh command'
		;;
	en-US:setup-pending)
		_bs_lookup='current remains on the candidate and its receipt marks setup pending; rerun this same install.sh command'
		;;
	en-US:receipt-pending)
		_bs_lookup='setup completed but its receipt remains pending; rerun this same install.sh command'
		;;
	en-US:standalone-retired)
		_bs_lookup='to install the journal, run: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. nothing was changed'
		;;
	en-US:package-route)
		_bs_lookup='this install is owned by the package database; run: {1}'
		;;
	en-US:upgrade-missing)
		_bs_lookup='no installed journal route was detected; run the documented install command without --upgrade'
		;;
	en-US:downgrade)
		_bs_lookup='downgrades and rollbacks are not supported; updates move forward only ({1} < {2})'
		;;
	en-US:newer-release)
		_bs_lookup='could not verify the installed files against the signed release. Install a newer release.'
		;;
	en-US:version-compare)
		_bs_lookup='cannot compare {1} with {2}; reinstall the current version'
		;;
	en-US:home-unset)
		_bs_lookup='HOME is unset'
		;;
	en-US:macos-app)
		_bs_lookup='macos uses journal.app; install it with https://solstone.app/install.sh'
		;;
	en-US:os-name)
		_bs_lookup='os={1}'
		;;
	en-US:arch-name)
		_bs_lookup='arch={1}'
		;;
	en-US:prefix-not-dir)
		_bs_lookup='the selected prefix is not a real directory; leave it untouched and choose another --prefix'
		;;
	en-US:prefix-dot-segments)
		_bs_lookup='the selected prefix contains dot segments; choose a canonical --prefix'
		;;
	en-US:prefix-unwritable)
		_bs_lookup='could not create the selected prefix; choose a writable --prefix'
		;;
	en-US:not-ours)
		_bs_lookup='{1}/current, {1}/versions or {1}/install-receipt is not from a verified solstone-journal install, so nothing was changed. If any of them are left from an earlier install, move those aside and run this command again; otherwise choose a different --prefix'
		;;
	en-US:both-routes)
		_bs_lookup='both tree and package routes are present; leave both untouched and choose one'
		;;
	en-US:version-not-dir)
		_bs_lookup='the selected version path is not a real directory; leave it untouched and run solstone journal setup'
		;;
	en-US:version-provenance)
		_bs_lookup='the selected version has incomplete provenance; leave it untouched and run solstone journal setup'
		;;
	en-US:lane-receipt)
		_bs_lookup='the adopted tree has no lane receipt; rerun with --lane release, staging, or dev'
		;;
	en-US:lock-stale)
		_bs_lookup='a stale route lock could not be removed; if no install.sh is running, remove {1} and retry'
		;;
	en-US:lock-acquired)
		_bs_lookup='another install transaction acquired {1}; wait for it to finish, then retry'
		;;
	en-US:lock-held)
		_bs_lookup='another install transaction may own {1}; wait for it to finish, or if no install.sh is running remove that exact lock directory and retry'
		;;
	en-US:path-changed)
		_bs_lookup='the selected version path changed during installation; retry'
		;;
	en-US:path-changed-leave)
		_bs_lookup='the selected version path changed during installation; leave it untouched and retry'
		;;
	en-US:versions-changed)
		_bs_lookup='{1}/versions changed during installation; retry'
		;;
	en-US:unfinished-clear)
		_bs_lookup='could not clear an unfinished earlier install from {1}/versions; retry'
		;;
	en-US:unknown-argument)
		_bs_lookup='unknown argument {1}'
		;;
	en-US:installer-outdated)
		_bs_lookup='this install.sh (revision {1}) is older than the release'\''s minimum installer revision ({2}); get the current installer: https://solstone.app/install.sh'
		;;
	en-US:flip-unrestored)
		_bs_lookup='the current flip failed; the previous current target could not be restored; inspect {1}, then rerun this same install.sh command'
		;;
	en-US:setup-unrestored)
		_bs_lookup='setup refused before mutation; the previous current target could not be restored; inspect {1}, then rerun this same install.sh command'
		;;
	en-US:adopted-tree-hint)
		_bs_lookup='leave the existing tree untouched and run solstone journal setup; if it remains refused, choose a different --prefix'
		;;
	en-US:floor-still-running)
		_bs_lookup='The current install is untouched and keeps running.'
		;;
	en-US:libc-undetermined)
		_bs_lookup='the glibc version could not be determined, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: run the installer on a glibc-based linux such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release.'
		;;
	en-US:glibc-too-old)
		_bs_lookup='this system has glibc {1}, and the journal needs glibc 2.34 or newer. Nothing was changed. To fix: move to a release that includes it, such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or any newer release, then run this command again.'
		;;
	en-US:cxx-missing)
		_bs_lookup='libstdc++.so.6 was not found, and the journal needs the GCC 11 C++ runtime. Nothing was changed. To fix: install libstdc++6 (Debian, Ubuntu) or libstdc++ (Fedora, RHEL), then run this command again.'
		;;
	en-US:cxx-too-old)
		_bs_lookup='the C++ runtime on this system (libstdc++.so.6) is older than GCC 11 (no GLIBCXX_3.4.29), and the journal needs GCC 11 or newer. Nothing was changed. To fix: update libstdc++6 (Debian, Ubuntu) or libstdc++ (Fedora, RHEL), then run this command again.'
		;;
	en-US:libgomp-missing)
		_bs_lookup='libgomp.so.1 was not found, and the journal needs it. Nothing was changed. To fix: install libgomp1 (Debian, Ubuntu) or libgomp (Fedora, RHEL), then run this command again.'
		;;
	en-US:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 was not found, and the journal needs it. Nothing was changed. To fix: install libgcc-s1 (Debian, Ubuntu) or libgcc (Fedora, RHEL), then run this command again.'
		;;
	en-US:libz-missing)
		_bs_lookup='libz.so.1 is missing; install that library'
		;;
	es-419:installed)
		_bs_lookup='instalado {1} {2} en {3}'
		;;
	es-419:path-not-updated)
		_bs_lookup='PATH no se actualizó (--no-path)'
		;;
	es-419:path-updated)
		_bs_lookup='PATH se actualizó en {1}'
		;;
	es-419:use-terminal-file)
		_bs_lookup='para usar solstone en esta terminal: . {1}'
		;;
	es-419:new-terminals)
		_bs_lookup='las terminales nuevas encuentran solstone. para usarlo en esta: . ~/.profile'
		;;
	es-419:use-terminal-profile)
		_bs_lookup='para usar solstone en esta terminal: . ~/.profile'
		;;
	es-419:then-version)
		_bs_lookup='luego: {1} --version'
		;;
	es-419:finish-browser)
		_bs_lookup='termina la configuración inicial en el navegador que acaba de abrirse. si lo cierras, ejecuta: solstone journal open /init'
		;;
	es-419:finish-command)
		_bs_lookup='termina la configuración inicial: solstone journal open /init'
		;;
	es-419:browser-failed)
		_bs_lookup='no se pudo abrir el navegador. ejecuta el comando de arriba.'
		;;
	es-419:forward-ports)
		_bs_lookup='desde otra computadora, reenvía los puertos del journal por SSH:'
		;;
	es-419:replace-login)
		_bs_lookup='reemplaza YOUR_LOGIN y JOURNAL_COMPUTER con el usuario SSH y la dirección de esta computadora, y deja esa terminal abierta.'
		;;
	es-419:print-url-init)
		_bs_lookup='luego ejecuta solstone journal open /init --print-url en esta computadora, y abre el enlace que imprime en la otra computadora en menos de un minuto.'
		;;
	es-419:next-app)
		_bs_lookup='siguiente: agrega la app de solstone en esta computadora.'
		;;
	es-419:after-setup-gui)
		_bs_lookup='después de la configuración inicial, ejecuta solstone journal open /app/network/ y elige vincular un dispositivo para crear su enlace de vinculación.'
		;;
	es-419:after-setup-headless)
		_bs_lookup='después de la configuración inicial, ejecuta solstone journal open /app/network/ --print-url en esta computadora, abre el enlace en la otra computadora en menos de un minuto y elige vincular un dispositivo para crear su enlace de vinculación.'
		;;
	es-419:linux-app)
		_bs_lookup='configuración de la app de linux: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	es-419:verified-installed)
		_bs_lookup='verificado e instalado {1} {2} en {3}'
		;;
	es-419:prune-left)
		_bs_lookup='se dejaron las versiones anteriores en su lugar: {1}'
		;;
	es-419:prune-one)
		_bs_lookup='se quitó 1 versión anterior; {1} y las dos instaladas antes se quedan'
		;;
	es-419:prune-many)
		_bs_lookup='se quitaron {1} versiones anteriores; {2} y las dos instaladas antes se quedan'
		;;
	es-419:prune-retained)
		_bs_lookup='se conservaron {1} directorios de versiones; current -> {2}'
		;;
	es-419:prune-retry)
		_bs_lookup='current cambió mientras se quitaban versiones; vuelve a intentarlo'
		;;
	es-419:models-unfinished)
		_bs_lookup='setup-failed: la instalación del modelo no terminó; ejecuta {1}/bin/{2} install-models --variant auto y luego vuelve a ejecutar este mismo comando install.sh para terminar la configuración inicial'
		;;
	es-419:setup-refused)
		_bs_lookup='se rechazó la configuración inicial antes de modificar y se restauró el destino current anterior; corrige el rechazo y luego vuelve a ejecutar este mismo comando install.sh'
		;;
	es-419:setup-pending)
		_bs_lookup='current sigue en el candidato y su recibo marca la configuración inicial como pendiente; vuelve a ejecutar este mismo comando install.sh'
		;;
	es-419:receipt-pending)
		_bs_lookup='la configuración inicial se completó, pero su recibo sigue pendiente; vuelve a ejecutar este mismo comando install.sh'
		;;
	es-419:standalone-retired)
		_bs_lookup='para instalar el journal, ejecuta: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. no se cambió nada'
		;;
	es-419:package-route)
		_bs_lookup='esta instalación la gestiona la base de datos de paquetes; ejecuta: {1}'
		;;
	es-419:upgrade-missing)
		_bs_lookup='no se detectó ninguna ruta de journal instalada; ejecuta el comando de instalación documentado sin --upgrade'
		;;
	es-419:downgrade)
		_bs_lookup='las bajadas de versión y las reversiones no son compatibles; las actualizaciones solo van hacia adelante ({1} < {2})'
		;;
	es-419:newer-release)
		_bs_lookup='no se pudieron verificar los archivos instalados con la versión firmada. Instala una versión más reciente.'
		;;
	es-419:version-compare)
		_bs_lookup='no se puede comparar {1} con {2}; reinstala la versión actual'
		;;
	es-419:home-unset)
		_bs_lookup='HOME no está definido'
		;;
	es-419:macos-app)
		_bs_lookup='macos usa journal.app; instálala con https://solstone.app/install.sh'
		;;
	es-419:os-name)
		_bs_lookup='os={1}'
		;;
	es-419:arch-name)
		_bs_lookup='arch={1}'
		;;
	es-419:prefix-not-dir)
		_bs_lookup='el prefijo seleccionado no es un directorio real; déjalo intacto y elige otro --prefix'
		;;
	es-419:prefix-dot-segments)
		_bs_lookup='el prefijo seleccionado contiene segmentos de punto; elige un --prefix canónico'
		;;
	es-419:prefix-unwritable)
		_bs_lookup='no se pudo crear el prefijo seleccionado; elige un --prefix escribible'
		;;
	es-419:not-ours)
		_bs_lookup='{1}/current, {1}/versions o {1}/install-receipt no es de una instalación verificada de solstone-journal, así que no se cambió nada. Si quedaron de una instalación anterior, muévelos a un lado y vuelve a ejecutar este comando; si no, elige otro --prefix'
		;;
	es-419:both-routes)
		_bs_lookup='están presentes la ruta de árbol y la de paquetes; deja ambas intactas y elige una'
		;;
	es-419:version-not-dir)
		_bs_lookup='la ruta de la versión seleccionada no es un directorio real; déjala intacta y ejecuta solstone journal setup'
		;;
	es-419:version-provenance)
		_bs_lookup='la versión seleccionada tiene procedencia incompleta; déjala intacta y ejecuta solstone journal setup'
		;;
	es-419:lane-receipt)
		_bs_lookup='el árbol adoptado no tiene recibo de lane; vuelve a ejecutar con --lane release, staging o dev'
		;;
	es-419:lock-stale)
		_bs_lookup='no se pudo quitar un bloqueo de ruta obsoleto; si no hay un install.sh en ejecución, quita {1} y vuelve a intentarlo'
		;;
	es-419:lock-acquired)
		_bs_lookup='otra transacción de instalación adquirió {1}; espera a que termine y luego vuelve a intentarlo'
		;;
	es-419:lock-held)
		_bs_lookup='puede que otra transacción de instalación tenga {1}; espera a que termine o, si no hay un install.sh en ejecución, quita exactamente ese directorio de bloqueo y vuelve a intentarlo'
		;;
	es-419:path-changed)
		_bs_lookup='la ruta de la versión seleccionada cambió durante la instalación; vuelve a intentarlo'
		;;
	es-419:path-changed-leave)
		_bs_lookup='la ruta de la versión seleccionada cambió durante la instalación; déjala intacta y vuelve a intentarlo'
		;;
	es-419:versions-changed)
		_bs_lookup='{1}/versions cambió durante la instalación; vuelve a intentarlo'
		;;
	es-419:unfinished-clear)
		_bs_lookup='no se pudo quitar una instalación anterior sin terminar de {1}/versions; vuelve a intentarlo'
		;;
	es-419:unknown-argument)
		_bs_lookup='argumento desconocido {1}'
		;;
	es-419:installer-outdated)
		_bs_lookup='este install.sh (revisión {1}) es anterior a la revisión mínima del instalador de la versión ({2}); obtén el instalador actual: https://solstone.app/install.sh'
		;;
	es-419:flip-unrestored)
		_bs_lookup='el cambio de current falló; no se pudo restaurar el destino current anterior; revisa {1} y luego vuelve a ejecutar este mismo comando install.sh'
		;;
	es-419:setup-unrestored)
		_bs_lookup='se rechazó la configuración inicial antes de modificar; no se pudo restaurar el destino current anterior; revisa {1} y luego vuelve a ejecutar este mismo comando install.sh'
		;;
	es-419:adopted-tree-hint)
		_bs_lookup='deja el árbol existente intacto y ejecuta solstone journal setup; si sigue rechazado, elige otro --prefix'
		;;
	es-419:floor-still-running)
		_bs_lookup='La instalación actual está intacta y sigue en ejecución.'
		;;
	es-419:libc-undetermined)
		_bs_lookup='no se pudo determinar la versión de glibc, y el journal necesita glibc 2.34 o más reciente. No se cambió nada. Para resolverlo: ejecuta el instalador en un linux basado en glibc, como Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 o cualquier versión más reciente.'
		;;
	es-419:glibc-too-old)
		_bs_lookup='este sistema tiene glibc {1}, y el journal necesita glibc 2.34 o más reciente. No se cambió nada. Para resolverlo: pasa a una versión que lo incluya, como Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 o cualquier versión más reciente, y luego vuelve a ejecutar este comando.'
		;;
	es-419:cxx-missing)
		_bs_lookup='no se encontró libstdc++.so.6, y el journal necesita el entorno de ejecución de C++ de GCC 11. No se cambió nada. Para resolverlo: instala libstdc++6 (Debian, Ubuntu) o libstdc++ (Fedora, RHEL) y luego vuelve a ejecutar este comando.'
		;;
	es-419:cxx-too-old)
		_bs_lookup='el entorno de ejecución de C++ de este sistema (libstdc++.so.6) es anterior a GCC 11 (no GLIBCXX_3.4.29), y el journal necesita GCC 11 o más reciente. No se cambió nada. Para resolverlo: actualiza libstdc++6 (Debian, Ubuntu) o libstdc++ (Fedora, RHEL) y luego vuelve a ejecutar este comando.'
		;;
	es-419:libgomp-missing)
		_bs_lookup='no se encontró libgomp.so.1, y el journal lo necesita. No se cambió nada. Para resolverlo: instala libgomp1 (Debian, Ubuntu) o libgomp (Fedora, RHEL) y luego vuelve a ejecutar este comando.'
		;;
	es-419:libgcc-missing)
		_bs_lookup='no se encontró libgcc_s.so.1, y el journal lo necesita. No se cambió nada. Para resolverlo: instala libgcc-s1 (Debian, Ubuntu) o libgcc (Fedora, RHEL) y luego vuelve a ejecutar este comando.'
		;;
	es-419:libz-missing)
		_bs_lookup='falta libz.so.1; instala esa biblioteca'
		;;
	de:installed)
		_bs_lookup='installiert {1} {2} in {3}'
		;;
	de:path-not-updated)
		_bs_lookup='PATH nicht aktualisiert (--no-path)'
		;;
	de:path-updated)
		_bs_lookup='PATH aktualisiert in {1}'
		;;
	de:use-terminal-file)
		_bs_lookup='um solstone in diesem Terminal zu nutzen: . {1}'
		;;
	de:new-terminals)
		_bs_lookup='neue Terminals finden solstone. um es in diesem Terminal zu nutzen: . ~/.profile'
		;;
	de:use-terminal-profile)
		_bs_lookup='um solstone in diesem Terminal zu nutzen: . ~/.profile'
		;;
	de:then-version)
		_bs_lookup='dann: {1} --version'
		;;
	de:finish-browser)
		_bs_lookup='schließe die Ersteinrichtung in dem Browser ab, der gerade geöffnet wurde. wenn du ihn schließt, führe aus: solstone journal open /init'
		;;
	de:finish-command)
		_bs_lookup='Ersteinrichtung abschließen: solstone journal open /init'
		;;
	de:browser-failed)
		_bs_lookup='der Browser konnte nicht geöffnet werden. führe den Befehl oben aus.'
		;;
	de:forward-ports)
		_bs_lookup='von einem anderen Computer leite die Ports von journal über SSH weiter:'
		;;
	de:replace-login)
		_bs_lookup='ersetze YOUR_LOGIN und JOURNAL_COMPUTER durch den SSH-Anmeldenamen und die Adresse dieses Computers und lass das Terminal offen.'
		;;
	de:print-url-init)
		_bs_lookup='führe dann solstone journal open /init --print-url auf diesem Computer aus und öffne den Link, den es ausgibt, auf dem anderen Computer innerhalb einer Minute.'
		;;
	de:next-app)
		_bs_lookup='als Nächstes: füge die solstone-App auf diesem Computer hinzu.'
		;;
	de:after-setup-gui)
		_bs_lookup='nach der Ersteinrichtung führe solstone journal open /app/network/ aus und wähle Gerät koppeln, um seinen Kopplungslink zu erzeugen.'
		;;
	de:after-setup-headless)
		_bs_lookup='nach der Ersteinrichtung führe solstone journal open /app/network/ --print-url auf diesem Computer aus, öffne den Link auf dem anderen Computer innerhalb einer Minute und wähle Gerät koppeln, um seinen Kopplungslink zu erzeugen.'
		;;
	de:linux-app)
		_bs_lookup='Einrichtung der linux-App: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	de:verified-installed)
		_bs_lookup='überprüft installiert {1} {2} in {3}'
		;;
	de:prune-left)
		_bs_lookup='ältere Versionen wurden belassen: {1}'
		;;
	de:prune-one)
		_bs_lookup='1 ältere Version entfernt; {1} und die zwei Versionen davor bleiben'
		;;
	de:prune-many)
		_bs_lookup='{1} ältere Versionen entfernt; {2} und die zwei Versionen davor bleiben'
		;;
	de:prune-retained)
		_bs_lookup='{1} Versionsverzeichnisse behalten; current -> {2}'
		;;
	de:prune-retry)
		_bs_lookup='current hat sich beim Aufräumen geändert; versuch es erneut'
		;;
	de:models-unfinished)
		_bs_lookup='setup-failed: die Modellinstallation wurde nicht abgeschlossen; führe {1}/bin/{2} install-models --variant auto aus und führe dann denselben install.sh-Befehl erneut aus, um die Ersteinrichtung abzuschließen'
		;;
	de:setup-refused)
		_bs_lookup='die Ersteinrichtung wurde vor der Änderung abgelehnt und das vorherige Ziel des Links auf die aktuelle Version wurde wiederhergestellt; behebe die Ablehnung und führe dann denselben install.sh-Befehl erneut aus'
		;;
	de:setup-pending)
		_bs_lookup='der Link auf die aktuelle Version zeigt weiter auf den Kandidaten, und sein Beleg vermerkt die Ersteinrichtung als ausstehend; führe denselben install.sh-Befehl erneut aus'
		;;
	de:receipt-pending)
		_bs_lookup='die Ersteinrichtung ist abgeschlossen, aber ihr Beleg bleibt ausstehend; führe denselben install.sh-Befehl erneut aus'
		;;
	de:standalone-retired)
		_bs_lookup='um das journal zu installieren, führe aus: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. nichts wurde geändert'
		;;
	de:package-route)
		_bs_lookup='diese Installation gehört der Paketdatenbank; führe aus: {1}'
		;;
	de:upgrade-missing)
		_bs_lookup='es wurde keine installierte Route von journal erkannt; führe den dokumentierten Installationsbefehl ohne --upgrade aus'
		;;
	de:downgrade)
		_bs_lookup='Herabstufungen und Zurückrollen werden nicht unterstützt; Aktualisierungen gehen nur vorwärts ({1} < {2})'
		;;
	de:newer-release)
		_bs_lookup='die installierten Dateien konnten nicht anhand des signierten Releases überprüft werden. Installiere ein neueres Release.'
		;;
	de:version-compare)
		_bs_lookup='{1} lässt sich nicht mit {2} vergleichen; installiere die aktuelle Version neu'
		;;
	de:home-unset)
		_bs_lookup='HOME ist nicht gesetzt'
		;;
	de:macos-app)
		_bs_lookup='macOS nutzt journal.app; installiere es mit https://solstone.app/install.sh'
		;;
	de:os-name)
		_bs_lookup='os={1}'
		;;
	de:arch-name)
		_bs_lookup='arch={1}'
		;;
	de:prefix-not-dir)
		_bs_lookup='das ausgewählte Präfix ist kein echtes Verzeichnis; lass es unangetastet und wähle ein anderes --prefix'
		;;
	de:prefix-dot-segments)
		_bs_lookup='das ausgewählte Präfix enthält Punktsegmente; wähle ein kanonisches --prefix'
		;;
	de:prefix-unwritable)
		_bs_lookup='das ausgewählte Präfix konnte nicht angelegt werden; wähle ein beschreibbares --prefix'
		;;
	de:not-ours)
		_bs_lookup='{1}/current, {1}/versions oder {1}/install-receipt stammt nicht aus einer überprüften solstone-journal-Installation, daher wurde nichts geändert. Wenn welche von einer früheren Installation übrig sind, schiebe sie beiseite und führe diesen Befehl erneut aus; sonst wähle ein anderes --prefix'
		;;
	de:both-routes)
		_bs_lookup='Baumroute und Paketroute sind beide vorhanden; lass beide unangetastet und wähle eine'
		;;
	de:version-not-dir)
		_bs_lookup='der ausgewählte Versionspfad ist kein echtes Verzeichnis; lass ihn unangetastet und führe solstone journal setup aus'
		;;
	de:version-provenance)
		_bs_lookup='die ausgewählte Version hat eine unvollständige Provenienz; lass sie unangetastet und führe solstone journal setup aus'
		;;
	de:lane-receipt)
		_bs_lookup='der übernommene Baum hat keinen Lane-Beleg; führe erneut mit --lane release, staging oder dev aus'
		;;
	de:lock-stale)
		_bs_lookup='eine veraltete Routensperre konnte nicht entfernt werden; wenn kein install.sh läuft, entferne {1} und versuch es erneut'
		;;
	de:lock-acquired)
		_bs_lookup='eine andere Installationstransaktion hat {1} belegt; warte, bis sie fertig ist, und versuch es dann erneut'
		;;
	de:lock-held)
		_bs_lookup='{1} gehört vielleicht einer anderen Installationstransaktion; warte, bis sie fertig ist, oder, wenn kein install.sh läuft, entferne genau dieses Sperrverzeichnis und versuch es erneut'
		;;
	de:path-changed)
		_bs_lookup='der ausgewählte Versionspfad hat sich während der Installation geändert; versuch es erneut'
		;;
	de:path-changed-leave)
		_bs_lookup='der ausgewählte Versionspfad hat sich während der Installation geändert; lass ihn unangetastet und versuch es erneut'
		;;
	de:versions-changed)
		_bs_lookup='{1}/versions hat sich während der Installation geändert; versuch es erneut'
		;;
	de:unfinished-clear)
		_bs_lookup='eine unabgeschlossene frühere Installation konnte nicht aus {1}/versions entfernt werden; versuch es erneut'
		;;
	de:unknown-argument)
		_bs_lookup='unbekanntes Argument {1}'
		;;
	de:installer-outdated)
		_bs_lookup='dieses install.sh (Revision {1}) ist älter als die Mindestrevision des Installationsprogramms für das Release ({2}); hol das aktuelle Installationsprogramm: https://solstone.app/install.sh'
		;;
	de:flip-unrestored)
		_bs_lookup='das Umschalten des Links auf die aktuelle Version ist fehlgeschlagen; das vorherige Ziel konnte nicht wiederhergestellt werden; prüfe {1} und führe dann denselben install.sh-Befehl erneut aus'
		;;
	de:setup-unrestored)
		_bs_lookup='die Ersteinrichtung wurde vor der Änderung abgelehnt; das vorherige Ziel des Links auf die aktuelle Version konnte nicht wiederhergestellt werden; prüfe {1} und führe dann denselben install.sh-Befehl erneut aus'
		;;
	de:adopted-tree-hint)
		_bs_lookup='lass den vorhandenen Baum unangetastet und führe solstone journal setup aus; wenn es weiter abgelehnt wird, wähle ein anderes --prefix'
		;;
	de:floor-still-running)
		_bs_lookup='Die aktuelle Installation ist unangetastet und läuft weiter.'
		;;
	de:libc-undetermined)
		_bs_lookup='die glibc-Version konnte nicht ermittelt werden, und das journal braucht glibc 2.34 oder neuer. Nichts wurde geändert. Zum Beheben: führe das Installationsprogramm auf einem glibc-basierten linux wie Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 oder jedem neueren Release aus.'
		;;
	de:glibc-too-old)
		_bs_lookup='dieses System hat glibc {1}, und das journal braucht glibc 2.34 oder neuer. Nichts wurde geändert. Zum Beheben: wechsle zu einem Release, das sie enthält, wie Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 oder jedem neueren Release, und führe dann diesen Befehl erneut aus.'
		;;
	de:cxx-missing)
		_bs_lookup='libstdc++.so.6 wurde nicht gefunden, und das journal braucht die C++-Laufzeit von GCC 11. Nichts wurde geändert. Zum Beheben: installiere libstdc++6 (Debian, Ubuntu) oder libstdc++ (Fedora, RHEL) und führe dann diesen Befehl erneut aus.'
		;;
	de:cxx-too-old)
		_bs_lookup='die C++-Laufzeit auf diesem System (libstdc++.so.6) ist älter als GCC 11 (kein GLIBCXX_3.4.29), und das journal braucht GCC 11 oder neuer. Nichts wurde geändert. Zum Beheben: aktualisiere libstdc++6 (Debian, Ubuntu) oder libstdc++ (Fedora, RHEL) und führe dann diesen Befehl erneut aus.'
		;;
	de:libgomp-missing)
		_bs_lookup='libgomp.so.1 wurde nicht gefunden, und das journal braucht sie. Nichts wurde geändert. Zum Beheben: installiere libgomp1 (Debian, Ubuntu) oder libgomp (Fedora, RHEL) und führe dann diesen Befehl erneut aus.'
		;;
	de:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 wurde nicht gefunden, und das journal braucht sie. Nichts wurde geändert. Zum Beheben: installiere libgcc-s1 (Debian, Ubuntu) oder libgcc (Fedora, RHEL) und führe dann diesen Befehl erneut aus.'
		;;
	de:libz-missing)
		_bs_lookup='libz.so.1 fehlt; installiere diese Bibliothek'
		;;
	it:installed)
		_bs_lookup='installato {1} {2} in {3}'
		;;
	it:path-not-updated)
		_bs_lookup='PATH non aggiornato (--no-path)'
		;;
	it:path-updated)
		_bs_lookup='PATH aggiornato in {1}'
		;;
	it:use-terminal-file)
		_bs_lookup='per usare solstone in questo terminale: . {1}'
		;;
	it:new-terminals)
		_bs_lookup='i nuovi terminali trovano solstone. per usarlo in questo: . ~/.profile'
		;;
	it:use-terminal-profile)
		_bs_lookup='per usare solstone in questo terminale: . ~/.profile'
		;;
	it:then-version)
		_bs_lookup='poi: {1} --version'
		;;
	it:finish-browser)
		_bs_lookup='finisci la configurazione nel browser che si è appena aperto. se lo chiudi, esegui: solstone journal open /init'
		;;
	it:finish-command)
		_bs_lookup='finisci la configurazione: solstone journal open /init'
		;;
	it:browser-failed)
		_bs_lookup='non è stato possibile aprire il browser. esegui il comando qui sopra.'
		;;
	it:forward-ports)
		_bs_lookup='da un altro computer, inoltra le porte di journal tramite SSH:'
		;;
	it:replace-login)
		_bs_lookup='sostituisci YOUR_LOGIN e JOURNAL_COMPUTER con il login SSH e l'\''indirizzo di questo computer, e tieni aperto quel terminale.'
		;;
	it:print-url-init)
		_bs_lookup='poi esegui solstone journal open /init --print-url su questo computer e apri sull'\''altro computer, entro un minuto, il link che stampa.'
		;;
	it:next-app)
		_bs_lookup='poi: aggiungi l'\''app di solstone su questo computer.'
		;;
	it:after-setup-gui)
		_bs_lookup='dopo la configurazione, esegui solstone journal open /app/network/ e scegli abbina un dispositivo per creare il suo link di abbinamento.'
		;;
	it:after-setup-headless)
		_bs_lookup='dopo la configurazione, esegui solstone journal open /app/network/ --print-url su questo computer, apri il link sull'\''altro computer entro un minuto e scegli abbina un dispositivo per creare il suo link di abbinamento.'
		;;
	it:linux-app)
		_bs_lookup='configurazione dell'\''app linux: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	it:verified-installed)
		_bs_lookup='installato e verificato {1} {2} in {3}'
		;;
	it:prune-left)
		_bs_lookup='le versioni più vecchie sono state lasciate al loro posto: {1}'
		;;
	it:prune-one)
		_bs_lookup='rimossa 1 versione più vecchia; {1} e le due installate prima di essa restano'
		;;
	it:prune-many)
		_bs_lookup='rimosse {1} versioni più vecchie; {2} e le due installate prima di essa restano'
		;;
	it:prune-retained)
		_bs_lookup='conservate {1} directory di versione; current -> {2}'
		;;
	it:prune-retry)
		_bs_lookup='current è cambiato durante la rimozione delle versioni precedenti; riprova'
		;;
	it:models-unfinished)
		_bs_lookup='setup-failed: l'\''installazione del modello non è terminata; esegui {1}/bin/{2} install-models --variant auto, poi esegui di nuovo questo stesso comando install.sh per finire la configurazione'
		;;
	it:setup-refused)
		_bs_lookup='la configurazione ha rifiutato prima della modifica e la destinazione precedente di current è stata ripristinata; correggi il rifiuto, poi esegui di nuovo questo stesso comando install.sh'
		;;
	it:setup-pending)
		_bs_lookup='current resta sul candidato e la sua ricevuta segna la configurazione come in sospeso; esegui di nuovo questo stesso comando install.sh'
		;;
	it:receipt-pending)
		_bs_lookup='la configurazione è completata ma la sua ricevuta resta in sospeso; esegui di nuovo questo stesso comando install.sh'
		;;
	it:standalone-retired)
		_bs_lookup='per installare il journal, esegui: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. non è stato modificato nulla'
		;;
	it:package-route)
		_bs_lookup='questa installazione è gestita dal database dei pacchetti; esegui: {1}'
		;;
	it:upgrade-missing)
		_bs_lookup='non è stata rilevata nessuna via di journal installata; esegui il comando di installazione documentato senza --upgrade'
		;;
	it:downgrade)
		_bs_lookup='non sono supportati i passaggi a versioni precedenti né i ripristini; gli aggiornamenti vanno solo in avanti ({1} < {2})'
		;;
	it:newer-release)
		_bs_lookup='non è stato possibile verificare i file installati rispetto alla release firmata. Installa una release più recente.'
		;;
	it:version-compare)
		_bs_lookup='non è possibile confrontare {1} con {2}; reinstalla la versione corrente'
		;;
	it:home-unset)
		_bs_lookup='HOME non è impostata'
		;;
	it:macos-app)
		_bs_lookup='macos usa journal.app; installala con https://solstone.app/install.sh'
		;;
	it:os-name)
		_bs_lookup='os={1}'
		;;
	it:arch-name)
		_bs_lookup='arch={1}'
		;;
	it:prefix-not-dir)
		_bs_lookup='il prefisso scelto non è una directory reale; lascialo com'\''è e scegli un altro --prefix'
		;;
	it:prefix-dot-segments)
		_bs_lookup='il prefisso scelto contiene segmenti '\''.'\'' o '\''..'\''; scegli un --prefix canonico'
		;;
	it:prefix-unwritable)
		_bs_lookup='non è stato possibile creare il prefisso scelto; scegli un --prefix scrivibile'
		;;
	it:not-ours)
		_bs_lookup='{1}/current, {1}/versions o {1}/install-receipt non viene da un'\''installazione verificata di solstone-journal, quindi non è stato modificato nulla. Se alcuni restano da un'\''installazione precedente, spostali da parte ed esegui di nuovo questo comando; altrimenti scegli un --prefix diverso'
		;;
	it:both-routes)
		_bs_lookup='sono presenti sia la via ad albero sia quella a pacchetto; lasciale entrambe come sono e scegline una'
		;;
	it:version-not-dir)
		_bs_lookup='il percorso della versione scelta non è una directory reale; lascialo com'\''è ed esegui solstone journal setup'
		;;
	it:version-provenance)
		_bs_lookup='la versione scelta ha una provenienza incompleta; lasciala com'\''è ed esegui solstone journal setup'
		;;
	it:lane-receipt)
		_bs_lookup='l'\''albero preso in carico non ha una ricevuta del canale; esegui di nuovo con --lane release, staging o dev'
		;;
	it:lock-stale)
		_bs_lookup='non è stato possibile rimuovere un blocco della via obsoleto; se nessun install.sh è in esecuzione, rimuovi {1} e riprova'
		;;
	it:lock-acquired)
		_bs_lookup='un'\''altra transazione di installazione ha acquisito {1}; aspetta che finisca, poi riprova'
		;;
	it:lock-held)
		_bs_lookup='un'\''altra transazione di installazione potrebbe avere {1}; aspetta che finisca oppure, se nessun install.sh è in esecuzione, rimuovi proprio quella directory del blocco e riprova'
		;;
	it:path-changed)
		_bs_lookup='il percorso della versione scelta è cambiato durante l'\''installazione; riprova'
		;;
	it:path-changed-leave)
		_bs_lookup='il percorso della versione scelta è cambiato durante l'\''installazione; lascialo com'\''è e riprova'
		;;
	it:versions-changed)
		_bs_lookup='{1}/versions è cambiato durante l'\''installazione; riprova'
		;;
	it:unfinished-clear)
		_bs_lookup='non è stato possibile rimuovere un'\''installazione precedente non completata da {1}/versions; riprova'
		;;
	it:unknown-argument)
		_bs_lookup='argomento sconosciuto {1}'
		;;
	it:installer-outdated)
		_bs_lookup='questo install.sh (revisione {1}) è più vecchio della revisione minima del programma di installazione della release ({2}); prendi il programma di installazione attuale: https://solstone.app/install.sh'
		;;
	it:flip-unrestored)
		_bs_lookup='il cambio del link current non è riuscito; non è stato possibile ripristinare la destinazione precedente di current; controlla {1}, poi esegui di nuovo questo stesso comando install.sh'
		;;
	it:setup-unrestored)
		_bs_lookup='la configurazione ha rifiutato prima della modifica; non è stato possibile ripristinare la destinazione precedente di current; controlla {1}, poi esegui di nuovo questo stesso comando install.sh'
		;;
	it:adopted-tree-hint)
		_bs_lookup='lascia l'\''albero esistente com'\''è ed esegui solstone journal setup; se resta rifiutato, scegli un --prefix diverso'
		;;
	it:floor-still-running)
		_bs_lookup='L'\''installazione corrente non è stata toccata e continua a funzionare.'
		;;
	it:libc-undetermined)
		_bs_lookup='non è stato possibile determinare la versione di glibc, e il journal richiede glibc 2.34 o successivo. Non è stato modificato nulla. Per correggere: esegui il programma di installazione su un linux basato su glibc come Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 o qualsiasi release più recente.'
		;;
	it:glibc-too-old)
		_bs_lookup='questo sistema ha glibc {1}, e il journal richiede glibc 2.34 o successivo. Non è stato modificato nulla. Per correggere: passa a una release che lo include, come Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 o qualsiasi release più recente, poi esegui di nuovo questo comando.'
		;;
	it:cxx-missing)
		_bs_lookup='libstdc++.so.6 non è stato trovato, e il journal richiede il runtime C++ di GCC 11. Non è stato modificato nulla. Per correggere: installa libstdc++6 (Debian, Ubuntu) o libstdc++ (Fedora, RHEL), poi esegui di nuovo questo comando.'
		;;
	it:cxx-too-old)
		_bs_lookup='il runtime C++ su questo sistema (libstdc++.so.6) è più vecchio di GCC 11 (senza GLIBCXX_3.4.29), e il journal richiede GCC 11 o successivo. Non è stato modificato nulla. Per correggere: aggiorna libstdc++6 (Debian, Ubuntu) o libstdc++ (Fedora, RHEL), poi esegui di nuovo questo comando.'
		;;
	it:libgomp-missing)
		_bs_lookup='libgomp.so.1 non è stato trovato, e il journal lo richiede. Non è stato modificato nulla. Per correggere: installa libgomp1 (Debian, Ubuntu) o libgomp (Fedora, RHEL), poi esegui di nuovo questo comando.'
		;;
	it:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 non è stato trovato, e il journal lo richiede. Non è stato modificato nulla. Per correggere: installa libgcc-s1 (Debian, Ubuntu) o libgcc (Fedora, RHEL), poi esegui di nuovo questo comando.'
		;;
	it:libz-missing)
		_bs_lookup='libz.so.1 manca; installa quella libreria'
		;;
	te:installed)
		_bs_lookup='{1} {2}, {3} వద్ద ఇన్‌స్టాల్ అయింది'
		;;
	te:path-not-updated)
		_bs_lookup='PATH అప్‌డేట్ కాలేదు (--no-path)'
		;;
	te:path-updated)
		_bs_lookup='PATH {1} లో అప్‌డేట్ అయింది'
		;;
	te:use-terminal-file)
		_bs_lookup='ఈ టర్మినల్‌లో solstone వాడటానికి: . {1}'
		;;
	te:new-terminals)
		_bs_lookup='కొత్త టర్మినల్‌లు solstone ను కనుగొంటాయి. ఈ టర్మినల్‌లో వాడటానికి: . ~/.profile'
		;;
	te:use-terminal-profile)
		_bs_lookup='ఈ టర్మినల్‌లో solstone వాడటానికి: . ~/.profile'
		;;
	te:then-version)
		_bs_lookup='తర్వాత: {1} --version'
		;;
	te:finish-browser)
		_bs_lookup='ఇప్పుడే తెరిచిన బ్రౌజర్‌లో సెటప్ పూర్తి చేయండి. దాన్ని మూసివేస్తే, నడపండి: solstone journal open /init'
		;;
	te:finish-command)
		_bs_lookup='సెటప్ పూర్తి చేయండి: solstone journal open /init'
		;;
	te:browser-failed)
		_bs_lookup='బ్రౌజర్ తెరవలేకపోయింది. పైన ఉన్న కమాండ్ నడపండి.'
		;;
	te:forward-ports)
		_bs_lookup='మరో కంప్యూటర్ నుండి, journal పోర్ట్‌లను SSH మీదుగా ఫార్వర్డ్ చేయండి:'
		;;
	te:replace-login)
		_bs_lookup='YOUR_LOGIN, JOURNAL_COMPUTER స్థానాల్లో ఈ కంప్యూటర్ SSH లాగిన్ పేరు, చిరునామా పెట్టండి. ఆ టర్మినల్‌ను తెరిచి ఉంచండి.'
		;;
	te:print-url-init)
		_bs_lookup='తర్వాత ఈ కంప్యూటర్‌లో solstone journal open /init --print-url నడపండి. కమాండ్ చూపించే లింక్‌ను ఒక నిమిషంలోపు మరో కంప్యూటర్‌లో తెరవండి.'
		;;
	te:next-app)
		_bs_lookup='తర్వాత: ఈ కంప్యూటర్‌లో solstone యాప్‌ను చేర్చండి'
		;;
	te:after-setup-gui)
		_bs_lookup='సెటప్ తర్వాత solstone journal open /app/network/ నడపండి. పెయిరింగ్ లింక్ సృష్టించడానికి "ఒక పరికరాన్ని పెయిరింగ్ చేయండి" ఎంచుకోండి.'
		;;
	te:after-setup-headless)
		_bs_lookup='సెటప్ తర్వాత ఈ కంప్యూటర్‌లో solstone journal open /app/network/ --print-url నడపండి. ఒక నిమిషంలో మరో కంప్యూటర్‌లో లింక్ తెరిచి, పెయిరింగ్ లింక్ సృష్టించడానికి "ఒక పరికరాన్ని పెయిరింగ్ చేయండి" ఎంచుకోండి.'
		;;
	te:linux-app)
		_bs_lookup='linux యాప్ సెటప్: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	te:verified-installed)
		_bs_lookup='{1} {2}, {3} వద్ద ధృవీకరించి ఇన్‌స్టాల్ అయింది'
		;;
	te:prune-left)
		_bs_lookup='పాత వెర్షన్‌లు అలాగే ఉంచబడ్డాయి: {1}'
		;;
	te:prune-one)
		_bs_lookup='1 పాత వెర్షన్ తీసివేయబడింది; {1} మరియు దానికి ముందు ఇన్‌స్టాల్ అయిన రెండు ఉంటాయి'
		;;
	te:prune-many)
		_bs_lookup='{1} పాత వెర్షన్‌లు తీసివేయబడ్డాయి; {2} మరియు దానికి ముందు ఇన్‌స్టాల్ అయిన రెండు ఉంటాయి'
		;;
	te:prune-retained)
		_bs_lookup='{1} వెర్షన్ డైరెక్టరీలు ఉంచబడ్డాయి; current -> {2}'
		;;
	te:prune-retry)
		_bs_lookup='పాత వెర్షన్‌లు తీసేటప్పుడు current మారింది; మళ్ళీ ప్రయత్నించండి'
		;;
	te:models-unfinished)
		_bs_lookup='setup-failed: మోడల్ ఇన్‌స్టాల్ పూర్తి కాలేదు; {1}/bin/{2} install-models --variant auto నడపండి, తర్వాత సెటప్ పూర్తి చేయడానికి ఇదే install.sh కమాండ్‌ను మళ్ళీ నడపండి'
		;;
	te:setup-refused)
		_bs_lookup='సెటప్ మార్పుకు ముందు తిరస్కరించింది, మునుపటి current లక్ష్యం తిరిగి పెట్టబడింది; తిరస్కారాన్ని సరిదిద్ది, ఇదే install.sh కమాండ్‌ను మళ్ళీ నడపండి'
		;;
	te:setup-pending)
		_bs_lookup='current అభ్యర్థిపైనే ఉంది, దాని రిసీప్ట్ సెటప్‌ను పెండింగ్‌గా గుర్తించింది; ఇదే install.sh కమాండ్‌ను మళ్ళీ నడపండి'
		;;
	te:receipt-pending)
		_bs_lookup='సెటప్ పూర్తయింది, కానీ దాని రిసీప్ట్ ఇంకా పెండింగ్‌లో ఉంది; ఇదే install.sh కమాండ్‌ను మళ్ళీ నడపండి'
		;;
	te:standalone-retired)
		_bs_lookup='journal ను ఇన్‌స్టాల్ చేయడానికి, నడపండి: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. ఏమీ మార్చబడలేదు'
		;;
	te:package-route)
		_bs_lookup='ఈ ఇన్‌స్టాల్ ప్యాకేజీ డేటాబేస్ యాజమాన్యంలో ఉంది; నడపండి: {1}'
		;;
	te:upgrade-missing)
		_bs_lookup='ఇన్‌స్టాల్ అయిన journal మార్గం కనబడలేదు; --upgrade లేకుండా డాక్యుమెంట్ చేసిన ఇన్‌స్టాల్ కమాండ్‌ను నడపండి'
		;;
	te:downgrade)
		_bs_lookup='డౌన్‌గ్రేడ్‌లు, రోల్‌బ్యాక్‌లకు మద్దతు లేదు; అప్‌డేట్‌లు ముందుకు మాత్రమే వెళ్తాయి ({1} < {2})'
		;;
	te:newer-release)
		_bs_lookup='ఇన్‌స్టాల్ అయిన ఫైల్స్‌ను సంతకం చేసిన రిలీజ్‌తో ధృవీకరించలేకపోయింది. కొత్త రిలీజ్ ఇన్‌స్టాల్ చేయండి.'
		;;
	te:version-compare)
		_bs_lookup='{1} ను {2} తో పోల్చలేం; ప్రస్తుత వెర్షన్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి'
		;;
	te:home-unset)
		_bs_lookup='HOME సెట్ కాలేదు'
		;;
	te:macos-app)
		_bs_lookup='macos journal.app వాడుతుంది; దీనితో ఇన్‌స్టాల్ చేయండి: https://solstone.app/install.sh'
		;;
	te:os-name)
		_bs_lookup='os={1}'
		;;
	te:arch-name)
		_bs_lookup='arch={1}'
		;;
	te:prefix-not-dir)
		_bs_lookup='ఎంచుకున్న ప్రిఫిక్స్ నిజమైన డైరెక్టరీ కాదు; దాన్ని అలాగే వదిలి, మరో --prefix ఎంచుకోండి'
		;;
	te:prefix-dot-segments)
		_bs_lookup='ఎంచుకున్న ప్రిఫిక్స్‌లో డాట్ సెగ్మెంట్‌లు ఉన్నాయి; కానానికల్ --prefix ఎంచుకోండి'
		;;
	te:prefix-unwritable)
		_bs_lookup='ఎంచుకున్న ప్రిఫిక్స్‌ను సృష్టించలేకపోయింది; రాయదగిన --prefix ఎంచుకోండి'
		;;
	te:not-ours)
		_bs_lookup='{1}/current, {1}/versions లేదా {1}/install-receipt ధృవీకరించిన solstone-journal ఇన్‌స్టాల్ నుండి కాదు, కాబట్టి ఏమీ మార్చబడలేదు. అవి మునుపటి ఇన్‌స్టాల్ నుండి మిగిలి ఉంటే, వాటిని పక్కకు జరపండి, ఈ కమాండ్‌ను మళ్ళీ నడపండి; లేకపోతే మరో --prefix ఎంచుకోండి'
		;;
	te:both-routes)
		_bs_lookup='ట్రీ మార్గం, ప్యాకేజీ మార్గం రెండూ ఉన్నాయి; రెండింటినీ అలాగే వదిలి ఒకటి ఎంచుకోండి'
		;;
	te:version-not-dir)
		_bs_lookup='ఎంచుకున్న వెర్షన్ పాత్ నిజమైన డైరెక్టరీ కాదు; దాన్ని అలాగే వదిలి solstone journal setup నడపండి'
		;;
	te:version-provenance)
		_bs_lookup='ఎంచుకున్న వెర్షన్ ప్రొవెనెన్స్ పూర్తి కాదు; దాన్ని అలాగే వదిలి solstone journal setup నడపండి'
		;;
	te:lane-receipt)
		_bs_lookup='స్వీకరించిన ట్రీకి లేన్ రిసీప్ట్ లేదు; --lane release, staging, లేదా dev తో మళ్ళీ నడపండి'
		;;
	te:lock-stale)
		_bs_lookup='పాత మార్గం లాక్‌ను తీసివేయలేకపోయింది; install.sh ఏదీ నడవకపోతే, {1} తీసివేసి మళ్ళీ ప్రయత్నించండి'
		;;
	te:lock-acquired)
		_bs_lookup='మరో ఇన్‌స్టాల్ లావాదేవీ {1} ను తీసుకుంది; అది పూర్తయ్యే వరకు వేచి, మళ్ళీ ప్రయత్నించండి'
		;;
	te:lock-held)
		_bs_lookup='మరో ఇన్‌స్టాల్ లావాదేవీ {1} ను కలిగి ఉండవచ్చు; అది పూర్తయ్యే వరకు వేచి ఉండండి, లేదా install.sh ఏదీ నడవకపోతే అదే లాక్ డైరెక్టరీని తీసివేసి మళ్ళీ ప్రయత్నించండి'
		;;
	te:path-changed)
		_bs_lookup='ఇన్‌స్టాల్ సమయంలో ఎంచుకున్న వెర్షన్ పాత్ మారింది; మళ్ళీ ప్రయత్నించండి'
		;;
	te:path-changed-leave)
		_bs_lookup='ఇన్‌స్టాల్ సమయంలో ఎంచుకున్న వెర్షన్ పాత్ మారింది; దాన్ని అలాగే వదిలి మళ్ళీ ప్రయత్నించండి'
		;;
	te:versions-changed)
		_bs_lookup='ఇన్‌స్టాల్ సమయంలో {1}/versions మారింది; మళ్ళీ ప్రయత్నించండి'
		;;
	te:unfinished-clear)
		_bs_lookup='{1}/versions నుండి పూర్తి కాని మునుపటి ఇన్‌స్టాల్‌ను తీసివేయలేకపోయింది; మళ్ళీ ప్రయత్నించండి'
		;;
	te:unknown-argument)
		_bs_lookup='తెలియని ఆర్గ్యుమెంట్: {1}'
		;;
	te:installer-outdated)
		_bs_lookup='ఈ install.sh (రివిజన్ {1}) రిలీజ్ యొక్క కనిష్ఠ ఇన్‌స్టాలర్ రివిజన్ ({2}) కంటే పాతది; ప్రస్తుత ఇన్‌స్టాలర్‌ను తెచ్చుకోండి: https://solstone.app/install.sh'
		;;
	te:flip-unrestored)
		_bs_lookup='current ఫ్లిప్ విఫలమైంది; మునుపటి current లక్ష్యాన్ని తిరిగి పెట్టలేకపోయింది; {1} ను పరిశీలించండి, తర్వాత ఇదే install.sh కమాండ్‌ను మళ్ళీ నడపండి'
		;;
	te:setup-unrestored)
		_bs_lookup='సెటప్ మార్పుకు ముందు తిరస్కరించింది; మునుపటి current లక్ష్యాన్ని తిరిగి పెట్టలేకపోయింది; {1} ను పరిశీలించండి, తర్వాత ఇదే install.sh కమాండ్‌ను మళ్ళీ నడపండి'
		;;
	te:adopted-tree-hint)
		_bs_lookup='ఉన్న ట్రీని అలాగే వదిలి solstone journal setup నడపండి; అది తిరస్కరించబడుతూనే ఉంటే, మరో --prefix ఎంచుకోండి'
		;;
	te:floor-still-running)
		_bs_lookup='ప్రస్తుత ఇన్‌స్టాల్ అలాగే ఉంది, నడుస్తూనే ఉంది.'
		;;
	te:libc-undetermined)
		_bs_lookup='glibc వెర్షన్ తెలుసుకోలేకపోయింది, journal కు glibc 2.34 లేదా ఆ తర్వాతిది అవసరం. ఏమీ మార్చబడలేదు. సరిచేయడానికి: glibc ఆధారిత linux లో ఇన్‌స్టాలర్‌ను నడపండి, ఉదాహరణకు Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 లేదా ఆ తర్వాతి ఏ రిలీజ్ అయినా.'
		;;
	te:glibc-too-old)
		_bs_lookup='ఈ సిస్టమ్‌లో glibc {1} ఉంది, journal కు glibc 2.34 లేదా ఆ తర్వాతిది అవసరం. ఏమీ మార్చబడలేదు. సరిచేయడానికి: అది ఉన్న రిలీజ్‌కు వెళ్లండి, ఉదాహరణకు Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 లేదా ఆ తర్వాతి ఏ రిలీజ్ అయినా, తర్వాత ఈ కమాండ్‌ను మళ్ళీ నడపండి.'
		;;
	te:cxx-missing)
		_bs_lookup='libstdc++.so.6 కనబడలేదు, journal కు GCC 11 C++ రన్‌టైమ్ అవసరం. ఏమీ మార్చబడలేదు. సరిచేయడానికి: libstdc++6 (Debian, Ubuntu) లేదా libstdc++ (Fedora, RHEL) ఇన్‌స్టాల్ చేసి, ఈ కమాండ్‌ను మళ్ళీ నడపండి.'
		;;
	te:cxx-too-old)
		_bs_lookup='ఈ సిస్టమ్‌లోని C++ రన్‌టైమ్ (libstdc++.so.6) GCC 11 కంటే పాతది (GLIBCXX_3.4.29 లేదు), journal కు GCC 11 లేదా ఆ తర్వాతిది అవసరం. ఏమీ మార్చబడలేదు. సరిచేయడానికి: libstdc++6 (Debian, Ubuntu) లేదా libstdc++ (Fedora, RHEL) అప్‌డేట్ చేసి, ఈ కమాండ్‌ను మళ్ళీ నడపండి.'
		;;
	te:libgomp-missing)
		_bs_lookup='libgomp.so.1 కనబడలేదు, journal కు అది అవసరం. ఏమీ మార్చబడలేదు. సరిచేయడానికి: libgomp1 (Debian, Ubuntu) లేదా libgomp (Fedora, RHEL) ఇన్‌స్టాల్ చేసి, ఈ కమాండ్‌ను మళ్ళీ నడపండి.'
		;;
	te:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 కనబడలేదు, journal కు అది అవసరం. ఏమీ మార్చబడలేదు. సరిచేయడానికి: libgcc-s1 (Debian, Ubuntu) లేదా libgcc (Fedora, RHEL) ఇన్‌స్టాల్ చేసి, ఈ కమాండ్‌ను మళ్ళీ నడపండి.'
		;;
	te:libz-missing)
		_bs_lookup='libz.so.1 లేదు; ఆ లైబ్రరీని ఇన్‌స్టాల్ చేయండి'
		;;
	th:installed)
		_bs_lookup='ติดตั้ง {1} {2} ไว้ที่ {3}'
		;;
	th:path-not-updated)
		_bs_lookup='ไม่ได้อัปเดต PATH (--no-path)'
		;;
	th:path-updated)
		_bs_lookup='อัปเดต PATH ใน {1} แล้ว'
		;;
	th:use-terminal-file)
		_bs_lookup='ใช้ solstone ในเทอร์มินัลนี้: . {1}'
		;;
	th:new-terminals)
		_bs_lookup='เทอร์มินัลใหม่จะพบ solstone หากต้องการใช้ในเทอร์มินัลนี้: . ~/.profile'
		;;
	th:use-terminal-profile)
		_bs_lookup='ใช้ solstone ในเทอร์มินัลนี้: . ~/.profile'
		;;
	th:then-version)
		_bs_lookup='จากนั้น: {1} --version'
		;;
	th:finish-browser)
		_bs_lookup='ตั้งค่าให้เสร็จในเบราว์เซอร์ที่เพิ่งเปิดขึ้นมา หากปิดไปแล้ว ให้รัน: solstone journal open /init'
		;;
	th:finish-command)
		_bs_lookup='ตั้งค่าให้เสร็จ: solstone journal open /init'
		;;
	th:browser-failed)
		_bs_lookup='เปิดเบราว์เซอร์ไม่ได้ ให้รันคำสั่งด้านบน'
		;;
	th:forward-ports)
		_bs_lookup='จากอีกเครื่องหนึ่ง ให้ส่งต่อพอร์ตของ journal ผ่าน SSH:'
		;;
	th:replace-login)
		_bs_lookup='แทนที่ YOUR_LOGIN และ JOURNAL_COMPUTER ด้วยข้อมูลเข้าสู่ระบบ SSH และที่อยู่ของเครื่องนี้ แล้วเปิดเทอร์มินัลนั้นค้างไว้'
		;;
	th:print-url-init)
		_bs_lookup='จากนั้นรัน solstone journal open /init --print-url บนเครื่องนี้ แล้วเปิดลิงก์ที่แสดงบนอีกเครื่องภายใน 1 นาที'
		;;
	th:next-app)
		_bs_lookup='ต่อไป: เพิ่มแอป solstone บนเครื่องนี้'
		;;
	th:after-setup-gui)
		_bs_lookup='หลังตั้งค่า ให้รัน solstone journal open /app/network/ แล้วเลือก "จับคู่อุปกรณ์" เพื่อสร้างลิงก์จับคู่'
		;;
	th:after-setup-headless)
		_bs_lookup='หลังตั้งค่า ให้รัน solstone journal open /app/network/ --print-url บนเครื่องนี้ เปิดลิงก์บนอีกเครื่องภายใน 1 นาที แล้วเลือก "จับคู่อุปกรณ์" เพื่อสร้างลิงก์จับคู่'
		;;
	th:linux-app)
		_bs_lookup='การตั้งค่าแอป linux: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	th:verified-installed)
		_bs_lookup='ยืนยันแล้วว่าติดตั้ง {1} {2} ไว้ที่ {3}'
		;;
	th:prune-left)
		_bs_lookup='คงเวอร์ชันที่เก่ากว่าไว้ที่เดิม: {1}'
		;;
	th:prune-one)
		_bs_lookup='นำเวอร์ชันที่เก่ากว่าออก 1 รายการ ส่วน {1} และสองรายการที่ติดตั้งก่อนหน้านั้นยังคงอยู่'
		;;
	th:prune-many)
		_bs_lookup='นำเวอร์ชันที่เก่ากว่าออก {1} รายการ ส่วน {2} และสองรายการที่ติดตั้งก่อนหน้านั้นยังคงอยู่'
		;;
	th:prune-retained)
		_bs_lookup='เก็บไดเรกทอรีเวอร์ชันไว้ {1} รายการ current -> {2}'
		;;
	th:prune-retry)
		_bs_lookup='current เปลี่ยนระหว่างลบเวอร์ชันเก่า ให้ลองอีกครั้ง'
		;;
	th:models-unfinished)
		_bs_lookup='setup-failed: ติดตั้งโมเดลไม่เสร็จ ให้รัน {1}/bin/{2} install-models --variant auto แล้วรันคำสั่ง install.sh เดิมอีกครั้งเพื่อตั้งค่าให้เสร็จ'
		;;
	th:setup-refused)
		_bs_lookup='ตั้งค่าถูกปฏิเสธก่อนมีการเปลี่ยนแปลง และกู้เป้าหมายปัจจุบันก่อนหน้ากลับมาแล้ว ให้แก้สาเหตุที่ถูกปฏิเสธ แล้วรันคำสั่ง install.sh เดิมอีกครั้ง'
		;;
	th:setup-pending)
		_bs_lookup='ตัวชี้รุ่นปัจจุบันยังอยู่ที่ตัวเลือก และหลักฐานการติดตั้งระบุว่าการตั้งค่ายังรอดำเนินการ ให้รันคำสั่ง install.sh เดิมอีกครั้ง'
		;;
	th:receipt-pending)
		_bs_lookup='ตั้งค่าเสร็จแล้ว แต่หลักฐานการติดตั้งยังรอดำเนินการ ให้รันคำสั่ง install.sh เดิมอีกครั้ง'
		;;
	th:standalone-retired)
		_bs_lookup='หากต้องการติดตั้ง journal ให้รัน: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1} ไม่มีการเปลี่ยนแปลงใด ๆ'
		;;
	th:package-route)
		_bs_lookup='ฐานข้อมูลแพ็กเกจเป็นเจ้าของการติดตั้งนี้ ให้รัน: {1}'
		;;
	th:upgrade-missing)
		_bs_lookup='ไม่พบช่องทางของ journal ที่ติดตั้งไว้ ให้รันคำสั่งติดตั้งตามเอกสารโดยไม่ใส่ --upgrade'
		;;
	th:downgrade)
		_bs_lookup='ไม่รองรับการดาวน์เกรดและการย้อนกลับ อัปเดตไปข้างหน้าเท่านั้น ({1} < {2})'
		;;
	th:newer-release)
		_bs_lookup='ยืนยันไฟล์ที่ติดตั้งแล้วกับรุ่นที่ลงลายเซ็นไว้ไม่ได้ ให้ติดตั้งรุ่นที่ใหม่กว่า'
		;;
	th:version-compare)
		_bs_lookup='เทียบ {1} กับ {2} ไม่ได้ ให้ติดตั้งเวอร์ชันปัจจุบันอีกครั้ง'
		;;
	th:home-unset)
		_bs_lookup='ไม่ได้กำหนด HOME'
		;;
	th:macos-app)
		_bs_lookup='macos ใช้ journal.app ให้ติดตั้งด้วย https://solstone.app/install.sh'
		;;
	th:os-name)
		_bs_lookup='os={1}'
		;;
	th:arch-name)
		_bs_lookup='arch={1}'
		;;
	th:prefix-not-dir)
		_bs_lookup='พาธนำหน้าการติดตั้งที่เลือกไม่ใช่ไดเรกทอรีจริง ให้ปล่อยไว้ตามเดิม แล้วเลือก --prefix อื่น'
		;;
	th:prefix-dot-segments)
		_bs_lookup='พาธนำหน้าการติดตั้งที่เลือกมีส่วน . หรือ .. ให้เลือก --prefix ที่เป็นพาธมาตรฐาน'
		;;
	th:prefix-unwritable)
		_bs_lookup='สร้างพาธนำหน้าการติดตั้งที่เลือกไม่ได้ ให้เลือก --prefix ที่เขียนได้'
		;;
	th:not-ours)
		_bs_lookup='{1}/current, {1}/versions หรือ {1}/install-receipt ไม่ได้มาจากการติดตั้ง solstone-journal ที่ยืนยันแล้ว จึงไม่มีการเปลี่ยนแปลงใด ๆ หากรายการใดเหลือจากการติดตั้งก่อนหน้า ให้ย้ายออกไปไว้ต่างหากแล้วรันคำสั่งนี้อีกครั้ง ไม่เช่นนั้นให้เลือก --prefix อื่น'
		;;
	th:both-routes)
		_bs_lookup='มีทั้งช่องทางติดตั้งตามโครงสร้างไดเรกทอรีและช่องทางติดตั้งแบบแพ็กเกจ ให้ปล่อยทั้งสองไว้ตามเดิม แล้วเลือกอย่างใดอย่างหนึ่ง'
		;;
	th:version-not-dir)
		_bs_lookup='พาธเวอร์ชันที่เลือกไม่ใช่ไดเรกทอรีจริง ให้ปล่อยไว้ตามเดิมแล้วรัน solstone journal setup'
		;;
	th:version-provenance)
		_bs_lookup='เวอร์ชันที่เลือกมีข้อมูลที่มาไม่ครบ ให้ปล่อยไว้ตามเดิมแล้วรัน solstone journal setup'
		;;
	th:lane-receipt)
		_bs_lookup='โครงสร้างไดเรกทอรีที่รับช่วงมาไม่มีหลักฐานช่องทาง ให้รันอีกครั้งพร้อม --lane release, staging หรือ dev'
		;;
	th:lock-stale)
		_bs_lookup='นำล็อกช่องทางที่ค้างอยู่ออกไม่ได้ หากไม่มี install.sh กำลังทำงานอยู่ ให้นำ {1} ออกแล้วลองอีกครั้ง'
		;;
	th:lock-acquired)
		_bs_lookup='ธุรกรรมการติดตั้งอื่นได้รับ {1} แล้ว ให้รอจนเสร็จแล้วลองอีกครั้ง'
		;;
	th:lock-held)
		_bs_lookup='ธุรกรรมการติดตั้งอื่นอาจเป็นเจ้าของ {1} ให้รอจนเสร็จ หรือหากไม่มี install.sh กำลังทำงานอยู่ ให้นำไดเรกทอรีล็อกนั้นออกตามตำแหน่งนั้นแล้วลองอีกครั้ง'
		;;
	th:path-changed)
		_bs_lookup='พาธเวอร์ชันที่เลือกเปลี่ยนระหว่างติดตั้ง ให้ลองอีกครั้ง'
		;;
	th:path-changed-leave)
		_bs_lookup='พาธเวอร์ชันที่เลือกเปลี่ยนระหว่างติดตั้ง ให้ปล่อยไว้ตามเดิมแล้วลองอีกครั้ง'
		;;
	th:versions-changed)
		_bs_lookup='{1}/versions เปลี่ยนระหว่างติดตั้ง ให้ลองอีกครั้ง'
		;;
	th:unfinished-clear)
		_bs_lookup='ล้างการติดตั้งก่อนหน้าที่ไม่เสร็จออกจาก {1}/versions ไม่ได้ ให้ลองอีกครั้ง'
		;;
	th:unknown-argument)
		_bs_lookup='ไม่รู้จักอาร์กิวเมนต์: {1}'
		;;
	th:installer-outdated)
		_bs_lookup='install.sh นี้ (รุ่น {1}) เก่ากว่ารุ่นต่ำสุดของตัวติดตั้งของรุ่นที่เผยแพร่ ({2}) ให้ใช้ตัวติดตั้งปัจจุบัน: https://solstone.app/install.sh'
		;;
	th:flip-unrestored)
		_bs_lookup='สลับเป้าหมายปัจจุบันไม่สำเร็จ กู้เป้าหมายปัจจุบันก่อนหน้าไม่ได้ ให้ตรวจ {1} แล้วรันคำสั่ง install.sh เดิมอีกครั้ง'
		;;
	th:setup-unrestored)
		_bs_lookup='ตั้งค่าถูกปฏิเสธก่อนมีการเปลี่ยนแปลง กู้เป้าหมายปัจจุบันก่อนหน้าไม่ได้ ให้ตรวจ {1} แล้วรันคำสั่ง install.sh เดิมอีกครั้ง'
		;;
	th:adopted-tree-hint)
		_bs_lookup='ปล่อยโครงสร้างไดเรกทอรีที่มีอยู่ไว้ตามเดิม แล้วรัน solstone journal setup หากยังถูกปฏิเสธ ให้เลือก --prefix อื่น'
		;;
	th:floor-still-running)
		_bs_lookup='การติดตั้งปัจจุบันไม่ถูกเปลี่ยนแปลง และยังทำงานอยู่'
		;;
	th:libc-undetermined)
		_bs_lookup='ระบุเวอร์ชัน glibc ไม่ได้ และ journal ต้องใช้ glibc 2.34 ขึ้นไป ไม่มีการเปลี่ยนแปลงใด ๆ วิธีแก้: รันตัวติดตั้งบน linux ที่ใช้ glibc เช่น Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 หรือรุ่นที่ใหม่กว่า'
		;;
	th:glibc-too-old)
		_bs_lookup='ระบบนี้มี glibc {1} และ journal ต้องใช้ glibc 2.34 ขึ้นไป ไม่มีการเปลี่ยนแปลงใด ๆ วิธีแก้: ย้ายไปรุ่นที่มี glibc 2.34 ขึ้นไป เช่น Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 หรือรุ่นที่ใหม่กว่า แล้วรันคำสั่งนี้อีกครั้ง'
		;;
	th:cxx-missing)
		_bs_lookup='ไม่พบ libstdc++.so.6 และ journal ต้องใช้รันไทม์ C++ ของ GCC 11 ไม่มีการเปลี่ยนแปลงใด ๆ วิธีแก้: ติดตั้ง libstdc++6 (Debian, Ubuntu) หรือ libstdc++ (Fedora, RHEL) แล้วรันคำสั่งนี้อีกครั้ง'
		;;
	th:cxx-too-old)
		_bs_lookup='รันไทม์ C++ บนระบบนี้ (libstdc++.so.6) เก่ากว่า GCC 11 (ไม่มี GLIBCXX_3.4.29) และ journal ต้องใช้ GCC 11 ขึ้นไป ไม่มีการเปลี่ยนแปลงใด ๆ วิธีแก้: อัปเดต libstdc++6 (Debian, Ubuntu) หรือ libstdc++ (Fedora, RHEL) แล้วรันคำสั่งนี้อีกครั้ง'
		;;
	th:libgomp-missing)
		_bs_lookup='ไม่พบ libgomp.so.1 และ journal ต้องใช้ไลบรารีนี้ ไม่มีการเปลี่ยนแปลงใด ๆ วิธีแก้: ติดตั้ง libgomp1 (Debian, Ubuntu) หรือ libgomp (Fedora, RHEL) แล้วรันคำสั่งนี้อีกครั้ง'
		;;
	th:libgcc-missing)
		_bs_lookup='ไม่พบ libgcc_s.so.1 และ journal ต้องใช้ไลบรารีนี้ ไม่มีการเปลี่ยนแปลงใด ๆ วิธีแก้: ติดตั้ง libgcc-s1 (Debian, Ubuntu) หรือ libgcc (Fedora, RHEL) แล้วรันคำสั่งนี้อีกครั้ง'
		;;
	th:libz-missing)
		_bs_lookup='ขาด libz.so.1 ให้ติดตั้งไลบรารีนั้น'
		;;
	hi:installed)
		_bs_lookup='{1} {2} {3} पर इंस्टॉल हुआ'
		;;
	hi:path-not-updated)
		_bs_lookup='PATH अपडेट नहीं हुआ (--no-path)'
		;;
	hi:path-updated)
		_bs_lookup='PATH {1} में अपडेट हुआ'
		;;
	hi:use-terminal-file)
		_bs_lookup='इस टर्मिनल में solstone इस्तेमाल करने के लिए: . {1}'
		;;
	hi:new-terminals)
		_bs_lookup='नए टर्मिनल solstone ढूँढ़ लेते हैं। इस टर्मिनल में इस्तेमाल करने के लिए: . ~/.profile'
		;;
	hi:use-terminal-profile)
		_bs_lookup='इस टर्मिनल में solstone इस्तेमाल करने के लिए: . ~/.profile'
		;;
	hi:then-version)
		_bs_lookup='फिर: {1} --version'
		;;
	hi:finish-browser)
		_bs_lookup='अभी खुले ब्राउज़र में सेटअप पूरा करें। उसे बंद कर दें तो यह चलाएँ: solstone journal open /init'
		;;
	hi:finish-command)
		_bs_lookup='सेटअप पूरा करें: solstone journal open /init'
		;;
	hi:browser-failed)
		_bs_lookup='ब्राउज़र नहीं खुल सका। ऊपर का कमांड चलाएँ।'
		;;
	hi:forward-ports)
		_bs_lookup='दूसरे कंप्यूटर से SSH के ज़रिए journal के पोर्ट फ़ॉरवर्ड करें:'
		;;
	hi:replace-login)
		_bs_lookup='YOUR_LOGIN और JOURNAL_COMPUTER की जगह इस कंप्यूटर का SSH लॉगिन और पता डालें। उस टर्मिनल को खुला रखें।'
		;;
	hi:print-url-init)
		_bs_lookup='फिर इस कंप्यूटर पर solstone journal open /init --print-url चलाएँ और उससे दिखाया गया लिंक एक मिनट के अंदर दूसरे कंप्यूटर पर खोलें।'
		;;
	hi:next-app)
		_bs_lookup='अब: इस कंप्यूटर पर solstone ऐप जोड़ें।'
		;;
	hi:after-setup-gui)
		_bs_lookup='सेटअप के बाद solstone journal open /app/network/ चलाएँ और जोड़ी का लिंक बनाने के लिए "डिवाइस की जोड़ी बनाएँ" चुनें।'
		;;
	hi:after-setup-headless)
		_bs_lookup='सेटअप के बाद इस कंप्यूटर पर solstone journal open /app/network/ --print-url चलाएँ। एक मिनट के अंदर दूसरे कंप्यूटर पर लिंक खोलें और जोड़ी का लिंक बनाने के लिए "डिवाइस की जोड़ी बनाएँ" चुनें।'
		;;
	hi:linux-app)
		_bs_lookup='linux ऐप सेटअप: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	hi:verified-installed)
		_bs_lookup='{1} {2} {3} पर सत्यापित इंस्टॉल हुआ'
		;;
	hi:prune-left)
		_bs_lookup='पुराने वर्शन वहीं छोड़ दिए गए: {1}'
		;;
	hi:prune-one)
		_bs_lookup='1 पुराना वर्शन हटाया गया; {1} और उससे पहले इंस्टॉल हुए दो रहेंगे'
		;;
	hi:prune-many)
		_bs_lookup='{1} पुराने वर्शन हटाए गए; {2} और उससे पहले इंस्टॉल हुए दो रहेंगे'
		;;
	hi:prune-retained)
		_bs_lookup='{1} वर्शन डायरेक्टरी रखी गईं; current -> {2}'
		;;
	hi:prune-retry)
		_bs_lookup='प्रून के दौरान current बदल गया; फिर कोशिश करें'
		;;
	hi:models-unfinished)
		_bs_lookup='setup-failed: मॉडल इंस्टॉलेशन पूरा नहीं हुआ; {1}/bin/{2} install-models --variant auto चलाएँ, फिर सेटअप पूरा करने के लिए यही install.sh कमांड दोबारा चलाएँ'
		;;
	hi:setup-refused)
		_bs_lookup='सेटअप ने कोई बदलाव करने से पहले मना किया और पिछला current लक्ष्य बहाल हो गया; मना करने का कारण ठीक करें, फिर यही install.sh कमांड दोबारा चलाएँ'
		;;
	hi:setup-pending)
		_bs_lookup='current प्रस्तावित पर ही है और उसका रिकॉर्ड सेटअप को लंबित बताता है; यही install.sh कमांड दोबारा चलाएँ'
		;;
	hi:receipt-pending)
		_bs_lookup='सेटअप पूरा हो गया, लेकिन उसका रिकॉर्ड अब भी लंबित है; यही install.sh कमांड दोबारा चलाएँ'
		;;
	hi:standalone-retired)
		_bs_lookup='journal इंस्टॉल करने के लिए चलाएँ: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}। कुछ नहीं बदला गया।'
		;;
	hi:package-route)
		_bs_lookup='यह इंस्टॉल पैकेज डेटाबेस के प्रबंधन में है; चलाएँ: {1}'
		;;
	hi:upgrade-missing)
		_bs_lookup='कोई इंस्टॉल किया गया journal रूट नहीं मिला; दस्तावेज़ वाला इंस्टॉल कमांड --upgrade के बिना चलाएँ'
		;;
	hi:downgrade)
		_bs_lookup='डाउनग्रेड और रोलबैक समर्थित नहीं हैं; अपडेट सिर्फ़ आगे बढ़ते हैं ({1} < {2})'
		;;
	hi:newer-release)
		_bs_lookup='इंस्टॉल की गई फ़ाइलों का हस्ताक्षरित रिलीज़ से सत्यापन नहीं हो सका। नई रिलीज़ इंस्टॉल करें।'
		;;
	hi:version-compare)
		_bs_lookup='{1} की तुलना {2} से नहीं हो सकती; मौजूदा वर्शन दोबारा इंस्टॉल करें'
		;;
	hi:home-unset)
		_bs_lookup='HOME सेट नहीं है'
		;;
	hi:macos-app)
		_bs_lookup='macos journal.app इस्तेमाल करता है; इसे https://solstone.app/install.sh से इंस्टॉल करें'
		;;
	hi:os-name)
		_bs_lookup='os={1}'
		;;
	hi:arch-name)
		_bs_lookup='arch={1}'
		;;
	hi:prefix-not-dir)
		_bs_lookup='चुना गया प्रीफ़िक्स असली डायरेक्टरी नहीं है; उसे बिना बदले छोड़ें और दूसरा --prefix चुनें'
		;;
	hi:prefix-dot-segments)
		_bs_lookup='चुने गए प्रीफ़िक्स में डॉट खंड हैं; मानक रूप वाला --prefix चुनें'
		;;
	hi:prefix-unwritable)
		_bs_lookup='चुना गया प्रीफ़िक्स बन नहीं सका; लिखने योग्य --prefix चुनें'
		;;
	hi:not-ours)
		_bs_lookup='{1}/current, {1}/versions या {1}/install-receipt सत्यापित solstone-journal इंस्टॉल से नहीं हैं, इसलिए कुछ नहीं बदला गया। अगर इनमें से कोई पहले के इंस्टॉल से बचा हो, तो उन्हें अलग रखें और यह कमांड दोबारा चलाएँ; नहीं तो दूसरा --prefix चुनें।'
		;;
	hi:both-routes)
		_bs_lookup='ट्री और पैकेज, दोनों रूट मौजूद हैं; दोनों को बिना बदले छोड़ें और एक चुनें'
		;;
	hi:version-not-dir)
		_bs_lookup='चुना गया वर्शन पाथ असली डायरेक्टरी नहीं है; उसे बिना बदले छोड़ें और solstone journal setup चलाएँ'
		;;
	hi:version-provenance)
		_bs_lookup='चुने गए वर्शन की स्रोत-जानकारी अधूरी है; उसे बिना बदले छोड़ें और solstone journal setup चलाएँ'
		;;
	hi:lane-receipt)
		_bs_lookup='अपनाए गए ट्री में चैनल का रिकॉर्ड नहीं है; --lane release, staging, या dev के साथ दोबारा चलाएँ'
		;;
	hi:lock-stale)
		_bs_lookup='पुराना रूट लॉक हटाया नहीं जा सका; अगर कोई install.sh नहीं चल रहा, तो {1} हटाएँ और फिर कोशिश करें'
		;;
	hi:lock-acquired)
		_bs_lookup='दूसरे इंस्टॉल लेन-देन ने {1} ले लिया; उसके पूरा होने तक इंतज़ार करें, फिर कोशिश करें'
		;;
	hi:lock-held)
		_bs_lookup='{1} किसी दूसरे इंस्टॉल लेन-देन के पास हो सकता है; उसके पूरा होने तक इंतज़ार करें, या अगर कोई install.sh नहीं चल रहा तो ठीक वही लॉक डायरेक्टरी हटाएँ और फिर कोशिश करें'
		;;
	hi:path-changed)
		_bs_lookup='इंस्टॉलेशन के दौरान चुना गया वर्शन पाथ बदल गया; फिर कोशिश करें'
		;;
	hi:path-changed-leave)
		_bs_lookup='इंस्टॉलेशन के दौरान चुना गया वर्शन पाथ बदल गया; उसे बिना बदले छोड़ें और फिर कोशिश करें'
		;;
	hi:versions-changed)
		_bs_lookup='इंस्टॉलेशन के दौरान {1}/versions बदल गया; फिर कोशिश करें'
		;;
	hi:unfinished-clear)
		_bs_lookup='{1}/versions से पहले का अधूरा इंस्टॉल साफ़ नहीं हो सका; फिर कोशिश करें'
		;;
	hi:unknown-argument)
		_bs_lookup='अज्ञात आर्ग्युमेंट: {1}'
		;;
	hi:installer-outdated)
		_bs_lookup='यह install.sh (रिविज़न {1}) रिलीज़ के न्यूनतम इंस्टॉलर रिविज़न ({2}) से पुराना है; मौजूदा इंस्टॉलर लें: https://solstone.app/install.sh'
		;;
	hi:flip-unrestored)
		_bs_lookup='current फ़्लिप विफल रहा; पिछला current लक्ष्य बहाल नहीं हो सका; {1} की जाँच करें, फिर यही install.sh कमांड दोबारा चलाएँ'
		;;
	hi:setup-unrestored)
		_bs_lookup='सेटअप ने कोई बदलाव करने से पहले मना किया; पिछला current लक्ष्य बहाल नहीं हो सका; {1} की जाँच करें, फिर यही install.sh कमांड दोबारा चलाएँ'
		;;
	hi:adopted-tree-hint)
		_bs_lookup='मौजूदा ट्री को बिना बदले छोड़ें और solstone journal setup चलाएँ; अगर फिर भी मना रहे, तो दूसरा --prefix चुनें'
		;;
	hi:floor-still-running)
		_bs_lookup='मौजूदा इंस्टॉल अछूता है और चलता रहता है।'
		;;
	hi:libc-undetermined)
		_bs_lookup='glibc का वर्शन पता नहीं चला, और journal को glibc 2.34 या नया वर्शन चाहिए। कुछ नहीं बदला गया। ठीक करने के लिए: glibc पर आधारित linux पर इंस्टॉलर चलाएँ, जैसे Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 या कोई भी नई रिलीज़।'
		;;
	hi:glibc-too-old)
		_bs_lookup='इस सिस्टम में glibc {1} है, और journal को glibc 2.34 या नया वर्शन चाहिए। कुछ नहीं बदला गया। ठीक करने के लिए: ऐसी रिलीज़ पर जाएँ जिसमें यह हो, जैसे Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 या कोई भी नई रिलीज़, फिर यह कमांड दोबारा चलाएँ।'
		;;
	hi:cxx-missing)
		_bs_lookup='libstdc++.so.6 नहीं मिला, और journal को GCC 11 का C++ रनटाइम चाहिए। कुछ नहीं बदला गया। ठीक करने के लिए: libstdc++6 (Debian, Ubuntu) या libstdc++ (Fedora, RHEL) इंस्टॉल करें, फिर यह कमांड दोबारा चलाएँ।'
		;;
	hi:cxx-too-old)
		_bs_lookup='इस सिस्टम का C++ रनटाइम (libstdc++.so.6) GCC 11 से पुराना है (GLIBCXX_3.4.29 नहीं है), और journal को GCC 11 या नया चाहिए। कुछ नहीं बदला गया। ठीक करने के लिए: libstdc++6 (Debian, Ubuntu) या libstdc++ (Fedora, RHEL) अपडेट करें, फिर यह कमांड दोबारा चलाएँ।'
		;;
	hi:libgomp-missing)
		_bs_lookup='libgomp.so.1 नहीं मिला, और journal को यह चाहिए। कुछ नहीं बदला गया। ठीक करने के लिए: libgomp1 (Debian, Ubuntu) या libgomp (Fedora, RHEL) इंस्टॉल करें, फिर यह कमांड दोबारा चलाएँ।'
		;;
	hi:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 नहीं मिला, और journal को यह चाहिए। कुछ नहीं बदला गया। ठीक करने के लिए: libgcc-s1 (Debian, Ubuntu) या libgcc (Fedora, RHEL) इंस्टॉल करें, फिर यह कमांड दोबारा चलाएँ।'
		;;
	hi:libz-missing)
		_bs_lookup='libz.so.1 मौजूद नहीं है; वह लाइब्रेरी इंस्टॉल करें'
		;;
	my:installed)
		_bs_lookup='{3} တွင် {1} {2} ထည့်သွင်းပြီး။'
		;;
	my:path-not-updated)
		_bs_lookup='PATH ကို မပြင်ထားပါ (--no-path)။'
		;;
	my:path-updated)
		_bs_lookup='{1} တွင် PATH ကို ပြင်ပြီး။'
		;;
	my:use-terminal-file)
		_bs_lookup='ဤတာမီနယ်တွင် solstone သုံးရန် — . {1}'
		;;
	my:new-terminals)
		_bs_lookup='တာမီနယ်အသစ်များက solstone ကို ရှာတွေ့သည်။ ဤတာမီနယ်တွင် သုံးရန် — . ~/.profile'
		;;
	my:use-terminal-profile)
		_bs_lookup='ဤတာမီနယ်တွင် solstone သုံးရန် — . ~/.profile'
		;;
	my:then-version)
		_bs_lookup='ပြီးလျှင် — {1} --version'
		;;
	my:finish-browser)
		_bs_lookup='ခုနက ဖွင့်လာသော ဘရောက်ဇာတွင် ကနဦး စီစဉ်သတ်မှတ်မှုကို အပြီးသတ်ပါ။ ပိတ်လိုက်လျှင် solstone journal open /init ကို သုံးပါ။'
		;;
	my:finish-command)
		_bs_lookup='ကနဦး စီစဉ်သတ်မှတ်မှု အပြီးသတ်ရန် — solstone journal open /init'
		;;
	my:browser-failed)
		_bs_lookup='ဘရောက်ဇာ ဖွင့်မရပါ။ အထက်ပါ ကွန်မန်းကို သုံးပါ။'
		;;
	my:forward-ports)
		_bs_lookup='အခြားကွန်ပျူတာမှ journal ၏ ပေါ့တ်များကို SSH မှတစ်ဆင့် လွှဲပို့ပါ —'
		;;
	my:replace-login)
		_bs_lookup='YOUR_LOGIN နှင့် JOURNAL_COMPUTER နေရာတွင် ဤကွန်ပျူတာ၏ SSH ဝင်ရောက်မည့်အမည်နှင့် လိပ်စာကို အစားထိုးပြီး ထိုတာမီနယ်ကို ဖွင့်ထားပါ။'
		;;
	my:print-url-init)
		_bs_lookup='ပြီးလျှင် ဤကွန်ပျူတာတွင် solstone journal open /init --print-url ကို သုံးပါ။ ပြပေးသည့် လင့်ခ်ကို တစ်မိနစ်အတွင်း အခြားကွန်ပျူတာတွင် ဖွင့်ပါ။'
		;;
	my:next-app)
		_bs_lookup='နောက်တစ်ဆင့် — ဤကွန်ပျူတာတွင် solstone အက်ပ်ကို ထည့်သွင်းပါ။'
		;;
	my:after-setup-gui)
		_bs_lookup='ကနဦး စီစဉ်သတ်မှတ်ပြီးလျှင် solstone journal open /app/network/ ကို သုံးပြီး တွဲချိတ်လင့်ခ် ပြုလုပ်ရန် စက် တွဲချိတ် ကို ရွေးပါ။'
		;;
	my:after-setup-headless)
		_bs_lookup='ကနဦး စီစဉ်သတ်မှတ်ပြီးလျှင် ဤကွန်ပျူတာတွင် solstone journal open /app/network/ --print-url ကို သုံးပါ။ တစ်မိနစ်အတွင်း အခြားကွန်ပျူတာတွင် လင့်ခ်ကို ဖွင့်ပြီး တွဲချိတ်လင့်ခ် ပြုလုပ်ရန် စက် တွဲချိတ် ကို ရွေးပါ။'
		;;
	my:linux-app)
		_bs_lookup='linux အက်ပ် စီစဉ်သတ်မှတ်မှု — https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	my:verified-installed)
		_bs_lookup='{3} တွင် {1} {2} ကို စစ်ဆေးအတည်ပြုပြီး ထည့်သွင်းထားသည်။'
		;;
	my:prune-left)
		_bs_lookup='ဗားရှင်းအဟောင်းများကို နေရာတွင် ချန်ထားသည် — {1}'
		;;
	my:prune-one)
		_bs_lookup='ဗားရှင်းအဟောင်း 1 ခု ဖယ်ရှားပြီး။ {1} နှင့် ၎င်းမတိုင်မီ ထည့်သွင်းထားသော နှစ်ခု ကျန်သည်။'
		;;
	my:prune-many)
		_bs_lookup='ဗားရှင်းအဟောင်း {1} ခု ဖယ်ရှားပြီး။ {2} နှင့် ၎င်းမတိုင်မီ ထည့်သွင်းထားသော နှစ်ခု ကျန်သည်။'
		;;
	my:prune-retained)
		_bs_lookup='ဗားရှင်း ဖိုင်လမ်းညွှန် {1} ခုကို ဆက်သိမ်းထားသည်။ current -> {2}'
		;;
	my:prune-retry)
		_bs_lookup='ဖယ်ရှားနေစဉ် current ပြောင်းသွားသည်။ ထပ်စမ်းပါ။'
		;;
	my:models-unfinished)
		_bs_lookup='setup-failed: မော်ဒယ် ထည့်သွင်းမှု မပြီးပါ။ {1}/bin/{2} install-models --variant auto ကို သုံးပါ။ ပြီးလျှင် ကနဦး စီစဉ်သတ်မှတ်မှု အပြီးသတ်ရန် ဤ install.sh ကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:setup-refused)
		_bs_lookup='ကနဦး စီစဉ်သတ်မှတ်မှုက မပြောင်းမီ ငြင်းခဲ့ပြီး ယခင် လက်ရှိနေရာညွှန်းကို ပြန်ထားပြီး။ ငြင်းရသည့် အကြောင်းကို ပြင်ပြီး ဤ install.sh ကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:setup-pending)
		_bs_lookup='current သည် ရွေးထားသော ဗားရှင်းတွင် ဆက်ရှိပြီး ၎င်း၏ ထည့်သွင်းမှုမှတ်တမ်းက ကနဦး စီစဉ်သတ်မှတ်မှုကို စောင့်ဆိုင်းနေသည်ဟု မှတ်ထားသည်။ ဤ install.sh ကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:receipt-pending)
		_bs_lookup='ကနဦး စီစဉ်သတ်မှတ်မှု ပြီးသော်လည်း ၎င်း၏ ထည့်သွင်းမှုမှတ်တမ်း စောင့်ဆိုင်းနေဆဲ။ ဤ install.sh ကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:standalone-retired)
		_bs_lookup='journal ထည့်သွင်းရန် သုံးပါ — curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}။ ဘာကိုမျှ မပြောင်းထားပါ။'
		;;
	my:package-route)
		_bs_lookup='ဤထည့်သွင်းမှုကို ပက်ကေ့ချ် ဒေတာဘေ့စ်က ပိုင်ဆိုင်သည်။ သုံးပါ — {1}'
		;;
	my:upgrade-missing)
		_bs_lookup='ထည့်သွင်းထားသော journal လမ်းကြောင်း မတွေ့ပါ။ --upgrade မပါဘဲ ဖော်ပြထားသော ထည့်သွင်းရေး ကွန်မန်းကို သုံးပါ။'
		;;
	my:downgrade)
		_bs_lookup='အဆင့်နှိမ့်ခြင်းနှင့် ပြန်ပြောင်းခြင်းကို မပံ့ပိုးပါ။ အပ်ဒိတ်သည် ရှေ့သို့သာ ရွေ့သည် ({1} < {2})။'
		;;
	my:newer-release)
		_bs_lookup='ထည့်သွင်းထားသော ဖိုင်များကို လက်မှတ်ထိုးထားသည့် ဖြန့်ချိမှုနှင့် တိုက်စစ်အတည်ပြုမရပါ။ ဖြန့်ချိမှုအသစ်ကို ထည့်သွင်းပါ။'
		;;
	my:version-compare)
		_bs_lookup='{1} ကို {2} နှင့် နှိုင်းယှဉ်မရပါ။ လက်ရှိ ဗားရှင်းကို ပြန်ထည့်သွင်းပါ။'
		;;
	my:home-unset)
		_bs_lookup='HOME ကို မသတ်မှတ်ထားပါ။'
		;;
	my:macos-app)
		_bs_lookup='macos သည် journal.app ကို သုံးသည်။ https://solstone.app/install.sh ဖြင့် ထည့်သွင်းပါ။'
		;;
	my:os-name)
		_bs_lookup='os={1}'
		;;
	my:arch-name)
		_bs_lookup='arch={1}'
		;;
	my:prefix-not-dir)
		_bs_lookup='ရွေးထားသော ထည့်သွင်းရာနေရာသည် ဖိုင်လမ်းညွှန် အစစ် မဟုတ်ပါ။ မထိဘဲထားပြီး အခြား --prefix ကို ရွေးပါ။'
		;;
	my:prefix-dot-segments)
		_bs_lookup='ရွေးထားသော ထည့်သွင်းရာနေရာတွင် . သို့မဟုတ် .. အပိုင်း ပါသည်။ စံပုံစံ --prefix ကို ရွေးပါ။'
		;;
	my:prefix-unwritable)
		_bs_lookup='ရွေးထားသော ထည့်သွင်းရာနေရာကို ဖန်တီးမရပါ။ ရေးနိုင်သော --prefix ကို ရွေးပါ။'
		;;
	my:not-ours)
		_bs_lookup='{1}/current၊ {1}/versions သို့မဟုတ် {1}/install-receipt သည် စစ်ဆေးအတည်ပြုပြီးသော solstone-journal ထည့်သွင်းမှုမှ မဟုတ်သဖြင့် ဘာကိုမျှ မပြောင်းထားပါ။ ယခင် ထည့်သွင်းမှုမှ ကျန်ခဲ့လျှင် ယင်းတို့ကို ဘေးဖယ် ရွှေ့ပြီး ဤကွန်မန်းကို ထပ်သုံးပါ။ မဟုတ်လျှင် အခြား --prefix ကို ရွေးပါ။'
		;;
	my:both-routes)
		_bs_lookup='ဖိုင်အဆင့်ဆင့် လမ်းကြောင်းနှင့် ပက်ကေ့ချ် လမ်းကြောင်း နှစ်ခုလုံး ရှိသည်။ နှစ်ခုလုံးကို မထိဘဲထားပြီး တစ်ခုကို ရွေးပါ။'
		;;
	my:version-not-dir)
		_bs_lookup='ရွေးထားသော ဗားရှင်း လမ်းကြောင်းသည် ဖိုင်လမ်းညွှန် အစစ် မဟုတ်ပါ။ မထိဘဲထားပြီး solstone journal setup ကို သုံးပါ။'
		;;
	my:version-provenance)
		_bs_lookup='ရွေးထားသော ဗားရှင်းတွင် အရင်းအမြစ် အထောက်အထား မပြည့်စုံပါ။ မထိဘဲထားပြီး solstone journal setup ကို သုံးပါ။'
		;;
	my:lane-receipt)
		_bs_lookup='လွှဲယူထားသော ဖိုင်အဆင့်ဆင့်တွင် လမ်းကြောင်း ထည့်သွင်းမှုမှတ်တမ်း မရှိပါ။ --lane release၊ staging သို့မဟုတ် dev ဖြင့် ထပ်သုံးပါ။'
		;;
	my:lock-stale)
		_bs_lookup='ကျန်ရစ်နေသော လမ်းကြောင်း သော့ကို ဖယ်ရှားမရပါ။ install.sh မလည်ပတ်နေလျှင် {1} ကို ဖယ်ရှားပြီး ထပ်စမ်းပါ။'
		;;
	my:lock-acquired)
		_bs_lookup='အခြား ထည့်သွင်းမှု လုပ်ငန်းစဉ်က {1} ကို ရယူထားသည်။ ပြီးသည်အထိ စောင့်ပြီး ထပ်စမ်းပါ။'
		;;
	my:lock-held)
		_bs_lookup='အခြား ထည့်သွင်းမှု လုပ်ငန်းစဉ်က {1} ကို ပိုင်ထားနိုင်သည်။ ပြီးသည်အထိ စောင့်ပါ။ install.sh မလည်ပတ်နေလျှင် ထိုသော့ ဖိုင်လမ်းညွှန်ကိုသာ ဖယ်ရှားပြီး ထပ်စမ်းပါ။'
		;;
	my:path-changed)
		_bs_lookup='ထည့်သွင်းနေစဉ် ရွေးထားသော ဗားရှင်း လမ်းကြောင်း ပြောင်းသွားသည်။ ထပ်စမ်းပါ။'
		;;
	my:path-changed-leave)
		_bs_lookup='ထည့်သွင်းနေစဉ် ရွေးထားသော ဗားရှင်း လမ်းကြောင်း ပြောင်းသွားသည်။ မထိဘဲထားပြီး ထပ်စမ်းပါ။'
		;;
	my:versions-changed)
		_bs_lookup='ထည့်သွင်းနေစဉ် {1}/versions ပြောင်းသွားသည်။ ထပ်စမ်းပါ။'
		;;
	my:unfinished-clear)
		_bs_lookup='{1}/versions မှ မပြီးသေးသော ယခင် ထည့်သွင်းမှုကို ရှင်းမရပါ။ ထပ်စမ်းပါ။'
		;;
	my:unknown-argument)
		_bs_lookup='အသိအမှတ်မပြုသည့် ကွန်မန်း ထည့်တန်ဖိုး — {1}'
		;;
	my:installer-outdated)
		_bs_lookup='ဤ install.sh (ပြင်ဆင်ချက်အဆင့် {1}) သည် ဖြန့်ချိမှု၏ အနည်းဆုံး ထည့်သွင်းရေးပရိုဂရမ် ပြင်ဆင်ချက်အဆင့် ({2}) ထက် ဟောင်းနေသည်။ လက်ရှိ ထည့်သွင်းရေးပရိုဂရမ်ကို ယူပါ — https://solstone.app/install.sh'
		;;
	my:flip-unrestored)
		_bs_lookup='current ပြောင်းခြင်း မအောင်မြင်ပါ။ ယခင် လက်ရှိနေရာညွှန်းကို ပြန်ထားမရပါ။ {1} ကို စစ်ဆေးပြီး ဤ install.sh ကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:setup-unrestored)
		_bs_lookup='ကနဦး စီစဉ်သတ်မှတ်မှုက မပြောင်းမီ ငြင်းခဲ့သည်။ ယခင် လက်ရှိနေရာညွှန်းကို ပြန်ထားမရပါ။ {1} ကို စစ်ဆေးပြီး ဤ install.sh ကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:adopted-tree-hint)
		_bs_lookup='ရှိပြီးသား ဖိုင်အဆင့်ဆင့်ကို မထိဘဲထားပြီး solstone journal setup ကို သုံးပါ။ ဆက်ငြင်းနေလျှင် အခြား --prefix ကို ရွေးပါ။'
		;;
	my:floor-still-running)
		_bs_lookup='လက်ရှိ ထည့်သွင်းမှုကို မထိထားပါ။ ဆက်လည်ပတ်နေသည်။'
		;;
	my:libc-undetermined)
		_bs_lookup='glibc ဗားရှင်းကို မသိရပါ။ journal အတွက် glibc 2.34 သို့မဟုတ် နောက်ပိုင်းဗားရှင်း လိုသည်။ ဘာကိုမျှ မပြောင်းထားပါ။ ပြင်ဆင်ရန်: Ubuntu 22.04၊ Debian 12၊ RHEL 9၊ Fedora 35 သို့မဟုတ် ထို့ထက် နောက်ပိုင်း ဖြန့်ချိမှု ကဲ့သို့သော glibc အခြေပြု linux တွင် ထည့်သွင်းရေးပရိုဂရမ်ကို သုံးပါ။'
		;;
	my:glibc-too-old)
		_bs_lookup='ဤစနစ်တွင် glibc {1} ရှိသည်။ journal အတွက် glibc 2.34 သို့မဟုတ် နောက်ပိုင်းဗားရှင်း လိုသည်။ ဘာကိုမျှ မပြောင်းထားပါ။ ပြင်ဆင်ရန်: ၎င်းပါသည့် ဖြန့်ချိမှုသို့ ပြောင်းပါ (Ubuntu 22.04၊ Debian 12၊ RHEL 9၊ Fedora 35 သို့မဟုတ် ထို့ထက် နောက်ပိုင်း ဖြန့်ချိမှု)။ ပြီးလျှင် ဤကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:cxx-missing)
		_bs_lookup='libstdc++.so.6 ကို ရှာမတွေ့ပါ။ journal အတွက် GCC 11 C++ လည်ပတ်ပတ်ဝန်းကျင် လိုသည်။ ဘာကိုမျှ မပြောင်းထားပါ။ ပြင်ဆင်ရန်: libstdc++6 (Debian၊ Ubuntu) သို့မဟုတ် libstdc++ (Fedora၊ RHEL) ကို ထည့်သွင်းပြီး ဤကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:cxx-too-old)
		_bs_lookup='ဤစနစ်၏ C++ လည်ပတ်ပတ်ဝန်းကျင် (libstdc++.so.6) သည် GCC 11 ထက် ဟောင်းနေသည် (GLIBCXX_3.4.29 မရှိ)။ journal အတွက် GCC 11 သို့မဟုတ် နောက်ပိုင်းဗားရှင်း လိုသည်။ ဘာကိုမျှ မပြောင်းထားပါ။ ပြင်ဆင်ရန်: libstdc++6 (Debian၊ Ubuntu) သို့မဟုတ် libstdc++ (Fedora၊ RHEL) ကို အပ်ဒိတ်လုပ်ပြီး ဤကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:libgomp-missing)
		_bs_lookup='libgomp.so.1 ကို ရှာမတွေ့ပါ။ journal အတွက် ၎င်း လိုသည်။ ဘာကိုမျှ မပြောင်းထားပါ။ ပြင်ဆင်ရန်: libgomp1 (Debian၊ Ubuntu) သို့မဟုတ် libgomp (Fedora၊ RHEL) ကို ထည့်သွင်းပြီး ဤကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 ကို ရှာမတွေ့ပါ။ journal အတွက် ၎င်း လိုသည်။ ဘာကိုမျှ မပြောင်းထားပါ။ ပြင်ဆင်ရန်: libgcc-s1 (Debian၊ Ubuntu) သို့မဟုတ် libgcc (Fedora၊ RHEL) ကို ထည့်သွင်းပြီး ဤကွန်မန်းကို ထပ်သုံးပါ။'
		;;
	my:libz-missing)
		_bs_lookup='libz.so.1 မရှိပါ။ ထိုလိုက်ဘရရီကို ထည့်သွင်းပါ။'
		;;
	zh-Hans:installed)
		_bs_lookup='已安装 {1} {2}，位于 {3}'
		;;
	zh-Hans:path-not-updated)
		_bs_lookup='PATH 未更新（--no-path）'
		;;
	zh-Hans:path-updated)
		_bs_lookup='PATH 已在 {1} 中更新'
		;;
	zh-Hans:use-terminal-file)
		_bs_lookup='要在此终端中使用 solstone：. {1}'
		;;
	zh-Hans:new-terminals)
		_bs_lookup='新终端会找到 solstone。要在此终端中使用它：. ~/.profile'
		;;
	zh-Hans:use-terminal-profile)
		_bs_lookup='要在此终端中使用 solstone：. ~/.profile'
		;;
	zh-Hans:then-version)
		_bs_lookup='然后：{1} --version'
		;;
	zh-Hans:finish-browser)
		_bs_lookup='在刚打开的浏览器里完成设置。如果把它关了，运行：solstone journal open /init'
		;;
	zh-Hans:finish-command)
		_bs_lookup='完成设置：solstone journal open /init'
		;;
	zh-Hans:browser-failed)
		_bs_lookup='浏览器打不开。运行上方的命令。'
		;;
	zh-Hans:forward-ports)
		_bs_lookup='从另一台电脑，通过 SSH 转发 journal 的端口：'
		;;
	zh-Hans:replace-login)
		_bs_lookup='把 YOUR_LOGIN 和 JOURNAL_COMPUTER 换成这台电脑的 SSH 登录名和地址，并保持该终端打开。'
		;;
	zh-Hans:print-url-init)
		_bs_lookup='然后在这台电脑上运行 solstone journal open /init --print-url，并在一分钟内到另一台电脑上打开它打印出的链接。'
		;;
	zh-Hans:next-app)
		_bs_lookup='接下来：在这台电脑上添加 solstone 应用。'
		;;
	zh-Hans:after-setup-gui)
		_bs_lookup='设置完成后，运行 solstone journal open /app/network/，并选择配对设备来生成它的配对链接。'
		;;
	zh-Hans:after-setup-headless)
		_bs_lookup='设置完成后，在这台电脑上运行 solstone journal open /app/network/ --print-url，一分钟内在另一台电脑上打开该链接，并选择配对设备来生成它的配对链接。'
		;;
	zh-Hans:linux-app)
		_bs_lookup='linux 应用设置：https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	zh-Hans:verified-installed)
		_bs_lookup='已验证安装 {1} {2}，位于 {3}'
		;;
	zh-Hans:prune-left)
		_bs_lookup='较旧版本已留在原处：{1}'
		;;
	zh-Hans:prune-one)
		_bs_lookup='已移除 1 个较旧版本；{1} 以及在它之前安装的两个版本会保留'
		;;
	zh-Hans:prune-many)
		_bs_lookup='已移除 {1} 个较旧版本；{2} 以及在它之前安装的两个版本会保留'
		;;
	zh-Hans:prune-retained)
		_bs_lookup='已保留 {1} 个版本目录；current -> {2}'
		;;
	zh-Hans:prune-retry)
		_bs_lookup='清理时 current 改变了；重试'
		;;
	zh-Hans:models-unfinished)
		_bs_lookup='setup-failed: 模型安装没有完成；运行 {1}/bin/{2} install-models --variant auto，然后再次运行同一条 install.sh 命令以完成设置'
		;;
	zh-Hans:setup-refused)
		_bs_lookup='设置在变更前被拒绝，先前的当前目标已恢复；纠正该拒绝，然后再次运行同一条 install.sh 命令'
		;;
	zh-Hans:setup-pending)
		_bs_lookup='current 仍指向候选，其回执标明设置待处理；再次运行同一条 install.sh 命令'
		;;
	zh-Hans:receipt-pending)
		_bs_lookup='设置已完成，但其回执仍为待处理；再次运行同一条 install.sh 命令'
		;;
	zh-Hans:standalone-retired)
		_bs_lookup='要安装 journal，运行：curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}。没有做任何更改'
		;;
	zh-Hans:package-route)
		_bs_lookup='此安装由软件包数据库持有；运行：{1}'
		;;
	zh-Hans:upgrade-missing)
		_bs_lookup='未检测到已安装的 journal 路线；不带 --upgrade 运行文档中的安装命令'
		;;
	zh-Hans:downgrade)
		_bs_lookup='不支持降级和回滚；只会向前更新（{1} < {2}）'
		;;
	zh-Hans:newer-release)
		_bs_lookup='无法对照已签名的发布版本验证已安装的文件。安装较新的发布版本。'
		;;
	zh-Hans:version-compare)
		_bs_lookup='无法比较 {1} 与 {2}；重新安装当前版本'
		;;
	zh-Hans:home-unset)
		_bs_lookup='HOME 未设置'
		;;
	zh-Hans:macos-app)
		_bs_lookup='macOS 使用 journal.app；用 https://solstone.app/install.sh 安装它'
		;;
	zh-Hans:os-name)
		_bs_lookup='os={1}'
		;;
	zh-Hans:arch-name)
		_bs_lookup='arch={1}'
		;;
	zh-Hans:prefix-not-dir)
		_bs_lookup='所选前缀不是真实目录；不要改动它，并另选一个 --prefix'
		;;
	zh-Hans:prefix-dot-segments)
		_bs_lookup='所选前缀包含点号段；选择一个规范的 --prefix'
		;;
	zh-Hans:prefix-unwritable)
		_bs_lookup='无法创建所选前缀；选择一个可写的 --prefix'
		;;
	zh-Hans:not-ours)
		_bs_lookup='{1}/current、{1}/versions 或 {1}/install-receipt 不是来自已验证的 solstone-journal 安装，因此没有做任何更改。如果其中有早期安装留下的，把那些移开后再运行此命令；否则另选一个 --prefix'
		;;
	zh-Hans:both-routes)
		_bs_lookup='目录树路线和软件包路线都存在；两者都不要改动，选一个'
		;;
	zh-Hans:version-not-dir)
		_bs_lookup='所选版本路径不是真实目录；不要改动它，并运行 solstone journal setup'
		;;
	zh-Hans:version-provenance)
		_bs_lookup='所选版本的来源信息不完整；不要改动它，并运行 solstone journal setup'
		;;
	zh-Hans:lane-receipt)
		_bs_lookup='已接管的目录树没有通道回执；用 --lane release、staging 或 dev 重新运行'
		;;
	zh-Hans:lock-stale)
		_bs_lookup='无法移除过期的路线锁；如果没有 install.sh 在运行，移除 {1} 后重试'
		;;
	zh-Hans:lock-acquired)
		_bs_lookup='另一个安装事务已取得 {1}；等它结束后再重试'
		;;
	zh-Hans:lock-held)
		_bs_lookup='另一个安装事务可能持有 {1}；等它结束，或者如果没有 install.sh 在运行，移除该锁目录本身后重试'
		;;
	zh-Hans:path-changed)
		_bs_lookup='所选版本路径在安装期间改变了；重试'
		;;
	zh-Hans:path-changed-leave)
		_bs_lookup='所选版本路径在安装期间改变了；不要改动它，然后重试'
		;;
	zh-Hans:versions-changed)
		_bs_lookup='{1}/versions 在安装期间改变了；重试'
		;;
	zh-Hans:unfinished-clear)
		_bs_lookup='无法从 {1}/versions 清除未完成的早期安装；重试'
		;;
	zh-Hans:unknown-argument)
		_bs_lookup='未知参数：{1}'
		;;
	zh-Hans:installer-outdated)
		_bs_lookup='此 install.sh（修订号 {1}）早于该发布的最低安装程序修订号（{2}）；获取当前安装程序：https://solstone.app/install.sh'
		;;
	zh-Hans:flip-unrestored)
		_bs_lookup='切换 current 失败；无法恢复先前的当前目标；检查 {1}，然后再次运行同一条 install.sh 命令'
		;;
	zh-Hans:setup-unrestored)
		_bs_lookup='设置在变更前被拒绝；无法恢复先前的当前目标；检查 {1}，然后再次运行同一条 install.sh 命令'
		;;
	zh-Hans:adopted-tree-hint)
		_bs_lookup='不要改动现有目录树，并运行 solstone journal setup；如果仍被拒绝，另选一个 --prefix'
		;;
	zh-Hans:floor-still-running)
		_bs_lookup='当前安装未被改动，并且仍在运行。'
		;;
	zh-Hans:libc-undetermined)
		_bs_lookup='无法确定 glibc 版本，journal 需要 glibc 2.34 或更高版本。未做任何更改。要修复：在基于 glibc 的 linux 上运行安装程序，例如 Ubuntu 22.04、Debian 12、RHEL 9、Fedora 35 或任何更新的发布版本。'
		;;
	zh-Hans:glibc-too-old)
		_bs_lookup='此系统的 glibc 为 {1}，journal 需要 glibc 2.34 或更高版本。未做任何更改。要修复：换到包含它的发布版本，例如 Ubuntu 22.04、Debian 12、RHEL 9、Fedora 35 或任何更新的发布版本，然后再次运行此命令。'
		;;
	zh-Hans:cxx-missing)
		_bs_lookup='未找到 libstdc++.so.6，journal 需要 GCC 11 的 C++ 运行时。未做任何更改。要修复：安装 libstdc++6（Debian、Ubuntu）或 libstdc++（Fedora、RHEL），然后再次运行此命令。'
		;;
	zh-Hans:cxx-too-old)
		_bs_lookup='此系统的 C++ 运行时（libstdc++.so.6）早于 GCC 11（没有 GLIBCXX_3.4.29），journal 需要 GCC 11 或更高版本。未做任何更改。要修复：更新 libstdc++6（Debian、Ubuntu）或 libstdc++（Fedora、RHEL），然后再次运行此命令。'
		;;
	zh-Hans:libgomp-missing)
		_bs_lookup='未找到 libgomp.so.1，journal 需要它。未做任何更改。要修复：安装 libgomp1（Debian、Ubuntu）或 libgomp（Fedora、RHEL），然后再次运行此命令。'
		;;
	zh-Hans:libgcc-missing)
		_bs_lookup='未找到 libgcc_s.so.1，journal 需要它。未做任何更改。要修复：安装 libgcc-s1（Debian、Ubuntu）或 libgcc（Fedora、RHEL），然后再次运行此命令。'
		;;
	zh-Hans:libz-missing)
		_bs_lookup='libz.so.1 缺失；安装该库'
		;;
	fr:installed)
		_bs_lookup='installé {1} {2} dans {3}'
		;;
	fr:path-not-updated)
		_bs_lookup='PATH non mis à jour (--no-path)'
		;;
	fr:path-updated)
		_bs_lookup='PATH mis à jour dans {1}'
		;;
	fr:use-terminal-file)
		_bs_lookup='pour utiliser solstone dans ce terminal : . {1}'
		;;
	fr:new-terminals)
		_bs_lookup='les nouveaux terminaux trouvent solstone. pour l'"$(printf '\342\200\231')"'utiliser dans celui-ci : . ~/.profile'
		;;
	fr:use-terminal-profile)
		_bs_lookup='pour utiliser solstone dans ce terminal : . ~/.profile'
		;;
	fr:then-version)
		_bs_lookup='puis : {1} --version'
		;;
	fr:finish-browser)
		_bs_lookup='termine la configuration dans le navigateur qui vient de s'"$(printf '\342\200\231')"'ouvrir. si tu le fermes, exécute : solstone journal open /init'
		;;
	fr:finish-command)
		_bs_lookup='termine la configuration : solstone journal open /init'
		;;
	fr:browser-failed)
		_bs_lookup='le navigateur n'"$(printf '\342\200\231')"'a pas pu s'"$(printf '\342\200\231')"'ouvrir. exécute la commande ci-dessus.'
		;;
	fr:forward-ports)
		_bs_lookup='depuis un autre ordinateur, redirige les ports du journal via SSH :'
		;;
	fr:replace-login)
		_bs_lookup='remplace YOUR_LOGIN et JOURNAL_COMPUTER par l'"$(printf '\342\200\231')"'identifiant SSH et l'"$(printf '\342\200\231')"'adresse de cet ordinateur, puis laisse le terminal ouvert.'
		;;
	fr:print-url-init)
		_bs_lookup='exécute ensuite solstone journal open /init --print-url sur cet ordinateur et ouvre le lien affiché sur l'"$(printf '\342\200\231')"'autre ordinateur dans la minute.'
		;;
	fr:next-app)
		_bs_lookup='ensuite : ajoute l'"$(printf '\342\200\231')"'app solstone sur cet ordinateur'
		;;
	fr:after-setup-gui)
		_bs_lookup='après la configuration, exécute solstone journal open /app/network/ et choisis "associer un appareil" pour créer le lien d'"$(printf '\342\200\231')"'association.'
		;;
	fr:after-setup-headless)
		_bs_lookup='après la configuration, exécute solstone journal open /app/network/ --print-url sur cet ordinateur, ouvre le lien sur l'"$(printf '\342\200\231')"'autre ordinateur dans la minute, puis choisis "associer un appareil" pour créer le lien d'"$(printf '\342\200\231')"'association.'
		;;
	fr:linux-app)
		_bs_lookup='configuration de l'"$(printf '\342\200\231')"'app linux : https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	fr:verified-installed)
		_bs_lookup='vérifié, installé {1} {2} dans {3}'
		;;
	fr:prune-left)
		_bs_lookup='des versions plus anciennes ont été laissées en place : {1}'
		;;
	fr:prune-one)
		_bs_lookup='1 version plus ancienne retirée ; {1} et les deux installées avant elle restent'
		;;
	fr:prune-many)
		_bs_lookup='{1} versions plus anciennes retirées ; {2} et les deux installées avant elle restent'
		;;
	fr:prune-retained)
		_bs_lookup='{1} répertoires de version conservés ; current -> {2}'
		;;
	fr:prune-retry)
		_bs_lookup='current a changé pendant la suppression des anciennes versions ; réessaie'
		;;
	fr:models-unfinished)
		_bs_lookup='setup-failed: l'"$(printf '\342\200\231')"'installation du modèle n'"$(printf '\342\200\231')"'a pas abouti ; exécute {1}/bin/{2} install-models --variant auto, puis relance cette même commande install.sh pour terminer la configuration'
		;;
	fr:setup-refused)
		_bs_lookup='la configuration a été refusée avant toute modification et la cible précédente de current a été restaurée ; corrige la cause du refus, puis relance cette même commande install.sh'
		;;
	fr:setup-pending)
		_bs_lookup='current reste sur le candidat et son reçu indique une configuration en attente ; relance cette même commande install.sh'
		;;
	fr:receipt-pending)
		_bs_lookup='la configuration est terminée, mais son reçu reste en attente ; relance cette même commande install.sh'
		;;
	fr:standalone-retired)
		_bs_lookup='pour installer le journal, exécute : curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. rien n'"$(printf '\342\200\231')"'a changé'
		;;
	fr:package-route)
		_bs_lookup='cette installation est gérée par la base de données des paquets ; exécute : {1}'
		;;
	fr:upgrade-missing)
		_bs_lookup='aucun mode d'"$(printf '\342\200\231')"'installation du journal n'"$(printf '\342\200\231')"'a été détecté ; exécute la commande d'"$(printf '\342\200\231')"'installation documentée sans --upgrade'
		;;
	fr:downgrade)
		_bs_lookup='les rétrogradations et les retours en arrière ne sont pas pris en charge ; les mises à jour vont seulement vers l'"$(printf '\342\200\231')"'avant ({1} < {2})'
		;;
	fr:newer-release)
		_bs_lookup='impossible de vérifier les fichiers installés par rapport à la version signée. Installe une version plus récente.'
		;;
	fr:version-compare)
		_bs_lookup='impossible de comparer {1} avec {2} ; réinstalle la version actuelle'
		;;
	fr:home-unset)
		_bs_lookup='HOME n'"$(printf '\342\200\231')"'est pas défini'
		;;
	fr:macos-app)
		_bs_lookup='macos utilise journal.app ; installe-le avec https://solstone.app/install.sh'
		;;
	fr:os-name)
		_bs_lookup='os={1}'
		;;
	fr:arch-name)
		_bs_lookup='arch={1}'
		;;
	fr:prefix-not-dir)
		_bs_lookup='le préfixe sélectionné n'"$(printf '\342\200\231')"'est pas un vrai répertoire ; laisse-le intact et choisis un autre --prefix'
		;;
	fr:prefix-dot-segments)
		_bs_lookup='le préfixe sélectionné contient des segments "." ou ".." ; choisis un --prefix canonique'
		;;
	fr:prefix-unwritable)
		_bs_lookup='impossible de créer le préfixe sélectionné ; choisis un --prefix accessible en écriture'
		;;
	fr:not-ours)
		_bs_lookup='{1}/current, {1}/versions ou {1}/install-receipt ne provient pas d'"$(printf '\342\200\231')"'une installation solstone-journal vérifiée, donc rien n'"$(printf '\342\200\231')"'a changé. Si certains proviennent d'"$(printf '\342\200\231')"'une installation antérieure, mets-les de côté et relance cette commande ; sinon, choisis un --prefix différent'
		;;
	fr:both-routes)
		_bs_lookup='les deux modes, arborescence et paquet, sont présents ; laisse les deux intacts et choisis-en un'
		;;
	fr:version-not-dir)
		_bs_lookup='le chemin de version sélectionné n'"$(printf '\342\200\231')"'est pas un vrai répertoire ; laisse-le intact et exécute solstone journal setup'
		;;
	fr:version-provenance)
		_bs_lookup='la version sélectionnée a une provenance incomplète ; laisse-la intacte et exécute solstone journal setup'
		;;
	fr:lane-receipt)
		_bs_lookup='l'"$(printf '\342\200\231')"'arborescence adoptée n'"$(printf '\342\200\231')"'a pas de reçu de canal ; relance avec --lane release, staging ou dev'
		;;
	fr:lock-stale)
		_bs_lookup='un verrou d'"$(printf '\342\200\231')"'installation périmé n'"$(printf '\342\200\231')"'a pas pu être retiré ; si aucun install.sh n'"$(printf '\342\200\231')"'est en cours, supprime {1} et réessaie'
		;;
	fr:lock-acquired)
		_bs_lookup='une autre transaction d'"$(printf '\342\200\231')"'installation a pris {1} ; attends qu'"$(printf '\342\200\231')"'elle finisse, puis réessaie'
		;;
	fr:lock-held)
		_bs_lookup='une autre transaction d'"$(printf '\342\200\231')"'installation détient peut-être {1} ; attends qu'"$(printf '\342\200\231')"'elle finisse, ou si aucun install.sh n'"$(printf '\342\200\231')"'est en cours, supprime exactement ce répertoire de verrou et réessaie'
		;;
	fr:path-changed)
		_bs_lookup='le chemin de version sélectionné a changé pendant l'"$(printf '\342\200\231')"'installation ; réessaie'
		;;
	fr:path-changed-leave)
		_bs_lookup='le chemin de version sélectionné a changé pendant l'"$(printf '\342\200\231')"'installation ; laisse-le intact et réessaie'
		;;
	fr:versions-changed)
		_bs_lookup='{1}/versions a changé pendant l'"$(printf '\342\200\231')"'installation ; réessaie'
		;;
	fr:unfinished-clear)
		_bs_lookup='impossible de supprimer une installation antérieure inachevée de {1}/versions ; réessaie'
		;;
	fr:unknown-argument)
		_bs_lookup='argument inconnu {1}'
		;;
	fr:installer-outdated)
		_bs_lookup='cet install.sh (révision {1}) est antérieur à la révision minimale de l'"$(printf '\342\200\231')"'installateur exigée par la version ({2}) ; récupère l'"$(printf '\342\200\231')"'installateur actuel : https://solstone.app/install.sh'
		;;
	fr:flip-unrestored)
		_bs_lookup='le basculement de current a échoué ; la cible précédente de current n'"$(printf '\342\200\231')"'a pas pu être restaurée ; examine {1}, puis relance cette même commande install.sh'
		;;
	fr:setup-unrestored)
		_bs_lookup='la configuration a été refusée avant toute modification ; la cible précédente de current n'"$(printf '\342\200\231')"'a pas pu être restaurée ; examine {1}, puis relance cette même commande install.sh'
		;;
	fr:adopted-tree-hint)
		_bs_lookup='laisse l'"$(printf '\342\200\231')"'arborescence existante intacte et exécute solstone journal setup ; si le refus demeure, choisis un --prefix différent'
		;;
	fr:floor-still-running)
		_bs_lookup='L'"$(printf '\342\200\231')"'installation actuelle n'"$(printf '\342\200\231')"'a pas été modifiée et continue de fonctionner.'
		;;
	fr:libc-undetermined)
		_bs_lookup='la version de glibc n'"$(printf '\342\200\231')"'a pas pu être déterminée, et le journal nécessite glibc 2.34 ou plus récent. Rien n'"$(printf '\342\200\231')"'a changé. Pour corriger : exécute l'"$(printf '\342\200\231')"'installateur sur un linux basé sur glibc, comme Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 ou toute version plus récente.'
		;;
	fr:glibc-too-old)
		_bs_lookup='ce système a glibc {1}, et le journal nécessite glibc 2.34 ou plus récent. Rien n'"$(printf '\342\200\231')"'a changé. Pour corriger : passe à une version qui l'"$(printf '\342\200\231')"'inclut, comme Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 ou toute version plus récente, puis relance cette commande.'
		;;
	fr:cxx-missing)
		_bs_lookup='libstdc++.so.6 est introuvable, et le journal nécessite l'"$(printf '\342\200\231')"'environnement d'"$(printf '\342\200\231')"'exécution C++ de GCC 11. Rien n'"$(printf '\342\200\231')"'a changé. Pour corriger : installe libstdc++6 (Debian, Ubuntu) ou libstdc++ (Fedora, RHEL), puis relance cette commande.'
		;;
	fr:cxx-too-old)
		_bs_lookup='l'"$(printf '\342\200\231')"'environnement d'"$(printf '\342\200\231')"'exécution C++ de ce système (libstdc++.so.6) est antérieur à GCC 11 (sans GLIBCXX_3.4.29), et le journal nécessite GCC 11 ou plus récent. Rien n'"$(printf '\342\200\231')"'a changé. Pour corriger : mets à jour libstdc++6 (Debian, Ubuntu) ou libstdc++ (Fedora, RHEL), puis relance cette commande.'
		;;
	fr:libgomp-missing)
		_bs_lookup='libgomp.so.1 est introuvable, et le journal en a besoin. Rien n'"$(printf '\342\200\231')"'a changé. Pour corriger : installe libgomp1 (Debian, Ubuntu) ou libgomp (Fedora, RHEL), puis relance cette commande.'
		;;
	fr:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 est introuvable, et le journal en a besoin. Rien n'"$(printf '\342\200\231')"'a changé. Pour corriger : installe libgcc-s1 (Debian, Ubuntu) ou libgcc (Fedora, RHEL), puis relance cette commande.'
		;;
	fr:libz-missing)
		_bs_lookup='libz.so.1 manque ; installe cette bibliothèque'
		;;
	pt-BR:installed)
		_bs_lookup='instalado: {1} {2} em {3}'
		;;
	pt-BR:path-not-updated)
		_bs_lookup='PATH não atualizado (--no-path)'
		;;
	pt-BR:path-updated)
		_bs_lookup='PATH atualizado em {1}'
		;;
	pt-BR:use-terminal-file)
		_bs_lookup='para usar o solstone neste terminal: . {1}'
		;;
	pt-BR:new-terminals)
		_bs_lookup='novos terminais encontram o solstone. para usá-lo neste: . ~/.profile'
		;;
	pt-BR:use-terminal-profile)
		_bs_lookup='para usar o solstone neste terminal: . ~/.profile'
		;;
	pt-BR:then-version)
		_bs_lookup='depois: {1} --version'
		;;
	pt-BR:finish-browser)
		_bs_lookup='conclua a configuração no navegador que acabou de abrir. se você o fechar, execute: solstone journal open /init'
		;;
	pt-BR:finish-command)
		_bs_lookup='conclua a configuração: solstone journal open /init'
		;;
	pt-BR:browser-failed)
		_bs_lookup='não foi possível abrir o navegador. execute o comando acima.'
		;;
	pt-BR:forward-ports)
		_bs_lookup='de outro computador, encaminhe as portas do diário por SSH:'
		;;
	pt-BR:replace-login)
		_bs_lookup='substitua YOUR_LOGIN e JOURNAL_COMPUTER pelo login SSH e pelo endereço deste computador, e mantenha esse terminal aberto.'
		;;
	pt-BR:print-url-init)
		_bs_lookup='depois execute solstone journal open /init --print-url neste computador e, em até um minuto, abra no outro computador o link que o comando exibir.'
		;;
	pt-BR:next-app)
		_bs_lookup='a seguir: adicione o app solstone neste computador.'
		;;
	pt-BR:after-setup-gui)
		_bs_lookup='depois da configuração, execute solstone journal open /app/network/ e escolha parear um dispositivo para criar o link de pareamento dele.'
		;;
	pt-BR:after-setup-headless)
		_bs_lookup='depois da configuração, execute solstone journal open /app/network/ --print-url neste computador, abra o link no outro computador em até um minuto e escolha parear um dispositivo para criar o link de pareamento dele.'
		;;
	pt-BR:linux-app)
		_bs_lookup='configuração do app para linux: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	pt-BR:verified-installed)
		_bs_lookup='instalação verificada: {1} {2} em {3}'
		;;
	pt-BR:prune-left)
		_bs_lookup='as versões mais antigas foram mantidas: {1}'
		;;
	pt-BR:prune-one)
		_bs_lookup='1 versão mais antiga removida; {1} e as duas instaladas antes dela continuam'
		;;
	pt-BR:prune-many)
		_bs_lookup='{1} versões mais antigas removidas; {2} e as duas instaladas antes dela continuam'
		;;
	pt-BR:prune-retained)
		_bs_lookup='diretórios de versão mantidos: {1}; current -> {2}'
		;;
	pt-BR:prune-retry)
		_bs_lookup='current mudou durante a limpeza; tente novamente'
		;;
	pt-BR:models-unfinished)
		_bs_lookup='setup-failed: a instalação do modelo não terminou; execute {1}/bin/{2} install-models --variant auto e depois execute de novo este mesmo comando install.sh para concluir a configuração'
		;;
	pt-BR:setup-refused)
		_bs_lookup='a configuração foi recusada antes de qualquer alteração e o destino anterior de current foi restaurado; corrija o motivo da recusa e depois execute de novo este mesmo comando install.sh'
		;;
	pt-BR:setup-pending)
		_bs_lookup='current continua na versão candidata, e o comprovante dela registra a configuração como pendente; execute de novo este mesmo comando install.sh'
		;;
	pt-BR:receipt-pending)
		_bs_lookup='a configuração terminou, mas o comprovante dela continua pendente; execute de novo este mesmo comando install.sh'
		;;
	pt-BR:standalone-retired)
		_bs_lookup='para instalar o diário, execute: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. nada foi alterado'
		;;
	pt-BR:package-route)
		_bs_lookup='esta instalação é gerenciada pelo banco de dados de pacotes; execute: {1}'
		;;
	pt-BR:upgrade-missing)
		_bs_lookup='nenhuma instalação do diário foi detectada; execute o comando de instalação documentado sem --upgrade'
		;;
	pt-BR:downgrade)
		_bs_lookup='não há suporte para voltar a uma versão anterior nem para reverter uma atualização; as atualizações só avançam ({1} < {2})'
		;;
	pt-BR:newer-release)
		_bs_lookup='não foi possível verificar os arquivos instalados em relação à versão assinada. Instale uma versão mais nova.'
		;;
	pt-BR:version-compare)
		_bs_lookup='não é possível comparar {1} com {2}; reinstale a versão atual'
		;;
	pt-BR:home-unset)
		_bs_lookup='HOME não está definido'
		;;
	pt-BR:macos-app)
		_bs_lookup='o macos usa o journal.app; instale-o com https://solstone.app/install.sh'
		;;
	pt-BR:os-name)
		_bs_lookup='os={1}'
		;;
	pt-BR:arch-name)
		_bs_lookup='arch={1}'
		;;
	pt-BR:prefix-not-dir)
		_bs_lookup='o prefixo escolhido não é um diretório de verdade; deixe-o como está e escolha outro --prefix'
		;;
	pt-BR:prefix-dot-segments)
		_bs_lookup='o prefixo escolhido contém segmentos de ponto; escolha um --prefix canônico'
		;;
	pt-BR:prefix-unwritable)
		_bs_lookup='não foi possível criar o prefixo escolhido; escolha um --prefix com permissão de escrita'
		;;
	pt-BR:not-ours)
		_bs_lookup='{1}/current, {1}/versions ou {1}/install-receipt não vem de uma instalação verificada do solstone-journal, então nada foi alterado. Se algum deles sobrou de uma instalação anterior, mova-o para outro lugar e execute este comando de novo; caso contrário, escolha outro --prefix'
		;;
	pt-BR:both-routes)
		_bs_lookup='há uma instalação pela rota da árvore e outra pela rota do pacote; deixe as duas como estão e escolha uma'
		;;
	pt-BR:version-not-dir)
		_bs_lookup='o caminho da versão escolhida não é um diretório de verdade; deixe-o como está e execute solstone journal setup'
		;;
	pt-BR:version-provenance)
		_bs_lookup='a versão escolhida tem proveniência incompleta; deixe-a como está e execute solstone journal setup'
		;;
	pt-BR:lane-receipt)
		_bs_lookup='a árvore assumida não tem comprovante de faixa; execute de novo com --lane release, staging ou dev'
		;;
	pt-BR:lock-stale)
		_bs_lookup='não foi possível remover uma trava obsoleta da rota; se nenhum install.sh estiver em execução, remova {1} e tente novamente'
		;;
	pt-BR:lock-acquired)
		_bs_lookup='outra transação de instalação obteve {1}; aguarde o fim dela e depois tente novamente'
		;;
	pt-BR:lock-held)
		_bs_lookup='outra transação de instalação pode estar com {1}; aguarde o fim dela ou, se nenhum install.sh estiver em execução, remova exatamente esse diretório de trava e tente novamente'
		;;
	pt-BR:path-changed)
		_bs_lookup='o caminho da versão escolhida mudou durante a instalação; tente novamente'
		;;
	pt-BR:path-changed-leave)
		_bs_lookup='o caminho da versão escolhida mudou durante a instalação; deixe-o como está e tente novamente'
		;;
	pt-BR:versions-changed)
		_bs_lookup='{1}/versions mudou durante a instalação; tente novamente'
		;;
	pt-BR:unfinished-clear)
		_bs_lookup='não foi possível remover de {1}/versions uma instalação anterior inacabada; tente novamente'
		;;
	pt-BR:unknown-argument)
		_bs_lookup='argumento desconhecido {1}'
		;;
	pt-BR:installer-outdated)
		_bs_lookup='este install.sh (revisão {1}) é anterior à revisão mínima do instalador exigida por esta versão ({2}); baixe o instalador atual: https://solstone.app/install.sh'
		;;
	pt-BR:flip-unrestored)
		_bs_lookup='a troca de current falhou; não foi possível restaurar o destino anterior de current; verifique {1} e depois execute de novo este mesmo comando install.sh'
		;;
	pt-BR:setup-unrestored)
		_bs_lookup='a configuração foi recusada antes de qualquer alteração; não foi possível restaurar o destino anterior de current; verifique {1} e depois execute de novo este mesmo comando install.sh'
		;;
	pt-BR:adopted-tree-hint)
		_bs_lookup='deixe a árvore existente como está e execute solstone journal setup; se a recusa continuar, escolha outro --prefix'
		;;
	pt-BR:floor-still-running)
		_bs_lookup='A instalação atual continua intacta e em execução.'
		;;
	pt-BR:libc-undetermined)
		_bs_lookup='não foi possível determinar a versão do glibc, e o diário precisa do glibc 2.34 ou mais novo. Nada foi alterado. Para corrigir: execute o instalador em um linux baseado em glibc, como Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 ou qualquer versão mais nova.'
		;;
	pt-BR:glibc-too-old)
		_bs_lookup='este sistema tem o glibc {1}, e o diário precisa do glibc 2.34 ou mais novo. Nada foi alterado. Para corrigir: passe para uma versão que o inclua, como Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 ou qualquer versão mais nova, e depois execute este comando de novo.'
		;;
	pt-BR:cxx-missing)
		_bs_lookup='libstdc++.so.6 não foi encontrado, e o diário precisa do ambiente de execução C++ do GCC 11. Nada foi alterado. Para corrigir: instale libstdc++6 (Debian, Ubuntu) ou libstdc++ (Fedora, RHEL) e depois execute este comando de novo.'
		;;
	pt-BR:cxx-too-old)
		_bs_lookup='o ambiente de execução C++ deste sistema (libstdc++.so.6) é anterior ao GCC 11 (sem GLIBCXX_3.4.29), e o diário precisa do GCC 11 ou mais novo. Nada foi alterado. Para corrigir: atualize libstdc++6 (Debian, Ubuntu) ou libstdc++ (Fedora, RHEL) e depois execute este comando de novo.'
		;;
	pt-BR:libgomp-missing)
		_bs_lookup='libgomp.so.1 não foi encontrado, e o diário precisa dele. Nada foi alterado. Para corrigir: instale libgomp1 (Debian, Ubuntu) ou libgomp (Fedora, RHEL) e depois execute este comando de novo.'
		;;
	pt-BR:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 não foi encontrado, e o diário precisa dele. Nada foi alterado. Para corrigir: instale libgcc-s1 (Debian, Ubuntu) ou libgcc (Fedora, RHEL) e depois execute este comando de novo.'
		;;
	pt-BR:libz-missing)
		_bs_lookup='libz.so.1 não foi encontrado; instale essa biblioteca'
		;;
	id:installed)
		_bs_lookup='{1} {2} diinstal di {3}'
		;;
	id:path-not-updated)
		_bs_lookup='PATH tidak diperbarui (--no-path)'
		;;
	id:path-updated)
		_bs_lookup='PATH diperbarui di {1}'
		;;
	id:use-terminal-file)
		_bs_lookup='untuk menggunakan solstone di terminal ini: . {1}'
		;;
	id:new-terminals)
		_bs_lookup='terminal baru menemukan solstone. untuk menggunakannya di terminal ini: . ~/.profile'
		;;
	id:use-terminal-profile)
		_bs_lookup='untuk menggunakan solstone di terminal ini: . ~/.profile'
		;;
	id:then-version)
		_bs_lookup='lalu: {1} --version'
		;;
	id:finish-browser)
		_bs_lookup='selesaikan penyiapan di browser yang baru saja terbuka. jika Anda menutupnya, jalankan: solstone journal open /init'
		;;
	id:finish-command)
		_bs_lookup='selesaikan penyiapan: solstone journal open /init'
		;;
	id:browser-failed)
		_bs_lookup='browser tidak dapat dibuka. jalankan perintah di atas.'
		;;
	id:forward-ports)
		_bs_lookup='dari komputer lain, teruskan port jurnal melalui SSH:'
		;;
	id:replace-login)
		_bs_lookup='ganti YOUR_LOGIN dan JOURNAL_COMPUTER dengan login SSH dan alamat komputer ini, lalu biarkan terminal itu tetap terbuka.'
		;;
	id:print-url-init)
		_bs_lookup='lalu jalankan solstone journal open /init --print-url di komputer ini, dan buka tautan yang dicetaknya di komputer lain dalam satu menit.'
		;;
	id:next-app)
		_bs_lookup='berikutnya: tambahkan aplikasi solstone di komputer ini.'
		;;
	id:after-setup-gui)
		_bs_lookup='setelah penyiapan, jalankan solstone journal open /app/network/ dan pilih pasangkan perangkat untuk membuat tautan pemasangannya.'
		;;
	id:after-setup-headless)
		_bs_lookup='setelah penyiapan, jalankan solstone journal open /app/network/ --print-url di komputer ini, buka tautannya di komputer lain dalam satu menit, dan pilih pasangkan perangkat untuk membuat tautan pemasangannya.'
		;;
	id:linux-app)
		_bs_lookup='penyiapan aplikasi linux: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	id:verified-installed)
		_bs_lookup='{1} {2} terinstal dan terverifikasi di {3}'
		;;
	id:prune-left)
		_bs_lookup='versi yang lebih lama dibiarkan di tempatnya: {1}'
		;;
	id:prune-one)
		_bs_lookup='1 versi lebih lama dihapus; {1} dan dua versi yang diinstal sebelumnya tetap dipertahankan'
		;;
	id:prune-many)
		_bs_lookup='{1} versi lebih lama dihapus; {2} dan dua versi yang diinstal sebelumnya tetap dipertahankan'
		;;
	id:prune-retained)
		_bs_lookup='{1} direktori versi dipertahankan; current -> {2}'
		;;
	id:prune-retry)
		_bs_lookup='current berubah saat pemangkasan; coba lagi'
		;;
	id:models-unfinished)
		_bs_lookup='setup-failed: instalasi model belum selesai; jalankan {1}/bin/{2} install-models --variant auto, lalu jalankan ulang perintah install.sh yang sama ini untuk menyelesaikan penyiapan'
		;;
	id:setup-refused)
		_bs_lookup='penyiapan ditolak sebelum perubahan apa pun dilakukan dan target current sebelumnya dipulihkan; perbaiki penyebab penolakan, lalu jalankan ulang perintah install.sh yang sama ini'
		;;
	id:setup-pending)
		_bs_lookup='current tetap berada di versi kandidat dan bukti instalasinya menandai penyiapan masih menunggu; jalankan ulang perintah install.sh yang sama ini'
		;;
	id:receipt-pending)
		_bs_lookup='penyiapan selesai tetapi bukti instalasinya masih menunggu; jalankan ulang perintah install.sh yang sama ini'
		;;
	id:standalone-retired)
		_bs_lookup='untuk menginstal jurnal, jalankan: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}. tidak ada yang diubah'
		;;
	id:package-route)
		_bs_lookup='instalasi ini dimiliki oleh basis data paket; jalankan: {1}'
		;;
	id:upgrade-missing)
		_bs_lookup='tidak ada rute instalasi jurnal yang terdeteksi; jalankan perintah instalasi yang didokumentasikan tanpa --upgrade'
		;;
	id:downgrade)
		_bs_lookup='penurunan versi dan pengembalian ke versi sebelumnya tidak didukung; pembaruan hanya bergerak maju ({1} < {2})'
		;;
	id:newer-release)
		_bs_lookup='file yang terinstal tidak dapat diverifikasi dengan rilis yang ditandatangani. Instal rilis yang lebih baru.'
		;;
	id:version-compare)
		_bs_lookup='tidak dapat membandingkan {1} dengan {2}; instal ulang versi saat ini'
		;;
	id:home-unset)
		_bs_lookup='HOME tidak disetel'
		;;
	id:macos-app)
		_bs_lookup='macos menggunakan journal.app; instal dengan https://solstone.app/install.sh'
		;;
	id:os-name)
		_bs_lookup='os={1}'
		;;
	id:arch-name)
		_bs_lookup='arch={1}'
		;;
	id:prefix-not-dir)
		_bs_lookup='prefiks yang dipilih bukan direktori asli; biarkan apa adanya dan pilih --prefix lain'
		;;
	id:prefix-dot-segments)
		_bs_lookup='prefiks yang dipilih berisi segmen titik; pilih --prefix kanonis'
		;;
	id:prefix-unwritable)
		_bs_lookup='prefiks yang dipilih tidak dapat dibuat; pilih --prefix yang dapat ditulis'
		;;
	id:not-ours)
		_bs_lookup='{1}/current, {1}/versions, atau {1}/install-receipt bukan berasal dari instalasi solstone-journal yang terverifikasi, sehingga tidak ada yang diubah. Jika salah satunya tersisa dari instalasi sebelumnya, pindahkan ke tempat lain dan jalankan perintah ini lagi; jika tidak, pilih --prefix lain'
		;;
	id:both-routes)
		_bs_lookup='instalasi berbasis direktori dan instalasi paket sama-sama ada; biarkan keduanya apa adanya dan pilih salah satu'
		;;
	id:version-not-dir)
		_bs_lookup='jalur versi yang dipilih bukan direktori asli; biarkan apa adanya dan jalankan solstone journal setup'
		;;
	id:version-provenance)
		_bs_lookup='versi yang dipilih memiliki asal-usul yang tidak lengkap; biarkan apa adanya dan jalankan solstone journal setup'
		;;
	id:lane-receipt)
		_bs_lookup='pohon direktori yang diadopsi tidak memiliki bukti kanal rilis; jalankan ulang dengan --lane release, staging, atau dev'
		;;
	id:lock-stale)
		_bs_lookup='kunci instalasi yang usang tidak dapat dihapus; jika tidak ada install.sh yang berjalan, hapus {1} lalu coba lagi'
		;;
	id:lock-acquired)
		_bs_lookup='transaksi instalasi lain memperoleh {1}; tunggu hingga selesai, lalu coba lagi'
		;;
	id:lock-held)
		_bs_lookup='transaksi instalasi lain mungkin memegang {1}; tunggu hingga selesai, atau jika tidak ada install.sh yang berjalan, hapus hanya direktori kunci itu lalu coba lagi'
		;;
	id:path-changed)
		_bs_lookup='jalur versi yang dipilih berubah saat instalasi; coba lagi'
		;;
	id:path-changed-leave)
		_bs_lookup='jalur versi yang dipilih berubah saat instalasi; biarkan apa adanya dan coba lagi'
		;;
	id:versions-changed)
		_bs_lookup='{1}/versions berubah saat instalasi; coba lagi'
		;;
	id:unfinished-clear)
		_bs_lookup='instalasi sebelumnya yang belum selesai tidak dapat dibersihkan dari {1}/versions; coba lagi'
		;;
	id:unknown-argument)
		_bs_lookup='argumen tidak dikenal {1}'
		;;
	id:installer-outdated)
		_bs_lookup='install.sh ini (revisi {1}) merupakan versi yang lebih lama daripada revisi penginstal minimum untuk rilis ini ({2}); dapatkan penginstal terbaru: https://solstone.app/install.sh'
		;;
	id:flip-unrestored)
		_bs_lookup='pengalihan current gagal; target current sebelumnya tidak dapat dipulihkan; periksa {1}, lalu jalankan ulang perintah install.sh yang sama ini'
		;;
	id:setup-unrestored)
		_bs_lookup='penyiapan ditolak sebelum perubahan apa pun dilakukan; target current sebelumnya tidak dapat dipulihkan; periksa {1}, lalu jalankan ulang perintah install.sh yang sama ini'
		;;
	id:adopted-tree-hint)
		_bs_lookup='biarkan pohon direktori yang ada apa adanya dan jalankan solstone journal setup; jika tetap ditolak, pilih --prefix lain'
		;;
	id:floor-still-running)
		_bs_lookup='Instalasi saat ini tidak diubah dan tetap berjalan.'
		;;
	id:libc-undetermined)
		_bs_lookup='versi glibc tidak dapat ditentukan, dan jurnal memerlukan glibc 2.34 atau lebih baru. Tidak ada yang diubah. Untuk memperbaikinya: jalankan penginstal di linux berbasis glibc seperti Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35, atau rilis yang lebih baru.'
		;;
	id:glibc-too-old)
		_bs_lookup='sistem ini memiliki glibc {1}, dan jurnal memerlukan glibc 2.34 atau lebih baru. Tidak ada yang diubah. Untuk memperbaikinya: beralih ke rilis yang menyertakannya, seperti Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35, atau rilis yang lebih baru, lalu jalankan perintah ini lagi.'
		;;
	id:cxx-missing)
		_bs_lookup='libstdc++.so.6 tidak ditemukan, dan jurnal memerlukan runtime C++ GCC 11. Tidak ada yang diubah. Untuk memperbaikinya: instal libstdc++6 (Debian, Ubuntu) atau libstdc++ (Fedora, RHEL), lalu jalankan perintah ini lagi.'
		;;
	id:cxx-too-old)
		_bs_lookup='runtime C++ pada sistem ini (libstdc++.so.6) lebih lama daripada GCC 11 (tidak ada GLIBCXX_3.4.29), dan jurnal memerlukan GCC 11 atau lebih baru. Tidak ada yang diubah. Untuk memperbaikinya: perbarui libstdc++6 (Debian, Ubuntu) atau libstdc++ (Fedora, RHEL), lalu jalankan perintah ini lagi.'
		;;
	id:libgomp-missing)
		_bs_lookup='libgomp.so.1 tidak ditemukan, dan jurnal memerlukannya. Tidak ada yang diubah. Untuk memperbaikinya: instal libgomp1 (Debian, Ubuntu) atau libgomp (Fedora, RHEL), lalu jalankan perintah ini lagi.'
		;;
	id:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 tidak ditemukan, dan jurnal memerlukannya. Tidak ada yang diubah. Untuk memperbaikinya: instal libgcc-s1 (Debian, Ubuntu) atau libgcc (Fedora, RHEL), lalu jalankan perintah ini lagi.'
		;;
	id:libz-missing)
		_bs_lookup='libz.so.1 tidak ada; instal pustaka tersebut'
		;;
	ja:installed)
		_bs_lookup='{1} {2}を{3}にインストールしました'
		;;
	ja:path-not-updated)
		_bs_lookup='PATHは更新していません (--no-path)'
		;;
	ja:path-updated)
		_bs_lookup='{1}のPATHを更新しました'
		;;
	ja:use-terminal-file)
		_bs_lookup='このターミナルでsolstoneを使うには: . {1}'
		;;
	ja:new-terminals)
		_bs_lookup='新しいターミナルではsolstoneを使えます。このターミナルで使うには: . ~/.profile'
		;;
	ja:use-terminal-profile)
		_bs_lookup='このターミナルでsolstoneを使うには: . ~/.profile'
		;;
	ja:then-version)
		_bs_lookup='次に実行: {1} --version'
		;;
	ja:finish-browser)
		_bs_lookup='今開いたブラウザでセットアップを完了してください。閉じた場合は、次を実行してください: solstone journal open /init'
		;;
	ja:finish-command)
		_bs_lookup='セットアップを完了するには: solstone journal open /init'
		;;
	ja:browser-failed)
		_bs_lookup='ブラウザを開けませんでした。上のコマンドを実行してください。'
		;;
	ja:forward-ports)
		_bs_lookup='別のコンピューターから使うには、ジャーナルのポートをSSHで転送してください:'
		;;
	ja:replace-login)
		_bs_lookup='YOUR_LOGINとJOURNAL_COMPUTERを、このコンピューターのSSHのユーザー名とアドレスに置き換えて、そのターミナルを開いたままにしてください。'
		;;
	ja:print-url-init)
		_bs_lookup='次に、このコンピューターでsolstone journal open /init --print-urlを実行し、表示されたリンクを1分以内にもう一方のコンピューターで開いてください。'
		;;
	ja:next-app)
		_bs_lookup='次の手順: このコンピューターにsolstoneアプリを追加してください。'
		;;
	ja:after-setup-gui)
		_bs_lookup='セットアップのあとでsolstone journal open /app/network/を実行し、「デバイスをペアリング」を選んで、ペアリングリンクを作成してください。'
		;;
	ja:after-setup-headless)
		_bs_lookup='セットアップのあとで、このコンピューターでsolstone journal open /app/network/ --print-urlを実行してください。1分以内にもう一方のコンピューターでそのリンクを開き、「デバイスをペアリング」を選んで、ペアリングリンクを作成してください。'
		;;
	ja:linux-app)
		_bs_lookup='linuxアプリのセットアップ: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	ja:verified-installed)
		_bs_lookup='{3}にインストール済みの{1} {2}を検証しました'
		;;
	ja:prune-left)
		_bs_lookup='古いバージョンはそのまま残っています: {1}'
		;;
	ja:prune-one)
		_bs_lookup='古いバージョンを1個削除しました。{1}と、その前にインストールした2個のバージョンは残ります'
		;;
	ja:prune-many)
		_bs_lookup='古いバージョンを{1}個削除しました。{2}と、その前にインストールした2個のバージョンは残ります'
		;;
	ja:prune-retained)
		_bs_lookup='バージョンのディレクトリを{1}個残しました。current -> {2}'
		;;
	ja:prune-retry)
		_bs_lookup='古いバージョンの整理中にcurrentポインターが変更されました。もう一度お試しください'
		;;
	ja:models-unfinished)
		_bs_lookup='setup-failed: モデルのインストールが完了しませんでした。{1}/bin/{2} install-models --variant autoを実行してから、同じinstall.shコマンドをもう一度実行して、セットアップを完了してください'
		;;
	ja:setup-refused)
		_bs_lookup='セットアップは変更を加える前に拒否され、currentポインターの指す先は元に戻しました。拒否の原因を解決してから、同じinstall.shコマンドをもう一度実行してください'
		;;
	ja:setup-pending)
		_bs_lookup='currentポインターは候補のバージョンを指したままで、インストールの控えではセットアップが未完了になっています。同じinstall.shコマンドをもう一度実行してください'
		;;
	ja:receipt-pending)
		_bs_lookup='セットアップは完了しましたが、インストールの控えは未完了のままです。同じinstall.shコマンドをもう一度実行してください'
		;;
	ja:standalone-retired)
		_bs_lookup='何も変更していません。ジャーナルをインストールするには、次を実行してください: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}'
		;;
	ja:package-route)
		_bs_lookup='このインストールの所有元はパッケージデータベースです。次を実行してください: {1}'
		;;
	ja:upgrade-missing)
		_bs_lookup='インストール済みのジャーナルは検出されませんでした。ドキュメントにあるインストールコマンドを、--upgradeを付けずに実行してください'
		;;
	ja:downgrade)
		_bs_lookup='ダウングレードとロールバックには対応していません。アップデートできるのは新しいバージョンだけです ({1} < {2})'
		;;
	ja:newer-release)
		_bs_lookup='インストール済みのファイルを、署名付きリリースと照合できませんでした。より新しいリリースをインストールしてください。'
		;;
	ja:version-compare)
		_bs_lookup='{1}と{2}を比較できません。現在のバージョンを再インストールしてください'
		;;
	ja:home-unset)
		_bs_lookup='HOMEが設定されていません'
		;;
	ja:macos-app)
		_bs_lookup='macosではjournal.appを使います。次を使ってインストールしてください: https://solstone.app/install.sh'
		;;
	ja:os-name)
		_bs_lookup='os={1}'
		;;
	ja:arch-name)
		_bs_lookup='arch={1}'
		;;
	ja:prefix-not-dir)
		_bs_lookup='選択したインストール先は、実体のあるディレクトリではありません。そのままにして、別の--prefixを選んでください'
		;;
	ja:prefix-dot-segments)
		_bs_lookup='選択したインストール先のパスに「.」または「..」の要素が含まれています。正規の--prefixを選んでください'
		;;
	ja:prefix-unwritable)
		_bs_lookup='選択したインストール先を作成できませんでした。書き込める--prefixを選んでください'
		;;
	ja:not-ours)
		_bs_lookup='{1}/current、{1}/versions、または{1}/install-receiptが、検証済みのsolstone-journalのインストールによるものではないため、何も変更していません。以前のインストールで残ったものがある場合は、それを別の場所に移してから、このコマンドをもう一度実行してください。そうでない場合は、別の--prefixを選んでください'
		;;
	ja:both-routes)
		_bs_lookup='ディレクトリ形式のインストールとパッケージのインストールの両方があります。どちらもそのままにして、どちらか1つを選んでください'
		;;
	ja:version-not-dir)
		_bs_lookup='選択したバージョンのパスは、実体のあるディレクトリではありません。そのままにして、solstone journal setupを実行してください'
		;;
	ja:version-provenance)
		_bs_lookup='選択したバージョンは、由来の情報が不完全です。そのままにして、solstone journal setupを実行してください'
		;;
	ja:lane-receipt)
		_bs_lookup='引き継いだディレクトリツリーに、リリースチャンネルの控えがありません。--lane release、staging、またはdevを付けて、もう一度実行してください'
		;;
	ja:lock-stale)
		_bs_lookup='古くなったインストールのロックを削除できませんでした。実行中のinstall.shがなければ、{1}を削除してから、もう一度お試しください'
		;;
	ja:lock-acquired)
		_bs_lookup='別のインストール処理が{1}を取得しました。完了するまで待ってから、もう一度お試しください'
		;;
	ja:lock-held)
		_bs_lookup='別のインストール処理が{1}を保持している可能性があります。完了するまで待つか、実行中のinstall.shがなければそのロックのディレクトリだけを削除してから、もう一度お試しください'
		;;
	ja:path-changed)
		_bs_lookup='インストール中に、選択したバージョンのパスが変更されました。もう一度お試しください'
		;;
	ja:path-changed-leave)
		_bs_lookup='インストール中に、選択したバージョンのパスが変更されました。そのままにして、もう一度お試しください'
		;;
	ja:versions-changed)
		_bs_lookup='インストール中に{1}/versionsが変更されました。もう一度お試しください'
		;;
	ja:unfinished-clear)
		_bs_lookup='以前の未完了のインストールを{1}/versionsから削除できませんでした。もう一度お試しください'
		;;
	ja:unknown-argument)
		_bs_lookup='不明な引数です: {1}'
		;;
	ja:installer-outdated)
		_bs_lookup='このinstall.sh (リビジョン{1})は、このリリースに必要なインストーラーの最小リビジョン ({2})より古いバージョンです。最新のインストーラーを入手してください: https://solstone.app/install.sh'
		;;
	ja:flip-unrestored)
		_bs_lookup='currentポインターを切り替えられませんでした。指す先を元に戻すこともできませんでした。{1}を調べてから、同じinstall.shコマンドをもう一度実行してください'
		;;
	ja:setup-unrestored)
		_bs_lookup='セットアップは変更を加える前に拒否されました。currentポインターの指す先を元に戻せませんでした。{1}を調べてから、同じinstall.shコマンドをもう一度実行してください'
		;;
	ja:adopted-tree-hint)
		_bs_lookup='既存のディレクトリツリーはそのままにして、solstone journal setupを実行してください。それでも拒否される場合は、別の--prefixを選んでください'
		;;
	ja:floor-still-running)
		_bs_lookup='現在のインストールは変更していません。引き続き動作します。'
		;;
	ja:libc-undetermined)
		_bs_lookup='glibcのバージョンを特定できませんでした。ジャーナルにはglibc 2.34以降が必要です。何も変更していません。解決するには: Ubuntu 22.04、Debian 12、RHEL 9、Fedora 35、またはそれより新しいリリースなど、glibcベースのlinuxでインストーラーを実行してください。'
		;;
	ja:glibc-too-old)
		_bs_lookup='このシステムのglibcは{1}ですが、ジャーナルにはglibc 2.34以降が必要です。何も変更していません。解決するには: Ubuntu 22.04、Debian 12、RHEL 9、Fedora 35、またはそれより新しいリリースなど、対応するglibcを含むリリースに移行してから、このコマンドをもう一度実行してください。'
		;;
	ja:cxx-missing)
		_bs_lookup='libstdc++.so.6が見つかりませんでした。ジャーナルにはGCC 11のC++ランタイムが必要です。何も変更していません。解決するには: libstdc++6 (Debian、Ubuntu)またはlibstdc++ (Fedora、RHEL)をインストールしてから、このコマンドをもう一度実行してください。'
		;;
	ja:cxx-too-old)
		_bs_lookup='このシステムのC++ランタイム (libstdc++.so.6)はGCC 11より古く (GLIBCXX_3.4.29がありません)、ジャーナルにはGCC 11以降が必要です。何も変更していません。解決するには: libstdc++6 (Debian、Ubuntu)またはlibstdc++ (Fedora、RHEL)をアップデートしてから、このコマンドをもう一度実行してください。'
		;;
	ja:libgomp-missing)
		_bs_lookup='libgomp.so.1が見つかりませんでした。ジャーナルにはこのライブラリが必要です。何も変更していません。解決するには: libgomp1 (Debian、Ubuntu)またはlibgomp (Fedora、RHEL)をインストールしてから、このコマンドをもう一度実行してください。'
		;;
	ja:libgcc-missing)
		_bs_lookup='libgcc_s.so.1が見つかりませんでした。ジャーナルにはこのライブラリが必要です。何も変更していません。解決するには: libgcc-s1 (Debian、Ubuntu)またはlibgcc (Fedora、RHEL)をインストールしてから、このコマンドをもう一度実行してください。'
		;;
	ja:libz-missing)
		_bs_lookup='libz.so.1がありません。このライブラリをインストールしてください'
		;;
	ko:installed)
		_bs_lookup='{1} {2} 버전을 {3}에 설치했습니다'
		;;
	ko:path-not-updated)
		_bs_lookup='PATH 환경 변수를 업데이트하지 않았습니다(--no-path)'
		;;
	ko:path-updated)
		_bs_lookup='{1} 파일에서 PATH 환경 변수를 업데이트했습니다'
		;;
	ko:use-terminal-file)
		_bs_lookup='이 터미널에서 solstone을 사용하려면: . {1}'
		;;
	ko:new-terminals)
		_bs_lookup='새 터미널에서는 solstone을 사용할 수 있습니다. 이 터미널에서 사용하려면: . ~/.profile'
		;;
	ko:use-terminal-profile)
		_bs_lookup='이 터미널에서 solstone을 사용하려면: . ~/.profile'
		;;
	ko:then-version)
		_bs_lookup='그런 다음 실행: {1} --version'
		;;
	ko:finish-browser)
		_bs_lookup='방금 열린 브라우저에서 초기 설정을 완료하세요. 브라우저를 닫았다면 다음 명령을 실행하세요: solstone journal open /init'
		;;
	ko:finish-command)
		_bs_lookup='초기 설정 완료하기: solstone journal open /init'
		;;
	ko:browser-failed)
		_bs_lookup='브라우저를 열지 못했습니다. 위의 명령을 실행하세요.'
		;;
	ko:forward-ports)
		_bs_lookup='다른 컴퓨터에서 SSH 연결로 저널의 포트를 포워딩하세요:'
		;;
	ko:replace-login)
		_bs_lookup='YOUR_LOGIN 및 JOURNAL_COMPUTER 자리에 이 컴퓨터의 SSH 로그인 계정과 주소를 넣고, 그 터미널을 열어 두세요.'
		;;
	ko:print-url-init)
		_bs_lookup='그런 다음 이 컴퓨터에서 solstone journal open /init --print-url 명령을 실행하고, 출력된 링크를 1분 안에 다른 컴퓨터에서 여세요.'
		;;
	ko:next-app)
		_bs_lookup='다음 단계: 이 컴퓨터에 solstone 앱을 추가하세요.'
		;;
	ko:after-setup-gui)
		_bs_lookup='초기 설정을 마친 뒤 solstone journal open /app/network/ 명령을 실행하고 기기 페어링을 선택해 페어링 링크를 만드세요.'
		;;
	ko:after-setup-headless)
		_bs_lookup='초기 설정을 마친 뒤 이 컴퓨터에서 solstone journal open /app/network/ --print-url 명령을 실행하고, 1분 안에 다른 컴퓨터에서 링크를 연 다음 기기 페어링을 선택해 페어링 링크를 만드세요.'
		;;
	ko:linux-app)
		_bs_lookup='linux 앱 초기 설정: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	ko:verified-installed)
		_bs_lookup='{3}에 설치된 {1} {2} 버전을 검증했습니다'
		;;
	ko:prune-left)
		_bs_lookup='이전 버전은 그대로 남아 있습니다: {1}'
		;;
	ko:prune-one)
		_bs_lookup='이전 버전 1개를 제거했습니다. {1} 버전과 그 전에 설치한 버전 2개는 남습니다'
		;;
	ko:prune-many)
		_bs_lookup='이전 버전 {1}개를 제거했습니다. {2} 버전과 그 전에 설치한 버전 2개는 남습니다'
		;;
	ko:prune-retained)
		_bs_lookup='버전 디렉터리 {1}개를 남겨 두었습니다. current -> {2}'
		;;
	ko:prune-retry)
		_bs_lookup='이전 버전을 정리하는 동안 현재 버전 포인터(current)가 변경되었습니다. 다시 시도하세요'
		;;
	ko:models-unfinished)
		_bs_lookup='setup-failed: 모델 설치가 완료되지 않았습니다. {1}/bin/{2} install-models --variant auto 명령을 실행한 다음, 같은 install.sh 명령을 다시 실행해 초기 설정을 완료하세요'
		;;
	ko:setup-refused)
		_bs_lookup='초기 설정이 변경을 시작하기 전에 거부되었고, 현재 버전 포인터(current)를 이전 대상으로 되돌렸습니다. 거부된 원인을 해결한 다음 같은 install.sh 명령을 다시 실행하세요'
		;;
	ko:setup-pending)
		_bs_lookup='현재 버전 포인터(current)가 후보 버전을 그대로 가리키고 있으며, 그 설치 확인 기록에는 초기 설정이 끝나지 않은 것으로 표시되어 있습니다. 같은 install.sh 명령을 다시 실행하세요'
		;;
	ko:receipt-pending)
		_bs_lookup='초기 설정은 완료되었지만 설치 확인 기록은 완료되지 않은 상태로 남아 있습니다. 같은 install.sh 명령을 다시 실행하세요'
		;;
	ko:standalone-retired)
		_bs_lookup='아무것도 변경하지 않았습니다. 저널을 설치하려면 다음 명령을 실행하세요: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}'
		;;
	ko:package-route)
		_bs_lookup='이 설치는 패키지 데이터베이스에 속합니다. 다음 명령을 실행하세요: {1}'
		;;
	ko:upgrade-missing)
		_bs_lookup='설치된 저널을 감지하지 못했습니다. 문서에 있는 설치 명령을 --upgrade 옵션 없이 실행하세요'
		;;
	ko:downgrade)
		_bs_lookup='다운그레이드와 롤백은 지원하지 않습니다. 더 새로운 버전으로만 업데이트합니다({1} < {2})'
		;;
	ko:newer-release)
		_bs_lookup='설치된 파일을 서명된 릴리스와 대조해 검증하지 못했습니다. 더 새로운 릴리스를 설치하세요.'
		;;
	ko:version-compare)
		_bs_lookup='{1} 버전과 {2} 버전을 비교할 수 없습니다. 현재 버전을 다시 설치하세요'
		;;
	ko:home-unset)
		_bs_lookup='HOME 환경 변수가 설정되어 있지 않습니다'
		;;
	ko:macos-app)
		_bs_lookup='macos에서는 journal.app을 사용합니다. https://solstone.app/install.sh 스크립트로 설치하세요'
		;;
	ko:os-name)
		_bs_lookup='os={1}'
		;;
	ko:arch-name)
		_bs_lookup='arch={1}'
		;;
	ko:prefix-not-dir)
		_bs_lookup='선택한 설치 위치가 실제 디렉터리가 아닙니다. 그대로 두고 다른 --prefix 값을 선택하세요'
		;;
	ko:prefix-dot-segments)
		_bs_lookup='선택한 설치 위치의 경로에 '\''.'\'' 또는 '\''..'\'' 구성 요소가 있습니다. 표준 경로를 --prefix 값으로 선택하세요'
		;;
	ko:prefix-unwritable)
		_bs_lookup='선택한 설치 위치를 만들지 못했습니다. 쓸 수 있는 --prefix 값을 선택하세요'
		;;
	ko:not-ours)
		_bs_lookup='{1}/current, {1}/versions 또는 {1}/install-receipt 항목이 검증된 solstone-journal 설치에서 만든 것이 아니므로 아무것도 변경하지 않았습니다. 그중 이전 설치에서 남은 항목이 있으면 다른 곳으로 옮긴 다음 이 명령을 다시 실행하세요. 그렇지 않으면 다른 --prefix 값을 선택하세요'
		;;
	ko:both-routes)
		_bs_lookup='디렉터리 설치와 패키지 설치가 모두 있습니다. 둘 다 그대로 두고 하나를 선택하세요'
		;;
	ko:version-not-dir)
		_bs_lookup='선택한 버전 경로가 실제 디렉터리가 아닙니다. 그대로 두고 solstone journal setup 명령을 실행하세요'
		;;
	ko:version-provenance)
		_bs_lookup='선택한 버전의 출처 정보가 불완전합니다. 그대로 두고 solstone journal setup 명령을 실행하세요'
		;;
	ko:lane-receipt)
		_bs_lookup='넘겨받은 디렉터리 트리에 릴리스 채널 확인 기록이 없습니다. --lane release, staging 또는 dev 옵션을 붙여 다시 실행하세요'
		;;
	ko:lock-stale)
		_bs_lookup='오래된 설치 잠금을 제거하지 못했습니다. 실행 중인 install.sh 명령이 없으면 {1} 항목을 제거하고 다시 시도하세요'
		;;
	ko:lock-acquired)
		_bs_lookup='다른 설치 작업이 {1} 잠금을 획득했습니다. 끝날 때까지 기다린 다음 다시 시도하세요'
		;;
	ko:lock-held)
		_bs_lookup='다른 설치 작업이 {1} 잠금을 점유하고 있을 수 있습니다. 끝날 때까지 기다리거나, 실행 중인 install.sh 명령이 없으면 그 잠금 디렉터리만 제거한 다음 다시 시도하세요'
		;;
	ko:path-changed)
		_bs_lookup='설치하는 동안 선택한 버전 경로가 변경되었습니다. 다시 시도하세요'
		;;
	ko:path-changed-leave)
		_bs_lookup='설치하는 동안 선택한 버전 경로가 변경되었습니다. 그대로 두고 다시 시도하세요'
		;;
	ko:versions-changed)
		_bs_lookup='설치하는 동안 {1}/versions 디렉터리가 변경되었습니다. 다시 시도하세요'
		;;
	ko:unfinished-clear)
		_bs_lookup='끝나지 않은 이전 설치를 {1}/versions 디렉터리에서 제거하지 못했습니다. 다시 시도하세요'
		;;
	ko:unknown-argument)
		_bs_lookup='알 수 없는 인수: {1}'
		;;
	ko:installer-outdated)
		_bs_lookup='이 install.sh 스크립트(리비전 {1})는 이 릴리스에 필요한 최소 설치 프로그램 리비전({2})보다 이전 버전입니다. 최신 설치 프로그램을 받으세요: https://solstone.app/install.sh'
		;;
	ko:flip-unrestored)
		_bs_lookup='현재 버전 포인터(current)를 전환하지 못했고, 이전 대상으로 되돌리지도 못했습니다. {1} 항목을 살펴본 다음 같은 install.sh 명령을 다시 실행하세요'
		;;
	ko:setup-unrestored)
		_bs_lookup='초기 설정이 변경을 시작하기 전에 거부되었습니다. 현재 버전 포인터(current)를 이전 대상으로 되돌리지 못했습니다. {1} 항목을 살펴본 다음 같은 install.sh 명령을 다시 실행하세요'
		;;
	ko:adopted-tree-hint)
		_bs_lookup='기존 디렉터리 트리를 그대로 두고 solstone journal setup 명령을 실행하세요. 계속 거부되면 다른 --prefix 값을 선택하세요'
		;;
	ko:floor-still-running)
		_bs_lookup='현재 설치는 변경하지 않았으며 계속 실행됩니다.'
		;;
	ko:libc-undetermined)
		_bs_lookup='glibc 버전을 확인하지 못했습니다. 저널에는 glibc 2.34 이상이 필요합니다. 아무것도 변경하지 않았습니다. 해결 방법: glibc 기반 linux(예: Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 또는 더 새로운 릴리스)에서 설치 프로그램을 실행하세요.'
		;;
	ko:glibc-too-old)
		_bs_lookup='이 시스템에는 glibc {1} 버전이 있지만 저널에는 glibc 2.34 이상이 필요합니다. 아무것도 변경하지 않았습니다. 해결 방법: 필요한 glibc가 포함된 릴리스(예: Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 또는 더 새로운 릴리스)로 옮긴 다음 이 명령을 다시 실행하세요.'
		;;
	ko:cxx-missing)
		_bs_lookup='libstdc++.so.6 파일을 찾지 못했습니다. 저널에는 GCC 11 C++ 런타임이 필요합니다. 아무것도 변경하지 않았습니다. 해결 방법: libstdc++6(Debian, Ubuntu) 또는 libstdc++(Fedora, RHEL) 패키지를 설치한 다음 이 명령을 다시 실행하세요.'
		;;
	ko:cxx-too-old)
		_bs_lookup='이 시스템의 C++ 런타임(libstdc++.so.6)은 GCC 11보다 이전 버전이며(GLIBCXX_3.4.29 없음), 저널에는 GCC 11 이상이 필요합니다. 아무것도 변경하지 않았습니다. 해결 방법: libstdc++6(Debian, Ubuntu) 또는 libstdc++(Fedora, RHEL) 패키지를 업데이트한 다음 이 명령을 다시 실행하세요.'
		;;
	ko:libgomp-missing)
		_bs_lookup='libgomp.so.1 파일을 찾지 못했습니다. 저널에는 이 라이브러리가 필요합니다. 아무것도 변경하지 않았습니다. 해결 방법: libgomp1(Debian, Ubuntu) 또는 libgomp(Fedora, RHEL) 패키지를 설치한 다음 이 명령을 다시 실행하세요.'
		;;
	ko:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 파일을 찾지 못했습니다. 저널에는 이 라이브러리가 필요합니다. 아무것도 변경하지 않았습니다. 해결 방법: libgcc-s1(Debian, Ubuntu) 또는 libgcc(Fedora, RHEL) 패키지를 설치한 다음 이 명령을 다시 실행하세요.'
		;;
	ko:libz-missing)
		_bs_lookup='libz.so.1 파일이 없습니다. 이 라이브러리를 설치하세요'
		;;
	mr:installed)
		_bs_lookup='{3} येथे {1} {2} इंस्टॉल झाले'
		;;
	mr:path-not-updated)
		_bs_lookup='PATH अपडेट केला नाही (--no-path)'
		;;
	mr:path-updated)
		_bs_lookup='{1} मध्ये PATH अपडेट केला'
		;;
	mr:use-terminal-file)
		_bs_lookup='या टर्मिनलमध्ये solstone वापरण्यासाठी: . {1}'
		;;
	mr:new-terminals)
		_bs_lookup='नवीन टर्मिनलमध्ये solstone सापडते. या टर्मिनलमध्ये वापरण्यासाठी: . ~/.profile'
		;;
	mr:use-terminal-profile)
		_bs_lookup='या टर्मिनलमध्ये solstone वापरण्यासाठी: . ~/.profile'
		;;
	mr:then-version)
		_bs_lookup='नंतर: {1} --version'
		;;
	mr:finish-browser)
		_bs_lookup='आत्ताच उघडलेल्या ब्राउझरमध्ये सेटअप पूर्ण करा. तो बंद केला तर ही कमांड चालवा: solstone journal open /init'
		;;
	mr:finish-command)
		_bs_lookup='सेटअप पूर्ण करा: solstone journal open /init'
		;;
	mr:browser-failed)
		_bs_lookup='ब्राउझर उघडता आला नाही. वरील कमांड चालवा.'
		;;
	mr:forward-ports)
		_bs_lookup='दुसऱ्या कॉम्प्युटरवरून SSH वापरून जर्नलचे पोर्ट फॉरवर्ड करा:'
		;;
	mr:replace-login)
		_bs_lookup='YOUR_LOGIN आणि JOURNAL_COMPUTER च्या जागी या कॉम्प्युटरचे SSH लॉग-इनचे नाव आणि पत्ता टाका. ते टर्मिनल उघडे ठेवा.'
		;;
	mr:print-url-init)
		_bs_lookup='नंतर या कॉम्प्युटरवर solstone journal open /init --print-url चालवा आणि कमांडने दाखवलेली लिंक एका मिनिटात दुसऱ्या कॉम्प्युटरवर उघडा.'
		;;
	mr:next-app)
		_bs_lookup='पुढे: या कॉम्प्युटरवर solstone ॲप जोडा.'
		;;
	mr:after-setup-gui)
		_bs_lookup='सेटअपनंतर solstone journal open /app/network/ चालवा आणि पेअरिंग लिंक तयार करण्यासाठी "डिव्हाइस पेअर करा" निवडा.'
		;;
	mr:after-setup-headless)
		_bs_lookup='सेटअपनंतर या कॉम्प्युटरवर solstone journal open /app/network/ --print-url चालवा, ती लिंक एका मिनिटात दुसऱ्या कॉम्प्युटरवर उघडा आणि पेअरिंग लिंक तयार करण्यासाठी "डिव्हाइस पेअर करा" निवडा.'
		;;
	mr:linux-app)
		_bs_lookup='linux ॲप सेटअप: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	mr:verified-installed)
		_bs_lookup='{3} येथे {1} {2} इंस्टॉल झाल्याची पडताळणी झाली'
		;;
	mr:prune-left)
		_bs_lookup='जुन्या आवृत्त्या तशाच ठेवल्या आहेत: {1}'
		;;
	mr:prune-one)
		_bs_lookup='1 जुनी आवृत्ती काढून टाकली; {1} आणि त्यापूर्वी इंस्टॉल केलेल्या दोन आवृत्त्या राहतील'
		;;
	mr:prune-many)
		_bs_lookup='{1} जुन्या आवृत्त्या काढून टाकल्या; {2} आणि त्यापूर्वी इंस्टॉल केलेल्या दोन आवृत्त्या राहतील'
		;;
	mr:prune-retained)
		_bs_lookup='{1} आवृत्ती डिरेक्टरी ठेवल्या; current -> {2}'
		;;
	mr:prune-retry)
		_bs_lookup='जुन्या आवृत्त्या काढताना current बदलले; पुन्हा प्रयत्न करा'
		;;
	mr:models-unfinished)
		_bs_lookup='setup-failed: मॉडेल इंस्टॉलेशन पूर्ण झाले नाही; {1}/bin/{2} install-models --variant auto चालवा आणि नंतर सेटअप पूर्ण करण्यासाठी हीच install.sh कमांड पुन्हा चालवा'
		;;
	mr:setup-refused)
		_bs_lookup='कोणताही बदल करण्यापूर्वी सेटअप नाकारला गेला आणि आधीचे current लक्ष्य पूर्ववत केले; नाकारण्याचे कारण दूर करा आणि नंतर हीच install.sh कमांड पुन्हा चालवा'
		;;
	mr:setup-pending)
		_bs_lookup='current अजूनही प्रस्तावित आवृत्तीवर आहे आणि तिच्या पोचपावतीत सेटअप प्रलंबित असल्याची नोंद आहे; हीच install.sh कमांड पुन्हा चालवा'
		;;
	mr:receipt-pending)
		_bs_lookup='सेटअप पूर्ण झाला पण त्याची पोचपावती अजूनही प्रलंबित आहे; हीच install.sh कमांड पुन्हा चालवा'
		;;
	mr:standalone-retired)
		_bs_lookup='काहीही बदलले नाही. जर्नल इंस्टॉल करण्यासाठी ही कमांड चालवा: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}'
		;;
	mr:package-route)
		_bs_lookup='हे इंस्टॉलेशन पॅकेज डेटाबेसच्या ताब्यात आहे; ही कमांड चालवा: {1}'
		;;
	mr:upgrade-missing)
		_bs_lookup='इंस्टॉल केलेला कोणताही जर्नल मार्ग आढळला नाही; --upgrade शिवाय दस्तऐवजात दिलेली इंस्टॉल कमांड चालवा'
		;;
	mr:downgrade)
		_bs_lookup='आवृत्ती खाली नेण्याला किंवा जुन्या आवृत्तीवर परत जाण्याला सपोर्ट नाही; अपडेट फक्त पुढे जातात ({1} < {2})'
		;;
	mr:newer-release)
		_bs_lookup='साइन केलेल्या रिलीजशी इंस्टॉल केलेल्या फाइलची पडताळणी करता आली नाही. नवीन रिलीज इंस्टॉल करा.'
		;;
	mr:version-compare)
		_bs_lookup='{1} आणि {2} यांची तुलना करता येत नाही; सध्याची आवृत्ती पुन्हा इंस्टॉल करा'
		;;
	mr:home-unset)
		_bs_lookup='HOME सेट केलेले नाही'
		;;
	mr:macos-app)
		_bs_lookup='macos मध्ये journal.app वापरले जाते; ते इंस्टॉल करण्यासाठी ही लिंक वापरा: https://solstone.app/install.sh'
		;;
	mr:os-name)
		_bs_lookup='os={1}'
		;;
	mr:arch-name)
		_bs_lookup='arch={1}'
		;;
	mr:prefix-not-dir)
		_bs_lookup='निवडलेला प्रीफिक्स खरी डिरेक्टरी नाही; त्यात बदल करू नका आणि दुसरा --prefix निवडा'
		;;
	mr:prefix-dot-segments)
		_bs_lookup='निवडलेल्या प्रीफिक्समध्ये . किंवा .. हे भाग आहेत; थेट पूर्ण पाथ असलेला --prefix निवडा'
		;;
	mr:prefix-unwritable)
		_bs_lookup='निवडलेला प्रीफिक्स तयार करता आला नाही; लिहिण्याची परवानगी असलेला --prefix निवडा'
		;;
	mr:not-ours)
		_bs_lookup='{1}/current, {1}/versions किंवा {1}/install-receipt हे पडताळलेल्या solstone-journal इंस्टॉलेशनमधील नाहीत, त्यामुळे काहीही बदलले नाही. त्यांपैकी काही आधीच्या इंस्टॉलेशनमधून उरले असतील तर ते बाजूला हलवा आणि ही कमांड पुन्हा चालवा; नाहीतर दुसरा --prefix निवडा'
		;;
	mr:both-routes)
		_bs_lookup='डिरेक्टरी मार्ग आणि पॅकेज मार्ग असे दोन्ही आढळले; दोन्हीमध्ये बदल करू नका आणि त्यांपैकी एक निवडा'
		;;
	mr:version-not-dir)
		_bs_lookup='निवडलेला आवृत्ती पाथ खरी डिरेक्टरी नाही; त्यात बदल करू नका आणि solstone journal setup चालवा'
		;;
	mr:version-provenance)
		_bs_lookup='निवडलेल्या आवृत्तीच्या मूळ स्रोताची माहिती अपूर्ण आहे; त्या आवृत्तीत बदल करू नका आणि solstone journal setup चालवा'
		;;
	mr:lane-receipt)
		_bs_lookup='हस्तांतरित केलेल्या डिरेक्टरी ट्रीमध्ये रिलीज चॅनलची पोचपावती नाही; --lane release, staging किंवा dev वापरून पुन्हा चालवा'
		;;
	mr:lock-stale)
		_bs_lookup='जुने मार्ग लॉक काढून टाकता आले नाही; कोणतेही install.sh सुरू नसेल तर {1} काढून टाका आणि पुन्हा प्रयत्न करा'
		;;
	mr:lock-acquired)
		_bs_lookup='इतर एका इंस्टॉलेशन प्रक्रियेने {1} घेतले आहे; ती पूर्ण होण्याची वाट पहा आणि नंतर पुन्हा प्रयत्न करा'
		;;
	mr:lock-held)
		_bs_lookup='इतर एखादी इंस्टॉलेशन प्रक्रिया {1} वापरत असण्याची शक्यता आहे; ती पूर्ण होण्याची वाट पहा, किंवा कोणतेही install.sh सुरू नसेल तर तीच लॉक डिरेक्टरी काढून टाका आणि पुन्हा प्रयत्न करा'
		;;
	mr:path-changed)
		_bs_lookup='इंस्टॉलेशनदरम्यान निवडलेला आवृत्ती पाथ बदलला; पुन्हा प्रयत्न करा'
		;;
	mr:path-changed-leave)
		_bs_lookup='इंस्टॉलेशनदरम्यान निवडलेला आवृत्ती पाथ बदलला; त्यात बदल करू नका आणि पुन्हा प्रयत्न करा'
		;;
	mr:versions-changed)
		_bs_lookup='इंस्टॉलेशनदरम्यान {1}/versions बदलले; पुन्हा प्रयत्न करा'
		;;
	mr:unfinished-clear)
		_bs_lookup='{1}/versions मधून आधीचे अपूर्ण इंस्टॉलेशन साफ करता आले नाही; पुन्हा प्रयत्न करा'
		;;
	mr:unknown-argument)
		_bs_lookup='अज्ञात आर्ग्युमेंट {1}'
		;;
	mr:installer-outdated)
		_bs_lookup='हे install.sh (रिव्हिजन {1}) या रिलीजच्या किमान इंस्टॉलर रिव्हिजनपेक्षा ({2}) जुने आहे; नवीन इंस्टॉलर येथून घ्या: https://solstone.app/install.sh'
		;;
	mr:flip-unrestored)
		_bs_lookup='current बदलणे अयशस्वी झाले; आधीचे current लक्ष्य पूर्ववत करता आले नाही; {1} तपासा आणि नंतर हीच install.sh कमांड पुन्हा चालवा'
		;;
	mr:setup-unrestored)
		_bs_lookup='कोणताही बदल करण्यापूर्वी सेटअप नाकारला गेला; आधीचे current लक्ष्य पूर्ववत करता आले नाही; {1} तपासा आणि नंतर हीच install.sh कमांड पुन्हा चालवा'
		;;
	mr:adopted-tree-hint)
		_bs_lookup='सध्याच्या डिरेक्टरी ट्रीमध्ये बदल करू नका आणि solstone journal setup चालवा; तरीही सेटअप नाकारला गेला तर दुसरा --prefix निवडा'
		;;
	mr:floor-still-running)
		_bs_lookup='सध्याचे इंस्टॉलेशन बदललेले नाही आणि सुरूच आहे.'
		;;
	mr:libc-undetermined)
		_bs_lookup='glibc ची आवृत्ती ठरवता आली नाही आणि जर्नलसाठी glibc 2.34 किंवा त्याहून नवीन आवृत्ती आवश्यक आहे. काहीही बदलले नाही. उपाय: Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 किंवा कोणत्याही नवीन रिलीजसारख्या glibc-आधारित linux वर इंस्टॉलर चालवा.'
		;;
	mr:glibc-too-old)
		_bs_lookup='या सिस्टमवर glibc {1} आहे आणि जर्नलसाठी glibc 2.34 किंवा त्याहून नवीन आवृत्ती आवश्यक आहे. काहीही बदलले नाही. उपाय: ती आवृत्ती समाविष्ट असलेल्या रिलीजवर जा, उदाहरणार्थ Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 किंवा कोणत्याही नवीन रिलीजवर, आणि नंतर ही कमांड पुन्हा चालवा.'
		;;
	mr:cxx-missing)
		_bs_lookup='libstdc++.so.6 सापडली नाही आणि जर्नलसाठी GCC 11 चे C++ रनटाइम आवश्यक आहे. काहीही बदलले नाही. उपाय: libstdc++6 (Debian, Ubuntu) किंवा libstdc++ (Fedora, RHEL) इंस्टॉल करा आणि नंतर ही कमांड पुन्हा चालवा.'
		;;
	mr:cxx-too-old)
		_bs_lookup='या सिस्टमवरील C++ रनटाइम (libstdc++.so.6) GCC 11 पेक्षा जुने आहे (GLIBCXX_3.4.29 नाही) आणि जर्नलसाठी GCC 11 किंवा त्याहून नवीन आवश्यक आहे. काहीही बदलले नाही. उपाय: libstdc++6 (Debian, Ubuntu) किंवा libstdc++ (Fedora, RHEL) अपडेट करा आणि नंतर ही कमांड पुन्हा चालवा.'
		;;
	mr:libgomp-missing)
		_bs_lookup='libgomp.so.1 सापडली नाही आणि जर्नलला तिची गरज आहे. काहीही बदलले नाही. उपाय: libgomp1 (Debian, Ubuntu) किंवा libgomp (Fedora, RHEL) इंस्टॉल करा आणि नंतर ही कमांड पुन्हा चालवा.'
		;;
	mr:libgcc-missing)
		_bs_lookup='libgcc_s.so.1 सापडली नाही आणि जर्नलला तिची गरज आहे. काहीही बदलले नाही. उपाय: libgcc-s1 (Debian, Ubuntu) किंवा libgcc (Fedora, RHEL) इंस्टॉल करा आणि नंतर ही कमांड पुन्हा चालवा.'
		;;
	mr:libz-missing)
		_bs_lookup='libz.so.1 उपलब्ध नाही; ती लायब्ररी इंस्टॉल करा'
		;;
	vi:installed)
		_bs_lookup='đã cài {1} {2} tại {3}'
		;;
	vi:path-not-updated)
		_bs_lookup='không cập nhật PATH (--no-path)'
		;;
	vi:path-updated)
		_bs_lookup='đã cập nhật PATH trong {1}'
		;;
	vi:use-terminal-file)
		_bs_lookup='để dùng solstone trong terminal này: . {1}'
		;;
	vi:new-terminals)
		_bs_lookup='các terminal mới sẽ tìm thấy solstone. để dùng trong terminal này: . ~/.profile'
		;;
	vi:use-terminal-profile)
		_bs_lookup='để dùng solstone trong terminal này: . ~/.profile'
		;;
	vi:then-version)
		_bs_lookup='sau đó: {1} --version'
		;;
	vi:finish-browser)
		_bs_lookup='hoàn tất thiết lập trong trình duyệt vừa mở. nếu đóng trình duyệt, chạy: solstone journal open /init'
		;;
	vi:finish-command)
		_bs_lookup='hoàn tất thiết lập: solstone journal open /init'
		;;
	vi:browser-failed)
		_bs_lookup='không mở được trình duyệt. chạy lệnh ở trên.'
		;;
	vi:forward-ports)
		_bs_lookup='từ máy tính khác, chuyển tiếp các cổng của nhật ký qua SSH:'
		;;
	vi:replace-login)
		_bs_lookup='thay YOUR_LOGIN và JOURNAL_COMPUTER bằng tên đăng nhập SSH và địa chỉ của máy tính này, rồi giữ terminal đó mở.'
		;;
	vi:print-url-init)
		_bs_lookup='sau đó chạy solstone journal open /init --print-url trên máy tính này, rồi trong vòng một phút, dùng máy tính kia để mở liên kết mà lệnh in ra.'
		;;
	vi:next-app)
		_bs_lookup='tiếp theo: thêm ứng dụng solstone trên máy tính này.'
		;;
	vi:after-setup-gui)
		_bs_lookup='sau khi thiết lập xong, chạy solstone journal open /app/network/ và chọn "ghép nối thiết bị" để tạo liên kết ghép nối.'
		;;
	vi:after-setup-headless)
		_bs_lookup='sau khi thiết lập xong, chạy solstone journal open /app/network/ --print-url trên máy tính này, mở liên kết đó trên máy tính kia trong vòng một phút, và chọn "ghép nối thiết bị" để tạo liên kết ghép nối.'
		;;
	vi:linux-app)
		_bs_lookup='thiết lập ứng dụng linux: https://github.com/solpbc/solstone-linux/blob/main/INSTALL.md'
		;;
	vi:verified-installed)
		_bs_lookup='đã xác minh bản cài {1} {2} tại {3}'
		;;
	vi:prune-left)
		_bs_lookup='đã giữ nguyên các phiên bản cũ hơn: {1}'
		;;
	vi:prune-one)
		_bs_lookup='đã gỡ 1 phiên bản cũ hơn; giữ lại {1} và hai phiên bản đã cài trước đó'
		;;
	vi:prune-many)
		_bs_lookup='đã gỡ {1} phiên bản cũ hơn; giữ lại {2} và hai phiên bản đã cài trước đó'
		;;
	vi:prune-retained)
		_bs_lookup='đã giữ lại {1} thư mục phiên bản; current -> {2}'
		;;
	vi:prune-retry)
		_bs_lookup='current thay đổi trong khi dọn bớt; thử lại'
		;;
	vi:models-unfinished)
		_bs_lookup='setup-failed: chưa cài xong mô hình; chạy {1}/bin/{2} install-models --variant auto, rồi chạy lại chính lệnh install.sh này để hoàn tất thiết lập'
		;;
	vi:setup-refused)
		_bs_lookup='thiết lập đã từ chối trước khi thay đổi bất cứ thứ gì; đã khôi phục đích current trước đó; xử lý nguyên nhân từ chối, rồi chạy lại chính lệnh install.sh này'
		;;
	vi:setup-pending)
		_bs_lookup='current vẫn trỏ tới bản đề xuất và bản xác nhận của bản đề xuất đánh dấu thiết lập đang chờ; chạy lại chính lệnh install.sh này'
		;;
	vi:receipt-pending)
		_bs_lookup='đã hoàn tất thiết lập nhưng bản xác nhận vẫn đang chờ; chạy lại chính lệnh install.sh này'
		;;
	vi:standalone-retired)
		_bs_lookup='không có gì thay đổi. để cài nhật ký, chạy: curl -fsSL https://solstone.app/install.sh | sh -s -- --components {1}'
		;;
	vi:package-route)
		_bs_lookup='bản cài này do cơ sở dữ liệu gói quản lý; chạy: {1}'
		;;
	vi:upgrade-missing)
		_bs_lookup='không tìm thấy bản cài nhật ký nào; chạy lệnh cài trong hướng dẫn mà không kèm --upgrade'
		;;
	vi:downgrade)
		_bs_lookup='không hỗ trợ hạ cấp và quay lại phiên bản trước; bản cập nhật chỉ tiến lên ({1} < {2})'
		;;
	vi:newer-release)
		_bs_lookup='không xác minh được rằng các tệp đã cài khớp với bản phát hành đã ký. cài bản phát hành mới hơn.'
		;;
	vi:version-compare)
		_bs_lookup='không so sánh được {1} với {2}; cài lại phiên bản hiện tại'
		;;
	vi:home-unset)
		_bs_lookup='chưa đặt HOME'
		;;
	vi:macos-app)
		_bs_lookup='macos dùng journal.app; cài bằng https://solstone.app/install.sh'
		;;
	vi:os-name)
		_bs_lookup='os={1}'
		;;
	vi:arch-name)
		_bs_lookup='arch={1}'
		;;
	vi:prefix-not-dir)
		_bs_lookup='tiền tố đã chọn không phải thư mục thật; giữ nguyên và chọn --prefix khác'
		;;
	vi:prefix-dot-segments)
		_bs_lookup='tiền tố đã chọn chứa phân đoạn dấu chấm (. hoặc ..); chọn --prefix dạng chuẩn'
		;;
	vi:prefix-unwritable)
		_bs_lookup='không tạo được tiền tố đã chọn; chọn --prefix có thể ghi'
		;;
	vi:not-ours)
		_bs_lookup='{1}/current, {1}/versions hoặc {1}/install-receipt không phải từ bản cài solstone-journal đã xác minh, nên không có gì thay đổi. nếu bất kỳ mục nào còn lại từ bản cài trước đó, chuyển các mục đó sang chỗ khác rồi chạy lại lệnh này; nếu không, chọn --prefix khác'
		;;
	vi:both-routes)
		_bs_lookup='đã có cả tuyến theo cây và tuyến gói; giữ nguyên cả hai và chọn một tuyến'
		;;
	vi:version-not-dir)
		_bs_lookup='đường dẫn phiên bản đã chọn không phải thư mục thật; giữ nguyên và chạy solstone journal setup'
		;;
	vi:version-provenance)
		_bs_lookup='phiên bản đã chọn có nguồn gốc không đầy đủ; giữ nguyên phiên bản đó và chạy solstone journal setup'
		;;
	vi:lane-receipt)
		_bs_lookup='cây đã tiếp quản không có bản xác nhận kênh phát hành; chạy lại với --lane release, staging hoặc dev'
		;;
	vi:lock-stale)
		_bs_lookup='không xóa được khóa tuyến đã cũ; nếu không có install.sh nào đang chạy, xóa {1} rồi thử lại'
		;;
	vi:lock-acquired)
		_bs_lookup='một lượt cài khác đã nhận khóa {1}; chờ lượt đó xong, rồi thử lại'
		;;
	vi:lock-held)
		_bs_lookup='một lượt cài khác có thể đang giữ {1}; chờ lượt đó xong, hoặc nếu không có install.sh nào đang chạy thì xóa đúng thư mục khóa đó rồi thử lại'
		;;
	vi:path-changed)
		_bs_lookup='đường dẫn phiên bản đã chọn thay đổi trong lúc cài; thử lại'
		;;
	vi:path-changed-leave)
		_bs_lookup='đường dẫn phiên bản đã chọn thay đổi trong lúc cài; giữ nguyên và thử lại'
		;;
	vi:versions-changed)
		_bs_lookup='{1}/versions thay đổi trong lúc cài; thử lại'
		;;
	vi:unfinished-clear)
		_bs_lookup='không dọn được bản cài trước đó chưa xong trong {1}/versions; thử lại'
		;;
	vi:unknown-argument)
		_bs_lookup='đối số không rõ {1}'
		;;
	vi:installer-outdated)
		_bs_lookup='tệp install.sh này (bản sửa đổi {1}) cũ hơn mức sửa đổi tối thiểu của bản phát hành ({2}); tải trình cài đặt mới nhất: https://solstone.app/install.sh'
		;;
	vi:flip-unrestored)
		_bs_lookup='không chuyển được liên kết current; không khôi phục được đích current trước đó; kiểm tra {1}, rồi chạy lại chính lệnh install.sh này'
		;;
	vi:setup-unrestored)
		_bs_lookup='thiết lập đã từ chối trước khi thay đổi bất cứ thứ gì; không khôi phục được đích current trước đó; kiểm tra {1}, rồi chạy lại chính lệnh install.sh này'
		;;
	vi:adopted-tree-hint)
		_bs_lookup='giữ nguyên cây hiện tại và chạy solstone journal setup; nếu thiết lập vẫn bị từ chối, chọn --prefix khác'
		;;
	vi:floor-still-running)
		_bs_lookup='bản cài hiện tại giữ nguyên và vẫn đang chạy.'
		;;
	vi:libc-undetermined)
		_bs_lookup='không xác định được phiên bản glibc, và nhật ký cần glibc 2.34 trở lên. không có gì thay đổi. cách sửa: chạy trình cài đặt trên bản phân phối linux dùng glibc như Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 hoặc bất kỳ bản phát hành mới hơn nào.'
		;;
	vi:glibc-too-old)
		_bs_lookup='máy này có glibc {1}, và nhật ký cần glibc 2.34 trở lên. không có gì thay đổi. cách sửa: chuyển sang bản phát hành có sẵn glibc 2.34 trở lên, chẳng hạn Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 hoặc bất kỳ bản phát hành mới hơn nào, rồi chạy lại lệnh này.'
		;;
	vi:cxx-missing)
		_bs_lookup='không tìm thấy libstdc++.so.6, và nhật ký cần môi trường chạy C++ của GCC 11. không có gì thay đổi. cách sửa: cài libstdc++6 (Debian, Ubuntu) hoặc libstdc++ (Fedora, RHEL), rồi chạy lại lệnh này.'
		;;
	vi:cxx-too-old)
		_bs_lookup='môi trường chạy C++ trên máy này (libstdc++.so.6) cũ hơn GCC 11 (không có GLIBCXX_3.4.29), và nhật ký cần GCC 11 trở lên. không có gì thay đổi. cách sửa: cập nhật libstdc++6 (Debian, Ubuntu) hoặc libstdc++ (Fedora, RHEL), rồi chạy lại lệnh này.'
		;;
	vi:libgomp-missing)
		_bs_lookup='không tìm thấy libgomp.so.1, và nhật ký cần thư viện này. không có gì thay đổi. cách sửa: cài libgomp1 (Debian, Ubuntu) hoặc libgomp (Fedora, RHEL), rồi chạy lại lệnh này.'
		;;
	vi:libgcc-missing)
		_bs_lookup='không tìm thấy libgcc_s.so.1, và nhật ký cần thư viện này. không có gì thay đổi. cách sửa: cài libgcc-s1 (Debian, Ubuntu) hoặc libgcc (Fedora, RHEL), rồi chạy lại lệnh này.'
		;;
	vi:libz-missing)
		_bs_lookup='thiếu libz.so.1; cài thư viện đó'
		;;
	*)
		return 1
		;;
	esac
}
# END bootstrap catalog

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
			refuse release-invalid "$(bootstrap_text unknown-argument "$1")"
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
		refuse unsupported-platform "$(bootstrap_text home-unset)"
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
		*) refuse unsupported-platform "$(bootstrap_text arch-name "$_arch")" ;;
		esac
		;;
	darwin)
		refuse unsupported-platform "$(bootstrap_text macos-app)"
		;;
	*) refuse unsupported-platform "$(bootstrap_text os-name "$_os")" ;;
	esac
}

acquire_route_lock() {
	if [ -e "$PREFIX" ] || [ -L "$PREFIX" ]; then
		[ -d "$PREFIX" ] && [ ! -L "$PREFIX" ] \
			|| refuse route-unknown "$(bootstrap_text prefix-not-dir)"
	else
		mkdir -p "$PREFIX" || refuse route-unknown "$(bootstrap_text prefix-unwritable)"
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
					refuse route-busy "$(bootstrap_text lock-stale "$ROUTE_LOCK")"
				}
			mkdir "$ROUTE_LOCK" 2>/dev/null \
				|| {
					umask "$_old_umask"
					refuse route-busy "$(bootstrap_text lock-acquired "$ROUTE_LOCK")"
				}
		else
			umask "$_old_umask"
			refuse route-busy "$(bootstrap_text lock-held "$ROUTE_LOCK")"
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
		|| refuse route-unknown "$(bootstrap_text prefix-dot-segments)"
	[ ! -L "$PREFIX" ] \
		|| refuse route-unknown "$(bootstrap_text prefix-not-dir)"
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

# Return the installed desktop verifier only for a complete release tree.
# During a first journal or cli addition, permit precisely the extra pending
# section written by the platform installer before the bootstrap runs.
pq_desktop_verifier() (
    pdv_data=$1 pdv_prefix=$2 pdv_arch=$3 pdv_origin=$4 pdv_pending=$5 pdv_version=$6
    pdv_receipt="$pdv_data/install.conf"
    pdv_uid=$(PATH=/usr/sbin:/usr/bin:/sbin:/bin id -u) || exit 1
    [ "$pdv_uid" -gt 0 ] || exit 1
    [ -d "$pdv_data" ] && [ ! -L "$pdv_data" ] && [ -f "$pdv_receipt" ] && [ ! -L "$pdv_receipt" ] || exit 1
    for pdv_other in /etc/solstone/install.conf "$HOME/.local/solstone-journal/install-receipt" "$pdv_prefix/install-receipt" "$pdv_prefix/current"; do
        [ ! -e "$pdv_other" ] && [ ! -L "$pdv_other" ] || exit 1
    done
    [ "$pdv_prefix" != / ] && [ "$(readlink -f -- "$pdv_prefix")" = "$pdv_prefix" ] || exit 1
    pdv_values=$(LC_ALL=C awk -v prefix="$pdv_prefix" -v arch="$pdv_arch" -v origin="$pdv_origin" -v pending="$pdv_pending" -v version="$pdv_version" '
        function uint(v) {
            return v ~ /^(0|[1-9][0-9]*)$/ && (length(v)<20 || (length(v)==20 && ("x" v)<="x18446744073709551615"))
        }
        function semver(v, p) {return split(v,p,/[.]/)==3 && uint(p[1]) && uint(p[2]) && uint(p[3])}
        function coord(v, p,n) {
            n=split(v,p,/-r/)
            return semver(p[1]) && (n==1 || (n==2 && uint(p[2]) && p[2]!="0"))
        }
        function newer(v,w, p,q,i) {
            if (split(v,p,/[.]|-r/)==3) p[4]="0"
            if (split(w,q,/[.]|-r/)==3) q[4]="0"
            for (i=1; i<=4; i++) {
                if (length(p[i])!=length(q[i])) return length(p[i])>length(q[i])
                if (("x" p[i])!=("x" q[i])) return ("x" p[i])>("x" q[i])
            }
            return 0
        }
        function common(s) {
            return a[s,"prefix"]==prefix && a[s,"origin"]==origin && a[s,"arch"]==arch &&
                a[s,"lane"]=="release" && a[s,"route"]=="tree" && coord(a[s,"platform_version"]) &&
                uint(a[s,"installer_revision"]) && a[s,"installer_revision"]+0>=37
        }
        function signed_tree(s) {
            return common(s) && (a[s,"verification"]=="minisign" || a[s,"verification"]=="minisign+ml-dsa-65")
        }
        /^$/ {next}
        /^\[/ {if (seen[$0]++) bad=1; s=$0; n++; next}
        {
            split_at=index($0,"=")
            key=substr($0,1,split_at-1)
            if (s=="" || split_at<2 || key !~ /^[a-z0-9_]+$/ || ((s,key) in a)) bad=1
            a[s,key]=substr($0,split_at+1)
        }
        END {
            h="[solstone]"; d="[component:desktop]"; j="[component:" pending "]"
            if (bad || n!=(pending=="" ? 2 : 3) || !signed_tree(h) || !signed_tree(d) ||
                a[h,"schema_version"]!="1" || a[h,"phase"]!="complete" ||
                a[d,"role"]!="desktop" || a[d,"status"]!="installed" ||
                a[d,"no_start"] !~ /^[01]$/ || a[d,"no_path"] !~ /^[01]$/) exit 1
            if (pending!="" && (pending !~ /^(journal|cli)$/ || !common(j) || a[j,"role"]!=pending ||
                a[j,"status"]!="pending" || !((j,"prior_version") in a) || a[j,"prior_version"]!="" ||
                !semver(a[j,"version"]) || (version!="" && a[j,"version"]!=version))) exit 1
            v=a[d,"version"]; t=a[d,"current_target"]; r=a[d,"executable_relpath"]; sha=a[d,"executable_sha256"]
            archive=a[d,"archive_sha256"]
            if (newer(a[d,"platform_version"],a[h,"platform_version"]) ||
                length(archive)!=64 || archive !~ /^[0-9a-f]+$/ || t!=v "-" substr(archive,1,12)) exit 1
            if (!semver(v) || index(t,v "-")!=1 || length(t)!=length(v)+13 || substr(t,length(v)+2) !~ /^[0-9a-f]+$/ ||
                length(sha)!=64 || sha !~ /^[0-9a-f]+$/ ||
                a[d,"current"]!=prefix "/opt/solstone/desktop/current" ||
                a[d,"public_path"]!=prefix "/bin/solstone-linux" ||
                (r!="solstone-linux" && r!="bin/solstone-linux" && r!="usr/bin/solstone-linux" &&
                 r!="solstone-linux-" v "-linux-" arch "/bin/solstone-linux")) exit 1
            print t, r, sha
        }
    ' "$pdv_receipt") || exit 1
    # All three words have passed an ASCII allowlist.
    pdv_target=${pdv_values%% *}
    pdv_rel=${pdv_values#* }
    pdv_rel=${pdv_rel% *}
    pdv_sha=${pdv_values##* }
    pdv_root="$pdv_prefix/opt/solstone/desktop"
    pdv_public="$pdv_prefix/bin/solstone-linux"
    pdv_bin="$pdv_root/$pdv_target/$pdv_rel"
    [ "$(readlink -- "$pdv_root/current")" = "$pdv_target" ] &&
        [ "$(readlink -- "$pdv_public")" = "$pdv_root/current/$pdv_rel" ] &&
        [ "$(readlink -f -- "$pdv_prefix/bin")" = "$pdv_prefix/bin" ] &&
        [ "$(readlink -f -- "$pdv_public")" = "$pdv_bin" ] &&
        [ -f "$pdv_bin" ] && [ -x "$pdv_bin" ] && [ ! -L "$pdv_bin" ] || exit 1
    pdv_sum=$(sha256sum < "$pdv_bin") || exit 1
    [ "${pdv_sum%% *}" = "$pdv_sha" ] || exit 1
    printf '%s\n' "$pdv_bin"
)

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
	*) refuse unsupported-platform "$(bootstrap_text arch-name "$_real_arch")" ;;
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
		refuse lane-unknown "$(bootstrap_text lane-receipt)"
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
	_desktop_add=0
	if [ "$ROUTE" = fresh ] && [ "$_is_root" -eq 0 ] && [ "$PREFIX_EXPLICIT" -eq 1 ] \
		&& [ "$PQ_EXPLICIT_SEEN" -eq 1 ] && [ -n "$PQ_STATE_DIR" ] && [ -z "$ARCHIVE" ] \
		&& [ "$LANE" = release ] && [ "$ORIGIN" = "https://${ORIGIN_HOST}" ] && [ -n "$VERSION" ]; then
		_desktop_add=1
	elif [ "$ROUTE" != tree ]; then
		refuse pq-verifier-missing "explicit ML-DSA-65 flags require an existing verified installation at ${PREFIX}"
	fi
	if [ "$INSTALLED_SIGNATURE" = skipped ]; then
		refuse pq-verifier-missing "cannot execute verifier from an unverified installation"
	fi
	if [ "$_desktop_add" -eq 1 ]; then
		_desktop_verifier=$(pq_desktop_verifier "$_data_dir" "$PREFIX" "$_real_arch" "$ORIGIN" "$ROLE" "$VERSION") \
			|| refuse pq-verifier-missing "cannot execute verifier from an unverified installation"
		[ "$_desktop_verifier" = "$PQ_VERIFIER" ] || refuse pq-verifier-missing "cannot execute verifier from an unverified installation"
	fi
	if [ "$_is_root" -eq 1 ]; then
		pq_check_root_dir_provenance "$PREFIX" 0 \
			|| refuse pq-verification-failed "prefix failed root provenance check: ${PREFIX}"
	fi
	if [ "$_desktop_add" -eq 1 ]; then
		PQ_VERIFIER=$_desktop_verifier
	elif [ -n "$PQ_VERIFIER" ]; then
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
		refuse installer-outdated "$(bootstrap_text installer-outdated "$BOOTSTRAP_REVISION" "$_min_bootstrap")"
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
	publish_signal_receipt || true
	SETUP_TRANSACTION_ACTIVE=0
	refuse setup-failed "$1"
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
			bootstrap_line out finish-browser
		else
			bootstrap_line out finish-command
			bootstrap_line out browser-failed
		fi
	else
		bootstrap_line out finish-command
		if [ -n "$_handoff_port" ]; then
			# The agent door is 7659 because convey status does not report it.
			bootstrap_line out forward-ports
			printf '  ssh -N -L %s:127.0.0.1:%s -L 7659:127.0.0.1:7659 YOUR_LOGIN@JOURNAL_COMPUTER\n' "$_handoff_port" "$_handoff_port"
			bootstrap_line out replace-login
			bootstrap_line out print-url-init
		fi
	fi
	bootstrap_line out next-app
	if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
		bootstrap_line out after-setup-gui
	else
		bootstrap_line out after-setup-headless
	fi
	bootstrap_line out linux-app
}

report_success() {
	_prefix=$1
	bootstrap_line out installed "$PRODUCT" "$VERSION" "$_prefix"
	printf 'lane=%s\n' "$LANE"
	printf 'current -> %s\n' "$(readlink "$_prefix/current")"
	if [ "$NO_PATH" -eq 1 ]; then
		bootstrap_line out path-not-updated
	elif [ -n "${SOLSTONE_PROFILE:-}" ]; then
		bootstrap_line out path-updated "$SOLSTONE_PROFILE"
		bootstrap_line out use-terminal-file "$SOLSTONE_PROFILE"
	else
		bootstrap_line out path-updated "${PROFILE_WRITTEN:-~/.profile}"
		# A cli install with no shell rc file has only ~/.profile, which a new
		# terminal window does not read.
		if [ "$ROLE" = journal ] || [ "$PROFILE_RC" -eq 1 ]; then
			bootstrap_line out new-terminals
		else
			bootstrap_line out use-terminal-profile
		fi
	fi
	bootstrap_line out then-version "$(journal_command_for_version "$VERSION")"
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
	REFUSAL_HINT=$(bootstrap_text adopted-tree-hint)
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
		refuse route-unknown "$(bootstrap_text version-not-dir)"
	fi
	if [ ! -f "$_dest/.release" ] || [ -L "$_dest/.release" ] \
		|| [ ! -f "$_dest/.archive-sha256" ] || [ -L "$_dest/.archive-sha256" ]; then
		refuse route-unknown "$(bootstrap_text version-provenance)"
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
	bootstrap_line out prune-left "$(tail -n 1 "$WORK/prune.err")"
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
			|| refuse prune-unsafe "$(bootstrap_text prune-retry)"
		_live_current=$PREFIX/$_live_link
		[ "$_candidate" != "$_live_current" ] \
			|| refuse prune-unsafe "$(bootstrap_text prune-retry)"
		version_dir_in_use "$_candidate" && continue
		rm -rf -- "$_candidate"
		_removed=$((_removed + 1))
	done
	IFS=$_oldifs
	if [ "$_prune_mode" = after-install ]; then
		case $_removed in
		0) ;;
		1) bootstrap_line out prune-one "$VERSION" ;;
		*) bootstrap_line out prune-many "$_removed" "$VERSION" ;;
		esac
		return 0
	fi
	_count=$(find "$PREFIX/versions" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
	bootstrap_line out prune-retained \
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
	# Compare stdout only: a shell or loader may warn on stderr (bash does for an LC_ALL locale the machine lacks).
	[ -x "$_dest/bin/solstone" ] || refuse candidate-invalid "missing or non-executable bin/solstone"
	if pq_is_root; then
		_j_out=$(PATH="$TRUSTED_ROOT_PATH" run_journal_at "$_dest" "$_ver" --version) || refuse candidate-invalid "journal version command failed"
	else
		_j_out=$(run_journal_at "$_dest" "$_ver" --version) || refuse candidate-invalid "journal version command failed"
	fi
	[ "$_j_out" = "journal (solstone) ${_ver}" ] || refuse candidate-invalid "journal version mismatch: expected 'journal (solstone) ${_ver}', got '${_j_out}'"
	if pq_is_root; then
		_s_out=$(PATH="$TRUSTED_ROOT_PATH" "$_dest/bin/solstone" --version) || refuse candidate-invalid "bin/solstone --version failed"
	else
		_s_out=$("$_dest/bin/solstone" --version) || refuse candidate-invalid "bin/solstone --version failed"
	fi
	[ "$_s_out" = "solstone ${_ver}" ] || refuse candidate-invalid "bin/solstone version mismatch: expected 'solstone ${_ver}', got '${_s_out}'"
}

# `current` moves before setup runs and before the receipt is published. A hard
# stop in between (power loss, SIGKILL) leaves the new tree selected under the
# old tree's complete receipt. A receipt without a version proves nothing.
receipt_names_another_tree() {
	[ -n "${RECEIPT_VERSION:-}" ] && [ "$RECEIPT_VERSION" != "$INSTALLED_VERSION" ]
}

# Two builds of one version share a receipt version, so there only the marker
# can tell. That it exists is all it says here: nothing written in it is used.
has_transaction_marker() {
	for _marker in "$1"/.install-transaction-*; do
		[ ! -f "$_marker" ] || [ -L "$_marker" ] || return 0
	done
	return 1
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
	RECEIPT_VERSION=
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
			RECEIPT_VERSION=$_value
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
		positive_tree_release || refuse route-unknown "$(bootstrap_text not-ours "$PREFIX")"
		[ "$_package_present" -eq 0 ] || refuse route-unknown "$(bootstrap_text both-routes)"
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
		refuse package-route "$(bootstrap_text package-route "$_package_command")"
	elif [ "$UPGRADE" -eq 1 ]; then
		refuse upgrade-not-installed "$(bootstrap_text upgrade-missing)"
	fi
	# Run by itself with its default prefix, this installer only updates a
	# journal it installed before. New installs come from the main installer,
	# which runs this one with a prefix of its own.
	if [ "$ROUTE" = fresh ] && [ "$PREFIX_EXPLICIT" -eq 0 ] && [ -z "$ARCHIVE" ]; then
		refuse standalone-retired "$(bootstrap_text standalone-retired "$ROLE")"
	fi
	case $LANE in
	release | staging | dev | unknown) ;;
	*) refuse lane-invalid "$LANE" ;;
	esac
	[ "$PRUNE" -eq 0 ] || return 0
	if [ "$LANE" = unknown ] && [ -z "$ARCHIVE" ]; then
		refuse lane-unknown "$(bootstrap_text lane-receipt)"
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
	# SOLSTONE_LOCALE stays on this command too, so only setup narrates in the chosen language.
	_rs_handoff=0
	if [ "$ROLE" = journal ] && [ "$UPGRADE" -eq 0 ] && [ "$NO_START" -eq 0 ] && [ "${SOLSTONE_INSTALLER_NO_HANDOFF:-0}" != 1 ]; then
		_rs_handoff=1
	fi
	if [ -n "${_bs_setup_locale-}" ] && [ "$_rs_handoff" -eq 1 ]; then
		SOLSTONE_LOCALE="$_bs_setup_locale" SOLSTONE_INSTALLER_NO_HANDOFF=1 PATH="$_dest/bin:$PATH" run_journal_at "$_dest" "$VERSION" setup "$@"
	elif [ "$_rs_handoff" -eq 1 ]; then
		SOLSTONE_INSTALLER_NO_HANDOFF=1 PATH="$_dest/bin:$PATH" run_journal_at "$_dest" "$VERSION" setup "$@"
	elif [ -n "${_bs_setup_locale-}" ]; then
		SOLSTONE_LOCALE="$_bs_setup_locale" PATH="$_dest/bin:$PATH" run_journal_at "$_dest" "$VERSION" setup "$@"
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
		_rf_detail="${_rf_detail} $(bootstrap_text floor-still-running)"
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
			refuse_floor libc-undetermined "$(bootstrap_text libc-undetermined)"
		fi
		case $SOLSTONE_LIBC_VERSION in
		*[!0-9.]* | .* | *. | *..* | "")
			refuse_floor libc-undetermined "$(bootstrap_text libc-undetermined)"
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
			refuse_floor libc-undetermined "$(bootstrap_text libc-undetermined)"
		fi
		case $_libc_version in
		*[!0-9.]* | .* | *. | *..* | "")
			refuse_floor libc-undetermined "$(bootstrap_text libc-undetermined)"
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
		refuse_floor glibc-too-old "$(bootstrap_text glibc-too-old "$_libc_version")"
	fi

	if [ "$_libstdcxx_symbols" = "missing" ]; then
		refuse_floor cxx-runtime-missing "$(bootstrap_text cxx-missing)"
	fi

	case $_libstdcxx_symbols in
	*" GLIBCXX_3.4.29 "*) ;;
	*)
		refuse_floor cxx-runtime-too-old "$(bootstrap_text cxx-too-old)"
		;;
	esac

	if [ "$_has_libgomp" -ne 1 ]; then
		refuse_floor runtime-library-missing "$(bootstrap_text libgomp-missing)"
	fi

	if [ "$_has_libgcc_s" -ne 1 ]; then
		refuse_floor runtime-library-missing "$(bootstrap_text libgcc-missing)"
	fi

	if [ "$_has_libz" -ne 1 ]; then
		refuse_floor runtime-library-missing "$(bootstrap_text libz-missing)"
	fi
}

main() {
	_bs_requested=${SOLSTONE_INSTALL_LANG-}
	unset SOLSTONE_INSTALL_LANG
	if pq_is_root; then
		PATH="$TRUSTED_ROOT_PATH"
		export PATH
	fi
	bootstrap_init_lang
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
		|| refuse route-busy "$(bootstrap_text versions-changed "$PREFIX")"
	rm -rf -- "$PREFIX/versions" \
		|| refuse route-busy "$(bootstrap_text unfinished-clear "$PREFIX")"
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
			|| refuse candidate-invalid "$(bootstrap_text newer-release)"
	fi
fi

DOWNGRADE=0
if [ "$ROUTE" = tree ] && [ "$VERSION" != "$INSTALLED_VERSION" ]; then
	if version_is_older "$VERSION" "$INSTALLED_VERSION"; then
		DOWNGRADE=1
	else
		_version_order=$?
		[ "$_version_order" -eq 1 ] \
			|| refuse version-order-unknown "$(bootstrap_text version-compare "$VERSION" "$INSTALLED_VERSION")"
	fi
fi
if [ "$DOWNGRADE" -eq 1 ]; then
	refuse downgrade-refused "$(bootstrap_text downgrade "$VERSION" "$INSTALLED_VERSION")"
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
# needs to change. A selected tree whose install was cut off is not that: it
# goes through setup and gets its own receipt below.
UNFINISHED=0
if [ "$ROUTE" = tree ]; then
	if receipt_names_another_tree || has_transaction_marker "$INSTALLED_DEST"; then
		UNFINISHED=1
	fi
fi
if [ "$UNFINISHED" -eq 0 ] && [ -e "$DEST" ] && [ -L "$CURRENT" ]; then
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
				bootstrap_line out verified-installed "$PRODUCT" "$VERSION" "$PREFIX"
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
		refuse route-busy "$(bootstrap_text path-changed)"
	fi
	if ! destination_is_transaction_owned; then
		if path_is_transaction_owned "$DEST_NESTED_PARTIAL" "$DEST_NESTED_MARKER"; then
			rm -rf -- "$DEST_NESTED_PARTIAL"
		fi
		PARTIAL=
		DEST_MOVE_PENDING=0
		refuse route-busy "$(bootstrap_text path-changed-leave)"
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
			refuse_after_rollback_failure "$(bootstrap_text flip-unrestored "$CURRENT")"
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
_final_service_policy=start
[ "$NO_START" -eq 0 ] || _final_service_policy=no-start
# An updater takes over only a journal with a start policy on its receipt. If
# the receipt this replaces had one for an unfinished install, finishing it must
# not come to need the owner, however many tries it takes.
_pending_service_policy=none
if [ "$UNFINISHED" -eq 1 ] || { [ "${RECEIPT_FOUND:-0}" -eq 1 ] \
	&& [ "$INSTALLED_SETUP_STATUS" = pending ] && [ "$INSTALLED_SERVICE_POLICY" != none ]; }; then
	_pending_service_policy=$_final_service_policy
fi
stage_receipt "$PREFIX" "pending" "journal" "$_pending_service_policy" "$_init_journal_state"
SETUP_TRANSACTION_ACTIVE=1
if ! flip_current "$PREFIX" "$DEST"; then
	if ! restore_previous_current; then
		refuse_after_rollback_failure "$(bootstrap_text flip-unrestored "$CURRENT")"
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
		# Going back is only right when a finished install is there to go
		# back to. Otherwise this build stays selected with its own pending
		# receipt, and the same command can finish it.
		if [ "$UNFINISHED" -eq 0 ]; then
			if ! restore_previous_current; then
				refuse_after_rollback_failure "$(bootstrap_text setup-unrestored "$CURRENT")"
			fi
			SETUP_TRANSACTION_ACTIVE=0
			refuse setup-failed "$(bootstrap_text setup-refused)"
		fi
		;;
	esac
	publish_receipt "$PREFIX"
	SETUP_TRANSACTION_ACTIVE=0
	if [ "$_setup_status" -eq 80 ]; then
		bootstrap_line err models-unfinished "$CURRENT" "$(journal_command_for_version "$VERSION")"
		exit 80
	fi
	refuse setup-failed "$(bootstrap_text setup-pending)"
fi
if ! mark_receipt_complete "$PREFIX" "$_final_service_policy"; then
	publish_receipt "$PREFIX"
	SETUP_TRANSACTION_ACTIVE=0
	refuse receipt-invalid "$(bootstrap_text receipt-pending)"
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
