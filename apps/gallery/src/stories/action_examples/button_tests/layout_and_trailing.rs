use gpui::{
    App, AppContext, Context, ElementId, Hsla, InputEvent, InteractiveElement, IntoElement,
    KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Render, Styled, TestAppContext, Window, WindowOptions, div, px, rgb, size,
};
use gpui_base::{TestSupportExt, test_support::find};
use gpui_material::{
    Button, ButtonColors, ToggleButton,
    foundation::{MaterialRoot, set_window_material_theme, window_material_theme},
    theme::Direction,
};

#[gpui::test]
fn toggle_button_full_width_custom_height_and_trailing_content_layout_rtl_and_morphing(
    cx: &mut TestAppContext,
) {
    const HERO_OFF: u32 = 0x2a3140;
    const HERO_ON: u32 = 0x1b5e43;
    const CENTERED_BG: u32 = 0x3b486b;

    struct HeroToggleView {
        selected: bool,
        requests: Vec<bool>,
    }

    impl Render for HeroToggleView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity();
            div()
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div().w(px(360.)).flex().flex_col().gap_3().child(
                        ToggleButton::filled("hero-toggle", "Protection", self.selected)
                            .full_width(true)
                            .height(px(58.))
                            .colors(ButtonColors {
                                container: Some(rgb(HERO_OFF).into()),
                                checked_container: Some(rgb(HERO_ON).into()),
                                ..Default::default()
                            })
                            .leading_icon(div().id("hero-leading").test_support().size(px(16.)))
                            .trailing_icon(
                                div().id("hero-ignored-icon").test_support().size(px(16.)),
                            )
                            .trailing_content(
                                div().id("hero-pill").test_support().w(px(72.)).h(px(24.)),
                            )
                            .on_change(move |next, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.requests.push(next);
                                    this.selected = next;
                                    cx.notify();
                                });
                            }),
                    ),
                )
                .child(
                    div().w(px(360.)).child(
                        ToggleButton::tonal("centered-full", "Centered", false)
                            .full_width(true)
                            .height(px(58.))
                            .colors(ButtonColors {
                                container: Some(rgb(CENTERED_BG).into()),
                                ..Default::default()
                            })
                            .content(
                                div()
                                    .id("centered-label")
                                    .test_support()
                                    .w(px(80.))
                                    .h(px(20.)),
                            ),
                    ),
                )
        }
    }

    let mut entity = None;
    let handle = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
            let e = cx.new(|_| HeroToggleView {
                selected: false,
                requests: Vec::new(),
            });
            entity = Some(e.clone());
            e
        })
        .unwrap()
    });
    let view = entity.unwrap();

    cx.simulate_window_scale_factor_change(handle.into(), 1.);
    cx.update_window(handle.into(), |_, window, _| window.activate_window())
        .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        let draw = |window: &mut Window, cx: &mut App| {
            window.refresh();
            window.draw(cx).clear(cx);
        };
        let quad = |fill: u32, window: &Window| {
            let fill: Hsla = rgb(fill).into();
            crate::painted_quads(window)
                .into_iter()
                .find(|quad| quad.background == fill.into())
                .unwrap_or_else(|| panic!("missing container quad for color {fill:?}"))
        };

        draw(window, cx);

        // 1. Full width (360px) and custom height (58px) on both outer bounds and painted surface.
        let hero_bounds = find(window, &[], &"hero-toggle".into()).unwrap().bounds();
        assert_eq!(hero_bounds.size, size(px(360.), px(58.)));
        let hero_quad = quad(HERO_OFF, window);
        assert_eq!(hero_quad.bounds.size, size(px(360.).scale(1.), px(58.).scale(1.)));
        // Round resting shape resolves CornerRole::Full against 58px height => 29px radius.
        assert_eq!(hero_quad.corner_radii.top_left, px(29.).scale(1.));

        // 2. trailing_content takes precedence over trailing_icon and is NOT clamped to 20x20.
        assert!(find(window, &[], &"hero-ignored-icon".into()).is_none());
        let leading = find(window, &[], &"hero-leading".into()).unwrap().bounds();
        let pill = find(window, &[], &"hero-pill".into()).unwrap().bounds();
        assert_eq!(pill.size, size(px(72.), px(24.)));

        // 3. LTR split alignment: leading icon on left, trailing pill on right with wide gap.
        let left_margin = f32::from(leading.left() - hero_bounds.left());
        let right_margin = f32::from(hero_bounds.right() - pill.right());
        assert!((left_margin - 18.).abs() <= 2., "left_margin={left_margin}");
        assert!((right_margin - 16.).abs() <= 2., "right_margin={right_margin}");
        assert!(
            pill.left() > leading.right() + px(120.),
            "LTR split must push trailing content to the right edge: leading={leading:?}, pill={pill:?}"
        );

        // 4. Full width WITHOUT trailing_content keeps content centered.
        let centered_bounds = find(window, &[], &"centered-full".into()).unwrap().bounds();
        let centered_label = find(window, &[], &"centered-label".into()).unwrap().bounds();
        assert_eq!(centered_bounds.size, size(px(360.), px(58.)));
        let centered_quad = quad(CENTERED_BG, window);
        assert_eq!(
            centered_quad.bounds.size,
            size(px(360.).scale(1.), px(58.).scale(1.))
        );
        let center_delta = (f32::from(centered_label.center().x)
            - f32::from(centered_bounds.center().x))
        .abs();
        assert!(center_delta <= 1., "centered content drifted by {center_delta}px");

        // 5. RTL mirrors leading icon to the right edge and trailing_content to the left edge.
        let mut rtl_theme = window_material_theme(window, cx).clone();
        rtl_theme.layout.direction = Direction::Rtl;
        set_window_material_theme(Some(rtl_theme), window, cx);
        draw(window, cx);

        let hero_rtl = find(window, &[], &"hero-toggle".into()).unwrap().bounds();
        let leading_rtl = find(window, &[], &"hero-leading".into()).unwrap().bounds();
        let pill_rtl = find(window, &[], &"hero-pill".into()).unwrap().bounds();
        let rtl_pill_left = f32::from(pill_rtl.left() - hero_rtl.left());
        let rtl_leading_right = f32::from(hero_rtl.right() - leading_rtl.right());
        assert!(
            (rtl_pill_left - 16.).abs() <= 2.,
            "rtl_pill_left={rtl_pill_left}"
        );
        assert!(
            (rtl_leading_right - 18.).abs() <= 2.,
            "rtl_leading_right={rtl_leading_right}"
        );
        assert!(
            leading_rtl.left() > pill_rtl.right() + px(120.),
            "RTL split must mirror leading to right and trailing to left: leading={leading_rtl:?}, pill={pill_rtl:?}"
        );

        // Restore LTR before testing click/keyboard toggle and corner morphing.
        let mut ltr_theme = window_material_theme(window, cx).clone();
        ltr_theme.layout.direction = Direction::Ltr;
        set_window_material_theme(Some(ltr_theme), window, cx);
        draw(window, cx);

        // 6. Pointer click toggles selected=true and morphs corners from 29px (Full) to 12px (Medium).
        let center = find(window, &[], &"hero-toggle".into())
            .unwrap()
            .bounds()
            .center();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: center,
                click_count: 1,
                first_mouse: false,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: center,
                click_count: 1,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        draw(window, cx);
        assert_eq!(view.read(cx).requests, vec![true]);
        assert_eq!(
            find(window, &[], &"hero-toggle".into()).unwrap().checked(),
            Some(true)
        );
        let checked_quad = quad(HERO_ON, window);
        assert_eq!(
            checked_quad.bounds.size,
            size(px(360.).scale(1.), px(58.).scale(1.))
        );
        assert_eq!(checked_quad.corner_radii.top_left, px(12.).scale(1.));

        // 7. Keyboard Space toggles back to false and triggers spring animation when motion is enabled.
        cx.set_reduce_motion(false);
        let space = Keystroke::parse_with_os("space", cx.platform_info().os).unwrap();
        window.dispatch_event(
            KeyDownEvent {
                keystroke: space.clone(),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(KeyUpEvent { keystroke: space }.to_platform_input(), cx);
        draw(window, cx);
        assert_eq!(view.read(cx).requests, vec![true, false]);
        assert_eq!(
            find(window, &[], &"hero-toggle".into()).unwrap().checked(),
            Some(false)
        );
        assert!(
            window.simulate_next_frame(cx) > 0,
            "toggle corner morphing should schedule spring frames with motion enabled"
        );
    })
    .unwrap();
}

#[gpui::test]
fn button_full_width_custom_height_trailing_content_and_loading_footprint(cx: &mut TestAppContext) {
    const TONAL_BG: u32 = 0x364463;
    const COMPACT_BG: u32 = 0x5c3a6e;
    const FALLBACK_BG: u32 = 0x265952;

    struct ButtonLayoutView {
        loading: bool,
        clicks: usize,
    }

    impl Render for ButtonLayoutView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity();
            div()
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div().w(px(360.)).child(
                        Button::tonal("tonal-hero", "Run Diagnostics")
                            .full_width(true)
                            .height(px(52.))
                            .colors(ButtonColors {
                                container: Some(rgb(TONAL_BG).into()),
                                ..Default::default()
                            })
                            .trailing_content(
                                div()
                                    .id("shortcut-hint")
                                    .test_support()
                                    .w(px(68.))
                                    .h(px(22.)),
                            )
                            .loading(self.loading)
                            .on_activate(move |_, cx| {
                                view.update(cx, |this, _| this.clicks += 1);
                            }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(
                            Button::filled("compact-height", "Compact")
                                .height(px(34.))
                                .colors(ButtonColors {
                                    container: Some(rgb(COMPACT_BG).into()),
                                    ..Default::default()
                                }),
                        )
                        .child(
                            Button::filled("invalid-height", "Fallback")
                                .height(px(f32::NAN))
                                .colors(ButtonColors {
                                    container: Some(rgb(FALLBACK_BG).into()),
                                    ..Default::default()
                                }),
                        ),
                )
        }
    }

    let mut entity = None;
    let handle = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
            let e = cx.new(|_| ButtonLayoutView {
                loading: false,
                clicks: 0,
            });
            entity = Some(e.clone());
            e
        })
        .unwrap()
    });
    let view = entity.unwrap();

    cx.simulate_window_scale_factor_change(handle.into(), 1.);
    cx.update_window(handle.into(), |_, window, _| window.activate_window())
        .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        let draw = |window: &mut Window, cx: &mut App| {
            window.refresh();
            window.draw(cx).clear(cx);
        };
        let quad = |fill: u32, window: &Window| {
            let fill: Hsla = rgb(fill).into();
            crate::painted_quads(window)
                .into_iter()
                .find(|quad| quad.background == fill.into())
                .unwrap_or_else(|| panic!("missing container quad for color {fill:?}"))
        };

        draw(window, cx);

        // 1. Tonal hero button fills 360px width, respects 52px height, and lays out trailing content cleanly.
        let resting_bounds = find(window, &[], &"tonal-hero".into()).unwrap().bounds();
        assert_eq!(resting_bounds.size, size(px(360.), px(52.)));
        assert_eq!(
            quad(TONAL_BG, window).bounds.size,
            size(px(360.).scale(1.), px(52.).scale(1.))
        );
        let hint = find(window, &[], &"shortcut-hint".into()).unwrap().bounds();
        assert_eq!(hint.size, size(px(68.), px(22.)));
        let trailing_margin = f32::from(resting_bounds.right() - hint.right());
        assert!(
            (trailing_margin - 16.).abs() <= 2.,
            "trailing_margin={trailing_margin}"
        );

        // 2. Compact custom height keeps requested visual height (34px) while preserving 48px target height.
        let compact_target = find(window, &[], &"compact-height".into())
            .unwrap()
            .bounds();
        assert_eq!(compact_target.size.height, px(48.));
        assert_eq!(
            quad(COMPACT_BG, window).bounds.size.height,
            px(34.).scale(1.)
        );

        // 3. Invalid NaN height falls back cleanly to default Small tier visual height (40px).
        assert_eq!(
            quad(FALLBACK_BG, window).bounds.size.height,
            px(40.).scale(1.)
        );

        // 4. Entering loading state preserves the exact 360x52 footprint, centers the spinner, and suppresses clicks.
        view.update(cx, |this, cx| {
            this.loading = true;
            cx.notify();
        });
        draw(window, cx);

        let loading_bounds = find(window, &[], &"tonal-hero".into()).unwrap().bounds();
        assert_eq!(loading_bounds.size, resting_bounds.size);
        assert_eq!(
            quad(TONAL_BG, window).bounds.size,
            size(px(360.).scale(1.), px(52.).scale(1.))
        );
        let spinner_id: ElementId = (ElementId::from("tonal-hero"), "loading-spinner").into();
        let spinner_bounds = find(window, &[], &spinner_id).unwrap().bounds();
        assert!(
            (f32::from(spinner_bounds.center().x) - f32::from(loading_bounds.center().x)).abs()
                <= 1.,
            "loading spinner should remain centered across full-width button"
        );

        let center = loading_bounds.center();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: center,
                click_count: 1,
                first_mouse: false,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: center,
                click_count: 1,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        draw(window, cx);
        assert_eq!(view.read(cx).clicks, 0);
    })
    .unwrap();
}
