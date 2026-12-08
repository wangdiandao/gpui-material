//! Facade integration tests for `project_base_theme`, interactive `Scrollbar`,
//! 0 fps guards, and default scrollbars inside `Menu`, `Dialog`, and `Sheet`.

use std::time::Duration;

use gpui::{
    AppContext, Bounds, Context, Entity, Hsla, InputEvent as _, InteractiveElement, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Render, ScaledPixels, ScrollDelta, ScrollEvent, ScrollHandle,
    StatefulInteractiveElement, Styled, TestAppContext, TouchPhase, Window, WindowBounds,
    WindowOptions, div, point, px, size,
};
use gpui_material::{
    Button, Dialog, DialogState, MaterialTheme, Menu, MenuItem, ReduceMotionPreference, Scrollbar,
    ScrollbarColors, ScrollbarMode, ScrollbarPlacement, ScrollbarStyle, Sheet, SheetEdge,
    SheetMode, ThemeScope, current_base_theme,
    foundation::color,
    project_base_theme, set_material_theme, set_reduce_motion_preference,
    test::{TestAppContextExt as _, TestWindowExt as _, painted_quads},
    theme::{Appearance, ColorRole, Direction, MotionScheme, StateLayer},
};

fn draw_and_count_frames(cx: &mut TestAppContext, handle: gpui::AnyWindowHandle) -> usize {
    cx.update_window(handle, |_, window, cx| {
        window.simulate_next_frame(cx);
        window.refresh();
        window.draw(cx).clear(cx);
        window.simulate_next_frame(cx)
    })
    .unwrap()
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
fn project_base_theme_projects_m3_radii_motion_scheme_and_reduce_motion_guard(
    cx: &mut TestAppContext,
) {
    struct EmptyView;
    impl Render for EmptyView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    cx.update(|cx| {
        gpui_material::init(MaterialTheme::baseline(Appearance::Light), cx);
        cx.set_reduce_motion(false);
    });

    let (handle, _) =
        cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| EmptyView));

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();

        let standard = MaterialTheme::baseline(Appearance::Light).motion(MotionScheme::Standard);
        let projected_std = project_base_theme(&standard, cx);
        assert_eq!(projected_std.tokens.radius.none, px(0.));
        assert_eq!(projected_std.tokens.radius.sm, px(4.));
        assert_eq!(projected_std.tokens.radius.md, px(8.));
        assert_eq!(projected_std.tokens.radius.lg, px(12.));
        assert_eq!(projected_std.tokens.radius.xl, px(16.));
        assert_eq!(projected_std.tokens.radius.full, px(9999.));

        let std_motion = projected_std.scrollbar.motion();
        assert!(std_motion.enter() > Duration::ZERO);
        assert!(std_motion.exit() > std_motion.enter());
        assert!(std_motion.expand() > Duration::ZERO);
        assert_eq!(std_motion.entrance(), std_motion.thumb_hover_entrance());

        let expressive = MaterialTheme::baseline(Appearance::Dark).motion(MotionScheme::Expressive);
        let projected_exp = project_base_theme(&expressive, cx);
        let exp_motion = projected_exp.scrollbar.motion();
        assert!(exp_motion.expand() > std_motion.expand());
        assert_ne!(
            exp_motion.thumb_hover_entrance(),
            std_motion.thumb_hover_entrance(),
            "Expressive scheme should project SlideAndFade thumb hover entrance"
        );

        set_material_theme(expressive.clone(), cx);
        assert_eq!(
            current_base_theme(window, cx).scrollbar.motion(),
            exp_motion,
            "active Base theme must inherit projected MotionScheme scrollbar motion"
        );

        // Enabling reduced motion zeroes both global and local projected scrollbar motion (0 fps).
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
        let reduced_projected = project_base_theme(&expressive, cx);
        let reduced_local = current_base_theme(window, cx).scrollbar.motion();
        for motion in [reduced_projected.scrollbar.motion(), reduced_local] {
            assert_eq!(motion.enter(), Duration::ZERO);
            assert_eq!(motion.exit(), Duration::ZERO);
            assert_eq!(motion.expand(), Duration::ZERO);
            assert_eq!(motion.entrance(), motion.thumb_hover_entrance());
        }
    })
    .unwrap();
}

#[gpui::test]
fn interactive_scrollbar_drag_track_jump_rtl_theme_scope_and_zero_fps_guards(
    cx: &mut TestAppContext,
) {
    struct ScrollHost {
        scroll: ScrollHandle,
        mode: ScrollbarMode,
        placement: ScrollbarPlacement,
        direction: Direction,
        scope_dark: bool,
        content_height: Pixels,
        clipped_offscreen: bool,
    }

    impl Render for ScrollHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let panel = div()
                .relative()
                .w(px(200.))
                .h(px(160.))
                .child(
                    div()
                        .id("scroll-viewport")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .child(div().w_full().h(self.content_height)),
                )
                .child(
                    Scrollbar::vertical("interactive-sb", &self.scroll)
                        .mode(self.mode)
                        .placement(self.placement),
                );

            let content = if self.clipped_offscreen {
                div()
                    .w(px(240.))
                    .h(px(60.))
                    .overflow_hidden()
                    .child(div().pt(px(300.)).child(panel))
                    .into_any_element()
            } else {
                div().p(px(20.)).child(panel).into_any_element()
            };

            let mut scope = ThemeScope::new(content).direction(self.direction);
            if self.scope_dark {
                scope = scope.theme(MaterialTheme::baseline(Appearance::Dark));
            }
            scope
        }
    }

    let light = MaterialTheme::baseline(Appearance::Light);
    let dark = MaterialTheme::baseline(Appearance::Dark);
    let light_thumb = color(light.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.38);
    let light_thumb_hover = color(light.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.56);
    let light_thumb_active = color(light.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.72);
    let light_track_active =
        color(light.colors.color(ColorRole::OnSurface)).opacity(StateLayer::Pressed.opacity());
    let dark_thumb = color(dark.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.38);

    cx.update(|cx| {
        gpui_material::init(light.clone(), cx);
        cx.set_reduce_motion(true);
    });

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(0.), px(0.)),
            size(px(360.), px(300.)),
        ))),
        ..Default::default()
    };
    let (handle, view) = cx.open_material_window(options, |_, cx| {
        cx.new(|_| ScrollHost {
            scroll: ScrollHandle::new(),
            mode: ScrollbarMode::Always,
            placement: ScrollbarPlacement::Logical,
            direction: Direction::Ltr,
            scope_dark: false,
            content_height: px(800.),
            clipped_offscreen: false,
        })
    });
    let win: gpui::AnyWindowHandle = handle.into();

    cx.update_window(win, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
        let scale = window.scale_factor();

        // Resting LTR thumb sits on the right edge of the viewport [20..220, 20..180] with M3 pill corners.
        let thumb_quad = painted_quads(window)
            .into_iter()
            .find(|q| q.background == light_thumb.into())
            .expect("resting M3 scrollbar thumb should be painted");
        let thumb_bounds = unscale_bounds(thumb_quad.bounds, scale);
        assert!(
            thumb_bounds.left() > px(200.),
            "LTR vertical thumb should sit on the right edge: {thumb_bounds:?}"
        );
        assert_eq!(thumb_bounds.size.width, px(4.));
        assert_eq!(px(thumb_quad.corner_radii.top_left.0 / scale), px(2.));

        // Hovering the thumb paints the M3 hover thumb color and active track wash.
        let thumb_center = thumb_bounds.center();
        window.dispatch_event(
            MouseMoveEvent {
                position: thumb_center,
                pressed_button: None,
                modifiers: Modifiers::none(),
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        let quads = painted_quads(window);
        assert!(
            quads
                .iter()
                .any(|q| q.background == light_thumb_hover.into()),
            "hovering thumb should paint M3 hover thumb state color"
        );
        assert!(
            quads
                .iter()
                .any(|q| q.background == light_track_active.into()),
            "hovering thumb should paint M3 track active state layer"
        );

        // Dragging the thumb scrolls the viewport and paints the active thumb state color.
        window.dispatch_event(
            MouseDownEvent {
                position: thumb_center,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        assert!(
            painted_quads(window)
                .iter()
                .any(|q| q.background == light_thumb_active.into()),
            "dragging thumb should paint M3 active thumb state color"
        );
        window.dispatch_event(
            MouseMoveEvent {
                position: point(thumb_center.x, thumb_center.y + px(80.)),
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                position: point(thumb_center.x, thumb_center.y + px(80.)),
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        let after_drag = view.read(cx).scroll.offset().y;
        assert!(
            after_drag < px(-100.),
            "dragging thumb downward must scroll viewport, got {after_drag:?}"
        );

        // Clicking near the top of the track jumps back toward the top.
        window.dispatch_event(
            MouseDownEvent {
                position: point(thumb_center.x, px(28.)),
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                position: point(thumb_center.x, px(28.)),
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        let after_jump = view.read(cx).scroll.offset().y;
        assert!(
            after_jump > after_drag,
            "clicking track above thumb must jump scroll offset upward: {after_jump:?} vs {after_drag:?}"
        );
    })
    .unwrap();

    // Reduced motion must keep 0 pending animation frames after interaction.
    assert_eq!(
        draw_and_count_frames(cx, win),
        0,
        "reduced motion scrollbar must schedule 0 animation frames"
    );

    // RTL + Dark ThemeScope mirrors logical vertical scrollbar to left edge and applies Dark colors
    // without mutating the Light Base global.
    cx.update(|cx| {
        view.update(cx, |host, cx| {
            host.direction = Direction::Rtl;
            host.scope_dark = true;
            cx.notify();
        });
    });
    cx.update_window(win, |_, window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        assert_eq!(
            current_base_theme(window, cx).appearance,
            project_base_theme(&light, cx).appearance,
            "window-level Base theme outside ThemeScope must stay Light"
        );
        let rtl_thumb = painted_quads(window)
            .into_iter()
            .find(|q| q.background == dark_thumb.into())
            .expect("Dark ThemeScope should paint Dark M3 scrollbar thumb");
        let rtl_bounds = unscale_bounds(rtl_thumb.bounds, scale);
        assert!(
            rtl_bounds.left() < px(32.),
            "RTL Logical vertical scrollbar must sit on the left edge: {rtl_bounds:?}"
        );
    })
    .unwrap();

    // Off-screen clipped viewport skips prepaint/paint completely (0 quads, 0 frames).
    cx.update(|cx| {
        cx.set_reduce_motion(false);
        view.update(cx, |host, cx| {
            host.clipped_offscreen = true;
            host.mode = ScrollbarMode::Scrolling;
            cx.notify();
        });
    });
    assert_eq!(
        draw_and_count_frames(cx, win),
        0,
        "clipped off-screen scrollbar must schedule 0 frames"
    );
    cx.update_window(win, |_, window, _| {
        assert!(
            !painted_quads(window)
                .iter()
                .any(|q| q.background == dark_thumb.into()),
            "clipped off-screen scrollbar must not paint quads"
        );
    })
    .unwrap();

    // Non-overflowing content skips prepaint/paint completely (0 quads, 0 frames).
    cx.update(|cx| {
        view.update(cx, |host, cx| {
            host.clipped_offscreen = false;
            host.content_height = px(100.);
            host.mode = ScrollbarMode::Always;
            cx.notify();
        });
    });
    assert_eq!(
        draw_and_count_frames(cx, win),
        0,
        "non-overflowing scrollbar must schedule 0 frames"
    );
    cx.update_window(win, |_, window, _| {
        assert!(
            !painted_quads(window)
                .iter()
                .any(|q| q.background == dark_thumb.into()),
            "non-overflowing scrollbar must not paint quads"
        );
    })
    .unwrap();
}

#[gpui::test]
fn menu_dialog_and_side_sheet_attach_default_interactive_scrollbars(cx: &mut TestAppContext) {
    struct OverlayHost {
        menu_open: bool,
        menu_scroll: ScrollHandle,
        dialog_state: Entity<DialogState>,
        sheet_state: Entity<DialogState>,
    }

    impl Render for OverlayHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.weak_entity();
            let items = (0..30)
                .map(|i| MenuItem::new(format!("item-{i}"), format!("Menu action {i}")))
                .collect::<Vec<_>>();
            let tall_body = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children((0..30).map(|i| div().h(px(32.)).child(format!("Row {i}"))));
            let tall_sheet_body = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children((0..30).map(|i| div().h(px(32.)).child(format!("Sheet row {i}"))));

            div()
                .size_full()
                .p_4()
                .child(
                    Menu::new("long-menu", Button::new("open-menu", "Open Menu"), items)
                        .open(self.menu_open)
                        .track_scroll(&self.menu_scroll)
                        .on_open_change(move |open, _, cx| {
                            let _ = view.update(cx, |host, cx| {
                                host.menu_open = open;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Dialog::new("long-dialog", &self.dialog_state, "Long dialog").body(tall_body),
                )
                .child(
                    Sheet::new(
                        "long-sheet",
                        &self.sheet_state,
                        "Inspector",
                        tall_sheet_body,
                    )
                    .edge(SheetEdge::End)
                    .mode(SheetMode::Modal),
                )
        }
    }

    let theme = MaterialTheme::baseline(Appearance::Light);
    let thumb_color = color(theme.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.38);
    let active_thumb_color = color(theme.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.72);

    cx.update(|cx| {
        gpui_material::init(theme, cx);
        cx.set_reduce_motion(true);
    });

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(0.), px(0.)),
            size(px(800.), px(500.)),
        ))),
        ..Default::default()
    };
    let (handle, host) = cx.open_material_window(options, |_, cx| {
        let dialog_state = cx.new(DialogState::new);
        let sheet_state = cx.new(DialogState::new);
        cx.new(|_| OverlayHost {
            menu_open: true,
            menu_scroll: ScrollHandle::new(),
            dialog_state,
            sheet_state,
        })
    });
    let win: gpui::AnyWindowHandle = handle.into();

    let wheel_and_drag_scrollbar = |window: &mut Window,
                                    cx: &mut gpui::App,
                                    region_bounds: Bounds<Pixels>|
     -> Point<Pixels> {
        // Wheel scroll to reveal the default Scrolling-mode scrollbar.
        window.dispatch_event(
            ScrollEvent {
                position: region_bounds.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(-24.))),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        let scale = window.scale_factor();

        let thumb_bounds = painted_quads(window)
            .into_iter()
            .filter_map(|q| {
                let bounds = unscale_bounds(q.bounds, scale);
                (q.background == thumb_color.into()
                    && region_bounds.contains(&bounds.center())
                    && bounds.size.width == px(4.))
                .then_some(bounds)
            })
            .next()
            .expect("default interactive scrollbar thumb should paint inside overflowing region");
        let start = thumb_bounds.center();
        let end = point(start.x, start.y + px(80.));

        window.dispatch_event(
            MouseDownEvent {
                position: start,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        assert!(
            painted_quads(window)
                .iter()
                .any(|q| q.background == active_thumb_color.into()),
            "dragging built-in scrollbar thumb should enter active state"
        );
        window.dispatch_event(
            MouseMoveEvent {
                position: end,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                position: end,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        end
    };

    // 1. Menu: wheel reveals built-in scrollbar and dragging scrolls without dismissing menu.
    cx.update_window(win, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
        let menu_bounds = window.find("menu").bounds();
        wheel_and_drag_scrollbar(window, cx, menu_bounds);
        assert!(
            host.read(cx).menu_open,
            "dragging built-in Menu scrollbar must not dismiss the menu"
        );
        assert!(
            host.read(cx).menu_scroll.offset().y < px(-100.),
            "dragging built-in Menu scrollbar must scroll menu content"
        );
    })
    .unwrap();

    // 2. Dialog: wheel reveals built-in scrollbar and dragging scrolls dialog content.
    cx.update_window(win, |_, window, cx| {
        host.update(cx, |host, cx| {
            host.menu_open = false;
            host.dialog_state
                .update(cx, |state, cx| state.open(window, cx));
            cx.notify();
        });
        window.render_frame(cx);
        let content_bounds = window.find("dialog-content").bounds();
        wheel_and_drag_scrollbar(window, cx, content_bounds);
        let dialog_scroll = host
            .read(cx)
            .dialog_state
            .read(cx)
            .scroll_handle()
            .offset()
            .y;
        assert!(
            dialog_scroll < px(-100.),
            "dragging built-in Dialog scrollbar must scroll dialog content, got {dialog_scroll:?}"
        );
        let dialog_state = host.read(cx).dialog_state.clone();
        dialog_state.update(cx, |state, cx| state.close(window, cx));
    })
    .unwrap();

    // 3. SideSheet: wheel reveals built-in scrollbar and dragging scrolls sheet content.
    cx.update_window(win, |_, window, cx| {
        let sheet_state = host.read(cx).sheet_state.clone();
        sheet_state.update(cx, |state, cx| state.open(window, cx));
        window.render_frame(cx);
        let content_bounds = window.find("sheet-content").bounds();
        wheel_and_drag_scrollbar(window, cx, content_bounds);
        let sheet_scroll = host
            .read(cx)
            .sheet_state
            .read(cx)
            .scroll_handle()
            .offset()
            .y;
        assert!(
            sheet_scroll < px(-100.),
            "dragging built-in SideSheet scrollbar must scroll sheet content, got {sheet_scroll:?}"
        );
    })
    .unwrap();
}

#[test]
fn scrollbar_color_and_style_builders_compile_via_public_facade() {
    let handle = ScrollHandle::new();
    let _ = Scrollbar::both("both", &handle)
        .mode(ScrollbarMode::Hover)
        .placement(ScrollbarPlacement::TopLeft)
        .colors(ScrollbarColors {
            thumb: Some(Hsla::red()),
            ..Default::default()
        })
        .style(ScrollbarStyle {
            track_width: px(14.),
            ..Default::default()
        })
        .scroll_size(size(px(400.), px(600.)))
        .viewport_from_layout()
        .max_fps(60);
}
