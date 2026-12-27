#[test]
fn runtime_resource_steps_deserialize_progress_and_idle_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let request =
        serde_json::from_str::<Request>(include_str!("fixtures/runtime-resource-cycle.json"))?;

    assert!(matches!(
        &request.steps[0],
        Step::RecordRuntimeSnapshot(step) if step.name == "idle"
    ));
    assert!(matches!(
        &request.steps[1],
        Step::Action(action)
            if action.action == (UiAction::CloseActiveDocument { wait_seconds: 0.5 })
    ));
    assert_cycle_and_idle_bounds(&request);
    Ok(())
}

fn assert_cycle_and_idle_bounds(request: &Request) {
    assert!(matches!(
        &request.steps[2],
        Step::Action(action)
            if matches!(
                &action.action,
                UiAction::RunMixedDocumentCycles {
                    cycles: 10,
                    expected_document_item_count: 2,
                    ..
                }
            )
    ));
    assert!(matches!(
        &request.steps[3],
        Step::AssertRuntimeSnapshot(step)
            if step.min_html_frames_observed == 10
                && step.min_document_frames_observed == 10
                && step.max_office_workers == 0
    ));
}

#[test]
fn multi_format_fixture_uses_real_xlsx_tab_click_and_frame_assertion()
-> Result<(), Box<dyn std::error::Error>> {
    let request: Request = serde_json::from_str(include_str!(
        "../../examples/v0-22-38-multi-format-documents.json"
    ))?;
    let xlsx_click = clicks_sheet(&request);
    let frame_assertion = request.steps.iter().any(|step| {
        matches!(
            step,
            Step::AssertDocumentFrame(assertion)
                if assertion.format == "xlsx"
                    && assertion.item_count == 2
                    && assertion.node_kind == "Grid"
                    && assertion.active_index == 1
        )
    });
    assert!(xlsx_click, "fixture must click the bottom sheet rail");
    assert!(
        frame_assertion,
        "fixture must assert the selected sheet index"
    );
    Ok(())
}

fn clicks_sheet(request: &Request) -> bool {
    request.steps.iter().any(|step| {
        matches!(
            step,
            Step::Action(action)
                if matches!(
                    &action.action,
                    UiAction::ClickNode {
                        label,
                        button: super::ClickButton::Primary,
                        ..
                    } if label == "Notes"
                )
        )
    })
}

#[test]
fn scroll_steps_accept_horizontal_and_vertical_directions() -> Result<(), Box<dyn std::error::Error>>
{
    let request = serde_json::from_str::<Request>(include_str!("fixtures/scroll-directions.json"))?;
    let directions = request
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Scroll(scroll) => Some(scroll.direction),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(
        directions,
        vec![
            ScrollDirection::Up,
            ScrollDirection::Down,
            ScrollDirection::Left,
            ScrollDirection::Right,
        ]
    );
    Ok(())
}
