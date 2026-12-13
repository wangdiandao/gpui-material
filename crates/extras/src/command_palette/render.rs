use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, App, ClickEvent, ElementId, Entity, EntityInputHandler, Focusable,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, transparent_black,
};
use gpui_base::{
    Button as BaseButton, TestSupportExt,
    input::{Enter as InputEnter, MoveDown, MoveEnd, MoveHome, MoveUp},
};
use gpui_material_components::{
    Button, ButtonColors, ButtonVariant, ControlSize, Dialog, Divider, Icon, IconButton, IconName,
    Scrollbar, Text, TextField, TextFieldColorOverrides, TextFieldColors,
};
use gpui_material_foundation::{
    FocusRingPlacement, InteractionState, Surface, ThemeScope, color,
    control_feedback::{
        FeedbackState, activate_feedback, feedback_overlay, feedback_target, ripple_state,
    },
    current_material_strings, current_material_theme_rc, is_activation_key, isolated_scroll,
};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTENT_OPACITY, Direction, Elevation, TypeRole,
};

use super::{
    CommandItem, CommandPalette, CommandPaletteState, SelectHandler,
    state::{NavStep, filter_and_rank_commands, resolve_active_id, step_active_id},
};

fn execute_command(
    item: CommandItem,
    state: &Entity<CommandPaletteState>,
    on_select: Option<&SelectHandler>,
    close_on_select: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if item.is_disabled() {
        return;
    }
    if close_on_select {
        state.update(cx, |state, cx| state.close(window, cx));
    }
    state.update(cx, |state, cx| state.emit_execute(item.clone(), cx));
    if let Some(on_select) = on_select {
        on_select(&item, window, cx);
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let density = theme.layout.density;

        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));
        let outline_variant = color(theme.colors.color(ColorRole::OutlineVariant));
        let secondary_container = color(theme.colors.color(ColorRole::SecondaryContainer));
        let on_secondary_container = color(theme.colors.color(ColorRole::OnSecondaryContainer));
        let surface_highest = color(theme.colors.color(ColorRole::SurfaceContainerHighest));
        let focus_ring = color(theme.colors.color(ColorRole::Secondary));
        let disabled_fg = on_surface.opacity(DISABLED_CONTENT_OPACITY);

        let divider_color = self.colors.divider.unwrap_or(outline_variant);
        let group_heading_color = self.colors.group_heading.unwrap_or(on_surface_variant);
        let active_bg = self
            .colors
            .active_item_container
            .unwrap_or(secondary_container);
        let active_fg = self
            .colors
            .active_item_content
            .unwrap_or(on_secondary_container);
        let shortcut_bg = self.colors.shortcut_container.unwrap_or(surface_highest);
        let shortcut_fg = self.colors.shortcut_content.unwrap_or(on_surface_variant);
        let surface_shape = self.shape.unwrap_or_else(|| CornerRole::ExtraLarge.shape());

        let strings = current_material_strings(window, cx);
        let placeholder = self
            .placeholder
            .unwrap_or_else(|| SharedString::from(strings.search_prompt.clone()));
        let empty_label = self
            .empty_label
            .unwrap_or_else(|| SharedString::from(strings.no_results.clone()));
        let clear_label = self
            .clear_label
            .unwrap_or_else(|| SharedString::from(strings.clear.clone()));
        let close_label = self
            .close_label
            .unwrap_or_else(|| SharedString::from(strings.close.clone()));
        let accessible_label = self
            .accessible_label
            .unwrap_or_else(|| SharedString::from(strings.command_palette.clone()));
        drop(strings);

        let (dialog_state, editor, scroll, stored_query, stored_active) = {
            let model = self.state.read(cx);
            (
                model.dialog_state().clone(),
                model.editor().clone(),
                model.scroll_handle().clone(),
                model.query().clone(),
                model.active_command_id().cloned(),
            )
        };
        let (query, has_query, editor_editable, editor_focus) = editor.update(cx, |input, cx| {
            let marked = input.marked_text_range(window, cx);
            let value = input.value();
            let has_text =
                !value.is_empty() || marked.as_ref().is_some_and(|range| !range.is_empty());
            let query = if marked.is_none() {
                value
            } else {
                stored_query
            };
            let has_query = has_text || !query.is_empty();
            (
                query,
                has_query,
                input.is_editable(),
                input.focus_handle(cx),
            )
        });
        let show_clear = self.clearable && has_query && editor_editable;

        let filtered: Vec<CommandItem> =
            filter_and_rank_commands(self.items, query.as_ref(), self.filter.as_ref());
        let active_id = resolve_active_id(&filtered, stored_active.as_ref());

        let palette_id = self.id.clone();
        let row_feedbacks: Vec<(Rc<RefCell<FeedbackState>>, InteractionState)> = filtered
            .iter()
            .map(|item| {
                let disabled = item.is_disabled();
                let row_id = ElementId::from((palette_id.clone(), item.id().clone()));
                let feedback = ripple_state(&row_id, !disabled, window, cx);
                let mut interaction =
                    feedback
                        .borrow()
                        .interaction(!disabled, &editor_focus, window);
                interaction.focus_visible = false;
                (feedback, interaction)
            })
            .collect();

        let state_for_keys = self.state.clone();
        let state_for_close = self.state.clone();
        let filtered_for_keys = Rc::new(filtered.clone());
        let on_select: Option<SelectHandler> = self.on_select.map(|handler| {
            let bound = ThemeScope::bind_event(
                move |item: &CommandItem, window, cx| handler(item, window, cx),
                window,
                cx,
            );
            Rc::new(bound) as SelectHandler
        });
        let on_select_for_keys = on_select.clone();
        let close_on_select = self.close_on_select;
        let max_results_height = self.max_results_height;
        let container_override = self.colors.container;
        let footer = self.footer;
        let row_min_h = px(density.interactive_size(48.0));
        let row_shape = CornerRole::Medium.shape();
        let row_radius = row_shape.radii(48., 48., direction)[0];
        let badge_radius = CornerRole::Small.shape().radii(24., 24., direction)[0];
        let input_colors = TextFieldColors {
            unfocused: TextFieldColorOverrides {
                container: Some(transparent_black()),
                indicator: Some(transparent_black()),
                ..Default::default()
            },
            focused: TextFieldColorOverrides {
                container: Some(transparent_black()),
                indicator: Some(transparent_black()),
                ..Default::default()
            },
            hovered_indicator: Some(transparent_black()),
            ..Default::default()
        };

        let mut dialog =
            Dialog::unstructured(self.id.clone(), &dialog_state, accessible_label.clone())
                .width(self.width)
                .layer(self.layer)
                .properties(self.properties)
                .scrim_opacity(self.scrim_opacity)
                .viewport_insets(self.viewport_insets)
                .when_some(self.colors.scrim, Dialog::scrim_color);

        if let Some(on_dismiss_request) = self.on_dismiss_request {
            let bound = ThemeScope::bind_arg(
                move |reason, window, cx| on_dismiss_request(reason, window, cx),
                window,
                cx,
            );
            dialog = dialog.on_dismiss_request(bound);
        }

        let caller_on_closed = self.on_closed.map(|handler| {
            ThemeScope::bind_arg(
                move |reason, window, cx| handler(reason, window, cx),
                window,
                cx,
            )
        });
        dialog = dialog.on_closed(move |reason, window, cx| {
            state_for_close.update(cx, |state, cx| state.emit_close(reason, cx));
            if let Some(on_closed) = &caller_on_closed {
                on_closed(reason, window, cx);
            }
        });

        let state_for_rows = self.state.clone();
        dialog.body_content(move |_, dismiss| {
            let input_id = ElementId::from((palette_id.clone(), "input"));
            let clear_id = ElementId::from((palette_id.clone(), "clear"));
            let clear_divider_id = ElementId::from((palette_id.clone(), "clear-divider"));
            let close_id = ElementId::from((palette_id.clone(), "close"));
            let results_id = ElementId::from((palette_id.clone(), "results"));
            let empty_id = ElementId::from((palette_id.clone(), "empty"));

            let header = div()
                .id((palette_id.clone(), "header"))
                .test_support()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(6.))
                .when(rtl, Styled::flex_row_reverse)
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(rtl, |el| el.pr(px(4.)))
                        .when(!rtl, |el| el.pl(px(4.)))
                        .text_color(on_surface_variant)
                        .child(Icon::new(IconName::Search).size(px(20.))),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        TextField::new(input_id, accessible_label.clone(), &editor)
                            .show_label(false)
                            .placeholder_content(
                                placeholder.clone(),
                                Text::new(placeholder)
                                    .role(TypeRole::BodyLarge)
                                    .color_override(on_surface_variant),
                            )
                            .clearable(false)
                            .indicator_width(px(0.), px(0.))
                            .colors(input_colors),
                    ),
                )
                .when(show_clear, |header| {
                    let editor_for_clear = editor.clone();
                    let focus_for_clear = editor_focus.clone();
                    header
                        .child(
                            div()
                                .flex_none()
                                .capture_any_mouse_down(|event, window, _| {
                                    if event.button == MouseButton::Left {
                                        window.prevent_default();
                                    }
                                })
                                .child(
                                    Button::new(clear_id, clear_label)
                                        .variant(ButtonVariant::Text)
                                        .size(ControlSize::ExtraSmall)
                                        .colors(ButtonColors {
                                            content: Some(on_surface_variant),
                                            ..Default::default()
                                        })
                                        .on_activate(move |window, cx| {
                                            editor_for_clear.update(cx, |input, cx| {
                                                if input.is_editable() {
                                                    input.replace_all(
                                                        SharedString::default(),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            });
                                            focus_for_clear.focus(window, cx);
                                            window.refresh();
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .id(clear_divider_id)
                                .test_support()
                                .flex_none()
                                .w(px(1.))
                                .h(px(20.))
                                .bg(divider_color),
                        )
                })
                .child(
                    IconButton::standard(close_id, close_label, Icon::new(IconName::Close))
                        .size(ControlSize::ExtraSmall)
                        .on_activate(move |window, cx| dismiss.activate(window, cx)),
                );

            let results_body = if filtered.is_empty() {
                div()
                    .id(empty_id)
                    .test_support()
                    .role(Role::Status)
                    .aria_label(empty_label.clone())
                    .w_full()
                    .py(px(32.))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Text::new(empty_label)
                            .role(TypeRole::BodyMedium)
                            .color_override(on_surface_variant),
                    )
                    .into_any_element()
            } else {
                let list_id = ElementId::from((palette_id.clone(), "list"));
                let mut list = div()
                    .id(list_id.clone())
                    .test_support()
                    .role(Role::ListBox)
                    .accessibility_id(format!("{palette_id}-list"))
                    .when(!accessible_label.trim().is_empty(), |el| {
                        el.aria_label(accessible_label.clone())
                    })
                    .w_full()
                    .p(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(2.));

                let mut last_group: Option<SharedString> = None;
                for (item, (row_feedback, row_interaction)) in
                    filtered.into_iter().zip(row_feedbacks)
                {
                    if let Some(group) = item.group_label()
                        && last_group.as_ref() != Some(group)
                    {
                        last_group = Some(group.clone());
                        list = list.child(
                            div()
                                .w_full()
                                .px(px(12.))
                                .pt(px(8.))
                                .pb(px(4.))
                                .flex()
                                .when(rtl, Styled::justify_end)
                                .child(
                                    Text::new(group.clone())
                                        .role(TypeRole::LabelMedium)
                                        .color_override(group_heading_color),
                                ),
                        );
                    }

                    let disabled = item.is_disabled();
                    let is_active = !disabled && active_id.as_ref() == Some(item.id());
                    let row_id = ElementId::from((palette_id.clone(), item.id().clone()));
                    let fg = if disabled {
                        disabled_fg
                    } else if is_active {
                        active_fg
                    } else {
                        on_surface
                    };
                    let sub_fg = if disabled {
                        disabled_fg
                    } else if is_active {
                        active_fg.opacity(0.84)
                    } else {
                        on_surface_variant
                    };
                    let icon_fg = if disabled {
                        disabled_fg
                    } else if is_active {
                        active_fg
                    } else {
                        on_surface_variant
                    };

                    let row = BaseButton::new(row_id)
                        .role(Role::ListBoxOption)
                        .accessibility_label(item.label().clone())
                        .disabled(disabled)
                        .focusable(false)
                        .aria_selected(is_active)
                        .relative()
                        .overflow_hidden()
                        .w_full()
                        .min_h(row_min_h)
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(row_radius))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_start()
                        .gap(px(12.))
                        .when(rtl, Styled::flex_row_reverse)
                        .when(is_active, |this| this.bg(active_bg))
                        .when(!disabled, Styled::cursor_pointer)
                        .child(
                            feedback_overlay(
                                row_feedback.clone(),
                                row_shape,
                                direction,
                                row_interaction,
                                fg,
                                focus_ring,
                            )
                            .focus_ring_placement(FocusRingPlacement::Inset),
                        )
                        .children(item.icon_name().map(|icon| {
                            div()
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(icon_fg)
                                .child(Icon::new(icon).size(px(20.)))
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .when(rtl, Styled::items_end)
                                .child(
                                    Text::new(item.label().clone())
                                        .role(TypeRole::BodyLarge)
                                        .emphasized(is_active)
                                        .color_override(fg)
                                        .wrap(),
                                )
                                .children(item.supporting_text().map(|supporting| {
                                    Text::new(supporting.clone())
                                        .role(TypeRole::BodySmall)
                                        .color_override(sub_fg)
                                        .wrap()
                                })),
                        )
                        .children(item.shortcut_label().map(|shortcut| {
                            div()
                                .flex_none()
                                .px(px(8.))
                                .py(px(3.))
                                .rounded(px(badge_radius))
                                .bg(shortcut_bg)
                                .border_1()
                                .border_color(outline_variant)
                                .child(
                                    Text::new(shortcut.clone())
                                        .role(TypeRole::LabelSmall)
                                        .color_override(if disabled {
                                            disabled_fg
                                        } else {
                                            shortcut_fg
                                        }),
                                )
                        }));

                    let row = if !disabled {
                        let click_feedback = row_feedback.clone();
                        let click_item = item.clone();
                        let click_state = state_for_rows.clone();
                        let click_select = on_select.clone();
                        let a11y_item = item;
                        let a11y_state = state_for_rows.clone();
                        let a11y_select = on_select.clone();
                        feedback_target(
                            row.on_click(move |event: &ClickEvent, window, cx| {
                                if click_feedback.borrow().blocks_activation(event) {
                                    return;
                                }
                                activate_feedback(event, &click_feedback, window, cx);
                                execute_command(
                                    click_item.clone(),
                                    &click_state,
                                    click_select.as_ref(),
                                    close_on_select,
                                    window,
                                    cx,
                                );
                                cx.stop_propagation();
                            })
                            .on_a11y_action(
                                AccessibleAction::Click,
                                move |_, window, cx| {
                                    execute_command(
                                        a11y_item.clone(),
                                        &a11y_state,
                                        a11y_select.as_ref(),
                                        close_on_select,
                                        window,
                                        cx,
                                    );
                                },
                            ),
                            row_feedback,
                            true,
                            None,
                        )
                    } else {
                        row
                    };

                    list = list.child(row);
                }

                let scrollbar_id = (results_id.clone(), "scrollbar");
                div()
                    .relative()
                    .w_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        isolated_scroll(results_id, &scroll)
                            .test_support()
                            .w_full()
                            .max_h(max_results_height)
                            .child(list),
                    )
                    .child(Scrollbar::vertical(scrollbar_id, &scroll))
                    .into_any_element()
            };

            let mut surface = Surface::new(ColorRole::SurfaceContainerHigh)
                .w_full()
                .flex()
                .flex_col()
                .shape(surface_shape)
                .shadow_elevation(Elevation::Level3)
                .child(header)
                .child(Divider::horizontal().color_override(divider_color))
                .child(results_body)
                .children(footer.map(|footer| {
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .child(Divider::horizontal().color_override(divider_color))
                        .child(div().w_full().px(px(16.)).py(px(8.)).child(footer))
                }));
            if let Some(container) = container_override {
                surface = surface.container_color(container);
            }

            let step_action = {
                let editor = editor.clone();
                let filtered = filtered_for_keys.clone();
                let state = state_for_keys.clone();
                move |step: NavStep, window: &mut Window, cx: &mut App| -> bool {
                    if editor.update(cx, |input, cx| {
                        input.marked_text_range(window, cx).is_some()
                    }) {
                        return false;
                    }
                    let next = step_active_id(&filtered, state.read(cx).active_command_id(), step);
                    state.update(cx, |state, cx| {
                        state.set_active_command(next, cx);
                    });
                    window.refresh();
                    true
                }
            };
            let execute_active = {
                let editor = editor.clone();
                let filtered = filtered_for_keys.clone();
                let state = state_for_keys.clone();
                let on_select = on_select_for_keys.clone();
                move |window: &mut Window, cx: &mut App| -> bool {
                    if editor.update(cx, |input, cx| {
                        input.marked_text_range(window, cx).is_some()
                    }) {
                        return false;
                    }
                    let active = resolve_active_id(&filtered, state.read(cx).active_command_id());
                    if let Some(active) = active
                        && let Some(item) = filtered
                            .iter()
                            .find(|item| !item.is_disabled() && item.id() == &active)
                            .cloned()
                    {
                        execute_command(
                            item,
                            &state,
                            on_select.as_ref(),
                            close_on_select,
                            window,
                            cx,
                        );
                    }
                    true
                }
            };

            let step_down = step_action.clone();
            let step_up = step_action.clone();
            let step_home = step_action.clone();
            let step_end = step_action.clone();
            let exec_action = execute_active.clone();

            div()
                .id((palette_id, "shell"))
                .test_support()
                .w_full()
                .capture_action(move |_: &MoveDown, window, cx| {
                    if step_down(NavStep::Next, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .capture_action(move |_: &MoveUp, window, cx| {
                    if step_up(NavStep::Previous, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .capture_action(move |_: &MoveHome, window, cx| {
                    if step_home(NavStep::First, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .capture_action(move |_: &MoveEnd, window, cx| {
                    if step_end(NavStep::Last, window, cx) {
                        cx.stop_propagation();
                    }
                })
                .capture_action(move |_: &InputEnter, window, cx| {
                    if exec_action(window, cx) {
                        cx.stop_propagation();
                    }
                })
                .capture_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    if is_activation_key(event) && event.keystroke.key == "enter" {
                        if execute_active(window, cx) {
                            cx.stop_propagation();
                        }
                        return;
                    }
                    let handled = match event.keystroke.key.as_str() {
                        "down" => step_action(NavStep::Next, window, cx),
                        "up" => step_action(NavStep::Previous, window, cx),
                        "home" => step_action(NavStep::First, window, cx),
                        "end" => step_action(NavStep::Last, window, cx),
                        _ => false,
                    };
                    if handled {
                        cx.stop_propagation();
                    }
                })
                .child(surface)
        })
    }
}
