//! Public-facade integration tests for content-fitted width modes (`BreadcrumbsWidth`,
//! `TabsWidth`, `ChipGroupWidth`) and default `Tabs` sliding underline indicator.

use std::time::Duration;

use gpui::{
    AppContext, Bounds, Context, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    Point, Render, ScaledPixels, ScrollHandle, SharedString, Styled, TestAppContext, Window,
    WindowBounds, WindowOptions, div, point, px, size,
};
use gpui_material::{
    BreadcrumbItem, Breadcrumbs, BreadcrumbsWidth, ChipGroup, ChipGroupItem, ChipGroupWidth,
    MaterialTheme, NavigationItem, NavigationItems, Tabs, TabsWidth,
    foundation::{color, set_window_material_theme},
    test::{TestAppContextExt as _, TestSupportExt as _, TestWindowExt as _, painted_quads},
    theme::{ColorRole, Direction},
};

fn render_settled(window: &mut Window, cx: &mut gpui::App) {
    for _ in 0..3 {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    }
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
fn breadcrumbs_fit_content_width_shrinks_in_flex_rows_and_collapses_when_constrained(
    cx: &mut TestAppContext,
) {
    fn sample_items() -> [BreadcrumbItem; 4] {
        [
            BreadcrumbItem::new("home", "Workspace"),
            BreadcrumbItem::new("org", "Engineering"),
            BreadcrumbItem::new("crate", "Components"),
            BreadcrumbItem::new("file", "breadcrumbs.rs"),
        ]
    }

    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .id("bc-wings-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .items_center()
                        .child(div().id("bc-left-wing").test_support().flex_1().h(px(16.)))
                        .child(
                            Breadcrumbs::new("bc-wings", sample_items())
                                .width(BreadcrumbsWidth::FitContent),
                        )
                        .child(div().id("bc-right-wing").test_support().flex_1().h(px(16.))),
                )
                .child(
                    div()
                        .id("bc-center-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .justify_center()
                        .child(
                            Breadcrumbs::new("bc-center", sample_items())
                                .width(BreadcrumbsWidth::FitContent),
                        ),
                )
                .child(
                    div()
                        .id("bc-fill-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .justify_center()
                        .child(Breadcrumbs::new("bc-fill", sample_items())),
                )
        }
    }

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let bounds = Bounds {
        origin: Point::default(),
        size: size(px(720.), px(420.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Harness),
    );

    let wings_overflow = ElementId::from((ElementId::from("bc-wings"), "overflow"));
    let center_overflow = ElementId::from((ElementId::from("bc-center"), "overflow"));
    let wings_org = ElementId::from((ElementId::from("bc-wings"), SharedString::from("org")));
    let wings_home = ElementId::from((ElementId::from("bc-wings"), SharedString::from("home")));
    let wings_file = ElementId::from((ElementId::from("bc-wings"), SharedString::from("file")));

    // Wide viewport: FitContent shrinks to intrinsic path width and stays centered between
    // equal flex_1() wings and inside justify_center(), while default Fill stretches to 720px.
    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);

        let wings_row = window.find("bc-wings-row").bounds();
        let bc_wings = window.find("bc-wings").bounds();
        let left_wing = window.find("bc-left-wing").bounds();
        let right_wing = window.find("bc-right-wing").bounds();
        let center_row = window.find("bc-center-row").bounds();
        let bc_center = window.find("bc-center").bounds();
        let bc_fill = window.find("bc-fill").bounds();

        assert!(
            bc_wings.size.width > px(100.) && bc_wings.size.width < px(520.),
            "bc-wings should shrink to intrinsic path width, got {:?}",
            bc_wings.size.width
        );
        assert!(
            (bc_wings.center().x - wings_row.center().x).abs() <= px(2.),
            "bc-wings should be centered between flex_1() wings"
        );
        assert!(
            left_wing.size.width > px(80.)
                && (left_wing.size.width - right_wing.size.width).abs() <= px(2.),
            "flex_1() wings should share spare width equally: left={:?}, right={:?}",
            left_wing.size.width,
            right_wing.size.width
        );
        assert!(
            (bc_center.size.width - bc_wings.size.width).abs() <= px(2.),
            "bc-center should match intrinsic path width"
        );
        assert!(
            (bc_center.center().x - center_row.center().x).abs() <= px(2.),
            "bc-center should be centered inside justify_center()"
        );
        assert!(
            (bc_fill.size.width - px(720.)).abs() <= px(2.),
            "default Fill Breadcrumbs must stretch to 720px, got {:?}",
            bc_fill.size.width
        );
        assert!(window.try_find(wings_overflow.clone()).is_none());
        assert!(window.try_find(center_overflow.clone()).is_none());
        assert!(window.try_find(wings_org.clone()).is_some());
    })
    .unwrap();

    // Constrained viewport (220px): FitContent clamps and collapses middle segments into overflow.
    cx.simulate_window_resize(handle.into(), size(px(220.), px(420.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert!(window.find("bc-wings").bounds().size.width <= px(221.));
        assert!(window.find("bc-center").bounds().size.width <= px(221.));
        assert!(window.try_find(wings_overflow.clone()).is_some());
        assert!(window.try_find(center_overflow.clone()).is_some());
        assert!(window.try_find(wings_home.clone()).is_some());
        assert!(window.try_find(wings_file.clone()).is_some());
        assert!(window.try_find(wings_org.clone()).is_none());
    })
    .unwrap();

    // Widening back restores all segments with no overflow trigger.
    cx.simulate_window_resize(handle.into(), size(px(720.), px(420.)));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        assert!(window.try_find(wings_overflow).is_none());
        assert!(window.try_find(center_overflow).is_none());
        assert!(window.try_find(wings_org).is_some());
    })
    .unwrap();
}

#[gpui::test]
fn tabs_default_sliding_indicator_and_fit_content_width(cx: &mut TestAppContext) {
    struct Harness {
        selected: SharedString,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let make_items = |id: &'static str| {
                NavigationItems::new(
                    id,
                    "Workspace views",
                    [
                        NavigationItem::new("overview", "Overview"),
                        NavigationItem::new("activity", "Activity"),
                        NavigationItem::new("settings", "Settings"),
                    ],
                )
                .selected(self.selected.clone())
            };
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_6()
                .child(Tabs::new(make_items("default-tabs")))
                .child(
                    div()
                        .id("tabs-wings-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .id("tabs-left-wing")
                                .test_support()
                                .flex_1()
                                .h(px(16.)),
                        )
                        .child(Tabs::new(make_items("fit-tabs")).width(TabsWidth::FitContent))
                        .child(
                            div()
                                .id("tabs-right-wing")
                                .test_support()
                                .flex_1()
                                .h(px(16.)),
                        ),
                )
        }
    }

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(false);
    });
    let bounds = Bounds {
        origin: Point::default(),
        size: size(px(720.), px(360.)),
    };
    let (handle, view) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| {
            cx.new(|_| Harness {
                selected: "overview".into(),
            })
        },
    );

    let primary = color(MaterialTheme::default().colors.color(ColorRole::Primary));
    let indicator_quads_in = |window: &Window, row_bounds: Bounds<Pixels>| -> Vec<Bounds<Pixels>> {
        let scale = window.scale_factor();
        let mut rects = Vec::new();
        for rect in painted_quads(window)
            .into_iter()
            .filter(|quad| quad.background.as_solid() == Some(primary))
            .map(|quad| unscale_bounds(quad.bounds, scale))
            .filter(|rect| {
                (rect.size.height - px(3.)).abs() <= px(0.5)
                    && rect.center().y >= row_bounds.top()
                    && rect.center().y <= row_bounds.bottom()
            })
        {
            // GPUI splits a single rounded quad into sub-quads whose paint orders can
            // interleave with sibling controls; collapse identical logical rectangles.
            if !rects.contains(&rect) {
                rects.push(rect);
            }
        }
        rects
    };

    let tab_id = |row: &'static str, item: &'static str| {
        ElementId::from((ElementId::from(row), SharedString::from(item)))
    };

    // Frame 1: initial render settles indicator on "overview" with exactly one indicator quad
    // per Tabs row (no double underline), and FitContent shrinks between equal flex_1() wings.
    let (overview_cx, settings_cx) = cx
        .update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            render_settled(window, cx);

            let default_row = window.find("default-tabs").bounds();
            let overview = window.find(tab_id("default-tabs", "overview")).bounds();
            let settings = window.find(tab_id("default-tabs", "settings")).bounds();
            let default_quads = indicator_quads_in(window, default_row);
            assert_eq!(
                default_quads.len(),
                1,
                "default Tabs must paint exactly one underline indicator (no double underline)"
            );
            assert!(
                (default_quads[0].center().x - overview.center().x).abs() <= px(1.5),
                "initial default Tabs indicator must align with overview tab"
            );

            // FitContent checks.
            let wings_row = window.find("tabs-wings-row").bounds();
            let fit_row = window.find("fit-tabs").bounds();
            let left_wing = window.find("tabs-left-wing").bounds();
            let right_wing = window.find("tabs-right-wing").bounds();
            let fit_overview = window.find(tab_id("fit-tabs", "overview")).bounds();
            let fit_quads = indicator_quads_in(window, fit_row);

            assert!(
                (default_row.size.width - px(720.)).abs() <= px(2.),
                "default Fill Tabs must stretch to 720px, got {:?}",
                default_row.size.width
            );
            assert!(
                fit_row.size.width > px(150.) && fit_row.size.width < px(480.),
                "FitContent Tabs should shrink to intrinsic content width, got {:?}",
                fit_row.size.width
            );
            assert!(
                (fit_row.center().x - wings_row.center().x).abs() <= px(2.),
                "FitContent Tabs should stay centered between flex_1() wings"
            );
            assert!(
                left_wing.size.width > px(100.)
                    && (left_wing.size.width - right_wing.size.width).abs() <= px(2.),
                "flex_1() wings should share remaining space equally: left={:?}, right={:?}",
                left_wing.size.width,
                right_wing.size.width
            );
            assert_eq!(fit_quads.len(), 1);
            assert!(
                (fit_quads[0].center().x - fit_overview.center().x).abs() <= px(1.5),
                "FitContent Tabs indicator must align with its selected tab"
            );

            (overview.center().x, settings.center().x)
        })
        .unwrap();

    // Switch selection to "settings" with motion enabled -> indicator slides smoothly through
    // intermediate positions before settling on "settings".
    cx.update(|cx| {
        view.update(cx, |this, cx| {
            this.selected = "settings".into();
            cx.notify();
        });
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(60));
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        let default_row = window.find("default-tabs").bounds();
        let quads = indicator_quads_in(window, default_row);
        assert_eq!(quads.len(), 1);
        let mid_x = quads[0].center().x;
        assert!(
            mid_x > overview_cx + px(5.) && mid_x < settings_cx - px(5.),
            "default Tabs indicator must animate mid-flight between {overview_cx:?} and {settings_cx:?}, got {mid_x:?}"
        );
    })
    .unwrap();

    // Advance until settled on "settings".
    cx.executor().advance_clock(Duration::from_millis(800));
    cx.update_window(handle.into(), |_, window, cx| {
        render_settled(window, cx);
        let default_row = window.find("default-tabs").bounds();
        let quads = indicator_quads_in(window, default_row);
        assert_eq!(
            quads.len(),
            1,
            "unexpected quads in RTL default_row {default_row:?}: {quads:?}"
        );
        assert!(
            (quads[0].center().x - settings_cx).abs() <= px(1.5),
            "default Tabs indicator must settle on settings ({settings_cx:?}), got {:?}",
            quads[0].center().x
        );
    })
    .unwrap();

    // Reduced motion: switching back to "overview" snaps immediately in one frame.
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        view.update(cx, |this, cx| {
            this.selected = "overview".into();
            cx.notify();
        });
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        let default_row = window.find("default-tabs").bounds();
        let quads = indicator_quads_in(window, default_row);
        assert_eq!(
            quads.len(),
            1,
            "unexpected quads in RTL default_row {default_row:?}: {quads:?}"
        );
        assert!(
            (quads[0].center().x - overview_cx).abs() <= px(1.5),
            "reduced motion must snap Tabs indicator immediately to overview"
        );
    })
    .unwrap();

    // RTL flip with motion enabled: snaps immediately to mirrored RTL position, then slides
    // right-to-left when changing selection.
    cx.update(|cx| {
        cx.set_reduce_motion(false);
    });
    let (rtl_overview_cx, rtl_settings_cx) = cx
        .update_window(handle.into(), |_, window, cx| {
            set_window_material_theme(
                Some(MaterialTheme::default().direction(Direction::Rtl)),
                window,
                cx,
            );
            window.simulate_next_frame(cx);
            window.render_frame(cx);

            let default_row = window.find("default-tabs").bounds();
            let overview = window.find(tab_id("default-tabs", "overview")).bounds();
            let settings = window.find(tab_id("default-tabs", "settings")).bounds();
            assert!(
                overview.center().x > settings.center().x,
                "RTL must mirror overview to physical right of settings"
            );
            let quads = indicator_quads_in(window, default_row);
            assert_eq!(quads.len(), 1);
            assert!(
                (quads[0].center().x - overview.center().x).abs() <= px(1.5),
                "LTR->RTL flip must snap Tabs indicator immediately to mirrored overview"
            );
            (overview.center().x, settings.center().x)
        })
        .unwrap();

    cx.update(|cx| {
        view.update(cx, |this, cx| {
            this.selected = "settings".into();
            cx.notify();
        });
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(60));
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        let default_row = window.find("default-tabs").bounds();
        let quads = indicator_quads_in(window, default_row);
        assert_eq!(quads.len(), 1);
        let mid_x = quads[0].center().x;
        assert!(
            mid_x < rtl_overview_cx - px(5.) && mid_x > rtl_settings_cx + px(5.),
            "RTL Tabs indicator must slide right-to-left between {rtl_overview_cx:?} and {rtl_settings_cx:?}, got {mid_x:?}"
        );
    })
    .unwrap();
}

#[gpui::test]
fn chip_group_scrollable_fit_content_shrinks_and_scrolls_when_constrained(cx: &mut TestAppContext) {
    struct Harness {
        fit_scroll: ScrollHandle,
        narrow_scroll: ScrollHandle,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .id("chip-wings-row")
                        .test_support()
                        .w_full()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .id("chip-left-wing")
                                .test_support()
                                .flex_1()
                                .h(px(16.)),
                        )
                        .child(
                            ChipGroup::new(
                                "chips-fit",
                                "Short filters",
                                [
                                    ChipGroupItem::new("a", "Open"),
                                    ChipGroupItem::new("b", "Closed"),
                                ],
                            )
                            .scrollable(true)
                            .width(ChipGroupWidth::FitContent)
                            .scroll_handle(&self.fit_scroll),
                        )
                        .child(
                            div()
                                .id("chip-right-wing")
                                .test_support()
                                .flex_1()
                                .h(px(16.)),
                        ),
                )
                .child(
                    div().w_full().flex().child(
                        ChipGroup::new(
                            "chips-fill",
                            "Fill filters",
                            [
                                ChipGroupItem::new("a", "Open"),
                                ChipGroupItem::new("b", "Closed"),
                            ],
                        )
                        .scrollable(true),
                    ),
                )
                .child(
                    div().w(px(180.)).flex().child(
                        ChipGroup::new(
                            "chips-constrained",
                            "Many filters",
                            [
                                ChipGroupItem::new("one", "Alpha filter"),
                                ChipGroupItem::new("two", "Beta filter"),
                                ChipGroupItem::new("three", "Gamma filter"),
                                ChipGroupItem::new("four", "Delta filter"),
                            ],
                        )
                        .scrollable(true)
                        .width(ChipGroupWidth::FitContent)
                        .scroll_handle(&self.narrow_scroll),
                    ),
                )
        }
    }

    let (fit_scroll, narrow_scroll) = cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
        (ScrollHandle::new(), ScrollHandle::new())
    });
    let fit_for_view = fit_scroll.clone();
    let narrow_for_view = narrow_scroll.clone();
    let bounds = Bounds {
        origin: Point::default(),
        size: size(px(720.), px(360.)),
    };
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        move |_, cx| {
            cx.new(|_| Harness {
                fit_scroll: fit_for_view,
                narrow_scroll: narrow_for_view,
            })
        },
    );

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);

        let wings_row = window.find("chip-wings-row").bounds();
        let chips_fit = window.find("chips-fit").bounds();
        let left_wing = window.find("chip-left-wing").bounds();
        let right_wing = window.find("chip-right-wing").bounds();
        let chips_fill = window.find("chips-fill").bounds();
        let chips_constrained = window.find("chips-constrained").bounds();

        assert!(
            chips_fit.size.width > px(80.) && chips_fit.size.width < px(320.),
            "scrollable FitContent ChipGroup should shrink to short content, got {:?}",
            chips_fit.size.width
        );
        assert!(
            (chips_fit.center().x - wings_row.center().x).abs() <= px(2.),
            "FitContent ChipGroup should stay centered between flex_1() wings"
        );
        assert!(
            left_wing.size.width > px(180.)
                && (left_wing.size.width - right_wing.size.width).abs() <= px(2.),
            "flex_1() wings should share spare width equally: left={:?}, right={:?}",
            left_wing.size.width,
            right_wing.size.width
        );
        assert!(
            fit_scroll.max_offset().x <= px(1.),
            "short FitContent ChipGroup should not need horizontal scroll, max_offset={:?}",
            fit_scroll.max_offset().x
        );
        assert!(
            (chips_fill.size.width - px(720.)).abs() <= px(2.),
            "default Fill scrollable ChipGroup must fill 720px, got {:?}",
            chips_fill.size.width
        );
        assert!(
            chips_constrained.size.width <= px(181.),
            "constrained FitContent ChipGroup must clamp to parent width (180px), got {:?}",
            chips_constrained.size.width
        );
        assert!(
            narrow_scroll.max_offset().x > px(40.),
            "constrained FitContent ChipGroup must scroll horizontally, max_offset={:?}",
            narrow_scroll.max_offset().x
        );
    })
    .unwrap();
}
