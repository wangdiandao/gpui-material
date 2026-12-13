use std::{rc::Rc, time::Duration};

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, ElementId, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, ScrollHandle, SharedString, Size,
    StatefulInteractiveElement, Styled, Window, deferred, div, point, prelude::FluentBuilder, px,
};
use gpui_base::{Dialog, FocusTrapElement, Popup, Positioner, TestSupportExt};
use gpui_material_components::{Icon, IconName, Text};
use gpui_material_foundation::{
    Scrim, Surface, ThemeScope, ZLayer, color,
    control_feedback::{activate_feedback, feedback_overlay, feedback_target, ripple_state},
    current_material_theme_rc, is_activation_key, logical_anchor, suppress_ancestor_tooltips,
};
use gpui_material_theme::{ColorRole, CornerShape, Direction, TypeRole};

use super::{
    super::{SearchScrim, SearchView, SearchViewVariant, length, view::dismiss_search},
    scroll_trigger,
};
use crate::search::{SearchScrollState, SearchState, SearchValue};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_overlay_bar(
    id: ElementId,
    mut view: SearchView,
    collapsed_width: Option<Pixels>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    trigger_content: Option<AnyElement>,
    track_focus: Option<FocusHandle>,
    scroll: Option<Entity<SearchScrollState>>,
    linked_scroll: Option<ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = view.state.clone();
    if state.read(cx).is_animating()
        && state.update(cx, |model, cx| model.sample_animation(window, cx))
        && window.is_visible()
    {
        window.request_animation_frame();
    }
    view.sampled_in_bar = true;
    let model = state.read(cx);
    let focus = track_focus.unwrap_or_else(|| model.trigger.clone());
    let scope = model.scope.clone();
    let visible = model.presented();
    let focused = focus.is_focused(window);
    let progress = model.progress();
    let is_placeholder = model.query.is_empty();
    let label = if is_placeholder {
        view.label.clone()
    } else {
        model.query.clone()
    };
    let theme = current_material_theme_rc(window, cx);
    let direction = theme.layout.direction;
    let default_height = px(theme.layout.density.interactive_size(56.));
    let viewport = window.viewport_size();
    let size_limit = (viewport.width - px(16.)).max(px(1.));
    let width = match (collapsed_width, view.focused_width) {
        (Some(rest), Some(active)) if visible => Some(rest + (active - rest) * progress),
        (_, Some(active)) if focused => Some(active),
        (rest, _) => rest,
    };
    let trigger_id: ElementId = (id.clone(), "search-trigger").into();
    let trigger_group_label = label.clone();
    let pill_shape = view
        .style
        .trigger_shapes
        .and_then(|shapes| shapes.resting)
        .or(view.style.shape)
        .unwrap_or(CornerShape::Full);
    let container_override = view
        .style
        .trigger_colors
        .and_then(|colors| colors.container)
        .or(view.style.container);
    let text_color = view
        .style
        .trigger_colors
        .and_then(|colors| colors.content)
        .or(view.style.content)
        .unwrap_or_else(|| {
            color(theme.colors.color(if is_placeholder {
                ColorRole::OnSurfaceVariant
            } else {
                ColorRole::OnSurface
            }))
        });
    let slot_color = view
        .style
        .trigger_colors
        .and_then(|colors| colors.content)
        .or(view.style.content)
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurfaceVariant)));
    let state_layer_ink = view
        .style
        .trigger_colors
        .and_then(|colors| colors.content)
        .or(view.style.content)
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurface)));
    let focus_ring_color = color(theme.colors.color(ColorRole::Secondary));

    let feedback = ripple_state(&trigger_id, true, window, cx);
    let interaction = feedback.borrow().interaction(true, &focus, window);

    let open = state.clone();
    let trigger_focus = focus.clone();
    let motion = view.motion;
    type TriggerAction = Rc<dyn Fn(&mut Window, &mut App)>;
    let activate_trigger: TriggerAction = Rc::new(ThemeScope::bind_action(
        move |window, cx| {
            trigger_focus.focus(window, cx);
            open.update(cx, |state, cx| {
                state.animate_to(SearchValue::Expanded, motion.expand, window, cx)
            });
        },
        window,
        cx,
    ));
    let on_click_activate = activate_trigger.clone();
    let on_key_activate = activate_trigger.clone();
    let on_a11y_activate = activate_trigger;
    let click_feedback = feedback.clone();
    let key_focus = focus.clone();

    let leading_slot = match leading {
        Some(element) => div()
            .id((id.clone(), "leading"))
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .text_color(slot_color)
            .child(element),
        None => div()
            .id((id.clone(), "leading"))
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .text_color(slot_color)
            .child(Icon::new(IconName::Search).size(px(24.))),
    };

    let center_content = match trigger_content {
        Some(custom) => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .when(direction == Direction::Rtl, Styled::justify_end)
            .child(custom)
            .into_any_element(),
        None => div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .when(direction == Direction::Rtl, Styled::text_right)
            .child(
                Text::new(label.clone())
                    .role(TypeRole::BodyLarge)
                    .color_override(text_color)
                    .truncate_to_container(),
            )
            .into_any_element(),
    };

    let pill = Surface::new(ColorRole::SurfaceContainerHigh)
        .shape(pill_shape)
        .when_some(container_override, Surface::container_color)
        .when_some(view.style.tonal_elevation, Surface::tonal_elevation)
        .when_some(view.style.shadow_elevation, Surface::shadow_elevation)
        .relative()
        .w_full()
        .min_w_0()
        .min_h(default_height)
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(16.))
        .when(direction == Direction::Rtl, Styled::flex_row_reverse)
        .child(leading_slot)
        .child(center_content)
        .children(trailing.map(|element| {
            div()
                .id((id.clone(), "trailing"))
                .test_support()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .text_color(slot_color)
                .child(element)
        }))
        .child(feedback_overlay(
            feedback.clone(),
            pill_shape,
            direction,
            interaction,
            state_layer_ink,
            focus_ring_color,
        ));

    let trigger_button = feedback_target(
        div()
            .id(trigger_id)
            .test_support()
            .role(Role::Button)
            .when(!label.trim().is_empty(), |el| el.aria_label(label))
            .track_focus(&focus)
            .tab_stop(true)
            .cursor_pointer()
            .w_full()
            .min_w_0()
            .on_click(move |event, window, cx| {
                if click_feedback.borrow().blocks_activation(event) {
                    return;
                }
                activate_feedback(event, &click_feedback, window, cx);
                on_click_activate(window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if is_activation_key(event) && key_focus.is_focused(window) {
                    cx.stop_propagation();
                    window.prevent_default();
                    on_key_activate(window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                on_a11y_activate(window, cx);
            })
            .child(pill),
        feedback,
        true,
        Some(focus.clone()),
    );

    let a11y_state = state.clone();
    let a11y_focus = focus.clone();
    let expand_action = if visible {
        AccessibleAction::Collapse
    } else {
        AccessibleAction::Expand
    };
    let on_expand_action = ThemeScope::bind_action(
        move |window, cx| {
            if visible {
                dismiss_search(&a11y_state, motion.collapse, window, cx);
            } else {
                a11y_focus.focus(window, cx);
                a11y_state.update(cx, |state, cx| {
                    state.animate_to(SearchValue::Expanded, motion.expand, window, cx)
                });
            }
        },
        window,
        cx,
    );
    let trigger_group_id = ElementId::from((id.clone(), "search-trigger-group"));
    let trigger = div()
        .id(trigger_group_id)
        .test_support()
        .role(Role::Group)
        .accessibility_id(format!("{id}-trigger"))
        .when(!trigger_group_label.trim().is_empty(), |el| {
            el.aria_label(trigger_group_label)
        })
        .aria_expanded(visible)
        .min_w_0()
        .when_else(
            width.is_some(),
            |group| group.w(width.unwrap().min(size_limit)),
            Styled::w_full,
        )
        .on_a11y_action(expand_action, move |_, window, cx| {
            on_expand_action(window, cx);
        })
        .child(trigger_button);

    if !visible {
        return match scroll {
            Some(scroll) => scroll_trigger(
                id,
                trigger,
                scroll,
                linked_scroll,
                default_height,
                focused,
                window,
                cx,
            ),
            None => trigger.into_any_element(),
        };
    }
    suppress_ancestor_tooltips(window, cx);
    if let Some(scroll) = scroll {
        scroll.update(cx, |scroll, _| {
            scroll.measure(
                linked_scroll.as_ref().map(|handle| -handle.offset().y),
                default_height,
                true,
            );
        });
    }

    match view.variant {
        SearchViewVariant::Docked => render_docked_overlay(
            id, trigger, view, state, scope, direction, viewport, progress, window, cx,
        ),
        SearchViewVariant::FullScreen | SearchViewVariant::FullScreenContained => {
            render_fullscreen_overlay(id, trigger, view, state, scope, progress, window, cx)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_docked_overlay(
    id: ElementId,
    trigger: impl IntoElement,
    view: SearchView,
    state: Entity<SearchState>,
    scope: FocusHandle,
    direction: Direction,
    viewport: Size<Pixels>,
    progress: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let label = view.label.clone();
    let close_label = view.resolved_close_label(window, cx);
    let motion = view.motion;
    let options = view.popup;
    let outside = state.clone();
    let trap = options.trap_focus || options.scrim.is_some();
    let mount = div()
        .id((id.clone(), "docked-search"))
        .role(Role::Dialog)
        .aria_label(label)
        .when(trap, |dock| {
            dock.a11y_synthetic_children(|builder| builder.parent_node().set_modal())
        })
        .track_focus(&scope)
        .occlude()
        .when(
            options.dismiss_on_outside && options.scrim.is_none(),
            |dock| {
                dock.on_mouse_down_out(move |_, window, cx| {
                    dismiss_search(&outside, motion.collapse, window, cx);
                })
            },
        )
        .child(view);
    let content = if trap {
        mount
            .focus_trap((id.clone(), "docked-search-trap"), &scope)
            .into_any_element()
    } else {
        mount.into_any_element()
    };
    let popup = Popup::new(id.clone(), trigger)
        .anchor(logical_anchor(options.logical_anchor, direction))
        .offset(length(options.offset))
        .content(ThemeScope::inherit(content, window, cx));
    div()
        .relative()
        .children(options.scrim.map(|style| {
            let backdrop = backdrop(
                id,
                style,
                close_label,
                progress,
                options.dismiss_on_outside,
                state,
                motion.collapse,
            );
            deferred(
                Positioner::corner(Anchor::TopLeft, point(px(0.), px(0.)))
                    .margin(px(0.))
                    .occlude()
                    .child(
                        div()
                            .relative()
                            .w(viewport.width)
                            .h(viewport.height)
                            .child(ThemeScope::inherit(backdrop, window, cx)),
                    ),
            )
            .with_priority(ZLayer::SEARCH_SCRIM.priority())
        }))
        .child(popup)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_fullscreen_overlay(
    id: ElementId,
    trigger: impl IntoElement,
    view: SearchView,
    state: Entity<SearchState>,
    scope: FocusHandle,
    progress: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let label = view.label.clone();
    let close_label = view.resolved_close_label(window, cx);
    let motion = view.motion;
    let options = view.window;
    let insets = options.insets;
    let exposed = [insets.left, insets.right, insets.top, insets.bottom]
        .into_iter()
        .any(|inset| length(inset) > px(0.));
    let backdrop = backdrop(
        id,
        options.scrim,
        close_label,
        progress,
        options.dismiss_on_outside && exposed,
        state.clone(),
        motion.collapse,
    );
    div()
        .child(trigger)
        .child(
            Dialog::new(cx)
                .accessibility_label(label)
                .focus_handle(scope)
                .close_on_backdrop_press(false)
                .backdrop(ThemeScope::inherit(backdrop, window, cx))
                .on_ok(|_, _, _| false)
                .on_cancel(move |_, window, cx| {
                    if options.dismiss_on_escape {
                        dismiss_search(&state, motion.collapse, window, cx);
                    }
                    false
                })
                .popup(ThemeScope::inherit(view, window, cx)),
        )
        .into_any_element()
}

fn backdrop(
    id: ElementId,
    style: SearchScrim,
    label: SharedString,
    progress: f32,
    dismissible: bool,
    state: Entity<SearchState>,
    duration: Duration,
) -> impl IntoElement {
    let opacity = if style.opacity.is_nan() {
        0.32
    } else {
        style.opacity.clamp(0., 1.)
    };
    Scrim::new((id, "search-scrim"))
        .opacity(opacity * progress)
        .when_some(style.color, Scrim::color)
        .when(dismissible, |scrim| {
            scrim
                .accessibility_label(label)
                .on_click(move |window, cx| {
                    dismiss_search(&state, duration, window, cx);
                })
        })
}
