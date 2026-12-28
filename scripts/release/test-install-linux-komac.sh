#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
INSTALLER="${SCRIPT_DIR}/install-linux-komac.sh"
test_root=$(mktemp -d)
trap 'rm -rf "$test_root"' EXIT

mkdir -p "$test_root/payload" "$test_root/bin" "$test_root/runner-temp"
printf '#!/bin/sh\nprintf "komac-fixture\\n"\n' > "$test_root/payload/komac"
chmod 755 "$test_root/payload/komac"
tar -czf "$test_root/komac.tar.gz" -C "$test_root/payload" komac

cat > "$test_root/bin/uname" <<'EOF'
#!/bin/sh
case "$1" in
    -s) printf 'Linux\n' ;;
    -m) printf 'x86_64\n' ;;
    *) exit 1 ;;
esac
EOF
cat > "$test_root/bin/curl" <<'EOF'
#!/bin/sh
set -eu
output=''
while [ "$#" -gt 0 ]; do
    if [ "$1" = '-o' ]; then
        output=$2
        shift 2
    else
        shift
    fi
done
cp "$KOMAC_FIXTURE" "$output"
EOF
cat > "$test_root/bin/sha256sum" <<'EOF'
#!/bin/sh
printf '%s  %s\n' b03b020eec98acfb0b53e284a6e21815b884be33de6785b97e7a120f0e748966 "$1"
EOF
chmod 755 "$test_root/bin/uname" "$test_root/bin/curl" "$test_root/bin/sha256sum"

path=$(PATH="$test_root/bin:$PATH" RUNNER_TEMP="$test_root/runner-temp" \
    KOMAC_FIXTURE="$test_root/komac.tar.gz" "$INSTALLER")
test -x "$path"
test "$("$path")" = 'komac-fixture'
case "$path" in
    "$test_root/runner-temp"/katana-komac.*/*) ;;
    *) echo "Komac was not installed below RUNNER_TEMP" >&2; exit 1 ;;
esac

printf '#!/bin/sh\nprintf "0000  %s\\n" "$1"\n' > "$test_root/bin/sha256sum"
chmod 755 "$test_root/bin/sha256sum"
if PATH="$test_root/bin:$PATH" RUNNER_TEMP="$test_root/runner-temp" \
    KOMAC_FIXTURE="$test_root/komac.tar.gz" "$INSTALLER" >/dev/null 2>&1; then
    echo 'SHA mismatch was accepted' >&2
    exit 1
fi

echo 'test-install-linux-komac: PASS'
