use std::{f32::consts::FRAC_PI_2, rc::Rc};

use gpui::{
    AccessibleAction, App, Axis, ClickEvent, CursorStyle, ElementId, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, prelude::FluentBuilder, px,
    radians, transparent_black,
};
use gpui_base::{
    StyledExt as _, TestSupportExt as _, Tree as BaseTree, TreeEntry,
    actions::{Confirm, SelectDown, SelectLeft, SelectRight, SelectUp},
};
use gpui_material_components::{Icon, IconName, Text};
use gpui_material_foundation::{
    FocusRingPlacement, ThemeScope, apply_corner_shape,
    control_feedback::{activate_feedback, feedback_overlay, feedback_target, ripple_state},
    current_material_strings, current_material_theme_rc, is_activation_key,
};
use gpui_material_theme::{CornerRole, Direction, TypeRole};

use super::{
    ActivateHandler, CHEVRON_SLOT_SIZE, CONTAINER_PADDING_Y, DEFAULT_MAX_HEIGHT, SelectHandler,
    ToggleHandler, Tree, TreeRowInfo, tree_row_height,
};
use crate::data_views::interactive_scrollbar;

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let strings = current_material_strings(window, cx).clone();
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let density = theme.layout.density;
        let colors = self.colors.resolve(&theme.colors);
        let row_height = tree_row_height(density, self.row_height);
        let indent = self.indent;
        let shape = self.shape.unwrap_or_else(|| CornerRole::Medium.shape());

        let (base_entity, container_focus, visible_count, scroll_handle, icons) = {
            let state = self.state.read(cx);
            (
                state.base.clone(),
                state.container_focus.clone(),
                state.visible.len(),
                state.base.read(cx).scroll_handle().clone(),
                Rc::new(state.icons.clone()),
            )
        };
        let tree_focused = container_focus.contains_focused(window, cx);
        let focus_visible = tree_focused && window.last_input_was_keyboard();

        let on_select: Option<SelectHandler> = self.on_select.map(|handler| {
            let bound = ThemeScope::bind_event(
                move |id: &SharedString, window, cx| handler(id, window, cx),
                window,
                cx,
            );
            Rc::new(bound) as SelectHandler
        });
        let on_activate: Option<ActivateHandler> = self.on_activate.map(|handler| {
            let bound = ThemeScope::bind_event(
                move |id: &SharedString, window, cx| handler(id, window, cx),
                window,
                cx,
            );
            Rc::new(bound) as ActivateHandler
        });
        let on_toggle: Option<ToggleHandler> = self.on_toggle.map(|handler| {
            let bound = ThemeScope::bind_arg(
                move |(id, expanded): (SharedString, bool), window, cx| {
                    handler(&id, expanded, window, cx)
                },
                window,
                cx,
            );
            Rc::new(
                move |id: &SharedString, expanded: bool, window: &mut Window, cx: &mut App| {
                    bound((id.clone(), expanded), window, cx);
                },
            ) as ToggleHandler
        });

        let row_state = self.state.clone();
        let row_select = on_select.clone();
        let row_activate = on_activate.clone();
        let row_toggle = on_toggle.clone();
        let custom_renderer = self.render_row;
        let tree_id = self.id.clone();

        let act_up_state = self.state.clone();
        let act_up_select = on_select.clone();
        let act_down_state = self.state.clone();
        let act_down_select = on_select.clone();
        let act_left_state = self.state.clone();
        let act_left_select = on_select.clone();
        let act_left_toggle = on_toggle.clone();
        let act_right_state = self.state.clone();
        let act_right_select = on_select.clone();
        let act_right_toggle = on_toggle.clone();
        let act_confirm_state = self.state.clone();
        let act_confirm_activate = on_activate.clone();
        let act_confirm_toggle = on_toggle.clone();

        let key_state = self.state.clone();
        let key_select = on_select;
        let key_activate = on_activate;
        let key_toggle = on_toggle;

        let row_focus = container_focus.clone();
        let expand_word = strings.expand.clone();
        let collapse_word = strings.collapse.clone();
        let base_tree = BaseTree::new(&base_entity)
            .size_full()
            .list_style(StyleRefinement::default().size_full())
            .item(move |_ix, entry: &TreeEntry, entry_state, window, cx| {
                let item = entry.item();
                let id = item.id.clone();
                let label = item.label.clone();
                let depth = entry.depth();
                let is_branch = entry.is_folder();
                let is_expanded = entry.is_expanded();
                let is_disabled = entry.is_disabled();
                let is_selected = entry_state.is_selected();
                let icon_name = icons.get(&id).copied();

                let row_elem_id = ElementId::from((tree_id.clone(), format!("node-{id}")));
                let feedback = ripple_state(&row_elem_id, !is_disabled, window, cx);
                let interaction = {
                    let mut interaction =
                        feedback
                            .borrow()
                            .interaction(!is_disabled, &row_focus, window);
                    interaction.focus_visible = !is_disabled && is_selected && focus_visible;
                    interaction
                };

                let pill_bg = if is_selected {
                    colors.selected_container
                } else {
                    transparent_black()
                };
                let text_color = if is_disabled {
                    colors.disabled_content
                } else if is_selected {
                    colors.selected_content
                } else {
                    colors.content
                };
                let icon_color = if is_disabled {
                    colors.disabled_content
                } else if is_selected {
                    colors.selected_content
                } else {
                    colors.icon
                };

                let start_indent = px(8.0) + indent * (depth as f32);
                let end_padding = px(12.0);
                let (pl, pr) = if rtl {
                    (end_padding, start_indent)
                } else {
                    (start_indent, end_padding)
                };

                let chevron_el = if is_branch {
                    let mut icon = Icon::new(IconName::ChevronRight)
                        .size(px(18.))
                        .color_override(icon_color);
                    if is_expanded {
                        // Symmetric downward chevron works identically in LTR and RTL.
                        icon = icon.rotate(radians(FRAC_PI_2));
                    } else {
                        icon = icon.mirror_in_rtl(true);
                    }
                    let toggle_elem_id = ElementId::from((tree_id.clone(), format!("toggle-{id}")));
                    let action_word = if is_expanded {
                        collapse_word.as_ref()
                    } else {
                        expand_word.as_ref()
                    };
                    let trimmed_label = label.trim();
                    let toggle_label = if trimmed_label.is_empty() {
                        SharedString::from(action_word.to_owned())
                    } else {
                        SharedString::from(format!("{action_word} {trimmed_label}"))
                    };
                    let toggle = div()
                        .id(toggle_elem_id)
                        .test_support()
                        .role(Role::Button)
                        .accessibility_id(format!("{tree_id}-{id}-toggle"))
                        .aria_label(toggle_label)
                        .aria_expanded(is_expanded)
                        .when(is_disabled, |el| {
                            el.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                        })
                        .w(px(CHEVRON_SLOT_SIZE))
                        .h(px(CHEVRON_SLOT_SIZE))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon);
                    if !is_disabled {
                        let target_expanded = !is_expanded;
                        let expand_action = if is_expanded {
                            AccessibleAction::Collapse
                        } else {
                            AccessibleAction::Expand
                        };
                        let click_state = row_state.clone();
                        let click_id = id.clone();
                        let click_toggle = row_toggle.clone();
                        let a11y_click_state = row_state.clone();
                        let a11y_click_id = id.clone();
                        let a11y_click_toggle = row_toggle.clone();
                        let expand_state = row_state.clone();
                        let expand_id = id.clone();
                        let expand_toggle = row_toggle.clone();
                        toggle
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                let changed = click_state.update(cx, |state, cx| {
                                    state.set_expanded(click_id.as_ref(), target_expanded, cx)
                                });
                                if changed && let Some(handler) = &click_toggle {
                                    handler(&click_id, target_expanded, window, cx);
                                }
                            })
                            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                let changed = a11y_click_state.update(cx, |state, cx| {
                                    state.set_expanded(a11y_click_id.as_ref(), target_expanded, cx)
                                });
                                if changed && let Some(handler) = &a11y_click_toggle {
                                    handler(&a11y_click_id, target_expanded, window, cx);
                                }
                            })
                            .on_a11y_action(expand_action, move |_, window, cx| {
                                let changed = expand_state.update(cx, |state, cx| {
                                    state.set_expanded(expand_id.as_ref(), target_expanded, cx)
                                });
                                if changed && let Some(handler) = &expand_toggle {
                                    handler(&expand_id, target_expanded, window, cx);
                                }
                            })
                            .into_any_element()
                    } else {
                        toggle.into_any_element()
                    }
                } else {
                    div()
                        .w(px(CHEVRON_SLOT_SIZE))
                        .h(px(CHEVRON_SLOT_SIZE))
                        .flex_none()
                        .into_any_element()
                };

                let body = if let Some(renderer) = &custom_renderer {
                    let info = TreeRowInfo {
                        id: id.clone(),
                        label: label.clone(),
                        icon: icon_name,
                        depth,
                        is_branch,
                        is_expanded,
                        is_selected,
                        is_disabled,
                    };
                    renderer(&info, window, cx)
                } else {
                    let leading_icon = icon_name.map(|name| {
                        Icon::new(name)
                            .size(px(18.))
                            .color_override(icon_color)
                            .mirror_in_rtl(false)
                    });
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .when(rtl, Styled::flex_row_reverse)
                        .items_center()
                        .gap_2()
                        .children(leading_icon)
                        .child(
                            Text::new(label.clone())
                                .role(TypeRole::BodyMedium)
                                .emphasized(is_selected)
                                .color_override(text_color)
                                .max_lines(1),
                        )
                        .into_any_element()
                };

                let feedback_layer = feedback_overlay(
                    feedback.clone(),
                    CornerRole::Full.shape(),
                    direction,
                    interaction,
                    text_color,
                    colors.focus_ring,
                )
                .focus_ring_placement(FocusRingPlacement::Inset);

                let pill = div()
                    .id(row_elem_id)
                    .test_support()
                    .relative()
                    .size_full()
                    .rounded_full()
                    .bg(pill_bg)
                    .text_color(text_color)
                    .flex()
                    .when(rtl, Styled::flex_row_reverse)
                    .items_center()
                    .gap_1()
                    .pl(pl)
                    .pr(pr)
                    .overflow_hidden()
                    .when(!is_disabled, |el| el.cursor(CursorStyle::PointingHand))
                    .child(feedback_layer)
                    .child(chevron_el)
                    .child(body);

                let pill = if !is_disabled {
                    let click_feedback = feedback.clone();
                    let click_state = row_state.clone();
                    let click_id = id.clone();
                    let on_select = row_select.clone();
                    let on_activate = row_activate.clone();
                    let on_toggle = row_toggle.clone();
                    feedback_target(
                        pill.on_click(move |event: &ClickEvent, window, cx| {
                            if click_feedback.borrow().blocks_activation(event) {
                                return;
                            }
                            activate_feedback(event, &click_feedback, window, cx);
                            cx.stop_propagation();
                            let (handled, toggled) = click_state.update(cx, |state, cx| {
                                state.handle_row_click(&click_id, window, cx)
                            });
                            if handled {
                                if let Some(handler) = &on_select {
                                    handler(&click_id, window, cx);
                                }
                                if let Some(handler) = &on_activate {
                                    handler(&click_id, window, cx);
                                }
                                if let (Some(expanded), Some(handler)) = (toggled, &on_toggle) {
                                    handler(&click_id, expanded, window, cx);
                                }
                            }
                        }),
                        feedback,
                        true,
                        None,
                    )
                } else {
                    pill
                };

                div()
                    .w_full()
                    .h(row_height)
                    .px_1p5()
                    .py(px(1.))
                    .child(pill)
                    .into_any_element()
            });

        let natural_height = px((visible_count.max(1) as f32 * f32::from(row_height)
            + CONTAINER_PADDING_Y * 2.0)
            .min(DEFAULT_MAX_HEIGHT));
        let default_label = self
            .accessible_label
            .unwrap_or_else(|| SharedString::from(strings.navigation.as_ref().to_owned()));

        let mut container = apply_corner_shape(
            div()
                .id(self.id.clone())
                .test_support()
                .role(Role::Region)
                .accessibility_id(self.id.to_string())
                .when(!default_label.trim().is_empty(), |el| {
                    el.aria_label(default_label)
                })
                .track_focus(&container_focus)
                .tab_stop(false)
                .relative()
                .w_full()
                .h(natural_height)
                .py(px(CONTAINER_PADDING_Y))
                .bg(colors.container)
                .border_1()
                .border_color(colors.border)
                .overflow_hidden(),
            shape,
            direction,
        )
        .capture_action(move |_: &SelectUp, window, cx| {
            cx.stop_propagation();
            let selected = act_up_state.update(cx, |state, cx| state.step_selection(false, cx));
            if let (Some(id), Some(handler)) = (selected, &act_up_select) {
                handler(&id, window, cx);
            }
        })
        .capture_action(move |_: &SelectDown, window, cx| {
            cx.stop_propagation();
            let selected = act_down_state.update(cx, |state, cx| state.step_selection(true, cx));
            if let (Some(id), Some(handler)) = (selected, &act_down_select) {
                handler(&id, window, cx);
            }
        })
        .capture_action(move |_: &SelectLeft, window, cx| {
            cx.stop_propagation();
            let (selected, toggled) = act_left_state.update(cx, |state, cx| {
                if rtl {
                    state.handle_expand_key(cx)
                } else {
                    state.handle_collapse_key(cx)
                }
            });
            if let (Some(id), Some(handler)) = (selected, &act_left_select) {
                handler(&id, window, cx);
            }
            if let (Some((id, expanded)), Some(handler)) = (toggled, &act_left_toggle) {
                handler(&id, expanded, window, cx);
            }
        })
        .capture_action(move |_: &SelectRight, window, cx| {
            cx.stop_propagation();
            let (selected, toggled) = act_right_state.update(cx, |state, cx| {
                if rtl {
                    state.handle_collapse_key(cx)
                } else {
                    state.handle_expand_key(cx)
                }
            });
            if let (Some(id), Some(handler)) = (selected, &act_right_select) {
                handler(&id, window, cx);
            }
            if let (Some((id, expanded)), Some(handler)) = (toggled, &act_right_toggle) {
                handler(&id, expanded, window, cx);
            }
        })
        .capture_action(move |_: &Confirm, window, cx| {
            cx.stop_propagation();
            let (activated, toggled) =
                act_confirm_state.update(cx, |state, cx| state.handle_activate_key(cx));
            if let (Some(id), Some(handler)) = (activated, &act_confirm_activate) {
                handler(&id, window, cx);
            }
            if let (Some((id, expanded)), Some(handler)) = (toggled, &act_confirm_toggle) {
                handler(&id, expanded, window, cx);
            }
        })
        .capture_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if is_activation_key(event) && event.keystroke.key == "space" {
                cx.stop_propagation();
                window.prevent_default();
                let (activated, toggled) =
                    key_state.update(cx, |state, cx| state.handle_activate_key(cx));
                if let (Some(id), Some(handler)) = (activated, &key_activate) {
                    handler(&id, window, cx);
                }
                if let (Some((id, expanded)), Some(handler)) = (toggled, &key_toggle) {
                    handler(&id, expanded, window, cx);
                }
                return;
            }
            match event.keystroke.key.as_str() {
                "home" => {
                    cx.stop_propagation();
                    let selected = key_state.update(cx, |state, cx| state.jump_selection(true, cx));
                    if let (Some(id), Some(handler)) = (selected, &key_select) {
                        handler(&id, window, cx);
                    }
                }
                "end" => {
                    cx.stop_propagation();
                    let selected =
                        key_state.update(cx, |state, cx| state.jump_selection(false, cx));
                    if let (Some(id), Some(handler)) = (selected, &key_select) {
                        handler(&id, window, cx);
                    }
                }
                _ => {}
            }
        })
        .child(base_tree);

        if self.show_scrollbar {
            container = container.child(interactive_scrollbar(
                (self.id, "scrollbar"),
                Axis::Vertical,
                &scroll_handle,
                self.scrollbar_style,
                self.scrollbar_fade,
            ));
        }

        container.refine_style(&self.style)
    }
}
