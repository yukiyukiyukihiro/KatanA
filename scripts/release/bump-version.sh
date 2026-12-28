#!/bin/bash
set -euo pipefail

# Usage: ./scripts/release/bump-version.sh <target_version>
TARGET_VERSION=${1:-}

if [ -z "$TARGET_VERSION" ]; then
    echo "Error: TARGET_VERSION is required."
    exit 1
fi
if [[ ! "$TARGET_VERSION" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    echo "Error: TARGET_VERSION must be a full numeric version." >&2
    exit 1
fi
if [[ "${GITHUB_ACTIONS:-false}" == "true" ]]; then
    echo "Error: version preparation is local-only; release PRs are published automatically after merging to master." >&2
    exit 1
fi
if [[ ! "${KATANA_RELEASE_ISSUE:-}" =~ ^[1-9][0-9]*$ ]]; then
    echo "Error: set KATANA_RELEASE_ISSUE to the release Issue number before running the local release." >&2
    exit 1
fi

CURRENT_VERSION=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)"/\1/')

echo "Target Release: v${TARGET_VERSION}"
echo "Current Cargo.toml: v${CURRENT_VERSION}"

VERSION_PATHS=(Cargo.toml Cargo.lock crates/katana-ui/Info.plist)
if [ "${TARGET_VERSION}" != "${CURRENT_VERSION}" ]; then
    echo "🚀 Bumping workspace version to ${TARGET_VERSION}..."
    # Update Cargo.toml
    perl -pi -e 's/^version = ".+"/version = "'"${TARGET_VERSION}"'"/' Cargo.toml
    # WHY: lockfileは実際に版を変更した時だけ再解決し、失敗を隠さない。
    cargo update --workspace
    if [[ -f scripts/screenshot/Cargo.lock ]]; then
        cargo update --workspace --manifest-path scripts/screenshot/Cargo.toml
        VERSION_PATHS+=(scripts/screenshot/Cargo.lock)
    fi
fi

# Update Info.plist surgically
# This targets ONLY the CFBundleShortVersionString value
INFO_PLIST="crates/katana-ui/Info.plist"
if [ -f "$INFO_PLIST" ]; then
    perl -i -0pe 's/(<key>CFBundleShortVersionString<\/key>\s*<string>).*?(<\/string>)/$1v'"${TARGET_VERSION}"'$2/' "$INFO_PLIST"
fi

# Local development: commit only if version-related files changed.
if ! git diff --quiet -- "${VERSION_PATHS[@]}"; then
    git add -- "${VERSION_PATHS[@]}"
    # Local commits must keep the developer's configured identity so GitHub can match the signature.
    git commit -S -m "chore: v${TARGET_VERSION}のリリース準備 (#${KATANA_RELEASE_ISSUE})" -- Cargo.toml Cargo.lock "$INFO_PLIST" scripts/screenshot/Cargo.lock

    echo "✅ Version bump committed locally."
    echo "   (Note: Use 'git push' manually if the branch is not protected)"
else
    echo "No changes detected after attempted bump."
fi
