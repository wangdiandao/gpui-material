use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, BorderStyle, Bounds, Corners, Edges, ElementId,
    Entity, EntityInputHandler, FocusHandle, Focusable, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TextAlign, Window, canvas, div, prelude::FluentBuilder, px,
    quad,
};
use gpui_base::{
    Popup, TestSupportExt,
    input::{DiagnosticColors, InputAccessibility, InputEditorStyle},
};
use gpui_material_components::{Chip, Icon, IconName, TextFieldVariant};
use gpui_material_foundation::{
    FocusRingPlacement, OverlayMotion, ThemeScope, ZLayer, animate, color,
    control_feedback::{activate_feedback, feedback_overlay, feedback_target, ripple_state},
    current_material_strings, current_material_theme_rc, font_for_style, mix_color,
    suppress_ancestor_tooltips,
};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY,
    DISABLED_FILLED_CONTAINER_OPACITY, Direction, MaterialTheme, MotionKind, MotionSpeed,
    SELECTION_HIGHLIGHT_OPACITY, TypeRole, TypographyEmphasis,
};

use super::{
    ActionCallback, Combobox, ComboboxOption, OnChange,
    popup::{PopupContentConfig, build_popup_content, resolve_popup_geometry},
    state::ComboboxState,
};

fn editor_ink(mut color: Hsla) -> Hsla {
    if color.a == 0. {
        color.a = f32::EPSILON;
    }
    color
}

fn build_editor_style(
    theme: &MaterialTheme,
    foreground: Hsla,
    placeholder_color: Hsla,
    error: bool,
) -> InputEditorStyle {
    let tone = |role| color(theme.colors.color(role));
    InputEditorStyle {
        foreground: editor_ink(foreground),
        background: editor_ink(tone(ColorRole::SurfaceContainer)),
        border: editor_ink(tone(ColorRole::OutlineVariant)),
        muted_foreground: editor_ink(placeholder_color),
        caret: editor_ink(tone(if error {
            ColorRole::Error
        } else {
            ColorRole::Primary
        })),
        selection: editor_ink(tone(ColorRole::Primary).opacity(SELECTION_HIGHLIGHT_OPACITY)),
        diagnostics: DiagnosticColors {
            error: editor_ink(tone(ColorRole::Error)),
            warning: editor_ink(tone(ColorRole::Warning)),
            info: editor_ink(tone(ColorRole::Info)),
            hint: editor_ink(tone(ColorRole::OnSurfaceVariant)),
        },
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
fn build_icon_action(
    trigger_id: ElementId,
    label: SharedString,
    focus: Option<&FocusHandle>,
    expanded: Option<bool>,
    ink: Hsla,
    ring: Hsla,
    direction: Direction,
    icon: AnyElement,
    on_press: ActionCallback,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let feedback = ripple_state(&trigger_id, true, window, cx);
    let interaction = focus.map_or_else(
        || {
            feedback
                .borrow()
                .interaction(true, &cx.focus_handle(), window)
        },
        |f| feedback.borrow().interaction(true, f, window),
    );
    let click_feedback = feedback.clone();
    let click_action = on_press.clone();
    let a11y_action = on_press.clone();
    let mut button = gpui_base::Button::new(trigger_id)
        .when_some(focus, |btn, handle| btn.track_focus(handle))
        .accessibility_label(label)
        .when_some(expanded, |btn, open| btn.aria_expanded(open))
        .relative()
        .min_w(px(36.))
        .min_h(px(36.))
        .rounded_full()
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            activate_feedback(event, &click_feedback, window, cx);
            click_action(window, cx);
        })
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            a11y_action(window, cx);
        });
    if let Some(open) = expanded {
        let expand_action = on_press;
        button = button.on_a11y_action(
            if open {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            },
            move |_, window, cx| {
                expand_action(window, cx);
            },
        );
    }
    let button = button
        .child(
            feedback_overlay(
                feedback.clone(),
                CornerShape::Full,
                direction,
                interaction,
                ink,
                ring,
            )
            .focus_ring_placement(FocusRingPlacement::Inset),
        )
        .child(icon);
    feedback_target(button, feedback, true, focus.cloned()).into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn handle_keys(
    event: &KeyDownEvent,
    state: &Entity<ComboboxState>,
    allow_custom_tags: bool,
    max_selected: Option<usize>,
    disabled: bool,
    on_change: &Option<OnChange>,
    parent: gpui::EntityId,
    window: &mut Window,
    cx: &mut App,
) {
    if disabled {
        return;
    }
    let key = event.keystroke.key.as_str();
    let modifiers = event.keystroke.modifiers;
    if key == "tab"
        && !modifiers.control
        && !modifiers.alt
        && !modifiers.platform
        && !modifiers.function
    {
        if state.read(cx).is_open() {
            state.update(cx, |state, cx| state.set_open(false, cx));
            cx.notify(parent);
        }
        return;
    }
    if modifiers.modified() {
        return;
    }
    let input = state.read(cx).input.clone();
    let (query, composing) = input.update(cx, |input, cx| {
        (input.value(), input.marked_text_range(window, cx).is_some())
    });
    if composing {
        return;
    }
    match key {
        "backspace" => {
            if query.is_empty() && !state.read(cx).selected().is_empty() {
                let removed = state.update(cx, |state, cx| state.remove_last(cx));
                if removed.is_some() {
                    if let Some(callback) = on_change {
                        let snapshot = state.read(cx).selected().to_vec();
                        callback(&snapshot, window, cx);
                    }
                    cx.notify(parent);
                    cx.stop_propagation();
                }
            }
        }
        "up" | "down" => {
            state.update(cx, |state, cx| {
                if !state.is_open() {
                    state.set_open(true, cx);
                }
                state.navigate(key == "up", cx);
            });
            cx.notify(parent);
            cx.stop_propagation();
        }
        "escape" => {
            if state.read(cx).is_open() {
                state.update(cx, |state, cx| state.set_open(false, cx));
                cx.notify(parent);
                cx.stop_propagation();
            }
        }
        "enter" => {
            let open = state.read(cx).is_open();
            if !open && query.trim().is_empty() {
                state.update(cx, |state, cx| state.set_open(true, cx));
                cx.notify(parent);
                cx.stop_propagation();
                return;
            }
            let mut changed = false;
            let trimmed = query.trim();
            let active_option = state.read(cx).active_option();
            let exact_match = state.read(cx).exact_match(trimmed);
            let first_enabled = state.read(cx).first_enabled_option();
            if let Some(choice) = active_option {
                changed = state.update(cx, |state, cx| {
                    let c = state.toggle_value(choice.value, max_selected, cx);
                    if c {
                        state.set_query("", window, cx);
                    }
                    c
                });
            } else if let Some(choice) = exact_match {
                changed = state.update(cx, |state, cx| {
                    let c = state.toggle_value(choice.value, max_selected, cx);
                    if c {
                        state.set_query("", window, cx);
                    }
                    c
                });
            } else if let Some(choice) = first_enabled {
                changed = state.update(cx, |state, cx| {
                    let c = state.toggle_value(choice.value, max_selected, cx);
                    if c {
                        state.set_query("", window, cx);
                    }
                    c
                });
            } else if allow_custom_tags && !trimmed.is_empty() {
                changed = state.update(cx, |state, cx| {
                    let c = state.add_tag(trimmed.to_owned(), max_selected, cx);
                    if c {
                        state.set_query("", window, cx);
                    }
                    c
                });
            }
            if changed && let Some(callback) = on_change {
                let snapshot = state.read(cx).selected().to_vec();
                callback(&snapshot, window, cx);
            }
            cx.notify(parent);
            cx.stop_propagation();
        }
        _ => {}
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let tone = |role| color(theme.colors.color(role));

        let component_disabled = window
            .use_keyed_state((self.id.clone(), "combobox-disabled"), cx, |_, _| {
                Rc::new(Cell::new(false))
            })
            .read(cx)
            .clone();
        let input_entity = self.state.read(cx).input.clone();
        let state_disabled = input_entity.read(cx).presentation().is_disabled();
        if self.disabled {
            if !state_disabled {
                component_disabled.set(true);
                input_entity.update(cx, |input, cx| input.set_disabled(true, cx));
            }
        } else if component_disabled.replace(false) {
            input_entity.update(cx, |input, cx| input.set_disabled(false, cx));
        }
        let disabled = self.disabled || input_entity.read(cx).presentation().is_disabled();
        let editor_focus = input_entity.read(cx).focus_handle(cx);
        if disabled && editor_focus.is_focused(window) {
            let blur_focus = editor_focus.clone();
            window.defer(cx, move |window, cx| {
                if blur_focus.is_focused(window) {
                    window.blur(cx);
                }
            });
        }

        let (open, toggle_focus, scroll, query, selected_vec, visible_options, active, custom_tag) =
            self.state.update(cx, |state, cx| {
                state.sync_disabled(disabled);
                let query = state.input.read(cx).value();
                let (visible, active) = state.reconcile_options(&self.options, &query);
                let custom_tag = (self.allow_custom_tags
                    && state.can_create_custom_tag(&query, self.max_selected))
                .then(|| SharedString::from(query.trim().to_owned()));
                (
                    state.open,
                    state.toggle_focus.clone(),
                    state.scroll.clone(),
                    query,
                    state.selected.clone(),
                    visible,
                    active,
                    custom_tag,
                )
            });

        let selected_rc: Rc<[SharedString]> = selected_vec.clone().into();
        let last_visible = window
            .use_keyed_state((self.id.clone(), "combobox-last-visible"), cx, |_, _| {
                Rc::new(RefCell::new((
                    Rc::<[ComboboxOption]>::default(),
                    Rc::<[SharedString]>::default(),
                    None::<SharedString>,
                    None::<SharedString>,
                )))
            })
            .read(cx)
            .clone();
        if open {
            suppress_ancestor_tooltips(window, cx);
            let mut snapshot = last_visible.borrow_mut();
            snapshot.0 = visible_options.clone();
            snapshot.1 = selected_rc.clone();
            snapshot.2.clone_from(&active);
            snapshot.3.clone_from(&custom_tag);
        }

        let focused = !disabled && (editor_focus.is_focused(window) || open);
        let filled = self.variant == TextFieldVariant::Filled;
        let has_error = self.error.is_some();
        let effects = theme
            .motion
            .spec(MotionKind::Effects, MotionSpeed::Fast, cx.reduce_motion());
        let focus_amount = animate(
            (self.id.clone(), "combobox-focus"),
            f32::from(focused),
            effects,
            window,
            cx,
        )
        .clamp(0., 1.);
        let error_amount = animate(
            (self.id.clone(), "combobox-error"),
            f32::from(has_error && !disabled),
            effects,
            window,
            cx,
        )
        .clamp(0., 1.);
        let arrow = animate(
            (self.id.clone(), "combobox-arrow"),
            f32::from(open),
            effects,
            window,
            cx,
        )
        .clamp(0., 1.);

        let ink = tone(ColorRole::OnSurface);
        let muted_ink = tone(ColorRole::OnSurfaceVariant);
        let primary = tone(ColorRole::Primary);
        let on_primary = tone(ColorRole::OnPrimary);
        let error_color = tone(ColorRole::Error);
        let outline_color = tone(ColorRole::Outline);
        let ring = tone(ColorRole::Secondary);
        let selected_bg = tone(ColorRole::SecondaryContainer);
        let selected_ink = tone(ColorRole::OnSecondaryContainer);

        let secondary = if disabled {
            ink.opacity(DISABLED_CONTENT_OPACITY)
        } else {
            muted_ink
        };
        let foreground = if disabled { secondary } else { ink };
        let background = match (filled, disabled) {
            (false, _) => gpui::transparent_black(),
            (true, true) => ink.opacity(DISABLED_FILLED_CONTAINER_OPACITY),
            (true, false) => tone(ColorRole::SurfaceContainerHighest),
        };
        let indicator = if disabled {
            ink.opacity(if filled {
                DISABLED_CONTENT_OPACITY
            } else {
                DISABLED_CONTAINER_OPACITY
            })
        } else {
            let idle = if filled { muted_ink } else { outline_color };
            let focused_tint = mix_color(idle, primary, focus_amount);
            mix_color(focused_tint, error_color, error_amount)
        };
        let label_color = if disabled {
            secondary
        } else {
            let focused_tint = mix_color(muted_ink, primary, focus_amount);
            mix_color(focused_tint, error_color, error_amount)
        };
        let outline_width = px(1. + focus_amount);
        let field_shape = if filled {
            CornerRole::ExtraSmallTop.shape()
        } else {
            CornerRole::ExtraSmall.shape()
        };

        let body_style = theme
            .typography
            .style(TypeRole::BodyLarge, TypographyEmphasis::Baseline);
        let caption_style = theme
            .typography
            .style(TypeRole::BodySmall, TypographyEmphasis::Baseline);
        let font = font_for_style(&theme.typography, body_style, cx);
        let editor_style =
            build_editor_style(&theme, foreground, secondary, has_error && !disabled);
        input_entity.update(cx, |input, cx| {
            input.set_text_align(
                if rtl {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                },
                cx,
            );
            input.set_accessibility(InputAccessibility::new(None).with_value_exposed(false));
            input.set_editor_style(editor_style);
        });

        let parent = window.current_view();
        let on_change = self.on_change.map(|callback| {
            let bound = ThemeScope::bind_arg(
                move |values: Vec<SharedString>, window: &mut Window, cx: &mut App| {
                    callback(&values, window, cx);
                },
                window,
                cx,
            );
            Rc::new(
                move |values: &[SharedString], window: &mut Window, cx: &mut App| {
                    bound(values.to_vec(), window, cx);
                },
            ) as OnChange
        });

        let (open_label, close_label, clear_label, options_suffix) = {
            let strings = current_material_strings(window, cx);
            (
                SharedString::from(strings.open_options.clone()),
                SharedString::from(strings.close_options.clone()),
                SharedString::from(strings.clear.clone()),
                strings.options.clone(),
            )
        };

        // Render removable Chip::input tokens for every selected value.
        let mut chips: Vec<AnyElement> = Vec::with_capacity(selected_vec.len());
        for (ix, value) in selected_vec.iter().enumerate() {
            let matched_option = self.options.iter().find(|opt| &opt.value == value);
            let display_label = matched_option
                .map(|opt| opt.label.clone())
                .unwrap_or_else(|| value.clone());
            let chip_id: ElementId = (self.id.clone(), format!("tag-{ix}-{value}")).into();
            let remove_label = SharedString::from(format!("Remove {display_label}"));
            let remove_state = self.state.clone();
            let remove_value = value.clone();
            let remove_change = on_change.clone();
            let remove_action = ThemeScope::bind_action(
                move |window: &mut Window, cx: &mut App| {
                    let removed =
                        remove_state.update(cx, |state, cx| state.remove_value(&remove_value, cx));
                    if removed {
                        if let Some(callback) = &remove_change {
                            let snapshot = remove_state.read(cx).selected().to_vec();
                            callback(&snapshot, window, cx);
                        }
                        cx.notify(parent);
                    }
                },
                window,
                cx,
            );
            let chip = Chip::input(chip_id, display_label)
                .selected(true)
                .disabled(disabled)
                .on_remove(
                    remove_label,
                    Some(editor_focus.clone()),
                    move |window, cx| {
                        remove_action(window, cx);
                    },
                );
            chips.push(chip.into_any_element());
        }

        let has_query = !query.is_empty();
        let show_placeholder = !has_query && selected_vec.is_empty();
        let input_slot = div()
            .flex_1()
            .min_w(px(72.))
            .relative()
            .font(font.clone())
            .text_size(px(body_style.size))
            .line_height(px(body_style.line_height))
            .child(input_entity.clone())
            .children(
                self.placeholder
                    .as_ref()
                    .filter(|_| show_placeholder)
                    .map(|text| {
                        div()
                            .id((self.id.clone(), "placeholder"))
                            .test_support()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .truncate()
                            .text_color(secondary)
                            .role(Role::Label)
                            .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                            .child(text.clone())
                    }),
            );

        let clear_button = (self.clearable && !disabled && (!selected_vec.is_empty() || has_query))
            .then(|| {
                let clear_state = self.state.clone();
                let clear_change = on_change.clone();
                let clear_focus = editor_focus.clone();
                let action = Rc::new(ThemeScope::bind_action(
                    move |window: &mut Window, cx: &mut App| {
                        let had_selected = clear_state.update(cx, |state, cx| {
                            state.set_query("", window, cx);
                            state.clear_selected(cx)
                        });
                        clear_focus.focus(window, cx);
                        if had_selected && let Some(callback) = &clear_change {
                            callback(&[], window, cx);
                        }
                        cx.notify(parent);
                    },
                    window,
                    cx,
                ));
                build_icon_action(
                    (self.id.clone(), "clear").into(),
                    clear_label,
                    None,
                    None,
                    muted_ink,
                    ring,
                    direction,
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(muted_ink)
                        .child(Icon::new(IconName::Close).size(px(18.)).inherit_color())
                        .into_any_element(),
                    action,
                    window,
                    cx,
                )
            });

        let chevron_icon = div()
            .flex()
            .items_center()
            .justify_center()
            .text_color(if disabled { secondary } else { muted_ink })
            .child(
                Icon::new(IconName::ArrowDropDown)
                    .size(px(24.))
                    .inherit_color()
                    .rotate(gpui::radians(std::f32::consts::PI * arrow)),
            )
            .into_any_element();
        let toggle_button = if disabled {
            div()
                .id((self.id.clone(), "toggle-disabled"))
                .role(Role::Group)
                .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                .min_w(px(36.))
                .min_h(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .opacity(DISABLED_CONTENT_OPACITY)
                .child(chevron_icon)
                .into_any_element()
        } else {
            let toggle_state = self.state.clone();
            let toggle_editor_focus = editor_focus.clone();
            let toggle_action = Rc::new(ThemeScope::bind_action(
                move |window: &mut Window, cx: &mut App| {
                    let next_open = !toggle_state.read(cx).is_open();
                    toggle_state.update(cx, |state, cx| state.set_open(next_open, cx));
                    if next_open {
                        toggle_editor_focus.focus(window, cx);
                    }
                    cx.notify(parent);
                },
                window,
                cx,
            ));
            build_icon_action(
                (self.id.clone(), "toggle-options").into(),
                if open { close_label } else { open_label },
                Some(&toggle_focus),
                Some(open),
                muted_ink,
                ring,
                direction,
                chevron_icon,
                toggle_action,
                window,
                cx,
            )
        };

        let outline_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let [top_left, top_right, bottom_right, bottom_left] = field_shape
                    .radii(
                        bounds.size.width.into(),
                        bounds.size.height.into(),
                        direction,
                    )
                    .map(px);
                let corners = Corners {
                    top_left,
                    top_right,
                    bottom_right,
                    bottom_left,
                };
                if background.a > 0. {
                    window.paint_quad(quad(
                        bounds,
                        corners,
                        background,
                        px(0.),
                        gpui::transparent_black(),
                        BorderStyle::Solid,
                    ));
                }
                if outline_width > px(0.) {
                    window.paint_quad(quad(
                        bounds,
                        corners,
                        gpui::transparent_black(),
                        if filled {
                            Edges {
                                bottom: outline_width,
                                ..Default::default()
                            }
                        } else {
                            Edges::all(outline_width)
                        },
                        indicator,
                        BorderStyle::Solid,
                    ));
                }
            },
        )
        .absolute()
        .inset_0();

        let bounds = window
            .use_keyed_state((self.id.clone(), "combobox-bounds"), cx, |_, _| {
                Rc::new(Cell::new(Bounds::default()))
            })
            .read(cx)
            .clone();
        let measure = bounds.clone();
        let geometry = resolve_popup_geometry(
            bounds.get(),
            window.viewport_size(),
            direction,
            self.match_anchor_width,
            self.popup_width,
        );

        let a11y_value = {
            let mut parts: Vec<String> = selected_vec
                .iter()
                .map(|val| {
                    self.options
                        .iter()
                        .find(|opt| &opt.value == val)
                        .map(|opt| opt.label.to_string())
                        .unwrap_or_else(|| val.to_string())
                })
                .collect();
            if !query.is_empty() {
                parts.push(query.to_string());
            }
            SharedString::from(parts.join(", "))
        };
        let description = self
            .error
            .clone()
            .or_else(|| self.supporting_text.clone())
            .filter(|text| !text.trim().is_empty());
        let a11y_id = SharedString::from(format!("{}-combobox", self.id));
        let options_label = format!("{} {options_suffix}", self.label);

        let key_state = self.state.clone();
        let key_on_change = on_change.clone();
        let allow_custom = self.allow_custom_tags;
        let max_selected = self.max_selected;

        let click_state = self.state.clone();
        let click_focus = editor_focus.clone();
        let click_open = ThemeScope::bind_action(
            move |window: &mut Window, cx: &mut App| {
                click_focus.focus(window, cx);
                click_state.update(cx, |state, cx| state.set_open(true, cx));
                cx.notify(parent);
            },
            window,
            cx,
        );

        let expand_state = self.state.clone();
        let expand_action = ThemeScope::bind_action(
            move |_, cx: &mut App| {
                expand_state.update(cx, |state, cx| state.set_open(true, cx));
                cx.notify(parent);
            },
            window,
            cx,
        );
        let collapse_state = self.state.clone();
        let collapse_action = ThemeScope::bind_action(
            move |_, cx: &mut App| {
                collapse_state.update(cx, |state, cx| state.set_open(false, cx));
                cx.notify(parent);
            },
            window,
            cx,
        );
        let a11y_click_state = self.state.clone();
        let a11y_click_action = ThemeScope::bind_action(
            move |_, cx: &mut App| {
                let next = !a11y_click_state.read(cx).is_open();
                a11y_click_state.update(cx, |state, cx| state.set_open(next, cx));
                cx.notify(parent);
            },
            window,
            cx,
        );

        let field_box = div()
            .relative()
            .w_full()
            .min_w_0()
            .min_h(px(56.))
            .px(px(12.))
            .py(px(8.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .when(!disabled, |el| {
                el.cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        click_open(window, cx);
                    })
            })
            .child(outline_canvas)
            .child(
                div()
                    .id((self.id.clone(), "label-text"))
                    .test_support()
                    .role(Role::Label)
                    .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                    .text_size(px(caption_style.size))
                    .line_height(px(caption_style.line_height))
                    .text_color(label_color)
                    .when(rtl, |el| el.text_align(TextAlign::Right))
                    .child(self.label.clone()),
            )
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .when(rtl, Styled::flex_row_reverse)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.))
                            .when(rtl, Styled::flex_row_reverse)
                            .children(chips)
                            .child(input_slot),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(2.))
                            .when(rtl, Styled::flex_row_reverse)
                            .children(clear_button)
                            .child(toggle_button),
                    ),
            );

        let supporting_row = description.as_ref().map(|text| {
            div()
                .id((self.id.clone(), "supporting"))
                .test_support()
                .px(px(16.))
                .text_size(px(caption_style.size))
                .line_height(px(caption_style.line_height))
                .text_color(if has_error && !disabled {
                    error_color
                } else {
                    secondary
                })
                .when(rtl, |el| el.text_align(TextAlign::Right))
                .child(text.clone())
        });

        let trigger = div()
            .id((self.id.clone(), "combobox"))
            .test_support()
            .w_full()
            .min_w_0()
            .relative()
            .flex()
            .flex_col()
            .gap(px(4.))
            .font_family(font.family)
            .role(Role::EditableComboBox)
            .accessibility_id(a11y_id)
            .aria_label(self.label)
            .aria_expanded(open)
            .aria_value(a11y_value)
            .when_some(self.placeholder, |el, ph| el.aria_placeholder(ph))
            .when_some(description, |el, desc| el.aria_description(desc))
            .when(!disabled, |el| {
                el.track_focus(&editor_focus).tab_stop(false)
            })
            .when(!disabled, |el| {
                el.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    a11y_click_action(window, cx);
                })
                .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| {
                    expand_action(window, cx);
                })
                .on_a11y_action(
                    AccessibleAction::Collapse,
                    move |_, window, cx| {
                        collapse_action(window, cx);
                    },
                )
            })
            .a11y_synthetic_children(move |tree| {
                let node = tree.parent_node();
                if has_error && !disabled {
                    node.set_invalid(gpui::accesskit::Invalid::True);
                }
                if disabled {
                    node.set_disabled();
                    node.set_read_only();
                }
            })
            .capture_key_down(move |event, window, cx| {
                handle_keys(
                    event,
                    &key_state,
                    allow_custom,
                    max_selected,
                    disabled,
                    &key_on_change,
                    parent,
                    window,
                    cx,
                );
            })
            .child(field_box)
            .children(supporting_row)
            .child(
                canvas(
                    move |bounds, window, _| {
                        if measure.replace(bounds) != bounds && open {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );

        let motion = OverlayMotion::sample(&self.id, open, window, cx);
        let placement = window
            .use_keyed_state((self.id.clone(), "combobox-popup-bounds"), cx, |_, _| {
                Rc::new(Cell::new((Bounds::default(), Bounds::default())))
            })
            .read(cx)
            .clone();
        let (last_bounds, last_trigger) = placement.get();
        let trigger_bounds = placement.clone();
        let popup = Popup::new(self.id.clone(), trigger)
            .anchor(geometry.anchor)
            .offset(geometry.gap)
            .on_position(move |resolved, trigger| trigger_bounds.set((resolved.bounds, trigger)));

        let outside_state = self.state.clone();
        let outside_focus = editor_focus;
        let on_dismiss_outside: ActionCallback = Rc::new(ThemeScope::bind_action(
            move |window: &mut Window, cx: &mut App| {
                outside_state.update(cx, |state, cx| state.set_open(false, cx));
                if outside_focus.is_focused(window) {
                    let blur = outside_focus.clone();
                    window.defer(cx, move |window, cx| {
                        if blur.is_focused(window) {
                            window.blur(cx);
                        }
                    });
                }
                cx.notify(parent);
            },
            window,
            cx,
        ));

        let content = motion.map(|motion| {
            let (options, selected, active, custom_tag) = if open {
                (visible_options, selected_rc, active, custom_tag)
            } else {
                last_visible.borrow().clone()
            };
            let width = if open {
                geometry.width
            } else {
                last_bounds.size.width
            };
            build_popup_content(
                PopupContentConfig {
                    id: self.id,
                    state: self.state,
                    scroll,
                    open,
                    options,
                    selected,
                    active,
                    custom_tag_candidate: custom_tag,
                    max_selected: self.max_selected,
                    options_label,
                    empty_label: self.empty_label,
                    bounds,
                    placement,
                    last_trigger,
                    width,
                    height: geometry.height,
                    appearance: self.appearance,
                    on_change,
                    on_dismiss_outside,
                    parent,
                    theme: theme.clone(),
                    ink,
                    muted_ink,
                    primary,
                    on_primary,
                    outline: outline_color,
                    selected_bg,
                    selected_ink,
                },
                motion,
                window,
                cx,
            )
        });

        if open {
            return div()
                .w_full()
                .min_w_0()
                .child(popup.content(content.expect("open combobox popup")));
        }
        let exit = content
            .filter(|_| last_bounds.size.width > px(0.))
            .map(|content| {
                gpui::deferred(
                    gpui_base::Positioner::corner(Anchor::TopLeft, last_bounds.origin)
                        .child(content),
                )
                .with_priority(ZLayer::MENU_BASE)
            });
        div().w_full().min_w_0().child(popup).children(exit)
    }
}
