use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, ScrollHandle, SharedString, Size, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_base::{Button, TestSupportExt};
use gpui_material_components::{Fab, FabColor, FabSize, Icon, IconName, Menu, MenuItem, Text};
use gpui_material_foundation::{
    ThemeScope, color,
    control_feedback::{
        activate_feedback, feedback_overlay, feedback_target, keyed_focus, ripple_state,
    },
    elevation_shadows, is_activation_key,
};
use gpui_material_theme::{ColorScheme, CornerShape, Direction, Elevation};

use super::{
    FabContent, Invoke, Toolbar, ToolbarAction, ToolbarFab,
    palette::{ActionAppearance, ToolbarPalette, resolve_action_appearance},
    style_button,
};

pub(super) fn overflow_menu_anchor(horizontal: bool) -> Anchor {
    if horizontal {
        Anchor::BottomRight
    } else {
        Anchor::LeftCenter
    }
}

pub(super) fn partition_actions(
    id: &ElementId,
    actions: Vec<ToolbarAction>,
    expanded: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Vec<(ToolbarAction, FocusHandle)>, Vec<ToolbarAction>) {
    let mut visible = Vec::new();
    let mut hidden = Vec::new();
    for action in actions {
        let action_id = ElementId::from((id.clone(), action.id.clone()));
        let handle = keyed_focus(action_id, None, window, cx);
        // Keep the active keyboard target mounted during scroll collapse.
        if expanded || !action.secondary || handle.is_focused(window) {
            visible.push((action, handle));
        } else {
            hidden.push(action);
        }
    }
    (visible, hidden)
}

pub(super) fn render_fab(
    toolbar: &Toolbar,
    fab: ToolbarFab,
    fab_focus: &FocusHandle,
    default_color: FabColor,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let content = match fab.content {
        FabContent::Standard {
            icon,
            label,
            invoke,
        } => {
            let on_activate =
                ThemeScope::bind_action(move |window, cx| invoke(window, cx), window, cx);
            Fab::new((toolbar.id.clone(), "fab"), label, Icon::new(icon))
                .track_focus(fab_focus)
                .color(toolbar.fab_color.unwrap_or(default_color))
                .colors(toolbar.fab_colors)
                .size(if toolbar.expanded {
                    FabSize::Small
                } else {
                    FabSize::Medium
                })
                .on_activate(on_activate)
                .into_any_element()
        }
        FabContent::Custom(content) => content,
    };
    div().flex_none().child(content).into_any_element()
}

pub(super) struct ActionRenderContext<'a> {
    pub(super) id: &'a ElementId,
    pub(super) first_tab: Option<usize>,
    pub(super) action_size: Pixels,
    pub(super) horizontal: bool,
    pub(super) direction: Direction,
    pub(super) palette: ToolbarPalette,
    pub(super) colors: &'a ColorScheme,
}

#[allow(clippy::too_many_arguments)]
fn style_action_button(
    button: Button,
    id: &ElementId,
    focus: &FocusHandle,
    direction: Direction,
    appearance: ActionAppearance,
    ring: Hsla,
    shadow: Hsla,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> (
    Button,
    Rc<std::cell::RefCell<gpui_material_foundation::control_feedback::FeedbackState>>,
) {
    let (styled, feedback) = style_button(
        button,
        id,
        focus,
        CornerShape::Full,
        direction,
        appearance.fill,
        appearance.foreground,
        ring,
        enabled,
        window,
        cx,
    );
    let styled = styled.when_some(appearance.border, |button, border| {
        button.border_1().border_color(border)
    });
    let styled = if should_paint_action_shadow(appearance.elevation, appearance.fill) {
        styled.shadow(elevation_shadows(appearance.elevation.dp(), 1., shadow))
    } else {
        styled
    };
    (styled, feedback)
}

pub(super) fn render_visible_actions(
    ctx: ActionRenderContext<'_>,
    visible: Vec<(ToolbarAction, FocusHandle)>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<(AnyElement, FocusHandle)> {
    let rtl = ctx.direction == Direction::Rtl;
    visible
        .into_iter()
        .enumerate()
        .map(|(index, (action, handle))| {
            let action_id = ElementId::from((ctx.id.clone(), action.id));
            let callback = action.invoke;
            let inline_label = action.show_label && ctx.horizontal && !action.label.is_empty();
            let appearance = resolve_action_appearance(
                action.variant,
                action.tone,
                action.selected,
                action.enabled,
                ctx.palette,
                |role| color(ctx.colors.color(role)),
            );
            let label = action.label;
            let button = Button::new(action_id.clone())
                .track_focus(&handle)
                .tab_stop(ctx.first_tab == Some(index))
                .accessibility_label(label.clone())
                .disabled(!action.enabled)
                .flex_none()
                .rounded_full()
                .when_some(action.selected, |button, selected| {
                    button.aria_toggled(if selected {
                        gpui::accesskit::Toggled::True
                    } else {
                        gpui::accesskit::Toggled::False
                    })
                });
            let button = if inline_label {
                let icon = div()
                    .id((action_id.clone(), "icon"))
                    .test_support()
                    .role(Role::Group)
                    .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                    .size(px(20.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(action.icon.render_labeled());
                let text = div()
                    .id((action_id.clone(), "label"))
                    .test_support()
                    .role(Role::Group)
                    .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                    .flex_none()
                    .child(Text::label_large(label).color_override(appearance.foreground));
                let row = div()
                    .flex()
                    .flex_row()
                    .when(rtl, Styled::flex_row_reverse)
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .child(icon)
                    .child(text);
                button
                    .h(ctx.action_size)
                    .min_w(ctx.action_size)
                    .px(px(16.))
                    .child(row)
            } else {
                button
                    .size(ctx.action_size)
                    .child(action.icon.render_inline())
            };
            let (styled, feedback) = style_action_button(
                button,
                &action_id,
                &handle,
                ctx.direction,
                appearance,
                ctx.palette.ring,
                ctx.palette.shadow,
                action.enabled,
                window,
                cx,
            );
            let styled = if let Some(callback) = callback.filter(|_| action.enabled) {
                let bound: Invoke = Rc::new(ThemeScope::bind_action(
                    move |window, cx| callback(window, cx),
                    window,
                    cx,
                ));
                let click = bound.clone();
                let key = bound.clone();
                let a11y = bound;
                styled
                    .on_click(move |event, window, cx| {
                        if feedback.borrow().blocks_activation(event) {
                            return;
                        }
                        activate_feedback(event, &feedback, window, cx);
                        click(window, cx);
                    })
                    .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                        a11y(window, cx)
                    })
                    .capture_key_down(move |event, window, cx| {
                        if is_activation_key(event) {
                            key(window, cx);
                            cx.stop_propagation();
                        }
                    })
            } else {
                styled
            };
            (styled.into_any_element(), handle)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_overflow_menu(
    id: &ElementId,
    overflow_label: SharedString,
    hidden: Vec<ToolbarAction>,
    overflow_focus: FocusHandle,
    is_tab_stop: bool,
    horizontal: bool,
    direction: Direction,
    action_size: Pixels,
    palette: ToolbarPalette,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, FocusHandle) {
    let entries = hidden
        .into_iter()
        .map(|action| {
            let icon = action.icon;
            let item = MenuItem::new(action.id, action.label)
                .disabled(!action.enabled)
                .tone(action.tone)
                .leading(move || icon.render_overflow());
            let item = if let Some(selected) = action.selected {
                item.checked(selected)
            } else {
                item
            };
            if let Some(invoke) = action.invoke {
                let bound =
                    ThemeScope::bind_action(move |window, cx| invoke(window, cx), window, cx);
                item.on_activate(bound)
            } else {
                item
            }
        })
        .collect::<Vec<_>>();
    let trigger_id = ElementId::from((id.clone(), "overflow"));
    let overflow_feedback = ripple_state(&trigger_id, true, window, cx);
    let overflow_interaction =
        overflow_feedback
            .borrow()
            .interaction(true, &overflow_focus, window);
    let scroll_focus = overflow_focus.clone();
    let menu_label = overflow_label.clone();
    let trigger = move |open, toggle: Invoke| {
        let focus = overflow_focus.clone();
        let accessibility_toggle = toggle.clone();
        let button = Button::new(trigger_id)
            .relative()
            .accessibility_label(overflow_label)
            .aria_expanded(open)
            .track_focus(&overflow_focus)
            .tab_stop(is_tab_stop)
            .size(action_size)
            .rounded_full()
            .bg(palette.surface)
            .text_color(palette.ink)
            .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                focus.focus(window, cx);
                toggle(window, cx);
            })
            .on_a11y_action(
                if open {
                    gpui::AccessibleAction::Collapse
                } else {
                    gpui::AccessibleAction::Expand
                },
                {
                    let focus = overflow_focus.clone();
                    move |_, window, cx| {
                        focus.focus(window, cx);
                        accessibility_toggle(window, cx);
                    }
                },
            )
            .child(Icon::new(IconName::ArrowDropDown).size(px(24.)))
            .child(feedback_overlay(
                overflow_feedback.clone(),
                CornerShape::Full,
                direction,
                overflow_interaction,
                palette.ink,
                palette.ring,
            ));
        feedback_target(button, overflow_feedback, true, Some(overflow_focus)).into_any_element()
    };
    // Menu::render already mirrors logical anchors for RTL; pass the logical LTR anchor directly.
    let anchor = overflow_menu_anchor(horizontal);
    (
        div()
            .flex_none()
            .child(
                Menu::composed((id.clone(), "overflow-menu"), entries, trigger)
                    .accessible_label(menu_label)
                    .anchor(anchor),
            )
            .into_any_element(),
        scroll_focus,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_focused_scroll(
    id: &ElementId,
    strip_children: &[(AnyElement, FocusHandle)],
    first_command: usize,
    first_tab: Option<usize>,
    arranged: bool,
    mirrored: bool,
    toolbar_scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) {
    // Direct child indices include slot and spacer elements. The scroll handle
    // uses their physical order, including the reversal of a horizontal RTL strip.
    let mut children_count = strip_children.len();
    if arranged && children_count > 0 {
        children_count = children_count * 2 + 1;
    }
    let reveal_index = strip_children
        .iter()
        .position(|(_, handle)| handle.contains_focused(window, cx))
        .or_else(|| first_tab.map(|index| first_command + index))
        .map(|index| {
            let index = if arranged { index * 2 + 1 } else { index };
            if mirrored {
                children_count - index - 1
            } else {
                index
            }
        });
    let reveal = window.use_keyed_state((id.clone(), "focused-action"), cx, |_, _| {
        None::<(usize, Size<Pixels>)>
    });
    let target = reveal_index.map(|index| (index, toolbar_scroll.bounds().size));
    reveal.update(cx, |previous, _| {
        if *previous != target {
            if let Some((index, _)) = target {
                toolbar_scroll.scroll_to_item(index);
            }
            *previous = target;
        }
    });
}

fn should_paint_action_shadow(elevation: Elevation, fill: Hsla) -> bool {
    elevation != Elevation::Level0 && fill.a.is_finite() && fill.a > 0.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_shadow_skipped_for_level0_or_transparent_fill() {
        let opaque = gpui::hsla(0.5, 0.5, 0.5, 1.0);
        assert!(should_paint_action_shadow(Elevation::Level1, opaque));
        assert!(!should_paint_action_shadow(Elevation::Level0, opaque));
        assert!(!should_paint_action_shadow(
            Elevation::Level2,
            gpui::transparent_black()
        ));
        assert!(!should_paint_action_shadow(
            Elevation::Level2,
            gpui::hsla(0.5, 0.5, 0.5, f32::NAN)
        ));
    }
}
