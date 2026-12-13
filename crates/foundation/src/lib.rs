//! Material presentation and adapters for GPUI and Base.
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

mod root;
mod strings;
mod surface;
mod theme_scope;
mod typography;

pub use root::{
    MaterialRoot, ReduceMotionPreference, appearance_from_window, material_theme,
    observe_system_appearance, observe_window_system_appearance, project_base_theme,
    set_material_theme, set_reduce_motion_preference, set_window_material_theme,
    sync_system_reduce_motion, system_appearance, window_material_theme,
};
pub use strings::{material_strings, set_material_strings};
pub use surface::{
    Surface, SurfaceBorder, SurfaceFeedback, color, elevation_shadow_pair, elevation_shadows,
    resolve_color_spec, resolve_edges, scrim_color,
};
pub use theme_scope::{
    ThemeScope, current_base_theme, current_material_strings, current_material_theme,
};
#[doc(hidden)]
pub use typography::font_cache_revision;
pub use typography::{
    ShapedText, font_for_style, font_for_style_with_family, monospace_font_family, shape_text,
    shape_text_with_family, text_style, text_style_with_family, wrapped_text,
    wrapped_text_with_family,
};

pub mod control_feedback;
mod feedback;
mod motion;
mod shape;

pub use feedback::{
    FOCUS_RING_OUTER_OFFSET, FOCUS_RING_WIDTH, FocusRingPlacement, InteractionFeedback,
    InteractionState, Ripple,
};
pub use gpui_material_theme::{AppearanceMode, MaterialShape, MaterialStrings};
pub use motion::{
    LoopClock, MotionSample, MotionStatus, OverlayMotion, RetargetTransition, ScaledOverlay,
    animate, animate_with_status, is_bounds_visible, motion_duration, sanitize_overlay_scale,
};
pub use shape::{PolygonMorph, Shape, ShapeFit, ShapeMorph, ShapeMorphSequence, ShapePolygon};

mod input;
mod interaction;
mod overlay;
mod range;

pub use input::{DragCapture, move_roving_focus};
pub use interaction::{InteractionSource, InteractionTracker, InteractionUpdate};
pub use overlay::{
    EdgeClip, PaintLayers, Scrim, TooltipSuppressionScope, isolated_scroll, logical_anchor,
    suppress_ancestor_tooltips,
};
pub use range::{RangeThumb, range_semantics, value_label};
pub use web_time::Instant;

#[cfg(feature = "test-support")]
pub mod test;
