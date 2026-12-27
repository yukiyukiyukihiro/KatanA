use super::{HtmlBrowserSurface, egui, pointer_motion, scroll_frame};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase};
use katana_document_viewer::browser_session::{HtmlBrowserSource, HtmlBrowserViewport};
use std::time::{Duration, Instant};

#[path = "image_html_scroll_gesture_tests.rs"]
mod gesture;

const SCREEN: egui::Vec2 = egui::vec2(320.0, 240.0);
const RETINA_WIDTH: u32 = 640;
const RETINA_HEIGHT: u32 = 480;
const FRAME_TIMEOUT: Duration = Duration::from_secs(10);
const UPDATE_INTERVAL: Duration = Duration::from_millis(10);
const POINTER: egui::Pos2 = egui::pos2(60.0, 60.0);

fn event(phase: TouchPhase, y: f32) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: egui::vec2(0.0, y),
        modifiers: Modifiers::NONE,
        phase,
        source: MouseWheelSource::Trackpad,
    }
}

fn settled_scroll(ctx: &egui::Context, surface: &mut HtmlBrowserSurface) -> f32 {
    let end = Instant::now() + FRAME_TIMEOUT;
    while !surface.is_idle() {
        assert!(Instant::now() < end, "browser did not finish its input");
        let adapter = surface.adapter.as_ref().unwrap();
        if let Some(update) = adapter.wait_for_update(UPDATE_INTERVAL) {
            surface.apply_update(ctx, update);
        }
    }
    surface.poll(ctx);
    assert!(surface.error.is_none(), "{:?}", surface.error);
    surface.frame_scroll_metrics().unwrap().0
}

fn browser(ctx: &egui::Context) -> HtmlBrowserSurface {
    let source = HtmlBrowserSource::new(
        "<style>body{height:4000px;margin:0}</style><div style='height:60px;background:red'></div>",
        "https://example.test/scroll.html",
    )
    .unwrap();
    let mut surface = HtmlBrowserSurface::start(source);
    let viewport = HtmlBrowserViewport::new(RETINA_WIDTH, RETINA_HEIGHT, 2.0).unwrap();
    assert!(surface.start_pending_session(viewport));
    surface.wait_for_frame_for_test(ctx, FRAME_TIMEOUT).unwrap();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    scroll_frame(ctx, &mut surface, rect, pointer_motion(rect, POINTER));
    assert_eq!(settled_scroll(ctx, &mut surface), 0.0);
    surface
}

#[test]
fn trackpad_scroll_survives_coalesced_end_on_retina() {
    let _guard = crate::preview_pane::html_browser_runtime_test_guard();
    let ctx = egui::Context::default();
    let mut surface = browser(&ctx);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    assert!(surface.frame_matching_rgb_pixels([255, 0, 0]).unwrap() > 0);
    let mut input = pointer_motion(rect, POINTER);
    input.events.extend([
        event(TouchPhase::Start, 0.0),
        event(TouchPhase::Move, -35.0),
        event(TouchPhase::Move, -65.0),
        event(TouchPhase::End, 0.0),
    ]);
    let started = Instant::now();
    scroll_frame(&ctx, &mut surface, rect, input);
    let y = settled_scroll(&ctx, &mut surface);
    eprintln!("trackpad batch y={y} after {:?}", started.elapsed());
    assert_eq!(y, 100.0);
    assert_eq!(surface.frame_matching_rgb_pixels([255, 0, 0]), Some(0));
    scroll_frame(&ctx, &mut surface, rect, pointer_motion(rect, POINTER));
    assert_eq!(settled_scroll(&ctx, &mut surface), 100.0);
}

#[test]
fn trackpad_scroll_moves_full_distance_on_first_dispatch() {
    let _guard = crate::preview_pane::html_browser_runtime_test_guard();
    let ctx = egui::Context::default();
    let mut surface = browser(&ctx);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let mut input = pointer_motion(rect, POINTER);
    input.events.push(event(TouchPhase::Move, -120.0));
    let started = Instant::now();
    scroll_frame(&ctx, &mut surface, rect, input);
    let y = settled_scroll(&ctx, &mut surface);
    eprintln!("trackpad single y={y} after {:?}", started.elapsed());
    assert_eq!(y, 120.0);
    for _ in 0..4 {
        scroll_frame(&ctx, &mut surface, rect, pointer_motion(rect, POINTER));
    }
    assert_eq!(settled_scroll(&ctx, &mut surface), 120.0);
}

#[test]
fn trackpad_scroll_momentum_reverses_without_replaying_old_delta() {
    let _guard = crate::preview_pane::html_browser_runtime_test_guard();
    let ctx = egui::Context::default();
    let mut surface = browser(&ctx);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    for (distance, position) in [(-128.0, 128.0), (26.5, 101.5), (1.5, 100.0)] {
        let mut input = pointer_motion(rect, POINTER);
        let mut motion = event(TouchPhase::Move, distance);
        if let Event::MouseWheel { source, .. } = &mut motion {
            *source = MouseWheelSource::Momentum;
        }
        input.events.push(motion);
        scroll_frame(&ctx, &mut surface, rect, input);
        assert_eq!(settled_scroll(&ctx, &mut surface), position);
    }
}

#[test]
fn trackpad_scroll_does_not_take_zoom_or_outside_motion() {
    let _guard = crate::preview_pane::html_browser_runtime_test_guard();
    let ctx = egui::Context::default();
    let mut surface = browser(&ctx);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    for (pos, keys) in [
        (POINTER, Modifiers::COMMAND),
        (POINTER, Modifiers::SHIFT),
        (egui::pos2(400.0, 250.0), Modifiers::NONE),
    ] {
        let mut input = pointer_motion(rect, pos);
        input.events.push(Event::ModifiersChanged(keys));
        let mut motion = event(TouchPhase::Move, -120.0);
        if let Event::MouseWheel { modifiers, .. } = &mut motion {
            *modifiers = keys;
        }
        input.events.push(motion);
        scroll_frame(&ctx, &mut surface, rect, input);
        assert_eq!(settled_scroll(&ctx, &mut surface), 0.0, "{pos:?} {keys:?}");
    }
}

#[test]
fn trackpad_scroll_keeps_horizontal_motion_and_leaves_ordinary_wheels_to_egui() {
    for source in [MouseWheelSource::Trackpad, MouseWheelSource::Wheel] {
        let mut input =
            pointer_motion(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN), POINTER);
        input.events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: egui::vec2(24.0, -120.0),
            modifiers: Modifiers::NONE,
            phase: TouchPhase::Move,
            source,
        });
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(input, |ui| {
            ui.input_mut(|state| {
                let smoothed = state.smooth_scroll_delta;
                let delta =
                    super::scroll::ScrollGesture::default().take_browser_scroll(state, true);
                assert_eq!(delta.x, smoothed.x);
                let expected = if source == MouseWheelSource::Wheel {
                    smoothed.y
                } else {
                    -120.0
                };
                assert_eq!(delta.y, expected);
                assert_eq!(state.smooth_scroll_delta, egui::Vec2::ZERO);
            });
        });
        output.textures_delta.clear();
    }
}
