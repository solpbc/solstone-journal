#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

# Uploads a locally-staged release tree to the release origin,
# https://updates.solstone.app/solstone-journal/{lane}/{version}/{filename},
# mirrors CHANGELOG.md, publishes the Linux-only compatibility bootstrap, and
# advances each lane's `latest` pointer only after every artifact under it is
# fully published.
#
# This is the upload half of what solstone-linux's and solstone-tmux's
# scripts/packaging/publish-origin.sh do in one step. Journal's own
# `solstone-distribution publish --dest <stage>` subcommand already does the
# OTHER half — signature verification against the manifest and laying the
# candidate out locally at exactly this key layout — so this script does not
# re-verify a signature or re-derive a version; it uploads what is already on
# disk, at the paths `publish` already computed, and nothing else.
#
# Typical use (unchanged from the existing manual procedure, now one command
# instead of a hand-run wrangler sequence):
#
#   cargo run --locked --manifest-path core/Cargo.toml -p solstone-core-distribution \
#     --bin solstone-distribution -- publish --lane release "$CANDIDATE_DIR" --dest "$STAGE"
#   scripts/publish-origin-upload.sh --stage "$STAGE" --changelog CHANGELOG.md
#
# Multiple `publish` invocations (one per target: macos-arm64, linux-x86_64,
# linux-aarch64...) may write into the same $STAGE before one upload call —
# this script discovers every object under $STAGE/solstone-journal/ rather
# than taking an explicit lane/version, so it uploads whatever is actually
# there without a second, independently-typed description of it to drift out
# of sync with the tree.
#
# Usage: publish-origin-upload.sh --stage <dir> [--changelog <file>] [--defer-latest | --only-latest] [--dry-run]
#
# --changelog is optional and orthogonal to --stage: pass it only when this
# upload is publishing a real, HEAD-bound release lane cut and you want the
# origin's copy of CHANGELOG.md to move — the script does not infer this from
# lane names because a stage tree can legitimately mix lanes.
#
# --defer-latest uploads versioned objects, the Linux compatibility bootstrap,
# and optional --changelog, while leaving every lane's `latest` pointer
# untouched (so downstream post-quantum offers can be published first).
# --only-latest verifies every staged non-latest object is already present on
# origin with byte-identical content, skips uploading payloads/bootstrap, and
# advances ONLY the lane `latest` pointers. The two flags are mutually
# exclusive, and --only-latest cannot be combined with --changelog.
#
# Files over 300 MiB use the AWS CLI S3 API instead of Wrangler. Set
# SOLSTONE_R2_ENDPOINT, AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY for those
# uploads. Smaller objects and all reads retain the Wrangler credential path.

set -euo pipefail

umask 077
export LC_ALL=C

PRODUCT="solstone-journal"
BUCKET="${SOLSTONE_ORIGIN_BUCKET:-solstone-updates}"
ORIGIN_URL="https://updates.solstone.app"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
BOOTSTRAP_SOURCE="$SCRIPT_DIR/../core/distribution/install.sh"
BOOTSTRAP_KEY="$PRODUCT/install.sh"

die() {
    printf 'release origin uploader: %s\n' "$1" >&2
    exit 1
}

usage() {
    echo "usage: publish-origin-upload.sh --stage <dir> [--changelog <file>] [--defer-latest | --only-latest] [--dry-run]" >&2
    exit 2
}

stage=""
changelog_file=""
dry_run=false
defer_latest=false
only_latest=false
while (($# > 0)); do
    case "$1" in
        --stage)
            (($# >= 2)) || usage
            stage="$2"
            shift 2
            ;;
        --changelog)
            (($# >= 2)) || usage
            changelog_file="$2"
            shift 2
            ;;
        --defer-latest)
            defer_latest=true
            shift
            ;;
        --only-latest)
            only_latest=true
            shift
            ;;
        --dry-run)
            dry_run=true
            shift
            ;;
        *)
            usage
            ;;
    esac
done
[[ -n "$stage" ]] || usage
if $defer_latest && $only_latest; then
    echo "release origin uploader: --defer-latest and --only-latest are mutually exclusive" >&2
    usage
fi
if $only_latest && [[ -n "$changelog_file" ]]; then
    echo "release origin uploader: --only-latest cannot be combined with --changelog" >&2
    usage
fi

required_tools=(find realpath rm sort)
$dry_run || required_tools+=(wrangler)
for tool in "${required_tools[@]}"; do
    command -v "$tool" >/dev/null 2>&1 ||
        die "required release tool is unavailable: $tool"
done

[[ -d "$stage" && ! -L "$stage" ]] || die "stage directory must be a real directory"
stage="$(realpath "$stage")"
product_root="$stage/$PRODUCT"
[[ -d "$product_root" ]] || die "stage-empty: no $PRODUCT/ under $stage — nothing to upload"
[[ -f "$BOOTSTRAP_SOURCE" && ! -L "$BOOTSTRAP_SOURCE" ]] ||
    die "bootstrap-missing: $BOOTSTRAP_SOURCE must be a regular file"
BOOTSTRAP_SOURCE="$(realpath "$BOOTSTRAP_SOURCE")"

if [[ -n "$changelog_file" ]]; then
    [[ -f "$changelog_file" && ! -L "$changelog_file" ]] ||
        die "changelog-missing: $changelog_file must be a regular file"
    changelog_file="$(realpath "$changelog_file")"
fi

content_type_for() {
    case "$1" in
        *.tar.gz) echo "application/gzip" ;;
        *.deb) echo "application/vnd.debian.binary-package" ;;
        *.rpm) echo "application/x-rpm" ;;
        *.json) echo "application/json" ;;
        *.minisig | *.sha256 | *.release | CHANGELOG.md) echo "text/plain; charset=utf-8" ;;
        *) echo "application/octet-stream" ;;
    esac
}

# Dot-separated numeric segments; non-numeric segments compare as strings.
# Same ordering solstone-linux's and solstone-tmux's publishers use, so
# `latest` advances identically across all three products.
version_is_not_older() {
    local left="$1" right="$2"
    local -a left_parts right_parts
    IFS='.' read -r -a left_parts <<<"$left"
    IFS='.' read -r -a right_parts <<<"$right"
    local count=${#left_parts[@]}
    ((${#right_parts[@]} > count)) && count=${#right_parts[@]}
    local index l r
    for ((index = 0; index < count; index++)); do
        l="${left_parts[index]:-}"
        r="${right_parts[index]:-}"
        [[ "$l" == "$r" ]] && continue
        [[ -z "$l" ]] && return 1
        [[ -z "$r" ]] && return 0
        if [[ "$l" =~ ^[0-9]+$ && "$r" =~ ^[0-9]+$ ]]; then
            ((10#$l > 10#$r)) && return 0
            return 1
        fi
        [[ "$l" > "$r" ]] && return 0
        return 1
    done
    return 0
}

stage_scratch="$(mktemp -d "${TMPDIR:-/tmp}/$PRODUCT-publish-origin-upload.XXXXXX")"
cleanup() {
    rm -rf -- "$stage_scratch"
}
trap cleanup EXIT

# Returns 0 when the object is present (bytes land in $2), 1 when it is
# genuinely absent, and fails closed on every other outcome. An unreachable
# origin must never read as an empty one.
remote_get() {
    local key="$1" destination="$2" log status
    log="$stage_scratch/wrangler.log"
    set +e
    wrangler r2 object get "$BUCKET/$key" --remote --file "$destination" >"$log" 2>&1
    status=$?
    set -e
    if ((status == 0)); then
        return 0
    fi
    if grep -qF 'The specified key does not exist' "$log"; then
        rm -f "$destination"
        return 1
    fi
    cat "$log" >&2
    die "origin-unreachable: could not read $key"
}

remote_put() {
    local key="$1" file="$2" content_type="$3" cache_control="$4" size
    size="$(wc -c < "$file")"
    if ((size > 300 * 1024 * 1024)); then
        case "$key" in
            */latest | "$BOOTSTRAP_KEY" | "$PRODUCT/CHANGELOG.md") die "object-too-large: $key is not an artifact" ;;
        esac
        # Keep the existing release size bound.
        ((size <= 5363466240)) || die "object-too-large: $key exceeds the S3 single-PUT limit"
        command -v aws >/dev/null 2>&1 || die "required release tool is unavailable: aws"
        [[ -n "${SOLSTONE_R2_ENDPOINT:-}" && -n "${AWS_ACCESS_KEY_ID:-}" &&
           -n "${AWS_SECRET_ACCESS_KEY:-}" ]] ||
            die "origin-auth-missing: large uploads require SOLSTONE_R2_ENDPOINT, AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY"
        local -a condition=()
        # Make the large immutable write atomic, including against a racing publisher.
        case "$key" in
            "$PRODUCT/release/"* | "$PRODUCT/staging/"*) condition=(--if-none-match '*') ;;
        esac
        AWS_EC2_METADATA_DISABLED=true AWS_PAGER='' python3 "$SCRIPT_DIR/origin_multipart.py" \
            "$SOLSTONE_R2_ENDPOINT" "$BUCKET" "$key" "$file" "$content_type" "$cache_control" \
            "${condition[@]}" || die "origin-unreachable: could not write $key via S3"
        return
    fi
    wrangler r2 object put "$BUCKET/$key" \
        --file "$file" \
        --content-type "$content_type" \
        --cache-control "$cache_control" \
        --remote >/dev/null ||
        die "origin-unreachable: could not write $key"
}

checkpoint() {
    [[ "${SOLSTONE_ORIGIN_FAIL_AFTER:-}" == "$1" ]] || return 0
    die "injected-failure $1"
}

printf 'uploading staged %s tree from %s to %s\n' "$PRODUCT" "$stage" "$ORIGIN_URL"

# Discover every object `solstone-distribution publish` already laid out,
# grouped by lane. A "latest" file is deferred and handled after every other
# object in its lane, never uploaded in this first pass.
declare -A lane_seen=()
non_latest_keys=()
latest_keys=()
while IFS= read -r -d '' path; do
    relative="${path#"$stage"/}"
    if [[ "$relative" == */latest ]]; then
        latest_keys+=("$relative")
    else
        non_latest_keys+=("$relative")
    fi
    lane="$(cut -d/ -f2 <<<"$relative")"
    lane_seen["$lane"]=1
done < <(find "$product_root" -type f -print0 | sort -z)

((${#non_latest_keys[@]} > 0 || ${#latest_keys[@]} > 0)) ||
    die "stage-empty: $product_root contains no files"

if $only_latest; then
    ((${#latest_keys[@]} > 0)) ||
        die "only-latest-empty: no lane latest pointers found under $product_root"
    ((${#non_latest_keys[@]} > 0)) ||
        die "only-latest-no-objects: no non-latest objects found under $product_root to verify"
fi

for lane in "${!lane_seen[@]}"; do
    case "$lane" in
        release | staging | dev) ;;
        *) die "lane-invalid: unrecognized lane '$lane' under $product_root" ;;
    esac
done

published=()
for relative in "${non_latest_keys[@]}"; do
    local_file="$stage/$relative"
    lane="$(cut -d/ -f2 <<<"$relative")"
    name="${relative##*/}"
    if $only_latest; then
        if $dry_run; then
            printf '  would verify %s/%s\n' "$ORIGIN_URL" "$relative"
            continue
        fi
        remote_file="$stage_scratch/remote-object"
        if ! remote_get "$relative" "$remote_file"; then
            die "object-missing: $relative is not present on origin"
        fi
        if ! cmp -s "$remote_file" "$local_file"; then
            rm -f "$remote_file"
            die "object-mismatch: $relative on origin differs from staged bytes"
        fi
        printf '  verified %s\n' "$relative"
        rm -f "$remote_file"
        checkpoint "object:$name"
        continue
    fi
    if $dry_run; then
        printf '  would publish %s/%s\n' "$ORIGIN_URL" "$relative"
        continue
    fi
    remote_file="$stage_scratch/remote-object"
    if remote_get "$relative" "$remote_file"; then
        if cmp -s "$remote_file" "$local_file"; then
            printf '  present  %s\n' "$relative"
            rm -f "$remote_file"
            checkpoint "object:$name"
            continue
        fi
        # release and staging versioned objects are immutable, same rule as
        # solstone-linux/solstone-tmux. No R2 bucket lock rule covers these
        # prefixes, so the store will not refuse for us — the refusal is ours.
        [[ "$lane" == "dev" ]] ||
            die "object-immutable: $relative already exists with different bytes"
        rm -f "$remote_file"
    fi
    remote_put "$relative" "$local_file" "$(content_type_for "$name")" \
        "$([[ "$lane" == "dev" ]] && echo "no-cache" || echo "public, max-age=31536000, immutable")"
    printf '  put      %s\n' "$relative"
    published+=("$relative")
    checkpoint "object:$name"
done
checkpoint "objects"

# Keep the old product-scoped bootstrap URL safe for existing Linux callers.
# It is no longer the owner-facing installer, but publishing a new release
# before its minimum-compatible bootstrap would make that compatibility path
# refuse every install. This copy deliberately comes from the same checkout
# as the release uploader. Its own platform gate makes direct macOS use fail
# closed and points to the native-app installer at solstone.app/install.sh.
if ! $only_latest; then
    if $dry_run; then
        printf '  would publish %s/%s\n' "$ORIGIN_URL" "$BOOTSTRAP_KEY"
    else
        bootstrap_remote="$stage_scratch/remote-bootstrap"
        if remote_get "$BOOTSTRAP_KEY" "$bootstrap_remote" &&
            cmp -s "$bootstrap_remote" "$BOOTSTRAP_SOURCE"; then
            printf '  present  %s\n' "$BOOTSTRAP_KEY"
        else
            remote_put "$BOOTSTRAP_KEY" "$BOOTSTRAP_SOURCE" "text/plain; charset=utf-8" "no-cache"
            printf '  put      %s\n' "$BOOTSTRAP_KEY"
        fi
        rm -f "$bootstrap_remote"
    fi
    checkpoint "bootstrap"
fi

# CHANGELOG.md mirror — lane-independent (there is one changelog, not one per
# lane), uploaded only when the caller passes --changelog. This lets
# solstone.app's release-notes pages read prose release notes straight from
# the origin instead of depending on GitHub Releases for them; the origin
# never carried prose before this.
if [[ -n "$changelog_file" ]]; then
    changelog_key="$PRODUCT/CHANGELOG.md"
    if $dry_run; then
        printf '  would publish %s/%s\n' "$ORIGIN_URL" "$changelog_key"
    else
        changelog_remote="$stage_scratch/remote-changelog"
        if remote_get "$changelog_key" "$changelog_remote" && cmp -s "$changelog_remote" "$changelog_file"; then
            printf '  present  %s\n' "$changelog_key"
        else
            remote_put "$changelog_key" "$changelog_file" "text/plain; charset=utf-8" "no-cache"
            printf '  put      %s\n' "$changelog_key"
        fi
        rm -f "$changelog_remote"
    fi
    checkpoint "changelog"
fi

if $dry_run; then
    for relative in "${latest_keys[@]}"; do
        if $defer_latest; then
            printf '  would defer %s/%s\n' "$ORIGIN_URL" "$relative"
        else
            printf '  would advance %s/%s\n' "$ORIGIN_URL" "$relative"
        fi
    done
    exit 0
fi

for relative in "${latest_keys[@]}"; do
    lane="$(cut -d/ -f2 <<<"$relative")"
    local_body="$(cat "$stage/$relative")"
    [[ "$local_body" =~ ^version=[^[:space:]/]+$ ]] ||
        die "latest-invalid: staged $relative is not a single version= line"
    incoming_version="${local_body#version=}"

    if $defer_latest; then
        printf '  deferred  %s (version=%s)\n' "$relative" "$incoming_version"
        continue
    fi

    latest_remote="$stage_scratch/remote-latest"
    advance=true
    if remote_get "$relative" "$latest_remote"; then
        existing_body="$(cat "$latest_remote")"
        [[ "$existing_body" =~ ^version=[^[:space:]/]+$ ]] ||
            die "latest-invalid: remote $relative is not a single version= line"
        existing_version="${existing_body#version=}"
        if ! version_is_not_older "$incoming_version" "$existing_version"; then
            advance=false
        fi
    fi

    if $advance; then
        remote_put "$relative" "$stage/$relative" "text/plain; charset=utf-8" "no-cache"
        printf '  put      %s (version=%s)\n' "$relative" "$incoming_version"
    else
        printf '  held     %s (already at version=%s)\n' "$relative" "$existing_version"
    fi
    rm -f "$latest_remote"
done

printf 'uploaded %s (%d new objects)\n' "$PRODUCT" "${#published[@]}"
