use eframe::egui::{
    Event, InputState, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2,
};

const TRACKPAD_REST_SECONDS: f64 = 1.0;
const SCROLL_IDLE_SECONDS: f64 = 0.15;

#[derive(Default)]
pub(in super::super) struct ScrollGesture {
    held: Option<Modifiers>,
    expires_at: f64,
}

impl ScrollGesture {
    pub(super) fn take_browser_scroll(&mut self, input: &mut InputState, hovered: bool) -> Vec2 {
        /* WHY: ポインターが外へ出ても終端の入力を見逃さず、領域外では親の移動量を消費しない。 */
        let vertical = self.native_vertical_delta(input);
        if !hovered {
            return Vec2::ZERO;
        }
        let mut delta = std::mem::take(&mut input.smooth_scroll_delta);
        if let Some(y) = vertical {
            delta.y = y;
        }
        delta
    }

    fn native_vertical_delta(&mut self, input: &InputState) -> Option<f32> {
        /* WHY: egui は End で同一フレームの移動も消し、位相のない大きな移動を複数回に分ける。
         * OS が調整済みの移動を一度だけ送り、平滑化の残りは再送しない。 */
        let mut native = input.scroll_source().is_some_and(is_native_source);
        let mut y = 0.0;
        let mut use_egui = false;
        for event in &input.events {
            let Event::MouseWheel {
                unit,
                delta,
                modifiers,
                phase,
                source,
            } = event
            else {
                continue;
            };
            let keys = self.gesture_keys(input.time, *source, *phase, *modifiers);
            native |= is_native_source(*source);
            match vertical_movement(*unit, *source, *phase, keys, delta.y) {
                Some(amount) => y += amount,
                None => use_egui = true,
            }
        }
        (native && !use_egui)
            .then_some(y)
            .and_then(|dy| adjusted_delta(dy, input))
    }

    fn gesture_keys(
        &mut self,
        time: f64,
        source: MouseWheelSource,
        phase: TouchPhase,
        keys: Modifiers,
    ) -> Modifiers {
        /* WHY: egui は操作開始から追加された修飾キーを指を離すまで維持する。
         * 終端が届かなかった場合も WheelState と同じ無入力時間で次の操作に切り替える。 */
        if time > self.expires_at {
            self.held = None;
        }
        self.expires_at = time
            + if source == MouseWheelSource::Trackpad {
                TRACKPAD_REST_SECONDS
            } else {
                SCROLL_IDLE_SECONDS
            };
        match phase {
            TouchPhase::Start => self.held = Some(keys),
            TouchPhase::Move => {
                if let Some(held) = &mut self.held {
                    *held |= keys;
                }
            }
            TouchPhase::End | TouchPhase::Cancel => return self.held.take().unwrap_or(keys),
        }
        self.held.unwrap_or(keys)
    }
}

fn vertical_movement(
    unit: MouseWheelUnit,
    source: MouseWheelSource,
    phase: TouchPhase,
    keys: Modifiers,
    y: f32,
) -> Option<f32> {
    if unit != MouseWheelUnit::Point || !is_native_source(source) {
        return None;
    }
    if phase == TouchPhase::Cancel {
        return Some(0.0);
    }
    if keys.any() {
        return modifier_delta(keys);
    }
    Some(y)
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

fn modifier_delta(keys: Modifiers) -> Option<f32> {
    /* WHY: ズームから横スクロールに切り替えた際、平滑化中の縦成分を混ぜない。 */
    (keys.command || (keys.shift && !keys.alt)).then_some(0.0)
}

fn is_native_source(source: MouseWheelSource) -> bool {
    matches!(
        source,
        MouseWheelSource::Trackpad | MouseWheelSource::Momentum
    )
}
