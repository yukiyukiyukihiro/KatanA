submit_winget() {
    local decision submit_output submit_status
    if ! komac list "$PACKAGE_ID" --token "$WINGET_GH_TOKEN" >/dev/null 2>&1; then
        record_target winget failed package_lookup_failed
        return
    fi
    if ! decision=$(python3 -B "$(dirname "${BASH_SOURCE[0]}")/winget_submission.py" "$VERSION" 2>/dev/null); then
        record_target winget failed submission_state_unknown
        return
    fi
    case "$decision" in
        "already_published not_checked") record_target winget skipped already_published; return ;;
        "submission_pending not_checked") record_target winget skipped submission_pending; return ;;
        "submit synchronized"|"submit ahead"|"submit behind"|"submit diverged"|"submit unknown")
            WINGET_FORK=${decision#submit } ;;
        *) record_target winget failed submission_state_unknown; return ;;
    esac
    if submit_output=$(prepare_and_submit_winget 2>&1); then
        if grep -Eq '^Successfully created microsoft/winget-pkgs#[1-9][0-9]*[[:space:]]*$' <<< "$submit_output"; then
            record_target winget success submission_completed
        else
            record_target winget failed submission_unconfirmed
        fi
    else
        submit_status=$?
        if [[ "$submit_output" == *'does not have the correct permissions to execute `CreateRef`'* ]]; then
            record_target winget failed create_ref_permission_denied
        elif [[ "$submit_status" == 4 ]]; then
            record_target winget failed manifest_generation_failed
        elif [[ "$submit_status" == 5 ]]; then
            record_target winget failed manifest_validation_failed
        else
            record_target winget failed update_failed
        fi
    fi
}

prepare_and_submit_winget() (
    manifest_dir=$(mktemp -d "${KATANA_SCRATCH_DIR:-${TMPDIR:-/tmp}}/katana-winget.XXXXXXXX") || exit 4
    trap 'rm -rf -- "$manifest_dir"' EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM

    # 生成時の出力と送信時の受領番号を混同しないように、ここでは成否だけを確認する。
    if ! komac update "$PACKAGE_ID" \
        --version "$VERSION" \
        --urls "$MSI_URL" \
        --release-notes-url "https://github.com/yukiyukiyukihiro/KatanA/releases/tag/${TAG}" \
        --exit --output "$manifest_dir" \
        --token "$WINGET_GH_TOKEN" >/dev/null 2>&1; then
        exit 4
    fi
    if ! python3 -B "$(dirname "${BASH_SOURCE[0]}")/winget_manifest_urls.py" \
        "$manifest_dir" "$PACKAGE_ID" "$VERSION" "$ARTIFACTS_DIR/KatanA-windows-x86_64.msi"; then
        exit 5
    fi
    NO_COLOR=1 komac submit "$manifest_dir" --yes --token "$WINGET_GH_TOKEN" || exit 6
)
