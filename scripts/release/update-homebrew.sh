#!/bin/zsh
set -euo pipefail

if (( $# < 5 || $# > 6 )); then
    echo "Usage: $0 <tag> <DMG SHA256> <DMG> <Linux SHA256> <tar.gz> [--version-only|--print-versioned|--print-latest]" >&2
    exit 1
fi
VERSION_NUM="${1#v}"
REPO="yukiyukiyukihiro/homebrew-katana"
MODE="${6:-}"
GENERATOR="${0:A:h}/homebrew_cask.py"

render() {
    python3 -B "$GENERATOR" "$@"
}

case "$MODE" in
    --print-versioned|--print-latest)
        render "$1" "$2" "$3" "$4" "$5" "${MODE#--print-}"
        exit 0 ;;
    --version-only|"") ;;
    *) echo "Unknown Cask option" >&2; exit 1 ;;
esac

# 書き込みを開始する前に、両方の配布物と必要な定義を検証する。
VERSIONED=$(render "$1" "$2" "$3" "$4" "$5" versioned)
if [[ "$MODE" != --version-only ]]; then
    LATEST=$(render "$1" "$2" "$3" "$4" "$5" latest)
fi

TOKEN="${HOMEBREW_KATANA_GIT_TOKEN:-${HOMEBREW_TAP_TOKEN:-}}"
if [[ -z "$TOKEN" ]]; then
    echo "Error: Homebrew update token is not set." >&2
    exit 1
fi

function upload_cask() {
    local PATH_FI=$1 CASK_TOKEN=$2 ENCODED
    ENCODED=$(printf "%s\n" "$3" | base64 | tr -d '\n')

    echo "[INFO] Fetching current Cask at $PATH_FI from $REPO..."
    local CURRENT=$(curl -s -H "Authorization: token $TOKEN" "https://api.github.com/repos/$REPO/contents/$PATH_FI")
    
    local FILE_SHA=""
    if printf "%s" "$CURRENT" | python3 -c "import sys,json; d=json.load(sys.stdin); sys.exit(0 if 'sha' in d else 1)" 2>/dev/null; then
        FILE_SHA=$(printf "%s" "$CURRENT" | python3 -c "import sys,json; print(json.load(sys.stdin)['sha'])")
    fi

    local JSON_PAYLOAD=""
    if [[ -n "$FILE_SHA" ]]; then
        JSON_PAYLOAD="{\"message\": \"chore: update $CASK_TOKEN to $VERSION_NUM\", \"content\": \"$ENCODED\", \"sha\": \"$FILE_SHA\"}"
    else
        JSON_PAYLOAD="{\"message\": \"chore: add $CASK_TOKEN ($VERSION_NUM)\", \"content\": \"$ENCODED\"}"
    fi

    echo "[INFO] Updating Cask in $REPO..."
    local RESPONSE=$(curl -s -w "\n%{http_code}" -X PUT \
      -H "Authorization: token $TOKEN" \
      -H "Content-Type: application/json" \
      "https://api.github.com/repos/$REPO/contents/$PATH_FI" \
      -d "$JSON_PAYLOAD")

    local HTTP_CODE=$(echo "$RESPONSE" | tail -1)
    local BODY=$(echo "$RESPONSE" | sed '$d')

    if [[ "$HTTP_CODE" -ge 200 && "$HTTP_CODE" -lt 300 ]]; then
        local URL=$(echo "$BODY" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('content',{}).get('html_url','unknown'))")
        echo "[OK] Updated Homebrew Cask: $URL"
    else
        echo "Error: Failed to update Cask $CASK_TOKEN (HTTP $HTTP_CODE)." >&2
        echo "$BODY" >&2
        exit 1
    fi
}

upload_cask "Casks/katana-desktop@$VERSION_NUM.rb" "katana-desktop@$VERSION_NUM" "$VERSIONED"
if [[ "$MODE" != --version-only ]]; then
    upload_cask "Casks/katana-desktop.rb" "katana-desktop" "$LATEST"
fi
