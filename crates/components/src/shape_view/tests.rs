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

    let zero_period = MaterialShapeView::new(MaterialShape::Heart).breathing(0.1, Duration::ZERO);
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
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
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

    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(640.), px(480.)),
            ))),
            ..Default::default()
        },
        |_, cx| cx.new(|_| AllShapesHost),
    );

    cx.update_window(handle, |_, window, cx| {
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
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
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

    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(320.), px(240.)),
            ))),
            ..Default::default()
        },
        |_, cx| cx.new(|_| StaticHost),
    );

    cx.update_window(handle, |_, window, cx| {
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
fn animated_shape_advances_when_visible_and_respects_reduced_motion(cx: &mut gpui::TestAppContext) {
    use gpui::{AppContext, Context, Entity, Render, WindowBounds, WindowOptions};
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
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
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(false);
    });
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(320.), px(240.)),
            ))),
            ..Default::default()
        },
        move |_, cx| cx.new(|_| AnimatedHost { motion: host_slot }),
    );

    cx.update_window(handle, |_, window, _| {
        window.activate_window();
    })
    .unwrap();
    cx.run_until_parked();

    let (initial_angle, initial_scale, initial_frames) = cx
        .update_window(handle, |_, window, cx| {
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
        .update_window(handle, |_, window, cx| {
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
        .update_window(handle, |_, window, cx| {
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
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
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
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(false);
    });
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(320.), px(240.)),
            ))),
            ..Default::default()
        },
        move |_, cx| cx.new(|_| OffscreenHost { motion: host_slot }),
    );

    cx.update_window(handle, |_, window, _| {
        window.activate_window();
    })
    .unwrap();
    cx.run_until_parked();

    cx.update_window(handle, |_, window, cx| {
        assert!(window.is_window_active());
        assert!(window.is_visible());
        window.render_frame(cx);
    })
    .unwrap();

    cx.executor().advance_clock(Duration::from_secs(2));
    let (visible, frame_requests, elapsed) = cx
        .update_window(handle, |_, window, cx| {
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

#[test]
fn static_shadow_elevation_is_suppressed_for_transparent_or_non_finite_fill() {
    assert_eq!(
        resolved_static_shadow_elevation(None, Elevation::Level3),
        Elevation::Level3
    );
    assert_eq!(
        resolved_static_shadow_elevation(Some(gpui::rgb(0x336699).into()), Elevation::Level3),
        Elevation::Level3
    );
    assert_eq!(
        resolved_static_shadow_elevation(Some(gpui::transparent_black()), Elevation::Level3),
        Elevation::Level0
    );
    assert_eq!(
        resolved_static_shadow_elevation(
            Some(gpui::Hsla {
                h: 0.,
                s: 0.,
                l: 0.,
                a: f32::NAN,
            }),
            Elevation::Level3
        ),
        Elevation::Level0
    );
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn animated_shape_skips_shadow_when_container_color_is_transparent(cx: &mut gpui::TestAppContext) {
    use gpui::{AppContext, Context, Entity, Render, WindowBounds, WindowOptions};
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
    use gpui_material_theme::MaterialTheme;

    struct ShadowHost {
        transparent_motion: Rc<RefCell<Option<Entity<ShapeViewMotion>>>>,
        opaque_motion: Rc<RefCell<Option<Entity<ShapeViewMotion>>>>,
    }

    impl Render for ShadowHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .gap_4()
                .p_4()
                .child(
                    MaterialShapeView::animated("transparent-shape", MaterialShape::Sunny)
                        .size(px(64.))
                        .container_color(gpui::transparent_black())
                        .shadow_elevation(Elevation::Level3)
                        .rotate_period(Duration::from_secs(8))
                        .observe_motion(self.transparent_motion.clone()),
                )
                .child(
                    MaterialShapeView::animated("opaque-shape", MaterialShape::Sunny)
                        .size(px(64.))
                        .shadow_elevation(Elevation::Level3)
                        .rotate_period(Duration::from_secs(8))
                        .observe_motion(self.opaque_motion.clone()),
                )
        }
    }

    let transparent_slot: Rc<RefCell<Option<Entity<ShapeViewMotion>>>> =
        Rc::new(RefCell::new(None));
    let opaque_slot: Rc<RefCell<Option<Entity<ShapeViewMotion>>>> = Rc::new(RefCell::new(None));
    let host_transparent = transparent_slot.clone();
    let host_opaque = opaque_slot.clone();
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(false);
    });
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(320.), px(200.)),
            ))),
            ..Default::default()
        },
        move |_, cx| {
            cx.new(|_| ShadowHost {
                transparent_motion: host_transparent,
                opaque_motion: host_opaque,
            })
        },
    );

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
        let transparent_paints = transparent_slot
            .borrow()
            .clone()
            .expect("transparent motion entity")
            .read(cx)
            .shadow_paints;
        let opaque_paints = opaque_slot
            .borrow()
            .clone()
            .expect("opaque motion entity")
            .read(cx)
            .shadow_paints;
        assert_eq!(
            transparent_paints, 0,
            "transparent animated MaterialShapeView must not paint shadows"
        );
        assert!(
            opaque_paints >= 1,
            "opaque animated MaterialShapeView should still paint shadows"
        );
    })
    .unwrap();
}
