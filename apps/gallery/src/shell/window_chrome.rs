use crate::Gallery;
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Role,
    StatefulInteractiveElement, Styled, Window, div,
};
use gpui_material::{
    ControlSize, Text, ToggleButton,
    foundation::{color, window_material_theme},
    theme::{ColorRole, TypeRole},
    window_chrome::{TitleBar, TitleBarColors},
};

pub(crate) struct ChromePreview {
    gallery: Entity<Gallery>,
    block_close: bool,
    blocked_requests: usize,
}

impl ChromePreview {
    pub(crate) fn new(gallery: Entity<Gallery>, window: &Window, cx: &mut Context<Self>) -> Self {
        let preview = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            preview
                .update(cx, |this, cx| {
                    if !this.block_close {
                        return true;
                    }
                    this.blocked_requests += 1;
                    cx.notify();
                    false
                })
                .unwrap_or(true)
        });
        Self {
            gallery,
            block_close: false,
            blocked_requests: 0,
        }
    }
}

impl Render for ChromePreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = window_material_theme(window, cx);
        let surface = color(theme.colors.color(ColorRole::SurfaceContainer));
        let preview = cx.weak_entity();
        let block_close =
            ToggleButton::outlined("block-window-close", "Block close", self.block_close)
                .size(ControlSize::ExtraSmall)
                .on_change(move |value, _, cx| {
                    preview
                        .update(cx, |this, cx| {
                            this.block_close = value;
                            cx.notify();
                        })
                        .ok();
                });
        let status = format!("Blocked close requests: {}", self.blocked_requests);

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(surface)
            .child(
                TitleBar::new("window-title-bar")
                    .colors(TitleBarColors {
                        background: Some(surface),
                        ..Default::default()
                    })
                    .content(block_close),
            )
            .child(
                div()
                    .id("blocked-close-status")
                    .role(Role::Status)
                    .aria_label(status.clone())
                    .bg(surface)
                    .px_4()
                    .pb_1()
                    .child(
                        Text::new(status)
                            .role(TypeRole::LabelMedium)
                            .color(ColorRole::OnSurfaceVariant),
                    ),
            )
            .child(div().flex_1().min_h_0().child(self.gallery.clone()))
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use gpui_material::test::TestAppContextExt as _;
    use std::cell::Cell;
    use std::rc::Rc;

    use crate::init_gallery;
    use gpui::{
        AppContext, Context, ElementId, InputEvent as _, InteractiveElement, IntoElement,
        ParentElement, Render, Role, Styled, TestAppContext, Window, WindowOptions, div, px, size,
    };
    use gpui_base::{Root, test_support::find};
    use gpui_material::{
        Button, MaterialTheme,
        foundation::set_window_material_theme,
        theme::{Appearance, Direction, TypeRole},
        window_chrome::{ChromePlatform, TitleBar, title_bar_window_options_with_height},
    };

    struct TitleBarHarness {
        platform: ChromePlatform,
        height: gpui::Pixels,
        traffic_light_padding: gpui::Pixels,
        show_caption_buttons: Option<bool>,
        closed_count: Rc<Cell<usize>>,
        leading_count: Rc<Cell<usize>>,
        trailing_count: Rc<Cell<usize>>,
    }

    impl Render for TitleBarHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let closed = self.closed_count.clone();
            let leading = self.leading_count.clone();
            let trailing = self.trailing_count.clone();
            let mut bar = TitleBar::new("custom-title-bar")
                .title("Cross-Platform App")
                .height(self.height)
                .title_role(TypeRole::TitleMedium)
                .title_font_family("Roboto")
                .title_font_size(px(15.))
                .traffic_light_padding(self.traffic_light_padding)
                .platform(self.platform)
                .leading(
                    Button::new("chrome-leading", "Menu").on_activate(move |_, _| {
                        leading.set(leading.get() + 1);
                    }),
                )
                .content(div().id("chrome-content").child("Center content"))
                .trailing(
                    Button::new("chrome-trailing", "Action").on_activate(move |_, _| {
                        trailing.set(trailing.get() + 1);
                    }),
                )
                .on_close(move |_, _| {
                    closed.set(closed.get() + 1);
                });
            if let Some(show) = self.show_caption_buttons {
                bar = bar.show_caption_buttons(show);
            }
            div().flex().flex_col().size_full().child(bar)
        }
    }

    fn click_id(cx: &mut TestAppContext, handle: gpui::WindowHandle<Root>, id: ElementId) {
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let target = find(window, &[], &id).unwrap();
            assert!(target.visible());
            let position = target.bounds().center();
            for input in [
                gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    click_count: 1,
                    first_mouse: false,
                    modifiers: Default::default(),
                }
                .to_platform_input(),
                gpui::MouseUpEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    click_count: 1,
                    modifiers: Default::default(),
                }
                .to_platform_input(),
            ] {
                window.dispatch_event(input, cx);
            }
        })
        .unwrap();
        cx.run_until_parked();
    }

    #[gpui::test]
    fn windows_chrome_renders_custom_height_slots_and_accessible_caption_buttons(
        cx: &mut TestAppContext,
    ) {
        let closed = Rc::new(Cell::new(0));
        let leading = Rc::new(Cell::new(0));
        let trailing = Rc::new(Cell::new(0));
        let closed_init = closed.clone();
        let leading_init = leading.clone();
        let trailing_init = trailing.clone();
        cx.update(|cx| {
            init_gallery(cx);
            cx.set_reduce_motion(true);
        });
        let options = title_bar_window_options_with_height(WindowOptions::default(), px(56.));
        let (handle, _) = cx.open_material_window(options, move |_, cx| {
            cx.new(|_| TitleBarHarness {
                platform: ChromePlatform::Windows,
                height: px(56.),
                traffic_light_padding: px(84.),
                show_caption_buttons: None,
                closed_count: closed_init,
                leading_count: leading_init,
                trailing_count: trailing_init,
            })
        });
        cx.simulate_window_resize(handle.into(), size(px(900.), px(600.)));

        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);

            let min = find(window, &[], &"minimize".into()).unwrap();
            let max = find(window, &[], &"maximize-restore".into()).unwrap();
            let close = find(window, &[], &"close".into()).unwrap();
            let leading_btn = find(window, &[], &"chrome-leading".into()).unwrap();
            let trailing_btn = find(window, &[], &"chrome-trailing".into()).unwrap();

            assert_eq!(min.role(), Some(Role::Button));
            assert_eq!(min.label(), Some("Minimize"));
            assert_eq!(max.role(), Some(Role::Button));
            assert_eq!(max.label(), Some("Maximize"));
            assert_eq!(close.role(), Some(Role::Button));
            assert_eq!(close.label(), Some("Close"));

            assert_eq!(close.bounds().size.height, px(56.));
            assert!(leading_btn.bounds().left() < trailing_btn.bounds().left());
            assert!(trailing_btn.bounds().right() <= min.bounds().left());
            assert!(min.bounds().right() <= max.bounds().left());
            assert!(max.bounds().right() <= close.bounds().left());
        })
        .unwrap();

        click_id(cx, handle, "chrome-leading".into());
        click_id(cx, handle, "chrome-trailing".into());
        click_id(cx, handle, "close".into());
        assert_eq!(leading.get(), 1);
        assert_eq!(trailing.get(), 1);
        assert_eq!(closed.get(), 1);
    }

    #[gpui::test]
    fn macos_chrome_reserves_traffic_light_padding_and_hides_caption_buttons(
        cx: &mut TestAppContext,
    ) {
        let closed = Rc::new(Cell::new(0));
        let leading = Rc::new(Cell::new(0));
        let trailing = Rc::new(Cell::new(0));
        let closed_init = closed.clone();
        let leading_init = leading.clone();
        let trailing_init = trailing.clone();
        cx.update(|cx| {
            init_gallery(cx);
            cx.set_reduce_motion(true);
        });
        let (handle, _) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
            cx.new(|_| TitleBarHarness {
                platform: ChromePlatform::MacOs,
                height: px(40.),
                traffic_light_padding: px(84.),
                show_caption_buttons: None,
                closed_count: closed_init,
                leading_count: leading_init,
                trailing_count: trailing_init,
            })
        });
        cx.simulate_window_resize(handle.into(), size(px(900.), px(600.)));

        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);

            let leading_btn = find(window, &[], &"chrome-leading".into()).unwrap();
            assert!(
                leading_btn.bounds().left() >= px(84.),
                "leading slot should sit after macOS traffic-light padding, got {:?}",
                leading_btn.bounds().left()
            );
            assert!(find(window, &[], &"minimize".into()).is_none());
            assert!(find(window, &[], &"maximize-restore".into()).is_none());
            assert!(find(window, &[], &"close".into()).is_none());
        })
        .unwrap();
    }

    #[gpui::test]
    fn linux_chrome_respects_server_vs_client_decorations_and_rtl_layout(cx: &mut TestAppContext) {
        let closed = Rc::new(Cell::new(0));
        let leading = Rc::new(Cell::new(0));
        let trailing = Rc::new(Cell::new(0));

        // Under headless TestWindow, default window_decorations is Server -> caption buttons hidden.
        cx.update(|cx| {
            init_gallery(cx);
            cx.set_reduce_motion(true);
        });
        let closed_s = closed.clone();
        let leading_s = leading.clone();
        let trailing_s = trailing.clone();
        let (server_handle, _) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
            cx.new(|_| TitleBarHarness {
                platform: ChromePlatform::Linux,
                height: px(44.),
                traffic_light_padding: px(78.),
                show_caption_buttons: None,
                closed_count: closed_s,
                leading_count: leading_s,
                trailing_count: trailing_s,
            })
        });
        cx.simulate_window_resize(server_handle.into(), size(px(800.), px(500.)));
        cx.update_window(server_handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            assert!(find(window, &[], &"close".into()).is_none());
        })
        .unwrap();

        // Explicit CSD caption buttons in RTL reverse caption order and handle pointer clicks.
        let closed_c = closed.clone();
        let leading_c = leading.clone();
        let trailing_c = trailing.clone();
        let (csd_handle, _) =
            cx.open_material_window(WindowOptions::default(), move |window, cx| {
                let mut theme = MaterialTheme::baseline(Appearance::Light);
                theme.layout.direction = Direction::Rtl;
                set_window_material_theme(Some(theme), window, cx);
                cx.new(|_| TitleBarHarness {
                    platform: ChromePlatform::Linux,
                    height: px(44.),
                    traffic_light_padding: px(78.),
                    show_caption_buttons: Some(true),
                    closed_count: closed_c,
                    leading_count: leading_c,
                    trailing_count: trailing_c,
                })
            });
        cx.simulate_window_resize(csd_handle.into(), size(px(800.), px(500.)));
        cx.update_window(csd_handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let min = find(window, &[], &"minimize".into()).unwrap();
            let max = find(window, &[], &"maximize-restore".into()).unwrap();
            let close = find(window, &[], &"close".into()).unwrap();
            assert_eq!(close.bounds().size.height, px(44.));
            // In RTL, Close sits on the physical left edge.
            assert!(close.bounds().right() <= max.bounds().left());
            assert!(max.bounds().right() <= min.bounds().left());
        })
        .unwrap();

        click_id(cx, csd_handle, "close".into());
        assert_eq!(closed.get(), 1);
    }

    #[gpui::test]
    fn title_bar_and_caption_buttons_accept_localized_labels(cx: &mut TestAppContext) {
        use gpui_base::test_support::find_all;
        use gpui_material::window_chrome::{CaptionButtonLabels, CaptionButtons};

        struct LocalizedChrome;
        impl Render for LocalizedChrome {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let labels = CaptionButtonLabels {
                    minimize: "最小化".into(),
                    maximize: "最大化".into(),
                    restore: "还原".into(),
                    close: "关闭".into(),
                };
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .child(
                        TitleBar::new("localized-title-bar")
                            .platform(ChromePlatform::Windows)
                            .caption_labels(labels.clone()),
                    )
                    .child(
                        CaptionButtons::new("standalone-caption")
                            .platform(ChromePlatform::Windows)
                            .labels(labels),
                    )
            }
        }

        cx.update(|cx| {
            init_gallery(cx);
            cx.set_reduce_motion(true);
        });
        let (handle, _) = cx.open_material_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| LocalizedChrome)
        });
        cx.simulate_window_resize(handle.into(), size(px(800.), px(400.)));
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);

            let mins = find_all(window, &[], &"minimize".into());
            let maxes = find_all(window, &[], &"maximize-restore".into());
            let closes = find_all(window, &[], &"close".into());
            assert_eq!(mins.len(), 2);
            assert_eq!(maxes.len(), 2);
            assert_eq!(closes.len(), 2);
            assert!(mins.iter().all(|node| node.label() == Some("最小化")));
            assert!(maxes.iter().all(|node| node.label() == Some("最大化")));
            assert!(closes.iter().all(|node| node.label() == Some("关闭")));
        })
        .unwrap();
    }
}
