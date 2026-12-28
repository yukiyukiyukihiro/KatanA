#!/usr/bin/env bash
# Cask から Linux の定義が消えた最初の公開版で、通常版と版指定を再生成する。
set -euo pipefail
fixture=$1
version=0.22.54
mac=12a181a3b32abfea7907e5ddcd506f281ba690054f8af8295c706a8f313abe5c
linux=2a071f12a2c38dc5e652ee3346686fae32c435e5b56ac4a3db53b0149a969a78
tarball=KatanA-linux-x86_64.tar.gz
mkdir "$fixture"
mkdir "$fixture/Casks" "$fixture/Formula"
for variant in latest versioned; do
    name=katana-desktop
    if [[ "$variant" == versioned ]]; then name+="@$version"; fi
    scripts/release/update-homebrew.sh "v$version" "$mac" "KatanA-Desktop-$version.dmg" \
        "$linux" "$tarball" "--print-$variant" > "$fixture/Casks/$name.rb"
    scripts/release/update-linuxbrew.sh "v$version" "$linux" "$tarball" \
        "--print-$variant" > "$fixture/Formula/$name.rb"
done
