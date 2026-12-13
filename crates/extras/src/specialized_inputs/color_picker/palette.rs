use gpui::{
    AnyElement, App, Bounds, Corners, CursorStyle, Edges, ElementId, Entity, HitboxBehavior, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Role, SharedString, StatefulInteractiveElement,
    Styled, Subscription, WeakEntity, Window, canvas, div, hsla, linear_color_stop,
    linear_gradient, point, prelude::FluentBuilder, px, quad, size, transparent_black,
};
use gpui_base::{ColorPickerState as BaseColorPickerState, TestSupportExt};
use gpui_material_foundation::{
    DragCapture, FocusRingPlacement, apply_corner_shape,
    control_feedback::{focus_ring_overlay, keyed_focus},
};
use gpui_material_theme::{Argb, CornerRole, Direction};

use super::state::{
    ArgbChangeCallback, ColorChangeCallback, hsla_to_argb, hsla_to_hsva, hsva_to_hsla,
};

const COLOR_AREA_HEIGHT: f32 = 132.0;
const KEYBOARD_STEP_STANDARD: f32 = 0.05;
const KEYBOARD_STEP_FINE: f32 = 0.01;

/// A named preset swatch displayed in [`super::ColorPicker`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPickerPreset {
    /// Accessible name for this swatch.
    pub label: SharedString,
    /// Packed sRGB swatch color.
    pub color: Argb,
}

impl ColorPickerPreset {
    /// Creates a named preset swatch.
    pub fn new(label: impl Into<SharedString>, color: Argb) -> Self {
        Self {
            label: label.into(),
            color,
        }
    }

    /// Returns a curated Material 3 palette of seed-friendly color presets.
    pub fn default_presets() -> Vec<Self> {
        vec![
            Self::new("Baseline purple", Argb::from_rgb(0x67, 0x50, 0xA4)),
            Self::new("Indigo", Argb::from_rgb(0x3F, 0x51, 0xB5)),
            Self::new("Ocean blue", Argb::from_rgb(0x00, 0x61, 0xA4)),
            Self::new("Teal", Argb::from_rgb(0x00, 0x6A, 0x6A)),
            Self::new("Forest green", Argb::from_rgb(0x38, 0x6A, 0x20)),
            Self::new("Lime", Argb::from_rgb(0x61, 0x62, 0x00)),
            Self::new("Amber", Argb::from_rgb(0x82, 0x55, 0x00)),
            Self::new("Tangerine", Argb::from_rgb(0x9C, 0x41, 0x16)),
            Self::new("Crimson", Argb::from_rgb(0xB3, 0x26, 0x1E)),
            Self::new("Rose", Argb::from_rgb(0x98, 0x40, 0x61)),
            Self::new("Plum", Argb::from_rgb(0x7D, 0x52, 0x60)),
            Self::new("Slate", Argb::from_rgb(0x52, 0x60, 0x70)),
        ]
    }
}

pub(super) fn contrasting_ink(argb: Argb) -> Hsla {
    let [_, r, g, b] = argb.channels();
    let linear = |c: u8| {
        let s = f32::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
    if luminance > 0.42 {
        gpui::black()
    } else {
        gpui::white()
    }
}

pub(super) fn point_to_sv(position: Point<Pixels>, bounds: Bounds<Pixels>) -> (f32, f32) {
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let s = if width > f32::EPSILON {
        ((f32::from(position.x) - f32::from(bounds.origin.x)) / width).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let v = if height > f32::EPSILON {
        (1.0 - (f32::from(position.y) - f32::from(bounds.origin.y)) / height).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (s, v)
}

pub(super) fn step_sv_by_key(s: f32, v: f32, key: &str, fine: bool) -> Option<(f32, f32)> {
    let step = if fine {
        KEYBOARD_STEP_FINE
    } else {
        KEYBOARD_STEP_STANDARD
    };
    let (next_s, next_v) = match key {
        "left" => ((s - step).clamp(0.0, 1.0), v),
        "right" => ((s + step).clamp(0.0, 1.0), v),
        "up" => (s, (v + step).clamp(0.0, 1.0)),
        "down" => (s, (v - step).clamp(0.0, 1.0)),
        _ => return None,
    };
    Some((next_s, next_v))
}

#[derive(Default)]
struct ColorAreaDragState {
    dragging: bool,
    start_color: Option<Hsla>,
    /// Preserves the horizontal saturation position while dragging along the pure-black bottom edge.
    pinned_saturation: Option<f32>,
    _capture: Option<DragCapture>,
    _escape: Option<Subscription>,
}

impl ColorAreaDragState {
    fn end_drag(&mut self, window: &mut Window) -> Option<Option<Hsla>> {
        if !self.dragging {
            return None;
        }
        self.dragging = false;
        self._capture = None;
        self._escape = None;
        window.release_pointer();
        Some(self.start_color.take())
    }
}

fn watch_area_escape(
    owner: WeakEntity<ColorAreaDragState>,
    base: Entity<BaseColorPickerState>,
    on_change: Option<ColorChangeCallback>,
    on_argb_change: Option<ArgbChangeCallback>,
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
                .update(cx, |state, _| state.end_drag(window))
                .ok()
                .flatten();
            if let Some(previous) = restored {
                base.update(cx, |state, cx| match previous {
                    Some(color) => state.update_color(color, window, cx),
                    None => state.clear_value(window, cx),
                });
                if let Some(cb) = &on_change {
                    cb(previous, window, cx);
                }
                if let Some(cb) = &on_argb_change {
                    cb(previous.map(hsla_to_argb), window, cx);
                }
                window.refresh();
                cx.stop_propagation();
            }
        }
    })
}

pub(super) struct ColorAreaConfig<'a> {
    pub id: &'a ElementId,
    pub label: &'a SharedString,
    pub base: &'a Entity<BaseColorPickerState>,
    pub displayed: Option<Hsla>,
    pub slider_hue: f32,
    pub slider_alpha: f32,
    pub direction: Direction,
    pub outline_variant: Hsla,
    pub focus_ring_color: Hsla,
    pub disabled: bool,
    pub on_change: Option<ColorChangeCallback>,
    pub on_argb_change: Option<ArgbChangeCallback>,
}

fn apply_hsva(
    (h, s, v, a): (f32, f32, f32, f32),
    base: &Entity<BaseColorPickerState>,
    on_change: &Option<ColorChangeCallback>,
    on_argb_change: &Option<ArgbChangeCallback>,
    window: &mut Window,
    cx: &mut App,
) {
    let next = hsva_to_hsla(h, s, v, a);
    base.update(cx, |state, cx| state.update_color(next, window, cx));
    if let Some(cb) = on_change {
        cb(Some(next), window, cx);
    }
    if let Some(cb) = on_argb_change {
        cb(Some(hsla_to_argb(next)), window, cx);
    }
}

pub(super) fn render_color_area(
    cfg: ColorAreaConfig<'_>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let drag_state: Entity<ColorAreaDragState> =
        window.use_keyed_state((cfg.id.clone(), "color-area-drag"), cx, |_, _| {
            ColorAreaDragState::default()
        });
    let focus = keyed_focus((cfg.id.clone(), "color-area-focus"), None, window, cx);
    let focus_visible =
        !cfg.disabled && focus.is_focused(window) && window.last_input_was_keyboard();

    let (hue, saturation, brightness, alpha) = match cfg.displayed {
        Some(current) => {
            let (h, s, v, a) = hsla_to_hsva(current);
            let effective_h = if s <= f32::EPSILON || v <= f32::EPSILON {
                cfg.slider_hue.rem_euclid(1.0)
            } else {
                h
            };
            let effective_s = if v <= f32::EPSILON {
                drag_state.read(cx).pinned_saturation.unwrap_or(s)
            } else {
                s
            };
            (effective_h, effective_s, v, a)
        }
        None => (
            cfg.slider_hue.rem_euclid(1.0),
            0.0,
            1.0,
            cfg.slider_alpha.clamp(0.0, 1.0),
        ),
    };

    let pure_hue = hsla(hue, 1.0, 0.5, 1.0);
    let cursor_fill = hsva_to_hsla(hue, saturation, brightness, 1.0);
    let area_shape = CornerRole::Medium.shape();
    let area_label: SharedString = if cfg.label.trim().is_empty() {
        "Color area".into()
    } else {
        format!("{} color area", cfg.label).into()
    };
    let value_text: SharedString = format!(
        "Saturation {}%, Brightness {}%",
        (saturation * 100.0).round() as u32,
        (brightness * 100.0).round() as u32
    )
    .into();

    let disabled = cfg.disabled;
    let base_down = cfg.base.clone();
    let base_move = cfg.base.clone();
    let base_up = cfg.base.clone();
    let on_change_down = cfg.on_change.clone();
    let on_argb_down = cfg.on_argb_change.clone();
    let on_change_move = cfg.on_change.clone();
    let on_argb_move = cfg.on_argb_change.clone();
    let on_change_up = cfg.on_change.clone();
    let on_argb_up = cfg.on_argb_change.clone();
    let drag_down = drag_state.clone();
    let drag_move = drag_state.clone();
    let drag_up = drag_state.clone();
    let click_focus = focus.clone();
    let current_displayed = cfg.displayed;

    let interactive_canvas = canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            // Paint crisp high-contrast circular cursor ring at (S, 1 - V).
            let cx_pos = bounds.origin.x + bounds.size.width * saturation;
            let cy_pos = bounds.origin.y + bounds.size.height * (1.0 - brightness);
            let outer_diameter = px(18.);
            let inner_diameter = px(15.);

            window.paint_quad(quad(
                Bounds {
                    origin: point(cx_pos - outer_diameter / 2., cy_pos - outer_diameter / 2.),
                    size: size(outer_diameter, outer_diameter),
                },
                Corners::all(outer_diameter / 2.),
                transparent_black(),
                Edges::all(px(1.5)),
                gpui::black().opacity(0.65),
                gpui::BorderStyle::Solid,
            ));
            window.paint_quad(quad(
                Bounds {
                    origin: point(cx_pos - inner_diameter / 2., cy_pos - inner_diameter / 2.),
                    size: size(inner_diameter, inner_diameter),
                },
                Corners::all(inner_diameter / 2.),
                cursor_fill,
                Edges::all(px(2.)),
                gpui::white(),
                gpui::BorderStyle::Solid,
            ));

            if disabled {
                return;
            }

            let drag_down = drag_down.clone();
            let base_down = base_down.clone();
            let on_change_down = on_change_down.clone();
            let on_argb_down = on_argb_down.clone();
            let click_focus = click_focus.clone();
            let down_hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !down_hitbox.is_hovered(window)
                    || window.captured_hitbox().is_some()
                {
                    return;
                }
                click_focus.focus(window, cx);
                window.capture_pointer(down_hitbox.id);
                let weak = drag_down.downgrade();
                let escape = watch_area_escape(
                    weak.clone(),
                    base_down.clone(),
                    on_change_down.clone(),
                    on_argb_down.clone(),
                    window,
                    cx,
                );
                let capture = DragCapture::watch_pointer(window, cx, move |window, cx| {
                    let _ = weak.update(cx, |state, _| {
                        state.end_drag(window);
                    });
                });
                let (s, v) = point_to_sv(event.position, bounds);
                drag_down.update(cx, |state, _| {
                    state.dragging = true;
                    state.start_color = current_displayed;
                    state.pinned_saturation = Some(s);
                    state._capture = Some(capture);
                    state._escape = Some(escape);
                });
                apply_hsva(
                    (hue, s, v, alpha),
                    &base_down,
                    &on_change_down,
                    &on_argb_down,
                    window,
                    cx,
                );
                cx.stop_propagation();
            });

            let drag_move = drag_move.clone();
            let base_move = base_move.clone();
            let on_change_move = on_change_move.clone();
            let on_argb_move = on_argb_move.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.capture() || !drag_move.read(cx).dragging {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    drag_move.update(cx, |state, _| {
                        state.end_drag(window);
                    });
                    return;
                }
                let (s, v) = point_to_sv(event.position, bounds);
                drag_move.update(cx, |state, _| {
                    state.pinned_saturation = Some(s);
                });
                apply_hsva(
                    (hue, s, v, alpha),
                    &base_move,
                    &on_change_move,
                    &on_argb_move,
                    window,
                    cx,
                );
                cx.stop_propagation();
            });

            let drag_up = drag_up.clone();
            let base_up = base_up.clone();
            let on_change_up = on_change_up.clone();
            let on_argb_up = on_argb_up.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if !phase.capture()
                    || event.button != MouseButton::Left
                    || !drag_up.read(cx).dragging
                {
                    return;
                }
                let (s, v) = point_to_sv(event.position, bounds);
                drag_up.update(cx, |state, _| {
                    state.pinned_saturation = Some(s);
                    state.end_drag(window);
                });
                apply_hsva(
                    (hue, s, v, alpha),
                    &base_up,
                    &on_change_up,
                    &on_argb_up,
                    window,
                    cx,
                );
                cx.stop_propagation();
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full();

    let key_base = cfg.base.clone();
    let key_on_change = cfg.on_change;
    let key_on_argb = cfg.on_argb_change;
    let key_drag = drag_state;

    let gradient_box = apply_corner_shape(
        div()
            .relative()
            .w_full()
            .h(px(COLOR_AREA_HEIGHT))
            .overflow_hidden()
            .border_1()
            .border_color(cfg.outline_variant),
        area_shape,
        cfg.direction,
    )
    // Layer 1: horizontal saturation gradient (white -> pure hue).
    .child(div().absolute().inset_0().bg(linear_gradient(
        90.,
        linear_color_stop(gpui::white(), 0.),
        linear_color_stop(pure_hue, 1.),
    )))
    // Layer 2: vertical brightness gradient (transparent -> black).
    .child(div().absolute().inset_0().bg(linear_gradient(
        180.,
        linear_color_stop(hsla(0., 0., 0., 0.), 0.),
        linear_color_stop(hsla(0., 0., 0., 1.), 1.),
    )))
    .child(interactive_canvas);

    div()
        .id((cfg.id.clone(), "color-area"))
        .test_support()
        .role(Role::Slider)
        .aria_label(area_label)
        .aria_value(value_text)
        .when(cfg.disabled, |el| {
            el.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
        })
        .relative()
        .w_full()
        .when(!cfg.disabled, |el| {
            el.cursor(CursorStyle::Crosshair)
                .track_focus(&focus)
                .tab_stop(true)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let mods = event.keystroke.modifiers;
                    if mods.control || mods.alt || mods.platform || mods.function {
                        return;
                    }
                    let Some((next_s, next_v)) = step_sv_by_key(
                        saturation,
                        brightness,
                        event.keystroke.key.as_str(),
                        mods.shift,
                    ) else {
                        return;
                    };
                    key_drag.update(cx, |state, _| {
                        state.pinned_saturation = Some(next_s);
                    });
                    apply_hsva(
                        (hue, next_s, next_v, alpha),
                        &key_base,
                        &key_on_change,
                        &key_on_argb,
                        window,
                        cx,
                    );
                    cx.stop_propagation();
                    window.prevent_default();
                })
        })
        .child(gradient_box)
        .child(focus_ring_overlay(
            focus_visible,
            area_shape,
            cfg.direction,
            cfg.focus_ring_color,
            FocusRingPlacement::Outer,
        ))
        .into_any_element()
}
