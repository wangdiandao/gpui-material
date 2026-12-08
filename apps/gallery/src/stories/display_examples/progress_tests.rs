use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    AppContext, Bounds, Context, Hsla, IntoElement, ParentElement, Render, Role, Styled,
    TestAppContext, Window, div, point, px, rgb, size,
};
use gpui_base::test_support::find;
use gpui_material::test::TestAppContextExt as _;
use gpui_material::{
    CircularProgress, LinearProgress, ProgressCap, ProgressShape, ProgressStop, ProgressStroke,
    foundation::{set_window_material_theme, window_material_theme},
    theme::Direction,
};

fn ink(hex: u32) -> Hsla {
    rgb(hex).into()
}

const ACTIVE: u32 = 0x993b32;
const TRACK: u32 = 0xa9cdb8;
const MARKER: u32 = 0x36467f;
const WAVE: u32 = 0x803986;
const CIRCLE: u32 = 0x30687a;
const TINY: u32 = 0x809841;

struct Example {
    value: Option<f32>,
    speed: f32,
    stop_size: f32,
    stop: Rc<Cell<Option<ProgressStop>>>,
    wave_input: Rc<Cell<f32>>,
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let stop = self.stop.clone();
        let wave_input = self.wave_input.clone();
        let straight = LinearProgress::new("straight-line", "Transfer")
            .active_stroke(ProgressStroke {
                width: Some(px(8.)),
                color: Some(ink(ACTIVE)),
                cap: ProgressCap::Square,
            })
            .track_stroke(ProgressStroke {
                width: Some(px(2.)),
                color: Some(ink(TRACK)),
                cap: ProgressCap::Butt,
            })
            .gap(px(6.))
            .stop_size(px(self.stop_size))
            .draw_stop_indicator(move |marker, window, _| {
                stop.set(Some(marker));
                let larger = Bounds::new(
                    marker.bounds.origin - point(px(10.), px(10.)),
                    size(px(26.), px(26.)),
                );
                window.paint_quad(gpui::fill(larger, ink(MARKER)));
            });
        let wave = LinearProgress::new("wavy-line", "Wavy transfer")
            .shape(ProgressShape::Wavy)
            .active_stroke(ProgressStroke {
                width: Some(px(6.)),
                color: Some(ink(WAVE)),
                ..Default::default()
            })
            .wave_amplitude_by(move |progress| {
                wave_input.set(progress);
                if progress == 0. { 1. } else { progress }
            })
            .wavelength(px(18.))
            .wave_speed(px(self.speed))
            .stop_size(px(0.));
        let flat_circle =
            CircularProgress::new("flat-circle", "Sync").active_stroke(ProgressStroke {
                width: Some(px(6.)),
                color: Some(ink(CIRCLE)),
                ..Default::default()
            });
        let wavy_circle = CircularProgress::new("wavy-circle", "Wavy sync")
            .shape(ProgressShape::Wavy)
            .active_stroke(ProgressStroke {
                width: Some(px(7.)),
                color: Some(ink(CIRCLE)),
                ..Default::default()
            })
            .track_stroke(ProgressStroke {
                width: Some(px(2.)),
                cap: ProgressCap::Square,
                ..Default::default()
            })
            .gap(px(3.))
            .wave_amplitude(0.8)
            .wave_speed(px(self.speed))
            .wavelength(px(23.));
        let linear = |control: LinearProgress| match self.value {
            Some(value) => control.value(value),
            None => control.value(0.5).indeterminate(),
        };
        let circular = |control: CircularProgress| match self.value {
            Some(value) => control.value(value),
            None => control.value(0.5).indeterminate(),
        };
        div()
            .w(px(120.))
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .child(linear(LinearProgress::new(
                "default-line",
                "Default transfer",
            )))
            .child(linear(wave))
            .child(linear(straight))
            .child(circular(flat_circle))
            .child(circular(wavy_circle))
            .child(
                div().w(px(2.)).child(
                    LinearProgress::new("tiny-line", "Tiny")
                        .value(1.0)
                        .stop_size(px(50.))
                        .active_stroke(ProgressStroke {
                            width: Some(px(32.)),
                            color: Some(ink(TINY)),
                            ..Default::default()
                        }),
                ),
            )
    }
}

fn draw(window: &mut Window, cx: &mut gpui::App) -> usize {
    window.simulate_next_frame(cx);
    window.refresh();
    window.draw(cx).clear(cx);
    window.simulate_next_frame(cx)
}

fn footprints(window: &Window) {
    for (id, label, height) in [
        ("default-line", "Default transfer", 4.),
        ("straight-line", "Transfer", 8.),
        ("wavy-line", "Wavy transfer", 12.),
        ("flat-circle", "Sync", 40.),
        ("wavy-circle", "Wavy sync", 48.),
    ] {
        let node = find(window, &[], &id.into()).unwrap();
        assert_eq!(node.role(), Some(Role::ProgressIndicator));
        assert_eq!(node.label(), Some(label));
        assert_eq!(node.focused(), None);
        assert_eq!(node.bounds().size.height, px(height));
    }
}

fn quads(window: &Window, tint: u32) -> Vec<gpui::Quad> {
    window
        .painted_quads()
        .into_iter()
        .filter(|quad| quad.background.as_solid() == Some(ink(tint)))
        .collect()
}

fn example(
    cx: &mut TestAppContext,
    reduced: bool,
) -> (gpui::AnyWindowHandle, gpui::Entity<Example>) {
    let view = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(reduced);

        cx.new(|_| Example {
            value: Some(0.5),
            speed: 0.,
            stop_size: 6.,
            stop: Rc::new(Cell::new(None)),
            wave_input: Rc::new(Cell::new(0.)),
        })
    });
    let view_for_window = view.clone();
    let handle = cx
        .open_material_window(Default::default(), move |_, _| view_for_window)
        .0
        .into();
    cx.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    cx.run_until_parked();
    (handle, view)
}

#[gpui::test]
fn facade_progress_paints_independent_strokes_and_clips_the_stop(cx: &mut TestAppContext) {
    let (handle, view) = example(cx, true);
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update_window(handle, |_, window, cx| {
            let mut theme = window_material_theme(window, cx).clone();
            theme.layout.direction = direction;
            set_window_material_theme(Some(theme), window, cx);
            assert_eq!(draw(window, cx), 0);
            footprints(window);
            let node = find(window, &[], &"straight-line".into()).unwrap();
            let scale = window.scale_factor();
            let [active] = quads(window, ACTIVE).try_into().unwrap();
            let [track] = quads(window, TRACK).try_into().unwrap();
            let [marker] = quads(window, MARKER).try_into().unwrap();
            assert_eq!(
                active.bounds.size,
                size(px(64.).scale(scale), px(8.).scale(scale))
            );
            assert_eq!(track.bounds.size.height, px(2.).scale(scale));
            assert_eq!(active.corner_radii.top_left, px(0.).scale(scale));
            assert_eq!(track.corner_radii.top_left, px(0.).scale(scale));
            let gap = if direction == Direction::Ltr {
                track.bounds.left() - active.bounds.right()
            } else {
                active.bounds.left() - track.bounds.right()
            };
            assert_eq!(gap, px(6.).scale(scale));
            let stop = view.read(cx).stop.get().unwrap();
            assert_eq!(stop.direction, direction);
            assert_eq!(stop.cap, ProgressCap::Square);
            assert_eq!(stop.color, ink(ACTIVE));
            assert_eq!(stop.bounds.size, size(px(6.), px(6.)));
            assert_eq!(marker.content_mask.bounds, stop.bounds.scale(scale));
            if direction == Direction::Ltr {
                assert_eq!(stop.bounds.right(), node.bounds().right());
            } else {
                assert_eq!(stop.bounds.left(), node.bounds().left());
            }
            assert_eq!(
                quads(window, WAVE)[0].bounds.size.height,
                px(6.).scale(scale)
            );
            assert!(
                quads(window, CIRCLE)
                    .iter()
                    .any(|cap| cap.bounds.size.height == px(7.).scale(scale))
            );
            assert!(
                quads(window, TINY)
                    .iter()
                    .all(|cap| cap.bounds.size.width <= px(2.).scale(scale))
            );
        })
        .unwrap();
    }

    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |view, cx| {
            view.value = Some(1.5);
            view.stop_size = 0.;
            view.stop.set(None);
            cx.notify();
        });
        assert_eq!(draw(window, cx), 0);
        assert!(view.read(cx).stop.get().is_none());
        assert!(quads(window, MARKER).is_empty());
        assert!(quads(window, TRACK).is_empty());
        assert!(
            quads(window, CIRCLE).is_empty(),
            "full circles close without painting end caps"
        );
        assert_eq!(
            quads(window, ACTIVE)[0].bounds.size.width,
            px(120.).scale(window.scale_factor())
        );

        view.update(cx, |view, cx| {
            view.value = Some(-0.5);
            cx.notify();
        });
        assert_eq!(draw(window, cx), 0);
        assert!(quads(window, ACTIVE).is_empty());
        assert!(quads(window, WAVE).is_empty());
        assert_eq!(
            quads(window, TRACK)[0].bounds.size.width,
            px(120.).scale(window.scale_factor())
        );
    })
    .unwrap();
}

#[gpui::test]
fn facade_progress_retargets_and_releases_animation_when_steady(cx: &mut TestAppContext) {
    let (handle, view) = example(cx, false);
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(handle, |_, window, cx| draw(window, cx))
            .unwrap()
    };
    let edit = |cx: &mut TestAppContext, value, speed| {
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.value = value;
                view.speed = speed;
                view.stop.set(None);
                cx.notify();
            })
        });
    };
    let sample = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).wave_input.get());
    assert_eq!(frame(cx), 0, "flat and paused wavy progress are idle");
    edit(cx, Some(0.5), 13.);
    assert_eq!(frame(cx), 2, "only the two measured waves request frames");
    cx.executor().advance_clock(Duration::from_millis(145));
    assert_eq!(frame(cx), 2);
    edit(cx, Some(0.5), 0.);
    assert_eq!(frame(cx), 0, "zero speed halts wave frames");

    edit(cx, Some(0.9), 0.);
    assert!(frame(cx) > 0);
    cx.executor().advance_clock(Duration::from_millis(40));
    frame(cx);
    let before = sample(cx);
    assert!(before > 0.5 && before < 0.9);
    edit(cx, Some(0.2), 0.);
    frame(cx);
    assert!((sample(cx) - before).abs() < 0.001);
    cx.executor().advance_clock(Duration::from_secs(2));
    frame(cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    assert_eq!(frame(cx), 0);
    assert_eq!(sample(cx), 0.2);

    for mode in [None, Some(f32::NAN), Some(f32::INFINITY)] {
        edit(cx, mode, 12.);
        assert!(frame(cx) >= 4);
        assert_eq!(sample(cx), 0.);
        assert!(cx.update(|cx| view.read(cx).stop.get().is_none()));
    }
    cx.update(|cx| cx.set_reduce_motion(true));
    assert_eq!(
        frame(cx),
        0,
        "indeterminate progress stays idle under reduced motion"
    );
    cx.executor().advance_clock(Duration::from_secs(1));
    assert_eq!(frame(cx), 0);
    edit(cx, Some(0.5), 12.);
    assert_eq!(
        frame(cx),
        0,
        "measured values remain responsive while reduced"
    );
    assert_eq!(sample(cx), 0.5);
    assert!(cx.update(|cx| view.read(cx).stop.get().is_some()));
}

#[gpui::test]
fn progress_semantic_tone_applies_stroke_roles_and_yields_to_explicit_overrides(
    cx: &mut TestAppContext,
) {
    use gpui_material::{
        SemanticTone,
        foundation::color,
        theme::{Appearance, ColorRole, MaterialTheme},
    };

    struct TonedProgress;

    impl Render for TonedProgress {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(160.))
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    LinearProgress::new("danger-linear", "Danger upload")
                        .value(0.5)
                        .tone(SemanticTone::Danger),
                )
                .child(
                    CircularProgress::new("success-circular", "Success sync")
                        .value(0.5)
                        .tone(SemanticTone::Success),
                )
                .child(
                    LinearProgress::new("override-linear", "Override upload")
                        .value(0.5)
                        .tone(SemanticTone::Warning)
                        .active_stroke(ProgressStroke {
                            color: Some(ink(0x123456)),
                            ..Default::default()
                        })
                        .track_stroke(ProgressStroke {
                            color: Some(ink(0xabcdef)),
                            ..Default::default()
                        }),
                )
        }
    }

    cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let (handle, _) =
        cx.open_material_window(Default::default(), |_, cx| cx.new(|_| TonedProgress));

    cx.update_window(handle.into(), |_, window, cx| {
        let theme = MaterialTheme::baseline(Appearance::Light);
        let error = color(theme.colors.color(ColorRole::Error));
        let error_container = color(theme.colors.color(ColorRole::ErrorContainer));
        let success = color(theme.colors.color(ColorRole::Success));
        let warning = color(theme.colors.color(ColorRole::Warning));

        set_window_material_theme(Some(theme), window, cx);
        window.activate_window();
        draw(window, cx);

        let painted = window.painted_quads();
        assert!(painted.iter().any(|quad| quad.background == error.into()));
        assert!(
            painted
                .iter()
                .any(|quad| quad.background == error_container.into())
        );
        assert!(painted.iter().any(|quad| quad.background == success.into()));
        assert!(
            painted
                .iter()
                .any(|quad| quad.background == ink(0x123456).into())
        );
        assert!(
            painted
                .iter()
                .any(|quad| quad.background == ink(0xabcdef).into())
        );
        assert!(
            !painted.iter().any(|quad| quad.background == warning.into()),
            "explicit active_stroke color must override SemanticTone::Warning"
        );
    })
    .unwrap();
}

#[gpui::test]
fn determinate_wavy_progress_is_idle_by_default_and_respects_animate_determinate_wave(
    cx: &mut TestAppContext,
) {
    struct WavyMotionExample {
        value: Option<f32>,
        wave_speed: Option<f32>,
        animate_determinate_wave: Option<bool>,
    }

    impl Render for WavyMotionExample {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let mut linear = LinearProgress::new("idle-wavy-linear", "Wavy upload")
                .shape(ProgressShape::Wavy)
                .active_stroke(ProgressStroke {
                    color: Some(ink(WAVE)),
                    ..Default::default()
                })
                .stop_size(px(0.));
            let mut circular = CircularProgress::new("idle-wavy-circular", "Wavy sync")
                .shape(ProgressShape::Wavy)
                .active_stroke(ProgressStroke {
                    color: Some(ink(CIRCLE)),
                    ..Default::default()
                });
            if let Some(value) = self.value {
                linear = linear.value(value);
                circular = circular.value(value);
            } else {
                linear = linear.indeterminate();
                circular = circular.indeterminate();
            }
            if let Some(speed) = self.wave_speed {
                linear = linear.wave_speed(px(speed));
                circular = circular.wave_speed(px(speed));
            }
            if let Some(animate) = self.animate_determinate_wave {
                linear = linear.animate_determinate_wave(animate);
                circular = circular.animate_determinate_wave(animate);
            }
            div()
                .w(px(120.))
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(linear)
                .child(circular)
        }
    }

    let view = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(false);

        cx.new(|_| WavyMotionExample {
            value: Some(0.37),
            wave_speed: None,
            animate_determinate_wave: None,
        })
    });
    let view_for_window = view.clone();
    let handle = cx
        .open_material_window(Default::default(), move |_, _| view_for_window)
        .0
        .into();
    cx.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    cx.run_until_parked();

    let frame = |cx: &mut TestAppContext| {
        cx.update_window(handle, |_, window, cx| draw(window, cx))
            .unwrap()
    };
    let configure = |cx: &mut TestAppContext, value, wave_speed, animate_determinate_wave| {
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.value = value;
                view.wave_speed = wave_speed;
                view.animate_determinate_wave = animate_determinate_wave;
                cx.notify();
            });
        });
    };
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(Duration::from_secs(2));
        frame(cx);
        cx.executor().advance_clock(Duration::from_secs(1));
        frame(cx)
    };

    let distinct_caps = |window: &Window, tint: u32| {
        let mut caps: Vec<Bounds<gpui::ScaledPixels>> = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background.as_solid() == Some(ink(tint)))
            .map(|quad| quad.bounds)
            .collect();
        caps.sort_by(|left, right| {
            left.origin
                .x
                .partial_cmp(&right.origin.x)
                .unwrap()
                .then_with(|| left.origin.y.partial_cmp(&right.origin.y).unwrap())
        });
        caps.dedup();
        caps
    };

    // 1. Resting determinate wavy progress schedules 0 animation frames while painting wavy strokes.
    assert_eq!(
        frame(cx),
        0,
        "resting determinate wavy progress must not request animation frames by default"
    );
    cx.executor().advance_clock(Duration::from_millis(250));
    assert_eq!(frame(cx), 0);
    let initial_wave_caps = cx
        .update_window(handle, |_, window, _| {
            let scale = window.scale_factor();
            let linear_node = find(window, &[], &"idle-wavy-linear".into()).unwrap();
            let circular_node = find(window, &[], &"idle-wavy-circular".into()).unwrap();
            assert_eq!(linear_node.bounds().size.height, px(10.));
            assert_eq!(circular_node.bounds().size.height, px(48.));

            let linear_caps = distinct_caps(window, WAVE);
            let circular_caps = distinct_caps(window, CIRCLE);
            assert_eq!(
                linear_caps.len(),
                2,
                "wavy linear stroke paints two round end caps around the sine path"
            );
            assert!(
                linear_caps
                    .iter()
                    .all(|cap| cap.size == size(px(4.).scale(scale), px(4.).scale(scale))),
                "linear wavy caps should be 4px round end caps rather than a flat bar"
            );
            assert_eq!(
                circular_caps.len(),
                2,
                "wavy circular stroke paints two round end caps around the wavy arc"
            );
            linear_caps
                .iter()
                .map(|cap| cap.origin.y)
                .collect::<Vec<_>>()
        })
        .unwrap();

    // 2. Explicit animate_determinate_wave(true) enables determinate wavy phase progression.
    configure(cx, Some(0.37), None, Some(true));
    assert_eq!(
        frame(cx),
        2,
        "both linear and circular wavy indicators should animate when opted in"
    );
    cx.executor().advance_clock(Duration::from_millis(250));
    assert_eq!(frame(cx), 2);
    let moved_wave_caps = cx
        .update_window(handle, |_, window, _| {
            distinct_caps(window, WAVE)
                .iter()
                .map(|cap| cap.origin.y)
                .collect::<Vec<_>>()
        })
        .unwrap();
    assert_ne!(
        moved_wave_caps, initial_wave_caps,
        "wavy phase progression should shift painted wave endpoints"
    );

    // Reduced motion still suppresses determinate wave animation even when opted in.
    cx.update(|cx| cx.set_reduce_motion(true));
    assert_eq!(frame(cx), 0);
    cx.update(|cx| cx.set_reduce_motion(false));
    assert_eq!(frame(cx), 2);

    // Explicit wave_speed(0.) stays idle even when animate_determinate_wave(true) is set.
    configure(cx, Some(0.37), Some(0.), Some(true));
    assert_eq!(frame(cx), 0);

    // 3. Explicit wave_speed(18.) with animate_determinate_wave(false) is idle in determinate mode
    //    and animates in indeterminate mode.
    configure(cx, Some(0.37), Some(18.), Some(false));
    assert_eq!(
        frame(cx),
        0,
        "animate_determinate_wave(false) must override positive wave_speed in determinate mode"
    );
    configure(cx, None, Some(18.), Some(false));
    assert!(
        frame(cx) >= 2,
        "indeterminate wavy progress must still animate when animate_determinate_wave(false)"
    );
    cx.executor().advance_clock(Duration::from_secs(2));
    assert_eq!(frame(cx), 2);

    // 4. Indeterminate wavy progress animates by default and settles back to 0fps in determinate mode.
    configure(cx, None, None, None);
    assert_eq!(
        frame(cx),
        2,
        "indeterminate wavy progress animates by default"
    );
    configure(cx, Some(0.37), None, None);
    assert!(
        frame(cx) > 0,
        "indeterminate-to-determinate transition animates while morphing"
    );
    assert_eq!(
        settle(cx),
        0,
        "default determinate wavy progress settles to 0fps after mode transition completes"
    );
}
