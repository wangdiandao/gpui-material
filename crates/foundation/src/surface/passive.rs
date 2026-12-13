use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, IntoElement, ParentElement, Styled, Visibility, canvas, div, prelude::FluentBuilder,
};
use gpui_base::StyledExt;

use super::{PolygonPaint, ResolvedShape, Surface};
use crate::{PaintLayers, Shape};

impl Surface {
    pub(super) fn render_passive(
        self,
        resolved_shape: ResolvedShape,
        polygon_paint: Option<PolygonPaint>,
    ) -> AnyElement {
        let clip_backdrop = self.clip_backdrop;
        if polygon_paint.is_none() && clip_backdrop.is_none() {
            return div()
                .refine_style(&self.style)
                .children(self.children)
                .into_any_element();
        }
        let hidden = self.style.visibility == Some(Visibility::Hidden);
        let alpha = self.style.opacity.unwrap_or(1.).clamp(0., 1.);
        let prepared: Rc<RefCell<Option<Shape>>> = Rc::new(RefCell::new(None));
        let border = polygon_paint.as_ref().and_then(|paint| paint.border);
        let mask_shape = prepared.clone();
        let backdrop_mask_layer = clip_backdrop.map(|backdrop| {
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    if let Some(shape) = mask_shape.borrow().as_ref() {
                        shape.paint_backdrop_mask(bounds, backdrop, window);
                    }
                },
            )
            .absolute()
            .inset_0()
        });
        let body = div()
            .relative()
            .when(clip_backdrop.is_some(), Styled::overflow_hidden)
            .refine_style(&self.style)
            .children(self.children)
            .children(backdrop_mask_layer);
        let prepaint_shape = prepared.clone();
        let mut layers = PaintLayers::new(body).prepaint(move |bounds, _, _| {
            *prepaint_shape.borrow_mut() = resolved_shape.build(bounds);
        });
        if let Some(paint) = polygon_paint
            && !hidden
        {
            let bg_shape = prepared.clone();
            layers = layers.before(move |_, window, _| {
                if let Some(shape) = bg_shape.borrow().as_ref() {
                    shape.paint_shadow(
                        paint.shadow_elevation,
                        paint.shadow_scale,
                        paint.shadow_color.opacity(alpha),
                        window,
                    );
                    shape.paint(paint.background.opacity(alpha), window);
                }
            });
        }
        if let Some((width, color)) = border
            && !hidden
        {
            layers = layers.after(move |_, window, _| {
                if let Some(shape) = prepared.borrow().as_ref() {
                    shape.paint_stroke(width, color.opacity(alpha), window);
                }
            });
        }
        layers.into_any_element()
    }
}
