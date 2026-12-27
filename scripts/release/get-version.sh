#!/bin/bash
set -euo pipefail

# Usage: ./scripts/release/get-version.sh <event_name> <pr_head_ref> <output_file>
if [ "$#" -ne 3 ]; then
    echo "Expected event name, PR head ref, and output file." >&2
    exit 1
fi

EVENT_NAME=$1
PR_HEAD_REF=$2
GITHUB_OUTPUT=$3

if [ "${EVENT_NAME}" != "pull_request" ]; then
    echo "Unsupported release event." >&2
    exit 1
fi

if [[ ! "$PR_HEAD_REF" =~ ^release/v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    echo "Invalid release branch." >&2
    exit 1
fi

BARE="${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}"
VERSION="v${BARE}"

echo "version=${VERSION}" >> "${GITHUB_OUTPUT}"
echo "version_bare=${BARE}" >> "${GITHUB_OUTPUT}"

echo "Detected Version: ${VERSION} (bare: ${BARE})"
