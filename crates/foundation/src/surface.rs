mod control;
mod elevation;
mod passive;

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, Hsla, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, StyleRefinement, Styled, Window, px,
};
use gpui_material_theme::{ColorRole, CornerShape, Direction, Elevation, MaterialTheme};

use crate::{
    InteractionSource, Shape, ShapeFit, ShapePolygon, apply_corner_shape, current_material_theme,
};

pub(crate) use elevation::has_visible_alpha;
pub use elevation::{
    ContainerSurfaceFeedback, ContainerSurfaceStyle, ThemeColorsExt, color, elevation_shadow_pair,
    elevation_shadows, hsla_to_argb, mix_color, paint_container_surface, resolve_color_spec,
    resolve_edges, sanitize_non_negative_px, sanitize_positive_px, scrim_color,
};

/// An outline in logical pixels, drawn around the surface's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceBorder {
    /// Stroke width in logical pixels.
    pub width: Pixels,
    /// Stroke color in HSLA.
    pub color: Hsla,
}

/// Customizes the Material feedback painted by one interactive surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceFeedback {
    /// Whether to paint hover, focus, and pressed state-layer tints (defaults to `true`).
    pub state_layer: bool,
    /// Whether to paint pointer-originated ink ripples on press (defaults to `true`).
    pub ripple: bool,
    /// Whether to paint a Material keyboard focus ring (defaults to `true`).
    pub focus_ring: bool,
    /// Optional explicit ink color for state layers and ripples; defaults to the resolved content color.
    pub ink: Option<Hsla>,
    /// Optional explicit focus ring color; defaults to the theme's secondary/focus token.
    pub focus_color: Option<Hsla>,
}

impl Default for SurfaceFeedback {
    fn default() -> Self {
        Self {
            state_layer: true,
            ripple: true,
            focus_ring: true,
            ink: None,
            focus_color: None,
        }
    }
}

#[derive(Clone, Copy)]
enum SurfaceAction {
    Activate,
    Select(bool),
    Check(bool),
}

type Activate = Rc<dyn Fn(&mut Window, &mut App)>;

struct Control {
    id: ElementId,
    label: SharedString,
    action: SurfaceAction,
    activate: Option<Activate>,
}

/// A passive Material background or an interactive surface with arbitrary children.
#[derive(IntoElement)]
pub struct Surface {
    style: StyleRefinement,
    children: Vec<AnyElement>,
    role: ColorRole,
    container_color: Option<Hsla>,
    content_color: Option<Hsla>,
    inherit_content_color: bool,
    shape: Option<CornerShape>,
    polygon: Option<ShapePolygon>,
    shape_fit: ShapeFit,
    shape_rotation: f32,
    clip_backdrop: Option<Hsla>,
    shape_hit_test: Option<bool>,
    border: Option<SurfaceBorder>,
    tonal_elevation: Elevation,
    shadow_elevation: Elevation,
    shadow_scale: f32,
    theme: Option<Rc<MaterialTheme>>,
    control: Option<Control>,
    disabled: bool,
    focus: Option<FocusHandle>,
    feedback: SurfaceFeedback,
    interaction_source: Option<Entity<InteractionSource>>,
}

impl Surface {
    /// Creates a passive (non-interactive) Material surface filled with `role`.
    pub fn new(role: ColorRole) -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
            role,
            container_color: None,
            content_color: None,
            inherit_content_color: false,
            shape: None,
            polygon: None,
            shape_fit: ShapeFit::Contain,
            shape_rotation: 0.,
            clip_backdrop: None,
            shape_hit_test: None,
            border: None,
            tonal_elevation: Elevation::Level0,
            shadow_elevation: Elevation::Level0,
            shadow_scale: 1.,
            theme: None,
            control: None,
            disabled: false,
            focus: None,
            feedback: SurfaceFeedback::default(),
            interaction_source: None,
        }
    }

    /// Creates an interactive clickable surface with button semantics and `on_activate` support.
    pub fn clickable(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        role: ColorRole,
    ) -> Self {
        Self::interactive(id, label, role, SurfaceAction::Activate)
    }

    /// Renders the caller's selection and requests activation through `on_activate`.
    pub fn selectable(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        role: ColorRole,
        selected: bool,
    ) -> Self {
        Self::interactive(id, label, role, SurfaceAction::Select(selected))
    }

    /// Renders the caller's check state and requests the next value through `on_checked_change`.
    pub fn toggleable(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        role: ColorRole,
        checked: bool,
    ) -> Self {
        Self::interactive(id, label, role, SurfaceAction::Check(checked))
    }

    fn interactive(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        role: ColorRole,
        action: SurfaceAction,
    ) -> Self {
        Self {
            control: Some(Control {
                id: id.into(),
                label: label.into(),
                action,
                activate: None,
            }),
            ..Self::new(role)
        }
    }

    /// Registers the activation callback for clickable and selectable surfaces.
    pub fn on_activate(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        if let Some(control) = &mut self.control {
            control.activate = Some(Rc::new(handler));
        }
        self
    }

    /// Registers the toggled callback for surfaces constructed with [`Self::toggleable`],
    /// passing the requested next checked state (`!checked`).
    pub fn on_checked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        if let Some(control) = &mut self.control
            && let SurfaceAction::Check(checked) = control.action
        {
            control.activate = Some(Rc::new(move |window, cx| handler(!checked, window, cx)));
        }
        self
    }

    /// Disables pointer and keyboard interaction when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Associates a caller-owned GPUI [`FocusHandle`] with this interactive surface.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Configures state-layer, ripple, and focus-ring feedback for this surface.
    pub fn feedback(mut self, feedback: SurfaceFeedback) -> Self {
        self.feedback = feedback;
        self
    }

    /// Connects a shared [`InteractionSource`] entity so external views can observe
    /// hover, focus, press, and drag states.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.interaction_source = Some(source.clone());
        self
    }

    /// Uses an explicit fill and inherits the foreground unless one is supplied.
    pub fn container_color(mut self, color: Hsla) -> Self {
        self.container_color = Some(color);
        self
    }

    /// Sets the inherited foreground for this surface's children.
    pub fn content_color(mut self, color: Hsla) -> Self {
        self.content_color = Some(color);
        self
    }

    /// Uses the ancestor text color unless this surface supplies an explicit foreground.
    pub fn inherit_content_color(mut self, inherit: bool) -> Self {
        self.inherit_content_color = inherit;
        self
    }

    /// Applies a rounded-rectangle [`CornerShape`] to the surface, clearing any polygon shape.
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self.polygon = None;
        self
    }

    /// Uses any [`ShapePolygon`] (including [`MaterialShape`](gpui_material_theme::MaterialShape),
    /// [`PolygonRole`](gpui_material_theme::PolygonRole), or sampled [`ShapeMorph`](crate::ShapeMorph)
    /// outlines) for background painting, border stroke, shadow, clipping, and feedback.
    ///
    /// Interactive polygon surfaces default to shape-aware pointer hit testing unless
    /// overridden with [`Self::shape_hit_test`].
    pub fn polygon_shape(mut self, polygon: impl Into<ShapePolygon>) -> Self {
        self.polygon = Some(polygon.into());
        self.shape = None;
        self
    }

    /// Chooses how a [`Self::polygon_shape`] maps into the laid-out surface bounds.
    pub fn shape_fit(mut self, fit: ShapeFit) -> Self {
        self.shape_fit = fit;
        self
    }

    /// Rotates a [`Self::polygon_shape`] clockwise by `radians` around its center.
    ///
    /// Non-finite values are sanitized to `0.0`. Applies to polygon fill, border stroke,
    /// shadow, backdrop clipping, feedback, and pointer hit testing.
    pub fn shape_rotation(mut self, radians: f32) -> Self {
        self.shape_rotation = if radians.is_finite() && radians != 0. {
            radians
        } else {
            0.
        };
        self
    }

    /// Visually clips overflowing children to the resolved shape contour by applying a
    /// rectangular content mask and painting an EvenOdd exterior mask in `backdrop`.
    /// Match `backdrop` to the uniform background behind this surface.
    pub fn shape_clip_backdrop(mut self, backdrop: Hsla) -> Self {
        self.clip_backdrop = Some(backdrop);
        self
    }

    /// Controls whether pointer hover, press, and click activation require the cursor to
    /// lie inside the resolved shape contour. Defaults to `true` for [`Self::polygon_shape`]
    /// and `false` for rectangular or [`CornerShape`] surfaces. Keyboard and accessibility
    /// activation remain available regardless of this setting.
    pub fn shape_hit_test(mut self, enabled: bool) -> Self {
        self.shape_hit_test = Some(enabled);
        self
    }

    /// Draws an outline border around the resolved surface shape.
    pub fn border(mut self, border: SurfaceBorder) -> Self {
        self.border = Some(border);
        self
    }

    /// Applies tonal surface-tint elevation (defaults to [`Elevation::Level0`]).
    pub fn tonal_elevation(mut self, elevation: Elevation) -> Self {
        self.tonal_elevation = elevation;
        self
    }

    /// Applies drop-shadow elevation (defaults to [`Elevation::Level0`]).
    pub fn shadow_elevation(mut self, elevation: Elevation) -> Self {
        self.shadow_elevation = elevation;
        self
    }

    /// Scales the offset and blur radius with an animated surface.
    pub fn shadow_scale(mut self, scale: f32) -> Self {
        self.shadow_scale = scale;
        self
    }

    /// Uses an explicit window or subtree theme for this surface.
    pub fn theme(mut self, theme: MaterialTheme) -> Self {
        self.theme = Some(Rc::new(theme));
        self
    }
}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone)]
pub(super) enum ResolvedShape {
    Corners(CornerShape, Direction),
    Polygon(ShapePolygon, ShapeFit, f32),
}

impl ResolvedShape {
    pub(super) fn build(&self, bounds: Bounds<Pixels>) -> Option<Shape> {
        match self {
            Self::Corners(shape, direction) => Shape::rounded(bounds, *shape, *direction),
            Self::Polygon(polygon, fit, rotation) => {
                if *rotation != 0. {
                    polygon.to_shape_with(bounds, *fit, *rotation)
                } else {
                    Shape::polygon(bounds, polygon, *fit)
                }
            }
        }
    }
}

pub(super) fn surface_opacity(opacity: Option<f32>) -> f32 {
    match opacity {
        Some(value) if value.is_finite() => value.clamp(0., 1.),
        Some(_) => 0.,
        None => 1.,
    }
}

fn resolve_box_shadows(
    background: Hsla,
    opacity: Option<f32>,
    elevation: f32,
    scale: f32,
    shadow: Hsla,
) -> Option<Vec<gpui::BoxShadow>> {
    let alpha = surface_opacity(opacity);
    if !has_visible_alpha(background.a) || !has_visible_alpha(alpha) {
        return None;
    }
    let shadows = elevation_shadows(elevation, scale, shadow);
    (!shadows.is_empty()).then_some(shadows)
}

#[derive(Clone, Copy)]
pub(super) struct PolygonPaint {
    pub(super) background: Hsla,
    pub(super) shadow_elevation: f32,
    pub(super) shadow_scale: f32,
    pub(super) shadow_color: Hsla,
    pub(super) border: Option<(Pixels, Hsla)>,
}

impl PolygonPaint {
    pub(super) fn should_paint_shadow(&self, alpha: f32) -> bool {
        has_visible_alpha(self.background.a)
            && has_visible_alpha(alpha)
            && elevation_shadow_pair(self.shadow_elevation, self.shadow_scale, self.shadow_color)
                .is_some()
    }

    pub(super) fn paint_background(&self, shape: &Shape, alpha: f32, window: &mut Window) {
        if !has_visible_alpha(alpha) {
            return;
        }
        if self.should_paint_shadow(alpha) {
            shape.paint_shadow(
                self.shadow_elevation,
                self.shadow_scale,
                self.shadow_color.opacity(alpha),
                window,
            );
        }
        if has_visible_alpha(self.background.a) {
            shape.paint(self.background.opacity(alpha), window);
        }
    }
}

impl RenderOnce for Surface {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current;
        let theme = match &self.theme {
            Some(theme) => theme.as_ref(),
            None => {
                current = current_material_theme(window, cx);
                &*current
            }
        };
        let scheme = &theme.colors;
        let default_focus = color(scheme.color(ColorRole::Secondary));
        let shadow_color = color(scheme.color(ColorRole::Shadow));
        let background = if self.role == ColorRole::Surface {
            scheme.surface_at_elevation(self.tonal_elevation)
        } else {
            scheme.color(self.role)
        };
        let direction = theme.layout.direction;
        let motion = theme.motion;
        let background = self.container_color.unwrap_or_else(|| color(background));
        let foreground = self.content_color.or_else(|| {
            if self.inherit_content_color || self.container_color.is_some() {
                return None;
            }
            scheme.pair(self.role).map(|pair| color(pair.foreground))
        });
        if let Some(foreground) = foreground {
            self.style.text.color = Some(foreground);
        }
        let border = self
            .border
            .map(|border| (sanitize_non_negative_px(border.width), border.color));
        let polygon_paint = if self.polygon.is_some() {
            Some(PolygonPaint {
                background,
                shadow_elevation: self.shadow_elevation.dp(),
                shadow_scale: self.shadow_scale,
                shadow_color,
                border: border.filter(|(width, _)| *width > px(0.)),
            })
        } else {
            self.style.background = Some(background.into());
            if let Some(shadows) = resolve_box_shadows(
                background,
                self.style.opacity,
                self.shadow_elevation.dp(),
                self.shadow_scale,
                shadow_color,
            ) {
                self.style.box_shadow = Some(shadows);
            }
            if let Some(shape) = self.shape {
                self = apply_corner_shape(self, shape, direction);
            }
            if let Some((border_width, border_color)) = border {
                let width = Some(border_width.into());
                self.style.border_widths.top = width;
                self.style.border_widths.right = width;
                self.style.border_widths.bottom = width;
                self.style.border_widths.left = width;
                self.style.border_color = Some(if border_width > px(0.) {
                    border_color
                } else {
                    gpui::transparent_black()
                });
            }
            None
        };
        let resolved_shape = self.resolve_shape(direction, window);
        let Some(control) = self.control.take() else {
            return self.render_passive(resolved_shape, polygon_paint);
        };
        self.render_control(
            control,
            resolved_shape,
            polygon_paint,
            default_focus,
            motion,
            window,
            cx,
        )
    }
}

impl Surface {
    fn resolve_shape(&self, direction: Direction, window: &Window) -> ResolvedShape {
        if let Some(polygon) = &self.polygon {
            ResolvedShape::Polygon(polygon.clone(), self.shape_fit, self.shape_rotation)
        } else if let Some(shape) = self.shape {
            ResolvedShape::Corners(shape, direction)
        } else {
            let radii = &self.style.corner_radii;
            let radius = |value: Option<gpui::AbsoluteLength>| {
                value.map_or(0., |value| value.to_pixels(window.rem_size()).into())
            };
            ResolvedShape::Corners(
                CornerShape::Radii([
                    radius(radii.top_left),
                    radius(radii.top_right),
                    radius(radii.bottom_right),
                    radius(radii.bottom_left),
                ]),
                Direction::Ltr,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use gpui::{Bounds, point, px, size};
    use gpui_material_theme::ColorRole;

    use super::*;

    #[test]
    fn shape_rotation_sanitizes_non_finite_and_negative_zero() {
        assert_eq!(Surface::new(ColorRole::Primary).shape_rotation, 0.);
        assert_eq!(
            Surface::new(ColorRole::Primary)
                .shape_rotation(f32::NAN)
                .shape_rotation,
            0.
        );
        assert_eq!(
            Surface::new(ColorRole::Primary)
                .shape_rotation(f32::INFINITY)
                .shape_rotation,
            0.
        );
        assert_eq!(
            Surface::new(ColorRole::Primary)
                .shape_rotation(f32::NEG_INFINITY)
                .shape_rotation,
            0.
        );
        let neg_zero = Surface::new(ColorRole::Primary)
            .shape_rotation(-0.0)
            .shape_rotation;
        assert_eq!(neg_zero.to_bits(), 0.0_f32.to_bits());
        assert_eq!(
            Surface::new(ColorRole::Primary)
                .shape_rotation(FRAC_PI_2)
                .shape_rotation,
            FRAC_PI_2
        );
        assert_eq!(
            Surface::new(ColorRole::Primary)
                .shape_rotation(-FRAC_PI_2)
                .shape_rotation,
            -FRAC_PI_2
        );
    }

    #[test]
    fn resolved_polygon_shape_applies_rotation_to_geometry_and_hit_testing() {
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(100.), px(100.)));
        let polygon = ShapePolygon::from_vertices(
            &[point(0., 0.), point(2., 0.), point(2., 1.), point(0., 1.)],
            0.1,
        )
        .expect("2:1 rounded rectangle polygon builds");
        let unrotated = ResolvedShape::Polygon(polygon.clone(), ShapeFit::Contain, 0.)
            .build(bounds)
            .expect("unrotated polygon builds");
        let rotated = ResolvedShape::Polygon(polygon, ShapeFit::Contain, FRAC_PI_2)
            .build(bounds)
            .expect("rotated polygon builds");

        let unrotated_size = unrotated.fill_bounds().size;
        let rotated_size = rotated.fill_bounds().size;
        assert!(
            (unrotated_size.width - rotated_size.height).abs() < px(1.5)
                && (unrotated_size.height - rotated_size.width).abs() < px(1.5),
            "90-degree rotation should swap width and height: unrotated={unrotated_size:?}, rotated={rotated_size:?}"
        );
        assert!(
            unrotated_size.width > unrotated_size.height + px(20.),
            "2:1 polygon should be noticeably wider than tall: {unrotated_size:?}"
        );

        // Point near the horizontal end is inside unrotated and outside rotated 90 degrees, and vice versa.
        let horizontal_end = point(px(90.), px(50.));
        let vertical_end = point(px(50.), px(90.));
        assert!(unrotated.contains(horizontal_end));
        assert!(!rotated.contains(horizontal_end));
        assert!(!unrotated.contains(vertical_end));
        assert!(rotated.contains(vertical_end));
    }

    #[test]
    fn surface_opacity_sanitizes_bounds_and_non_finite() {
        assert_eq!(surface_opacity(None), 1.);
        assert_eq!(surface_opacity(Some(0.4)), 0.4);
        assert_eq!(surface_opacity(Some(1.5)), 1.);
        assert_eq!(surface_opacity(Some(0.)), 0.);
        assert_eq!(surface_opacity(Some(-0.5)), 0.);
        assert_eq!(surface_opacity(Some(f32::NAN)), 0.);
        assert_eq!(surface_opacity(Some(f32::INFINITY)), 0.);
        assert_eq!(surface_opacity(Some(f32::NEG_INFINITY)), 0.);
    }

    #[test]
    fn resolve_box_shadows_skips_transparent_or_invisible_surfaces() {
        let opaque = color(gpui_material_theme::Argb::from_rgb(255, 255, 255));
        let shadow = color(gpui_material_theme::Argb::from_rgb(0, 0, 0));

        assert_eq!(
            resolve_box_shadows(opaque, None, 6., 1., shadow)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            resolve_box_shadows(opaque.opacity(0.35), Some(0.5), 6., 1., shadow)
                .unwrap()
                .len(),
            2
        );

        for bg_alpha in [0., -0., -0.2, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut bg = opaque;
            bg.a = bg_alpha;
            assert!(
                resolve_box_shadows(bg, None, 6., 1., shadow).is_none(),
                "expected no box_shadow for background.a = {bg_alpha:?}"
            );
        }

        for opacity in [0., -0.2, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                resolve_box_shadows(opaque, Some(opacity), 6., 1., shadow).is_none(),
                "expected no box_shadow for opacity = {opacity:?}"
            );
        }

        assert!(resolve_box_shadows(opaque, None, 0., 1., shadow).is_none());
        assert!(resolve_box_shadows(opaque, None, 6., 1., gpui::transparent_black()).is_none());
    }

    #[test]
    fn polygon_paint_should_paint_shadow_guards_background_opacity_and_shadow() {
        let opaque = color(gpui_material_theme::Argb::from_rgb(255, 255, 255));
        let shadow = color(gpui_material_theme::Argb::from_rgb(0, 0, 0));
        let base = PolygonPaint {
            background: opaque,
            shadow_elevation: 6.,
            shadow_scale: 1.,
            shadow_color: shadow,
            border: Some((px(1.), opaque)),
        };

        assert!(base.should_paint_shadow(1.));
        assert!(base.should_paint_shadow(0.5));
        assert!(
            PolygonPaint {
                background: opaque.opacity(0.35),
                ..base
            }
            .should_paint_shadow(1.)
        );

        for bg_alpha in [0., -0.1, f32::NAN, f32::INFINITY] {
            let mut bg = opaque;
            bg.a = bg_alpha;
            let transparent = PolygonPaint {
                background: bg,
                ..base
            };
            assert!(!transparent.should_paint_shadow(1.));
        }

        for alpha in [0., -0.1, f32::NAN, f32::INFINITY] {
            assert!(!base.should_paint_shadow(alpha));
        }

        assert!(
            !PolygonPaint {
                shadow_color: gpui::transparent_black(),
                ..base
            }
            .should_paint_shadow(1.)
        );
        assert!(
            !PolygonPaint {
                shadow_elevation: 0.,
                ..base
            }
            .should_paint_shadow(1.)
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn clickable_polygon_surface_honors_shape_rotation_in_hit_testing(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::Cell;

        use gpui::{AppContext, Context, Render, WindowBounds, WindowOptions, div};

        use crate::{MaterialRoot, test::TestWindowExt as _};

        struct RotatedSurfaceHost {
            polygon: ShapePolygon,
            clicks: Rc<Cell<usize>>,
        }

        impl Render for RotatedSurfaceHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let clicks = self.clicks.clone();
                div().size_full().child(
                    Surface::clickable("rot-btn", "Rotated polygon", ColorRole::Primary)
                        .polygon_shape(self.polygon.clone())
                        .shape_rotation(FRAC_PI_2)
                        .size(px(100.))
                        .on_activate(move |_, _| clicks.set(clicks.get() + 1)),
                )
            }
        }

        let polygon = ShapePolygon::from_vertices(
            &[point(0., 0.), point(2., 0.), point(2., 1.), point(0., 1.)],
            0.1,
        )
        .expect("2:1 rounded rectangle builds");
        let clicks = Rc::new(Cell::new(0));
        let host_clicks = clicks.clone();

        use crate::test::TestAppContextExt as _;

        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) = cx.open_material_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(200.), px(200.)),
                ))),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| RotatedSurfaceHost {
                    polygon,
                    clicks: host_clicks,
                })
            },
        );

        cx.update_window(handle, |_, window, _| {
            window.activate_window();
        })
        .unwrap();
        cx.run_until_parked();

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            // Outside the 90-degree rotated 2:1 polygon (horizontal wing).
            window.click_at("rot-btn", point(px(90.), px(50.)), cx);
            assert_eq!(clicks.get(), 0);
            // Inside the 90-degree rotated 2:1 polygon (vertical wing).
            window.click_at("rot-btn", point(px(50.), px(90.)), cx);
            assert_eq!(clicks.get(), 1);
        })
        .unwrap();
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn transparent_and_zero_opacity_surfaces_render_cleanly_with_elevation(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{
            AppContext, Context, Render, WindowBounds, WindowOptions, canvas, div,
            transparent_black,
        };
        use gpui_material_theme::{Argb, Elevation, MaterialShape};

        use crate::{MaterialRoot, test::TestAppContextExt as _, test::TestWindowExt as _};

        struct TransparentElevatedHost;

        impl Render for TransparentElevatedHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let black = color(Argb::from_rgb(0, 0, 0));
                div()
                    .flex()
                    .gap(px(4.))
                    .child(
                        Surface::new(ColorRole::Surface)
                            .container_color(transparent_black())
                            .shadow_elevation(Elevation::Level3)
                            .size(px(32.)),
                    )
                    .child(
                        Surface::new(ColorRole::Primary)
                            .opacity(0.)
                            .shadow_elevation(Elevation::Level3)
                            .size(px(32.)),
                    )
                    .child(
                        Surface::new(ColorRole::Surface)
                            .polygon_shape(MaterialShape::Circle)
                            .container_color(transparent_black())
                            .shadow_elevation(Elevation::Level3)
                            .border(SurfaceBorder {
                                width: px(1.),
                                color: black,
                            })
                            .size(px(32.)),
                    )
                    .child(
                        Surface::clickable("poly-zero", "Zero opacity polygon", ColorRole::Primary)
                            .polygon_shape(MaterialShape::Circle)
                            .opacity(0.)
                            .shadow_elevation(Elevation::Level3)
                            .size(px(32.)),
                    )
                    .child(
                        Surface::clickable(
                            "poly-transparent",
                            "Transparent polygon",
                            ColorRole::Surface,
                        )
                        .polygon_shape(MaterialShape::Circle)
                        .container_color(transparent_black())
                        .shadow_elevation(Elevation::Level3)
                        .size(px(32.)),
                    )
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let style = ContainerSurfaceStyle {
                                    radii: [px(8.); 4],
                                    elevation: Elevation::Level3.dp(),
                                    scale: 1.,
                                    shadow: black,
                                    background: transparent_black(),
                                    border: Some(SurfaceBorder {
                                        width: px(1.),
                                        color: black,
                                    }),
                                };
                                paint_container_surface(bounds, &style, None, window);
                            },
                        )
                        .size(px(32.)),
                    )
            }
        }

        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) = cx.open_material_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(260.), px(80.)),
                ))),
                ..Default::default()
            },
            |_, cx| cx.new(|_| TransparentElevatedHost),
        );

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
    }
}
