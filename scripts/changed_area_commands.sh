#!/bin/sh
# Print the changed-area commands `make ci` does not run, filled in for the
# workspace packages this tree changes against origin/main. Print only: this
# script never fails the gate, and says so when it cannot compute the list.
set -u

say() { printf '%s\n' "$*"; }

if ! base=$(git merge-base HEAD origin/main 2>/dev/null); then
	say "Changed-area commands: not computed (no origin/main ref to compare against)."
	exit 0
fi

changed=$( { git diff --no-renames --name-only "$base" -- core/crates; git ls-files --others --exclude-standard -- core/crates; } 2>/dev/null \
	| sed -n 's#^core/crates/\([^/]*\)/.*#\1#p' | sort -u)

# Clippy on a touched crate needs its test features and the shipped ones it has.
shipped=$(sed 's/#.*//' core/distribution/shipped-core-features.txt)
packages=""
features=""
for package in $changed; do
	manifest="core/crates/$package/Cargo.toml"
	[ -f "$manifest" ] || continue
	packages="$packages $package"
	for feature in full-tests test-hooks $shipped; do
		if sed -n '/^\[features\]/,/^\[/p' "$manifest" | grep -q "^$feature *="; then
			features="${features:+$features,}$package/$feature"
		fi
	done
done

# Talent payload and fixture files sit outside core/crates, but the served-byte
# contracts pin them: convey-shell's convey_route_contracts and thinking_corpus,
# and solstone-core's core_journal_contracts. The English message sources reach
# the same served bytes. A change to any of them owes those suites.
data=$( { git diff --no-renames --name-only "$base" -- core/payload core/fixtures tests/fixtures i18n/catalog/source i18n/cli/source; git ls-files --others --exclude-standard -- core/payload core/fixtures tests/fixtures i18n/catalog/source i18n/cli/source; } 2>/dev/null)
payload_consumers=""
if [ -n "$data" ]; then
	for package in solstone-core-convey-shell solstone-core; do
		case " $packages " in
		*" $package "*) ;;
		*) payload_consumers="$payload_consumers $package" ;;
		esac
	done
fi

# Sense's dispatch and reentry full-tests consume solstone-core-processing-record
# output shapes directly, so a processing-record change owes solstone-core-sense.
sense_consumers=""
case " $packages " in
*" solstone-core-processing-record "*)
	case " $packages$payload_consumers " in
	*" solstone-core-sense "*) ;;
	*) sense_consumers=" solstone-core-sense" ;;
	esac
	;;
esac

# A test in one crate can read another crate's files by relative path: the
# convey-shell DOM harnesses read the *-web crates' assets, and a few Rust tests
# include_str! a sibling's sources. A change to the read crate owes the reader's
# suites, which a list of touched crates alone never names.
reader_consumers=""
for package in $packages; do
	readers=$(git grep --untracked -l -F "../$package/" -- 'core/crates/*/tests/*' 2>/dev/null \
		| sed -n 's#^core/crates/\([^/]*\)/tests/.*#\1#p' | sort -u)
	for reader in $readers; do
		[ -f "core/crates/$reader/Cargo.toml" ] || continue
		case " $packages$payload_consumers$sense_consumers$reader_consumers " in
		*" $reader "*) ;;
		*) reader_consumers="$reader_consumers $reader" ;;
		esac
	done
done

consumers="$payload_consumers$sense_consumers$reader_consumers"

# A moved platform gate (#[cfg(windows)], cfg!(unix), target_os, ...) in a shared
# crate changes what other targets compile, and make ci builds only this host's.
# On 2026-11-06 one such change broke the iOS build and reached the release.
gates=$(git diff --no-renames -U0 "$base" -- core/crates 2>/dev/null \
	| grep -E '^[+-][^+-].*cfg!?\(.*(target_os|target_family|target_vendor|windows|unix)' || true)
case "$gates" in
*windows*) windows_gate=1 ;;
*) windows_gate="" ;;
esac

# Installed-candidate E2E triggers cover packaging, distribution, locales,
# launchers, update contracts, systemd tests, and the e2e/installed suite itself.
# Computed before the crate-only early exit so non-crate diffs still surface it.
installed_e2e_changed=$( { git diff --no-renames --name-only "$base" -- \
	packaging core/distribution core/crates/solstone-core-distribution Makefile \
	i18n tools/i18n core/crates/solstone-core-cli-copy core/crates/solstone-core-window-catalog \
	core/crates/solstone-core-convey-shell core/crates/solstone-core-convey-http \
	core/crates/solstone-core-journal-app core/build-support/convey_journal_catalog.rs \
	core/build-support/convey_message_parts.rs \
	core/crates/solstone-core-update contracts core/crates/solstone-core-cli \
	core/crates/solstone-core-journal-cli scripts/root-launchers core/crates/solstone-core \
	tests/systemd-test e2e/installed; \
	git ls-files --others --exclude-standard -- \
	packaging core/distribution core/crates/solstone-core-distribution Makefile \
	i18n tools/i18n core/crates/solstone-core-cli-copy core/crates/solstone-core-window-catalog \
	core/crates/solstone-core-convey-shell core/crates/solstone-core-convey-http \
	core/crates/solstone-core-journal-app core/build-support/convey_journal_catalog.rs \
	core/build-support/convey_message_parts.rs \
	core/crates/solstone-core-update contracts core/crates/solstone-core-cli \
	core/crates/solstone-core-journal-cli scripts/root-launchers core/crates/solstone-core \
	tests/systemd-test e2e/installed; } 2>/dev/null | head -n 1)

if [ -z "$packages$consumers" ] && [ -z "$installed_e2e_changed" ]; then
	say "Changed-area commands: no workspace package or installed-E2E area changed against origin/main."
	exit 0
fi

if [ -n "$packages$consumers" ]; then
	say "Changed-area commands for the packages this tree changes against origin/main (make ci ran none of these):"
	[ -n "$payload_consumers" ] && say "  (payload, fixture or English message files changed, so the served-byte contract packages are included:$payload_consumers)"
	[ -n "$sense_consumers" ] && say "  (solstone-core-processing-record changed, so its Sense dispatch/reentry consumer is included:$sense_consumers)"
	[ -n "$reader_consumers" ] && say "  (tests in other crates read files from the changed packages, so their packages are included:$reader_consumers)"
	[ -n "$packages" ] && say "  cargo clippy --manifest-path core/Cargo.toml$(for p in $packages; do printf ' -p %s' "$p"; done)${features:+ --features $features} --all-targets --locked -- -D warnings"
	case " $packages " in
	*" solstone-core-repository-contracts "*) suites="$packages$consumers" ;;
	*) suites="$packages$consumers solstone-core-repository-contracts" ;;
	esac
	if [ -n "$gates" ]; then
		say "  (this tree moves a platform cfg gate in a shared crate, so other targets owe their own compile:)"
		say "  make check-rust-ios   # on a Mac, before landing"
		[ -n "$windows_gate" ] && say "  make win-host-ci      # on Windows, before landing"
	fi
	if [ -n "${HOPPER_LID:-}" ]; then
		say "  (ci-full is not supported inside this automated build; run the scoped ci-full after landing)"
	else
		say "  make ci-full PACKAGES=\"$(printf '%s' "$suites" | sed 's/^ //; s/ /,/g')\""
		say "  (keep solstone-core-repository-contracts in that list: its full-tests scan every crate's sources, so a change elsewhere can red it)"
	fi
fi
if [ -n "$installed_e2e_changed" ]; then
	say "Installed-candidate E2E checks for packaging/locale/launcher/daemon changes against origin/main:"
	say "  make check-installed-e2e-unit"
	say "  python3 -B e2e/installed/run_installed_e2e.py --platform linux --suite diff --changed-since origin/main --plan"
fi
exit 0
