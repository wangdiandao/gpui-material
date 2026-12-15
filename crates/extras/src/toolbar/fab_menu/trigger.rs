use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder,
    px,
};
use gpui_base::{Button, Popup};
use gpui_material_components::{FabSize, Icon, IconName};
use gpui_material_foundation::{
    ThemeScope, apply_scaled_corner_shape, control_feedback::activate_feedback,
    current_material_strings, elevation_shadows, is_activation_key, mix_color,
    suppress_ancestor_tooltips,
};
use gpui_material_theme::{CornerShape, Direction, Elevation};

use super::{
    Expand, FabMenu, FabMenuTriggerAppearance, Invoke, MenuFocus, MenuState, MenuStyle,
    style_button,
};

pub(super) enum TriggerContent {
    Icon(AnyElement),
    Custom(AnyElement),
}

pub(super) struct TriggerRenderContext<'a> {
    pub(super) id: &'a ElementId,
    pub(super) state: &'a Rc<MenuState>,
    pub(super) focus: &'a MenuFocus,
    pub(super) request: &'a Expand,
    pub(super) visual: TriggerVisual,
    pub(super) style: MenuStyle,
    pub(super) shadow: Hsla,
    pub(super) scale: f32,
    pub(super) visibility_alpha: f32,
    pub(super) open: bool,
    pub(super) interactive: bool,
    pub(super) has_items: bool,
}

#[derive(Clone, Copy)]
pub(super) struct TriggerVisual {
    pub(super) size: f32,
    corners: [f32; 4],
    icon: f32,
    fill: Hsla,
    ink: Hsla,
    elevation: f32,
}

impl TriggerVisual {
    fn at(self, appearance: FabMenuTriggerAppearance, cap: f32, direction: Direction) -> Self {
        let dimension = |value: Option<Pixels>, default| {
            value
                .map(f32::from)
                .filter(|value| value.is_finite() && *value > 0.)
                .unwrap_or(default)
        };
        let size = dimension(appearance.size, self.size).min(cap);
        Self {
            size,
            corners: appearance
                .shape
                .unwrap_or(CornerShape::Radii(self.corners))
                .radii(size, size, direction),
            icon: dimension(appearance.icon_size, self.icon).min(size),
            fill: appearance.container_color.unwrap_or(self.fill),
            ink: appearance.content_color.unwrap_or(self.ink),
            elevation: appearance.elevation.map_or(self.elevation, Elevation::dp),
        }
    }

    fn interpolate(self, end: Self, fraction: f32) -> Self {
        let mix = |a, b| a + (b - a) * fraction;
        Self {
            size: mix(self.size, end.size),
            corners: std::array::from_fn(|index| mix(self.corners[index], end.corners[index])),
            icon: mix(self.icon, end.icon),
            fill: mix_color(self.fill, end.fill, fraction),
            ink: mix_color(self.ink, end.ink, fraction),
            elevation: mix(self.elevation, end.elevation),
        }
    }

    fn decorate<E: Styled + ParentElement>(
        self,
        element: E,
        scale: f32,
        shadow: Hsla,
        content: AnyElement,
    ) -> E {
        let decorated = apply_scaled_corner_shape(
            element
                .size(px(self.size * scale))
                .flex_none()
                .flex()
                .justify_center()
                .items_center(),
            CornerShape::Radii(self.corners),
            scale,
            Direction::Ltr,
        );
        let decorated = if should_paint_trigger_shadow(self.fill, self.elevation) {
            decorated.shadow(elevation_shadows(self.elevation * scale, scale, shadow))
        } else {
            decorated
        };
        decorated.child(content)
    }
}

pub(super) fn icon_content(icon: AnyElement, side: Pixels) -> gpui::Div {
    div()
        .size(side)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .text_size(side)
        .line_height(side)
        .child(icon)
}

pub(super) fn decorative_content(id: ElementId, content: impl IntoElement) -> impl IntoElement {
    div()
        .id(id)
        .role(Role::Group)
        .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
        .min_w_0()
        .max_w_full()
        .overflow_hidden()
        .child(content)
}

impl FabMenu {
    pub(super) fn trigger_visual(
        &self,
        palette: (Hsla, Hsla, Hsla, Hsla),
        cap: f32,
        reveal: f32,
        direction: Direction,
    ) -> TriggerVisual {
        let (fill, ink, strong_fill, strong_ink) = palette;
        let (initial_size, initial_radius, initial_icon) = match self.size {
            FabSize::Small => (56., 16., 24.),
            FabSize::Medium => (80., 20., 28.),
            FabSize::Large => (96., 28., 36.),
        };
        let collapsed = TriggerVisual {
            size: initial_size,
            corners: [initial_radius; 4],
            icon: initial_icon,
            fill,
            ink,
            elevation: Elevation::Level3.dp(),
        }
        .at(self.trigger_style.collapsed, cap, direction);
        let expanded = TriggerVisual {
            size: 56.,
            corners: [28.; 4],
            icon: 20.,
            fill: strong_fill,
            ink: strong_ink,
            elevation: Elevation::Level3.dp(),
        }
        .at(self.trigger_style.expanded, cap, direction);
        collapsed.interpolate(expanded, reveal)
    }

    pub(super) fn render_trigger_layer(
        &mut self,
        ctx: &TriggerRenderContext<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let content = if ctx.open {
            self.close_content.take()
        } else {
            self.open_content.take()
        };
        let icon_size = px(ctx.visual.icon * ctx.scale);
        let content = match content {
            Some(TriggerContent::Custom(content)) => content,
            Some(TriggerContent::Icon(icon)) => icon_content(icon, icon_size).into_any_element(),
            None => Icon::new(if ctx.open { IconName::Close } else { self.icon })
                .size(icon_size)
                .into_any_element(),
        };
        let content = decorative_content((ctx.id.clone(), "trigger-content").into(), content)
            .into_any_element();
        if !ctx.interactive {
            return ctx
                .visual
                .decorate(
                    div().bg(ctx.visual.fill).text_color(ctx.visual.ink),
                    ctx.scale,
                    ctx.shadow,
                    content,
                )
                .opacity(ctx.visibility_alpha)
                .into_any_element();
        }
        let activate: Invoke = {
            let state = ctx.state.clone();
            let request = ctx.request.clone();
            Rc::new(ThemeScope::bind_action(
                move |window: &mut Window, cx: &mut App| request(!state.open.get(), window, cx),
                window,
                cx,
            ))
        };
        let accessibility = activate.clone();
        let request_accessibility = ctx.request.clone();
        let keyboard = activate.clone();
        let open = ctx.open;
        let trigger_id = ElementId::from((ctx.id.clone(), "trigger"));
        let trigger = Button::new(trigger_id.clone())
            .track_focus(&ctx.focus.trigger)
            .accessibility_label(if open {
                self.close_label.clone().unwrap_or_else(|| {
                    SharedString::from(current_material_strings(window, cx).close_actions.clone())
                })
            } else {
                self.open_label.clone()
            })
            .aria_expanded(open)
            .disabled(!ctx.has_items);
        let scaled_corners =
            CornerShape::Radii(ctx.visual.corners.map(|radius| radius * ctx.scale));
        let (trigger, feedback) = style_button(
            trigger,
            &trigger_id,
            &ctx.focus.trigger,
            scaled_corners,
            Direction::Ltr,
            ctx.visual.fill,
            ctx.visual.ink,
            ctx.style.ring,
            ctx.has_items,
            window,
            cx,
        );
        let trigger = trigger.when(ctx.has_items, |trigger| {
            trigger
                .on_click(move |event, window, cx| {
                    if feedback.borrow().blocks_activation(event) {
                        return;
                    }
                    activate_feedback(event, &feedback, window, cx);
                    activate(window, cx);
                })
                .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                    accessibility(window, cx)
                })
                .on_a11y_action(
                    if open {
                        gpui::AccessibleAction::Collapse
                    } else {
                        gpui::AccessibleAction::Expand
                    },
                    move |_, window, cx| request_accessibility(!open, window, cx),
                )
                .capture_key_down(move |event, window, cx| {
                    if is_activation_key(event) {
                        keyboard(window, cx);
                        cx.stop_propagation();
                    }
                })
        });
        let trigger = ctx
            .visual
            .decorate(trigger, ctx.scale, ctx.shadow, content)
            .opacity(ctx.visibility_alpha);
        let measure_trigger = ctx.state.clone();
        let trigger = div().relative().child(trigger).child(
            canvas(
                move |bounds, _, _| measure_trigger.trigger_bounds.set(bounds),
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );
        let mut popup = Popup::new((ctx.id.clone(), "popup"), trigger)
            .anchor(ctx.style.anchor)
            .offset(px(8.));
        if open {
            suppress_ancestor_tooltips(window, cx);
            let outside = ctx.request.clone();
            let exclude_trigger = ctx.state.clone();
            let record_bounds = ctx.state.clone();
            let panel = div()
                .id((ctx.id.clone(), "panel"))
                .occlude()
                .on_mouse_down_out(move |event, window, cx| {
                    if !exclude_trigger
                        .trigger_bounds
                        .get()
                        .contains(&event.position)
                    {
                        outside(false, window, cx);
                    }
                })
                .child(self.render_actions(
                    &ctx.focus.handles,
                    ctx.state,
                    ctx.request,
                    ctx.style,
                    window,
                    cx,
                ));
            popup = popup
                .on_position(move |position, _| record_bounds.bounds.set(position.bounds))
                .content(ThemeScope::inherit(panel, window, cx));
        }
        popup.into_any_element()
    }
}

fn should_paint_trigger_shadow(fill: Hsla, elevation: f32) -> bool {
    fill.a.is_finite() && fill.a > 0. && elevation.is_finite() && elevation > 0.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigger_shadow_requires_visible_fill_and_positive_elevation() {
        let opaque = gpui::hsla(0.4, 0.6, 0.5, 1.0);
        assert!(should_paint_trigger_shadow(opaque, Elevation::Level3.dp()));
        assert!(!should_paint_trigger_shadow(
            gpui::transparent_black(),
            Elevation::Level3.dp()
        ));
        assert!(!should_paint_trigger_shadow(
            gpui::hsla(0.4, 0.6, 0.5, f32::NAN),
            Elevation::Level3.dp()
        ));
        assert!(!should_paint_trigger_shadow(opaque, 0.));
    }
}
