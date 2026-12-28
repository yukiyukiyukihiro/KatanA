#!/usr/bin/env bash

run_brew_updater() {
    local target=$1 updater=$2
    shift 2
    local updater_output updater_status http_status
    if updater_output=$("$updater" "$TAG" "$@" 2>&1); then
        record_target "$target" success updated
    else
        updater_status=$?
        http_status=""
        # WHY: helperの生出力には機密が混入し得るため、数値の失敗情報だけを残す。
        if [[ "$updater_output" =~ \(HTTP\ ([1-5][0-9][0-9])\) ]]; then
            http_status="${BASH_REMATCH[1]}"
        fi
        record_target "$target" failed updater_failed "$updater_status" "$http_status"
        echo "${target} updater diagnostic: exit=${updater_status}, http=${http_status:-unknown}"
    fi
    unset updater_output
}

verified_brew_hash() {
    local filename=$1 file="$ARTIFACTS_DIR/$1" checksums="$ARTIFACTS_DIR/checksums.txt"
    local computed expected
    [[ -s "$checksums" && -f "$checksums" && ! -L "$checksums" ]] || return 1
    [[ -s "$file" && -f "$file" && ! -L "$file" ]] || return 1
    computed=$(shasum -a 256 "$file" | awk '{print $1}') || return 1
    expected=$(awk -v file="$filename" 'NF == 2 && $2 == file {print $1}' "$checksums") || return 1
    [[ "$computed" =~ ^[0-9a-f]{64}$ && "$computed" == "$expected" ]] || return 1
    printf '%s\n' "$computed"
}

sync_brew_packages() {
    local dmg="KatanA-Desktop-$VERSION.dmg" tar="KatanA-linux-x86_64.tar.gz"
    local cask=./scripts/release/update-homebrew.sh formula=./scripts/release/update-linuxbrew.sh
    local mac_sha linux_sha
    if [[ -z "${HOMEBREW_KATANA_GIT_TOKEN:-}" ]]; then
        record_target homebrew skipped token_not_configured
        record_target linuxbrew skipped token_not_configured
        return
    fi
    if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ || "$TAG" != "v$VERSION" ]]; then
        record_target homebrew failed version_mismatch
        record_target linuxbrew failed version_mismatch
        return
    fi
    # Linux の配布物は Cask と Formula で共有する。公開直前に照合した同じ checksums.txt を使う。
    if ! linux_sha=$(verified_brew_hash "$tar"); then
        record_target homebrew failed checksum_failed
        record_target linuxbrew failed checksum_failed
        return
    fi
    if [[ ! -x "$cask" ]]; then
        record_target homebrew failed updater_unavailable
    elif ! mac_sha=$(verified_brew_hash "$dmg"); then
        record_target homebrew failed checksum_failed
    else
        run_brew_updater homebrew "$cask" "$mac_sha" "$dmg" "$linux_sha" "$tar"
    fi

    if [[ ! -x "$formula" ]]; then
        record_target linuxbrew failed updater_unavailable
    else
        run_brew_updater linuxbrew "$formula" "$linux_sha" "$tar"
    fi
}
