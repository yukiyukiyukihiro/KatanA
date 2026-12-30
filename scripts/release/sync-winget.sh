submit_winget() {
    local result reason updater_exit http_status
    if ! komac list "$PACKAGE_ID" --token "$WINGET_GH_TOKEN" >/dev/null 2>&1; then
        record_target winget failed package_lookup_failed
        return
    fi
    if ! result=$(prepare_and_submit_winget); then
        record_target winget failed submission_state_unknown
        return
    fi
    read -r reason WINGET_FORK WINGET_FORK_SYNC updater_exit http_status <<< "$result"
    export WINGET_FORK WINGET_FORK_SYNC
    case "$reason" in
        already_published|submission_pending) record_target winget skipped "$reason" ;;
        submission_completed) record_target winget success "$reason" ;;
        fork_sync_failed)
            record_target winget failed "$reason" "$updater_exit" "$http_status"
            echo "WinGet fork update: exit=${updater_exit:-unknown}, http=${http_status:-unknown}"
            ;;
        *) record_target winget failed "$reason" ;;
    esac
}

prepare_and_submit_winget() (
    # Bash 3.2 の EXIT は local の解放後に走る。作業パスはサブシェルの終了まで保持する。
    local script_dir state decision reason
    script_dir=$(dirname "${BASH_SOURCE[0]}") || exit 1
    state=$(python3 -B "$script_dir/winget_submission.py" "$VERSION" 2>/dev/null) || exit 1
    if [[ "$state" != submit ]]; then
        echo "$state not_checked not_checked"
        exit 0
    fi
    if ! manifest_dir=$(mktemp -d "${KATANA_SCRATCH_DIR:-${TMPDIR:-/tmp}}/katana-winget.XXXXXXXX"); then
        echo "manifest_generation_failed not_checked not_checked"
        exit 0
    fi
    trap 'rm -rf -- "$manifest_dir"' EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM

    if ! generate_winget_manifest "$manifest_dir"; then
        echo "manifest_generation_failed not_checked not_checked"
        exit 0
    fi
    if ! python3 -B "$script_dir/winget_manifest_urls.py" "$manifest_dir" "$PACKAGE_ID" \
        "$VERSION" "$ARTIFACTS_DIR/KatanA-windows-x86_64.msi" >/dev/null 2>&1; then
        echo "manifest_validation_failed not_checked not_checked"
        exit 0
    fi
    decision=$(python3 -B "$script_dir/winget_submission.py" "$VERSION" --sync 2>/dev/null) || exit 1
    case "$decision" in
        "submit synchronized not_needed"|"submit behind verified") ;;
        *) echo "$decision"; exit 0 ;;
    esac
    reason=$(send_winget_manifest "$manifest_dir") || exit 1
    echo "$reason ${decision#submit }"
)

generate_winget_manifest() {
    # 生成時の出力と送信時の受領番号を混同しないように、ここでは成否だけを確認する。
    komac update "$PACKAGE_ID" \
        --version "$VERSION" \
        --urls "$MSI_URL" \
        --release-notes-url "https://github.com/yukiyukiyukihiro/KatanA/releases/tag/${TAG}" \
        --exit --output "$1" \
        --token "$WINGET_GH_TOKEN" >/dev/null 2>&1
}

send_winget_manifest() {
    local submit_output
    if submit_output=$(NO_COLOR=1 komac submit "$1" --yes --token "$WINGET_GH_TOKEN" 2>&1); then
        if grep -Eq '^Successfully created microsoft/winget-pkgs#[1-9][0-9]*[[:space:]]*$' <<< "$submit_output"; then
            echo submission_completed
        else
            echo submission_unconfirmed
        fi
    elif [[ "$submit_output" == *"does not have the correct permissions to execute \`CreateRef\`"* ]]; then
        echo create_ref_permission_denied
    else
        echo update_failed
    fi
}
