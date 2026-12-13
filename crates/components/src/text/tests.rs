#[cfg(feature = "test-support")]
use gpui::ParentElement;
use gpui_material_theme::{Direction, Typography};

use super::{
    layout::{
        EllipsisCache, EllipsisKey, SUB_DEVICE_PIXEL_TOLERANCE, ceil_to_device_pixels,
        find_ellipsis_fit, fits_single_line_width, single_line_overflow_tolerance,
    },
    *,
};

#[test]
fn ellipsis_cache_reuses_results_and_misses_on_layout_changes() {
    let cache = EllipsisCache::default();
    let key = || EllipsisKey {
        text: "office 中文 العربية e\u{301} 👨‍👩‍👧‍👦".into(),
        width: px(120.),
        style: TypeRole::BodyLarge.style(TypographyEmphasis::Baseline),
        typography: Typography::default(),
        font_family: None,
        font_scale: 1.,
        scale_factor: 1.,
        font_revision: 0,
        tint: gpui::white(),
    };
    assert!(cache.get_or_shape(key(), |_| None).is_none());
    assert!(
        cache
            .get_or_shape(key(), |_| panic!("same layout must be reused"))
            .is_none()
    );

    for changed in [
        EllipsisKey {
            width: px(121.),
            ..key()
        },
        EllipsisKey {
            font_family: Some("JetBrains Mono".into()),
            ..key()
        },
        EllipsisKey {
            font_scale: 1.25,
            ..key()
        },
        EllipsisKey {
            scale_factor: 2.,
            ..key()
        },
        EllipsisKey {
            font_revision: 1,
            ..key()
        },
        EllipsisKey {
            tint: gpui::black(),
            ..key()
        },
    ] {
        let mut missed = false;
        cache.get_or_shape(changed, |_| {
            missed = true;
            None
        });
        assert!(missed);
    }
}

#[test]
fn binary_search_ellipsis_fit_matches_linear_reverse_truncation() {
    let text = "Material 3 Expressive 中文排版与省略号测试 — longer sample for logarithmic search";
    let ends: Vec<usize> = text
        .char_indices()
        .map(|(ix, _)| ix)
        .filter(|&ix| ix > 0)
        .collect();
    let max_probes = (usize::BITS - ends.len().leading_zeros()) as usize + 1;
    assert_eq!(find_ellipsis_fit(&[], Some), None);
    for max_bytes in 0..=text.len() + 5 {
        let linear = ends.iter().copied().rev().find(|&end| end <= max_bytes);
        let mut probes = 0usize;
        let binary = find_ellipsis_fit(&ends, |end| {
            probes += 1;
            (end <= max_bytes).then_some(end)
        });
        assert_eq!(binary, linear, "mismatch for max_bytes={max_bytes}");
        assert!(
            probes <= max_probes,
            "expected O(log N) probes <= {max_probes}, got {probes}"
        );
    }
}

#[test]
fn text_shorthands_and_muted_set_expected_role_and_color() {
    let cases = [
        (Text::display_large("a"), TypeRole::DisplayLarge),
        (Text::display_medium("a"), TypeRole::DisplayMedium),
        (Text::display_small("a"), TypeRole::DisplaySmall),
        (Text::headline_large("a"), TypeRole::HeadlineLarge),
        (Text::headline_medium("a"), TypeRole::HeadlineMedium),
        (Text::headline_small("a"), TypeRole::HeadlineSmall),
        (Text::title_large("a"), TypeRole::TitleLarge),
        (Text::title_medium("a"), TypeRole::TitleMedium),
        (Text::title_small("a"), TypeRole::TitleSmall),
        (Text::body_large("a"), TypeRole::BodyLarge),
        (Text::body_medium("a"), TypeRole::BodyMedium),
        (Text::body_small("a"), TypeRole::BodySmall),
        (Text::label_large("a"), TypeRole::LabelLarge),
        (Text::label_medium("a"), TypeRole::LabelMedium),
        (Text::label_small("a"), TypeRole::LabelSmall),
    ];
    for (text, expected_role) in cases {
        assert_eq!(text.role, expected_role);
        assert_eq!(text.color, None);
    }
    let muted = Text::body_medium("hint").muted();
    assert_eq!(muted.role, TypeRole::BodyMedium);
    assert_eq!(muted.color, Some(ColorRole::OnSurfaceVariant));
}

#[test]
fn truncate_to_container_monospace_and_font_family_builders_update_state() {
    let t = Text::new("host.internal")
        .wrap()
        .truncate_to_container()
        .monospace(true);
    assert!(t.truncate_to_container);
    assert!(!t.wrap);
    assert_eq!(t.max_width, None);
    assert!(t.monospace);
    assert_eq!(t.font_family, None);

    let t = t.font_family("JetBrains Mono");
    assert_eq!(t.font_family, Some("JetBrains Mono".into()));

    let t = t.font_family("   ");
    assert_eq!(t.font_family, None);

    let t = t.truncate(px(96.));
    assert!(!t.truncate_to_container);
    assert!(!t.wrap);
    assert_eq!(t.max_width, Some(px(96.)));

    let t = t.truncate_to_container().wrap();
    assert!(!t.truncate_to_container);
    assert!(t.wrap);
    assert_eq!(t.max_width, None);
}

#[test]
fn fractional_dpi_natural_width_and_overflow_tolerance() {
    fn round_half_toward_zero(value: f32) -> f32 {
        (value.abs() - 0.5).ceil().copysign(value)
    }

    let scales = [1.0_f32, 1.25, 1.5, 1.75, 2.0];
    let widths = [
        0.0_f32, 0.1, 1.0, 14.0, 48.0, 48.1, 48.7, 49.0, 49.8, 50.0, 51.0, 99.9, 100.0, 101.0,
        250.33,
    ];

    for scale in scales {
        assert_eq!(ceil_to_device_pixels(px(0.), scale), px(0.));
        assert_eq!(ceil_to_device_pixels(px(-4.), scale), px(0.));
        assert_eq!(ceil_to_device_pixels(px(f32::NAN), scale), px(0.));

        for width in widths {
            let natural = ceil_to_device_pixels(px(width), scale);
            let snapped_dp = round_half_toward_zero(f32::from(natural) * scale);
            let laid_out = px(snapped_dp / scale);
            assert!(
                laid_out >= px(width),
                "natural width {natural:?} snapped to {laid_out:?} < {width} at scale={scale}"
            );
            assert!(
                f32::from(laid_out) - width < 1. / scale + 1e-4,
                "natural width {natural:?} added >= 1 extra dp at width={width}, scale={scale}"
            );
        }

        // Exact fits and half-toward-zero pre-layout snapping losses never trigger ellipsis.
        assert!(fits_single_line_width(px(49.), px(49.), scale));
        for logical in [49.0_f32, 50.0, 101.0] {
            let snapped = px(round_half_toward_zero(logical * scale) / scale);
            assert!(
                fits_single_line_width(px(logical), snapped, scale),
                "expected snapped {snapped:?} to fit logical {logical} at scale={scale}"
            );
        }

        // Post-layout shortfall strictly below 1 device pixel still fits.
        let sub_dp = px(0.9 / scale);
        assert!(fits_single_line_width(px(50.), px(50.) - sub_dp, scale));

        // Genuine overflow of >= 1 logical pixel (and >= 1 device pixel) always ellipsizes.
        assert!(
            !fits_single_line_width(px(50.), px(49.), scale),
            "1 logical px overflow must ellipsize at scale={scale}"
        );
        assert!(
            !fits_single_line_width(px(50.), px(50. - 1. / scale), scale),
            "1 device px overflow must ellipsize at scale={scale}"
        );

        // Zero-width containers only fit zero-width text.
        assert!(fits_single_line_width(px(0.), px(0.), scale));
        assert!(!fits_single_line_width(px(0.25), px(0.), scale));
    }

    // Non-positive, non-finite, and sub-1x scale factors degrade safely.
    for invalid in [0.0_f32, -1.5, f32::NAN, f32::INFINITY] {
        assert_eq!(ceil_to_device_pixels(px(48.2), invalid), px(49.));
        assert_eq!(
            single_line_overflow_tolerance(invalid),
            px(SUB_DEVICE_PIXEL_TOLERANCE)
        );
    }
    assert_eq!(ceil_to_device_pixels(px(49.), 0.5), px(50.));
    assert_eq!(
        single_line_overflow_tolerance(0.5),
        px(SUB_DEVICE_PIXEL_TOLERANCE)
    );
    assert!(!fits_single_line_width(px(50.), px(49.), 0.5));
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn unconstrained_single_line_text_does_not_spuriously_ellipsize_at_fractional_dpi(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{AppContext, Context, Render, WindowOptions, div, size};
    use gpui_base::test_support::find;
    use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
    use gpui_material_theme::MaterialTheme;

    fn round_half_toward_zero(value: f32) -> f32 {
        (value.abs() - 0.5).ceil().copysign(value)
    }

    const SAMPLES: &[(&str, &str, TypeRole)] = &[
        ("u-cjk-1", "测试", TypeRole::BodyMedium),
        ("u-cjk-2", "文字截断", TypeRole::BodyMedium),
        ("u-cjk-3", "配置项名称", TypeRole::BodyLarge),
        ("u-cjk-4", "界面缩放比例测试", TypeRole::LabelLarge),
        ("u-en-1", "Settings", TypeRole::BodyLarge),
        ("u-en-2", "Profile", TypeRole::BodyMedium),
        ("u-en-3", "Overview", TypeRole::LabelLarge),
        ("u-en-4", "Notifications", TypeRole::TitleMedium),
        ("u-a-3", "aaa", TypeRole::BodyMedium),
        ("u-a-4", "aaaa", TypeRole::BodyMedium),
        ("u-a-5", "aaaaa", TypeRole::BodyMedium),
        ("u-a-6", "aaaaaa", TypeRole::BodyMedium),
        ("u-a-7", "aaaaaaa", TypeRole::BodyMedium),
        ("u-a-8", "aaaaaaaa", TypeRole::BodyMedium),
        ("u-a-9", "aaaaaaaaa", TypeRole::BodyMedium),
    ];

    struct Example;
    impl Render for Example {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(600.)).flex().flex_col().gap_1().children(
                SAMPLES
                    .iter()
                    .map(|&(id, text, role)| Text::new(text).role(role).id(id)),
            )
        }
    }

    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let (handle, _) =
        cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| Example));
    cx.simulate_window_resize(handle.into(), size(px(640.), px(640.)));

    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        cx.simulate_window_scale_factor_change(handle.into(), scale);
        cx.update_window(handle.into(), |_, window, cx| {
            assert_eq!(window.scale_factor(), scale);
            if let Some(cache) = cx.try_global::<EllipsisCache>() {
                cache.0.borrow_mut().fill_with(|| None);
            }

            let mut hit_legacy_ceil_hazard = false;
            let mut shaped_widths = Vec::with_capacity(SAMPLES.len());
            for &(id, text, role) in SAMPLES {
                let (_, shaped) = shape_single_line(
                    text.into(),
                    role.style(TypographyEmphasis::Baseline),
                    1.,
                    window.text_style().color,
                    window,
                    cx,
                )
                .expect("sample text should shape");
                let width = shaped.line().width;
                let legacy_snapped =
                    px(round_half_toward_zero(f32::from(width.ceil()) * scale) / scale);
                if legacy_snapped < width {
                    hit_legacy_ceil_hazard = true;
                }
                shaped_widths.push((id, text, width));
            }
            if matches!(scale, 1.25 | 1.5 | 1.75) {
                assert!(
                    hit_legacy_ceil_hazard,
                    "expected at least one sample to trigger the legacy ceil() rounding hazard at scale={scale}"
                );
            }

            window.refresh();
            window.draw(cx).clear(cx);

            for (id, text, shaped_width) in shaped_widths {
                let node = find(window, &[], &id.into()).unwrap();
                assert_eq!(node.label(), Some(text));
                assert!(
                    node.bounds().size.width >= shaped_width,
                    "natural-width text {id:?} ({text:?}) laid out at {:?} < shaped {:?} at scale={scale}",
                    node.bounds().size.width,
                    shaped_width
                );
            }

            if let Some(cache) = cx.try_global::<EllipsisCache>() {
                let entries = cache.0.borrow();
                for &(_, text, _) in SAMPLES {
                    assert!(
                        !entries
                            .iter()
                            .flatten()
                            .any(|(key, _)| key.text.as_ref() == text),
                        "unconstrained text {text:?} spuriously ellipsized at scale={scale}"
                    );
                }
            }
        })
        .unwrap();
    }
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn constrained_single_line_text_truncation_behavior_at_fractional_dpi(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{AppContext, Context, Render, WindowOptions, div, size};
    use gpui_base::test_support::find;
    use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
    use gpui_material_theme::MaterialTheme;

    const LONG_TRUNCATE: &str =
        "fractional-dpi-explicit-max-width-truncation-regression-sample.internal.example";
    const LONG_CONTAINER: &str =
        "fractional-dpi-container-constrained-truncation-regression-sample.internal.example";
    const TIGHT_OVERFLOW: &str = "Tight overflow label";
    const FIT_TRUNCATE: &str = "Fit exact truncate";
    const FIT_CONTAINER: &str = "Fit exact container";

    #[derive(Clone, Copy)]
    enum OverflowCase {
        Explicit,
        Container,
        Tight,
    }

    struct Example {
        case: OverflowCase,
        tight_max: Pixels,
        fit_truncate_cap: Pixels,
        fit_container_cap: Pixels,
    }

    impl Render for Example {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let overflow_child = match self.case {
                OverflowCase::Explicit => Text::new(LONG_TRUNCATE)
                    .id("overflow-target")
                    .truncate(px(80.))
                    .into_any_element(),
                OverflowCase::Container => div()
                    .w(px(80.))
                    .child(
                        Text::new(LONG_CONTAINER)
                            .id("overflow-target")
                            .truncate_to_container(),
                    )
                    .into_any_element(),
                OverflowCase::Tight => Text::new(TIGHT_OVERFLOW)
                    .id("overflow-target")
                    .truncate(self.tight_max)
                    .into_any_element(),
            };
            div()
                .w(px(400.))
                .flex()
                .flex_col()
                .gap_2()
                .child(overflow_child)
                .child(
                    Text::new(FIT_TRUNCATE)
                        .id("fit-truncate")
                        .truncate(self.fit_truncate_cap),
                )
                .child(
                    div().w(self.fit_container_cap).child(
                        Text::new(FIT_CONTAINER)
                            .id("fit-container")
                            .truncate_to_container(),
                    ),
                )
        }
    }

    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let (handle, view) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        cx.new(|_| Example {
            case: OverflowCase::Explicit,
            tight_max: px(40.),
            fit_truncate_cap: px(200.),
            fit_container_cap: px(200.),
        })
    });
    cx.simulate_window_resize(handle.into(), size(px(480.), px(360.)));

    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        cx.simulate_window_scale_factor_change(handle.into(), scale);
        cx.update_window(handle.into(), |_, window, cx| {
            let style = TypeRole::BodyLarge.style(TypographyEmphasis::Baseline);
            let tint = window.text_style().color;
            let measure = |text: &str| {
                shape_single_line(text.into(), style, 1., tint, window, cx)
                    .expect("text should shape")
                    .1
                    .line()
                    .width
            };
            let tight_max = (measure(TIGHT_OVERFLOW) - px(2.)).max(px(16.));
            let fit_truncate_cap = measure(FIT_TRUNCATE).ceil();
            let fit_container_cap = measure(FIT_CONTAINER).ceil();

            for (case, expected_text, expected_cap) in [
                (OverflowCase::Explicit, LONG_TRUNCATE, Some(px(80.5))),
                (OverflowCase::Container, LONG_CONTAINER, Some(px(80.5))),
                (OverflowCase::Tight, TIGHT_OVERFLOW, None),
            ] {
                view.update(cx, |example, _| {
                    example.case = case;
                    example.tight_max = tight_max;
                    example.fit_truncate_cap = fit_truncate_cap;
                    example.fit_container_cap = fit_container_cap;
                });

                if let Some(cache) = cx.try_global::<EllipsisCache>() {
                    cache.0.borrow_mut().fill_with(|| None);
                }

                window.refresh();
                window.draw(cx).clear(cx);

                let overflow = find(window, &[], &"overflow-target".into()).unwrap();
                if let Some(cap) = expected_cap {
                    assert!(
                        overflow.bounds().size.width > px(0.)
                            && overflow.bounds().size.width <= cap,
                        "constrained text {expected_text:?} exceeded cap {cap:?} at scale={scale}: {:?}",
                        overflow.bounds().size.width
                    );
                }

                let cache = cx.global::<EllipsisCache>().0.borrow();
                let entries: Vec<_> = cache.iter().flatten().collect();
                assert_eq!(
                    entries.len(),
                    1,
                    "expected only {expected_text:?} in EllipsisCache at scale={scale}, got {} entries",
                    entries.len()
                );
                let (key, shaped) = entries[0];
                assert_eq!(key.text.as_ref(), expected_text);
                let shaped = shaped
                    .as_ref()
                    .expect("overflowing text should produce an ellipsized line");
                assert!(
                    shaped.line().text.ends_with('…'),
                    "expected trailing ellipsis for {expected_text:?} at scale={scale}, got {:?}",
                    shaped.line().text
                );
                assert!(
                    shaped.line().width <= overflow.bounds().size.width,
                    "ellipsized line {:?} exceeded {:?} at scale={scale}",
                    shaped.line().width,
                    overflow.bounds().size.width
                );
            }
        })
        .unwrap();
    }
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn truncate_to_container_constrains_layout_in_flex_and_fixed_containers(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{AppContext, Context, Render, WindowOptions, div, size};
    use gpui_base::test_support::find;
    use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
    use gpui_material_theme::MaterialTheme;

    const LONG_FLEX: &str =
        "production-eu-west-1-primary-database-cluster-node-0042.internal.example.com";
    const LONG_FIXED: &str =
        "staging-us-east-2-analytics-worker-pool-instance-0099.internal.example.com";
    const SHORT_TEXT: &str = "ok";

    struct Example;
    impl Render for Example {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .w(px(140.))
                        .child(
                            div().flex_1().min_w_0().child(
                                Text::new(LONG_FLEX)
                                    .id("flex-truncated")
                                    .truncate_to_container(),
                            ),
                        )
                        .child(
                            div()
                                .id("flex-sibling")
                                .test_support()
                                .w(px(36.))
                                .h(px(20.))
                                .flex_shrink_0(),
                        ),
                )
                .child(
                    div().w(px(120.)).child(
                        Text::new(LONG_FIXED)
                            .id("fixed-truncated")
                            .truncate_to_container(),
                    ),
                )
                .child(
                    div().w(px(200.)).child(
                        Text::new(SHORT_TEXT)
                            .id("short-container")
                            .truncate_to_container(),
                    ),
                )
        }
    }

    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default().direction(direction), cx);
        });
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| Example));
        cx.simulate_window_resize(handle.into(), size(px(400.), px(300.)));
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);

            let flex_text = find(window, &[], &"flex-truncated".into()).unwrap();
            let sibling = find(window, &[], &"flex-sibling".into()).unwrap();
            let fixed_text = find(window, &[], &"fixed-truncated".into()).unwrap();
            let short_text = find(window, &[], &"short-container".into()).unwrap();

            assert_eq!(flex_text.label(), Some(LONG_FLEX));
            assert!(
                flex_text.bounds().size.width > px(0.)
                    && flex_text.bounds().size.width <= px(104.5),
                "expected flex-truncated width <= 104px (direction={direction:?}), got {:?}",
                flex_text.bounds().size.width
            );
            assert!(
                sibling.bounds().right() <= px(140.5),
                "sibling pushed past 140px container: {:?}",
                sibling.bounds()
            );

            assert_eq!(fixed_text.label(), Some(LONG_FIXED));
            assert!(
                fixed_text.bounds().size.width > px(0.)
                    && fixed_text.bounds().size.width <= px(120.5),
                "expected fixed-truncated width <= 120px, got {:?}",
                fixed_text.bounds().size.width
            );

            assert_eq!(short_text.label(), Some(SHORT_TEXT));

            let cache = cx.global::<EllipsisCache>().0.borrow();
            for (expected_text, max_width) in [
                (LONG_FLEX, flex_text.bounds().size.width),
                (LONG_FIXED, fixed_text.bounds().size.width),
            ] {
                let entry = cache
                    .iter()
                    .flatten()
                    .find(|(key, _)| key.text.as_ref() == expected_text)
                    .unwrap_or_else(|| {
                        panic!("expected ellipsized cache entry for {expected_text}")
                    });
                let shaped = entry
                    .1
                    .as_ref()
                    .expect("long text should produce an ellipsized ShapedText");
                assert!(
                    shaped.line().text.ends_with('…'),
                    "expected trailing ellipsis, got {:?}",
                    shaped.line().text
                );
                assert!(
                    shaped.line().width <= max_width,
                    "ellipsized line width {:?} exceeded container width {:?}",
                    shaped.line().width,
                    max_width
                );
            }
            assert!(
                !cache
                    .iter()
                    .flatten()
                    .any(|(key, _)| key.text.as_ref() == SHORT_TEXT),
                "short text should not trigger ellipsization"
            );
        })
        .unwrap();
    }
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn monospace_and_font_family_render_in_single_line_truncated_and_wrapped_modes(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{AppContext, Context, Render, WindowOptions, div, size};
    use gpui_base::test_support::find;
    use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
    use gpui_material_theme::MaterialTheme;

    const MONO_LONG: &str = "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15";
    const CUSTOM_LONG: &str = "postgres://admin@db-replica-03.internal:5432/analytics_prod";
    const WRAP_SAMPLE: &str = "monospace wrapped paragraph with long tokens and multiple words that should wrap onto several lines inside a narrow container";

    struct Example;
    impl Render for Example {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(120.))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    Text::body_medium("127.0.0.1:8080")
                        .id("mono-single")
                        .monospace(true),
                )
                .child(
                    Text::body_medium(MONO_LONG)
                        .id("mono-truncate-container")
                        .monospace(true)
                        .truncate_to_container(),
                )
                .child(
                    Text::body_medium(CUSTOM_LONG)
                        .id("custom-truncate")
                        .monospace(true)
                        .font_family("JetBrains Mono")
                        .truncate(px(110.)),
                )
                .child(
                    Text::body_medium(WRAP_SAMPLE)
                        .id("mono-wrap")
                        .monospace(true)
                        .wrap(),
                )
                .child(
                    Text::body_medium(WRAP_SAMPLE)
                        .id("custom-wrap-clamped")
                        .font_family("JetBrains Mono")
                        .wrap()
                        .max_lines(2),
                )
        }
    }

    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let (handle, _) =
        cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| Example));
    cx.simulate_window_resize(handle.into(), size(px(360.), px(480.)));
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);

        let mono_single = find(window, &[], &"mono-single".into()).unwrap();
        let mono_trunc = find(window, &[], &"mono-truncate-container".into()).unwrap();
        let custom_trunc = find(window, &[], &"custom-truncate".into()).unwrap();
        let mono_wrap = find(window, &[], &"mono-wrap".into()).unwrap();
        let custom_wrap_clamped = find(window, &[], &"custom-wrap-clamped".into()).unwrap();

        assert_eq!(mono_single.label(), Some("127.0.0.1:8080"));
        assert!(mono_single.bounds().size.width > px(0.));

        assert!(
            mono_trunc.bounds().size.width > px(0.) && mono_trunc.bounds().size.width <= px(120.5)
        );
        assert!(
            custom_trunc.bounds().size.width > px(0.)
                && custom_trunc.bounds().size.width <= px(110.5)
        );
        assert!(
            custom_wrap_clamped.bounds().size.height < mono_wrap.bounds().size.height,
            "max_lines(2) with custom font_family should clamp wrapped height"
        );

        let expected_mono = monospace_font_family(cx);
        let cache = cx.global::<EllipsisCache>().0.borrow();
        let mono_entry = cache
            .iter()
            .flatten()
            .find(|(key, _)| key.text.as_ref() == MONO_LONG)
            .expect("expected ellipsized entry for monospace text");
        assert_eq!(mono_entry.0.font_family.as_ref(), Some(&expected_mono));

        let custom_entry = cache
            .iter()
            .flatten()
            .find(|(key, _)| key.text.as_ref() == CUSTOM_LONG)
            .expect("expected ellipsized entry for custom font_family text");
        assert_eq!(
            custom_entry.0.font_family.as_deref(),
            Some("JetBrains Mono")
        );
    })
    .unwrap();
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn anonymous_text_assigns_stable_unique_a11y_ids_for_single_line_and_wrapped(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{AppContext, Context, Render, WindowOptions, accesskit, div, size};
    use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
    use gpui_material_theme::MaterialTheme;

    fn make_helper_text(label: &str, wrap: bool) -> Text {
        let text = Text::body_medium(label);
        if wrap { text.wrap() } else { text }
    }

    struct FrameCounterView {
        count: usize,
    }

    impl Render for FrameCounterView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(240.))
                .flex()
                .flex_col()
                .gap_1()
                .child(Text::title_medium(format!("Count: {}", self.count)))
                .child(Text::body_medium("Wrapped static paragraph").wrap())
                .child(Text::body_medium("   "))
                .children((0..3).map(|_| Text::label_medium("Duplicate")))
        }
    }

    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let (handle_a, _) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        cx.new(|_| FrameCounterView { count: 1 })
    });
    let (handle_b, _) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        cx.new(|_| FrameCounterView { count: 10 })
    });

    // 1. Direct render inspection: both single-line and wrapped anonymous Text emit
    //    AccessibleTextElement with non-None ElementId, Role::Label, and value, while blank
    //    anonymous Text is omitted.
    let (single_id_1, wrap_id_1, dup_id_1, dup_id_2) = cx
        .update_window(handle_a.into(), |_, window, cx| {
            let mut single = Text::body_medium("Single line")
                .render(window, cx)
                .into_any_element();
            let single_el = single
                .downcast_mut::<AccessibleTextElement>()
                .expect("single-line anonymous Text should use AccessibleTextElement");
            let single_id = single_el.id().expect("a11y requires non-None ElementId");
            assert_eq!(single_el.a11y_role(), Some(Role::Label));
            assert!(single_el.source_location().is_some());
            let mut node = accesskit::Node::new(Role::Label);
            single_el.write_a11y_info(&mut node);
            assert_eq!(node.value(), Some("Single line"));

            let mut wrapped = Text::body_medium("Wrapped line")
                .wrap()
                .render(window, cx)
                .into_any_element();
            let wrapped_el = wrapped
                .downcast_mut::<AccessibleTextElement>()
                .expect("wrapped anonymous Text should use AccessibleTextElement");
            let wrap_id = wrapped_el.id().expect("a11y requires non-None ElementId");
            assert_eq!(wrapped_el.a11y_role(), Some(Role::Label));
            let mut wrap_node = accesskit::Node::new(Role::Label);
            wrapped_el.write_a11y_info(&mut wrap_node);
            assert_eq!(wrap_node.value(), Some("Wrapped line"));
            assert_ne!(single_id, wrap_id);

            let mut blank = Text::body_medium("   ")
                .render(window, cx)
                .into_any_element();
            assert!(
                blank.downcast_mut::<AccessibleTextElement>().is_none(),
                "blank anonymous Text should not emit an unnamed Role::Label"
            );

            // Same call site + identical value in the same frame must not collide.
            let mut dup_a = make_helper_text("OK", false)
                .render(window, cx)
                .into_any_element();
            let mut dup_b = make_helper_text("OK", true)
                .render(window, cx)
                .into_any_element();
            let id_a = dup_a
                .downcast_mut::<AccessibleTextElement>()
                .unwrap()
                .id()
                .unwrap();
            let id_b = dup_b
                .downcast_mut::<AccessibleTextElement>()
                .unwrap()
                .id()
                .unwrap();
            assert_ne!(
                id_a, id_b,
                "same-call-site siblings in one frame must get distinct ElementIds"
            );

            (single_id, wrap_id, id_a, id_b)
        })
        .unwrap();

    // After the effect cycle flushes, AnonymousTextIds must clean up window state so the next
    // frame starts cleanly with identical IDs (even when text content changes).
    cx.update(|cx| {
        assert!(
            cx.global::<AnonymousTextIds>().0.borrow().is_empty(),
            "deferred cleanup should remove per-window frame counters after flush"
        );
    });

    let (single_id_2, wrap_id_2, dup_id_1_next, dup_id_2_next) = cx
        .update_window(handle_a.into(), |_, window, cx| {
            // Use identical helper call sites across frames while changing the displayed value.
            let mut dup_a = make_helper_text("Updated OK", false)
                .render(window, cx)
                .into_any_element();
            let mut dup_b = make_helper_text("Updated OK 2", true)
                .render(window, cx)
                .into_any_element();
            let id_a = dup_a
                .downcast_mut::<AccessibleTextElement>()
                .unwrap()
                .id()
                .unwrap();
            let id_b = dup_b
                .downcast_mut::<AccessibleTextElement>()
                .unwrap()
                .id()
                .unwrap();

            // Simulate paint finishing and a second render within the same update_window
            // before cx.defer flushes.
            mark_anonymous_text_frame_painted(window.window_handle().window_id(), cx);
            let mut dup_a_redraw = make_helper_text("Redraw OK", false)
                .render(window, cx)
                .into_any_element();
            let id_a_redraw = dup_a_redraw
                .downcast_mut::<AccessibleTextElement>()
                .unwrap()
                .id()
                .unwrap();
            assert_eq!(
                id_a, id_a_redraw,
                "back-to-back redraws after paint should reset and preserve stable ElementIds"
            );

            (single_id_1.clone(), wrap_id_1.clone(), id_a, id_b)
        })
        .unwrap();
    assert_eq!(single_id_1, single_id_2);
    assert_eq!(wrap_id_1, wrap_id_2);
    assert_eq!(dup_id_1, dup_id_1_next);
    assert_eq!(dup_id_2, dup_id_2_next);

    // 2. Multi-window independence + full draw/paint cycle (including back-to-back draws).
    cx.simulate_window_resize(handle_a.into(), size(px(360.), px(240.)));
    cx.simulate_window_resize(handle_b.into(), size(px(360.), px(240.)));
    cx.update_window(handle_a.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.update_window(handle_b.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.update(|cx| {
        assert!(
            cx.global::<AnonymousTextIds>().0.borrow().is_empty(),
            "per-window counters should be cleared after draw effect flush"
        );
    });
}
