use gpui::{
    Anchor, AnyElement, App, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, ScrollHandle, SharedString, Size, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_base::{Button, TestSupportExt};
use gpui_material_components::{Fab, FabColor, FabSize, Icon, IconName, Menu, MenuItem, Text};
use gpui_material_foundation::{color, elevation_shadows, logical_anchor};
use gpui_material_theme::{ColorScheme, Direction, Elevation, StateLayer};

use super::{
    FabContent, Invoke, Toolbar, ToolbarAction, ToolbarFab, activate_key, focus_handle,
    palette::{ActionAppearance, ToolbarPalette, resolve_action_appearance},
    style_button,
};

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
        let handle = focus_handle(&action_id, "focus", window, cx);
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
) -> AnyElement {
    let content = match fab.content {
        FabContent::Standard {
            icon,
            label,
            invoke,
        } => Fab::new((toolbar.id.clone(), "fab"), label, Icon::new(icon))
            .track_focus(fab_focus)
            .color(toolbar.fab_color.unwrap_or(default_color))
            .colors(toolbar.fab_colors)
            .size(if toolbar.expanded {
                FabSize::Small
            } else {
                FabSize::Medium
            })
            .on_activate(move |window, cx| invoke(window, cx))
            .into_any_element(),
        FabContent::Custom(content) => content,
    };
    div().flex_none().child(content).into_any_element()
}

pub(super) struct ActionRenderContext<'a> {
    pub(super) id: &'a ElementId,
    pub(super) first_tab: Option<usize>,
    pub(super) action_size: Pixels,
    pub(super) horizontal: bool,
    pub(super) rtl: bool,
    pub(super) palette: ToolbarPalette,
    pub(super) colors: &'a ColorScheme,
}

fn style_action_button(
    button: Button,
    appearance: ActionAppearance,
    ring: Hsla,
    shadow: Hsla,
    enabled: bool,
) -> Button {
    let styled = if let Some(border) = appearance.border {
        let fill = appearance.fill;
        let foreground = appearance.foreground;
        button
            .bg(fill)
            .text_color(foreground)
            .border_1()
            .border_color(border)
            .when(enabled, |button| {
                button
                    .hover(move |style| {
                        style.bg(fill.blend(foreground.opacity(StateLayer::Hover.opacity())))
                    })
                    .active(move |style| {
                        style.bg(fill.blend(foreground.opacity(StateLayer::Pressed.opacity())))
                    })
                    .focus_visible(move |style| style.border_2().border_color(ring))
            })
    } else {
        style_button(
            button,
            appearance.fill,
            appearance.foreground,
            ring,
            enabled,
        )
    };
    if appearance.elevation != Elevation::Level0 {
        styled.shadow(elevation_shadows(appearance.elevation.dp(), 1., shadow))
    } else {
        styled
    }
}

pub(super) fn render_visible_actions(
    ctx: ActionRenderContext<'_>,
    visible: Vec<(ToolbarAction, FocusHandle)>,
) -> Vec<(AnyElement, FocusHandle)> {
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
                })
                .when_some(callback.filter(|_| action.enabled), |button, callback| {
                    let key = callback.clone();
                    let a11y = callback.clone();
                    button
                        .on_click(move |_, window, cx| callback(window, cx))
                        .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                            a11y(window, cx)
                        })
                        .capture_key_down(move |event, window, cx| {
                            activate_key(event, window, cx, &*key)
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
                    .id((action_id, "label"))
                    .test_support()
                    .role(Role::Group)
                    .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                    .flex_none()
                    .child(Text::label_large(label).color_override(appearance.foreground));
                let row = div()
                    .flex()
                    .flex_row()
                    .when(ctx.rtl, Styled::flex_row_reverse)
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
            (
                style_action_button(
                    button,
                    appearance,
                    ctx.palette.ring,
                    ctx.palette.shadow,
                    action.enabled,
                )
                .into_any_element(),
                handle,
            )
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
) -> (AnyElement, FocusHandle) {
    let entries = hidden.into_iter().map(|action| {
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
            item.on_activate(move |window, cx| invoke(window, cx))
        } else {
            item
        }
    });
    let trigger_id = id.clone();
    let scroll_focus = overflow_focus.clone();
    let menu_label = overflow_label.clone();
    let trigger = move |open, toggle: Invoke| {
        let focus = overflow_focus.clone();
        let accessibility_toggle = toggle.clone();
        let button = Button::new((trigger_id, "overflow"))
            .accessibility_label(overflow_label)
            .aria_expanded(open)
            .track_focus(&overflow_focus)
            .tab_stop(is_tab_stop)
            .size(action_size)
            .rounded_full()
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
            .child(Icon::new(IconName::ArrowDropDown).size(px(24.)));
        style_button(button, palette.surface, palette.ink, palette.ring, true).into_any_element()
    };
    let anchor = logical_anchor(
        if horizontal {
            Anchor::BottomRight
        } else {
            Anchor::LeftCenter
        },
        direction,
    );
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
