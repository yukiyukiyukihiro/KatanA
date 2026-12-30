#!/bin/bash
set -euo pipefail

# Usage: ./scripts/release/sync-external.sh <version> <tag> <artifacts_dir>
VERSION=${1:-}
TAG=${2:-}
ARTIFACTS_DIR=${3:-}

if [[ -z "$VERSION" || -z "$TAG" || -z "$ARTIFACTS_DIR" ]]; then
    echo "Usage: $0 <version> <tag> <artifacts_dir>" >&2
    exit 1
fi

RESULT_FILE="${ARTIFACTS_DIR}/external-registry-sync.json"
TARGET_RESULTS=()
FAILURE_COUNT=0
WINGET_FAILURE=0
WINGET_FORK=not_checked
WINGET_FORK_SYNC=not_checked

record_target() {
    local name=$1
    local status=$2
    local reason=$3
    TARGET_RESULTS+=("${name}"$'\t'"${status}"$'\t'"${reason}"$'\t'"${4:-}"$'\t'"${5:-}")
    if [[ "$status" == "failed" ]]; then
        FAILURE_COUNT=$((FAILURE_COUNT + 1))
        if [[ "$name" == "winget" ]]; then
            WINGET_FAILURE=1
        fi
        echo "⚠️ ${name}: ${reason}"
    elif [[ "$status" == "skipped" ]]; then
        echo "⏭️ ${name}: ${reason}"
    elif [[ "$name" == "winget" ]]; then
        echo "✅ WinGet: submission completed"
    else
        echo "✅ ${name}: synchronized"
    fi
}

source "$(dirname "${BASH_SOURCE[0]}")/sync-brew.sh"

mkdir -p "$ARTIFACTS_DIR"
echo "🌏 Syncing with external registries for ${TAG}..."

sync_brew_packages

PACKAGE_ID="HiroyukiFuruno.katana-desktop"
MSI_URL="https://github.com/yukiyukiyukihiro/KatanA/releases/download/${TAG}/KatanA-windows-x86_64.msi"

if [[ -z "${WINGET_GH_TOKEN:-}" ]]; then
    record_target winget skipped token_not_configured
elif [[ ! -f "${ARTIFACTS_DIR}/KatanA-windows-x86_64.msi" ]]; then
    record_target winget skipped msi_artifact_missing
else
    source "$(dirname "${BASH_SOURCE[0]}")/sync-winget.sh"
    if ! command -v komac >/dev/null 2>&1; then
        if [[ "$(uname -s)" == "Linux" ]]; then
            if komac_path=$("$(dirname "${BASH_SOURCE[0]}")/install-linux-komac.sh"); then
                export PATH="$(dirname "$komac_path"):${PATH}"
            fi
        else
            brew install komac >/dev/null 2>&1 || true
        fi
    fi

    if ! command -v komac >/dev/null 2>&1; then
        record_target winget failed komac_unavailable
    else
        submit_winget
    fi
fi

export WINGET_FORK="${WINGET_FORK:-not_checked}"
export WINGET_FORK_SYNC="${WINGET_FORK_SYNC:-not_checked}"
python3 - "$RESULT_FILE" "$VERSION" "$TAG" "${TARGET_RESULTS[@]}" <<'PY'
import json
import pathlib
import os
import sys

result_path = pathlib.Path(sys.argv[1])
version, tag = sys.argv[2:4]
targets = []
for value in sys.argv[4:]:
    name, status, reason, helper_exit, http_status = value.split("\t", 4)
    target = {"name": name, "status": status, "reason": reason}
    if name == "winget":
        target["fork_status"] = os.environ["WINGET_FORK"]
        target["fork_sync"] = os.environ["WINGET_FORK_SYNC"]
    if helper_exit:
        target["updater_exit_code"] = int(helper_exit)
        target["http_status"] = int(http_status) if http_status else None
    if reason == "create_ref_permission_denied":
        target["guidance"] = (
            "Check whether the WinGet fork is synchronized and the credential can create refs. "
            "See https://github.com/russellbanks/Komac/issues/1142."
        )
    targets.append(target)

result_path.write_text(
    json.dumps(
        {"version": version, "tag": tag, "targets": targets},
        ensure_ascii=False,
        indent=2,
    )
    + "\n",
    encoding="utf-8",
)
PY

if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
    python3 - "$GITHUB_STEP_SUMMARY" "${TARGET_RESULTS[@]}" <<'PY'
import pathlib
import os
import sys

summary_path = pathlib.Path(sys.argv[1])
rows = [value.split("\t", 4) for value in sys.argv[2:]]
with summary_path.open("a", encoding="utf-8") as summary:
    summary.write("\n### External registry sync\n\n")
    summary.write("| Target | Result | Detail |\n| --- | --- | --- |\n")
    for name, status, reason, *_diagnostics in rows:
        detail = reason
        if reason == "create_ref_permission_denied":
            detail = (
                "Check WinGet fork synchronization and credential access; "
                "[Komac issue #1142](https://github.com/russellbanks/Komac/issues/1142)"
            )
        summary.write(f"| {name} | {status} | {detail} |\n")
    if os.environ["WINGET_FORK"] != "not_checked":
        summary.write("\nWinGet fork status: " + os.environ["WINGET_FORK"] + "\n")
        summary.write("\nWinGet fork sync: " + os.environ["WINGET_FORK_SYNC"] + "\n")
PY
fi

if (( FAILURE_COUNT > 0 )); then
    if (( WINGET_FAILURE > 0 )); then
        echo "::warning title=WinGet同期失敗::The optional WinGet update failed; see the per-target results and artifact."
    else
        echo "::warning title=External registry sync failed::One or more optional registry updates failed; see the per-target results and artifact."
    fi
    echo "⚠️ External registry sync completed with ${FAILURE_COUNT} failed target(s); product release is not blocked."
else
    echo "External registry sync completed; see per-target results for success and skipped targets."
fi
echo "External registry result: ${RESULT_FILE}"
