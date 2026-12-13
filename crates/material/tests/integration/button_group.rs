//! Public-facade integration tests for `ButtonGroup` width invalidation, test visibility,
//! and single-selection / tab-list accessibility semantics.

use std::time::Duration;

use gpui::{
    AppContext, Bounds, Context, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    Point, Render, Role, ScaledPixels, SharedString, Styled, TestAppContext, Window, WindowBounds,
    WindowOptions, div, hsla, point, px, size,
};
use gpui_material::{
    ButtonColors, ButtonGroup, ButtonGroupIndicatorStyle, ButtonGroupItem, ButtonGroupRole,
    ButtonGroupWidth, ButtonSegmentStyle, ButtonVariant, MaterialTheme, SemanticTone,
    foundation::color,
    set_material_theme,
    test::{TestQueryExt as _, TestSupportExt as _, TestWindowExt as _, painted_quads},
    theme::{ColorRole, Direction},
};

fn render_settled(window: &mut Window, cx: &mut gpui::App) {
    for _ in 0..3 {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    }
}

#[gpui::test]
fn button_group_facade_exposes_group_roles_selection_and_width_invalidation(
    cx: &mut TestAppContext,
) {
    struct Harness {
        english: bool,
        mode: SharedString,
        tab: SharedString,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mode_labels = if self.english {
                [
                    ("rule", "Rule mode"),
                    ("global", "Global proxy"),
                    ("direct", "Direct connect"),
                ]
            } else {
                [("rule", "规则"), ("global", "全局"), ("direct", "直连")]
            };
            let mode_view = cx.weak_entity();
            let tab_view = cx.weak_entity();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    div().flex().child(
                        div().flex_none().child(
                            ButtonGroup::connected(
                                "mode-group",
                                "Proxy mode",
                                mode_labels
                                    .into_iter()
                                    .map(|(id, label)| ButtonGroupItem::new(id, label)),
                            )
                            .single_select(
                                self.mode.clone(),
                                move |next, _, cx| {
                                    let _ = mode_view.update(cx, |this, cx| {
                                        this.mode = next;
                                        cx.notify();
                                    });
                                },
                            ),
                        ),
                    ),
                )
                .child(
                    ButtonGroup::connected(
                        "view-tabs",
                        "View sections",
                        [
                            ButtonGroupItem::new("summary", "Summary"),
                            ButtonGroupItem::new("logs", "Logs"),
                        ],
                    )
                    .role(ButtonGroupRole::TabList)
                    .single_select(self.tab.clone(), move |next, _, cx| {
                        let _ = tab_view.update(cx, |this, cx| {
                            this.tab = next;
                            cx.notify();
                        });
                    }),
                )
        }
    }

    use gpui_material::test::TestAppContextExt as _;

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let bounds = gpui::Bounds {
        origin: gpui::Point::default(),
        size: size(px(720.), px(420.)),
    };
    let (handle, view) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| {
            cx.new(|_| Harness {
                english: false,
                mode: "rule".into(),
                tab: "summary".into(),
            })
        },
    );

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);

        // Role::Group container is discoverable via `find` and `find_all_by_role`.
        let group = window.find("mode-group");
        assert_eq!(group.role(), Some(Role::Group));
        assert_eq!(group.label(), Some("Proxy mode"));
        assert!(
            window
                .find_all_by_role(Role::Group)
                .iter()
                .any(|node| node.label() == Some("Proxy mode"))
        );

        // SingleRequired items expose Role::RadioButton with checked state.
        let radios = window.find_all_by_role(Role::RadioButton);
        assert_eq!(radios.len(), 3);
        let rule_id = ElementId::from((ElementId::from("mode-group"), SharedString::from("rule")));
        let global_id =
            ElementId::from((ElementId::from("mode-group"), SharedString::from("global")));
        assert_eq!(window.find(rule_id.clone()).checked(), Some(true));
        assert_eq!(window.find(global_id.clone()).checked(), Some(false));

        window.click(global_id.clone(), cx);
        render_settled(window, cx);
        assert_eq!(window.find(global_id).checked(), Some(true));
        assert_eq!(window.find(rule_id).checked(), Some(false));

        // TabList exposes Role::TabList + Role::Tab with selected().
        let tab_list = window.find("view-tabs");
        assert_eq!(tab_list.role(), Some(Role::TabList));
        assert_eq!(window.find_all_by_role(Role::TabList).len(), 1);
        assert_eq!(window.find_all_by_role(Role::Tab).len(), 2);
        let summary_id =
            ElementId::from((ElementId::from("view-tabs"), SharedString::from("summary")));
        let logs_id = ElementId::from((ElementId::from("view-tabs"), SharedString::from("logs")));
        assert_eq!(window.find(summary_id.clone()).selected(), Some(true));
        assert_eq!(window.find(logs_id.clone()).selected(), Some(false));

        window.click(logs_id.clone(), cx);
        render_settled(window, cx);
        assert_eq!(window.find(logs_id).selected(), Some(true));
        assert_eq!(window.find(summary_id).selected(), Some(false));

        // Growing labels inside flex_none() re-expand with zero overflow.
        let before_width = window.find("mode-group").bounds().size.width;
        view.update(cx, |this, cx| {
            this.english = true;
            cx.notify();
        });
        render_settled(window, cx);
        let overflow_id = ElementId::from((ElementId::from("mode-group"), "overflow"));
        assert!(window.try_find(overflow_id).is_none());
        assert_eq!(window.find_all_by_role(Role::RadioButton).len(), 3);
        assert!(window.find("mode-group").bounds().size.width > before_width);
    })
    .unwrap();
}

fn fixed_width_items(widths: &[(&'static str, f32)]) -> Vec<ButtonGroupItem> {
    widths
        .iter()
        .map(|&(id, width)| ButtonGroupItem::new(id, id).content(px(width), div))
        .collect()
}

fn count_visible_items(window: &Window, group: &'static str, ids: &[&'static str]) -> usize {
    ids.iter()
        .filter(|&&item| {
            let id = ElementId::from((ElementId::from(group), SharedString::from(item)));
            window.try_find(id).is_some()
        })
        .count()
}

#[gpui::test]
fn button_group_shrink_wrap_does_not_falsely_overflow_at_fractional_dpi(cx: &mut TestAppContext) {
    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(div().flex().child(div().flex_none().max_w_full().child(
                    ButtonGroup::connected(
                        "dpi-custom",
                        "DPI custom group",
                        fixed_width_items(&[("a", 74.), ("b", 75.), ("c", 65.), ("d", 74.)]),
                    ),
                )))
                .child(
                    div()
                        .flex()
                        .child(div().flex_none().child(ButtonGroup::connected(
                            "dpi-labels",
                            "DPI label group",
                            [
                                ButtonGroupItem::new("rule", "Rule"),
                                ButtonGroupItem::new("global", "Global"),
                                ButtonGroupItem::new("direct", "Direct"),
                                ButtonGroupItem::new("proxy", "Proxy"),
                            ],
                        ))),
                )
        }
    }

    use gpui_material::test::TestAppContextExt as _;

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let bounds = gpui::Bounds {
        origin: gpui::Point::default(),
        size: size(px(800.), px(400.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Harness),
    );

    for scale in [1.25_f32, 1.5, 1.75, 1.0, 1.25] {
        cx.simulate_window_scale_factor_change(handle.into(), scale);
        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            render_settled(window, cx);

            let custom_overflow = ElementId::from((ElementId::from("dpi-custom"), "overflow"));
            let label_overflow = ElementId::from((ElementId::from("dpi-labels"), "overflow"));
            assert!(
                window.try_find(custom_overflow).is_none(),
                "custom shrink-wrap ButtonGroup falsely overflowed at scale {scale}"
            );
            assert_eq!(
                count_visible_items(window, "dpi-custom", &["a", "b", "c", "d"]),
                4,
                "all custom items must remain visible at scale {scale}"
            );
            assert!(
                window.try_find(label_overflow).is_none(),
                "label shrink-wrap ButtonGroup falsely overflowed at scale {scale}"
            );
            assert_eq!(
                count_visible_items(window, "dpi-labels", &["rule", "global", "direct", "proxy"]),
                4,
                "all labeled items must remain visible at scale {scale}"
            );
        })
        .unwrap();
    }

    // Overflowing inside a narrow shrink-wrap container at 125% DPI must stabilize without
    // cascading collapse, and recover all 4 items when widened again.
    cx.simulate_window_scale_factor_change(handle.into(), 1.25);
    cx.simulate_window_resize(handle.into(), size(px(240.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        let custom_overflow = ElementId::from((ElementId::from("dpi-custom"), "overflow"));
        assert!(window.try_find(custom_overflow).is_some());
        assert_eq!(
            count_visible_items(window, "dpi-custom", &["a", "b", "c", "d"]),
            2
        );
    })
    .unwrap();

    cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        let custom_overflow = ElementId::from((ElementId::from("dpi-custom"), "overflow"));
        assert!(window.try_find(custom_overflow).is_none());
        assert_eq!(
            count_visible_items(window, "dpi-custom", &["a", "b", "c", "d"]),
            4
        );
    })
    .unwrap();
}

#[gpui::test]
fn button_group_fixed_width_container_does_not_flicker_when_viewport_widens(
    cx: &mut TestAppContext,
) {
    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // 4 items * 80px + 3 * 2px = 326px; overflow trigger = 48px.
            // Inside a 200px container: 1 item + gap + trigger = 130px <= 200px < 212px (2 items).
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(div().w(px(200.)).child(ButtonGroup::connected(
                    "fixed-fill",
                    "Fixed container group",
                    fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.), ("d", 80.)]),
                )))
                .child(
                    div()
                        .w(px(200.))
                        .flex()
                        .child(div().flex_none().max_w_full().child(ButtonGroup::connected(
                            "fixed-shrink",
                            "Fixed shrink-wrap group",
                            fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.), ("d", 80.)]),
                        ))),
                )
        }
    }

    use gpui_material::test::TestAppContextExt as _;

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let bounds = gpui::Bounds {
        origin: gpui::Point::default(),
        size: size(px(500.), px(400.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Harness),
    );

    let items = ["a", "b", "c", "d"];
    let fill_overflow = ElementId::from((ElementId::from("fixed-fill"), "overflow"));
    let shrink_overflow = ElementId::from((ElementId::from("fixed-shrink"), "overflow"));

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);
        assert!(window.try_find(fill_overflow.clone()).is_some());
        assert_eq!(count_visible_items(window, "fixed-fill", &items), 1);
        assert!(window.try_find(shrink_overflow.clone()).is_some());
        assert_eq!(count_visible_items(window, "fixed-shrink", &items), 1);
    })
    .unwrap();

    // Drag viewport wider incrementally across many frames.
    // `fixed-fill` must NEVER flash expanded on any frame; `fixed-shrink` may probe at most
    // once when viewport growth exceeds an item width, then latches constrained with 0 flicker.
    let mut shrink_probe_frames = 0usize;
    for width in [510., 520., 540., 580., 640., 720., 820., 960., 1120.] {
        cx.simulate_window_resize(handle.into(), size(px(width), px(400.)));
        cx.update_window(handle.into(), |_, window, cx| {
            // Inspect every single intermediate frame after the resize, not just settled state.
            for frame in 0..3 {
                window.simulate_next_frame(cx);
                window.render_frame(cx);

                assert!(
                    window.try_find(fill_overflow.clone()).is_some(),
                    "fixed-fill flashed expanded on viewport={width}, frame={frame}"
                );
                assert_eq!(
                    count_visible_items(window, "fixed-fill", &items),
                    1,
                    "fixed-fill oscillated on viewport={width}, frame={frame}"
                );

                let shrink_visible = count_visible_items(window, "fixed-shrink", &items);
                if shrink_visible != 1 {
                    shrink_probe_frames += 1;
                }
            }
            assert!(window.try_find(shrink_overflow.clone()).is_some());
            assert_eq!(count_visible_items(window, "fixed-shrink", &items), 1);
        })
        .unwrap();
    }
    assert!(
        shrink_probe_frames <= 1,
        "fixed-shrink probed {shrink_probe_frames} times while dragging wider; expected <= 1"
    );
}

#[gpui::test]
fn button_group_flex_and_shrink_wrap_recover_cleanly_when_space_grows(cx: &mut TestAppContext) {
    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // 4 items * 80px + 3 * 2px = 326px total;
            // 1+overflow = 130px, 2+overflow = 212px, 3+overflow = 294px.
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .child(div().w(px(200.)).flex_none())
                        .child(div().flex_1().min_w_0().child(ButtonGroup::connected(
                            "flex-group",
                            "Flex group",
                            fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.), ("d", 80.)]),
                        ))),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .child(div().flex_none().max_w_full().child(ButtonGroup::connected(
                            "shrink-group",
                            "Shrink-wrap group",
                            fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.), ("d", 80.)]),
                        ))),
                )
        }
    }

    use gpui_material::test::TestAppContextExt as _;

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let bounds = gpui::Bounds {
        origin: gpui::Point::default(),
        size: size(px(400.), px(400.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Harness),
    );

    let items = ["a", "b", "c", "d"];
    let flex_overflow = ElementId::from((ElementId::from("flex-group"), "overflow"));
    let shrink_overflow = ElementId::from((ElementId::from("shrink-group"), "overflow"));

    // At viewport 400px: flex pane = 200px (1 item + overflow); shrink-wrap = 400px (all 4).
    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);
        assert_eq!(count_visible_items(window, "flex-group", &items), 1);
        assert!(window.try_find(flex_overflow.clone()).is_some());
        assert_eq!(count_visible_items(window, "shrink-group", &items), 4);
        assert!(window.try_find(shrink_overflow.clone()).is_none());
    })
    .unwrap();

    // Widen to 450px: flex pane becomes 250px (fits 2 + overflow = 212px, NOT all 4 = 326px).
    // Must never flash all 4 items on any intermediate frame!
    cx.simulate_window_resize(handle.into(), size(px(450.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        for frame in 0..3 {
            window.simulate_next_frame(cx);
            window.render_frame(cx);
            let visible = count_visible_items(window, "flex-group", &items);
            assert!(
                visible <= 2,
                "flex-group prematurely flashed {visible} items on frame {frame} in 250px pane"
            );
        }
        assert_eq!(count_visible_items(window, "flex-group", &items), 2);
        assert!(window.try_find(flex_overflow.clone()).is_some());
    })
    .unwrap();

    // Widen to 600px: flex pane becomes 400px -> all 4 items recover cleanly.
    cx.simulate_window_resize(handle.into(), size(px(600.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert_eq!(count_visible_items(window, "flex-group", &items), 4);
        assert!(window.try_find(flex_overflow.clone()).is_none());
    })
    .unwrap();

    // Shrink viewport to 200px so shrink-wrap collapses to 1 item + overflow (130px).
    cx.simulate_window_resize(handle.into(), size(px(200.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert_eq!(count_visible_items(window, "shrink-group", &items), 1);
        assert!(window.try_find(shrink_overflow.clone()).is_some());
    })
    .unwrap();

    // Widen shrink-wrap viewport to 250px -> expands cleanly to 2 items + overflow without flashing all 4.
    cx.simulate_window_resize(handle.into(), size(px(250.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        for frame in 0..3 {
            window.simulate_next_frame(cx);
            window.render_frame(cx);
            let visible = count_visible_items(window, "shrink-group", &items);
            assert!(
                visible <= 2,
                "shrink-group prematurely flashed {visible} items on frame {frame} at viewport 250px"
            );
        }
        assert_eq!(count_visible_items(window, "shrink-group", &items), 2);
        assert!(window.try_find(shrink_overflow.clone()).is_some());
    })
    .unwrap();

    // Widen shrink-wrap viewport to 400px -> recovers all 4 items with zero overflow.
    cx.simulate_window_resize(handle.into(), size(px(400.), px(400.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert_eq!(count_visible_items(window, "shrink-group", &items), 4);
        assert!(window.try_find(shrink_overflow.clone()).is_none());
    })
    .unwrap();
}

fn unscale_point(pt: Point<ScaledPixels>, scale: f32) -> Point<Pixels> {
    point(px(pt.x.0 / scale), px(pt.y.0 / scale))
}

fn unscale_bounds(bounds: Bounds<ScaledPixels>, scale: f32) -> Bounds<Pixels> {
    Bounds::new(
        unscale_point(bounds.origin, scale),
        size(
            px(bounds.size.width.0 / scale),
            px(bounds.size.height.0 / scale),
        ),
    )
}

#[gpui::test]
fn button_group_fit_content_width_shrinks_in_flex_rows_and_overflows_when_constrained(
    cx: &mut TestAppContext,
) {
    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // 3 items * 80px + 2 * 2px = 244px intrinsic width.
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .id("wings-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .items_center()
                        .child(div().id("left-wing").test_support().flex_1().h(px(16.)))
                        .child(
                            ButtonGroup::connected(
                                "fit-wings",
                                "Fit wings group",
                                fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.)]),
                            )
                            .width(ButtonGroupWidth::FitContent),
                        )
                        .child(div().id("right-wing").test_support().flex_1().h(px(16.))),
                )
                .child(
                    div()
                        .id("center-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .justify_center()
                        .child(
                            ButtonGroup::connected(
                                "fit-centered",
                                "Fit centered group",
                                fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.)]),
                            )
                            .width(ButtonGroupWidth::FitContent),
                        ),
                )
                .child(
                    div()
                        .id("fill-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .justify_center()
                        .child(ButtonGroup::connected(
                            "fill-default",
                            "Fill default group",
                            fixed_width_items(&[("a", 80.), ("b", 80.), ("c", 80.)]),
                        )),
                )
        }
    }

    use gpui_material::test::TestAppContextExt as _;

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let bounds = gpui::Bounds {
        origin: gpui::Point::default(),
        size: size(px(720.), px(420.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Harness),
    );

    let items = ["a", "b", "c"];
    let wings_overflow = ElementId::from((ElementId::from("fit-wings"), "overflow"));
    let centered_overflow = ElementId::from((ElementId::from("fit-centered"), "overflow"));

    // Wide viewport across integer and fractional DPI: FitContent stays intrinsic (~244px),
    // centered between equal flex_1() wings and inside justify_center(), with zero overflow;
    // default Fill stretches to the full 720px row width.
    for scale in [1.0_f32, 1.25, 1.5, 1.75, 1.0] {
        cx.simulate_window_scale_factor_change(handle.into(), scale);
        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            render_settled(window, cx);

            let wings_row = window.find("wings-row").bounds();
            let fit_wings = window.find("fit-wings").bounds();
            let left_wing = window.find("left-wing").bounds();
            let right_wing = window.find("right-wing").bounds();
            let center_row = window.find("center-row").bounds();
            let fit_centered = window.find("fit-centered").bounds();
            let fill_default = window.find("fill-default").bounds();

            assert!(
                (fit_wings.size.width - px(244.)).abs() <= px(3.),
                "fit-wings should shrink to content width (~244px) at scale {scale}, got {:?}",
                fit_wings.size.width
            );
            assert!(
                (fit_wings.center().x - wings_row.center().x).abs() <= px(1.5),
                "fit-wings should stay centered between flex_1() wings at scale {scale}"
            );
            assert!(
                left_wing.size.width > px(200.)
                    && (left_wing.size.width - right_wing.size.width).abs() <= px(1.5),
                "flex_1() wings should share remaining space equally at scale {scale}: left={:?}, right={:?}",
                left_wing.size.width,
                right_wing.size.width
            );
            assert!(
                (fit_centered.size.width - px(244.)).abs() <= px(3.),
                "fit-centered should shrink to content width (~244px) at scale {scale}, got {:?}",
                fit_centered.size.width
            );
            assert!(
                (fit_centered.center().x - center_row.center().x).abs() <= px(1.5),
                "fit-centered should be centered inside justify_center() at scale {scale}"
            );
            assert!(
                (fill_default.size.width - px(720.)).abs() <= px(2.),
                "default Fill width must still stretch to full row width (720px), got {:?}",
                fill_default.size.width
            );
            assert!(window.try_find(wings_overflow.clone()).is_none());
            assert!(window.try_find(centered_overflow.clone()).is_none());
            assert_eq!(count_visible_items(window, "fit-wings", &items), 3);
            assert_eq!(count_visible_items(window, "fit-centered", &items), 3);
        })
        .unwrap();
    }

    // Constrain parent narrower than intrinsic width (200px < 244px) at 125% DPI:
    // FitContent clamps cleanly and overflows to 1 visible item + overflow menu.
    cx.simulate_window_scale_factor_change(handle.into(), 1.25);
    cx.simulate_window_resize(handle.into(), size(px(200.), px(420.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert!(window.find("fit-wings").bounds().size.width <= px(200.5));
        assert!(window.find("fit-centered").bounds().size.width <= px(200.5));
        assert!(window.try_find(wings_overflow.clone()).is_some());
        assert!(window.try_find(centered_overflow.clone()).is_some());
        assert_eq!(count_visible_items(window, "fit-wings", &items), 1);
        assert_eq!(count_visible_items(window, "fit-centered", &items), 1);
    })
    .unwrap();

    // Widen back to 720px: all 3 items recover with zero overflow.
    cx.simulate_window_resize(handle.into(), size(px(720.), px(420.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert!(window.try_find(wings_overflow).is_none());
        assert!(window.try_find(centered_overflow).is_none());
        assert_eq!(count_visible_items(window, "fit-wings", &items), 3);
        assert_eq!(count_visible_items(window, "fit-centered", &items), 3);
    })
    .unwrap();
}

#[gpui::test]
fn button_group_sliding_indicator_tracks_selection_motion_rtl_deselect_and_overflow(
    cx: &mut TestAppContext,
) {
    struct Harness {
        filled: SharedString,
        text_optional: Option<SharedString>,
        custom_override: SharedString,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let filled_view = cx.weak_entity();
            let text_view = cx.weak_entity();
            let custom_view = cx.weak_entity();
            let custom_pill = hsla(0.75, 0.7, 0.45, 1.0);
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    div().w_full().flex().child(
                        ButtonGroup::connected(
                            "slide-filled",
                            "Filled sliding group",
                            fixed_width_items(&[("a", 70.), ("b", 90.), ("c", 110.)]),
                        )
                        .width(ButtonGroupWidth::FitContent)
                        .appearance(ButtonVariant::Filled)
                        .sliding_indicator(true)
                        .single_select(
                            self.filled.clone(),
                            move |next, _, cx| {
                                let _ = filled_view.update(cx, |this, cx| {
                                    this.filled = next;
                                    cx.notify();
                                });
                            },
                        ),
                    ),
                )
                .child(
                    div().w_full().flex().child(
                        ButtonGroup::connected(
                            "slide-text",
                            "Text sliding group",
                            fixed_width_items(&[("x", 80.), ("y", 80.), ("z", 80.)]),
                        )
                        .width(ButtonGroupWidth::FitContent)
                        .appearance(ButtonVariant::Text)
                        .indicator_style(ButtonGroupIndicatorStyle {
                            inset: px(2.),
                            ..Default::default()
                        })
                        .single_optional_select(
                            self.text_optional.clone(),
                            move |next, _, cx| {
                                let _ = text_view.update(cx, |this, cx| {
                                    this.text_optional = next;
                                    cx.notify();
                                });
                            },
                        ),
                    ),
                )
                .child(
                    div().w_full().flex().child(
                        ButtonGroup::connected(
                            "slide-custom",
                            "Custom color sliding group",
                            [
                                ButtonGroupItem::new("d1", "Danger")
                                    .content(px(80.), div)
                                    .style(ButtonSegmentStyle {
                                        colors: ButtonColors {
                                            checked_container: Some(custom_pill),
                                            ..Default::default()
                                        },
                                        ..Default::default()
                                    }),
                                ButtonGroupItem::new("d2", "Tone").content(px(80.), div),
                            ],
                        )
                        .width(ButtonGroupWidth::FitContent)
                        .appearance(ButtonVariant::Outlined)
                        .tone(SemanticTone::Danger)
                        .sliding_indicator(true)
                        .single_select(
                            self.custom_override.clone(),
                            move |next, _, cx| {
                                let _ = custom_view.update(cx, |this, cx| {
                                    this.custom_override = next;
                                    cx.notify();
                                });
                            },
                        ),
                    ),
                )
        }
    }

    use gpui_material::test::TestAppContextExt as _;

    let theme = MaterialTheme::default();
    let filled_track_color = color(theme.colors.color(ColorRole::SurfaceContainer));
    let filled_capsule_color = color(theme.colors.color(ColorRole::Primary));
    let text_capsule_color = color(theme.colors.color(ColorRole::SecondaryContainer));
    let danger_color = color(theme.colors.color(ColorRole::Error));
    let custom_pill_color = hsla(0.75, 0.7, 0.45, 1.0);

    cx.update(|cx| {
        gpui_material::init(theme.clone(), cx);
        cx.set_reduce_motion(false);
    });
    let bounds = gpui::Bounds {
        origin: gpui::Point::default(),
        size: size(px(720.), px(420.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| {
            cx.new(|_| Harness {
                filled: "a".into(),
                text_optional: Some("x".into()),
                custom_override: "d1".into(),
            })
        },
    );

    let item_id = |group: &'static str, item: &'static str| {
        ElementId::from((ElementId::from(group), SharedString::from(item)))
    };

    // 1. Settled initial LTR state: unified track painted behind Primary capsule on `a`,
    //    inset SecondaryContainer capsule on `x`, and per-item checked_container on `d1`.
    let (a_bounds, c_bounds) = cx
        .update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            render_settled(window, cx);
            let scale = window.scale_factor();
            let quads = painted_quads(window);

            let a = window.find(item_id("slide-filled", "a")).bounds();
            let c = window.find(item_id("slide-filled", "c")).bounds();
            let x = window.find(item_id("slide-text", "x")).bounds();
            let d1 = window.find(item_id("slide-custom", "d1")).bounds();

            let track_pos = quads
                .iter()
                .position(|q| q.background == filled_track_color.into())
                .expect("connected Filled group should paint unified resting track");
            let capsule_pos = quads
                .iter()
                .position(|q| q.background == filled_capsule_color.into())
                .expect("sliding capsule should paint in Primary for Filled variant");
            assert!(
                track_pos < capsule_pos,
                "unified resting track must paint behind the sliding capsule"
            );

            let track_bounds = unscale_bounds(quads[track_pos].bounds, scale);
            assert!((track_bounds.left() - a.left()).abs() <= px(1.));
            assert!((track_bounds.right() - c.right()).abs() <= px(1.));
            assert!((track_bounds.size.height - px(40.)).abs() <= px(1.));

            let capsule_bounds = unscale_bounds(quads[capsule_pos].bounds, scale);
            assert!((capsule_bounds.left() - a.left()).abs() <= px(0.5));
            assert!((capsule_bounds.size.width - a.size.width).abs() <= px(0.5));
            assert!((capsule_bounds.size.height - px(40.)).abs() <= px(0.5));
            assert!((capsule_bounds.center().y - a.center().y).abs() <= px(0.5));
            assert_eq!(
                px(quads[capsule_pos].corner_radii.top_left.0 / scale),
                px(20.)
            );

            let text_capsule = quads
                .iter()
                .find(|q| q.background == text_capsule_color.into())
                .expect("Text sliding indicator should default to SecondaryContainer");
            let text_bounds = unscale_bounds(text_capsule.bounds, scale);
            assert!((text_bounds.left() - (x.left() + px(2.))).abs() <= px(0.5));
            assert!((text_bounds.size.width - (x.size.width - px(4.))).abs() <= px(0.5));
            assert!((text_bounds.size.height - px(36.)).abs() <= px(0.5));

            let custom_capsule = quads
                .iter()
                .find(|q| q.background == custom_pill_color.into())
                .expect("per-item style.colors.checked_container should tint sliding capsule");
            let custom_bounds = unscale_bounds(custom_capsule.bounds, scale);
            assert!((custom_bounds.left() - d1.left()).abs() <= px(0.5));

            // Click `d2` to verify SemanticTone::Danger fallback (`Error`) on Outlined.
            window.click(item_id("slide-custom", "d2"), cx);
            render_settled(window, cx);
            let quads = painted_quads(window);
            assert!(
                quads.iter().any(|q| q.background == danger_color.into()),
                "Outlined + SemanticTone::Danger should tint sliding capsule with Error role"
            );

            // Click `c` on `slide-filled` to start animated slide from `a` (70px) to `c` (110px).
            window.click(item_id("slide-filled", "c"), cx);
            window.render_frame(cx);
            (a, c)
        })
        .unwrap();

    // 2. Motion enabled: verify intermediate capsule position & width strictly between `a` and `c`.
    let mut saw_intermediate = false;
    for _ in 0..8 {
        cx.executor().advance_clock(Duration::from_millis(20));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let scale = window.scale_factor();
            if let Some(quad) = painted_quads(window)
                .into_iter()
                .find(|q| q.background == filled_capsule_color.into())
            {
                let bounds = unscale_bounds(quad.bounds, scale);
                if bounds.center().x > a_bounds.center().x + px(5.)
                    && bounds.center().x < c_bounds.center().x - px(5.)
                    && bounds.size.width > a_bounds.size.width + px(2.)
                    && bounds.size.width < c_bounds.size.width - px(2.)
                {
                    saw_intermediate = true;
                }
            }
        })
        .unwrap();
    }
    assert!(
        saw_intermediate,
        "sliding capsule should smoothly animate center and width between `a` and `c`"
    );

    // Let animation settle on `c`.
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let capsule = painted_quads(window)
            .into_iter()
            .find(|q| q.background == filled_capsule_color.into())
            .expect("settled capsule on `c`");
        let bounds = unscale_bounds(capsule.bounds, scale);
        assert!((bounds.left() - c_bounds.left()).abs() <= px(0.5));
        assert!((bounds.size.width - c_bounds.size.width).abs() <= px(0.5));
    })
    .unwrap();

    // 3. Reduced motion: switching `c` -> `a` snaps immediately on the very next frame.
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update_window(handle.into(), |_, window, cx| {
        window.click(item_id("slide-filled", "a"), cx);
        window.render_frame(cx);
        let scale = window.scale_factor();
        let capsule = painted_quads(window)
            .into_iter()
            .find(|q| q.background == filled_capsule_color.into())
            .expect("reduced-motion capsule on `a`");
        let bounds = unscale_bounds(capsule.bounds, scale);
        assert!((bounds.left() - a_bounds.left()).abs() <= px(0.5));
        assert!((bounds.size.width - a_bounds.size.width).abs() <= px(0.5));
    })
    .unwrap();

    // 4. Deselection (`single_optional_select(None)`): capsule hides cleanly; re-selecting `z`
    //    with motion enabled snaps onto `z` instead of flying from stale `x`.
    cx.update(|cx| cx.set_reduce_motion(false));
    cx.update_window(handle.into(), |_, window, cx| {
        window.click(item_id("slide-text", "x"), cx);
        render_settled(window, cx);
        assert!(
            !painted_quads(window)
                .iter()
                .any(|q| q.background == text_capsule_color.into()),
            "sliding capsule must hide when single_optional_select becomes None"
        );

        let z = window.find(item_id("slide-text", "z")).bounds();
        window.click(item_id("slide-text", "z"), cx);
        window.render_frame(cx);
        let scale = window.scale_factor();
        let capsule = painted_quads(window)
            .into_iter()
            .find(|q| q.background == text_capsule_color.into())
            .expect("re-selecting from None should show capsule on `z`");
        let bounds = unscale_bounds(capsule.bounds, scale);
        assert!(
            (bounds.left() - (z.left() + px(2.))).abs() <= px(0.5),
            "re-selecting after None must snap to `z` without flying from stale `x`"
        );
    })
    .unwrap();

    // 5. Overflow hiding: select `c`, then narrow window so `c` overflows into the menu.
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update_window(handle.into(), |_, window, cx| {
        window.click(item_id("slide-filled", "c"), cx);
        render_settled(window, cx);
        assert!(
            painted_quads(window)
                .iter()
                .any(|q| q.background == filled_capsule_color.into())
        );
    })
    .unwrap();

    cx.simulate_window_resize(handle.into(), size(px(200.), px(420.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert!(window.try_find(item_id("slide-filled", "c")).is_none());
        assert!(
            window
                .try_find(ElementId::from((
                    ElementId::from("slide-filled"),
                    "overflow"
                )))
                .is_some()
        );
        let quads = painted_quads(window);
        assert!(
            quads
                .iter()
                .any(|q| q.background == filled_track_color.into()),
            "unified resting track should stay painted while selected item is in overflow"
        );
        assert!(
            !quads
                .iter()
                .any(|q| q.background == filled_capsule_color.into()),
            "sliding capsule must hide when the selected segment overflows into the menu"
        );
    })
    .unwrap();

    // Widen back to 720px and verify RTL mirroring (`a` on right, `c` on left).
    cx.simulate_window_resize(handle.into(), size(px(720.), px(420.)));
    cx.update(|cx| {
        set_material_theme(theme.clone().direction(Direction::Rtl), cx);
    });
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        let scale = window.scale_factor();
        let rtl_a = window.find(item_id("slide-filled", "a")).bounds();
        let rtl_c = window.find(item_id("slide-filled", "c")).bounds();
        assert!(
            rtl_a.left() > rtl_c.left(),
            "RTL must place leading item `a` to the right of trailing item `c`"
        );
        let capsule_c = painted_quads(window)
            .into_iter()
            .find(|q| q.background == filled_capsule_color.into())
            .expect("capsule must reappear on `c` in RTL");
        let bounds_c = unscale_bounds(capsule_c.bounds, scale);
        assert!((bounds_c.left() - rtl_c.left()).abs() <= px(0.5));
        assert!((bounds_c.size.width - rtl_c.size.width).abs() <= px(0.5));

        window.click(item_id("slide-filled", "a"), cx);
        window.render_frame(cx);
        let capsule_a = painted_quads(window)
            .into_iter()
            .find(|q| q.background == filled_capsule_color.into())
            .expect("capsule must mirror onto `a` on the right in RTL");
        let bounds_a = unscale_bounds(capsule_a.bounds, scale);
        assert!((bounds_a.left() - rtl_a.left()).abs() <= px(0.5));
        assert!((bounds_a.size.width - rtl_a.size.width).abs() <= px(0.5));
    })
    .unwrap();
}
