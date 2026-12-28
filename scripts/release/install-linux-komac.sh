#!/usr/bin/env bash
set -euo pipefail

KOMAC_VERSION="2.17.2"
KOMAC_URL="https://github.com/russellbanks/Komac/releases/download/v${KOMAC_VERSION}/komac-${KOMAC_VERSION}-x86_64-unknown-linux-gnu.tar.gz"
KOMAC_SHA256="b03b020eec98acfb0b53e284a6e21815b884be33de6785b97e7a120f0e748966"

if [[ "$(uname -s)" != "Linux" || "$(uname -m)" != "x86_64" ]]; then
    echo "Komac Linux installer requires Linux x86_64" >&2
    exit 1
fi

runner_temp=${RUNNER_TEMP:-${TMPDIR:-/tmp}}
install_dir=$(mktemp -d "${runner_temp%/}/katana-komac.XXXXXX")
archive="${install_dir}/komac.tar.gz"

curl -fsSL --retry 3 --retry-delay 1 -o "$archive" "$KOMAC_URL"
actual_sha256=$(sha256sum "$archive" | awk '{print $1}')
if [[ "$actual_sha256" != "$KOMAC_SHA256" ]]; then
    echo "Komac archive SHA-256 mismatch" >&2
    exit 1
fi

komac_path="${install_dir}/komac"
if ! tar -xzOf "$archive" komac > "$komac_path"; then
    echo "Komac archive did not contain komac" >&2
    exit 1
fi
chmod 755 "$komac_path"
printf '%s\n' "$komac_path"
