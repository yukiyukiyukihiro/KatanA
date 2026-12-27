use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn assert_html_browser_origin(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    assertion: &AssertHtmlBrowserOriginStep,
) -> Result<()> {
    let deadline = async_assert_deadline(assertion.timeout_seconds)?;
    loop {
        let origin = harness.state_mut().html_browser_origin_for_test();
        if origin
            .as_deref()
            .is_some_and(|origin| origin.ends_with(&assertion.origin_ends_with))
        {
            println!(
                "  HTML browser origin matched: {}",
                origin.unwrap_or_default()
            );
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "HTML browser origin did not end with {:?} within {:.2}s; last origin was {:?}",
                assertion.origin_ends_with,
                assertion.timeout_seconds,
                origin
            );
        }
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        sleep_frame(POLLING_FPS);
    }
}

pub(super) fn assert_html_browser_frame_contains_rgb(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    assertion: &AssertHtmlBrowserFrameContainsRgbStep,
) -> Result<()> {
    let deadline = async_assert_deadline(assertion.timeout_seconds)?;
    loop {
        let matching = harness
            .state_mut()
            .html_browser_frame_matching_rgb_pixels_for_test(assertion.rgb)
            .unwrap_or(0);
        if matching >= assertion.min_pixels {
            println!("  matching KRR frame RGB pixels: {matching}");
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "KRR frame contains {matching} pixels at rgb({},{},{}), expected at least {} within {:.2}s",
                assertion.rgb[0],
                assertion.rgb[1],
                assertion.rgb[2],
                assertion.min_pixels,
                assertion.timeout_seconds
            );
        }
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        sleep_frame(POLLING_FPS);
    }
}

pub(super) fn assert_http_requests(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    server: &FixtureHttpServer,
    assertion: &crate::request::AssertHttpRequestsStep,
) -> Result<()> {
    let deadline = async_assert_deadline(assertion.timeout_seconds)?;
    loop {
        let actual = server.requested_paths()?;
        let missing = assertion
            .paths
            .iter()
            .filter(|path| !actual.contains(path))
            .cloned()
            .collect::<Vec<_>>();
        if missing.is_empty() {
            server.assert_requested(&assertion.paths)?;
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(http_request_timeout(
                harness,
                missing,
                actual,
                assertion.timeout_seconds,
            ));
        }
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        sleep_frame(POLLING_FPS);
    }
}

pub(super) fn async_assert_deadline(timeout_seconds: f64) -> Result<Instant> {
    ensure!(
        timeout_seconds.is_finite() && timeout_seconds > 0.0,
        "async assertion timeout must be a positive finite number"
    );
    Ok(Instant::now() + Duration::from_secs_f64(timeout_seconds))
}

pub(super) fn wait_for_browser_scroll(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    initial_scroll: f32,
    direction: ScrollDirection,
    pixels: f32,
) -> Result<()> {
    const SCROLL_TIMEOUT_SECONDS: f64 = 10.0;
    const SCROLL_TOLERANCE: f32 = 1.0;
    let deadline = async_assert_deadline(SCROLL_TIMEOUT_SECONDS)?;
    loop {
        let (scroll_y, max_scroll) = browser_scroll_state(harness)?;
        let expected = expected_scroll(initial_scroll, pixels, direction, max_scroll);
        if (scroll_y - expected).abs() <= SCROLL_TOLERANCE {
            println!("  HTML browser scroll settled: {scroll_y:.2}/{max_scroll:.2}");
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "HTML browser scroll did not settle within {SCROLL_TIMEOUT_SECONDS:.2}s: expected {expected:.2}, observed {scroll_y:.2}, max {max_scroll:.2}"
            );
        }
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        sleep_frame(POLLING_FPS);
    }
}

fn browser_scroll_state(harness: &mut Harness<'_, KatanaApp>) -> Result<(f32, f32)> {
    let (scroll_y, content_height) = harness
        .state_mut()
        .html_browser_frame_scroll_metrics_for_test()
        .context("expected HTML browser scroll metrics")?;
    let viewport_height = harness
        .state_mut()
        .html_browser_frame_viewport_for_test()
        .context("expected HTML browser viewport while waiting for scroll")?
        .1;
    Ok((scroll_y, (content_height - viewport_height).max(0.0)))
}

fn expected_scroll(initial: f32, pixels: f32, direction: ScrollDirection, max: f32) -> f32 {
    match direction {
        ScrollDirection::Down => (initial + pixels).min(max),
        ScrollDirection::Up => (initial - pixels).max(0.0),
        ScrollDirection::Left | ScrollDirection::Right => initial,
    }
}

fn http_request_timeout(
    harness: &mut Harness<'_, KatanaApp>,
    missing: Vec<String>,
    actual: Vec<String>,
    timeout_seconds: f64,
) -> anyhow::Error {
    let app = harness.state_mut();
    let pending = format!("{:?}", app.pending_action_for_test());
    let url_tab = &app.app_state_for_test().url_tab;
    anyhow::anyhow!(
        "fixture HTTP requests are missing {missing:?} after {timeout_seconds:.2}s; received {actual:?}; pending_action={pending}; url_loading={}; url_input={:?}; url_error={:?}; active_path={:?}",
        url_tab.is_loading,
        url_tab.input,
        url_tab.last_error,
        app.app_state_for_test().active_path()
    )
}

pub(super) fn assert_html_browser_viewport_matches_display_rect(
    harness: &mut Harness<'_, KatanaApp>,
) -> Result<()> {
    harness.run_steps(FRAME_ASSERTION_COUNT);
    let app = harness.state_mut();
    let display = app
        .html_browser_display_rect_for_test()
        .context("expected an active HTML display rect")?;
    let viewport = app
        .html_browser_frame_viewport_for_test()
        .context("expected an active KRR frame viewport")?;
    let display_size = (display.width(), display.height());
    ensure!(
        (viewport.0 - display_size.0).abs() <= 1.0 && (viewport.1 - display_size.1).abs() <= 1.0,
        "KRR viewport {viewport:?} does not match HTML display rect {display_size:?}"
    );
    println!("  KRR viewport matches HTML display rect: {viewport:?}");
    Ok(())
}
