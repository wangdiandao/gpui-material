//! Material 3 disclosure and pagination controls built on `gpui-base`.

mod accordion;
mod collapsible;
mod pagination;

use std::f32::consts::{FRAC_PI_2, PI};

use gpui::{App, ElementId, Window, radians};
use gpui_material_components::{Icon, IconName};
use gpui_material_foundation::{MotionSample, animate_with_status, current_material_theme};
use gpui_material_theme::{CornerRole, CornerShape, Direction, MotionKind, MotionSpeed};

pub use accordion::{Accordion, AccordionColors, AccordionItem, AccordionMode, AccordionVariant};
pub use collapsible::{Collapsible, CollapsibleColors};
pub use pagination::{Pagination, PaginationColors};

pub(crate) fn disclosure_motion(
    id: impl Into<ElementId>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> MotionSample {
    let theme = current_material_theme(window, cx);
    let spec = theme
        .motion
        .spec(MotionKind::Spatial, MotionSpeed::Fast, cx.reduce_motion());
    animate_with_status(id, if open { 1.0 } else { 0.0 }, spec, window, cx)
}

fn full_fallback_radius() -> f32 {
    CornerRole::Large
        .shape()
        .radii(100.0, 100.0, Direction::Ltr)[0]
}

pub(crate) fn top_only_corners(shape: CornerShape) -> CornerShape {
    match shape {
        CornerShape::Radii([tl, tr, _, _]) => CornerShape::Radii([tl, tr, 0.0, 0.0]),
        CornerShape::Full => {
            let r = full_fallback_radius();
            CornerShape::Radii([r, r, 0.0, 0.0])
        }
    }
}

pub(crate) fn bottom_only_corners(shape: CornerShape) -> CornerShape {
    match shape {
        CornerShape::Radii([_, _, br, bl]) => CornerShape::Radii([0.0, 0.0, br, bl]),
        CornerShape::Full => {
            let r = full_fallback_radius();
            CornerShape::Radii([0.0, 0.0, r, r])
        }
    }
}

pub(crate) fn disclosure_chevron(progress: f32) -> Icon {
    // `ChevronRight` rotated 90 deg points down (collapsed) and rotates 180 deg
    // to point up (expanded), matching Material Symbols `expand_more` -> `expand_less`.
    Icon::new(IconName::ChevronRight)
        .size(gpui::px(20.))
        .rotate(radians(FRAC_PI_2 + PI * progress.clamp(0.0, 1.0)))
}
