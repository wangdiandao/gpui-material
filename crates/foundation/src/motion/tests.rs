use std::time::Duration;

use gpui::{Bounds, point, px, size};
use gpui_material_theme::{CubicBezier, MotionSpec, Spring};
use web_time::Instant;

use super::{
    ChannelState, LoopClock, MotionStatus, OverlayMotion, RetargetTransition, ScaledOverlay,
    clamp_sliding_span, sanitize_overlay_scale, spring_config,
};

#[test]
fn spring_config_rejects_invalid_and_overflowing_parameters() {
    for (stiffness, damping) in [
        (0., 1.),
        (-1., 1.),
        (f32::NAN, 1.),
        (f32::INFINITY, 1.),
        (f32::from_bits(1), 1.),
        (400., -0.5),
        (400., f32::NAN),
    ] {
        assert!(
            spring_config(Spring {
                damping_ratio: damping,
                stiffness,
            })
            .is_none()
        );
    }
    assert!(
        spring_config(Spring {
            damping_ratio: 0.9,
            stiffness: 400.,
        })
        .is_some()
    );
}

#[test]
fn loop_clock_holds_phase_while_paused_and_resets_under_reduced_motion() {
    let t0 = Instant::now();
    let at = |ms| t0 + Duration::from_millis(ms);
    let mut clock = LoopClock::default();

    assert_eq!(clock.advance(at(0), true, false), Duration::ZERO);
    assert_eq!(
        clock.advance(at(120), true, false),
        Duration::from_millis(120)
    );
    // Pause while clipped off-screen or inactive.
    assert_eq!(
        clock.advance(at(120), false, false),
        Duration::from_millis(120)
    );
    // Long idle period does not advance elapsed time.
    assert_eq!(
        clock.advance(at(5_000), true, false),
        Duration::from_millis(120)
    );
    assert_eq!(
        clock.advance(at(5_080), true, false),
        Duration::from_millis(200)
    );
    // Reduced motion resets cleanly.
    assert_eq!(clock.advance(at(5_100), true, true), Duration::ZERO);
    assert_eq!(clock.elapsed(), Duration::ZERO);
}

#[test]
fn retarget_transition_shortens_mid_flight_reversals_and_settles_on_reduced_motion() {
    let t0 = Instant::now();
    let at = |ms| t0 + Duration::from_millis(ms);
    let linear = CubicBezier::LINEAR;
    let mut transition = RetargetTransition::settled(0.0);

    transition.animate_to(1.0, Duration::from_millis(200), linear, at(0), false);
    assert!(transition.is_animating());

    // Advance to 25% (50 ms of 200 ms).
    let (v, running) = transition.sample(at(50), false);
    assert!(running);
    assert!((v - 0.25).abs() < 1e-4);

    // Reverse back to 0.0: duration must shorten to 25% (50 ms), not full 200 ms.
    transition.animate_to(0.0, Duration::from_millis(200), linear, at(50), false);
    let (mid, running) = transition.sample(at(75), false);
    assert!(running);
    assert!((mid - 0.125).abs() < 1e-3, "mid={mid}");

    let (end, running) = transition.sample(at(100), false);
    assert!(!running);
    assert_eq!(end, 0.0);

    // Mid-flight reduced motion settles immediately to target.
    transition.animate_to(1.0, Duration::from_millis(200), linear, at(100), false);
    let (_, running) = transition.sample(at(120), false);
    assert!(running);
    let (settled, running) = transition.sample(at(130), true);
    assert!(!running);
    assert_eq!(settled, 1.0);
}

#[test]
fn spring_channel_preserves_velocity_across_reversal_and_hands_off_to_tween() {
    let t0 = Instant::now();
    let at = |ms| t0 + Duration::from_millis(ms);
    let spring = MotionSpec::Spring(Spring {
        damping_ratio: 0.9,
        stiffness: 700.,
    });
    let tween = MotionSpec::Tween {
        duration_ms: 200,
        easing: CubicBezier {
            x1: 0.0,
            y1: 0.0,
            x2: 1.0,
            y2: 1.0,
        },
    };

    let mut channel = ChannelState::settled(0.0);
    let s0 = channel.step(1.0, spring, at(0), false);
    assert_eq!(s0.status, MotionStatus::Running);
    let s1 = channel.step(1.0, spring, at(32), false);
    assert!(s1.value > 0.05 && s1.value < 1.0);

    // Reverse mid-flight: positive velocity carries slightly forward before turning back,
    // never snapping back to 0 or jumping discontinuously.
    let rev0 = channel.step(0.0, spring, at(32), false);
    assert!((rev0.value - s1.value).abs() < 1e-4);
    let rev1 = channel.step(0.0, spring, at(40), false);
    assert!(rev1.status == MotionStatus::Running);

    // Switch mid-flight from spring to tween without jumping.
    let handoff = channel.step(1.0, tween, at(40), false);
    assert!((handoff.value - rev1.value).abs() < 1e-4);
    assert_eq!(handoff.status, MotionStatus::Running);

    // Mid-flight reduced motion snaps cleanly to target and stops running.
    let reduced = channel.step(1.0, tween, at(60), true);
    assert_eq!(reduced.value, 1.0);
    assert_eq!(reduced.status, MotionStatus::Finished);
}

#[test]
fn non_finite_targets_settle_immediately_without_running() {
    let t0 = Instant::now();
    let spring = MotionSpec::Spring(Spring {
        damping_ratio: 0.9,
        stiffness: 700.,
    });

    let mut channel = ChannelState::settled(0.5);
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let sample = channel.step(invalid, spring, t0, false);
        assert_eq!(sample.value, 0.5);
        assert!(!sample.is_running());
    }

    let mut transition = RetargetTransition::settled(0.25);
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        transition.animate_to(
            invalid,
            Duration::from_millis(200),
            CubicBezier::LINEAR,
            t0,
            false,
        );
        assert!(!transition.is_animating());
        assert_eq!(transition.value(), 0.25);
    }
    assert!(MotionStatus::Running.is_running());
    assert!(!MotionStatus::Running.is_settled());
    assert!(MotionStatus::Idle.is_settled());
    assert!(MotionStatus::Finished.is_settled());
    assert_ne!(
        std::any::TypeId::of::<MotionStatus>(),
        std::any::TypeId::of::<gpui_base::motion::MotionStatus>()
    );
}

#[test]
fn overlay_motion_and_scaled_overlay_protect_bounds_and_zero_scale() {
    assert!(sanitize_overlay_scale(0.0) > 0.0);
    assert!(sanitize_overlay_scale(-1.0) > 0.0);
    assert!(sanitize_overlay_scale(f32::NAN) > 0.0);
    assert_eq!(sanitize_overlay_scale(0.85), 0.85);

    let zero_motion = OverlayMotion {
        scale: 0.0,
        alpha: 0.5,
    };
    assert!(zero_motion.safe_scale() > 0.0);
    assert!(f32::from(zero_motion.px(100.0)).is_finite());

    let bounds = Bounds::new(point(px(10.), px(20.)), size(px(100.), px(50.)));
    let half_motion = OverlayMotion {
        scale: 0.5,
        alpha: 1.0,
    };
    assert_eq!(
        half_motion.origin(bounds, point(0.5, 0.5)),
        point(px(35.), px(32.5))
    );

    let scaled = ScaledOverlay::new(gpui::div(), zero_motion, |_| point(0.5, 0.5));
    assert!(scaled.safe_scale() > 0.0);
}

#[test]
fn sampled_presence_helpers_match_phase_and_status() {
    use super::{PresencePhase, SampledPresence};

    assert!(!SampledPresence::ABSENT.should_render());
    assert!(!SampledPresence::ABSENT.is_exiting());
    assert!(!SampledPresence::ABSENT.is_running());

    let entering = SampledPresence {
        phase: PresencePhase::Entering,
        progress: 0.4,
        status: MotionStatus::Running,
    };
    assert!(entering.should_render());
    assert!(!entering.is_exiting());
    assert!(entering.is_running());

    let exiting = SampledPresence {
        phase: PresencePhase::Exiting,
        progress: 0.5,
        status: MotionStatus::Running,
    };
    assert!(exiting.should_render());
    assert!(exiting.is_exiting());
    assert!(exiting.is_running());
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn overlay_presence_clamps_to_zero_duration_under_reduced_motion(cx: &mut gpui::TestAppContext) {
    use std::{cell::Cell, rc::Rc};

    use gpui::{AppContext, Context, ElementId, IntoElement, Render, Window, WindowOptions, div};
    use gpui_material_theme::MaterialTheme;

    use super::{PresencePhase, SampledPresence, overlay_presence};
    use crate::{
        MaterialRoot, ReduceMotionPreference, set_reduce_motion_preference,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };

    struct PresenceProbe {
        visible: bool,
        last: Rc<Cell<Option<SampledPresence>>>,
    }

    impl Render for PresenceProbe {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let id = ElementId::from("reduced-presence");
            let sample = overlay_presence(&id, self.visible, 240, window, cx);
            self.last.set(Some(sample));
            div()
        }
    }

    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    let last = Rc::new(Cell::new(None));
    let probe_last = last.clone();
    let (handle, view) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
        cx.new(|_| PresenceProbe {
            visible: false,
            last: probe_last,
        })
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
    let closed_initial = last.get().expect("initial sample recorded");
    assert_eq!(closed_initial.phase, PresencePhase::Absent);
    assert!(!closed_initial.should_render());

    cx.update(|cx| {
        view.update(cx, |probe, cx| {
            probe.visible = true;
            cx.notify();
        });
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
    let opened = last.get().expect("opened sample recorded");
    assert!(opened.should_render());
    assert_eq!(opened.progress, 1.0);
    assert!(!opened.is_running());

    cx.update(|cx| {
        view.update(cx, |probe, cx| {
            probe.visible = false;
            cx.notify();
        });
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
    let closed = last.get().expect("closed sample recorded");
    assert_eq!(closed.phase, PresencePhase::Absent);
    assert_eq!(closed.progress, 0.0);
    assert!(!closed.should_render());
}

#[test]
fn clamp_sliding_span_keeps_overshoot_within_track_and_handles_edge_cases() {
    // Interior span passes through unchanged.
    assert_eq!(
        clamp_sliding_span(px(40.), px(60.), px(15.), px(200.)),
        (px(40.), px(60.))
    );
    // Left overshoot clamps flush to min_x while preserving capsule width.
    assert_eq!(
        clamp_sliding_span(px(11.), px(59.), px(15.), px(200.)),
        (px(15.), px(59.))
    );
    // Right overshoot clamps flush to max_x while preserving capsule width.
    assert_eq!(
        clamp_sliding_span(px(152.), px(60.), px(15.), px(200.)),
        (px(140.), px(60.))
    );
    // Width wider than the entire track clamps to the track span.
    assert_eq!(
        clamp_sliding_span(px(-10.), px(300.), px(15.), px(200.)),
        (px(15.), px(185.))
    );
    // Negative, inverted, or non-finite inputs stay bounded and non-negative.
    assert_eq!(
        clamp_sliding_span(px(20.), px(-5.), px(15.), px(200.)),
        (px(20.), px(0.))
    );
    assert_eq!(
        clamp_sliding_span(px(20.), px(50.), px(100.), px(50.)),
        (px(100.), px(0.))
    );
    assert_eq!(
        clamp_sliding_span(px(f32::NAN), px(f32::INFINITY), px(15.), px(200.)),
        (px(15.), px(0.))
    );
    assert_eq!(
        clamp_sliding_span(px(20.), px(50.), px(f32::NAN), px(200.)),
        (px(0.), px(0.))
    );
}
