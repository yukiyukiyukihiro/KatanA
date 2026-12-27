use super::browser_assertions::async_assert_deadline;
use super::browser_frames::html_browser_frame_advanced;
use super::frame_progress::html_browser_frame_identity;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn wait_for_html_browser_frame(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    previous_frame: Option<HtmlBrowserFrameIdentity>,
    timeout_seconds: f64,
) -> Result<Duration> {
    let started_at = Instant::now();
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        let current_frame = html_browser_frame_identity(harness);
        if html_browser_frame_advanced(previous_frame.as_ref(), current_frame.as_ref()) {
            let elapsed = started_at.elapsed();
            println!(
                "  HTML browser first frame ready in {:.3}s",
                elapsed.as_secs_f64()
            );
            return Ok(elapsed);
        }
        if Instant::now() >= deadline {
            bail!("HTML browser did not produce an initial frame within {timeout_seconds:.2}s");
        }
        sleep_frame(POLLING_FPS);
    }
}

pub(super) fn assert_first_frame_latency(
    surface: &str,
    elapsed: Duration,
    maximum_seconds: Option<f64>,
) -> Result<()> {
    let Some(maximum_seconds) = maximum_seconds else {
        return Ok(());
    };
    ensure!(
        maximum_seconds.is_finite() && maximum_seconds > 0.0,
        "max_first_frame_seconds must be a positive finite number"
    );
    ensure!(
        elapsed.as_secs_f64() <= maximum_seconds,
        "{surface} first frame took {:.3}s, exceeding the {:.3}s regression limit",
        elapsed.as_secs_f64(),
        maximum_seconds
    );
    Ok(())
}

pub(super) fn opened_url_frame_ready(
    previous_frame: Option<&HtmlBrowserFrameIdentity>,
    current_frame: Option<&HtmlBrowserFrameIdentity>,
    is_loading: bool,
    active_source_url: &str,
) -> bool {
    !is_loading
        && current_frame.is_some_and(|current| current.origin == active_source_url)
        && html_browser_frame_advanced(previous_frame, current_frame)
}

pub(super) fn open_url_and_wait_for_html_frame(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    url: &str,
    timeout_seconds: f64,
    expected_error_contains: Option<&str>,
) -> Result<()> {
    let previous_frame = start_navigation(harness, url);
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        let (error, is_loading, active_source_url) = url_state(harness);
        if let Some(error) = error {
            return handle_url_error(url, error, expected_error_contains);
        }
        let current_frame = html_browser_frame_identity(harness);
        if opened_url_frame_ready(
            previous_frame.as_ref(),
            current_frame.as_ref(),
            is_loading,
            &active_source_url,
        ) {
            return handle_ready_url(url, expected_error_contains, current_frame);
        }
        if Instant::now() >= deadline {
            bail!(
                "URL {url:?} did not produce its HTML frame within {timeout_seconds:.2}s; \
                 active source was {active_source_url:?}, last frame was {current_frame:?}, \
                 loading was {is_loading}"
            );
        }
        sleep_frame(POLLING_FPS);
    }
}

fn handle_url_error(url: &str, error: String, expected: Option<&str>) -> Result<()> {
    if let Some(expected) = expected {
        ensure!(
            error.contains(expected),
            "opening URL {url:?} failed with {error:?}, expected diagnostic containing {expected:?}"
        );
        println!("  URL produced expected diagnostic: {error}");
        return Ok(());
    }
    bail!("opening URL {url:?} failed: {error}");
}

fn handle_ready_url(
    url: &str,
    expected: Option<&str>,
    frame: Option<HtmlBrowserFrameIdentity>,
) -> Result<()> {
    ensure!(
        expected.is_none(),
        "URL {url:?} produced an HTML frame, expected an error containing {:?}",
        expected.unwrap_or_default()
    );
    let frame = frame.expect("ready frame was present");
    println!(
        "  URL produced HTML frame: origin={:?}, generation={}",
        frame.origin, frame.generation
    );
    Ok(())
}

fn url_state(harness: &mut Harness<'_, KatanaApp>) -> (Option<String>, bool, String) {
    let app = harness.state_mut();
    (
        app.app_state_for_test()
            .url_tab
            .last_error
            .as_ref()
            .map(ToString::to_string),
        app.app_state_for_test().url_tab.is_loading,
        app.app_state_for_test().url_tab.input.clone(),
    )
}

fn start_navigation(
    harness: &mut Harness<'_, KatanaApp>,
    url: &str,
) -> Option<HtmlBrowserFrameIdentity> {
    let previous_frame = html_browser_frame_identity(harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenUrl(url.to_string()));
    previous_frame
}
