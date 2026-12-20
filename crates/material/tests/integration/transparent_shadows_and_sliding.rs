//! Public-facade integration tests for transparent-surface shadow suppression and
//! smooth sliding-indicator foreground/state-layer transitions across `ButtonGroup`,
//! `Chip`, `Pagination`, `Dialog`, `Tooltip`, `Snackbar`, and `Toolbar`.

use gpui::{
    AppContext, Bounds, Context, ElementId, Entity, IntoElement, ParentElement, Pixels, Point,
    Render, ScaledPixels, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, point,
    px, size,
};
use gpui_material::{
    Button, Chip, Dialog, DialogColors, DialogState, MaterialTheme, Scaffold, Snackbar,
    SnackbarColors, SnackbarHost, Tooltip, TooltipColors, TooltipState,
    foundation::color,
    test::{TestAppContextExt as _, TestWindowExt as _, painted_quads},
    theme::ColorRole,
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

#[cfg(feature = "expressive-groups")]
#[gpui::test]
fn button_group_sliding_indicator_hover_crossfade_shape_inset_and_overflow(
    cx: &mut TestAppContext,
) {
    use std::{cell::Cell, rc::Rc, time::Duration};

    use gpui::{Hsla, SharedString, canvas};
    use gpui_material::{
        ButtonGroup, ButtonGroupIndicatorStyle, ButtonGroupItem, ButtonGroupWidth, ButtonVariant,
        foundation::mix_color, theme::CornerRole,
    };

    struct Harness {
        filled: SharedString,
        tonal: SharedString,
        elevated: SharedString,
        standard: SharedString,
        overflow_selected: SharedString,
        a_fg: Rc<Cell<Hsla>>,
        b_fg: Rc<Cell<Hsla>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let filled_view = cx.weak_entity();
            let tonal_view = cx.weak_entity();
            let elevated_view = cx.weak_entity();
            let standard_view = cx.weak_entity();
            let overflow_view = cx.weak_entity();
            let probe = |slot: Rc<Cell<Hsla>>| {
                move || {
                    let slot = slot.clone();
                    canvas(
                        |_, _, _| (),
                        move |_, (), window, _| {
                            slot.set(window.text_style().color);
                        },
                    )
                    .size_full()
                }
            };
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .child(
                    ButtonGroup::connected(
                        "slide-filled",
                        "Filled sliding",
                        [
                            ButtonGroupItem::new("a", "Alpha")
                                .content(px(80.), probe(self.a_fg.clone())),
                            ButtonGroupItem::new("b", "Beta")
                                .content(px(100.), probe(self.b_fg.clone())),
                        ],
                    )
                    .width(ButtonGroupWidth::FitContent)
                    .appearance(ButtonVariant::Filled)
                    .indicator_style(ButtonGroupIndicatorStyle {
                        shape: Some(CornerRole::Medium.shape()),
                        inset: px(4.),
                        ..Default::default()
                    })
                    .single_select(self.filled.clone(), move |next, _, cx| {
                        let _ = filled_view.update(cx, |this, cx| {
                            this.filled = next;
                            cx.notify();
                        });
                    }),
                )
                .child(
                    ButtonGroup::connected(
                        "slide-tonal",
                        "Tonal sliding",
                        [
                            ButtonGroupItem::new("t1", "One").content(px(70.), div),
                            ButtonGroupItem::new("t2", "Two").content(px(70.), div),
                        ],
                    )
                    .width(ButtonGroupWidth::FitContent)
                    .appearance(ButtonVariant::FilledTonal)
                    .sliding_indicator(true)
                    .single_select(self.tonal.clone(), move |next, _, cx| {
                        let _ = tonal_view.update(cx, |this, cx| {
                            this.tonal = next;
                            cx.notify();
                        });
                    }),
                )
                .child(
                    ButtonGroup::connected(
                        "slide-elevated",
                        "Elevated sliding",
                        [
                            ButtonGroupItem::new("e1", "First").content(px(80.), div),
                            ButtonGroupItem::new("e2", "Second").content(px(80.), div),
                        ],
                    )
                    .width(ButtonGroupWidth::FitContent)
                    .appearance(ButtonVariant::Elevated)
                    .sliding_indicator(true)
                    .single_select(
                        self.elevated.clone(),
                        move |next, _, cx| {
                            let _ = elevated_view.update(cx, |this, cx| {
                                this.elevated = next;
                                cx.notify();
                            });
                        },
                    ),
                )
                .child(
                    ButtonGroup::new(
                        "slide-standard",
                        "Standard elevated sliding",
                        [
                            ButtonGroupItem::new("s1", "Left").content(px(80.), div),
                            ButtonGroupItem::new("s2", "Right").content(px(80.), div),
                        ],
                    )
                    .width(ButtonGroupWidth::FitContent)
                    .appearance(ButtonVariant::Elevated)
                    .sliding_indicator(true)
                    .single_select(
                        self.standard.clone(),
                        move |next, _, cx| {
                            let _ = standard_view.update(cx, |this, cx| {
                                this.standard = next;
                                cx.notify();
                            });
                        },
                    ),
                )
                .child(
                    div().w(px(170.)).flex().child(
                        ButtonGroup::connected(
                            "slide-overflow",
                            "Overflowing elevated sliding",
                            [
                                ButtonGroupItem::new("o1", "One").content(px(80.), div),
                                ButtonGroupItem::new("o2", "Two").content(px(80.), div),
                                ButtonGroupItem::new("o3", "Three").content(px(80.), div),
                            ],
                        )
                        .appearance(ButtonVariant::Elevated)
                        .sliding_indicator(true)
                        .single_select(
                            self.overflow_selected.clone(),
                            move |next, _, cx| {
                                let _ = overflow_view.update(cx, |this, cx| {
                                    this.overflow_selected = next;
                                    cx.notify();
                                });
                            },
                        ),
                    ),
                )
        }
    }

    let theme = MaterialTheme::default();
    let on_primary = color(theme.colors.color(ColorRole::OnPrimary));
    let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));
    let filled_capsule = color(theme.colors.color(ColorRole::Primary));
    let a_fg = Rc::new(Cell::new(gpui::transparent_black()));
    let b_fg = Rc::new(Cell::new(gpui::transparent_black()));

    cx.update(|cx| {
        gpui_material::init(theme, cx);
        cx.set_reduce_motion(false);
    });
    let a_slot = a_fg.clone();
    let b_slot = b_fg.clone();
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(640.), px(420.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            cx.new(|_| Harness {
                filled: "a".into(),
                tonal: "t1".into(),
                elevated: "e1".into(),
                standard: "s1".into(),
                overflow_selected: "o1".into(),
                a_fg: a_slot,
                b_fg: b_slot,
            })
        },
    );

    let item_id = |group: &'static str, item: &'static str| {
        ElementId::from((ElementId::from(group), SharedString::from(item)))
    };
    let overflow_id = ElementId::from((ElementId::from("slide-overflow"), "overflow"));

    let (a_bounds, b_bounds) = cx
        .update_window(handle, |_, window, cx| {
            window.activate_window();
            render_settled(window, cx);
            let scale = window.scale_factor();

            assert_eq!(a_fg.get(), on_primary);
            assert_eq!(b_fg.get(), on_surface_variant);

            // Verify Medium corner radius (12dp) and 4px inset on the active Filled capsule.
            let a = window.find(item_id("slide-filled", "a")).bounds();
            let b = window.find(item_id("slide-filled", "b")).bounds();
            let capsule = painted_quads(window)
                .into_iter()
                .find(|q| {
                    q.background == filled_capsule.into()
                        && (unscale_bounds(q.bounds, scale).top() - (a.top() + px(4.))).abs()
                            <= px(6.)
                })
                .expect("Filled sliding group should paint inset Medium capsule");
            let capsule_bounds = unscale_bounds(capsule.bounds, scale);
            assert!((capsule_bounds.left() - (a.left() + px(4.))).abs() <= px(0.5));
            assert!((capsule_bounds.size.width - (a.size.width - px(8.))).abs() <= px(0.5));
            assert!((capsule.corner_radii.top_left.0 / scale - 12.).abs() <= 0.5);

            // Hover unselected, selected, standard-selected, and unified-track overflow trigger.
            for target in [
                item_id("slide-filled", "b"),
                item_id("slide-tonal", "t2"),
                item_id("slide-elevated", "e2"),
                item_id("slide-standard", "s1"),
                overflow_id.clone(),
            ] {
                window.hover(target, cx);
                window.render_frame(cx);
            }

            // Click `b` while hovering it to trigger both capsule slide and foreground crossfade.
            window.click(item_id("slide-filled", "b"), cx);
            window.render_frame(cx);
            (a, b)
        })
        .unwrap();

    let mut saw_mid_capsule = false;
    let mut saw_mid_foreground = false;
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(20));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let scale = window.scale_factor();
            if let Some(capsule) = painted_quads(window).into_iter().find(|q| {
                q.background == filled_capsule.into()
                    && (unscale_bounds(q.bounds, scale).top() - (a_bounds.top() + px(4.))).abs()
                        <= px(6.)
            }) {
                let bounds = unscale_bounds(capsule.bounds, scale);
                if bounds.center().x > a_bounds.center().x + px(4.)
                    && bounds.center().x < b_bounds.center().x - px(4.)
                {
                    saw_mid_capsule = true;
                }
            }
            let a_now = a_fg.get();
            let b_now = b_fg.get();
            if a_now != on_primary
                && a_now != on_surface_variant
                && b_now != on_primary
                && b_now != on_surface_variant
            {
                saw_mid_foreground = true;
            }
        })
        .unwrap();
    }
    assert!(
        saw_mid_capsule,
        "sliding capsule should animate smoothly between segments"
    );
    assert!(
        saw_mid_foreground,
        "sliding_indicator should smoothly crossfade foreground ink instead of snapping"
    );

    // Let animation settle on `b`.
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(a_fg.get(), mix_color(on_surface_variant, on_primary, 0.0));
        assert_eq!(b_fg.get(), mix_color(on_surface_variant, on_primary, 1.0));
    })
    .unwrap();

    // Under reduced motion, switching `b` -> `a` snaps both capsule and foreground immediately.
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update_window(handle, |_, window, cx| {
        window.click(item_id("slide-filled", "a"), cx);
        window.render_frame(cx);
        assert_eq!(a_fg.get(), on_primary);
        assert_eq!(b_fg.get(), on_surface_variant);
    })
    .unwrap();
}

#[gpui::test]
fn outlined_unselected_chip_and_split_chip_dragged_stay_transparent(cx: &mut TestAppContext) {
    struct ChipHost;

    impl Render for ChipHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .gap_4()
                .p_4()
                .child(Chip::filter("outlined-filter", "Filter").dragged(true))
                .child(
                    Chip::input("outlined-split", "Tag")
                        .on_remove("Remove Tag", None, |_, _| {})
                        .dragged(true),
                )
                .child(
                    Chip::filter("elevated-filter", "Elevated")
                        .elevated(true)
                        .dragged(true),
                )
        }
    }

    let theme = MaterialTheme::default();
    let elevated_surface = color(theme.colors.color(ColorRole::SurfaceContainerLow));

    cx.update(|cx| gpui_material::init(theme, cx));
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(560.), px(160.)),
            ))),
            ..Default::default()
        },
        |_, cx| cx.new(|_| ChipHost),
    );

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);
        let scale = window.scale_factor();
        let quads = painted_quads(window);

        // Outlined unselected dragged chips must not paint an opaque fill quad over their bounds.
        for id in [
            ElementId::from((ElementId::from("outlined-filter"), "activate")),
            ElementId::from((ElementId::from("outlined-split"), "activate")),
        ] {
            let bounds = window.find(id.clone()).bounds();
            let opaque_fills = quads
                .iter()
                .filter(|q| {
                    let qb = unscale_bounds(q.bounds, scale);
                    let overlaps = (qb.left() - bounds.left()).abs() <= px(4.)
                        && (qb.top() - bounds.top()).abs() <= px(10.);
                    overlaps && q.background.as_solid().is_some_and(|bg| bg.a > 0.)
                })
                .count();
            assert_eq!(
                opaque_fills, 0,
                "outlined unselected dragged chip {id:?} must keep a transparent container fill"
            );
        }

        // Elevated dragged chip still paints its opaque surface container.
        assert!(
            quads
                .iter()
                .any(|q| q.background == elevated_surface.into()),
            "elevated dragged chip must continue painting its opaque container fill"
        );
    })
    .unwrap();
}

#[cfg(feature = "disclosure")]
#[gpui::test]
fn pagination_mid_flight_crossfades_foreground_and_inactive_container(cx: &mut TestAppContext) {
    use std::time::Duration;

    use gpui::{Hsla, hsla};
    use gpui_material::{Pagination, PaginationColors};

    struct PaginationHost {
        page: usize,
        inactive_bg: Hsla,
    }

    impl Render for PaginationHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.weak_entity();
            div().size_full().p_4().child(
                Pagination::new("pag-slide", self.page, 4)
                    .colors(PaginationColors {
                        inactive_container: Some(self.inactive_bg),
                        ..Default::default()
                    })
                    .on_change(move |next, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.page = next;
                            cx.notify();
                        });
                    }),
            )
        }
    }

    let theme = MaterialTheme::default();
    let capsule_color = color(theme.colors.color(ColorRole::PrimaryContainer));
    let inactive_bg = hsla(0.55, 0.35, 0.78, 0.8);

    cx.update(|cx| {
        gpui_material::init(theme, cx);
        cx.set_reduce_motion(false);
    });
    let (handle, _) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(520.), px(140.)),
            ))),
            ..Default::default()
        },
        move |_, cx| {
            cx.new(|_| PaginationHost {
                page: 1,
                inactive_bg,
            })
        },
    );

    let page_id = |n: usize| ElementId::from((ElementId::from("pag-slide"), format!("page-{n}")));

    let (p1_bounds, p3_bounds) = cx
        .update_window(handle, |_, window, cx| {
            window.activate_window();
            render_settled(window, cx);
            let p1 = window.find(page_id(1)).bounds();
            let p3 = window.find(page_id(3)).bounds();
            window.click(page_id(3), cx);
            window.render_frame(cx);
            (p1, p3)
        })
        .unwrap();

    let mut saw_mid_capsule = false;
    let mut saw_mid_inactive_fade = false;
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(20));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let scale = window.scale_factor();
            for quad in painted_quads(window) {
                if quad.background == capsule_color.into() {
                    let b = unscale_bounds(quad.bounds, scale);
                    if b.center().x > p1_bounds.center().x + px(4.)
                        && b.center().x < p3_bounds.center().x - px(4.)
                    {
                        saw_mid_capsule = true;
                    }
                }
                if let Some(bg) = quad.background.as_solid()
                    && (bg.h - inactive_bg.h).abs() < 0.02
                    && (bg.s - inactive_bg.s).abs() < 0.02
                    && bg.a > 0.05
                    && bg.a < inactive_bg.a - 0.05
                {
                    saw_mid_inactive_fade = true;
                }
            }
        })
        .unwrap();
    }
    assert!(
        saw_mid_capsule,
        "Pagination active capsule should slide smoothly across pages"
    );
    assert!(
        saw_mid_inactive_fade,
        "Pagination inactive_container should crossfade smoothly during page switch"
    );

    cx.executor().advance_clock(Duration::from_millis(600));
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update_window(handle, |_, window, cx| {
        window.click(page_id(1), cx);
        window.render_frame(cx);
        let scale = window.scale_factor();
        let capsule = painted_quads(window)
            .into_iter()
            .find(|q| q.background == capsule_color.into())
            .expect("reduced-motion capsule on page 1");
        let b = unscale_bounds(capsule.bounds, scale);
        assert!((b.left() - p1_bounds.left()).abs() <= px(1.));
    })
    .unwrap();
}

#[gpui::test]
fn transparent_container_overrides_on_dialog_tooltip_snackbar_and_toolbar_render_cleanly(
    cx: &mut TestAppContext,
) {
    struct OverlayHost {
        dialog: Entity<DialogState>,
        tooltip: Entity<TooltipState>,
        snackbar: Entity<SnackbarHost>,
    }

    impl Render for OverlayHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let content = div().size_full().flex().flex_col().gap_4().p_6();
            #[cfg(feature = "toolbars")]
            let content = content.child(
                gpui_material::Toolbar::new(
                    "transparent-toolbar",
                    "Transparent toolbar",
                    [gpui_material::ToolbarAction::new(
                        "edit",
                        "Edit",
                        gpui_material::IconName::Edit,
                    )],
                )
                .colors(gpui_material::ToolbarColors {
                    container: Some(gpui::transparent_black()),
                    ..Default::default()
                }),
            );
            let content = content
                .child(
                    Tooltip::rich(
                        "transparent-tooltip",
                        Button::new("tip-trigger", "Info"),
                        "Details",
                        "Transparent tooltip body",
                    )
                    .persistent(&self.tooltip)
                    .colors(TooltipColors {
                        container: Some(gpui::transparent_black()),
                        ..Default::default()
                    }),
                )
                .child(
                    Dialog::new("transparent-dialog", &self.dialog, "Transparent dialog")
                        .description("Dialog body")
                        .colors(DialogColors {
                            container: Some(gpui::transparent_black()),
                            ..Default::default()
                        }),
                );
            Scaffold::new("transparent-scaffold", content).snackbar(self.snackbar.clone())
        }
    }

    cx.update(|cx| gpui_material::init(MaterialTheme::default(), cx));
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(720.), px(520.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            let dialog = cx.new(DialogState::new);
            let tooltip = cx.new(|_| TooltipState::new());
            let snackbar = cx.new(|_| SnackbarHost::default());
            cx.new(|_| OverlayHost {
                dialog,
                tooltip,
                snackbar,
            })
        },
    );

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        let (dialog, tooltip, snackbar) = {
            let state = host.read(cx);
            (
                state.dialog.clone(),
                state.tooltip.clone(),
                state.snackbar.clone(),
            )
        };
        dialog.update(cx, |state, cx| state.open(window, cx));
        tooltip.update(cx, |state, cx| state.show(cx));
        snackbar.update(cx, |host, cx| {
            host.push(
                Snackbar::new("Saved silently").colors(SnackbarColors {
                    container: Some(gpui::transparent_black()),
                    ..Default::default()
                }),
                window,
                cx,
            );
        });
        render_settled(window, cx);

        #[cfg(feature = "toolbars")]
        assert!(window.try_find("transparent-toolbar").is_some());
        assert!(window.try_find("tip-trigger").is_some());
        assert!(window.try_find("transparent-dialog").is_some());
    })
    .unwrap();
}

#[gpui::test]
fn expressive_sliding_indicators_clamp_spring_overshoot_to_track_bounds(cx: &mut TestAppContext) {
    use std::time::Duration;

    use gpui::{ScrollHandle, SharedString};
    use gpui_material::{
        NavigationItem, NavigationItems, TabVariant, Tabs, TabsWidth,
        foundation::set_window_material_theme,
        theme::{Direction, MotionScheme},
    };

    struct OvershootHost {
        tab: SharedString,
        scroll_tab: SharedString,
        scroll: ScrollHandle,
        #[cfg(feature = "expressive-groups")]
        group: SharedString,
        #[cfg(feature = "expressive-groups")]
        overflow_group: SharedString,
        #[cfg(feature = "disclosure")]
        page: usize,
    }

    impl Render for OvershootHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let tab_view = cx.weak_entity();
            let scroll_tab_view = cx.weak_entity();
            let root = div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_6()
                .child(
                    Tabs::new(
                        NavigationItems::new(
                            "exp-tabs",
                            "Expressive tabs",
                            [
                                NavigationItem::new("t0", "One"),
                                NavigationItem::new("t1", "Middle"),
                                NavigationItem::new("t2", "Longer End Tab"),
                            ],
                        )
                        .selected(self.tab.clone())
                        .on_select(move |id, _, cx| {
                            let id = id.clone();
                            let _ = tab_view.update(cx, |this, cx| {
                                this.tab = id;
                                cx.notify();
                            });
                        }),
                    )
                    .variant(TabVariant::Secondary)
                    .width(TabsWidth::FitContent),
                )
                .child(
                    div().w(px(220.)).child(
                        Tabs::new(
                            NavigationItems::new(
                                "exp-scroll-tabs",
                                "Scrollable expressive tabs",
                                [
                                    NavigationItem::new("s0", "First"),
                                    NavigationItem::new("s1", "Second"),
                                    NavigationItem::new("s2", "Third"),
                                    NavigationItem::new("s3", "Fourth"),
                                ],
                            )
                            .selected(self.scroll_tab.clone())
                            .on_select(move |id, _, cx| {
                                let id = id.clone();
                                let _ = scroll_tab_view.update(cx, |this, cx| {
                                    this.scroll_tab = id;
                                    cx.notify();
                                });
                            }),
                        )
                        .variant(TabVariant::Secondary)
                        .scrollable(true)
                        .scroll_handle(&self.scroll)
                        .edge_padding(px(0.)),
                    ),
                );

            #[cfg(feature = "expressive-groups")]
            let root = {
                use gpui_material::{
                    ButtonGroup, ButtonGroupItem, ButtonGroupWidth, ButtonVariant,
                };
                let group_view = cx.weak_entity();
                let overflow_view = cx.weak_entity();
                root.child(
                    ButtonGroup::connected(
                        "exp-group",
                        "Expressive group",
                        [
                            ButtonGroupItem::new("g0", "Short").content(px(60.), div),
                            ButtonGroupItem::new("g1", "Longer Label").content(px(120.), div),
                            ButtonGroupItem::new("g2", "Trailing").content(px(90.), div),
                        ],
                    )
                    .width(ButtonGroupWidth::FitContent)
                    .appearance(ButtonVariant::Filled)
                    .sliding_indicator(true)
                    .single_select(self.group.clone(), move |next, _, cx| {
                        let _ = group_view.update(cx, |this, cx| {
                            this.group = next;
                            cx.notify();
                        });
                    }),
                )
                .child(
                    div().w(px(200.)).flex().child(
                        ButtonGroup::connected(
                            "exp-overflow-group",
                            "Overflowing expressive group",
                            [
                                ButtonGroupItem::new("og0", "A").content(px(60.), div),
                                ButtonGroupItem::new("og1", "B").content(px(70.), div),
                                ButtonGroupItem::new("og2", "C").content(px(80.), div),
                            ],
                        )
                        .appearance(ButtonVariant::Filled)
                        .sliding_indicator(true)
                        .single_select(
                            self.overflow_group.clone(),
                            move |next, _, cx| {
                                let _ = overflow_view.update(cx, |this, cx| {
                                    this.overflow_group = next;
                                    cx.notify();
                                });
                            },
                        ),
                    ),
                )
            };

            #[cfg(feature = "disclosure")]
            let root = {
                use gpui_material::Pagination;
                let pag_view = cx.weak_entity();
                root.child(
                    Pagination::new("exp-pag", self.page, 5)
                        .show_first_last(true)
                        .on_change(move |next, _, cx| {
                            let _ = pag_view.update(cx, |this, cx| {
                                this.page = next;
                                cx.notify();
                            });
                        }),
                )
            };

            root
        }
    }

    let theme = MaterialTheme {
        motion: MotionScheme::Expressive,
        ..MaterialTheme::default()
    };
    let primary = color(theme.colors.color(ColorRole::Primary));
    #[cfg(feature = "disclosure")]
    let primary_container = color(theme.colors.color(ColorRole::PrimaryContainer));

    cx.update(|cx| {
        gpui_material::init(theme.clone(), cx);
        cx.set_reduce_motion(false);
    });
    let (handle, host) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(680.), px(460.)),
            ))),
            ..Default::default()
        },
        |_, cx| {
            cx.new(|_| OvershootHost {
                tab: "t2".into(),
                scroll_tab: "s1".into(),
                scroll: ScrollHandle::new(),
                #[cfg(feature = "expressive-groups")]
                group: "g2".into(),
                #[cfg(feature = "expressive-groups")]
                overflow_group: "og0".into(),
                #[cfg(feature = "disclosure")]
                page: 5,
            })
        },
    );

    let child_id = |parent: &'static str, child: &'static str| {
        ElementId::from((ElementId::from(parent), SharedString::from(child)))
    };

    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut dir_theme = theme.clone();
        dir_theme.layout.direction = direction;
        cx.update_window(handle, |_, window, cx| {
            window.activate_window();
            set_window_material_theme(Some(dir_theme), window, cx);
            host.update(cx, |this, cx| {
                this.tab = "t2".into();
                this.scroll_tab = "s1".into();
                #[cfg(feature = "expressive-groups")]
                {
                    this.group = "g2".into();
                    this.overflow_group = "og0".into();
                }
                #[cfg(feature = "disclosure")]
                {
                    this.page = 5;
                }
                cx.notify();
            });
            render_settled(window, cx);
        })
        .unwrap();

        // Trigger end-to-end transitions that produce strong Expressive spring overshoot
        // at both leading and trailing edges.
        cx.update_window(handle, |_, window, cx| {
            host.update(cx, |this, cx| {
                this.tab = "t0".into();
                this.scroll_tab = "s0".into();
                #[cfg(feature = "expressive-groups")]
                {
                    this.group = "g0".into();
                    this.overflow_group = "og1".into();
                }
                #[cfg(feature = "disclosure")]
                {
                    this.page = 1;
                }
                cx.notify();
            });
            window.render_frame(cx);
        })
        .unwrap();

        let eps = px(0.75);
        let mut saw_tabs = false;
        #[cfg(feature = "expressive-groups")]
        let mut saw_group = false;
        #[cfg(feature = "expressive-groups")]
        let mut saw_overflow_group = false;
        #[cfg(feature = "disclosure")]
        let mut saw_pag = false;
        for _ in 0..24 {
            cx.executor().advance_clock(Duration::from_millis(12));
            cx.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                let scale = window.scale_factor();
                let quads = painted_quads(window);

                // Fixed Tabs: indicator stays inside [first, last] tab strip on every frame.
                let tabs_row = window.find("exp-tabs").bounds();
                let t0 = window.find(child_id("exp-tabs", "t0")).bounds();
                let t2 = window.find(child_id("exp-tabs", "t2")).bounds();
                let tab_span = t0.union(&t2);
                for q in quads.iter().filter(|q| q.background == primary.into()) {
                    let b = unscale_bounds(q.bounds, scale);
                    if b.size.height <= px(4.)
                        && b.center().y >= tabs_row.top()
                        && b.center().y <= tabs_row.bottom()
                    {
                        saw_tabs = true;
                        assert!(
                            b.left() >= tab_span.left() - eps
                                && b.right() <= tab_span.right() + eps,
                            "Tabs ({direction:?}) indicator overshot strip bounds: quad={b:?}, span={tab_span:?}"
                        );
                    }
                }

                // ButtonGroup: capsule stays inside [g0, g2] and never overshoots into overflow trigger.
                #[cfg(feature = "expressive-groups")]
                {
                    let g0 = window.find(child_id("exp-group", "g0")).bounds();
                    let g2 = window.find(child_id("exp-group", "g2")).bounds();
                    let g_span = g0.union(&g2);
                    for q in quads.iter().filter(|q| q.background == primary.into()) {
                        let b = unscale_bounds(q.bounds, scale);
                        if b.size.height >= px(24.)
                            && b.center().y >= g_span.top()
                            && b.center().y <= g_span.bottom()
                        {
                            saw_group = true;
                            assert!(
                                b.left() >= g_span.left() - eps
                                    && b.right() <= g_span.right() + eps,
                                "ButtonGroup ({direction:?}) capsule overshot track bounds: quad={b:?}, span={g_span:?}"
                            );
                        }
                    }

                    let og0 = window.find(child_id("exp-overflow-group", "og0")).bounds();
                    let og1 = window.find(child_id("exp-overflow-group", "og1")).bounds();
                    let og_span = og0.union(&og1);
                    for q in quads.iter().filter(|q| q.background == primary.into()) {
                        let b = unscale_bounds(q.bounds, scale);
                        if b.size.height >= px(24.)
                            && b.center().y >= og_span.top()
                            && b.center().y <= og_span.bottom()
                        {
                            saw_overflow_group = true;
                            assert!(
                                b.left() >= og_span.left() - eps
                                    && b.right() <= og_span.right() + eps,
                                "Overflowing ButtonGroup ({direction:?}) capsule overshot selectable segments onto overflow trigger: quad={b:?}, span={og_span:?}"
                            );
                        }
                    }
                }

                // Pagination: capsule stays inside [page-1, page-5] and never collides with nav arrows.
                #[cfg(feature = "disclosure")]
                {
                    let p1 = window.find(child_id("exp-pag", "page-1")).bounds();
                    let p5 = window.find(child_id("exp-pag", "page-5")).bounds();
                    let p_span = p1.union(&p5);
                    for q in quads
                        .iter()
                        .filter(|q| q.background == primary_container.into())
                    {
                        let b = unscale_bounds(q.bounds, scale);
                        if b.center().y >= p_span.top() && b.center().y <= p_span.bottom() {
                            saw_pag = true;
                            assert!(
                                b.left() >= p_span.left() - eps
                                    && b.right() <= p_span.right() + eps,
                                "Pagination ({direction:?}) capsule overshot page pills onto nav arrows: quad={b:?}, span={p_span:?}"
                            );
                        }
                    }
                }
            })
            .unwrap();
        }
        assert!(
            saw_tabs,
            "Tabs ({direction:?}) should paint sliding indicator quads"
        );
        #[cfg(feature = "expressive-groups")]
        {
            assert!(
                saw_group,
                "ButtonGroup ({direction:?}) should paint sliding capsule quads"
            );
            assert!(
                saw_overflow_group,
                "Overflowing ButtonGroup ({direction:?}) should paint sliding capsule quads"
            );
        }
        #[cfg(feature = "disclosure")]
        assert!(
            saw_pag,
            "Pagination ({direction:?}) should paint sliding capsule quads"
        );
    }

    // Scrollable Tabs: manual scrolling still translates the indicator off-screen with its tab.
    cx.update_window(handle, |_, window, cx| {
        set_window_material_theme(Some(theme), window, cx);
        host.update(cx, |this, cx| {
            this.scroll_tab = "s0".into();
            cx.notify();
        });
        render_settled(window, cx);
        let scroll = host.read(cx).scroll.clone();
        let row = window.find("exp-scroll-tabs").bounds();
        let scale = window.scale_factor();
        let initial_left = painted_quads(window)
            .into_iter()
            .filter(|q| q.background == primary.into())
            .map(|q| unscale_bounds(q.bounds, scale))
            .find(|b| b.size.height <= px(4.) && b.center().y >= row.top() && b.center().y <= row.bottom())
            .expect("scrollable Tabs should paint indicator for s0")
            .left();
        scroll.set_offset(point(px(-40.), px(0.)));
        window.render_frame(cx);
        let shifted = painted_quads(window)
            .into_iter()
            .filter(|q| q.background == primary.into())
            .map(|q| unscale_bounds(q.bounds, scale))
            .find(|b| b.size.height <= px(4.) && b.center().y >= row.top() && b.center().y <= row.bottom())
            .expect("scrollable Tabs indicator should remain partially visible at -40px scroll");
        assert!(
            shifted.left() < initial_left - px(10.),
            "scrollable Tabs indicator must translate with scroll offset (initial={initial_left:?}, shifted={:?})",
            shifted.left()
        );
    })
    .unwrap();
}
