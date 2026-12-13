//! Regression tests verifying that rounded/polygon surfaces and controls do not
//! have their drop shadows clipped into square corner artifacts by outer
//! `overflow_hidden` / `overflow_*_scroll` containers.
//!
//! Note on GPUI's `painted_quads()` inspection: GPUI splits rounded quads into
//! 9-slice strips whose per-slice `content_mask` is clamped to the quad's own
//! bounds, whereas plain rectangular quads (`CornerShape::uniform(0.)`, no
//! border) preserve the exact `window.snapped_content_mask()` shared with
//! `window.paint_drop_shadows(...)`. We therefore probe the exact clip mask on
//! rectangular configurations and also verify rounded scrolling/layout geometry.

use std::time::Duration;

use gpui::{
    AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    Quad, Render, ScaledPixels, ScrollHandle, Styled, TestAppContext, Window, WindowBounds,
    WindowOptions, div, point, px, size,
};
use gpui_material::{
    BottomAppBar, Button, ChipGroup, ChipGroupItem, DialogState, Icon, IconButton, IconName,
    MaterialShape, MaterialShapeView, MaterialTheme, Menu, MenuItem, MenuSurfaceStyle, Sheet,
    SheetEdge, SheetMode, Surface, SwipeToDismiss, SwipeToDismissState, SwipeToDismissValue,
    test::{TestAppContextExt as _, TestSupportExt as _, TestWindowExt as _, painted_quads},
    theme::{ColorRole, CornerShape, Elevation},
};

fn scaled_f32(value: ScaledPixels) -> f32 {
    value.0
}

fn surface_quads_near(window: &Window, target: Bounds<Pixels>) -> Vec<Quad> {
    let scale = window.scale_factor();
    let t_left = f32::from(target.left()) * scale;
    let t_top = f32::from(target.top()) * scale;
    let t_right = f32::from(target.right()) * scale;
    let t_bottom = f32::from(target.bottom()) * scale;
    painted_quads(window)
        .into_iter()
        .filter(|quad| {
            let b = quad.bounds;
            (scaled_f32(b.left()) - t_left).abs() <= 4.
                && (scaled_f32(b.right()) - t_right).abs() <= 4.
                && (scaled_f32(b.top()) - t_top).abs() <= 4.
                && (scaled_f32(b.bottom()) - t_bottom).abs() <= 4.
        })
        .collect()
}

fn assert_quad_mask_unclipped_on_all_sides(quads: &[Quad], label: &str) {
    assert!(!quads.is_empty(), "{label} should paint a surface quad");
    for quad in quads {
        let mask = quad.content_mask.bounds;
        let b = quad.bounds;
        assert!(
            mask.left() < b.left()
                && mask.top() < b.top()
                && mask.right() > b.right()
                && mask.bottom() > b.bottom(),
            "{label} surface (and its drop shadows) must not be clipped to its own box (mask={mask:?}, bounds={b:?})"
        );
    }
}

#[gpui::test]
fn menu_open_scroll_and_exit_keep_surface_shadows_unclipped(cx: &mut TestAppContext) {
    struct MenuHost {
        open: bool,
        rounded: bool,
        scroll: ScrollHandle,
    }

    impl Render for MenuHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let items: Vec<_> = (0..18)
                .map(|i| MenuItem::new(format!("item-{i}"), format!("Action {i}")))
                .collect();
            let toggle = cx.listener(|this, _: &(), _, cx| {
                this.open = !this.open;
                cx.notify();
            });
            let shape = if self.rounded {
                CornerShape::uniform(20.)
            } else {
                CornerShape::uniform(0.)
            };
            div().size_full().p(px(64.)).child(
                Menu::new("styled-menu", Button::new("trigger", "Open"), items)
                    .open(self.open)
                    .track_scroll(&self.scroll)
                    .appearance(MenuSurfaceStyle {
                        shape: Some(shape),
                        shadow_elevation: Some(Elevation::Level3),
                        ..MenuSurfaceStyle::default()
                    })
                    .on_open_change(move |open, window, cx| {
                        if !open {
                            toggle(&(), window, cx);
                        }
                    }),
            )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(800.), px(640.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            cx.new(|_| MenuHost {
                open: true,
                rounded: false,
                scroll: ScrollHandle::new(),
            })
        },
    );
    let win = handle.into();

    cx.background_executor
        .advance_clock(Duration::from_millis(400));
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let menu_bounds = window.find("menu").bounds();
        let quads = surface_quads_near(window, menu_bounds);
        assert_quad_mask_unclipped_on_all_sides(&quads, "open Menu");

        // Switch to 20px rounded corners and verify scrolling keeps the outer surface fixed.
        host.update(cx, |this, cx| {
            this.rounded = true;
            cx.notify();
        });
        window.render_frame(cx);
        let rounded_bounds = window.find("menu").bounds();
        let scroll = host.read(cx).scroll.clone();
        assert!(
            scroll.max_offset().y > px(40.),
            "Menu inner viewport must scroll when items exceed max height"
        );
        scroll.set_offset(point(px(0.), px(-40.)));
        window.render_frame(cx);
        assert_eq!(scroll.offset().y, px(-40.));
        assert_eq!(
            window.find("menu").bounds(),
            rounded_bounds,
            "scrolling inner rows must not shift the outer rounded Menu surface"
        );

        // Switch back to rectangular shape first so the presented snapshot records the
        // rectangular surface, then close to probe exact content_mask during exit animation.
        host.update(cx, |this, cx| {
            this.rounded = false;
            cx.notify();
        });
        window.render_frame(cx);
        host.update(cx, |this, cx| {
            this.open = false;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();

    cx.background_executor
        .advance_clock(Duration::from_millis(50));
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let exit_bounds = window
            .find((gpui::ElementId::from("styled-menu"), "menu-exit"))
            .bounds();
        let quads = surface_quads_near(window, exit_bounds);
        assert_quad_mask_unclipped_on_all_sides(&quads, "exiting Menu");
    })
    .unwrap();
}

#[cfg(feature = "date-time")]
#[gpui::test]
fn docked_date_picker_places_scroll_viewport_inside_padded_surface(cx: &mut TestAppContext) {
    use gpui_material::date_time::{DatePicker, DatePickerState, DatePickerVariant, DateSelection};

    struct DockedDateHost {
        state: Entity<DatePickerState>,
    }

    impl Render for DockedDateHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(48.)).child(
                DatePicker::new(
                    "travel-date",
                    "Choose date",
                    &self.state,
                    DateSelection::Single(None),
                )
                .variant(DatePickerVariant::Docked),
            )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(800.), px(640.)),
            ))),
            ..Default::default()
        },
        |window, cx| {
            let state = cx.new(|cx| DatePickerState::new(window, cx));
            cx.new(|_| DockedDateHost { state })
        },
    );
    let win = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let state = host.read(cx).state.clone();
        state.update(cx, |state, cx| {
            state.open(
                DateSelection::Single(None),
                DatePickerVariant::Docked,
                &Default::default(),
                window,
                cx,
            );
        });
        window.render_frame(cx);
        let docked_bounds = window
            .find((gpui::ElementId::from("travel-date"), "docked"))
            .bounds();
        let scroll_bounds = window
            .find((gpui::ElementId::from("travel-date"), "docked-scroll"))
            .bounds();
        // `docked-scroll` lives inside the 12px-padded outer Surface so `overflow_y_scroll()`
        // cannot clip the Surface's 16px rounded corners or Elevation::Level3 drop shadows.
        assert!(
            scroll_bounds.left() >= docked_bounds.left() + px(11.)
                && scroll_bounds.top() >= docked_bounds.top() + px(11.)
                && scroll_bounds.right() <= docked_bounds.right() - px(11.)
                && scroll_bounds.bottom() <= docked_bounds.bottom() - px(11.),
            "Docked DatePicker scroll viewport must live inside the 12px-padded outer Surface (docked={docked_bounds:?}, scroll={scroll_bounds:?})"
        );
    })
    .unwrap();
}

#[gpui::test]
fn bottom_app_bar_keeps_top_elevation_shadow_unclipped(cx: &mut TestAppContext) {
    struct BarHost;

    impl Render for BarHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col().justify_end().child(
                BottomAppBar::new("bottom-bar").actions([IconButton::new(
                    "search",
                    "Search",
                    Icon::new(IconName::Search),
                )
                .into_any_element()]),
            )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(640.), px(320.)),
            ))),
            ..Default::default()
        },
        |_, cx| cx.new(|_| BarHost),
    );
    let win = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let bar_bounds = window.find("bottom-bar").bounds();
        let quads = surface_quads_near(window, bar_bounds);
        assert!(
            !quads.is_empty(),
            "BottomAppBar must paint its surface quad"
        );
        for quad in &quads {
            assert!(
                quad.content_mask.bounds.top() < quad.bounds.top(),
                "BottomAppBar top shadow must not be clipped by outer container (mask={:?}, bounds={:?})",
                quad.content_mask.bounds,
                quad.bounds
            );
        }
    })
    .unwrap();
}

#[cfg(feature = "search")]
#[gpui::test]
fn search_bar_scroll_trigger_keeps_shadows_unclipped_at_rest_and_edges_during_scroll(
    cx: &mut TestAppContext,
) {
    use gpui::StatefulInteractiveElement as _;
    use gpui_material::{SearchBar, SearchScrollState, SearchStyle, TextFieldState};

    struct SearchHost {
        input: Entity<TextFieldState>,
        bar_scroll: Entity<SearchScrollState>,
        linked: ScrollHandle,
    }

    impl Render for SearchHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(40.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    SearchBar::inline("scroll-search", "Search docs", &self.input)
                        .style(SearchStyle {
                            shape: Some(CornerShape::uniform(0.)),
                            shadow_elevation: Some(Elevation::Level2),
                            ..SearchStyle::default()
                        })
                        .scroll_behavior(&self.bar_scroll)
                        .track_scroll(&self.linked),
                )
                .child(
                    div()
                        .id("linked-list")
                        .h(px(200.))
                        .overflow_y_scroll()
                        .track_scroll(&self.linked)
                        .child(div().h(px(900.))),
                )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(640.), px(480.)),
            ))),
            ..Default::default()
        },
        |window, cx| {
            let input = cx.new(|cx| TextFieldState::new(window, cx));
            let bar_scroll = cx.new(|_| SearchScrollState::new());
            cx.new(|_| SearchHost {
                input,
                bar_scroll,
                linked: ScrollHandle::new(),
            })
        },
    );
    let win = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let trigger_bounds = window
            .find((gpui::ElementId::from("scroll-search"), "search-scroll"))
            .bounds();
        let quads = surface_quads_near(window, trigger_bounds);
        assert_quad_mask_unclipped_on_all_sides(&quads, "resting SearchBar with scroll_behavior");

        // Partially scroll down so SearchBar begins collapsing upward.
        host.read(cx).linked.set_offset(point(px(0.), px(-20.)));
        window.render_frame(cx);
        let shell_bounds = window
            .find((gpui::ElementId::from("scroll-search"), "search-scroll"))
            .bounds();
        let scale = window.scale_factor();
        let shell_top = f32::from(shell_bounds.top()) * scale;
        let quads: Vec<_> = painted_quads(window)
            .into_iter()
            .filter(|q| {
                let b = q.bounds;
                (scaled_f32(b.left()) - f32::from(shell_bounds.left()) * scale).abs() <= 4.
                    && (scaled_f32(b.right()) - f32::from(shell_bounds.right()) * scale).abs() <= 4.
                    && scaled_f32(b.size.height) >= 40. * scale
            })
            .collect();
        assert!(
            !quads.is_empty(),
            "partially scrolled SearchBar must still paint its surface quad"
        );
        for quad in &quads {
            let mask = quad.content_mask.bounds;
            let b = quad.bounds;
            assert!(
                (scaled_f32(mask.top()) - shell_top).abs() <= 1.5,
                "partially scrolled SearchBar should clip at its top edge"
            );
            assert!(
                mask.left() < b.left() && mask.right() > b.right() && mask.bottom() > b.bottom(),
                "partially scrolled SearchBar must keep left, right, and bottom shadows unclipped (mask={mask:?}, bounds={b:?})"
            );
        }
    })
    .unwrap();
}

#[gpui::test]
fn standard_sheet_presence_clips_only_hidden_edge(cx: &mut TestAppContext) {
    struct SheetHost {
        state: Entity<DialogState>,
        open: bool,
        edge: SheetEdge,
    }

    impl Render for SheetHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sheet_id = if self.edge == SheetEdge::Bottom {
                "std-bottom-sheet"
            } else {
                "std-side-sheet"
            };
            let sheet = Sheet::new(
                sheet_id,
                &self.state,
                "Details",
                div().h(px(140.)).child("Body"),
            )
            .mode(SheetMode::Standard)
            .open(self.open)
            .edge(self.edge)
            .extent(px(220.))
            .shape(CornerShape::uniform(0.))
            .shadow_elevation(Elevation::Level3);
            if self.edge == SheetEdge::Bottom {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .child(sheet)
            } else {
                div().size_full().flex().flex_row().child(sheet)
            }
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(800.), px(640.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            let state = cx.new(DialogState::new);
            cx.new(|_| SheetHost {
                state,
                open: false,
                edge: SheetEdge::Bottom,
            })
        },
    );
    let win = handle.into();

    // Bottom standard sheet entering: top shadow must stay unclipped while bottom edge clips.
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        host.update(cx, |this, cx| {
            this.open = true;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();

    cx.background_executor
        .advance_clock(Duration::from_millis(60));
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let presence_bounds = window
            .find((gpui::ElementId::from("std-bottom-sheet"), "sheet-presence"))
            .bounds();
        let scale = window.scale_factor();
        let sheet_quads: Vec<_> = painted_quads(window)
            .into_iter()
            .filter(|q| {
                let b = q.bounds;
                (scaled_f32(b.top()) - f32::from(presence_bounds.top()) * scale).abs() <= 4.
                    && scaled_f32(b.size.width) >= 300. * scale
            })
            .collect();
        assert!(
            !sheet_quads.is_empty(),
            "animating Bottom Standard Sheet must paint its surface quad"
        );
        for quad in &sheet_quads {
            assert!(
                quad.content_mask.bounds.top() < quad.bounds.top(),
                "animating Bottom Standard Sheet must not clip top shadow (mask={:?}, bounds={:?})",
                quad.content_mask.bounds,
                quad.bounds
            );
        }

        // Mount a fresh closed Start side sheet, then open it to sample mid-entry.
        host.update(cx, |this, cx| {
            this.edge = SheetEdge::Start;
            this.open = false;
            cx.notify();
        });
        window.render_frame(cx);
        host.update(cx, |this, cx| {
            this.open = true;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();

    cx.background_executor
        .advance_clock(Duration::from_millis(60));
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let presence_bounds = window
            .find((gpui::ElementId::from("std-side-sheet"), "sheet-presence"))
            .bounds();
        let scale = window.scale_factor();
        let side_quads: Vec<_> = painted_quads(window)
            .into_iter()
            .filter(|q| {
                let b = q.bounds;
                (scaled_f32(b.right()) - f32::from(presence_bounds.right()) * scale).abs() <= 6.
                    && scaled_f32(b.size.height) >= 400. * scale
                    && scaled_f32(b.size.width) >= 100. * scale
            })
            .collect();
        assert!(
            !side_quads.is_empty(),
            "animating Start Standard Sheet must paint its surface quad"
        );
        for quad in &side_quads {
            assert!(
                quad.content_mask.bounds.right() > quad.bounds.right(),
                "animating Start Standard Sheet must not clip trailing shadow (mask={:?}, bounds={:?})",
                quad.content_mask.bounds,
                quad.bounds
            );
        }
    })
    .unwrap();
}

#[cfg(feature = "toolbars")]
#[gpui::test]
fn floating_toolbar_slide_clips_only_hidden_edge(cx: &mut TestAppContext) {
    use gpui_material::{
        Toolbar, ToolbarAction, ToolbarExitDirection, ToolbarScrollBehavior, ToolbarScrollState,
    };

    struct ToolbarHost {
        scroll: Entity<ToolbarScrollState>,
    }

    impl Render for ToolbarHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(48.)).child(
                Toolbar::new(
                    "float-bar",
                    "Actions",
                    [
                        ToolbarAction::new("edit", "Edit", IconName::Edit),
                        ToolbarAction::new("search", "Search", IconName::Search),
                    ],
                )
                .shape(CornerShape::uniform(0.))
                .scroll_state(&self.scroll)
                .scroll_behavior(ToolbarScrollBehavior {
                    exit_direction: Some(ToolbarExitDirection::Top),
                    ..Default::default()
                }),
            )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(800.), px(480.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            let scroll = cx.new(|_| ToolbarScrollState::new());
            cx.new(|_| ToolbarHost { scroll })
        },
    );
    let win = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let scroll = host.read(cx).scroll.clone();
        scroll.update(cx, |state, cx| {
            state.set_collapsed_fraction(0.4, cx);
        });
        window.render_frame(cx);
        let toolbar_bounds = window.find("float-bar").bounds();
        let scale = window.scale_factor();
        let tb_top = f32::from(toolbar_bounds.top()) * scale;
        let tb_quads: Vec<_> = painted_quads(window)
            .into_iter()
            .filter(|q| {
                let b = q.bounds;
                scaled_f32(b.left()) >= (f32::from(toolbar_bounds.left()) - 4.) * scale
                    && scaled_f32(b.right()) <= (f32::from(toolbar_bounds.right()) + 4.) * scale
                    && scaled_f32(b.size.height) >= 40. * scale
                    && scaled_f32(b.size.width) >= 80. * scale
            })
            .collect();
        assert!(
            !tb_quads.is_empty(),
            "sliding Floating Toolbar must paint its background quad"
        );
        for quad in &tb_quads {
            let mask = quad.content_mask.bounds;
            let b = quad.bounds;
            assert!(
                (scaled_f32(mask.top()) - tb_top).abs() <= 2.,
                "top-sliding Floating Toolbar should clip at its top edge (mask={mask:?}, toolbar={toolbar_bounds:?})"
            );
            assert!(
                mask.left() < b.left() && mask.right() > b.right() && mask.bottom() > b.bottom(),
                "top-sliding Floating Toolbar must keep left, right, and bottom shadows unclipped (mask={mask:?}, bounds={b:?})"
            );
        }
    })
    .unwrap();
}

#[gpui::test]
fn polygon_surface_and_shape_view_render_with_clip_backdrop_and_shadows(cx: &mut TestAppContext) {
    struct PolygonHost;

    impl Render for PolygonHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let backdrop = gpui::rgb(0xffffff).into();
            div()
                .size_full()
                .p(px(48.))
                .flex()
                .items_start()
                .gap(px(48.))
                .child(
                    div().id("poly-passive").test_support().child(
                        Surface::new(ColorRole::PrimaryContainer)
                            .polygon_shape(MaterialShape::Cookie6Sided)
                            .shadow_elevation(Elevation::Level3)
                            .shape_clip_backdrop(backdrop)
                            .w(px(96.))
                            .h(px(96.)),
                    ),
                )
                .child(
                    div().id("poly-control").test_support().child(
                        Surface::clickable(
                            "poly-btn",
                            "Shape button",
                            ColorRole::SecondaryContainer,
                        )
                        .polygon_shape(MaterialShape::Burst)
                        .shadow_elevation(Elevation::Level3)
                        .shape_clip_backdrop(backdrop)
                        .w(px(96.))
                        .h(px(96.)),
                    ),
                )
                .child(
                    MaterialShapeView::new(MaterialShape::Sunny)
                        .id("poly-animated")
                        .size(px(96.))
                        .shadow_elevation(Elevation::Level3)
                        .clip_backdrop(backdrop)
                        .rotate_period(Duration::from_secs(4)),
                )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(640.), px(320.)),
            ))),
            ..Default::default()
        },
        |_, cx| cx.new(|_| PolygonHost),
    );
    let win = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        for id in ["poly-passive", "poly-control", "poly-animated"] {
            let bounds = window.find(id).bounds();
            assert_eq!(bounds.size, size(px(96.), px(96.)), "{id} size preserved");
        }
    })
    .unwrap();
}

#[gpui::test]
fn scrollable_elevated_chip_group_and_swipe_to_dismiss_preserve_shadows(cx: &mut TestAppContext) {
    struct ContainerHost {
        swipe: Entity<SwipeToDismissState>,
    }

    impl Render for ContainerHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(48.))
                .flex()
                .flex_col()
                .gap(px(32.))
                .child(
                    ChipGroup::new(
                        "elevated-chips",
                        "Filters",
                        [
                            ChipGroupItem::new("a", "Alpha"),
                            ChipGroupItem::new("b", "Beta"),
                            ChipGroupItem::new("c", "Gamma"),
                        ],
                    )
                    .elevated(true)
                    .scrollable(true),
                )
                .child(
                    div().w(px(280.)).child(SwipeToDismiss::new(
                        "swipe-card",
                        &self.swipe,
                        Surface::new(ColorRole::SurfaceContainerLow)
                            .shape(CornerShape::uniform(0.))
                            .shadow_elevation(Elevation::Level2)
                            .w_full()
                            .h(px(80.))
                            .child("Swipeable card"),
                    )),
                )
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(640.), px(420.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            let swipe = cx.new(|_| SwipeToDismissState::new());
            cx.new(|_| ContainerHost { swipe })
        },
    );
    let win = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);

        // 1. Scrollable elevated ChipGroup leaves vertical & leading insets inside its scroll clip
        //    so elevated chip shadows are not clipped flat against the viewport edges.
        let group_bounds = window.find("elevated-chips").bounds();
        let chip_id =
            gpui::ElementId::from((gpui::ElementId::from("elevated-chips"), "a"));
        let chip_bounds = window.find((chip_id, "activate")).bounds();
        assert!(
            chip_bounds.top() >= group_bounds.top() + px(4.)
                && chip_bounds.bottom() <= group_bounds.bottom() - px(6.)
                && chip_bounds.left() >= group_bounds.left() + px(4.),
            "scrollable elevated ChipGroup must reserve shadow insets around chips (group={group_bounds:?}, chip={chip_bounds:?})"
        );

        // 2. Resting SwipeToDismiss does not clip Card::elevated() shadows on any side.
        let card_bounds = window.find("swipe-card").bounds();
        let resting_quads = surface_quads_near(window, card_bounds);
        assert_quad_mask_unclipped_on_all_sides(&resting_quads, "resting SwipeToDismiss card");

        // 3. Mid-swipe SwipeToDismiss clips horizontally while keeping top/bottom shadows unclipped.
        let swipe = host.read(cx).swipe.clone();
        swipe.update(cx, |state, cx| {
            state.dismiss(SwipeToDismissValue::StartToEnd, window, cx);
        });
        window.render_frame(cx);
    })
    .unwrap();

    cx.background_executor
        .advance_clock(Duration::from_millis(50));
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let swipe_bounds = window.find("swipe-card").bounds();
        let scale = window.scale_factor();
        let swipe_quads: Vec<_> = painted_quads(window)
            .into_iter()
            .filter(|q| {
                let b = q.bounds;
                (scaled_f32(b.top()) - f32::from(swipe_bounds.top()) * scale).abs() <= 4.
                    && (scaled_f32(b.bottom()) - f32::from(swipe_bounds.bottom()) * scale).abs()
                        <= 4.
            })
            .collect();
        assert!(
            !swipe_quads.is_empty(),
            "mid-swipe SwipeToDismiss card must still paint its surface quad"
        );
        for quad in &swipe_quads {
            let mask = quad.content_mask.bounds;
            let b = quad.bounds;
            assert!(
                mask.top() < b.top() && mask.bottom() > b.bottom(),
                "mid-swipe SwipeToDismiss must keep top and bottom shadows unclipped (mask={mask:?}, bounds={b:?})"
            );
        }
    })
    .unwrap();
}
