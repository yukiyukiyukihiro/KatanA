use eframe::egui::{Event, InputState, MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2};

pub(super) fn take_browser_scroll(input: &mut InputState) -> Vec2 {
    /* WHY: HTML 上で消費した分を親のスクロール領域へ重ねて渡さない。 */
    let mut delta = std::mem::take(&mut input.smooth_scroll_delta);
    if let Some(y) = native_vertical_delta(input) {
        delta.y = y;
    }
    delta
}

fn native_vertical_delta(input: &InputState) -> Option<f32> {
    /* WHY: egui は End で同一フレームの移動も消し、位相のない大きな移動を複数回に分ける。
     * OS が調整済みの移動を一度だけ送り、後続フレームに残った平滑化分は再送しない。 */
    let mut y = input
        .scroll_source()
        .is_some_and(is_native_source)
        .then_some(0.0);
    for event in &input.events {
        match event {
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta,
                modifiers,
                phase,
                source,
            } if is_native_source(*source) => {
                if modifiers.any() {
                    return modifier_delta(*modifiers);
                }
                if *phase != TouchPhase::Cancel {
                    *y.get_or_insert(0.0) += delta.y;
                }
            }
            Event::MouseWheel { .. } => return None,
            _ => {}
        }
    }
    adjusted_delta(y?, input)
}

fn adjusted_delta(y: f32, input: &InputState) -> Option<f32> {
    if input.zoom_delta() != 1.0 {
        return Some(0.0);
    }
    if input.modifiers.any() {
        return modifier_delta(input.modifiers);
    }
    Some(y)
}

fn modifier_delta(keys: eframe::egui::Modifiers) -> Option<f32> {
    /* WHY: ズームから横スクロールに切り替えた際、平滑化中の縦成分を混ぜない。 */
    (keys.command || (keys.shift && !keys.alt)).then_some(0.0)
}

fn is_native_source(source: MouseWheelSource) -> bool {
    matches!(
        source,
        MouseWheelSource::Trackpad | MouseWheelSource::Momentum
    )
}
