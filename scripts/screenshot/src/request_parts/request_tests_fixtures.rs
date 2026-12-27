#[test]
fn browser_evidence_actions_are_valid_request_steps() {
    let request = serde_json::from_str::<Request>(include_str!("fixtures/browser-evidence.json"));

    let request = request.expect("browser evidence request");
    assert!(matches!(
        request.steps.first(),
        Some(Step::OpenFile(step))
            if step.wait_for_html_frame == Some(true) && step.max_first_frame_seconds == Some(5.0)
    ));
    assert!(request.steps.iter().any(|step| matches!(
        step,
        Step::Action(action) if matches!(
            &action.action,
            UiAction::OpenUrl {
                url,
                timeout_seconds,
                expected_error_contains: None,
            }
                if url == "file:///tmp/index.html" && *timeout_seconds == 30.0
        )
    )));
    assert_browser_input_waits(&request);
}

fn assert_browser_input_waits(request: &Request) {
    assert!(request.steps.iter().any(|step| matches!(
        step,
        Step::Action(action) if matches!(
            action.action,
            UiAction::ClickHtmlViewportFraction {
                x_fraction: 0.07,
                y_fraction: 0.96,
                wait_for_html_frame: true,
                ..
            }
        )
    )));
    assert!(request.steps.iter().any(|step| matches!(
        step,
        Step::Action(action) if matches!(
            action.action,
            UiAction::PressKey {
                wait_for_html_frame: true,
                ..
            }
        )
    )));
}
