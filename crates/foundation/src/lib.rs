//! Material presentation and adapters for GPUI and Base.
#![deny(unsafe_code)]
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

mod root;
mod strings;
mod surface;
mod theme_scope;
mod typography;

pub use root::{
    ContrastPreference, MaterialRoot, ReduceMotionPreference, appearance_from_window,
    contrast_preference, current_contrast, material_theme, observe_system_appearance,
    observe_window_system_appearance, project_base_theme, set_contrast_preference,
    set_material_theme, set_reduce_motion_preference, set_window_material_theme,
    sync_system_contrast, sync_system_reduce_motion, system_appearance, system_contrast,
    window_material_theme,
};
pub use strings::{material_strings, set_material_strings};
pub use surface::{
    ContainerSurfaceFeedback, ContainerSurfaceStyle, Surface, SurfaceBorder, SurfaceFeedback,
    ThemeColorsExt, color, elevation_shadow_pair, elevation_shadows, hsla_to_argb, mix_color,
    paint_container_surface, resolve_color_spec, resolve_edges, sanitize_non_negative_px,
    sanitize_positive_px, scrim_color,
};
pub use theme_scope::{
    ThemeScope, current_base_theme, current_material_strings, current_material_theme,
    current_material_theme_rc,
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
#[doc(hidden)]
pub use motion::clamp_sliding_span;
pub use motion::{
    LoopClock, MotionSample, MotionStatus, OverlayMotion, PresencePhase, RetargetTransition,
    SampledPresence, ScaledOverlay, animate, animate_with_status, is_bounds_visible,
    motion_duration, overlay_presence, sanitize_overlay_scale,
};
pub use shape::{
    PolygonMorph, Shape, ShapeFit, ShapeMorph, ShapeMorphSequence, ShapePolygon,
    apply_corner_shape, apply_scaled_corner_shape,
};

mod input;
mod interaction;
mod overlay;
mod range;

pub use input::{DragCapture, is_activation_key, is_dismiss_key, move_roving_focus};
pub use interaction::{InteractionSource, InteractionTracker, InteractionUpdate};
pub use overlay::{
    EdgeClip, InsetViewport, PaintLayers, Scrim, TooltipSuppressionScope, ZLayer, isolated_scroll,
    logical_anchor, resolve_inset_viewport, suppress_ancestor_tooltips,
};
pub use range::{RangeThumb, range_semantics, value_label};
pub use web_time::Instant;

#[cfg(feature = "test-support")]
pub mod test;
