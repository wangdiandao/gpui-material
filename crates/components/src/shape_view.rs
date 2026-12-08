use std::{cell::RefCell, f32::consts::TAU, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, Styled, Window, canvas, div, point, prelude::FluentBuilder, px, size,
};
use gpui_base::TestSupportExt;
use gpui_material_foundation::{
    LoopClock, Shape, ShapeFit, ShapePolygon, Surface, SurfaceBorder, color,
    current_material_theme, is_bounds_visible,
};
use gpui_material_theme::{ColorRole, Elevation};
use web_time::Instant;

const DEFAULT_SIZE: Pixels = px(48.);
const MAX_BREATHING_AMPLITUDE: f32 = 0.25;

#[derive(Clone, Copy)]
enum ShapeViewBorder {
    Explicit(SurfaceBorder),
    Role { width: Pixels, role: ColorRole },
}

#[derive(Clone, Copy)]
struct BreathingSpec {
    amplitude: f32,
    period: Duration,
}

/// Declarative Material 3 Expressive shape container backed by Foundation's [`ShapePolygon`]
/// pipeline.
///
/// Accepts any [`MaterialShape`](gpui_material_theme::MaterialShape),
/// [`PolygonRole`](gpui_material_theme::PolygonRole), custom [`ShapePolygon`], or sampled
/// [`ShapeMorph`](gpui_material_foundation::ShapeMorph) outline, centers arbitrary children
/// inside it, and optionally animates continuous rotation or sinusoidal scale breathing via
/// [`LoopClock`].
///
/// Static views delegate directly to [`Surface`]. Animated views automatically respect
/// `cx.reduce_motion()` and [`is_bounds_visible`], requesting zero animation frames while
/// offscreen, inactive, or under reduced motion.
#[derive(IntoElement)]
pub struct MaterialShapeView {
    id: Option<ElementId>,
    polygon: ShapePolygon,
    width: Pixels,
    height: Pixels,
    shape_fit: ShapeFit,
    container_role: ColorRole,
    container_color: Option<Hsla>,
    content_role: Option<ColorRole>,
    content_color: Option<Hsla>,
    border: Option<ShapeViewBorder>,
    tonal_elevation: Elevation,
    shadow_elevation: Elevation,
    base_rotation_radians: f32,
    rotate_period: Option<Duration>,
    breathing: Option<BreathingSpec>,
    clip_backdrop: Option<Hsla>,
    children: Vec<AnyElement>,
    #[cfg(test)]
    motion_observer: Option<Rc<RefCell<Option<gpui::Entity<ShapeViewMotion>>>>>,
}

impl MaterialShapeView {
    /// Creates a static shape view filled with [`ColorRole::PrimaryContainer`],
    /// [`ShapeFit::Contain`], default `48 dp × 48 dp` size, and centered children.
    pub fn new(shape: impl Into<ShapePolygon>) -> Self {
        Self {
            id: None,
            polygon: shape.into(),
            width: DEFAULT_SIZE,
            height: DEFAULT_SIZE,
            shape_fit: ShapeFit::Contain,
            container_role: ColorRole::PrimaryContainer,
            container_color: None,
            content_role: None,
            content_color: None,
            border: None,
            tonal_elevation: Elevation::Level0,
            shadow_elevation: Elevation::Level0,
            base_rotation_radians: 0.,
            rotate_period: None,
            breathing: None,
            clip_backdrop: None,
            children: Vec::new(),
            #[cfg(test)]
            motion_observer: None,
        }
    }

    /// Creates a shape view with a stable [`ElementId`] ready for continuous rotation
    /// ([`Self::rotate_period`]) or breathing ([`Self::breathing`]) animations.
    pub fn animated(id: impl Into<ElementId>, shape: impl Into<ShapePolygon>) -> Self {
        Self::new(shape).id(id)
    }

    /// Assigns a stable [`ElementId`] to this shape view, enabling keyed animation state
    /// when [`Self::rotate_period`] or [`Self::breathing`] is configured.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets equal width and height in logical pixels. Negative or non-finite values are
    /// sanitized to `0 px`.
    pub fn size(mut self, size: Pixels) -> Self {
        let side = sanitize_extent(size);
        self.width = side;
        self.height = side;
        self
    }

    /// Sets the width in logical pixels. Negative or non-finite values are sanitized to `0 px`.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = sanitize_extent(width);
        self
    }

    /// Sets the height in logical pixels. Negative or non-finite values are sanitized to `0 px`.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = sanitize_extent(height);
        self
    }

    /// Chooses how the polygon contour maps into the laid-out bounds. Defaults to
    /// [`ShapeFit::Contain`].
    pub fn shape_fit(mut self, fit: ShapeFit) -> Self {
        self.shape_fit = fit;
        self
    }

    /// Sets the semantic fill role (and paired foreground role unless overridden).
    /// Defaults to [`ColorRole::PrimaryContainer`].
    pub fn container_role(mut self, role: ColorRole) -> Self {
        self.container_role = role;
        self
    }

    /// Overrides the container fill color with an explicit [`Hsla`] pigment.
    pub fn container_color(mut self, color: Hsla) -> Self {
        self.container_color = Some(color);
        self
    }

    /// Sets the semantic foreground role inherited by centered children.
    pub fn content_role(mut self, role: ColorRole) -> Self {
        self.content_role = Some(role);
        self
    }

    /// Overrides the inherited foreground color for centered children with an explicit [`Hsla`]
    /// pigment.
    pub fn content_color(mut self, color: Hsla) -> Self {
        self.content_color = Some(color);
        self
    }

    /// Draws an outline stroke around the polygon contour using an explicit [`SurfaceBorder`].
    pub fn border(mut self, border: SurfaceBorder) -> Self {
        self.border = Some(ShapeViewBorder::Explicit(border));
        self
    }

    /// Draws an outline stroke around the polygon contour resolved from a semantic [`ColorRole`].
    pub fn border_role(mut self, width: Pixels, role: ColorRole) -> Self {
        self.border = Some(ShapeViewBorder::Role { width, role });
        self
    }

    /// Applies tonal surface-tint elevation when [`Self::container_role`] is
    /// [`ColorRole::Surface`]. Defaults to [`Elevation::Level0`].
    pub fn tonal_elevation(mut self, elevation: Elevation) -> Self {
        self.tonal_elevation = elevation;
        self
    }

    /// Applies a shape-matched drop-shadow elevation. Defaults to [`Elevation::Level0`].
    pub fn shadow_elevation(mut self, elevation: Elevation) -> Self {
        self.shadow_elevation = elevation;
        self
    }

    /// Sets the static base clockwise rotation in degrees. Non-finite values are sanitized to `0.0`.
    pub fn rotation_degrees(mut self, degrees: f32) -> Self {
        self.base_rotation_radians = sanitize_radians(degrees.to_radians());
        self
    }

    /// Sets the static base clockwise rotation in radians. Non-finite values are sanitized to `0.0`.
    pub fn rotation_radians(mut self, radians: f32) -> Self {
        self.base_rotation_radians = sanitize_radians(radians);
        self
    }

    /// Enables continuous clockwise rotation completing one full turn every `period`.
    ///
    /// Requires a stable element ID (supplied via [`Self::animated`] or [`Self::id`]). A zero
    /// `period` disables continuous rotation. Automatically pauses offscreen via
    /// [`is_bounds_visible`] and settles at the static base angle when `cx.reduce_motion()` is
    /// enabled.
    pub fn rotate_period(mut self, period: Duration) -> Self {
        self.rotate_period = (!period.is_zero()).then_some(period);
        self
    }

    /// Enables subtle sinusoidal scale breathing oscillating around `1.0 ± amplitude` over
    /// `period`.
    ///
    /// `amplitude` is safely clamped to `0.0..=0.25`. Non-positive, non-finite amplitudes or a
    /// zero `period` disable breathing. Requires a stable element ID (supplied via
    /// [`Self::animated`] or [`Self::id`]), pauses offscreen via [`is_bounds_visible`], and holds
    /// `1.0` scale when `cx.reduce_motion()` is enabled.
    pub fn breathing(mut self, amplitude: f32, period: Duration) -> Self {
        self.breathing = if amplitude.is_finite() && amplitude > 0. && !period.is_zero() {
            Some(BreathingSpec {
                amplitude: amplitude.min(MAX_BREATHING_AMPLITUDE),
                period,
            })
        } else {
            None
        };
        self
    }

    /// Visually clips overflowing children to the polygon contour by applying a rectangular
    /// content mask and painting an EvenOdd exterior mask in `backdrop`. Match `backdrop` to the
    /// uniform background behind this shape view.
    pub fn clip_backdrop(mut self, backdrop: Hsla) -> Self {
        self.clip_backdrop = Some(backdrop);
        self
    }

    #[cfg(test)]
    fn observe_motion(mut self, slot: Rc<RefCell<Option<gpui::Entity<ShapeViewMotion>>>>) -> Self {
        self.motion_observer = Some(slot);
        self
    }
}

impl ParentElement for MaterialShapeView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MaterialShapeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let scheme = &theme.colors;
        let explicit_foreground = self
            .content_color
            .or_else(|| self.content_role.map(|role| color(scheme.color(role))));
        let border = self.border.and_then(|border| {
            let (width, stroke_color) = match border {
                ShapeViewBorder::Explicit(border) => (border.width, border.color),
                ShapeViewBorder::Role { width, role } => (width, color(scheme.color(role))),
            };
            let width = sanitize_extent(width);
            (width > px(0.)).then_some(SurfaceBorder {
                width,
                color: stroke_color,
            })
        });

        let wants_animation = self.rotate_period.is_some() || self.breathing.is_some();
        let reduced = cx.reduce_motion();
        let motion = if wants_animation {
            self.id.as_ref().map(|id| {
                let entity =
                    window.use_keyed_state((id.clone(), "shape-view-clock"), cx, |_, _| {
                        ShapeViewMotion::default()
                    });
                #[cfg(test)]
                if let Some(observer) = &self.motion_observer {
                    *observer.borrow_mut() = Some(entity.clone());
                }
                entity
            })
        } else {
            None
        };

        if reduced || motion.is_none() {
            if let Some(motion) = motion {
                let now = cx.background_executor().now();
                motion.update(cx, |state, _| {
                    state.reset_for_reduced_motion(now, self.base_rotation_radians);
                });
            }
            return self.render_static(explicit_foreground, border);
        }

        let id = self
            .id
            .expect("animated mode requires an ElementId when motion state is present");
        let motion = motion.expect("motion state verified above");
        let background = self.container_color.unwrap_or_else(|| {
            let raw = if self.container_role == ColorRole::Surface {
                scheme.surface_at_elevation(self.tonal_elevation)
            } else {
                scheme.color(self.container_role)
            };
            color(raw)
        });
        let foreground = explicit_foreground.or_else(|| {
            if self.container_color.is_some() {
                None
            } else {
                scheme
                    .pair(self.container_role)
                    .map(|pair| color(pair.foreground))
            }
        });
        let shadow_color = color(scheme.color(ColorRole::Shadow));
        let shadow_dp = self.shadow_elevation.dp();

        let running = window.is_window_active() && window.is_visible();
        let now = cx.background_executor().now();
        let elapsed = motion.update(cx, |state, _| state.elapsed(now, running && state.visible));
        let total_radians = sanitize_radians(
            self.base_rotation_radians + rotation_offset(elapsed, self.rotate_period),
        );
        let scale = breathing_scale(elapsed, self.breathing);
        #[cfg(test)]
        motion.update(cx, |state, _| {
            state.last_rotation_radians = total_radians;
            state.last_scale = scale;
        });

        let polygon = self.polygon;
        let shape_fit = self.shape_fit;
        let clip_backdrop = self.clip_backdrop;
        let prepared: Rc<RefCell<Option<Shape>>> = Rc::new(RefCell::new(None));
        let prepaint_shape = prepared.clone();
        let bg_shape = prepared.clone();
        let bg_motion = motion.clone();

        let background_layer = canvas(
            move |bounds, _, _| {
                let scaled = scale_bounds_about_center(bounds, scale);
                *prepaint_shape.borrow_mut() = if total_radians != 0. {
                    polygon.to_shape_with(scaled, shape_fit, total_radians)
                } else {
                    Shape::polygon(scaled, &polygon, shape_fit)
                };
            },
            move |bounds, _, window, cx| {
                let visible = is_bounds_visible(bounds, window);
                let now = cx.background_executor().now();
                bg_motion.update(cx, |state, _| {
                    state.set_visible(visible, now);
                });
                if !visible {
                    return;
                }
                if let Some(shape) = bg_shape.borrow().as_ref() {
                    shape.paint_shadow(shadow_dp, 1., shadow_color, window);
                    shape.paint(background, window);
                }
                if running {
                    #[cfg(test)]
                    bg_motion.update(cx, |state, _| {
                        state.frame_requests += 1;
                    });
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .inset_0();

        let needs_fg = clip_backdrop.is_some() || border.is_some();
        let fg_shape = prepared;
        let foreground_layer = needs_fg.then(|| {
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    if !is_bounds_visible(bounds, window) {
                        return;
                    }
                    if let Some(shape) = fg_shape.borrow().as_ref() {
                        if let Some(backdrop) = clip_backdrop {
                            shape.paint_backdrop_mask(bounds, backdrop, window);
                        }
                        if let Some(border) = border {
                            shape.paint_stroke(border.width, border.color, window);
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
        });

        div()
            .id(id)
            .test_support()
            .relative()
            .w(self.width)
            .h(self.height)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .when(clip_backdrop.is_some(), Styled::overflow_hidden)
            .when_some(foreground, |el, fg| el.text_color(fg))
            .child(background_layer)
            .children(self.children)
            .children(foreground_layer)
            .into_any_element()
    }
}

impl MaterialShapeView {
    fn render_static(
        self,
        explicit_foreground: Option<Hsla>,
        border: Option<SurfaceBorder>,
    ) -> AnyElement {
        let mut surface = Surface::new(self.container_role)
            .polygon_shape(self.polygon)
            .shape_fit(self.shape_fit)
            .shape_rotation(self.base_rotation_radians)
            .tonal_elevation(self.tonal_elevation)
            .shadow_elevation(self.shadow_elevation)
            .w(self.width)
            .h(self.height)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .children(self.children);

        if let Some(bg) = self.container_color {
            surface = surface.container_color(bg);
        }
        if let Some(fg) = explicit_foreground {
            surface = surface.content_color(fg);
        }
        if let Some(border) = border {
            surface = surface.border(border);
        }
        if let Some(backdrop) = self.clip_backdrop {
            surface = surface.shape_clip_backdrop(backdrop);
        }

        if let Some(id) = self.id {
            div()
                .id(id)
                .test_support()
                .w(self.width)
                .h(self.height)
                .flex_none()
                .child(surface)
                .into_any_element()
        } else {
            surface.into_any_element()
        }
    }
}

struct ShapeViewMotion {
    clock: LoopClock,
    visible: bool,
    #[cfg(test)]
    frame_requests: usize,
    #[cfg(test)]
    last_rotation_radians: f32,
    #[cfg(test)]
    last_scale: f32,
}

impl Default for ShapeViewMotion {
    fn default() -> Self {
        Self {
            clock: LoopClock::default(),
            visible: true,
            #[cfg(test)]
            frame_requests: 0,
            #[cfg(test)]
            last_rotation_radians: 0.,
            #[cfg(test)]
            last_scale: 1.,
        }
    }
}

impl ShapeViewMotion {
    fn set_visible(&mut self, visible: bool, now: Instant) {
        if self.visible != visible {
            self.visible = visible;
            if !visible {
                self.clock.pause(now);
            }
        }
    }

    fn elapsed(&mut self, now: Instant, running: bool) -> Duration {
        self.clock.advance(now, running, false)
    }

    fn reset_for_reduced_motion(&mut self, now: Instant, base_rotation_radians: f32) {
        self.clock.advance(now, false, true);
        #[cfg(test)]
        {
            self.last_rotation_radians = base_rotation_radians;
            self.last_scale = 1.;
        }
        #[cfg(not(test))]
        let _ = base_rotation_radians;
    }
}

fn sanitize_extent(value: Pixels) -> Pixels {
    let raw = f32::from(value);
    if raw.is_finite() && raw >= 0. {
        value
    } else {
        px(0.)
    }
}

fn sanitize_radians(radians: f32) -> f32 {
    if radians.is_finite() && radians != 0. {
        radians
    } else {
        0.
    }
}

fn rotation_offset(elapsed: Duration, period: Option<Duration>) -> f32 {
    let Some(period) = period else {
        return 0.;
    };
    let period_secs = period.as_secs_f64();
    if !period_secs.is_finite() || period_secs <= 0. {
        return 0.;
    }
    let phase = (elapsed.as_secs_f64() / period_secs).fract() as f32;
    phase * TAU
}

fn breathing_scale(elapsed: Duration, breathing: Option<BreathingSpec>) -> f32 {
    let Some(spec) = breathing else {
        return 1.;
    };
    let period_secs = spec.period.as_secs_f64();
    if !period_secs.is_finite() || period_secs <= 0. || spec.amplitude <= 0. {
        return 1.;
    }
    let phase = (elapsed.as_secs_f64() / period_secs).fract() as f32;
    1. + spec.amplitude * (phase * TAU).sin()
}

fn scale_bounds_about_center(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    if !scale.is_finite() || scale <= 0. || (scale - 1.).abs() <= f32::EPSILON {
        return bounds;
    }
    let width = bounds.size.width * scale;
    let height = bounds.size.height * scale;
    let origin = bounds.center() - point(width * 0.5, height * 0.5);
    Bounds::new(origin, size(width, height))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use gpui_material_theme::{MaterialShape, PolygonRole};

    use super::*;

    #[test]
    fn builders_sanitize_dimensions_rotation_and_animation_parameters() {
        let view = MaterialShapeView::new(MaterialShape::Cookie7Sided)
            .size(px(-12.))
            .rotation_degrees(f32::NAN)
            .rotate_period(Duration::ZERO)
            .breathing(0.9, Duration::from_secs(4));
        assert_eq!(view.width, px(0.));
        assert_eq!(view.height, px(0.));
        assert_eq!(view.base_rotation_radians, 0.);
        assert!(view.rotate_period.is_none());
        let breathing = view.breathing.expect("clamped breathing spec");
        assert_eq!(breathing.amplitude, MAX_BREATHING_AMPLITUDE);
        assert_eq!(breathing.period, Duration::from_secs(4));

        let invalid_breathing = MaterialShapeView::new(PolygonRole::Triangle)
            .width(px(f32::INFINITY))
            .height(px(64.))
            .rotation_radians(f32::NEG_INFINITY)
            .breathing(-0.1, Duration::from_secs(4));
        assert_eq!(invalid_breathing.width, px(0.));
        assert_eq!(invalid_breathing.height, px(64.));
        assert_eq!(invalid_breathing.base_rotation_radians, 0.);
        assert!(invalid_breathing.breathing.is_none());

        let zero_period =
            MaterialShapeView::new(MaterialShape::Heart).breathing(0.1, Duration::ZERO);
        assert!(zero_period.breathing.is_none());
    }

    #[test]
    fn rotation_offset_and_breathing_scale_follow_periodic_curves() {
        let period = Duration::from_secs(8);
        assert!((rotation_offset(Duration::ZERO, Some(period)) - 0.).abs() < 1e-5);
        assert!((rotation_offset(Duration::from_secs(2), Some(period)) - FRAC_PI_2).abs() < 1e-5);
        assert!((rotation_offset(Duration::from_secs(4), Some(period)) - PI).abs() < 1e-5);
        assert!((rotation_offset(Duration::from_secs(8), Some(period)) - 0.).abs() < 1e-5);

        let breathing = Some(BreathingSpec {
            amplitude: 0.1,
            period: Duration::from_secs(4),
        });
        assert!((breathing_scale(Duration::ZERO, breathing) - 1.0).abs() < 1e-5);
        assert!((breathing_scale(Duration::from_secs(1), breathing) - 1.1).abs() < 1e-5);
        assert!((breathing_scale(Duration::from_secs(2), breathing) - 1.0).abs() < 1e-5);
        assert!((breathing_scale(Duration::from_secs(3), breathing) - 0.9).abs() < 1e-5);
    }

    #[test]
    fn scale_bounds_about_center_preserves_midpoint() {
        let bounds = Bounds::new(point(px(20.), px(40.)), size(px(100.), px(60.)));
        let scaled = scale_bounds_about_center(bounds, 1.1);
        assert!((scaled.center().x - bounds.center().x).abs() < px(0.01));
        assert!((scaled.center().y - bounds.center().y).abs() < px(0.01));
        assert!((scaled.size.width - px(110.)).abs() < px(0.01));
        assert!((scaled.size.height - px(66.)).abs() < px(0.01));
    }

    #[test]
    fn motion_pauses_offscreen_and_resets_under_reduced_motion() {
        let mut motion = ShapeViewMotion::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);

        assert_eq!(motion.elapsed(start, true), Duration::ZERO);
        let mid = motion.elapsed(at(500), true);
        assert_eq!(mid, Duration::from_millis(500));

        motion.set_visible(false, at(500));
        assert!(!motion.visible);
        assert_eq!(motion.elapsed(at(1200), false), mid);

        motion.set_visible(true, at(1200));
        assert_eq!(motion.elapsed(at(1200), true), mid);
        assert_eq!(motion.elapsed(at(1500), true), Duration::from_millis(800));

        motion.reset_for_reduced_motion(at(1600), FRAC_PI_2);
        assert_eq!(motion.clock.elapsed(), Duration::ZERO);
        assert_eq!(motion.last_rotation_radians, FRAC_PI_2);
        assert_eq!(motion.last_scale, 1.);
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn all_35_material_shapes_construct_and_render_cleanly(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext, Context, Render, WindowBounds, WindowOptions};
        use gpui_material_foundation::{MaterialRoot, test::TestWindowExt as _};
        use gpui_material_theme::MaterialTheme;

        struct AllShapesHost;

        impl Render for AllShapesHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().flex().flex_wrap().gap_2().p_2().children(
                    MaterialShape::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(index, shape)| {
                            MaterialShapeView::new(shape)
                                .id(("shape-item", index))
                                .size(px(36.))
                        }),
                )
            }
        }

        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            MaterialRoot::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(640.), px(480.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| AllShapesHost),
            )
            .unwrap()
        });

        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            window.render_frame(cx);

            assert_eq!(MaterialShape::ALL.len(), 35);
            for index in 0..MaterialShape::ALL.len() {
                let snapshot = window.find(("shape-item", index));
                assert_eq!(snapshot.bounds().size, size(px(36.), px(36.)));
            }
        })
        .unwrap();
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn static_shape_view_renders_custom_size_stroke_elevation_rotation_and_centered_child(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{AppContext, Context, Render, WindowBounds, WindowOptions};
        use gpui_material_foundation::{MaterialRoot, test::TestWindowExt as _};
        use gpui_material_theme::MaterialTheme;

        struct StaticHost;

        impl Render for StaticHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().p_4().child(
                    MaterialShapeView::new(MaterialShape::Cookie9Sided)
                        .id("static-badge")
                        .width(px(120.))
                        .height(px(80.))
                        .shape_fit(ShapeFit::Stretch)
                        .container_role(ColorRole::SecondaryContainer)
                        .content_role(ColorRole::OnSecondaryContainer)
                        .border_role(px(2.), ColorRole::Outline)
                        .tonal_elevation(Elevation::Level2)
                        .shadow_elevation(Elevation::Level3)
                        .rotation_degrees(30.)
                        .clip_backdrop(gpui::white())
                        .child(div().id("badge-child").test_support().w(px(24.)).h(px(16.))),
                )
            }
        }

        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            MaterialRoot::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(320.), px(240.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| StaticHost),
            )
            .unwrap()
        });

        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            window.render_frame(cx);

            let badge = window.find("static-badge").bounds();
            let child = window.find("badge-child").bounds();
            assert_eq!(badge.size, size(px(120.), px(80.)));
            assert_eq!(child.size, size(px(24.), px(16.)));
            assert!(
                (badge.center().x - child.center().x).abs() <= px(0.5),
                "child should be horizontally centered: badge={badge:?}, child={child:?}"
            );
            assert!(
                (badge.center().y - child.center().y).abs() <= px(0.5),
                "child should be vertically centered: badge={badge:?}, child={child:?}"
            );
        })
        .unwrap();
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn animated_shape_advances_when_visible_and_respects_reduced_motion(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{AppContext, Context, Entity, Render, WindowBounds, WindowOptions};
        use gpui_material_foundation::{MaterialRoot, test::TestWindowExt as _};
        use gpui_material_theme::MaterialTheme;

        struct AnimatedHost {
            motion: Rc<RefCell<Option<Entity<ShapeViewMotion>>>>,
        }

        impl Render for AnimatedHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().p_4().child(
                    MaterialShapeView::animated("hero-shape", MaterialShape::Sunny)
                        .size(px(96.))
                        .rotation_degrees(45.)
                        .rotate_period(Duration::from_secs(8))
                        .breathing(0.1, Duration::from_secs(4))
                        .border(SurfaceBorder {
                            width: px(1.5),
                            color: gpui::black(),
                        })
                        .shadow_elevation(Elevation::Level2)
                        .observe_motion(self.motion.clone())
                        .child(div().id("hero-child").test_support().size(px(20.))),
                )
            }
        }

        let motion_slot: Rc<RefCell<Option<Entity<ShapeViewMotion>>>> = Rc::new(RefCell::new(None));
        let host_slot = motion_slot.clone();
        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            cx.set_reduce_motion(false);
            MaterialRoot::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(320.), px(240.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| AnimatedHost { motion: host_slot }),
            )
            .unwrap()
        });

        cx.update_window(handle.into(), |_, window, _| {
            window.activate_window();
        })
        .unwrap();
        cx.run_until_parked();

        let (initial_angle, initial_scale, initial_frames) = cx
            .update_window(handle.into(), |_, window, cx| {
                assert!(window.is_window_active());
                assert!(window.is_visible());
                window.render_frame(cx);
                let hero = window.find("hero-shape").bounds();
                let child = window.find("hero-child").bounds();
                assert_eq!(hero.size, size(px(96.), px(96.)));
                assert!((hero.center().x - child.center().x).abs() <= px(0.5));
                assert!((hero.center().y - child.center().y).abs() <= px(0.5));
                let state = motion_slot
                    .borrow()
                    .clone()
                    .expect("animated shape view creates keyed motion entity");
                let snapshot = state.read(cx);
                (
                    snapshot.last_rotation_radians,
                    snapshot.last_scale,
                    snapshot.frame_requests,
                )
            })
            .unwrap();
        assert!(
            initial_frames >= 1,
            "visible animated shape requests frames"
        );
        assert!((initial_angle - 45_f32.to_radians()).abs() < 1e-4);
        assert!((initial_scale - 1.0).abs() < 1e-4);

        cx.executor().advance_clock(Duration::from_secs(1));
        let (advanced_angle, advanced_scale, advanced_frames) = cx
            .update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                let state = motion_slot.borrow().clone().unwrap();
                let snapshot = state.read(cx);
                (
                    snapshot.last_rotation_radians,
                    snapshot.last_scale,
                    snapshot.frame_requests,
                )
            })
            .unwrap();
        assert!(advanced_frames > initial_frames);
        assert!(
            (advanced_angle - (45_f32.to_radians() + 45_f32.to_radians())).abs() < 1e-3,
            "1s of an 8s rotation period should advance by 45 deg: got {advanced_angle}"
        );
        assert!(
            (advanced_scale - 1.1).abs() < 1e-3,
            "1s of a 4s breathing period with 0.1 amplitude should peak at 1.1: got {advanced_scale}"
        );

        // Enabling reduced motion must settle at the static base angle/scale and request zero new frames.
        cx.update(|cx| cx.set_reduce_motion(true));
        cx.executor().advance_clock(Duration::from_secs(1));
        let (reduced_angle, reduced_scale, reduced_frames) = cx
            .update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                let state = motion_slot.borrow().clone().unwrap();
                let snapshot = state.read(cx);
                (
                    snapshot.last_rotation_radians,
                    snapshot.last_scale,
                    snapshot.frame_requests,
                )
            })
            .unwrap();
        assert_eq!(reduced_frames, advanced_frames);
        assert!((reduced_angle - 45_f32.to_radians()).abs() < 1e-4);
        assert!((reduced_scale - 1.0).abs() < 1e-4);
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn offscreen_animated_shape_gates_animation_frames_via_is_bounds_visible(
        cx: &mut gpui::TestAppContext,
    ) {
        use gpui::{AppContext, Context, Entity, Render, WindowBounds, WindowOptions};
        use gpui_material_foundation::{MaterialRoot, test::TestWindowExt as _};
        use gpui_material_theme::MaterialTheme;

        struct OffscreenHost {
            motion: Rc<RefCell<Option<Entity<ShapeViewMotion>>>>,
        }

        impl Render for OffscreenHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                // Viewport clipped to 100x100; child is positioned well below the clip rect.
                div().w(px(100.)).h(px(100.)).overflow_hidden().child(
                    div().mt(px(300.)).child(
                        MaterialShapeView::animated("offscreen-shape", MaterialShape::Flower)
                            .size(px(64.))
                            .rotate_period(Duration::from_secs(12))
                            .breathing(0.08, Duration::from_secs(4))
                            .observe_motion(self.motion.clone()),
                    ),
                )
            }
        }

        let motion_slot: Rc<RefCell<Option<Entity<ShapeViewMotion>>>> = Rc::new(RefCell::new(None));
        let host_slot = motion_slot.clone();
        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            cx.set_reduce_motion(false);
            MaterialRoot::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(320.), px(240.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| OffscreenHost { motion: host_slot }),
            )
            .unwrap()
        });

        cx.update_window(handle.into(), |_, window, _| {
            window.activate_window();
        })
        .unwrap();
        cx.run_until_parked();

        cx.update_window(handle.into(), |_, window, cx| {
            assert!(window.is_window_active());
            assert!(window.is_visible());
            window.render_frame(cx);
        })
        .unwrap();

        cx.executor().advance_clock(Duration::from_secs(2));
        let (visible, frame_requests, elapsed) = cx
            .update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                let state = motion_slot
                    .borrow()
                    .clone()
                    .expect("offscreen animated shape view creates keyed motion entity");
                let snapshot = state.read(cx);
                (
                    snapshot.visible,
                    snapshot.frame_requests,
                    snapshot.clock.elapsed(),
                )
            })
            .unwrap();

        assert!(
            !visible,
            "clipped shape outside overflow_hidden viewport should report visible == false"
        );
        assert_eq!(
            frame_requests, 0,
            "offscreen animated shape must request zero animation frames"
        );
        assert_eq!(
            elapsed,
            Duration::ZERO,
            "offscreen LoopClock must stay paused"
        );
    }
}
