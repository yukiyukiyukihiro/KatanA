#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."
command -v cargo-deny >/dev/null || {
    echo "cargo-deny is required. Install cargo-deny 0.22.3 or use the pinned CI installer." >&2
    exit 127
}
python3 -B -m unittest discover -s scripts/ci -p test_emudhra_tls_matrix.py
python3 -B -m unittest discover -s scripts/ci -p test_linux_desktop_dependencies.py
for manifest in Cargo.toml scripts/screenshot/Cargo.toml scripts/paint-metrics/Cargo.toml; do
    cargo-deny --locked --manifest-path "$manifest" --config deny.toml check --hide-inclusion-graph
done
