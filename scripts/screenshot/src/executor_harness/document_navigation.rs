use super::browser_assertions::async_assert_deadline;
use super::document_frames::wait_for_document_surface_idle;
use super::frame_progress::document_frame_identity;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn advance_document_and_wait(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    timeout_seconds: f64,
) -> Result<()> {
    wait_for_document_surface_idle(
        harness,
        recording.as_deref_mut(),
        DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
        "document navigation",
    )?;
    let previous = document_frame_identity(harness)
        .context("document_next requires an active document frame")?;
    harness
        .state_mut()
        .document_next_for_test()
        .map_err(anyhow::Error::msg)?;
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        ensure_no_document_failure(harness)?;
        if document_advanced(harness, &previous) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(document_advance_timeout(
                harness,
                &previous,
                timeout_seconds,
            ));
        }
        sleep_frame(POLLING_FPS);
    }
}

fn ensure_no_document_failure(harness: &mut Harness<'_, KatanaApp>) -> Result<()> {
    if let Some(failure) = harness.state_mut().document_failure_for_test() {
        bail!("document viewer failed while advancing:\n{failure}");
    }
    Ok(())
}

fn document_advanced(
    harness: &mut Harness<'_, KatanaApp>,
    previous: &DocumentFrameIdentity,
) -> bool {
    let Some(current) = document_frame_identity(harness) else {
        return false;
    };
    let idle = harness.state_mut().document_is_idle_for_test() == Some(true);
    let advanced = idle
        && current.document_path == previous.document_path
        && current.active_index == previous.active_index.saturating_add(1);
    if advanced {
        println!(
            "  document advanced: format={}, item={}/{}",
            current.format,
            current.active_index.saturating_add(1),
            current.item_count
        );
    }
    advanced
}

fn document_advance_timeout(
    harness: &mut Harness<'_, KatanaApp>,
    previous: &DocumentFrameIdentity,
    timeout_seconds: f64,
) -> anyhow::Error {
    let current = document_frame_identity(harness);
    let idle = harness.state_mut().document_is_idle_for_test();
    let failure = harness.state_mut().document_failure_for_test();
    anyhow::anyhow!(
        "document viewer did not advance from item {} within {timeout_seconds:.2}s: current={current:?}, idle={idle:?}, failure={failure:?}",
        previous.active_index.saturating_add(1)
    )
}
