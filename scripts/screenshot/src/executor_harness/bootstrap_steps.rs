use super::*;

pub(super) fn execute_steps(session: &mut Execution<'static>, steps: &[Step]) -> Result<()> {
    for (index, step) in steps.iter().enumerate() {
        println!("step {}/{}: {}", index + 1, steps.len(), step_label(step));
        let started = Instant::now();
        session.step_index = index;
        if session.execute(step)? {
            println!(
                "completed step {}/{} elapsed_ns={}",
                index + 1,
                steps.len(),
                started.elapsed().as_nanos()
            );
        }
    }
    Ok(())
}

const VIEWPORT_ASSERTION: &str = "assert_html_browser_viewport_matches_display_rect";
const CORNER_ASSERTION: &str = "assert_html_browser_display_corners_rgb";

fn step_label(step: &Step) -> &'static str {
    match step {
        Step::Launch(_) => "launch",
        Step::Wait(_) => "wait",
        Step::Screenshot(_) => "screenshot",
        Step::AssertScreenshotChanged(_) => "assert_screenshot_changed",
        Step::AssertScreenshotContainsRgb(_) => "assert_screenshot_contains_rgb",
        Step::RecordStart(_) => "record_start",
        Step::RecordStop(_) => "record_stop",
        Step::Scroll(_) => "scroll",
        Step::ExportPng(_) => "export_png",
        Step::OpenFile(_) => "open_file",
        Step::OpenWorkspace(_) => "open_workspace",
        Step::AssertActiveDocument(_) => "assert_active_document",
        Step::AssertDocumentFrame(_) => "assert_document_frame",
        Step::AssertHtmlBrowserOrigin(_) => "assert_html_browser_origin",
        Step::AssertHtmlBrowserFrameContainsRgb(_) => "assert_html_browser_frame_contains_rgb",
        Step::AssertHtmlBrowserViewportMatchesDisplayRect => VIEWPORT_ASSERTION,
        Step::AssertHtmlBrowserDisplayCornersRgb(_) => CORNER_ASSERTION,
        Step::AssertHttpRequests(_) => "assert_http_requests",
        Step::AssertUrlHistory(_) => "assert_url_history",
        Step::AssertDiffReview(_) => "assert_diff_review",
        Step::RecordRuntimeSnapshot(_) => "record_runtime_snapshot",
        Step::RecordPreviewGeometry(_) => "record_preview_geometry",
        Step::RecordTypography(_) => "record_typography",
        Step::AssertRuntimeSnapshot(_) => "assert_runtime_snapshot",
        Step::Action(_) => "action",
        Step::Drag(_) => "drag",
        Step::Quit => "quit",
    }
}
