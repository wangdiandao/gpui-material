use std::rc::Rc;

use gpui::{
    App, Context, Entity, FocusHandle, Hitbox, HitboxId, MouseButton, MouseDownEvent,
    MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Subscription, TouchDragEvent,
    TouchPhase, WeakEntity, Window, px,
};
use gpui_material_foundation::{DragCapture, InteractionState, InteractionTracker};
use gpui_material_theme::Direction;

use super::SplitAxis;

const DRAG_SLOP: Pixels = px(4.);

pub(super) type RatioRequest = Rc<dyn Fn(f32, &mut Window, &mut App)>;

pub(super) struct SplitResizeBinding {
    pub(super) axis: SplitAxis,
    pub(super) direction: Direction,
    pub(super) ratio: f32,
    pub(super) default_ratio: f32,
    pub(super) min_ratio: f32,
    pub(super) max_ratio: f32,
    pub(super) usable_extent: Pixels,
    pub(super) request: RatioRequest,
}

impl SplitResizeBinding {
    pub(super) fn request_ratio(&self, ratio: f32, window: &mut Window, cx: &mut App) {
        if !ratio.is_finite() {
            return;
        }
        let clamped = ratio.clamp(self.min_ratio, self.max_ratio);
        if (clamped - self.ratio).abs() > f32::EPSILON {
            (self.request)(clamped, window, cx);
        }
    }

    pub(super) fn reset(&self, window: &mut Window, cx: &mut App) {
        self.request_ratio(self.default_ratio, window, cx);
    }

    fn ratio_for_delta(&self, ratio_at_press: f32, delta: Point<Pixels>) -> Option<f32> {
        let usable = f32::from(self.usable_extent);
        if usable <= 0.0 || !usable.is_finite() {
            return None;
        }
        let logical = logical_axis_delta(delta, self.axis, self.direction);
        let next =
            (ratio_at_press + f32::from(logical) / usable).clamp(self.min_ratio, self.max_ratio);
        Some(next)
    }
}

pub(super) struct PointerPress {
    mouse_capture: Option<(HitboxId, DragCapture)>,
    _escape: Subscription,
    origin: Point<Pixels>,
    ratio_at_press: f32,
    last_request: f32,
    dragged: bool,
}

impl PointerPress {
    fn new(
        origin: Point<Pixels>,
        ratio_at_press: f32,
        mouse_capture: Option<(HitboxId, DragCapture)>,
        escape: Subscription,
    ) -> Self {
        Self {
            mouse_capture,
            _escape: escape,
            origin,
            ratio_at_press,
            last_request: ratio_at_press,
            dragged: false,
        }
    }
}

pub(super) struct SplitHandleState {
    pub(super) focus: FocusHandle,
    pub(super) press: Option<PointerPress>,
    pub(super) hovered: bool,
    pub(super) axis: SplitAxis,
    pub(super) direction: Direction,
    pub(super) resizable: bool,
    pub(super) tracker: Option<InteractionTracker>,
    _blur: Subscription,
    _activation: Subscription,
}

impl SplitHandleState {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let blur = cx.on_blur(&focus, window, |state, window, cx| {
            state.end(window);
            state.publish(window, cx);
        });
        let activation = cx.observe_window_activation(window, |state, window, cx| {
            if !window.is_window_active() {
                state.end(window);
                state.hovered = false;
                state.publish(window, cx);
            }
        });
        let handle = window.window_handle();
        cx.on_release(move |state: &mut Self, cx| {
            if let Some((hitbox, _)) = state.press.take().and_then(|press| press.mouse_capture) {
                cx.defer(move |cx| {
                    let _ = handle.update(cx, |_, window, _| release_pointer(hitbox, window));
                });
            }
        })
        .detach();
        Self {
            focus,
            press: None,
            hovered: false,
            axis: SplitAxis::Horizontal,
            direction: Direction::Ltr,
            resizable: true,
            tracker: None,
            _blur: blur,
            _activation: activation,
        }
    }

    pub(super) fn snapshot(&self, window: &Window) -> InteractionState {
        let mut state = InteractionState::default();
        state.hovered = self.hovered;
        state.pressed = self.press.is_some();
        state.dragged = self.press.as_ref().is_some_and(|press| press.dragged);
        state.focus_visible =
            self.resizable && self.focus.is_focused(window) && window.last_input_was_keyboard();
        state
    }

    pub(super) fn record(&self, window: &Window, cx: &mut App) {
        if let Some(tracker) = &self.tracker {
            tracker.record(self.snapshot(window), cx);
        }
    }

    pub(super) fn publish(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.record(window, cx);
        cx.notify();
        window.refresh();
    }

    pub(super) fn end(&mut self, window: &mut Window) {
        if let Some((hitbox, _)) = self.press.take().and_then(|press| press.mouse_capture) {
            release_pointer(hitbox, window);
        }
    }

    fn mouse_pressed(&self) -> bool {
        self.press
            .as_ref()
            .is_some_and(|press| press.mouse_capture.is_some())
    }

    fn move_pointer(
        &mut self,
        position: Point<Pixels>,
        binding: &SplitResizeBinding,
    ) -> Option<f32> {
        let press = self.press.as_mut()?;
        let delta = position - press.origin;
        if !press.dragged {
            press.dragged = starts_axis_drag(delta, binding.axis);
        }
        if !press.dragged {
            return None;
        }
        let next = binding.ratio_for_delta(press.ratio_at_press, delta)?;
        if (next - press.last_request).abs() > f32::EPSILON {
            press.last_request = next;
            Some(next)
        } else {
            None
        }
    }
}

pub(super) fn logical_axis_delta(
    delta: Point<Pixels>,
    axis: SplitAxis,
    direction: Direction,
) -> Pixels {
    match axis {
        SplitAxis::Horizontal => {
            if direction == Direction::Rtl {
                -delta.x
            } else {
                delta.x
            }
        }
        SplitAxis::Vertical => delta.y,
    }
}

fn starts_axis_drag(delta: Point<Pixels>, axis: SplitAxis) -> bool {
    match axis {
        SplitAxis::Horizontal => delta.x.abs() >= DRAG_SLOP && delta.x.abs() >= delta.y.abs(),
        SplitAxis::Vertical => delta.y.abs() >= DRAG_SLOP && delta.y.abs() >= delta.x.abs(),
    }
}

fn release_pointer(id: HitboxId, window: &mut Window) {
    if window.captured_hitbox() == Some(id) {
        window.release_pointer();
    }
}

fn watch_escape(
    owner: WeakEntity<SplitHandleState>,
    binding: Rc<SplitResizeBinding>,
    window: &Window,
    cx: &mut App,
) -> Subscription {
    let window_id = window.window_handle().window_id();
    cx.intercept_keystrokes(move |event, window, cx| {
        if event.keystroke.key == "escape"
            && !event.keystroke.modifiers.modified()
            && window.window_handle().window_id() == window_id
        {
            let restored = owner
                .update(cx, |state, cx| {
                    if let Some(press) = state.press.as_ref() {
                        let restore_ratio = press.dragged.then_some(press.ratio_at_press);
                        state.end(window);
                        state.publish(window, cx);
                        Some(restore_ratio)
                    } else {
                        None
                    }
                })
                .ok()
                .flatten();
            if let Some(restore_ratio) = restored {
                if let Some(ratio) = restore_ratio {
                    (binding.request)(
                        ratio.clamp(binding.min_ratio, binding.max_ratio),
                        window,
                        cx,
                    );
                }
                cx.stop_propagation();
            }
        }
    })
}

pub(super) fn pointer_listeners(
    state: Entity<SplitHandleState>,
    hitbox: Hitbox,
    binding: Rc<SplitResizeBinding>,
    window: &mut Window,
) {
    window.on_mouse_event({
        let state = state.clone();
        let binding = binding.clone();
        let hitbox = hitbox.clone();
        move |event: &MouseDownEvent, phase, window, cx| {
            if !phase.bubble()
                || event.button != MouseButton::Left
                || !hitbox.is_hovered(window)
                || window.captured_hitbox().is_some()
                || state.read(cx).press.is_some()
            {
                return;
            }
            if event.click_count >= 2 {
                state.update(cx, |state, cx| {
                    state.focus.focus(window, cx);
                    state.hovered = true;
                    state.publish(window, cx);
                });
                binding.reset(window, cx);
                cx.stop_propagation();
                return;
            }
            state.update(cx, |state, cx| {
                state.focus.focus(window, cx);
                let owner = cx.weak_entity();
                window.capture_pointer(hitbox.id);
                let escape = watch_escape(owner.clone(), binding.clone(), window, cx);
                let watch = DragCapture::watch_pointer(window, cx, move |window, cx| {
                    let _ = owner.update(cx, |state, cx| {
                        state.end(window);
                        state.hovered = false;
                        state.publish(window, cx);
                    });
                });
                state.press = Some(PointerPress::new(
                    event.position,
                    binding.ratio,
                    Some((hitbox.id, watch)),
                    escape,
                ));
                state.hovered = true;
                state.publish(window, cx);
            });
            cx.stop_propagation();
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        let binding = binding.clone();
        let hitbox = hitbox.clone();
        move |event: &MouseMoveEvent, phase, window, cx| {
            let current = state.read(cx);
            let press = current.mouse_pressed();
            if phase.capture() != press {
                return;
            }
            let hovered = hitbox.is_hovered_at(event.position, window);
            if !press && hovered == current.hovered {
                return;
            }
            let request = state.update(cx, |state, cx| {
                state.hovered = hovered;
                let request = if press && event.pressed_button == Some(MouseButton::Left) {
                    state.move_pointer(event.position, &binding)
                } else {
                    if press {
                        state.end(window);
                    }
                    None
                };
                state.publish(window, cx);
                request
            });
            if let Some(ratio) = request {
                binding.request_ratio(ratio, window, cx);
            }
            if press && event.pressed_button == Some(MouseButton::Left) {
                cx.stop_propagation();
            }
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        let hitbox = hitbox.clone();
        let binding = binding.clone();
        move |event: &MouseUpEvent, phase, window, cx| {
            if !phase.capture()
                || event.button != MouseButton::Left
                || !state.read(cx).mouse_pressed()
            {
                return;
            }
            let request = state.update(cx, |state, cx| {
                let request = state.move_pointer(event.position, &binding);
                state.hovered = hitbox.is_hovered_at(event.position, window);
                state.end(window);
                state.publish(window, cx);
                request
            });
            if let Some(ratio) = request {
                binding.request_ratio(ratio, window, cx);
            }
            cx.stop_propagation();
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        let binding = binding.clone();
        let hitbox = hitbox.clone();
        move |event: &TouchDragEvent, phase, window, cx| {
            let current = state.read(cx);
            if event.phase == TouchPhase::Started {
                if !phase.bubble()
                    || current.press.is_some()
                    || !hitbox.is_hovered_at(event.start_position, window)
                    || !starts_axis_drag(event.position - event.start_position, binding.axis)
                {
                    return;
                }
                window.prevent_default();
            } else if !phase.capture() || current.press.is_none() || current.mouse_pressed() {
                return;
            }
            let request = state.update(cx, |state, cx| {
                if event.phase == TouchPhase::Started {
                    state.focus.focus(window, cx);
                    let escape = watch_escape(cx.weak_entity(), binding.clone(), window, cx);
                    state.press = Some(PointerPress::new(
                        event.start_position,
                        binding.ratio,
                        None,
                        escape,
                    ));
                }
                let request = if event.phase == TouchPhase::Cancelled {
                    None
                } else {
                    state.move_pointer(event.position, &binding)
                };
                if matches!(event.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    state.end(window);
                }
                state.publish(window, cx);
                request
            });
            if let Some(ratio) = request {
                binding.request_ratio(ratio, window, cx);
            }
            cx.stop_propagation();
        }
    });
    window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
        if phase.bubble() && state.read(cx).hovered {
            state.update(cx, |state, cx| {
                state.hovered = false;
                state.publish(window, cx);
            });
        }
    });
}
