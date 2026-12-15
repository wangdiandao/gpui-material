use std::{cell::RefCell, rc::Rc};

use gpui::{Bounds, IntoElement, Pixels, Styled, canvas, point, px, size};
use gpui_material_foundation::{
    ContainerSurfaceFeedback, ContainerSurfaceStyle, InteractionFeedback, InteractionState,
    SurfaceBorder, control_feedback::FeedbackState, paint_container_surface,
    sanitize_non_negative_px,
};
use gpui_material_theme::Direction;

use super::style::{ActionLayout, ActionPalette, ActionStyle, ActionVisuals, interpolated_corners};

pub(super) fn inset_feedback_bounds(
    bounds: Bounds<Pixels>,
    inset: Pixels,
) -> Option<Bounds<Pixels>> {
    let inset = sanitize_non_negative_px(inset);
    if inset <= px(0.) {
        return Some(bounds);
    }
    let width = bounds.size.width - inset * 2.;
    let height = bounds.size.height - inset * 2.;
    (width > px(0.) && height > px(0.))
        .then(|| Bounds::new(bounds.origin + point(inset, inset), size(width, height)))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_visual_surface(
    style: ActionStyle,
    layout: ActionLayout,
    direction: Direction,
    scale: f32,
    palette: ActionPalette,
    visuals: ActionVisuals,
    interaction: InteractionState,
    reduced: bool,
    feedback: &Rc<RefCell<FeedbackState>>,
) -> impl IntoElement {
    let mesh = feedback.clone();
    let paint_feedback = feedback.clone();
    let suppress_state_layer = layout.suppress_state_layer.clone();
    canvas(
        move |bounds, window, _| {
            let corners = interpolated_corners(
                bounds,
                style,
                visuals.selection,
                visuals.progress,
                scale,
                &layout,
            );
            let feedback_corners = layout.feedback_shape.unwrap_or(corners);
            if let Some(feedback_bounds) = inset_feedback_bounds(bounds, layout.feedback_inset) {
                mesh.borrow_mut().set_rounded_shape(
                    feedback_bounds,
                    feedback_corners,
                    direction,
                    window,
                );
            } else {
                mesh.borrow_mut().set_shape(None, window);
            }
            corners
                .radii(
                    f32::from(bounds.size.width),
                    f32::from(bounds.size.height),
                    direction,
                )
                .map(px)
        },
        move |bounds, radii, window, cx| {
            let feedback = paint_feedback.borrow();
            let surface_style = ContainerSurfaceStyle {
                radii,
                elevation: visuals.elevation,
                scale,
                shadow: palette.shadow,
                background: palette.background,
                border: (visuals.outline_width > 0.).then_some(SurfaceBorder {
                    width: px(visuals.outline_width),
                    color: palette.outline,
                }),
            };
            let state_layer_opacity = if suppress_state_layer
                .as_ref()
                .is_some_and(|suppress| suppress.get())
            {
                0.
            } else {
                visuals.layer
            };
            let surface_feedback = feedback.shape().map(|shape| ContainerSurfaceFeedback {
                shape,
                feedback: InteractionFeedback::new(interaction, palette.foreground, palette.ring),
                ripple: feedback.ripple(),
                state_layer_opacity: Some(state_layer_opacity),
                now: cx.background_executor().now(),
                reduced_motion: reduced,
            });
            paint_container_surface(bounds, &surface_style, surface_feedback.as_ref(), window);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_feedback_bounds_sanitizes_and_clamps_collapsed_rects() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(100.), px(40.)));
        assert_eq!(inset_feedback_bounds(bounds, px(0.)), Some(bounds));
        assert_eq!(inset_feedback_bounds(bounds, px(-4.)), Some(bounds));
        assert_eq!(inset_feedback_bounds(bounds, px(f32::NAN)), Some(bounds));
        assert_eq!(
            inset_feedback_bounds(bounds, px(f32::INFINITY)),
            Some(bounds)
        );
        assert_eq!(
            inset_feedback_bounds(bounds, px(4.)),
            Some(Bounds::new(point(px(14.), px(24.)), size(px(92.), px(32.))))
        );
        // Collapsing either dimension returns None so the feedback shape clears cleanly.
        assert_eq!(inset_feedback_bounds(bounds, px(20.)), None);
        assert_eq!(inset_feedback_bounds(bounds, px(30.)), None);
    }
}
