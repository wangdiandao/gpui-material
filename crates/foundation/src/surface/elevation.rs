use gpui::{BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Rgba, Window, px, quad};
use gpui_material_theme::{
    Argb, ColorRole, ColorScheme, ColorSpec, Direction, LogicalEdges, MaterialTheme,
};
use web_time::Instant;

use crate::{InteractionFeedback, Ripple, Shape, SurfaceBorder};

/// Converts Material's packed sRGB color and preserves its alpha channel.
pub fn color(argb: Argb) -> Hsla {
    let [a, r, g, b] = argb.channels().map(|channel| f32::from(channel) / 255.);
    Rgba { r, g, b, a }.into()
}

/// Converts a GPUI [`Hsla`] color into a packed Material [`Argb`] value.
pub fn hsla_to_argb(hsla: Hsla) -> Argb {
    let rgba = Rgba::from(hsla);
    let channel = |v: f32| {
        if v.is_finite() {
            (v.clamp(0.0, 1.0) * 255.0).round() as u8
        } else {
            0
        }
    };
    Argb::from_rgba(
        channel(rgba.r),
        channel(rgba.g),
        channel(rgba.b),
        channel(rgba.a),
    )
}

/// Linearly interpolates between `base` and `target` in sRGB/RGBA space by `t` (`0.0..=1.0`).
///
/// Non-finite or `<= 0.0` fractions return `base`; `>= 1.0` returns `target`.
pub fn mix_color(base: Hsla, target: Hsla, t: f32) -> Hsla {
    if !t.is_finite() || t <= 0. {
        return base;
    }
    if t >= 1. {
        return target;
    }
    let from = Rgba::from(base);
    let to = Rgba::from(target);
    let mix = |a, b| a + (b - a) * t;
    Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: mix(from.a, to.a),
    }
    .into()
}

/// Sanitizes a logical pixel length, returning `px(0.)` for negative or non-finite values.
pub fn sanitize_non_negative_px(value: Pixels) -> Pixels {
    let raw = f32::from(value);
    if raw.is_finite() && raw > 0. {
        value
    } else {
        px(0.)
    }
}

/// Sanitizes a strictly positive logical pixel length, returning `None` for zero,
/// negative, or non-finite values.
pub fn sanitize_positive_px(value: Pixels) -> Option<Pixels> {
    let raw = f32::from(value);
    (raw.is_finite() && raw > 0.).then_some(value)
}

/// Convenience extension for resolving Material [`ColorRole`]s directly to GPUI [`Hsla`].
pub trait ThemeColorsExt {
    /// Resolves `role` from this theme or color scheme as GPUI [`Hsla`].
    fn hsla(&self, role: ColorRole) -> Hsla;
}

impl ThemeColorsExt for MaterialTheme {
    fn hsla(&self, role: ColorRole) -> Hsla {
        color(self.colors.color(role))
    }
}

impl ThemeColorsExt for ColorScheme {
    fn hsla(&self, role: ColorRole) -> Hsla {
        color(self.color(role))
    }
}

/// Resolves a [`ColorSpec`] against `theme` and converts it to GPUI [`Hsla`].
pub fn resolve_color_spec(spec: ColorSpec, theme: &MaterialTheme) -> Hsla {
    color(spec.resolve(&theme.colors))
}

/// Resolves sanitized [`LogicalEdges`] into physical GPUI [`Edges<Pixels>`] for `direction`.
pub fn resolve_edges(edges: LogicalEdges, direction: Direction) -> Edges<Pixels> {
    let [top, right, bottom, left] = edges.resolve(direction);
    Edges {
        top: px(top),
        right: px(right),
        bottom: px(bottom),
        left: px(left),
    }
}

/// Resolves the Material scrim color for an overlay that owns dismissal and focus.
pub fn scrim_color(theme: &MaterialTheme, opacity: f32) -> Hsla {
    let clamped = if opacity.is_nan() {
        0.
    } else {
        opacity.clamp(0., 1.)
    };
    color(theme.colors.color(ColorRole::Scrim)).opacity(clamped)
}

pub(crate) fn has_visible_alpha(alpha: f32) -> bool {
    alpha.is_finite() && alpha > 0.
}

fn is_valid_elevation_shadow(elevation: f32, scale: f32, shadow: Hsla) -> bool {
    let dp = elevation * scale;
    dp.is_finite() && dp > 0. && scale.is_finite() && scale > 0. && has_visible_alpha(shadow.a)
}

/// Stack-allocated two-layer desktop shadow projection for custom canvas painters.
pub fn elevation_shadow_pair(
    elevation: f32,
    scale: f32,
    shadow: Hsla,
) -> Option<[gpui::BoxShadow; 2]> {
    if !is_valid_elevation_shadow(elevation, scale, shadow) {
        return None;
    }
    let dp = elevation * scale;
    Some([
        gpui_base::box_shadow(0., dp * 0.4, dp, 0., shadow.opacity(0.18)),
        gpui_base::box_shadow(0., scale, dp * 0.5, 0., shadow.opacity(0.13)),
    ])
}

/// Desktop shadow projection shared by surfaces and custom-painted controls.
/// `elevation` is in Material logical units; `scale` follows the component geometry.
/// Compose delegates shadows to its platform renderer; GPUI uses these two layers.
pub fn elevation_shadows(elevation: f32, scale: f32, shadow: Hsla) -> Vec<gpui::BoxShadow> {
    elevation_shadow_pair(elevation, scale, shadow).map_or_else(Vec::new, Vec::from)
}

/// Visual parameters for painting a rounded Material container surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContainerSurfaceStyle {
    /// Physical corner radii in CSS clock order `[top_left, top_right, bottom_right, bottom_left]`.
    pub radii: [Pixels; 4],
    /// Shadow elevation in Material logical pixels (`0.0` disables shadows).
    pub elevation: f32,
    /// Geometry scale multiplier applied to shadow offset and blur radius (typically `1.0`).
    pub scale: f32,
    /// Shadow pigment color (typically [`ColorRole::Shadow`]).
    pub shadow: Hsla,
    /// Container background fill color.
    pub background: Hsla,
    /// Optional border stroke around the container.
    pub border: Option<SurfaceBorder>,
}

/// Optional Material interaction feedback painted on top of a container surface.
pub struct ContainerSurfaceFeedback<'a> {
    /// Prepared feedback geometry matching the container bounds.
    pub shape: &'a Shape,
    /// Interaction feedback colors and focus ring policy.
    pub feedback: InteractionFeedback,
    /// Active ripple animation, if any.
    pub ripple: Option<&'a Ripple>,
    /// Optional explicit state-layer opacity from a caller-owned motion channel.
    /// When `None`, derives opacity from `feedback`'s interaction state.
    pub state_layer_opacity: Option<f32>,
    /// Current animation timestamp (e.g. `cx.background_executor().now()`).
    pub now: Instant,
    /// Whether reduced motion is active.
    pub reduced_motion: bool,
}

pub(crate) fn should_paint_container_shadows(style: &ContainerSurfaceStyle) -> bool {
    has_visible_alpha(style.background.a)
        && is_valid_elevation_shadow(style.elevation, style.scale, style.shadow)
}

/// Paints elevation drop shadows, container fill, optional border stroke, and optional
/// [`InteractionFeedback`] for a rounded Material container surface.
pub fn paint_container_surface(
    bounds: Bounds<Pixels>,
    style: &ContainerSurfaceStyle,
    feedback: Option<&ContainerSurfaceFeedback<'_>>,
    window: &mut Window,
) {
    let [top_left, top_right, bottom_right, bottom_left] = style.radii;
    let corners = Corners {
        top_left,
        top_right,
        bottom_left,
        bottom_right,
    };
    if should_paint_container_shadows(style)
        && let Some(shadows) = elevation_shadow_pair(style.elevation, style.scale, style.shadow)
    {
        window.paint_drop_shadows(bounds, corners, &shadows);
    }
    let (border_width, border_color, border_visible) = resolve_container_border(style.border);
    let background_visible = has_visible_alpha(style.background.a);
    // A zero-width outline is still visible through antialiasing on some
    // backends if its pigment is opaque.
    if background_visible || border_visible {
        let fill = if background_visible {
            style.background
        } else {
            gpui::transparent_black()
        };
        window.paint_quad(quad(
            bounds,
            corners,
            fill,
            border_width,
            border_color,
            BorderStyle::Solid,
        ));
    }
    if let Some(fb) = feedback {
        match fb.state_layer_opacity {
            Some(opacity) => fb.feedback.paint_with_opacity(
                fb.shape,
                fb.ripple,
                opacity,
                fb.now,
                fb.reduced_motion,
                window,
            ),
            None => fb
                .feedback
                .paint(fb.shape, fb.ripple, fb.now, fb.reduced_motion, window),
        }
    }
}

fn resolve_container_border(border: Option<SurfaceBorder>) -> (Pixels, Hsla, bool) {
    border.map_or((px(0.), gpui::transparent_black(), false), |border| {
        let width = sanitize_non_negative_px(border.width);
        let visible = width > px(0.) && has_visible_alpha(border.color.a);
        let color = if visible {
            border.color
        } else {
            gpui::transparent_black()
        };
        (width, color, visible)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_material_theme::{Appearance, ColorScheme};

    #[test]
    fn elevation_shadow_pair_rejects_non_positive_and_non_finite() {
        let shadow = color(Argb::from_rgb(0, 0, 0));
        for (elev, scale) in [
            (0., 1.),
            (-2., 1.),
            (3., 0.),
            (3., -1.),
            (f32::NAN, 1.),
            (3., f32::INFINITY),
        ] {
            assert!(elevation_shadow_pair(elev, scale, shadow).is_none());
            assert!(elevation_shadows(elev, scale, shadow).is_empty());
        }
        for invalid_alpha in [0., -0., -0.25, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut invalid_shadow = shadow;
            invalid_shadow.a = invalid_alpha;
            assert!(elevation_shadow_pair(6., 1., invalid_shadow).is_none());
            assert!(elevation_shadows(6., 1., invalid_shadow).is_empty());
        }
        let pair = elevation_shadow_pair(6., 1., shadow).unwrap();
        assert_eq!(pair.len(), 2);
        assert_eq!(elevation_shadows(6., 1., shadow).len(), 2);

        let translucent_shadow = shadow.opacity(0.5);
        assert_eq!(
            elevation_shadow_pair(6., 1., translucent_shadow)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn should_paint_container_shadows_requires_visible_background_and_valid_shadow() {
        let shadow = color(Argb::from_rgb(0, 0, 0));
        let opaque = color(Argb::from_rgb(255, 255, 255));
        let base_style = ContainerSurfaceStyle {
            radii: [px(8.); 4],
            elevation: 6.,
            scale: 1.,
            shadow,
            background: opaque,
            border: Some(SurfaceBorder {
                width: px(1.),
                color: opaque,
            }),
        };

        assert!(should_paint_container_shadows(&base_style));

        let translucent = ContainerSurfaceStyle {
            background: opaque.opacity(0.35),
            ..base_style
        };
        assert!(should_paint_container_shadows(&translucent));

        for alpha in [0., -0., -0.1, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut bg = opaque;
            bg.a = alpha;
            let transparent_style = ContainerSurfaceStyle {
                background: bg,
                ..base_style
            };
            assert!(
                !should_paint_container_shadows(&transparent_style),
                "expected no container shadows for background.a = {alpha:?}"
            );
        }

        let transparent_shadow = ContainerSurfaceStyle {
            shadow: gpui::transparent_black(),
            ..base_style
        };
        assert!(!should_paint_container_shadows(&transparent_shadow));

        let zero_elevation = ContainerSurfaceStyle {
            elevation: 0.,
            ..base_style
        };
        assert!(!should_paint_container_shadows(&zero_elevation));
    }

    #[test]
    fn scrim_color_clamps_opacity_and_handles_nan() {
        let theme = MaterialTheme::baseline(Appearance::Light);
        assert_eq!(scrim_color(&theme, -0.5).a, 0.);
        assert_eq!(scrim_color(&theme, f32::NAN).a, 0.);
        assert!((scrim_color(&theme, 0.32).a - 0.32).abs() < 1e-4);
        assert_eq!(scrim_color(&theme, 2.0).a, 1.);
    }

    #[test]
    fn resolve_edges_and_color_spec_respect_direction_and_theme() {
        let edges = LogicalEdges::new(4., 8., 12., 16.);
        let ltr = resolve_edges(edges, Direction::Ltr);
        assert_eq!(
            (ltr.top, ltr.right, ltr.bottom, ltr.left),
            (px(4.), px(8.), px(12.), px(16.))
        );
        let rtl = resolve_edges(edges, Direction::Rtl);
        assert_eq!(
            (rtl.top, rtl.right, rtl.bottom, rtl.left),
            (px(4.), px(16.), px(12.), px(8.))
        );

        let theme = MaterialTheme::baseline(Appearance::Dark);
        let expected = color(ColorScheme::baseline(Appearance::Dark).color(ColorRole::Primary));
        assert_eq!(
            resolve_color_spec(ColorSpec::Role(ColorRole::Primary), &theme),
            expected
        );
        let custom = Argb::from_rgb(10, 20, 30);
        assert_eq!(
            resolve_color_spec(ColorSpec::Custom(custom), &theme),
            color(custom)
        );
    }

    #[test]
    fn hsla_to_argb_round_trips_srgb_and_alpha_channels() {
        for argb in [
            Argb::from_rgba(0, 0, 0, 0),
            Argb::from_rgba(255, 255, 255, 255),
            Argb::from_rgba(103, 80, 164, 255),
            Argb::from_rgba(29, 27, 32, 128),
            Argb::from_rgba(12, 200, 77, 42),
        ] {
            let hsla = color(argb);
            assert_eq!(hsla_to_argb(hsla), argb);
        }
    }

    #[test]
    fn mix_color_interpolates_rgba_and_clamps_out_of_range_and_nan() {
        let red = color(Argb::from_rgba(200, 0, 0, 255));
        let blue = color(Argb::from_rgba(0, 0, 100, 55));

        assert_eq!(mix_color(red, blue, 0.0), red);
        assert_eq!(mix_color(red, blue, -0.5), red);
        assert_eq!(mix_color(red, blue, f32::NAN), red);
        assert_eq!(mix_color(red, blue, 1.0), blue);
        assert_eq!(mix_color(red, blue, 2.0), blue);

        let mid = hsla_to_argb(mix_color(red, blue, 0.5));
        assert_eq!(mid, Argb::from_rgba(100, 0, 50, 155));
    }

    #[test]
    fn sanitize_px_helpers_clamp_non_finite_zero_and_negative_values() {
        assert_eq!(sanitize_non_negative_px(px(12.5)), px(12.5));
        assert_eq!(sanitize_non_negative_px(px(0.)), px(0.));
        assert_eq!(sanitize_non_negative_px(px(-0.)), px(0.));
        assert_eq!(sanitize_non_negative_px(px(-4.)), px(0.));
        assert_eq!(sanitize_non_negative_px(px(f32::NAN)), px(0.));
        assert_eq!(sanitize_non_negative_px(px(f32::INFINITY)), px(0.));
        assert_eq!(sanitize_non_negative_px(px(f32::NEG_INFINITY)), px(0.));

        assert_eq!(sanitize_positive_px(px(12.5)), Some(px(12.5)));
        assert_eq!(sanitize_positive_px(px(0.)), None);
        assert_eq!(sanitize_positive_px(px(-0.)), None);
        assert_eq!(sanitize_positive_px(px(-4.)), None);
        assert_eq!(sanitize_positive_px(px(f32::NAN)), None);
        assert_eq!(sanitize_positive_px(px(f32::INFINITY)), None);
    }

    #[test]
    fn theme_colors_ext_matches_color_helper() {
        let theme = MaterialTheme::baseline(Appearance::Light);
        assert_eq!(
            theme.hsla(ColorRole::Primary),
            color(theme.colors.color(ColorRole::Primary))
        );
        assert_eq!(
            theme.colors.hsla(ColorRole::SurfaceContainerHigh),
            color(theme.colors.color(ColorRole::SurfaceContainerHigh))
        );
    }

    #[test]
    fn resolve_container_border_preserves_transparent_border_width_and_sanitizes_color() {
        let opaque = color(Argb::from_rgb(10, 20, 30));
        assert_eq!(
            resolve_container_border(Some(SurfaceBorder {
                width: px(1.),
                color: gpui::transparent_black(),
            })),
            (px(1.), gpui::transparent_black(), false)
        );
        assert_eq!(
            resolve_container_border(Some(SurfaceBorder {
                width: px(1.),
                color: gpui::hsla(0.5, 0.5, 0.5, f32::NAN),
            })),
            (px(1.), gpui::transparent_black(), false)
        );
        assert_eq!(
            resolve_container_border(Some(SurfaceBorder {
                width: px(0.),
                color: opaque,
            })),
            (px(0.), gpui::transparent_black(), false)
        );
        assert_eq!(
            resolve_container_border(Some(SurfaceBorder {
                width: px(1.5),
                color: opaque,
            })),
            (px(1.5), opaque, true)
        );
    }
}
