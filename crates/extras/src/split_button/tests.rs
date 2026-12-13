use std::{cell::RefCell, collections::HashMap};

use gpui::Radians;
use gpui_material_components::{ButtonColors, ControlElevations};
use gpui_material_theme::{Elevation, LogicalEdges};

use super::*;

thread_local! {
    static CHEVRON_ANGLES: RefCell<HashMap<ElementId, Radians>> = RefCell::new(HashMap::new());
}

pub(super) fn record_chevron_angle(id: &ElementId, angle: Radians) {
    CHEVRON_ANGLES.with(|angles| {
        angles.borrow_mut().insert(id.clone(), angle);
    });
}

#[cfg(feature = "test-support")]
fn last_chevron_angle(id: &ElementId) -> Option<Radians> {
    CHEVRON_ANGLES.with(|angles| angles.borrow().get(id).copied())
}

#[test]
fn split_button_sets_outer_group_accessible_label_and_unified_segment_styles() {
    let leading = ButtonSegmentStyle {
        colors: ButtonColors {
            container: Some(gpui::hsla(0.2, 0.5, 0.5, 1.)),
            ..Default::default()
        },
        padding: Some(LogicalEdges::symmetric(14., 4.)),
        ..Default::default()
    };
    let trailing = ButtonSegmentStyle {
        elevations: ControlElevations {
            resting: Some(Elevation::Level2),
            ..Default::default()
        },
        ..Default::default()
    };
    let button = SplitButton::new("send", "Send", "More send options", [])
        .accessible_label("Send actions")
        .leading_style(leading)
        .trailing_style(trailing);

    assert_eq!(button.accessible_label.as_deref(), Some("Send actions"));
    assert_eq!(button.leading_style.style, leading);
    assert_eq!(button.trailing_style.style, trailing);
    assert_eq!(button.menu_anchor, Anchor::TopLeft);
    assert_eq!(button.height, None);
    assert_eq!(button.menu_color, MenuColor::Standard);
    assert_eq!(button.menu_appearance.shape, None);
    assert_eq!(button.menu_appearance.container, None);
    assert_eq!(button.menu_appearance.shadow_elevation, None);
}

#[test]
fn split_button_sets_menu_appearance_color_anchor_and_sanitizes_height() {
    let appearance = MenuSurfaceStyle::expressive();
    let button = SplitButton::new("send", "Send", "More send options", [])
        .menu_anchor(Anchor::TopRight)
        .menu_appearance(appearance)
        .menu_color(MenuColor::Vibrant)
        .height(px(34.));

    assert_eq!(button.menu_anchor, Anchor::TopRight);
    assert_eq!(button.height, Some(px(34.)));
    assert_eq!(button.menu_color, MenuColor::Vibrant);
    assert_eq!(button.menu_appearance.shape, appearance.shape);
    assert_eq!(button.menu_appearance.container, appearance.container);
    assert_eq!(
        button.menu_appearance.shadow_elevation,
        appearance.shadow_elevation
    );

    for invalid in [px(0.), px(-10.), px(f32::NAN), px(f32::INFINITY)] {
        let cleared = SplitButton::new("send", "Send", "More send options", [])
            .height(px(52.))
            .height(invalid);
        assert_eq!(cleared.height, None);
    }
}

#[cfg(feature = "test-support")]
mod gpui_tests {
    use std::time::Duration;

    use gpui::{
        AppContext as _, Context, InputEvent as _, KeyDownEvent, KeyUpEvent, Keystroke,
        MouseButton, MouseDownEvent, MouseUpEvent, Point, Render, TestAppContext, WindowOptions,
        rgb, size,
    };
    use gpui_material_foundation::{
        MaterialRoot, set_window_material_theme,
        test::{TestAppContextExt as _, TestWindowExt as _, painted_quads},
    };
    use gpui_material_theme::{Appearance, MaterialTheme, MotionScheme};

    use super::*;

    fn click_point(window: &mut Window, cx: &mut App, position: Point<Pixels>) {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    }

    fn press_key(window: &mut Window, cx: &mut App, name: &str) {
        let keystroke = Keystroke::parse_with_os(name, cx.platform_info().os).unwrap();
        window.dispatch_event(
            KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
    }

    #[gpui::test]
    fn split_button_chevron_animates_with_spring_and_snaps_under_reduced_motion(
        cx: &mut TestAppContext,
    ) {
        struct ChevronProbe;

        impl Render for ChevronProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().p_4().child(SplitButton::new(
                    "spring-split",
                    "Publish",
                    "Publish options",
                    [MenuItem::new("spring-draft", "Save draft")],
                ))
            }
        }

        cx.update(|cx| {
            let mut theme = MaterialTheme::baseline(Appearance::Light);
            theme.motion = MotionScheme::Expressive;
            MaterialRoot::init(theme, cx);
            cx.set_reduce_motion(false);
        });
        let (handle, _) = cx.open_material_window(WindowOptions::default(), |window, cx| {
            let mut win_theme = MaterialTheme::baseline(Appearance::Light);
            win_theme.motion = MotionScheme::Expressive;
            set_window_material_theme(Some(win_theme), window, cx);
            cx.new(|_| ChevronProbe)
        });
        cx.simulate_window_resize(handle.into(), size(px(640.), px(400.)));
        cx.update_window(handle.into(), |_, window, _| window.activate_window())
            .unwrap();

        let split_id = ElementId::from("spring-split");
        let secondary_id = ElementId::from((split_id.clone(), "secondary"));

        // Initial closed state rests at 0 rad.
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        let resting = last_chevron_angle(&split_id).expect("chevron angle recorded");
        assert!(
            resting.0.abs() < 1e-4,
            "expected closed chevron at 0 rad, got {}",
            resting.0
        );

        // Click trailing trigger to open menu -> spring starts animating (not snapped).
        cx.update_window(handle.into(), |_, window, cx| {
            let trigger = window.find(secondary_id.clone());
            click_point(window, cx, trigger.bounds().center());
        })
        .unwrap();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();

        // Advance 24 ms -> intermediate angle strictly between 0 and PI.
        cx.executor().advance_clock(Duration::from_millis(24));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        let mid_open = last_chevron_angle(&split_id).expect("mid-open angle");
        assert!(
            mid_open.0 > 0.05 && mid_open.0 < std::f32::consts::PI - 0.05,
            "expected intermediate spring angle between 0 and PI while opening, got {}",
            mid_open.0
        );

        // Advance until settled -> angle reaches PI.
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        let settled_open = last_chevron_angle(&split_id).expect("settled open angle");
        assert!(
            (settled_open.0 - std::f32::consts::PI).abs() < 1e-3,
            "expected settled open chevron at PI, got {}",
            settled_open.0
        );

        // Close via Escape -> spring animates smoothly back through an intermediate angle.
        cx.update_window(handle.into(), |_, window, cx| {
            press_key(window, cx, "escape");
            window.render_frame(cx);
        })
        .unwrap();
        cx.executor().advance_clock(Duration::from_millis(24));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        let mid_close = last_chevron_angle(&split_id).expect("mid-close angle");
        assert!(
            mid_close.0 > 0.05 && mid_close.0 < std::f32::consts::PI - 0.05,
            "expected intermediate spring angle between 0 and PI while closing, got {}",
            mid_close.0
        );

        // Settle closed.
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
        })
        .unwrap();
        let settled_closed = last_chevron_angle(&split_id).expect("settled closed angle");
        assert!(
            settled_closed.0.abs() < 1e-3,
            "expected settled closed chevron at 0, got {}",
            settled_closed.0
        );

        // With reduced motion enabled, opening and closing snap instantaneously with 0 ms elapsed.
        cx.update(|cx| cx.set_reduce_motion(true));
        cx.update_window(handle.into(), |_, window, cx| {
            let trigger = window.find(secondary_id.clone());
            click_point(window, cx, trigger.bounds().center());
            window.render_frame(cx);
        })
        .unwrap();
        let snapped_open = last_chevron_angle(&split_id).expect("reduced-motion open angle");
        assert!(
            (snapped_open.0 - std::f32::consts::PI).abs() < 1e-4,
            "reduced motion must snap open chevron immediately to PI, got {}",
            snapped_open.0
        );

        cx.update_window(handle.into(), |_, window, cx| {
            press_key(window, cx, "escape");
            window.render_frame(cx);
        })
        .unwrap();
        let snapped_closed = last_chevron_angle(&split_id).expect("reduced-motion closed angle");
        assert!(
            snapped_closed.0.abs() < 1e-4,
            "reduced motion must snap closed chevron immediately to 0, got {}",
            snapped_closed.0
        );
    }

    #[gpui::test]
    fn split_button_menu_anchor_forwards_to_popup(cx: &mut TestAppContext) {
        struct AnchorProbe {
            anchor: Anchor,
        }

        impl Render for AnchorProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().pt_4().pl(px(300.)).child(
                    SplitButton::new(
                        "anchored-split",
                        "Export",
                        "Export options",
                        [MenuItem::new(
                            "export-wide-item",
                            "Export complete archive with metadata",
                        )],
                    )
                    .menu_anchor(self.anchor),
                )
            }
        }

        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
        });
        let (handle, view) = cx.open_material_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| AnchorProbe {
                anchor: Anchor::TopLeft,
            })
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(500.)));
        cx.update_window(handle.into(), |_, window, _| window.activate_window())
            .unwrap();

        let secondary_id = ElementId::from((ElementId::from("anchored-split"), "secondary"));

        // Default Anchor::TopLeft aligns the menu's left edge with the trigger's left edge.
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let trigger = window.find(secondary_id.clone());
            click_point(window, cx, trigger.bounds().center());
            window.render_frame(cx);
            window.render_frame(cx);

            let trigger = window.find(secondary_id.clone());
            let menu = window.find("menu");
            assert!(
                (menu.bounds().left() - trigger.bounds().left()).abs() <= px(2.),
                "TopLeft menu left ({:?}) should align with trigger left ({:?})",
                menu.bounds(),
                trigger.bounds()
            );
            assert!(menu.bounds().right() > trigger.bounds().right());

            press_key(window, cx, "escape");
            window.render_frame(cx);
        })
        .unwrap();

        // Anchor::TopRight aligns the menu's right edge with the trigger's right edge.
        view.update(cx, |this, cx| {
            this.anchor = Anchor::TopRight;
            cx.notify();
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let trigger = window.find(secondary_id.clone());
            click_point(window, cx, trigger.bounds().center());
            window.render_frame(cx);
            window.render_frame(cx);

            let trigger = window.find(secondary_id.clone());
            let menu = window.find("menu");
            assert!(
                (menu.bounds().right() - trigger.bounds().right()).abs() <= px(2.),
                "TopRight menu right ({:?}) should align with trigger right ({:?})",
                menu.bounds(),
                trigger.bounds()
            );
            assert!(menu.bounds().left() < trigger.bounds().left());
        })
        .unwrap();
    }

    #[gpui::test]
    fn split_button_custom_height_applies_to_both_segments_and_preserves_hit_target(
        cx: &mut TestAppContext,
    ) {
        const TALL_PRIMARY: u32 = 0x2b59c3;
        const TALL_SECONDARY: u32 = 0x254d9e;
        const COMPACT_PRIMARY: u32 = 0x2e7d32;
        const COMPACT_SECONDARY: u32 = 0x1b5e20;
        const FALLBACK_PRIMARY: u32 = 0x8e24aa;
        const FALLBACK_SECONDARY: u32 = 0x6a1b9a;

        fn colored_style(hex: u32) -> ButtonSegmentStyle {
            ButtonSegmentStyle {
                colors: ButtonColors {
                    container: Some(rgb(hex).into()),
                    ..Default::default()
                },
                ..Default::default()
            }
        }

        struct HeightProbe;

        impl Render for HeightProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .p_4()
                    .child(
                        SplitButton::new("tall-split", "Deploy", "Deploy options", [])
                            .size(ControlSize::Small)
                            .height(px(58.))
                            .leading_style(colored_style(TALL_PRIMARY))
                            .trailing_style(colored_style(TALL_SECONDARY))
                            .on_activate(|_, _| {})
                            .on_trailing_activate(|_, _| {}),
                    )
                    .child(
                        SplitButton::new("compact-split", "Sync", "Sync options", [])
                            .size(ControlSize::Small)
                            .height(px(30.))
                            .leading_icon(Icon::new(IconName::Add))
                            .leading_style(colored_style(COMPACT_PRIMARY))
                            .trailing_style(colored_style(COMPACT_SECONDARY))
                            .on_activate(|_, _| {})
                            .on_trailing_activate(|_, _| {}),
                    )
                    .child(
                        SplitButton::new("fallback-split", "Reset", "Reset options", [])
                            .size(ControlSize::Small)
                            .height(px(0.))
                            .leading_style(colored_style(FALLBACK_PRIMARY))
                            .trailing_style(colored_style(FALLBACK_SECONDARY))
                            .on_activate(|_, _| {})
                            .on_trailing_activate(|_, _| {}),
                    )
            }
        }

        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
        });
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| HeightProbe));
        cx.simulate_window_resize(handle.into(), size(px(640.), px(480.)));

        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let quads = painted_quads(window);
            let scale = window.scale_factor();

            let assert_segment = |split: &'static str,
                                  part: &'static str,
                                  hex: u32,
                                  expected_visual_h: f32,
                                  expected_target_h: f32| {
                let node = window.find(ElementId::from((ElementId::from(split), part)));
                assert_eq!(
                    node.bounds().size.height,
                    px(expected_target_h),
                    "{split}/{part} interactive hit target height mismatch"
                );
                let expected_bg: gpui::Hsla = rgb(hex).into();
                let seg_bounds = node.bounds().scale(scale);
                let quad = quads
                    .iter()
                    .find(|quad| {
                        seg_bounds.contains(&quad.bounds.center())
                            && quad.background.as_solid() == Some(expected_bg)
                    })
                    .unwrap_or_else(|| panic!("missing painted surface for {split}/{part}"));
                assert_eq!(
                    quad.bounds.size.height,
                    px(expected_visual_h).scale(scale),
                    "{split}/{part} painted visual surface height mismatch"
                );
                let expected_outer_radius =
                    quad.bounds.size.width.min(quad.bounds.size.height) / 2.;
                if part == "primary" {
                    assert_eq!(quad.corner_radii.top_left, expected_outer_radius);
                    assert_eq!(quad.corner_radii.bottom_left, expected_outer_radius);
                } else {
                    assert_eq!(quad.corner_radii.top_right, expected_outer_radius);
                    assert_eq!(quad.corner_radii.bottom_right, expected_outer_radius);
                }
            };

            assert_segment("tall-split", "primary", TALL_PRIMARY, 58., 58.);
            assert_segment("tall-split", "secondary", TALL_SECONDARY, 58., 58.);

            assert_segment("compact-split", "primary", COMPACT_PRIMARY, 30., 48.);
            assert_segment("compact-split", "secondary", COMPACT_SECONDARY, 30., 48.);

            assert_segment("fallback-split", "primary", FALLBACK_PRIMARY, 40., 48.);
            assert_segment("fallback-split", "secondary", FALLBACK_SECONDARY, 40., 48.);
        })
        .unwrap();
    }
}
