use super::{POINTER, SCREEN, browser, egui, event, pointer_motion, scroll_frame, settled_scroll};
use egui::{Event, Modifiers, TouchPhase};

fn motion(phase: TouchPhase, y: f32, keys: Modifiers) -> Event {
    let mut wheel = event(phase, y);
    if let Event::MouseWheel { modifiers, .. } = &mut wheel {
        *modifiers = keys;
    }
    wheel
}

#[test]
fn trackpad_scroll_releasing_shift_keeps_the_horizontal_axis_until_end() {
    let _guard = crate::preview_pane::html_browser_runtime_test_guard();
    let ctx = egui::Context::default();
    let mut surface = browser(&ctx);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let mut position_after = |events: Vec<Event>| {
        let mut input = pointer_motion(rect, POINTER);
        input.events.extend(events);
        scroll_frame(&ctx, &mut surface, rect, input);
        settled_scroll(&ctx, &mut surface)
    };
    let start = vec![
        Event::ModifiersChanged(Modifiers::SHIFT),
        motion(TouchPhase::Start, 0.0, Modifiers::SHIFT),
        motion(TouchPhase::Move, -30.0, Modifiers::SHIFT),
    ];
    assert_eq!(position_after(start), 0.0);
    let released = vec![
        Event::ModifiersChanged(Modifiers::NONE),
        event(TouchPhase::Move, -90.0),
    ];
    assert_eq!(position_after(released), 0.0);
    let end = vec![event(TouchPhase::Move, -15.0), event(TouchPhase::End, 0.0)];
    assert_eq!(position_after(end), 0.0);
    assert_eq!(position_after(vec![event(TouchPhase::Move, -120.0)]), 120.0);
}

fn frame(
    ctx: &egui::Context,
    gesture: &mut super::super::scroll::ScrollGesture,
    time: f64,
    hovered: bool,
    events: Vec<Event>,
) -> egui::Vec2 {
    let mut input = pointer_motion(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN), POINTER);
    input.time = Some(time);
    input.events.extend(events);
    let mut delta = egui::Vec2::ZERO;
    let mut output = ctx.run_ui(input, |ui| {
        ui.input_mut(|state| {
            let before = state.smooth_scroll_delta;
            delta = gesture.take_browser_scroll(state, hovered);
            if !hovered {
                assert_eq!(state.smooth_scroll_delta, before);
            }
        });
    });
    output.textures_delta.clear();
    delta
}

#[test]
fn trackpad_scroll_latches_late_shift_and_resets_on_cancel_outside() {
    let ctx = egui::Context::default();
    let mut gesture = Default::default();
    let events = vec![
        event(TouchPhase::Start, 0.0),
        motion(TouchPhase::Move, -20.0, Modifiers::SHIFT),
    ];
    assert_eq!(
        frame(&ctx, &mut gesture, 0.0, true, events),
        egui::vec2(-20.0, 0.0)
    );
    let movement = || vec![event(TouchPhase::Move, -30.0)];
    assert_eq!(
        frame(&ctx, &mut gesture, 0.01, true, movement()),
        egui::vec2(-30.0, 0.0)
    );
    let cancel = vec![event(TouchPhase::Cancel, 0.0)];
    assert_eq!(
        frame(&ctx, &mut gesture, 0.02, false, cancel),
        egui::Vec2::ZERO
    );
    assert_eq!(frame(&ctx, &mut gesture, 0.03, true, movement()).y, -30.0);
}

#[test]
fn trackpad_scroll_releases_modifiers_when_the_end_event_is_missing() {
    let ctx = egui::Context::default();
    let mut gesture = Default::default();
    let start = vec![motion(TouchPhase::Start, 0.0, Modifiers::SHIFT)];
    frame(&ctx, &mut gesture, 0.0, false, start);
    let movement = || vec![event(TouchPhase::Move, -45.0)];
    assert_eq!(
        frame(&ctx, &mut gesture, 0.5, true, movement()),
        egui::vec2(-45.0, 0.0)
    );
    assert_eq!(frame(&ctx, &mut gesture, 1.6, true, movement()).y, -45.0);
}
