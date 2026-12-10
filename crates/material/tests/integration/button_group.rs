//! Public-facade integration tests for `ButtonGroup` width invalidation, test visibility,
//! and single-selection / tab-list accessibility semantics.

use gpui::{
    AppContext, Context, ElementId, IntoElement, ParentElement, Render, Role, SharedString, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_material::{
    ButtonGroup, ButtonGroupItem, ButtonGroupRole, MaterialTheme,
    test::{TestQueryExt as _, TestWindowExt as _},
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
