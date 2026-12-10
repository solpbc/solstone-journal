#!/bin/sh
# Keep build-host rpaths out of shipped Mach-O files.
#
# Swift executables linked by the Xcode 27 toolchain carry absolute LC_RPATH entries
# for the build host (.../Xcode-*.app/.../swift-6.2/macosx and the MetalToolchain
# cryptex mount under /var/run). Nothing loads through them, but on a new owner's Mac
# XProtect's first-launch scan of a quarantined app fails any rpath it cannot resolve
# ("failed on rPathCmd ... (path not found)"), and Gatekeeper then refuses to open the
# app: "Apple could not verify ... is free of malware". Updates over Sparkle carry no
# quarantine and never see it. Shipped in every release from 2.0.61 to 2.0.93.
#
# Allowed rpaths: @-relative (@executable_path, @loader_path), /usr/lib, /System.
#
#   strip-build-rpaths.sh strip <mach-o>...  delete every other rpath (run before codesign)
#   strip-build-rpaths.sh check <bundle>...  exit 1 if any Mach-O under a bundle keeps one
set -eu

usage() { echo "usage: $0 strip <mach-o>... | check <bundle>..." >&2; exit 2; }

# Print each disallowed rpath of a Mach-O once (all slices); fail if otool cannot read it.
bad_rpaths() {
	load=$(otool -arch all -l "$1") || { echo "error: otool cannot read $1" >&2; return 1; }
	printf '%s\n' "$load" | awk '
		$2 == "LC_RPATH" { want = 1; next }
		want && $1 == "path" {
			want = 0; p = $2; for (i = 3; i < NF - 1; i++) p = p " " $i
			if (p !~ /^@/ && p != "/usr/lib" && p !~ /^\/usr\/lib\// && p !~ /^\/System\//) print p
		}' | sort -u
}

[ $# -ge 2 ] || usage
mode=$1
shift
case $mode in
strip)
	for f in "$@"; do
		bad=$(bad_rpaths "$f") || exit 1
		[ -n "$bad" ] || continue
		while IFS= read -r p; do
			# One delete covers every slice of a universal binary. The binary is signed
			# afterwards, so drop the "will invalidate the code signature" warning.
			err=$(install_name_tool -delete_rpath "$p" "$f" 2>&1) || { echo "$err" >&2; exit 1; }
			printf '%s\n' "$err" | grep -v -e 'will invalidate the code signature' -e '^$' >&2 || true
		done <<-LIST
		$bad
		LIST
		left=$(bad_rpaths "$f") || exit 1
		[ -z "$left" ] || { echo "error: $f still has build-host rpaths: $left" >&2; exit 1; }
	done
	;;
check)
	tmp=$(mktemp -d)
	trap 'rm -rf "$tmp"' EXIT
	for b in "$@"; do
		[ -d "$b" ] || { echo "error: $b is not a bundle directory" >&2; exit 2; }
		find "$b" -type f \( -perm -u+x -o -name '*.dylib' -o -name '*.so' \) -print > "$tmp/files"
		while IFS= read -r f; do
			case $(file -b "$f") in *Mach-O*) ;; *) continue ;; esac
			left=$(bad_rpaths "$f") || exit 2
			[ -z "$left" ] || printf '%s\n%s\n' "$f" "$left" | sed '2,$s/^/    rpath /' >> "$tmp/bad"
		done < "$tmp/files"
	done
	if [ -s "$tmp/bad" ]; then
		echo "error: build-host rpaths in a shipped bundle; Gatekeeper refuses first launch on a new Mac:" >&2
		cat "$tmp/bad" >&2
		exit 1
	fi
	;;
*) usage ;;
esac
