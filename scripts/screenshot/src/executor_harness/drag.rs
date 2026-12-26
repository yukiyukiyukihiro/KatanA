use super::frame_progress::step_for_seconds;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn perform_drag_by_labels(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    from_label: &str,
    to_label: &str,
    move_steps: u32,
    hold_seconds: f64,
    wait_seconds: f64,
) -> Result<()> {
    let move_steps = move_steps.max(1);

    let from_node = harness.get_by_label(from_label);
    let to_node = harness.get_by_label(to_label);
    let from_pos = from_node.rect().center();
    let to_pos = to_node.rect().center();

    move_pointer(harness, recording.as_deref_mut(), from_pos)?;

    if hold_seconds > 0.0 {
        step_for_seconds(harness, recording.as_deref_mut(), hold_seconds)?;
    }

    pointer_button(harness, recording.as_deref_mut(), from_pos, true)?;

    for i in 1..=move_steps {
        let t = (i as f32) / (move_steps as f32);
        let current = egui::pos2(
            from_pos.x + (to_pos.x - from_pos.x) * t,
            from_pos.y + (to_pos.y - from_pos.y) * t,
        );
        move_pointer(harness, recording.as_deref_mut(), current)?;
        sleep_frame(POLLING_FPS);
    }

    pointer_button(harness, recording.as_deref_mut(), to_pos, false)?;

    step_for_seconds(harness, recording, wait_seconds)?;
    Ok(())
}

fn move_pointer(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
    position: egui::Pos2,
) -> Result<()> {
    harness
        .input_mut()
        .events
        .push(egui::Event::PointerMoved(position));
    harness.step();
    maybe_capture_recording_frame(harness, recording)?;
    Ok(())
}

fn pointer_button(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
    position: egui::Pos2,
    pressed: bool,
) -> Result<()> {
    harness.input_mut().events.push(egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
    maybe_capture_recording_frame(harness, recording)?;
    Ok(())
}
