use std::{cell::RefCell, rc::Rc};

use gpui::{IntoElement, Styled, canvas, px};
use gpui_material_foundation::{
    ContainerSurfaceFeedback, ContainerSurfaceStyle, InteractionFeedback, InteractionState,
    SurfaceBorder, control_feedback::FeedbackState, paint_container_surface,
};
use gpui_material_theme::Direction;

use super::style::{ActionLayout, ActionPalette, ActionStyle, ActionVisuals, interpolated_corners};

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
    canvas(
        move |bounds, window, _| {
            let corners = interpolated_corners(
                bounds,
                style,
                visuals.selection,
                visuals.progress,
                scale,
                layout,
            );
            mesh.borrow_mut()
                .set_rounded_shape(bounds, corners, direction, window);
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
            let surface_feedback = feedback.shape().map(|shape| ContainerSurfaceFeedback {
                shape,
                feedback: InteractionFeedback::new(interaction, palette.foreground, palette.ring),
                ripple: feedback.ripple(),
                state_layer_opacity: Some(visuals.layer),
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
