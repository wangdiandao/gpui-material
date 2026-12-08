//! Integration tests for `Sheet` and `Dialog` `viewport_insets` / `scrim_top_inset`
//! and modal `Sheet` dialog accessibility semantics.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, Render, Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, point,
    px, size,
};
use gpui_material::{
    Button, Dialog, DialogCloseReason, DialogState, DialogVariant, LogicalEdges, MaterialRoot,
    MaterialTheme, Sheet, SheetEdge, SheetMode, SheetPlacement,
    foundation::{set_window_material_theme, window_material_theme},
    test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    theme::Direction,
};

fn click_point(window: &mut Window, pos: gpui::Point<Pixels>, cx: &mut gpui::App) {
    window.pointer_down(pos, MouseButton::Left, cx);
    window.pointer_up(pos, MouseButton::Left, cx);
    window.render_frame(cx);
}

#[gpui::test]
fn modal_sheet_scrim_top_inset_keeps_chrome_interactive_and_exposes_dialog_role(
    cx: &mut TestAppContext,
) {
    struct SheetInsetHost {
        state: Entity<DialogState>,
        edge: Cell<SheetEdge>,
        placement: Cell<SheetPlacement>,
        titlebar_clicks: Rc<Cell<usize>>,
        underlay_clicks: Rc<Cell<usize>>,
    }

    impl Render for SheetInsetHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let titlebar_clicks = self.titlebar_clicks.clone();
            let underlay_clicks = self.underlay_clicks.clone();
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .id("titlebar")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(48.))
                        .flex()
                        .items_center()
                        .px(px(16.))
                        .child(Button::new("titlebar-btn", "Window Action").on_activate(
                            move |_, _| {
                                titlebar_clicks.set(titlebar_clicks.get() + 1);
                            },
                        )),
                )
                .child(
                    div()
                        .id("underlay-area")
                        .absolute()
                        .top(px(100.))
                        .left(px(340.))
                        .child(
                            Button::new("underlay-btn", "Underlay").on_activate(move |_, _| {
                                underlay_clicks.set(underlay_clicks.get() + 1);
                            }),
                        ),
                )
                .child(
                    Sheet::new(
                        "inset-sheet",
                        &self.state,
                        "Inspector",
                        div().child("Sheet body"),
                    )
                    .mode(SheetMode::Modal)
                    .edge(self.edge.get())
                    .placement(self.placement.get())
                    .extent(px(280.))
                    .scrim_top_inset(px(48.)),
                )
        }
    }

    let titlebar_clicks = Rc::new(Cell::new(0));
    let underlay_clicks = Rc::new(Cell::new(0));
    let (handle, view, state) = cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
        let state = cx.new(DialogState::new);
        let mut view_entity = None;
        let bounds = gpui::Bounds {
            origin: gpui::Point::default(),
            size: size(px(800.), px(600.)),
        };
        let handle = MaterialRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            |_, cx| {
                let s = state.clone();
                let tc = titlebar_clicks.clone();
                let uc = underlay_clicks.clone();
                let view = cx.new(|cx| {
                    cx.observe(&s, |_, _, cx| cx.notify()).detach();
                    SheetInsetHost {
                        state: s,
                        edge: Cell::new(SheetEdge::End),
                        placement: Cell::new(SheetPlacement::Docked),
                        titlebar_clicks: tc,
                        underlay_clicks: uc,
                    }
                });
                view_entity = Some(view.clone());
                view
            },
        )
        .unwrap();
        (handle, view_entity.unwrap(), state)
    });

    let cases = [
        (SheetEdge::End, SheetPlacement::Docked),
        (SheetEdge::End, SheetPlacement::Detached),
        (SheetEdge::Start, SheetPlacement::Docked),
        (SheetEdge::Bottom, SheetPlacement::Docked),
    ];

    let mut expected_titlebar_clicks = 0usize;
    for (edge, placement) in cases {
        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            view.update(cx, |host, cx| {
                host.edge.set(edge);
                host.placement.set(placement);
                cx.notify();
            });
            state.update(cx, |s, cx| s.open(window, cx));
            window.render_frame(cx);

            // Verify Role::Dialog is exposed via test_support on the modal Sheet.
            let dialogs = window.find_all_by_role(Role::Dialog);
            assert_eq!(dialogs.len(), 1, "{edge:?} {placement:?}");
            let sheet = window.find("inset-sheet");
            assert_eq!(sheet.role(), Some(Role::Dialog));
            assert_eq!(sheet.label(), Some("Inspector"));

            // Verify sheet surface stays strictly inside the inset region [48, 600].
            let bounds = sheet.bounds();
            assert!(
                bounds.top() >= px(48.) - px(1.),
                "{edge:?} {placement:?}: top {:?} must stay >= 48px",
                bounds.top()
            );
            assert!(
                bounds.bottom() <= px(600.) + px(1.),
                "{edge:?} {placement:?}: bottom {:?} must not overflow 600px",
                bounds.bottom()
            );
            if edge != SheetEdge::Bottom {
                let expected_top = if placement == SheetPlacement::Detached {
                    px(48. + 16.)
                } else {
                    px(48.)
                };
                let expected_bottom = if placement == SheetPlacement::Detached {
                    px(600. - 16.)
                } else {
                    px(600.)
                };
                assert!(
                    (bounds.top() - expected_top).abs() <= px(1.),
                    "{edge:?} {placement:?}: got top {:?}, expected {expected_top:?}",
                    bounds.top()
                );
                assert!(
                    (bounds.bottom() - expected_bottom).abs() <= px(1.),
                    "{edge:?} {placement:?}: got bottom {:?}, expected {expected_bottom:?}",
                    bounds.bottom()
                );
            }

            // Clicking the titlebar button at y ~= 20px works and does NOT close the sheet.
            let titlebar_center = window.find("titlebar-btn").bounds().center();
            assert!(titlebar_center.y < px(48.));
            click_point(window, titlebar_center, cx);
            expected_titlebar_clicks += 1;
            assert_eq!(titlebar_clicks.get(), expected_titlebar_clicks);
            assert!(
                state.read(cx).is_open(),
                "{edge:?} {placement:?}: titlebar click must not close modal sheet"
            );

            // Clicking inside the inset scrim (below 48px, outside sheet panel) closes the sheet
            // and does NOT reach the underlay button.
            let scrim_point = window.find("underlay-btn").bounds().center();
            assert!(scrim_point.y > px(48.));
            click_point(window, scrim_point, cx);
            assert_eq!(underlay_clicks.get(), 0);
            assert!(!state.read(cx).is_open());
            assert_eq!(
                state.read(cx).last_close_reason(),
                Some(DialogCloseReason::OutsideClick)
            );

            // Re-open and verify Escape still closes the sheet.
            state.update(cx, |s, cx| s.open(window, cx));
            window.render_frame(cx);
            assert!(state.read(cx).is_open());
            window.press("escape", cx);
            window.render_frame(cx);
            assert!(!state.read(cx).is_open());
            assert_eq!(
                state.read(cx).last_close_reason(),
                Some(DialogCloseReason::Escape)
            );
        })
        .unwrap();
    }
}

#[gpui::test]
fn dialog_viewport_insets_keeps_excluded_regions_interactive_and_mirrors_rtl(
    cx: &mut TestAppContext,
) {
    struct DialogInsetHost {
        state: Entity<DialogState>,
        insets: Cell<LogicalEdges>,
        use_top_convenience: Cell<bool>,
        variant: Cell<DialogVariant>,
        titlebar_clicks: Rc<Cell<usize>>,
        left_clicks: Rc<Cell<usize>>,
        right_clicks: Rc<Cell<usize>>,
    }

    impl Render for DialogInsetHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let titlebar_clicks = self.titlebar_clicks.clone();
            let left_clicks = self.left_clicks.clone();
            let right_clicks = self.right_clicks.clone();
            let mut dialog = Dialog::new("inset-dialog", &self.state, "Preferences")
                .variant(self.variant.get())
                .description("Adjust workspace settings.")
                .width(px(320.));
            if self.use_top_convenience.get() {
                dialog = dialog.scrim_top_inset(px(48.));
            } else {
                dialog = dialog.viewport_insets(self.insets.get());
            }
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .id("titlebar")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(48.))
                        .flex()
                        .items_center()
                        .px(px(16.))
                        .child(
                            Button::new("titlebar-btn", "Caption").on_activate(move |_, _| {
                                titlebar_clicks.set(titlebar_clicks.get() + 1);
                            }),
                        ),
                )
                .child(
                    div()
                        .id("left-rail")
                        .absolute()
                        .top(px(100.))
                        .left(px(8.))
                        .child(Button::new("left-rail-btn", "L").on_activate(move |_, _| {
                            left_clicks.set(left_clicks.get() + 1);
                        })),
                )
                .child(
                    div()
                        .id("right-rail")
                        .absolute()
                        .top(px(100.))
                        .right(px(8.))
                        .child(Button::new("right-rail-btn", "R").on_activate(move |_, _| {
                            right_clicks.set(right_clicks.get() + 1);
                        })),
                )
                .child(dialog)
        }
    }

    let titlebar_clicks = Rc::new(Cell::new(0));
    let left_clicks = Rc::new(Cell::new(0));
    let right_clicks = Rc::new(Cell::new(0));
    let (handle, view, state) = cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
        let state = cx.new(DialogState::new);
        let mut view_entity = None;
        let bounds = gpui::Bounds {
            origin: gpui::Point::default(),
            size: size(px(800.), px(600.)),
        };
        let handle = MaterialRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            |_, cx| {
                let s = state.clone();
                let tc = titlebar_clicks.clone();
                let lc = left_clicks.clone();
                let rc = right_clicks.clone();
                let view = cx.new(|cx| {
                    cx.observe(&s, |_, _, cx| cx.notify()).detach();
                    DialogInsetHost {
                        state: s,
                        insets: Cell::new(LogicalEdges {
                            start: 80.,
                            top: 48.,
                            end: 0.,
                            bottom: 0.,
                        }),
                        use_top_convenience: Cell::new(true),
                        variant: Cell::new(DialogVariant::Basic),
                        titlebar_clicks: tc,
                        left_clicks: lc,
                        right_clicks: rc,
                    }
                });
                view_entity = Some(view.clone());
                view
            },
        )
        .unwrap();
        (handle, view_entity.unwrap(), state)
    });

    // 1. scrim_top_inset(48px): top bar remains clickable; rail below 48px is occluded by scrim.
    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        assert_eq!(window.find_all_by_role(Role::Dialog).len(), 1);
        let titlebar_pos = window.find("titlebar-btn").bounds().center();
        click_point(window, titlebar_pos, cx);
        assert_eq!(titlebar_clicks.get(), 1);
        assert!(state.read(cx).is_open());

        let left_pos = window.find("left-rail-btn").bounds().center();
        click_point(window, left_pos, cx);
        assert_eq!(left_clicks.get(), 0);
        assert!(!state.read(cx).is_open());
        assert_eq!(
            state.read(cx).last_close_reason(),
            Some(DialogCloseReason::OutsideClick)
        );
    })
    .unwrap();

    // 2. viewport_insets { start: 80, top: 48 } in LTR:
    //    both top bar and physical left rail stay interactive; physical right is inside scrim.
    cx.update_window(handle.into(), |_, window, cx| {
        view.update(cx, |host, cx| {
            host.use_top_convenience.set(false);
            cx.notify();
        });
        state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        let panel_bounds = window.find("inset-dialog").bounds();
        let expected_center_x = px(80. + (800. - 80.) / 2.);
        let expected_center_y = px(48. + (600. - 48.) / 2.);
        assert!(
            (panel_bounds.center().x - expected_center_x).abs() <= px(2.),
            "LTR dialog center.x {:?} expected {expected_center_x:?}",
            panel_bounds.center().x
        );
        assert!(
            (panel_bounds.center().y - expected_center_y).abs() <= px(2.),
            "LTR dialog center.y {:?} expected {expected_center_y:?}",
            panel_bounds.center().y
        );

        let titlebar_pos = window.find("titlebar-btn").bounds().center();
        click_point(window, titlebar_pos, cx);
        assert_eq!(titlebar_clicks.get(), 2);
        assert!(state.read(cx).is_open());

        let left_pos = window.find("left-rail-btn").bounds().center();
        assert!(left_pos.x < px(80.));
        click_point(window, left_pos, cx);
        assert_eq!(left_clicks.get(), 1);
        assert!(state.read(cx).is_open());

        let right_pos = window.find("right-rail-btn").bounds().center();
        click_point(window, right_pos, cx);
        assert_eq!(right_clicks.get(), 0);
        assert!(!state.read(cx).is_open());
        assert_eq!(
            state.read(cx).last_close_reason(),
            Some(DialogCloseReason::OutsideClick)
        );
    })
    .unwrap();

    // 3. Same viewport_insets { start: 80, top: 48 } in RTL:
    //    `start` mirrors to the physical RIGHT edge, so physical right rail stays interactive
    //    while physical left is now inside the scrim.
    cx.update_window(handle.into(), |_, window, cx| {
        let mut theme = window_material_theme(window, cx).clone();
        theme.layout.direction = Direction::Rtl;
        set_window_material_theme(Some(theme), window, cx);
        state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        let panel_bounds = window.find("inset-dialog").bounds();
        let expected_center_x = px((800. - 80.) / 2.);
        assert!(
            (panel_bounds.center().x - expected_center_x).abs() <= px(2.),
            "RTL dialog center.x {:?} expected {expected_center_x:?}",
            panel_bounds.center().x
        );

        let titlebar_pos = window.find("titlebar-btn").bounds().center();
        click_point(window, titlebar_pos, cx);
        assert_eq!(titlebar_clicks.get(), 3);
        assert!(state.read(cx).is_open());

        let right_pos = window.find("right-rail-btn").bounds().center();
        assert!(right_pos.x > px(720.));
        click_point(window, right_pos, cx);
        assert_eq!(right_clicks.get(), 1);
        assert!(state.read(cx).is_open());

        let left_pos = window.find("left-rail-btn").bounds().center();
        click_point(window, left_pos, cx);
        assert_eq!(left_clicks.get(), 1);
        assert!(!state.read(cx).is_open());
        assert_eq!(
            state.read(cx).last_close_reason(),
            Some(DialogCloseReason::OutsideClick)
        );

        // Escape still closes the inset dialog.
        state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(!state.read(cx).is_open());
        assert_eq!(
            state.read(cx).last_close_reason(),
            Some(DialogCloseReason::Escape)
        );
    })
    .unwrap();

    // 4. FullScreen dialog in compact window with scrim_top_inset(48px) fills only [48, 600]
    //    and leaves the titlebar interactive.
    cx.simulate_window_resize(handle.into(), size(px(500.), px(600.)));
    cx.update_window(handle.into(), |_, window, cx| {
        view.update(cx, |host, cx| {
            host.use_top_convenience.set(true);
            host.variant.set(DialogVariant::FullScreen);
            cx.notify();
        });
        state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        let panel_bounds = window.find("inset-dialog").bounds();
        assert!(
            (panel_bounds.top() - px(48.)).abs() <= px(1.),
            "FullScreen dialog top {:?} expected 48px",
            panel_bounds.top()
        );
        assert!(
            (panel_bounds.bottom() - px(600.)).abs() <= px(1.),
            "FullScreen dialog bottom {:?} expected 600px",
            panel_bounds.bottom()
        );
        let titlebar_pos = window.find("titlebar-btn").bounds().center();
        click_point(window, titlebar_pos, cx);
        assert_eq!(titlebar_clicks.get(), 4);
        assert!(state.read(cx).is_open());
    })
    .unwrap();
}

#[gpui::test]
fn exiting_modal_host_preserves_viewport_insets_during_exit_animation(cx: &mut TestAppContext) {
    struct ExitHost {
        dialog_state: Entity<DialogState>,
        sheet_state: Entity<DialogState>,
        titlebar_clicks: Rc<Cell<usize>>,
    }

    impl Render for ExitHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let titlebar_clicks = self.titlebar_clicks.clone();
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .id("titlebar")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(48.))
                        .flex()
                        .items_center()
                        .px(px(16.))
                        .child(
                            Button::new("titlebar-btn", "Chrome").on_activate(move |_, _| {
                                titlebar_clicks.set(titlebar_clicks.get() + 1);
                            }),
                        ),
                )
                .child(
                    Dialog::new("exiting-dialog", &self.dialog_state, "Exit check")
                        .width(px(300.))
                        .viewport_insets(LogicalEdges {
                            start: 120.,
                            top: 48.,
                            end: 0.,
                            bottom: 0.,
                        }),
                )
                .child(
                    Sheet::new(
                        "exiting-sheet",
                        &self.sheet_state,
                        "Exit sheet",
                        div().child("Body"),
                    )
                    .mode(SheetMode::Modal)
                    .edge(SheetEdge::End)
                    .placement(SheetPlacement::Docked)
                    .extent(px(260.))
                    .scrim_top_inset(px(48.)),
                )
        }
    }

    let titlebar_clicks = Rc::new(Cell::new(0));
    let (handle, dialog_state, sheet_state) = cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(false);
        let dialog_state = cx.new(DialogState::new);
        let sheet_state = cx.new(DialogState::new);
        let bounds = gpui::Bounds {
            origin: gpui::Point::default(),
            size: size(px(800.), px(600.)),
        };
        let handle = MaterialRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            |_, cx| {
                let ds = dialog_state.clone();
                let ss = sheet_state.clone();
                let tc = titlebar_clicks.clone();
                cx.new(|cx| {
                    cx.observe(&ds, |_, _, cx| cx.notify()).detach();
                    cx.observe(&ss, |_, _, cx| cx.notify()).detach();
                    ExitHost {
                        dialog_state: ds,
                        sheet_state: ss,
                        titlebar_clicks: tc,
                    }
                })
            },
        )
        .unwrap();
        (handle, dialog_state, sheet_state)
    });

    // Open dialog, settle entrance, close, and inspect mid-exit bounds.
    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        dialog_state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(300));
    let opened_dialog = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let bounds = window.find("exiting-dialog").bounds();
            window.press("escape", cx);
            window.render_frame(cx);
            bounds
        })
        .unwrap();
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let exiting = window.find("exiting-dialog").bounds();
        assert!(
            (exiting.center().x - opened_dialog.center().x).abs() <= px(1.),
            "exiting dialog shifted horizontally: opened {:?}, exiting {:?}",
            opened_dialog.center(),
            exiting.center()
        );
        click_point(window, point(px(40.), px(20.)), cx);
        assert_eq!(titlebar_clicks.get(), 1);
    })
    .unwrap();

    // Let dialog finish exiting, then test exiting Sheet keeps top == 48px.
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("exiting-dialog").is_none());
        sheet_state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let opened = window.find("exiting-sheet").bounds();
        assert!((opened.top() - px(48.)).abs() <= px(1.));
        window.press("escape", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let exiting = window.find("exiting-sheet").bounds();
        assert!(
            (exiting.top() - px(48.)).abs() <= px(1.),
            "exiting sheet jumped above top inset: {:?}",
            exiting
        );
    })
    .unwrap();
}
