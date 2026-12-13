use std::time::Duration;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Point, Size, Style, Styled, Window, point,
    px,
};
use gpui_base::motion::{
    Easing, MotionStatus as BaseMotionStatus, Presence, PresencePhase as BasePresencePhase,
    Transition,
};
use gpui_material_theme::{MotionKind, MotionSpec, MotionSpeed};

use crate::{MotionStatus, animate, current_material_theme};

const MIN_OVERLAY_SCALE: f32 = 1e-3;
const MATERIAL_DECELERATE_EASING: Easing = Easing::CubicBezier {
    x1: 0.0,
    y1: 0.0,
    x2: 0.0,
    y2: 1.0,
};

/// Lifecycle phase of a sampled overlay presence transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresencePhase {
    /// Overlay is unmounted and should not render.
    Absent,
    /// Overlay is transitioning in toward fully visible (`progress -> 1.0`).
    Entering,
    /// Overlay is fully visible and settled (`progress == 1.0`).
    Present,
    /// Overlay is transitioning out toward unmounted (`progress -> 0.0`).
    Exiting,
}

/// Sampled lifecycle and normalized progress for an overlay presence transition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampledPresence {
    /// Current lifecycle phase of the overlay.
    pub phase: PresencePhase,
    /// Eased visibility progress in `0.0..=1.0`.
    pub progress: f32,
    /// Lifecycle status of the underlying motion channel.
    pub status: MotionStatus,
}

impl SampledPresence {
    /// Unmounted resting state (`Absent`, `progress = 0.0`, `Finished`).
    pub const ABSENT: Self = Self {
        phase: PresencePhase::Absent,
        progress: 0.,
        status: MotionStatus::Finished,
    };

    /// Returns `true` while the overlay should remain mounted in the tree
    /// (`Entering`, `Present`, or `Exiting`).
    pub const fn should_render(self) -> bool {
        !matches!(self.phase, PresencePhase::Absent)
    }

    /// Returns `true` while the overlay is transitioning out.
    pub const fn is_exiting(self) -> bool {
        matches!(self.phase, PresencePhase::Exiting)
    }

    /// Returns `true` while the presence transition is actively animating.
    pub const fn is_running(self) -> bool {
        self.status.is_running()
    }
}

/// Samples a keyed enter/exit overlay presence transition.
///
/// Clamps the transition duration to `0 ms` when `cx.reduce_motion()` is active
/// and uses Material Standard Decelerate easing (`(0.0, 0.0, 0.0, 1.0)`).
/// Returns [`SampledPresence::ABSENT`] when closed before first mount or once
/// fully exited.
pub fn overlay_presence(
    id: &ElementId,
    visible: bool,
    duration_ms: u64,
    window: &mut Window,
    cx: &mut App,
) -> SampledPresence {
    let mounted =
        window.use_keyed_state((id.clone(), "material-presence-mounted"), cx, |_, _| false);
    let was_mounted = *mounted.read(cx);
    if !visible && !was_mounted {
        return SampledPresence::ABSENT;
    }
    let effective_duration = if cx.reduce_motion() {
        Duration::ZERO
    } else {
        Duration::from_millis(duration_ms)
    };
    let sample = Presence::new((id.clone(), "material-presence"), visible)
        .transition(Transition::new(effective_duration).easing(MATERIAL_DECELERATE_EASING))
        .sample(window, cx);
    let render = visible || sample.progress > 0.;
    if was_mounted != render {
        mounted.update(cx, |mounted, _| *mounted = render);
    }
    if !render {
        return SampledPresence::ABSENT;
    }
    let phase = match sample.phase {
        BasePresencePhase::Absent => PresencePhase::Absent,
        BasePresencePhase::Entering => PresencePhase::Entering,
        BasePresencePhase::Present => PresencePhase::Present,
        BasePresencePhase::Exiting => PresencePhase::Exiting,
    };
    let status = match sample.status {
        BaseMotionStatus::Idle => MotionStatus::Idle,
        BaseMotionStatus::Delayed | BaseMotionStatus::Running => MotionStatus::Running,
        BaseMotionStatus::Finished => MotionStatus::Finished,
    };
    SampledPresence {
        phase,
        progress: sample.progress.clamp(0., 1.),
        status,
    }
}

/// Sanitizes an overlay scale factor so zero, negative, or non-finite scales cannot
/// produce division-by-zero layout sizes or degenerate transforms.
pub const fn sanitize_overlay_scale(scale: f32) -> f32 {
    if !scale.is_finite() || scale <= MIN_OVERLAY_SCALE {
        MIN_OVERLAY_SCALE
    } else {
        scale
    }
}

/// Sampled scale and alpha values for Material overlay enter/exit transitions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayMotion {
    /// Current overlay scale factor (typically `0.8..=1.0`, guarded against zero).
    pub scale: f32,
    /// Current overlay opacity in `0.0..=1.0`.
    pub alpha: f32,
}

impl OverlayMotion {
    /// Samples keyed spatial (scale) and effects (alpha) channels for an overlay.
    ///
    /// Returns `None` once closed and fully faded out.
    pub fn sample(id: &ElementId, open: bool, window: &mut Window, cx: &mut App) -> Option<Self> {
        let id = (id.clone(), "overlay-motion");
        let mounted = window.use_keyed_state(id.clone(), cx, |_, _| false);
        let initial = !*mounted.read(cx);
        if initial && !open {
            return None;
        }
        let scheme = current_material_theme(window, cx).motion;
        let reduced = cx.reduce_motion();
        let mut sample = |channel, kind, closed| {
            let id = (ElementId::from(id.clone()), channel);
            if initial {
                animate(id.clone(), closed, MotionSpec::Instant, window, cx);
            }
            animate(
                id,
                if open { 1. } else { closed },
                scheme.spec(kind, MotionSpeed::Fast, reduced),
                window,
                cx,
            )
        };
        let scale = sanitize_overlay_scale(sample("scale", MotionKind::Spatial, 0.8));
        let alpha = sample("alpha", MotionKind::Effects, 0.).clamp(0., 1.);
        let render = open || alpha > 0.;
        if initial == render {
            mounted.update(cx, |mounted, _| *mounted = render);
        }
        render.then_some(Self { scale, alpha })
    }

    /// Returns [`Self::scale`] clamped safely above zero for division and sizing.
    pub const fn safe_scale(self) -> f32 {
        sanitize_overlay_scale(self.scale)
    }

    /// Multiplies a logical pixel scalar by [`Self::safe_scale`].
    pub fn px(self, value: f32) -> Pixels {
        px(value * self.safe_scale())
    }

    /// Computes the prepaint origin for scaling `bounds` around normalized `pivot` (`0.0..=1.0`).
    pub fn origin(self, bounds: Bounds<Pixels>, pivot: Point<f32>) -> Point<Pixels> {
        let scale = self.safe_scale();
        bounds.origin
            + point(
                bounds.size.width * (1. - scale) * pivot.x,
                bounds.size.height * (1. - scale) * pivot.y,
            )
    }

    /// Scales an element's text size and line height proportionally to [`Self::safe_scale`].
    pub fn text<E: Styled>(self, element: E, window: &Window) -> E {
        let scale = self.safe_scale();
        let style = window.text_style();
        let rem = window.rem_size();
        element
            .text_size(style.font_size.to_pixels(rem) * scale)
            .line_height(style.line_height_in_pixels(rem) * scale)
    }
}

/// Preserves the full-size footprint for popup positioning while its scaled
/// child is prepainted around the resolved transform origin, with zero-scale protection.
pub struct ScaledOverlay<F> {
    child: AnyElement,
    motion: OverlayMotion,
    pivot: F,
    width: Option<Pixels>,
}

impl<F: Fn(Bounds<Pixels>) -> Point<f32> + 'static> ScaledOverlay<F> {
    /// Wraps `child` so it lays out at `motion.safe_scale()` while reserving full popup bounds.
    pub fn new(child: impl IntoElement, motion: OverlayMotion, pivot: F) -> Self {
        Self {
            child: child.into_any_element(),
            motion,
            pivot,
            width: None,
        }
    }

    /// Constrains the unscaled overlay footprint width.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Returns the sanitized scale factor used during layout and prepaint.
    pub const fn safe_scale(&self) -> f32 {
        self.motion.safe_scale()
    }
}

impl<F: Fn(Bounds<Pixels>) -> Point<f32> + 'static> Element for ScaledOverlay<F> {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let scale = self.motion.safe_scale();
        let measured = self.child.layout_as_root(
            Size {
                width: self.width.map_or(AvailableSpace::MaxContent, |width| {
                    AvailableSpace::Definite(width * scale)
                }),
                height: AvailableSpace::MaxContent,
            },
            window,
            cx,
        );
        let mut style = Style::default();
        style.size.width = self.width.unwrap_or(measured.width / scale).into();
        style.size.height = (measured.height / scale).into();
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child
            .prepaint_at(self.motion.origin(bounds, (self.pivot)(bounds)), window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
