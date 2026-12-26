use super::*;

pub(super) fn assert_diff_review(
    harness: &mut Harness<'_, KatanaApp>,
    assertion: &AssertDiffReviewStep,
) -> Result<()> {
    harness.run_steps(FRAME_ASSERTION_COUNT);
    let snapshot = harness
        .state_mut()
        .app_state_mut()
        .layout
        .diff_review_snapshot()
        .context("expected an active diff review, but no diff review is active")?;

    assert_snapshot(&snapshot, assertion)
}

fn assert_snapshot(
    snapshot: &katana_ui::state::layout::DiffReviewSnapshot,
    assertion: &AssertDiffReviewStep,
) -> Result<()> {
    if let Some(expected_count) = assertion.file_count {
        if snapshot.file_count != expected_count {
            bail!(
                "diff review assertion failed: expected {expected_count} files, got {}",
                snapshot.file_count
            );
        }
    }

    assert_contains(
        "target path",
        &snapshot.target_path,
        assertion.target_path_contains.as_deref(),
    )?;
    assert_contains(
        "before content",
        &snapshot.before,
        assertion.before_contains.as_deref(),
    )?;
    assert_contains(
        "after content",
        &snapshot.after,
        assertion.after_contains.as_deref(),
    )?;

    println!("  diff review matched: {}", snapshot.target_path);
    Ok(())
}

fn assert_contains(label: &str, actual: &str, expected: Option<&str>) -> Result<()> {
    if let Some(expected) = expected {
        ensure!(
            actual.contains(expected),
            "diff review assertion failed: expected {label} to contain {expected:?}, got {actual:?}"
        );
    }
    Ok(())
}
