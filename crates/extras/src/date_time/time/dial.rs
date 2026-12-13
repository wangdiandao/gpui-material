use std::f32::consts::TAU;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, Entity, HitboxBehavior, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    PathBuilder, Pixels, Point, Role, StatefulInteractiveElement as _, Styled as _, Window, canvas,
    div, point, prelude::FluentBuilder as _, px,
};
use gpui_base::{Button as BaseButton, TestSupportExt as _};
use gpui_material_components::Text;
use gpui_material_foundation::{
    DragCapture, FocusRingPlacement, ThemeScope, color, control_feedback::focus_ring_overlay,
    current_material_strings, current_material_theme,
};
use gpui_material_theme::{ColorRole, CornerShape, TypeRole};

use super::{
    state::TimePickerState,
    types::{Presentation, TimeFormat, TimePickerSegment, display_hour, format_time},
};

fn polar(step: u32, divisions: u32, radius: Pixels) -> Point<Pixels> {
    let angle = step as f32 * TAU / divisions as f32;
    point(radius * angle.sin(), -radius * angle.cos())
}

pub(super) fn dial_position(
    value: u32,
    segment: TimePickerSegment,
    format: TimeFormat,
    diameter: Pixels,
) -> Point<Pixels> {
    if segment == TimePickerSegment::Minute {
        return polar(value, 60, diameter * 0.365);
    }
    let inner = format == TimeFormat::TwentyFourHour && (value == 0 || value > 12);
    polar(value % 12, 12, diameter * if inner { 0.205 } else { 0.365 })
}

pub(super) fn dial_value(
    offset: Point<Pixels>,
    segment: TimePickerSegment,
    format: TimeFormat,
    diameter: Pixels,
) -> u32 {
    let (x, y) = (f32::from(offset.x), f32::from(offset.y));
    let turn = x.atan2(-y).rem_euclid(TAU) / TAU;
    if segment == TimePickerSegment::Minute {
        return ((turn * 60.).round() as u32) % 60;
    }
    let hour = ((turn * 12.).round() as u32) % 12;
    let inner = format == TimeFormat::TwentyFourHour && x.hypot(y) < f32::from(diameter * 0.285);
    match (inner, hour) {
        (true, 0) => 0,
        (true, _) => hour + 12,
        (_, 0) => 12,
        _ => hour,
    }
}

const MINUTE_MARKS: &[u32] = &[0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55];
const TWELVE_HOUR_MARKS: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
const TWENTY_FOUR_HOUR_MARKS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];
const MARK_IDS: [&str; 60] = [
    "mark-0", "mark-1", "mark-2", "mark-3", "mark-4", "mark-5", "mark-6", "mark-7", "mark-8",
    "mark-9", "mark-10", "mark-11", "mark-12", "mark-13", "mark-14", "mark-15", "mark-16",
    "mark-17", "mark-18", "mark-19", "mark-20", "mark-21", "mark-22", "mark-23", "mark-24",
    "mark-25", "mark-26", "mark-27", "mark-28", "mark-29", "mark-30", "mark-31", "mark-32",
    "mark-33", "mark-34", "mark-35", "mark-36", "mark-37", "mark-38", "mark-39", "mark-40",
    "mark-41", "mark-42", "mark-43", "mark-44", "mark-45", "mark-46", "mark-47", "mark-48",
    "mark-49", "mark-50", "mark-51", "mark-52", "mark-53", "mark-54", "mark-55", "mark-56",
    "mark-57", "mark-58", "mark-59",
];

pub(super) fn dial(
    id: &ElementId,
    state: &Entity<TimePickerState>,
    appearance: Presentation,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let model = state.read(cx);
    let (format, locale) = (model.format, &model.locale);
    let strings = current_material_strings(window, cx);
    let segment = model.segment;
    let focus = model.dial.clone();
    let selected = if segment == TimePickerSegment::Hour {
        display_hour(model.draft, format)
    } else {
        model.minute()
    };
    let label = if segment == TimePickerSegment::Hour {
        locale.resolved_hour(&strings)
    } else {
        locale.resolved_minute(&strings)
    };
    let theme = current_material_theme(window, cx);
    let direction = theme.layout.direction;
    let tone = |role| color(theme.colors.color(role));
    let diameter = (window.viewport_size().width - px(110.)).clamp(px(120.), px(256.));
    let center = diameter / 2.;
    let handle = diameter * (48. / 256.);
    let selected_position = dial_position(selected, segment, format, diameter);
    let accent = appearance
        .style
        .selector
        .unwrap_or_else(|| tone(ColorRole::Primary));
    let content = appearance
        .style
        .clock_dial_content
        .unwrap_or_else(|| tone(ColorRole::OnSurface));
    let selected_content = appearance
        .style
        .clock_dial_selected_content
        .unwrap_or_else(|| tone(ColorRole::OnPrimary));
    let down_state = state.clone();
    let move_state = state.clone();
    let up_state = state.clone();
    let click_focus = focus.clone();
    let track = canvas(
        move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            let start = bounds.center();
            let mut line = PathBuilder::stroke(px(2.));
            line.move_to(start);
            line.line_to(start + selected_position);
            if let Ok(path) = line.build() {
                window.paint_path(path, accent);
            }
            let down_state = down_state.clone();
            let click_focus = click_focus.clone();
            let down_hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !down_hitbox.is_hovered(window)
                {
                    return;
                }
                let offset = event.position - bounds.center();
                let distance = f32::from(offset.x).hypot(f32::from(offset.y));
                if distance <= f32::from(diameter / 2.) {
                    click_focus.focus(window, cx);
                    window.capture_pointer(down_hitbox.id);
                    let weak = down_state.downgrade();
                    let capture = DragCapture::watch_pointer(window, cx, move |_, cx| {
                        let _ = weak.update(cx, |state, cx| {
                            state.cancel_dial_drag(cx);
                        });
                    });
                    down_state.update(cx, |state, cx| {
                        state.dial_dragging = true;
                        state.dial_drag_capture = Some(capture);
                        let value = dial_value(offset, state.segment, state.format, diameter);
                        state.select(value, false, window, cx);
                    });
                    cx.stop_propagation();
                }
            });
            let move_state = move_state.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.capture() || !move_state.read(cx).dial_dragging {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    window.release_pointer();
                    move_state.update(cx, |state, cx| state.cancel_dial_drag(cx));
                    return;
                }
                let offset = event.position - bounds.center();
                move_state.update(cx, |state, cx| {
                    let value = dial_value(offset, state.segment, state.format, diameter);
                    state.select(value, false, window, cx);
                });
            });
            let up_state = up_state.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if !phase.capture()
                    || event.button != MouseButton::Left
                    || !up_state.read(cx).dial_dragging
                {
                    return;
                }
                window.release_pointer();
                let offset = event.position - bounds.center();
                up_state.update(cx, |state, cx| {
                    state.dial_dragging = false;
                    state.dial_drag_capture = None;
                    let value = dial_value(offset, state.segment, state.format, diameter);
                    state.select(value, true, window, cx);
                });
            });
        },
    )
    .absolute()
    .size_full();
    let key_state = state.clone();
    let keyboard_focus = focus.is_focused(window) && window.last_input_was_keyboard();
    let marks: &[u32] = match (segment, format) {
        (TimePickerSegment::Minute, _) => MINUTE_MARKS,
        (_, TimeFormat::TwelveHour) => TWELVE_HOUR_MARKS,
        (_, TimeFormat::TwentyFourHour) => TWENTY_FOUR_HOUR_MARKS,
    };
    div()
        .id((id.clone(), "dial"))
        .test_support()
        .role(Role::ListBox)
        .aria_label(format!(
            "{label}, {}",
            format_time(model.draft, format, locale, &strings)
        ))
        .track_focus(&focus)
        .tab_stop(true)
        .size(diameter)
        .flex_none()
        .relative()
        .rounded_full()
        .bg(appearance.style.clock_dial.unwrap_or_else(|| {
            tone(if appearance.vibrant {
                ColorRole::SurfaceContainerLowest
            } else {
                ColorRole::SurfaceContainerHighest
            })
        }))
        .child(track)
        .child(
            div()
                .absolute()
                .size(px(8.))
                .left(center - px(4.))
                .top(center - px(4.))
                .rounded_full()
                .bg(accent),
        )
        .child(
            div()
                .absolute()
                .size(handle)
                .left(center + selected_position.x - handle / 2.)
                .top(center + selected_position.y - handle / 2.)
                .rounded_full()
                .bg(accent),
        )
        .capture_key_down(move |event, window, cx| {
            if !focus.is_focused(window) || event.keystroke.modifiers.modified() {
                return;
            }
            let divisions = match (segment, format) {
                (TimePickerSegment::Minute, _) => 60,
                (_, TimeFormat::TwelveHour) => 12,
                (_, TimeFormat::TwentyFourHour) => 24,
            };
            let value = match event.keystroke.key.as_str() {
                "left" | "down" => Some((selected + divisions - 1) % divisions),
                "up" | "right" => Some((selected + 1) % divisions),
                "home" => Some(0),
                "end" => Some(divisions - 1),
                "space" if segment == TimePickerSegment::Hour => Some(selected),
                _ => None,
            };
            if let Some(value) = value {
                key_state.update(cx, |state, cx| {
                    state.select(value, event.keystroke.key == "space", window, cx)
                });
                cx.stop_propagation();
            }
        })
        .children(marks.iter().copied().map(|value| {
            let position = dial_position(value, segment, format, diameter);
            let active = value == selected;
            let label = (locale.number)(value);
            let state = state.clone();
            let on_a11y_select = ThemeScope::bind_action(
                move |window, cx| {
                    state.update(cx, |state, cx| {
                        state.dial.focus(window, cx);
                        state.select(value, true, window, cx);
                    });
                },
                window,
                cx,
            );
            BaseButton::new((id.clone(), MARK_IDS[value as usize]))
                .role(Role::ListBoxOption)
                .aria_selected(active)
                .when(active, |b| b.aria_active_descendant())
                .accessibility_label(label.clone())
                .tab_stop(false)
                .absolute()
                .size(handle)
                .left(center + position.x - handle / 2.)
                .top(center + position.y - handle / 2.)
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    on_a11y_select(window, cx);
                })
                .text_color(if active { selected_content } else { content })
                .child(Text::new(label).role(TypeRole::BodyLarge))
        }))
        .child(focus_ring_overlay(
            keyboard_focus,
            CornerShape::Full,
            direction,
            tone(ColorRole::Secondary),
            FocusRingPlacement::Outer,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_position_round_trips_both_hour_rings_and_every_minute() {
        let size = px(256.);
        for (segment, format, values) in [
            (TimePickerSegment::Hour, TimeFormat::TwentyFourHour, 0..24),
            (TimePickerSegment::Hour, TimeFormat::TwelveHour, 1..13),
            (TimePickerSegment::Minute, TimeFormat::TwentyFourHour, 0..60),
        ] {
            for value in values {
                let point = dial_position(value, segment, format, size);
                assert_eq!(dial_value(point, segment, format, size), value);
            }
        }
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn dial_pointer_hold_drag_updates_hour_and_transitions_to_minute_on_release(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::{cell::Cell, rc::Rc};

        use gpui::{
            AppContext as _, Bounds, Context, InputEvent as _, IntoElement, MouseDownEvent,
            MouseMoveEvent, MouseUpEvent, Render, WindowOptions, size,
        };
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        use super::super::types::TimePickerStyle;

        struct Fixture {
            state: Entity<TimePickerState>,
            bounds: Rc<Cell<Bounds<Pixels>>>,
        }

        impl Render for Fixture {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let capture = self.bounds.clone();
                div()
                    .relative()
                    .w(px(256.))
                    .h(px(256.))
                    .child(dial(
                        &"drag-clock".into(),
                        &self.state,
                        Presentation {
                            style: TimePickerStyle::default(),
                            vibrant: false,
                        },
                        window,
                        cx,
                    ))
                    .child(
                        canvas(move |bounds, _, _| capture.set(bounds), |_, _, _, _| {})
                            .absolute()
                            .inset_0(),
                    )
            }
        }

        use gpui_material_foundation::test::TestAppContextExt as _;

        let bounds = Rc::new(Cell::new(Bounds::default()));
        let bounds_for_fixture = bounds.clone();
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            gpui_material_components::init_components(cx);
            cx.set_reduce_motion(true);
        });
        let (handle, fixture) = cx.open_material_window(
            WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(600.), px(600.)),
                ))),
                ..Default::default()
            },
            move |window, cx| {
                let picker = cx.new(|cx| TimePickerState::new(window, cx));
                cx.new(|cx| {
                    cx.observe(&picker, |_, _, cx| cx.notify()).detach();
                    Fixture {
                        state: picker,
                        bounds: bounds_for_fixture,
                    }
                })
            },
        );
        let window: gpui::AnyWindowHandle = handle.into();
        let state = cx.read_entity(&fixture, |f, _| f.state.clone());

        cx.update_window(window, |_, window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        let dial_bounds = bounds.get();
        let center = dial_bounds.center();
        let diameter = dial_bounds.size.width;
        let pos_3 = center
            + dial_position(
                3,
                TimePickerSegment::Hour,
                TimeFormat::TwentyFourHour,
                diameter,
            );
        let pos_6 = center
            + dial_position(
                6,
                TimePickerSegment::Hour,
                TimeFormat::TwentyFourHour,
                diameter,
            );
        let pos_9 = center
            + dial_position(
                9,
                TimePickerSegment::Hour,
                TimeFormat::TwentyFourHour,
                diameter,
            );

        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: pos_3,
                    click_count: 1,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            assert_eq!(state.read(cx).hour(), 3);
            assert_eq!(state.read(cx).segment(), TimePickerSegment::Hour);

            window.dispatch_event(
                MouseMoveEvent {
                    position: pos_6,
                    pressed_button: Some(MouseButton::Left),
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            assert_eq!(state.read(cx).hour(), 6);
            assert_eq!(state.read(cx).segment(), TimePickerSegment::Hour);

            window.dispatch_event(
                MouseMoveEvent {
                    position: pos_9,
                    pressed_button: Some(MouseButton::Left),
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            assert_eq!(state.read(cx).hour(), 9);
            assert_eq!(state.read(cx).segment(), TimePickerSegment::Hour);

            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position: pos_9,
                    click_count: 1,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            assert_eq!(state.read(cx).hour(), 9);
            assert_eq!(state.read(cx).segment(), TimePickerSegment::Minute);
        })
        .unwrap();
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn dial_uses_listbox_role_and_portrait_places_vertical_am_pm_on_trailing_side(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{
            AppContext as _, Bounds, Context, Render, VisualTestContext, WindowBounds,
            WindowOptions, size,
        };
        use gpui_base::test_support::find;
        use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
        use gpui_material_theme::MaterialTheme;

        use super::super::{
            controls::TimePickerPanel,
            types::{TimeFormat, TimePickerLayout},
        };

        struct PortraitHost {
            state: Entity<TimePickerState>,
        }

        impl Render for PortraitHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(320.)).p_4().child(
                    TimePickerPanel::dial("p-clock", &self.state)
                        .layout(TimePickerLayout::Vertical),
                )
            }
        }

        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            gpui_material_components::init_components(cx);
            cx.set_reduce_motion(true);
        });
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(480.), px(720.)),
            ))),
            ..Default::default()
        };
        let (handle, _) = cx.open_material_window(options, |window, cx| {
            let state = cx.new(|cx| {
                let mut state = TimePickerState::new(window, cx);
                state.set_format(TimeFormat::TwelveHour, window, cx);
                state.set_value(jiff::civil::Time::constant(9, 15, 0, 0), window, cx);
                state
            });
            cx.new(|_| PortraitHost { state })
        });
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        visual.simulate_accessibility_activation();
        for _ in 0..2 {
            visual.update(|window, cx| {
                window.activate_window();
                window.refresh();
                window.draw(cx).clear(cx);
            });
            visual.run_until_parked();
        }

        visual.update(|window, _| {
            let dial_id: ElementId = (ElementId::from("p-clock"), "dial").into();
            let dial_node = find(window, &[], &dial_id).expect("dial node");
            assert_eq!(dial_node.role(), Some(Role::ListBox));

            let mark_9: ElementId = (ElementId::from("p-clock"), "mark-9").into();
            let mark_node = find(window, &[], &mark_9).expect("active mark-9 node");
            assert_eq!(mark_node.role(), Some(Role::ListBoxOption));
            assert_eq!(mark_node.selected(), Some(true));
            let tree = window.debug_a11y_tree_json().expect("a11y tree");
            assert!(tree.contains("active_descendant"), "{tree}");

            let period_id: ElementId = (ElementId::from("p-clock"), "period-selector").into();
            let minute_id: ElementId = (ElementId::from("p-clock"), "select-minute").into();
            let period_bounds = find(window, &[], &period_id)
                .expect("period selector")
                .bounds();
            let minute_bounds = find(window, &[], &minute_id)
                .expect("minute tile")
                .bounds();
            assert_eq!(period_bounds.size.width, px(52.));
            assert_eq!(period_bounds.size.height, px(80.));
            assert!(
                period_bounds.left() >= minute_bounds.right(),
                "expected vertical AM/PM ({period_bounds:?}) on trailing side of HH:MM ({minute_bounds:?})"
            );
        });
    }
}
