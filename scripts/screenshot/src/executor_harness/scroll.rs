use super::browser_assertions::wait_for_browser_scroll;
use super::video::maybe_capture_recording_frame;
use super::viewport::scroll_delta;
use super::workspace::sleep_frame;
use super::*;
use crate::request::ScrollStep;
use egui::{Event, MouseWheelSource, TouchPhase, Vec2};

const SCROLL_SETTLE_FRAMES: usize = 6;

struct BrowserScroll {
    position: egui::Pos2,
    initial: f32,
    distance: f32,
}

fn browser_target(app: &KatanaApp, step: &ScrollStep) -> Result<Option<BrowserScroll>> {
    if !matches!(step.direction, ScrollDirection::Up | ScrollDirection::Down) {
        return Ok(None);
    }
    let Some((initial, _)) = app.html_browser_frame_scroll_metrics_for_test() else {
        return Ok(None);
    };
    let (_, height) = app
        .html_browser_frame_viewport_for_test()
        .context("missing HTML viewport before scroll")?;
    let rect = app
        .html_browser_display_rect_for_test()
        .context("missing HTML display area before scroll")?;
    ensure!(
        rect.is_positive() && rect.is_finite(),
        "invalid HTML display area"
    );
    /* WHY: アプリが消費した後の入力残量はゼロになるため、操作で指定した距離を期待値にする。 */
    Ok(Some(BrowserScroll {
        position: rect.center(),
        initial,
        distance: step.pixels * height / rect.height(),
    }))
}

fn wheel(source: MouseWheelSource, phase: TouchPhase, delta: Vec2) -> Event {
    Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        modifiers: egui::Modifiers::NONE,
        phase,
        source,
    }
}

fn motion(input: &mut egui::RawInput, position: egui::Pos2, delta: Vec2, html: bool, last: bool) {
    input.events.push(Event::PointerMoved(position));
    if html {
        input
            .events
            .push(wheel(MouseWheelSource::Trackpad, TouchPhase::Move, delta));
        if last {
            /* WHY: 指を離す通知と最後の移動が同時に届く実機の欠落条件を再現する。 */
            input.events.push(wheel(
                MouseWheelSource::Trackpad,
                TouchPhase::End,
                Vec2::ZERO,
            ));
        }
    } else {
        input
            .events
            .push(wheel(MouseWheelSource::Unknown, TouchPhase::Move, delta));
    }
}

impl Execution<'_> {
    pub(super) fn scroll(&mut self, s: &ScrollStep) -> Result<()> {
        let browser = browser_target(self.harness.state_mut(), s)?;
        let fps = self
            .recording
            .as_ref()
            .map(|r| r.fps as f64)
            .unwrap_or(DEFAULT_CAPTURE_FPS as f64);
        let frames = ((s.duration_seconds * fps) as usize).max(1);
        let delta = scroll_delta(s.direction, s.pixels / frames as f32);
        for frame in 0..frames {
            let position = browser
                .as_ref()
                .map(|b| b.position)
                .unwrap_or_else(|| self.harness.ctx.viewport_rect().center());
            motion(
                self.harness.input_mut(),
                position,
                delta,
                browser.is_some(),
                frame + 1 == frames,
            );
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(fps);
        }
        self.settle_scroll(browser, s.direction, fps)
    }

    fn settle_scroll(
        &mut self,
        browser: Option<BrowserScroll>,
        direction: ScrollDirection,
        fps: f64,
    ) -> Result<()> {
        if browser.is_none() {
            let pos = self.harness.ctx.viewport_rect().center();
            let input = self.harness.input_mut();
            input.events.push(Event::PointerMoved(pos));
            input.events.push(wheel(
                MouseWheelSource::Unknown,
                TouchPhase::End,
                Vec2::ZERO,
            ));
        }
        for _ in 0..SCROLL_SETTLE_FRAMES {
            self.harness.step();
            maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
            sleep_frame(fps);
        }
        if let Some(target) = browser {
            wait_for_browser_scroll(
                &mut self.harness,
                self.recording.as_mut(),
                target.initial,
                direction,
                target.distance,
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_html_movement_and_end_reach_one_input_frame() {
        let mut input = egui::RawInput::default();
        let position = egui::pos2(340.0, 240.0);
        let delta = egui::vec2(0.0, -120.0);
        motion(&mut input, position, delta, true, true);
        assert_eq!(
            input.events,
            vec![
                Event::PointerMoved(position),
                wheel(MouseWheelSource::Trackpad, TouchPhase::Move, delta),
                wheel(MouseWheelSource::Trackpad, TouchPhase::End, Vec2::ZERO),
            ]
        );
    }

    #[test]
    fn intermediate_html_frames_and_other_targets_do_not_end_early() {
        let pos = egui::pos2(300.0, 200.0);
        let delta = egui::vec2(0.0, 37.5);
        for (html, last, source) in [
            (true, false, MouseWheelSource::Trackpad),
            (false, true, MouseWheelSource::Unknown),
        ] {
            let mut input = egui::RawInput::default();
            motion(&mut input, pos, delta, html, last);
            assert_eq!(
                input.events,
                vec![
                    Event::PointerMoved(pos),
                    wheel(source, TouchPhase::Move, delta)
                ]
            );
        }
    }
}
