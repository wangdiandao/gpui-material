use super::platform::configure_window_options;
use super::*;
use gpui::{TitlebarOptions, WindowDecorations, WindowOptions, point, px, size};

#[test]
fn chrome_options_preserve_the_callers_window_settings() {
    let min_size = size(px(360.), px(240.));
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("My window".into()),
            ..Default::default()
        }),
        window_min_size: Some(min_size),
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    };

    let options = title_bar_window_options(title_bar_window_options(options));
    let titlebar = options.titlebar.unwrap();
    assert!(titlebar.appears_transparent);
    assert_eq!(titlebar.title.as_deref(), Some("My window"));
    assert_eq!(options.window_min_size, Some(min_size));
    assert!(!options.is_resizable);
    assert!(!options.is_minimizable);
}

#[test]
fn chrome_options_create_a_titlebar_configuration_when_absent() {
    let options = title_bar_window_options(WindowOptions {
        titlebar: None,
        ..Default::default()
    });
    assert!(options.titlebar.unwrap().appears_transparent);
}

#[test]
fn macos_options_center_traffic_lights_from_height_and_respect_caller_override() {
    let options =
        configure_window_options(WindowOptions::default(), px(40.), ChromePlatform::MacOs);
    let titlebar = options.titlebar.unwrap();
    assert!(titlebar.appears_transparent);
    assert_eq!(
        titlebar.traffic_light_position,
        Some(point(px(12.), px(13.)))
    );
    assert_eq!(options.window_decorations, None);

    let custom_pos = point(px(16.), px(18.));
    let preserved = configure_window_options(
        WindowOptions {
            titlebar: Some(TitlebarOptions {
                traffic_light_position: Some(custom_pos),
                ..Default::default()
            }),
            ..Default::default()
        },
        px(60.),
        ChromePlatform::MacOs,
    );
    assert_eq!(
        preserved.titlebar.unwrap().traffic_light_position,
        Some(custom_pos)
    );
}

#[test]
fn linux_options_request_client_decorations_unless_explicitly_set() {
    let options =
        configure_window_options(WindowOptions::default(), px(48.), ChromePlatform::Linux);
    assert_eq!(options.window_decorations, Some(WindowDecorations::Client));
    assert!(options.titlebar.unwrap().appears_transparent);

    let preserved = configure_window_options(
        WindowOptions {
            window_decorations: Some(WindowDecorations::Server),
            ..Default::default()
        },
        px(48.),
        ChromePlatform::Linux,
    );
    assert_eq!(
        preserved.window_decorations,
        Some(WindowDecorations::Server)
    );
}

#[test]
fn windows_options_do_not_force_traffic_lights_or_linux_decorations() {
    let options =
        configure_window_options(WindowOptions::default(), px(48.), ChromePlatform::Windows);
    let titlebar = options.titlebar.unwrap();
    assert!(titlebar.appears_transparent);
    assert_eq!(titlebar.traffic_light_position, None);
    assert_eq!(options.window_decorations, None);
}

#[test]
fn invalid_height_falls_back_to_default_for_macos_traffic_lights() {
    let options = configure_window_options(
        WindowOptions::default(),
        px(f32::NAN),
        ChromePlatform::MacOs,
    );
    assert_eq!(
        options.titlebar.unwrap().traffic_light_position,
        Some(point(px(12.), px(17.)))
    );
}

#[test]
fn show_title_false_skips_window_title_fallback() {
    let mut called = false;
    assert_eq!(
        resolve_title_text(false, None, || {
            called = true;
            "Live Window Title".into()
        }),
        None
    );
    assert!(
        !called,
        "show_title(false) must not query window.window_title()"
    );
    assert_eq!(
        resolve_title_text(false, Some("Explicit Title".into()), || {
            panic!("should not read window title when show_title is false")
        }),
        None
    );
    assert_eq!(
        resolve_title_text(true, None, || "Live Window Title".into()),
        Some("Live Window Title".into())
    );
    assert_eq!(
        resolve_title_text(true, Some("Explicit Title".into()), || {
            panic!("explicit title should bypass window title read")
        }),
        Some("Explicit Title".into())
    );
    assert_eq!(
        resolve_title_text(true, Some("".into()), || "Live Window Title".into()),
        None
    );
    assert_eq!(
        resolve_title_text(true, Some("   \t ".into()), || "Live Window Title".into()),
        None
    );
    assert_eq!(resolve_title_text(true, None, || "   ".into()), None);
}

#[cfg(feature = "test-support")]
mod gpui_tests {
    use std::{cell::Cell, rc::Rc};

    use gpui::{
        AppContext as _, Bounds, Context, ElementId, InteractiveElement, IntoElement,
        ParentElement, Pixels, Render, Styled, TestAppContext, Window, WindowOptions, canvas, div,
        px, size,
    };
    use gpui_material_foundation::{
        MaterialRoot, set_window_material_theme, test::TestWindowExt as _,
    };
    use gpui_material_theme::{Appearance, Direction, MaterialTheme};

    use super::*;

    fn bounds_probe(
        slot: Rc<Cell<Option<Bounds<Pixels>>>>,
        width: Pixels,
        height: Pixels,
    ) -> impl IntoElement {
        canvas(
            move |bounds, _, _| {
                slot.set(Some(bounds));
            },
            |_, _, _, _| {},
        )
        .w(width)
        .h(height)
    }

    #[gpui::test]
    fn macos_rtl_keeps_traffic_light_inset_on_physical_left(cx: &mut TestAppContext) {
        struct RtlMacChrome {
            leading: Rc<Cell<Option<Bounds<Pixels>>>>,
            trailing: Rc<Cell<Option<Bounds<Pixels>>>>,
        }

        impl Render for RtlMacChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().flex().flex_col().size_full().child(
                    TitleBar::new("rtl-mac-bar")
                        .platform(ChromePlatform::MacOs)
                        .title("RTL App")
                        .traffic_light_padding(px(84.))
                        .leading(bounds_probe(self.leading.clone(), px(60.), px(28.)))
                        .trailing(bounds_probe(self.trailing.clone(), px(60.), px(28.))),
                )
            }
        }

        let leading = Rc::new(Cell::new(None));
        let trailing = Rc::new(Cell::new(None));
        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            MaterialRoot::open_window(WindowOptions::default(), cx, |window, cx| {
                let mut theme = MaterialTheme::baseline(Appearance::Light);
                theme.layout.direction = Direction::Rtl;
                set_window_material_theme(Some(theme), window, cx);
                cx.new(|_| RtlMacChrome {
                    leading: leading.clone(),
                    trailing: trailing.clone(),
                })
            })
            .unwrap()
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));

        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();

        let leading_bounds = leading.get().expect("leading slot should be laid out");
        let trailing_bounds = trailing.get().expect("trailing slot should be laid out");

        assert!(
            trailing_bounds.left() >= px(84.),
            "RTL trailing slot must not overlap physical-left traffic lights, got {trailing_bounds:?}"
        );
        assert!(
            leading_bounds.left() > trailing_bounds.right(),
            "In RTL, leading ({leading_bounds:?}) should sit on the physical right of trailing ({trailing_bounds:?})"
        );
    }

    #[gpui::test]
    fn linux_server_decorations_auto_hide_title_bar(cx: &mut TestAppContext) {
        struct LinuxServerChrome {
            leading: Rc<Cell<Option<Bounds<Pixels>>>>,
            below: Rc<Cell<Option<Bounds<Pixels>>>>,
        }

        impl Render for LinuxServerChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .child(
                        TitleBar::new("linux-server-bar")
                            .platform(ChromePlatform::Linux)
                            .title("Linux Server Window")
                            .leading(bounds_probe(self.leading.clone(), px(40.), px(28.))),
                    )
                    .child(bounds_probe(self.below.clone(), px(100.), px(40.)))
            }
        }

        let leading = Rc::new(Cell::new(None));
        let below = Rc::new(Cell::new(None));
        // Headless TestWindow defaults to Decorations::Server.
        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| LinuxServerChrome {
                    leading: leading.clone(),
                    below: below.clone(),
                })
            })
            .unwrap()
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));

        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();

        assert!(
            leading.get().is_none(),
            "Linux Decorations::Server should auto-hide TitleBar slots"
        );
        let below_bounds = below.get().expect("content below title bar should lay out");
        assert_eq!(
            below_bounds.top(),
            px(0.),
            "auto-hidden TitleBar should occupy zero height"
        );
    }

    #[gpui::test]
    fn caption_buttons_track_keyboard_focus(cx: &mut TestAppContext) {
        struct CaptionFocusChrome;

        impl Render for CaptionFocusChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .child(CaptionButtons::new("focus-captions").platform(ChromePlatform::Windows))
            }
        }

        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| CaptionFocusChrome)
            })
            .unwrap()
        });
        cx.simulate_window_resize(handle.into(), size(px(600.), px(300.)));

        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            window.refresh();
            window.draw(cx).clear(cx);
            assert!(window.focused(cx).is_none());
        })
        .unwrap();

        let mut handles = Vec::new();
        for step in 0..3 {
            let focused = cx
                .update_window(handle.into(), |_, window, cx| {
                    window.focus_next(cx);
                    window.refresh();
                    window.draw(cx).clear(cx);
                    window.focused(cx)
                })
                .unwrap();
            let focused = focused.unwrap_or_else(|| {
                panic!("expected caption button #{step} to receive keyboard focus")
            });
            assert!(
                !handles.contains(&focused),
                "expected distinct FocusHandle for caption button #{step}"
            );
            handles.push(focused);
        }
        assert_eq!(handles.len(), 3);
    }

    #[gpui::test]
    fn center_slot_flanked_by_symmetric_drag_regions_in_ltr_and_rtl(cx: &mut TestAppContext) {
        struct CenteredChrome {
            show_title: bool,
            with_side_slots: bool,
        }

        impl Render for CenteredChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let mut bar = TitleBar::new("centered-bar")
                    .platform(ChromePlatform::Windows)
                    .show_caption_buttons(self.with_side_slots)
                    .show_title(self.show_title)
                    .title("Very Long Application Workspace Title That Should Truncate")
                    .center(
                        div()
                            .id("center-pill")
                            .w(px(200.))
                            .h(px(28.))
                            .test_support(),
                    );
                if self.with_side_slots {
                    bar = bar
                        .leading(
                            div()
                                .id("leading-slot")
                                .w(px(48.))
                                .h(px(28.))
                                .test_support(),
                        )
                        .trailing(
                            div()
                                .id("trailing-slot")
                                .w(px(48.))
                                .h(px(28.))
                                .test_support(),
                        );
                }
                div().flex().flex_col().size_full().child(bar)
            }
        }

        let (handle, view) = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            let mut entity = None;
            let handle = MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let created = cx.new(|_| CenteredChrome {
                    show_title: false,
                    with_side_slots: false,
                });
                entity = Some(created.clone());
                created
            })
            .unwrap();
            (handle, entity.unwrap())
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));

        let drag_start_id = ElementId::from((ElementId::from("centered-bar"), "drag-region"));
        let drag_end_id = ElementId::from((ElementId::from("centered-bar"), "drag-region-end"));
        let title_id = ElementId::from((ElementId::from("centered-bar"), "title"));

        for (show_title, with_side_slots) in [(false, false), (true, true)] {
            view.update(cx, |this, cx| {
                this.show_title = show_title;
                this.with_side_slots = with_side_slots;
                cx.notify();
            });

            for direction in [Direction::Ltr, Direction::Rtl] {
                cx.update_window(handle.into(), |_, window, cx| {
                    let mut theme = MaterialTheme::baseline(Appearance::Light);
                    theme.layout.direction = direction;
                    set_window_material_theme(Some(theme), window, cx);
                    window.render_frame(cx);

                    let bar = window.find("centered-bar");
                    let drag_start = window.find(drag_start_id.clone());
                    let drag_end = window.find(drag_end_id.clone());
                    let center = window.find("center-pill");

                    assert!(
                        drag_start.bounds().size.width > px(16.),
                        "start drag region should have non-zero width in {direction:?}, got {:?}",
                        drag_start.bounds()
                    );
                    assert!(
                        drag_end.bounds().size.width > px(16.),
                        "end drag region should have non-zero width in {direction:?}, got {:?}",
                        drag_end.bounds()
                    );
                    assert!(
                        (center.bounds().center().x - bar.bounds().center().x).abs() <= px(0.5),
                        "center slot should stay centered on TitleBar midpoint in {direction:?} (show_title={show_title}, with_side_slots={with_side_slots}): center_x={:?}, bar_center_x={:?}",
                        center.bounds().center().x,
                        bar.bounds().center().x
                    );
                    if !with_side_slots {
                        assert!(
                            (drag_start.bounds().size.width - drag_end.bounds().size.width).abs()
                                <= px(1.),
                            "drag regions should have symmetric widths without asymmetric side slots in {direction:?}: start={:?}, end={:?}",
                            drag_start.bounds().size.width,
                            drag_end.bounds().size.width
                        );
                    }
                    assert_eq!(window.try_find(title_id.clone()).is_some(), show_title);

                    if direction == Direction::Ltr {
                        assert!(
                            drag_start.bounds().right() <= center.bounds().left() + px(0.5),
                            "LTR: start drag ({:?}) should precede center ({:?})",
                            drag_start.bounds(),
                            center.bounds()
                        );
                        assert!(
                            center.bounds().right() <= drag_end.bounds().left() + px(0.5),
                            "LTR: center ({:?}) should precede end drag ({:?})",
                            center.bounds(),
                            drag_end.bounds()
                        );
                    } else {
                        assert!(
                            drag_end.bounds().right() <= center.bounds().left() + px(0.5),
                            "RTL: end drag ({:?}) should sit on physical left of center ({:?})",
                            drag_end.bounds(),
                            center.bounds()
                        );
                        assert!(
                            center.bounds().right() <= drag_start.bounds().left() + px(0.5),
                            "RTL: center ({:?}) should sit on physical left of start drag ({:?})",
                            center.bounds(),
                            drag_start.bounds()
                        );
                    }
                })
                .unwrap();
            }
        }
    }

    #[gpui::test]
    fn show_title_false_omits_window_title_while_keeping_drag_region_active(
        cx: &mut TestAppContext,
    ) {
        struct ToggleTitleChrome {
            show_title: bool,
            explicit_title: Option<&'static str>,
        }

        impl Render for ToggleTitleChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let mut bar = TitleBar::new("title-toggle-bar")
                    .platform(ChromePlatform::Windows)
                    .show_title(self.show_title);
                if let Some(title) = self.explicit_title {
                    bar = bar.title(title);
                }
                div().flex().flex_col().size_full().child(bar)
            }
        }

        let (handle, view) = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            let mut entity = None;
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Live Window Title".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let handle = MaterialRoot::open_window(options, cx, |window, cx| {
                window.set_window_title("Live Window Title");
                let created = cx.new(|_| ToggleTitleChrome {
                    show_title: true,
                    explicit_title: Some("App Window Title"),
                });
                entity = Some(created.clone());
                created
            })
            .unwrap();
            (handle, entity.unwrap())
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));

        let drag_id = ElementId::from((ElementId::from("title-toggle-bar"), "drag-region"));
        let drag_end_id = ElementId::from((ElementId::from("title-toggle-bar"), "drag-region-end"));
        let title_id = ElementId::from((ElementId::from("title-toggle-bar"), "title"));

        // Default show_title(true) renders the title without creating a second drag region.
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let title = window.find(title_id.clone());
            assert!(title.visible());
            assert!(
                title.bounds().size.width > px(0.) && title.bounds().size.height > px(0.),
                "expected title text to lay out with non-zero bounds when show_title is true, got {:?}",
                title.bounds()
            );
            assert!(window.try_find(drag_end_id.clone()).is_none());
            let drag = window.find(drag_id.clone());
            assert!(drag.visible());
            assert!(drag.bounds().size.width > px(100.));
            assert!(
                title.bounds().left() >= drag.bounds().left()
                    && title.bounds().right() <= drag.bounds().right(),
                "expected title ({:?}) to sit inside drag region ({:?})",
                title.bounds(),
                drag.bounds()
            );
        })
        .unwrap();

        // show_title(false) suppresses live window title fallback while keeping the drag region active.
        view.update(cx, |this, cx| {
            this.show_title = false;
            this.explicit_title = None;
            cx.notify();
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(
                window.try_find(title_id.clone()).is_none(),
                "show_title(false) must omit title element without falling back to window title"
            );
            let drag = window.find(drag_id.clone());
            assert!(drag.visible());
            assert!(drag.bounds().size.width > px(100.));
        })
        .unwrap();

        // show_title(false) also suppresses an explicit .title(...) override.
        view.update(cx, |this, cx| {
            this.show_title = false;
            this.explicit_title = Some("Explicit Title");
            cx.notify();
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(
                window.try_find(title_id.clone()).is_none(),
                "show_title(false) must suppress explicit .title(...)"
            );
            let drag = window.find(drag_id.clone());
            assert!(drag.visible());
            assert!(drag.bounds().size.width > px(100.));
        })
        .unwrap();
    }

    #[gpui::test]
    fn title_bar_exposes_non_blank_title_as_label_and_omits_whitespace_title(
        cx: &mut TestAppContext,
    ) {
        struct TitleA11yChrome {
            title: &'static str,
        }

        impl Render for TitleA11yChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().flex().flex_col().size_full().child(
                    TitleBar::new("a11y-title-bar")
                        .platform(ChromePlatform::Windows)
                        .title(self.title),
                )
            }
        }

        let (handle, view) = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            let mut entity = None;
            let handle = MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let created = cx.new(|_| TitleA11yChrome {
                    title: "Workspace Overview",
                });
                entity = Some(created.clone());
                created
            })
            .unwrap();
            (handle, entity.unwrap())
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));

        let title_id = ElementId::from((ElementId::from("a11y-title-bar"), "title"));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            let title = window.find(title_id.clone());
            assert_eq!(title.role(), Some(gpui::Role::Label));
            assert_eq!(title.value(), Some("Workspace Overview"));
            assert_eq!(title.label(), Some("Workspace Overview"));
        })
        .unwrap();

        view.update(cx, |this, cx| {
            this.title = "   ";
            cx.notify();
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(
                window.try_find(title_id.clone()).is_none(),
                "whitespace-only title must not emit a title node"
            );
        })
        .unwrap();
    }

    #[gpui::test]
    fn center_slot_stays_centered_with_asymmetric_wings_in_ltr_and_rtl(cx: &mut TestAppContext) {
        struct AsymmetricCenteredChrome {
            platform: ChromePlatform,
            show_title: bool,
        }

        impl Render for AsymmetricCenteredChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().flex().flex_col().size_full().child(
                    TitleBar::new("asym-bar")
                        .platform(self.platform)
                        .show_title(self.show_title)
                        .title("Workspace Title")
                        .traffic_light_padding(px(84.))
                        .leading(
                            div()
                                .id("asym-leading")
                                .w(px(32.))
                                .h(px(28.))
                                .test_support(),
                        )
                        .center(
                            div()
                                .id("asym-center")
                                .w(px(180.))
                                .h(px(28.))
                                .test_support(),
                        )
                        .trailing(
                            div()
                                .id("asym-trailing")
                                .w(px(96.))
                                .h(px(28.))
                                .test_support(),
                        ),
                )
            }
        }

        let (handle, view) = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
            let mut entity = None;
            let handle = MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                let created = cx.new(|_| AsymmetricCenteredChrome {
                    platform: ChromePlatform::Windows,
                    show_title: false,
                });
                entity = Some(created.clone());
                created
            })
            .unwrap();
            (handle, entity.unwrap())
        });
        cx.simulate_window_resize(handle.into(), size(px(900.), px(400.)));

        let drag_start_id = ElementId::from((ElementId::from("asym-bar"), "drag-region"));
        let drag_end_id = ElementId::from((ElementId::from("asym-bar"), "drag-region-end"));

        // Strongly asymmetric Windows chrome (32 px leading vs 96 px trailing + 138 px captions)
        // and macOS chrome (84 px physical-left traffic lights + 32 px leading vs 96 px trailing)
        // must keep the center slot within <= 0.5 px of the TitleBar midpoint in both LTR and RTL.
        for (platform, show_title) in [
            (ChromePlatform::Windows, false),
            (ChromePlatform::Windows, true),
            (ChromePlatform::MacOs, false),
        ] {
            view.update(cx, |this, cx| {
                this.platform = platform;
                this.show_title = show_title;
                cx.notify();
            });

            for direction in [Direction::Ltr, Direction::Rtl] {
                cx.update_window(handle.into(), |_, window, cx| {
                    let mut theme = MaterialTheme::baseline(Appearance::Light);
                    theme.layout.direction = direction;
                    set_window_material_theme(Some(theme), window, cx);
                    window.render_frame(cx);

                    let bar = window.find("asym-bar");
                    let leading = window.find("asym-leading");
                    let center = window.find("asym-center");
                    let trailing = window.find("asym-trailing");
                    let drag_start = window.find(drag_start_id.clone());
                    let drag_end = window.find(drag_end_id.clone());

                    let delta = (center.bounds().center().x - bar.bounds().center().x).abs();
                    assert!(
                        delta <= px(0.5),
                        "expected true symmetric centering for {platform:?} {direction:?} (show_title={show_title}): delta={delta:?}, center={:?}, bar={:?}",
                        center.bounds(),
                        bar.bounds()
                    );
                    assert!(
                        drag_start.bounds().size.width > px(0.)
                            && drag_end.bounds().size.width > px(0.),
                        "both wings must retain positive drag regions for {platform:?} {direction:?}"
                    );
                    if direction == Direction::Ltr {
                        assert!(leading.bounds().right() <= center.bounds().left() + px(0.5));
                        assert!(center.bounds().right() <= trailing.bounds().left() + px(0.5));
                        if platform == ChromePlatform::MacOs {
                            assert!(leading.bounds().left() >= px(84.));
                        }
                    } else {
                        assert!(trailing.bounds().right() <= center.bounds().left() + px(0.5));
                        assert!(center.bounds().right() <= leading.bounds().left() + px(0.5));
                        if platform == ChromePlatform::MacOs {
                            assert!(trailing.bounds().left() >= px(84.));
                        }
                    }
                })
                .unwrap();
            }
        }

        // Narrow width where trailing + captions (234 px) exceeds half of (520 - 180) = 170 px
        // must degrade gracefully without overlapping leading, center, trailing, or captions.
        view.update(cx, |this, cx| {
            this.platform = ChromePlatform::Windows;
            this.show_title = true;
            cx.notify();
        });
        cx.simulate_window_resize(handle.into(), size(px(520.), px(400.)));
        cx.update_window(handle.into(), |_, window, cx| {
            let mut theme = MaterialTheme::baseline(Appearance::Light);
            theme.layout.direction = Direction::Ltr;
            set_window_material_theme(Some(theme), window, cx);
            window.render_frame(cx);

            let leading = window.find("asym-leading");
            let center = window.find("asym-center");
            let trailing = window.find("asym-trailing");
            let minimize = window.find("minimize");

            assert!(
                leading.bounds().right() <= center.bounds().left() + px(0.5),
                "narrow width must not overlap leading ({:?}) and center ({:?})",
                leading.bounds(),
                center.bounds()
            );
            assert!(
                center.bounds().right() <= trailing.bounds().left() + px(0.5),
                "narrow width must not overlap center ({:?}) and trailing ({:?})",
                center.bounds(),
                trailing.bounds()
            );
            assert!(
                trailing.bounds().right() <= minimize.bounds().left() + px(0.5),
                "narrow width must not overlap trailing ({:?}) and captions ({:?})",
                trailing.bounds(),
                minimize.bounds()
            );
        })
        .unwrap();

        // Ultra-narrow width below combined content width must not panic.
        cx.simulate_window_resize(handle.into(), size(px(280.), px(400.)));
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("asym-center").visible());
        })
        .unwrap();
    }
}
