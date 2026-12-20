use gpui::{AnyWindowHandle, AppContext, ElementId, Role, TestAppContext, WindowOptions, px, size};
use gpui_base::{Root, Theme, ThemeAppearance, test_support::find};
use gpui_material::foundation::{
    MaterialRoot, color, material_theme, set_material_theme, shape_text, window_material_theme,
};
use gpui_material::test::TestAppContextExt as _;
use gpui_material::test::TestWindowExt as _;
use gpui_material::theme::{Appearance, ColorRole, MaterialTheme, TypeRole, TypographyEmphasis};

use crate::{Gallery, Story, init_gallery, open_gallery};

fn click(cx: &mut TestAppContext, handle: AnyWindowHandle, id: ElementId) {
    cx.update_window(handle, |_, window, cx| {
        window.click(id, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui::test]
fn standalone_story_opens_a_dialog_in_its_host_window(cx: &mut TestAppContext) {
    let story = Story::find("dialog").unwrap();
    let (foreground, open) = cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
        let task = cx.open_window(WindowOptions::default(), move |window, cx| {
            let view = story.new_view(window, cx).unwrap();
            cx.new(|cx| Root::new(view, window, cx))
        });
        (cx.foreground_executor().clone(), task)
    });
    let handle: AnyWindowHandle = foreground.block_test(open).unwrap().into();
    click(cx, handle, "rename".into());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(
            find(window, &[], &"project-dialog".into())
                .unwrap()
                .visible()
        );
    })
    .unwrap();
}

fn open_gallery_sync(
    cx: &mut TestAppContext,
    local_dark: bool,
    story: Story,
    window_chrome: bool,
) -> AnyWindowHandle {
    let (foreground, open) = cx.update(|cx| {
        let task = open_gallery(cx, local_dark, story, window_chrome);
        (cx.foreground_executor().clone(), task)
    });
    foreground.block_test(open).unwrap()
}

#[gpui::test]
fn repository_button_opens_github_and_sits_before_motion_toggle(cx: &mut TestAppContext) {
    cx.update(init_gallery);
    let handle = open_gallery_sync(cx, false, Story::Introduction, false);
    let repository = ElementId::from("open-repository");
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let button = find(window, &[], &repository).unwrap();
        let motion = find(window, &[], &"toggle-motion".into()).unwrap();
        assert_eq!(button.role(), Some(Role::Button));
        assert_eq!(button.label(), Some("Open GitHub repository"));
        assert!(button.bounds().right() <= motion.bounds().left());
    })
    .unwrap();
    click(cx, handle, repository);
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://github.com/wangdiandao/gpui-material")
    );
}

#[gpui::test]
fn catalog_filters_and_opens_a_story_on_a_compact_window(cx: &mut TestAppContext) {
    cx.update(init_gallery);
    let handle = open_gallery_sync(cx, false, Story::default(), false);
    cx.simulate_window_resize(handle, size(px(340.), px(560.)));
    let select_all = if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    };

    let catalog_button = ElementId::from("browse-components");
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let button = find(window, &[], &catalog_button).unwrap();
        assert_eq!(button.role(), Some(Role::Button));
        assert_eq!(button.label(), Some("Show components"));
    })
    .unwrap();
    click(cx, handle, catalog_button.clone());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let button = find(window, &[], &catalog_button).unwrap();
        assert_eq!(button.label(), Some("Hide components"));
    })
    .unwrap();
    cx.simulate_input(handle, "slider");
    cx.run_until_parked();
    let story = ElementId::from((ElementId::from("gallery-story"), "slider"));
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let excluded = ElementId::from((ElementId::from("gallery-story"), "checkbox"));
        assert!(find(window, &[], &(excluded, "activate").into()).is_none());
    })
    .unwrap();
    click(cx, handle, (story, "activate").into());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let level = ElementId::from((ElementId::from("pg-slider"), "end"));
        let slider = find(window, &[], &level).unwrap();
        assert_eq!(slider.role(), Some(Role::Slider));
        assert!(slider.visible());
    })
    .unwrap();

    click(cx, handle, catalog_button.clone());
    cx.simulate_keystrokes(handle, select_all);
    cx.simulate_input(handle, "no matching page");
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"no-components".into()).is_some());
    })
    .unwrap();

    cx.simulate_keystrokes(handle, select_all);
    cx.simulate_input(handle, "button");
    cx.run_until_parked();
    cx.simulate_keystrokes(handle, "enter");
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"pg-button".into()).is_some());
        assert!(find(window, &[], &"gallery-search".into()).is_none());
    })
    .unwrap();
    click(cx, handle, (ElementId::from("page-tab"), "specs").into());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &("action-variant", 0_usize).into()).is_some());
    })
    .unwrap();

    let catalog_id = ElementId::from("gallery-catalog-pane");
    let detail_id = ElementId::from((ElementId::from("gallery-story-pane"), "button"));
    for (width, inset) in [
        (599., 16.),
        (600., 24.),
        (839., 24.),
        (840., 24.),
        (839., 24.),
    ] {
        cx.simulate_window_resize(handle, size(px(width), px(560.)));
        cx.update_window(handle, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let detail = find(window, &[], &detail_id).unwrap().bounds();
            let catalog = find(window, &[], &catalog_id);
            assert_eq!(
                detail.right(),
                px(width - if width >= 840. { inset } else { 0. })
            );
            if width >= 840. {
                let catalog = catalog.unwrap().bounds();
                assert_eq!(catalog.left(), px(inset));
                assert_eq!(catalog.size.width, px(360.));
                assert_eq!(detail.left() - catalog.right(), px(24.));
                assert_eq!(detail.top(), catalog.top());
                assert_eq!(detail.bottom(), catalog.bottom());
            } else {
                assert!(catalog.is_none());
                let heading = find(window, &[], &"story-title".into()).unwrap();
                assert_eq!(heading.bounds().left(), px(inset));
            }
        })
        .unwrap();
    }

    cx.simulate_window_resize(handle, size(px(840.), px(560.)));
    cx.update(|cx| {
        let mut theme = material_theme(cx).clone();
        theme.layout.direction = gpui_material::theme::Direction::Rtl;
        set_material_theme(theme, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let detail = find(window, &[], &detail_id).unwrap().bounds();
        let catalog = find(window, &[], &catalog_id).unwrap().bounds();
        assert_eq!(detail.left(), px(24.));
        assert_eq!(catalog.left() - detail.right(), px(24.));
        assert_eq!(catalog.right(), px(816.));
        let catalog_toggle = find(window, &[], &catalog_button).unwrap();
        let theme_toggle = find(window, &[], &"toggle-theme".into()).unwrap();
        assert!(catalog_toggle.bounds().left() > px(420.));
        assert!(theme_toggle.bounds().right() < px(420.));
    })
    .unwrap();
}

#[gpui::test]
fn theme_control_stays_clear_of_adaptive_navigation(cx: &mut TestAppContext) {
    cx.update(init_gallery);
    let handle = open_gallery_sync(cx, false, Story::AdaptiveLayout, false);
    cx.simulate_window_resize(handle, size(px(340.), px(560.)));
    let feed = ElementId::from((ElementId::from("adaptive-destinations"), "adaptive-feed"));
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let theme = find(window, &[], &"toggle-theme".into()).unwrap();
        let destination = find(window, &[], &feed).unwrap();
        assert!(theme.visible() && destination.visible());
        assert!(theme.bounds().bottom() <= destination.bounds().top());
    })
    .unwrap();
    click(cx, handle, feed.clone());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert_eq!(find(window, &[], &feed).unwrap().selected(), Some(true));
    })
    .unwrap();
}

#[gpui::test]
fn projects_theme_and_paints_status_in_two_windows(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let first = open_gallery_sync(cx, false, Story::default(), false);
    let second = open_gallery_sync(cx, true, Story::default(), false);
    let label = |cx: &mut TestAppContext, handle: AnyWindowHandle, id: &str| {
        let id = gpui::ElementId::from(gpui::SharedString::from(id.to_owned()));
        cx.update_window(handle, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let status = find(window, &[], &id).expect("rendered status");
            assert_eq!(status.role(), Some(Role::Status));
            assert!(status.visible());
            let bounds = status.bounds();
            assert!(bounds.size.width > px(0.) && bounds.size.height > px(0.));
            assert!(bounds.right() <= window.viewport_size().width);
            assert!(bounds.bottom() <= window.viewport_size().height);
            status.label().unwrap().to_owned()
        })
        .unwrap()
    };
    let switch_theme = |cx: &mut TestAppContext, handle: AnyWindowHandle, name| {
        let id = ElementId::from("toggle-theme");
        cx.update_window(handle, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let button = find(window, &[], &id).unwrap();
            assert_eq!(button.role(), Some(Role::Button));
            assert_eq!(button.label(), Some(name));
        })
        .unwrap();
        click(cx, handle, id);
    };
    let expected_version = format!("v{}", env!("CARGO_PKG_VERSION"));
    assert_eq!(label(cx, first, "gallery-version"), expected_version);
    assert_eq!(label(cx, first, "window-theme"), "Window theme Light");
    assert_eq!(label(cx, second, "window-theme"), "Window theme Dark");
    assert_eq!(label(cx, second, "gallery-version"), expected_version);
    for (handle, appearance) in [(first, Appearance::Light), (second, Appearance::Dark)] {
        cx.update_window(handle, |_, window, cx| {
            let theme = window_material_theme(window, cx);
            assert_eq!(theme.colors.appearance(), appearance);
            assert_eq!(
                theme.colors.color(ColorRole::OnPrimary),
                MaterialTheme::baseline(appearance)
                    .colors
                    .color(ColorRole::OnPrimary)
            );
        })
        .unwrap();
    }
    switch_theme(cx, second, "Switch to light theme");
    assert_eq!(label(cx, first, "window-theme"), "Window theme Light");
    assert_eq!(label(cx, second, "window-theme"), "Window theme Light");
    switch_theme(cx, second, "Switch to dark theme");
    assert_eq!(label(cx, second, "window-theme"), "Window theme Dark");
    switch_theme(cx, first, "Switch to dark theme");
    assert_eq!(label(cx, first, "window-theme"), "Window theme Dark");
    assert_eq!(label(cx, second, "window-theme"), "Window theme Dark");
    cx.update(|cx| {
        let base = Theme::global(cx);
        assert_eq!(base.appearance, ThemeAppearance::Dark);
        assert_eq!(
            base.tokens.colors.primary,
            color(material_theme(cx).colors.color(ColorRole::Primary))
        );
    });
    switch_theme(cx, first, "Switch to light theme");
    assert_eq!(label(cx, first, "window-theme"), "Window theme Light");
    assert_eq!(label(cx, second, "window-theme"), "Window theme Dark");
}

#[gpui::test]
fn mixed_script_uses_one_layout_for_metrics_and_paint(cx: &mut TestAppContext) {
    cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
    let handle = open_gallery_sync(cx, false, Story::default(), false);
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let theme = material_theme(cx);
        let style = TypeRole::BodyLarge.style(TypographyEmphasis::Baseline);
        let mut typography = theme.typography.clone();
        typography.plain.primary = "An unavailable Material test font".into();
        let line = shape_text(
            "A中文B",
            style,
            &typography,
            1.25,
            color(theme.colors.color(ColorRole::OnSurface)),
            window,
            cx,
        )
        .unwrap();
        assert_eq!(line.line_height(), px(style.line_height * 1.25));
        assert_eq!(line.line().len(), "A中文B".len());
        assert!(line.line().font_id_for_index(1).is_some());
        assert!(line.line().x_for_index(4) > line.line().x_for_index(1));
        assert_eq!(
            line.line().x_for_index(line.line().len()),
            line.line().width()
        );
    })
    .unwrap();
}

#[gpui::test]
fn gallery_lazy_loads_stories_and_preserves_visited_views(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let (handle, gallery) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| Gallery::new(Story::Introduction, window, cx))
    });
    cx.simulate_window_resize(handle, size(px(1040.), px(960.)));

    cx.update(|cx| {
        let g = gallery.read(cx);
        assert_eq!(g.loaded_story_count(), 0);
        assert!(g.story_view_id(Story::AdaptiveLayout).is_none());
        assert!(g.story_view_id(Story::Button).is_none());
    });

    let examples_section = ElementId::from((ElementId::from("top-section"), "examples"));
    click(cx, handle, examples_section.clone());
    let adaptive_view_id = cx.update(|cx| {
        let g = gallery.read(cx);
        assert_eq!(g.loaded_story_count(), 1);
        assert!(g.story_view_id(Story::Button).is_none());
        g.story_view_id(Story::AdaptiveLayout)
            .expect("adaptive layout story view loaded")
    });

    let feed = ElementId::from((ElementId::from("adaptive-destinations"), "adaptive-feed"));
    click(cx, handle, feed.clone());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert_eq!(find(window, &[], &feed).unwrap().selected(), Some(true));
    })
    .unwrap();

    let components_section = ElementId::from((ElementId::from("top-section"), "components"));
    click(cx, handle, components_section);
    let button_story = ElementId::from((ElementId::from("gallery-story"), "button"));
    click(cx, handle, (button_story, "activate").into());
    let button_view_id = cx.update(|cx| {
        let g = gallery.read(cx);
        assert_eq!(g.loaded_story_count(), 2);
        assert_eq!(
            g.story_view_id(Story::AdaptiveLayout),
            Some(adaptive_view_id)
        );
        g.story_view_id(Story::Button)
            .expect("button story view loaded")
    });

    click(cx, handle, examples_section);
    cx.update(|cx| {
        let g = gallery.read(cx);
        assert_eq!(g.loaded_story_count(), 2);
        assert_eq!(
            g.story_view_id(Story::AdaptiveLayout),
            Some(adaptive_view_id)
        );
        assert_eq!(g.story_view_id(Story::Button), Some(button_view_id));
    });
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert_eq!(find(window, &[], &feed).unwrap().selected(), Some(true));
    })
    .unwrap();

    let (_, initial_button_gallery) = cx
        .open_material_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| Gallery::new(Story::Button, window, cx))
        });
    cx.update(|cx| {
        let g = initial_button_gallery.read(cx);
        assert_eq!(g.loaded_story_count(), 1);
        assert!(g.story_view_id(Story::Button).is_some());
        assert!(g.story_view_id(Story::AdaptiveLayout).is_none());
    });
}

#[gpui::test]
fn gallery_virtualizes_catalog_and_skips_noop_navigation_notifications(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};

    let notifications = Rc::new(Cell::new(0usize));
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let notifications_for_view = notifications.clone();
    let (handle, gallery) = cx.open_material_window(WindowOptions::default(), move |window, cx| {
        let view = cx.new(|cx| Gallery::new(Story::Button, window, cx));
        cx.observe(&view, move |_, _| {
            notifications_for_view.set(notifications_for_view.get() + 1);
        })
        .detach();
        view
    });
    cx.simulate_window_resize(handle, size(px(1040.), px(744.)));
    cx.run_until_parked();

    let rendered_rows = cx
        .update_window(handle, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            Story::ALL
                .iter()
                .filter(|story| {
                    let id = ElementId::from((ElementId::from("gallery-story"), story.id()));
                    find(window, &[], &(id, "activate").into()).is_some()
                })
                .count()
        })
        .unwrap();
    assert!(rendered_rows > 0);
    assert!(
        rendered_rows < Story::ALL.len(),
        "expected virtualized catalog to render fewer than {} stories, rendered {}",
        Story::ALL.len(),
        rendered_rows
    );

    // Re-activating the already-selected story in two-pane mode must not notify Gallery.
    notifications.set(0);
    cx.update_window(handle, |_, window, cx| {
        gallery.update(cx, |g, cx| g.navigate_story(Story::Button, window, cx));
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(notifications.get(), 0);

    // Focus the selected catalog row, then press End to reveal and focus the last catalog entry.
    let last_entry = crate::shell::catalog::CATALOG
        .last()
        .expect("catalog is non-empty");
    let last_id = ElementId::from((ElementId::from("gallery-story"), last_entry.page.id()));
    cx.update_window(handle, |_, window, cx| {
        let focus = gallery
            .read(cx)
            .catalog_story_focus(Story::Button)
            .expect("button catalog focus");
        focus.focus(window, cx);
    })
    .unwrap();
    cx.simulate_keystrokes(handle, "end");
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let last = find(window, &[], &(last_id, "activate").into());
        assert!(
            last.is_some(),
            "expected End key to reveal last entry {}",
            last_entry.page.id()
        );
    })
    .unwrap();
}

#[gpui::test]
fn noop_state_updates_skip_redundant_notifications(cx: &mut TestAppContext) {
    use std::rc::Rc;

    use gpui_material::{
        AppBarScrollState, BottomSheetState, BottomSheetValue, PullToRefreshState,
        SearchScrollState, SwipeToDismissState, SwipeToDismissValue, ToolbarScrollState,
        date_time::{DatePickerState, ScrollFieldState, TimePickerState},
    };

    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let counts = Rc::new(std::cell::RefCell::new(Vec::<&'static str>::new()));
    let counts_for_window = counts.clone();
    let states = Rc::new(std::cell::RefCell::new(None));
    let states_slot = states.clone();
    let (handle, _) = cx.open_material_window(WindowOptions::default(), move |window, cx| {
        let ptr = cx.new(|_| PullToRefreshState::new());
        let app_bar = cx.new(|_| AppBarScrollState::new());
        let search = cx.new(|_| SearchScrollState::new());
        let toolbar = cx.new(|_| ToolbarScrollState::new());
        let wheel = cx.new(|cx| ScrollFieldState::new(12, 0, cx));
        let swipe = cx.new(|_| SwipeToDismissState::new());
        let sheet = cx.new(|cx| BottomSheetState::new(BottomSheetValue::Hidden, cx));
        let date = cx.new(|cx| DatePickerState::new(window, cx));
        let time = cx.new(|cx| TimePickerState::new(window, cx));

        macro_rules! track {
            ($name:literal, $entity:expr) => {{
                let c = counts_for_window.clone();
                cx.observe(&$entity, move |_, _| c.borrow_mut().push($name))
                    .detach();
            }};
        }
        track!("ptr", ptr);
        track!("app_bar", app_bar);
        track!("search", search);
        track!("toolbar", toolbar);
        track!("wheel", wheel);
        track!("swipe", swipe);
        track!("sheet", sheet);
        track!("date", date);
        track!("time", time);

        *states_slot.borrow_mut() = Some((
            ptr, app_bar, search, toolbar, wheel, swipe, sheet, date, time,
        ));
        cx.new(|_| EmptyView)
    });
    let (ptr, app_bar, search, toolbar, wheel, swipe, sheet, date, time) =
        states.borrow_mut().take().unwrap();
    cx.run_until_parked();
    counts.borrow_mut().clear();

    cx.update_window(handle, |_, window, cx| {
        ptr.update(cx, |s, cx| {
            s.snap_to(0., cx);
            s.animate_to_hidden(cx);
        });
        app_bar.update(cx, |s, cx| {
            s.set_collapsed_fraction(0., cx);
            s.settle(0., cx);
            s.settle(0., cx);
        });
        search.update(cx, |s, cx| {
            s.set_hidden_fraction(0., cx);
        });
        toolbar.update(cx, |s, cx| {
            s.set_collapsed_fraction(0., cx);
            s.settle(0., cx);
            s.settle(0., cx);
        });
        wheel.update(cx, |s, cx| {
            s.scroll_to_option(0, cx);
        });
        swipe.update(cx, |s, cx| {
            s.snap_to(SwipeToDismissValue::Settled, window, cx);
        });
        sheet.update(cx, |s, cx| {
            s.hide(window, cx);
        });
        let displayed = date.read(cx).displayed_month();
        date.update(cx, |s, cx| {
            s.set_displayed_month(displayed, cx);
            s.set_displayed_month(displayed, cx);
        });
        let (value, hour, minute) = {
            let state = time.read(cx);
            (state.value(), state.hour(), state.minute())
        };
        time.update(cx, |s, cx| {
            s.set_value(value, window, cx);
            s.set_hour(hour, window, cx);
            s.set_minute(minute, window, cx);
        });
    })
    .unwrap();
    cx.run_until_parked();

    // Only the initial settle(0.) on app_bar/toolbar and the first set_displayed_month (if cursor != first_of_month)
    // can legitimately notify; repeated identical calls must be silent.
    counts.borrow_mut().clear();
    cx.update_window(handle, |_, window, cx| {
        ptr.update(cx, |s, cx| {
            s.snap_to(0., cx);
            s.animate_to_hidden(cx);
        });
        app_bar.update(cx, |s, cx| {
            s.settle(0., cx);
        });
        search.update(cx, |s, cx| {
            s.set_hidden_fraction(0., cx);
        });
        toolbar.update(cx, |s, cx| {
            s.settle(0., cx);
        });
        wheel.update(cx, |s, cx| {
            s.scroll_to_option(0, cx);
        });
        swipe.update(cx, |s, cx| {
            s.snap_to(SwipeToDismissValue::Settled, window, cx);
        });
        sheet.update(cx, |s, cx| {
            s.hide(window, cx);
        });
        let displayed = date.read(cx).displayed_month();
        date.update(cx, |s, cx| {
            s.set_displayed_month(displayed, cx);
        });
        let (value, hour, minute) = {
            let state = time.read(cx);
            (state.value(), state.hour(), state.minute())
        };
        time.update(cx, |s, cx| {
            s.set_value(value, window, cx);
            s.set_hour(hour, window, cx);
            s.set_minute(minute, window, cx);
        });
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(
        *counts.borrow(),
        Vec::<&str>::new(),
        "no-op state updates must not emit notifications"
    );

    // Genuine state changes still notify.
    cx.update_window(handle, |_, window, cx| {
        ptr.update(cx, |s, cx| s.snap_to(0.5, cx));
        search.update(cx, |s, cx| s.set_hidden_fraction(0.5, cx));
        wheel.update(cx, |s, cx| s.scroll_to_option(3, cx));
        time.update(cx, |s, cx| {
            let next_minute = (s.minute() + 1) % 60;
            assert!(s.set_minute(next_minute, window, cx));
        });
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(counts.borrow().len(), 4);
}

struct EmptyView;

impl gpui::Render for EmptyView {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        gpui::div()
    }
}

#[gpui::test]
fn reorganized_gallery_sections_overview_and_styles_work(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let handle = open_gallery_sync(cx, false, Story::Introduction, false);
    cx.simulate_window_resize(handle, size(px(1400.), px(1600.)));

    // Overview home renders by default with interactive theme swatches.
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"gallery-overview".into()).is_some());
    })
    .unwrap();

    let baseline_primary = cx.update(|cx| material_theme(cx).colors.color(ColorRole::Primary));
    let ocean_swatch = ElementId::from((ElementId::from("overview-swatch"), "Ocean"));
    click(cx, handle, ocean_swatch);
    let ocean_primary = cx.update(|cx| material_theme(cx).colors.color(ColorRole::Primary));
    assert_ne!(ocean_primary, baseline_primary);

    // Top-level Styles section opens Color and lets the user visit Typography, Shape, and Motion.
    let styles_section = ElementId::from((ElementId::from("top-section"), "styles"));
    click(cx, handle, styles_section);
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let title = find(window, &[], &"story-title".into()).unwrap();
        assert_eq!(title.label(), Some("Color"));
    })
    .unwrap();

    for (id, expected_title) in [
        ("typography", "Typography"),
        ("shape", "Shape"),
        ("motion", "Motion"),
    ] {
        let entry = ElementId::from((ElementId::from("gallery-story"), id));
        click(cx, handle, (entry, "activate").into());
        cx.update_window(handle, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let title = find(window, &[], &"story-title".into()).unwrap();
            assert_eq!(title.label(), Some(expected_title));
        })
        .unwrap();
    }

    // Clicking the brand mark returns to Overview.
    click(cx, handle, "gallery-brand".into());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"gallery-overview".into()).is_some());
    })
    .unwrap();

    // Clicking an overview component card navigates to that component's Live preview playground.
    let button_card = ElementId::from((ElementId::from("overview-card"), "button"));
    click(cx, handle, button_card);
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let title = find(window, &[], &"story-title".into()).unwrap();
        assert_eq!(title.label(), Some("Button"));
        assert!(find(window, &[], &"component-page-preview".into()).is_some());
    })
    .unwrap();

    // Clicking a Configuration option chip and Scenario chip updates the playground live.
    let outlined_opt = ElementId::from((
        ElementId::from((ElementId::from("cfg-opt"), "variant-3")),
        "activate",
    ));
    click(cx, handle, outlined_opt.clone());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert_eq!(
            find(window, &[], &outlined_opt).unwrap().checked(),
            Some(true)
        );
    })
    .unwrap();

    let scenario_tonal = ElementId::from((
        ElementId::from(("playground-scenario", 1_usize)),
        "activate",
    ));
    click(cx, handle, scenario_tonal.clone());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert_eq!(
            find(window, &[], &scenario_tonal).unwrap().checked(),
            Some(true)
        );
    })
    .unwrap();

    // Switching to Specs renders the full story view.
    click(cx, handle, (ElementId::from("page-tab"), "specs").into());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"component-page-specs".into()).is_some());
    })
    .unwrap();
}

#[gpui::test]
fn all_component_playgrounds_render_without_panicking(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let (handle, gallery) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| Gallery::new(Story::Button, window, cx))
    });
    cx.simulate_window_resize(handle, size(px(1280.), px(860.)));

    for &story in Story::ALL {
        if matches!(story, Story::Introduction | Story::AdaptiveLayout) {
            continue;
        }
        cx.update_window(handle, |_, window, cx| {
            gallery.update(cx, |g, cx| g.navigate_story(story, window, cx));
            window.refresh();
            window.draw(cx).clear(cx);
            assert!(
                find(window, &[], &"component-page-preview".into()).is_some(),
                "expected Live preview for Story::{story:?}"
            );
        })
        .unwrap();
    }
}

#[gpui::test]
fn playground_responsive_layout_tabs_and_overview_grid_invariants(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let handle = open_gallery_sync(cx, false, Story::Button, false);

    // At 1280x820 with sidebar open, preview and config cards render side-by-side.
    cx.simulate_window_resize(handle, size(px(1280.), px(820.)));
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let preview = find(window, &[], &"playground-preview-card".into())
            .expect("preview card")
            .bounds();
        let config = find(window, &[], &"playground-config-card".into())
            .expect("config card")
            .bounds();
        assert!(
            preview.right() < config.left(),
            "expected side-by-side at 1280x820: preview={preview:?} config={config:?}"
        );

        let comp_tab = find(
            window,
            &[],
            &(ElementId::from("top-section"), "components").into(),
        )
        .expect("components tab");
        assert_eq!(comp_tab.role(), Some(Role::Tab));
        assert_eq!(comp_tab.selected(), Some(true));

        let preview_tab = find(
            window,
            &[],
            &(ElementId::from("page-tab"), "preview").into(),
        )
        .expect("preview tab");
        assert_eq!(preview_tab.role(), Some(Role::Tab));
        assert_eq!(preview_tab.selected(), Some(true));

        let scenario_default = find(
            window,
            &[],
            &(
                ElementId::from(("playground-scenario", 0_usize)),
                "activate",
            )
                .into(),
        )
        .expect("default scenario");
        assert_eq!(scenario_default.label(), Some("Scenario: Default"));
    })
    .unwrap();

    // At 1040x744 with sidebar open, preview stacks above config at full width.
    cx.simulate_window_resize(handle, size(px(1040.), px(744.)));
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let preview = find(window, &[], &"playground-preview-card".into())
            .expect("preview card")
            .bounds();
        let config = find(window, &[], &"playground-config-card".into())
            .expect("config card")
            .bounds();
        assert!(
            preview.bottom() <= config.top(),
            "expected stacked layout at 1040x744: preview={preview:?} config={config:?}"
        );
        assert!(
            (f32::from(preview.size.width) - f32::from(config.size.width)).abs() < 2.,
            "expected stacked preview card to match full config width: preview={preview:?} config={config:?}"
        );
    })
    .unwrap();

    // Navigate to Overview and verify odd last-row card matches peer card width.
    click(cx, handle, "gallery-brand".into());
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let checkbox = find(
            window,
            &[],
            &(ElementId::from("overview-card"), "checkbox").into(),
        )
        .expect("checkbox card")
        .bounds();
        let stepper = find(
            window,
            &[],
            &(ElementId::from("overview-card"), "stepper").into(),
        )
        .expect("stepper card")
        .bounds();
        assert!(
            (f32::from(checkbox.size.width) - f32::from(stepper.size.width)).abs() < 2.,
            "expected uniform grid width for odd last-row card: checkbox={checkbox:?} stepper={stepper:?}"
        );
    })
    .unwrap();
}

#[gpui::test]
fn gallery_scrollbars_are_interactive_for_story_pane_and_catalog(cx: &mut TestAppContext) {
    use gpui::{
        Bounds, InputEvent as _, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        MouseUpEvent, Pixels, ScrollDelta, ScrollEvent, TouchPhase, point,
    };
    use gpui_material::test::painted_quads;

    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let handle = open_gallery_sync(cx, false, Story::Introduction, false);
    cx.simulate_window_resize(handle, size(px(1040.), px(640.)));

    let drag_scrollbar =
        |window: &mut gpui::Window, cx: &mut gpui::App, region_bounds: Bounds<Pixels>| {
            let theme = window_material_theme(window, cx);
            let thumb_color = color(theme.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.38);
            let active_thumb_color =
                color(theme.colors.color(ColorRole::OnSurfaceVariant)).opacity(0.72);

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
                .filter_map(|quad| {
                    let bounds = Bounds::new(
                        point(
                            px(quad.bounds.origin.x.0 / scale),
                            px(quad.bounds.origin.y.0 / scale),
                        ),
                        size(
                            px(quad.bounds.size.width.0 / scale),
                            px(quad.bounds.size.height.0 / scale),
                        ),
                    );
                    (quad.background == thumb_color.into()
                        && region_bounds.contains(&bounds.center())
                        && bounds.size.width == px(4.))
                    .then_some(bounds)
                })
                .next()
                .expect("interactive scrollbar thumb should paint inside overflowing region");

            let start = thumb_bounds.center();
            let end = point(start.x, start.y + px(140.));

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
                    .any(|quad| quad.background == active_thumb_color.into()),
                "pressing scrollbar thumb should enter active state"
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
        };

    // 1. Main story pane scrollbar drags the story content downward.
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
        let pane_bounds = find(
            window,
            &[],
            &(ElementId::from("gallery-story-pane"), "introduction").into(),
        )
        .expect("story pane")
        .bounds();
        let card_id: ElementId = (ElementId::from("overview-card"), "button").into();
        let before_y = find(window, &[], &card_id)
            .expect("overview card before drag")
            .bounds()
            .origin
            .y;

        drag_scrollbar(window, cx, pane_bounds);

        let after_y = find(window, &[], &card_id)
            .expect("overview card after drag")
            .bounds()
            .origin
            .y;
        assert!(
            after_y < before_y - px(80.),
            "dragging main gallery scrollbar must scroll story content: before={before_y:?}, after={after_y:?}"
        );
    })
    .unwrap();

    // 2. Left component catalog list scrollbar drags the catalog list downward.
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let catalog_bounds = find(window, &[], &"component-catalog".into())
            .expect("component catalog")
            .bounds();
        let intro_id: ElementId = (ElementId::from("gallery-story"), "introduction").into();
        let before_y = find(window, &[], &intro_id)
            .expect("overview catalog row before drag")
            .bounds()
            .origin
            .y;

        drag_scrollbar(window, cx, catalog_bounds);

        let scrolled_far = match find(window, &[], &intro_id) {
            None => true,
            Some(row) => row.bounds().origin.y < before_y - px(80.),
        };
        assert!(
            scrolled_far,
            "dragging catalog scrollbar must scroll component catalog list downward"
        );
    })
    .unwrap();
}

#[gpui::test]
fn section_tabs_fit_components_label_across_expanded_and_compact_widths(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let handle = open_gallery_sync(cx, false, Story::Introduction, false);

    let assert_components_tab_fits = |window: &mut gpui::Window,
                                      cx: &mut gpui::App,
                                      prefix: &'static str| {
        let theme = window_material_theme(window, cx);
        let shaped = shape_text(
            "Components",
            TypeRole::TitleSmall.style(TypographyEmphasis::Baseline),
            &theme.typography,
            1.0,
            color(theme.colors.color(ColorRole::OnSurface)),
            window,
            cx,
        )
        .expect("shaped Components tab label");
        // Tab chrome adds 16 px horizontal padding on each side plus 2 px focus border on each side.
        let min_untruncated_width = shaped.line().width + px(36.);
        let tab = find(window, &[], &(ElementId::from(prefix), "components").into())
            .expect("Components section tab");
        assert!(
            tab.bounds().size.width >= min_untruncated_width,
            "{prefix} Components tab is too narrow and would truncate: width={:?}, min={min_untruncated_width:?}",
            tab.bounds().size.width
        );
        assert!(
            tab.bounds().right() <= window.viewport_size().width,
            "{prefix} Components tab must fit inside viewport"
        );
    };

    for viewport in [size(px(1280.), px(820.)), size(px(900.), px(760.))] {
        cx.simulate_window_resize(handle, viewport);
        cx.update_window(handle, |_, window, cx| {
            window.activate_window();
            window.render_frame(cx);
            assert_components_tab_fits(window, cx, "top-section");
        })
        .unwrap();
    }

    // Compact single-pane drawer should also keep the Components tab untruncated.
    cx.simulate_window_resize(handle, size(px(360.), px(640.)));
    click(cx, handle, "browse-components".into());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_components_tab_fits(window, cx, "drawer-section");
    })
    .unwrap();
}

#[gpui::test]
fn overview_theme_swatches_paint_single_fill_and_border_quad(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let handle = open_gallery_sync(cx, false, Story::Introduction, false);
    cx.simulate_window_resize(handle, size(px(1400.), px(1600.)));

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let quads = crate::painted_quads(window);
        let expected_size = px(32.);
        let expected_radius = 16. * scale;
        let expected_border = 2. * scale;

        for label in [
            "Baseline",
            "Vibrant",
            "Expressive",
            "Ocean",
            "Forest",
            "Sunset",
            "Spring",
            "Monochrome",
        ] {
            let swatch = find(
                window,
                &[],
                &(ElementId::from("overview-swatch"), label).into(),
            )
            .unwrap_or_else(|| panic!("missing overview swatch {label}"));
            let swatch_bounds = swatch.bounds();
            let disc_quads: Vec<_> = quads
                .iter()
                .filter(|quad| {
                    let bounds = quad.bounds.map(|side| px(side.0 / scale));
                    swatch_bounds.contains(&bounds.center())
                        && (bounds.size.width - expected_size).abs() <= px(0.5)
                        && (bounds.size.height - expected_size).abs() <= px(0.5)
                })
                .collect();

            assert_eq!(
                disc_quads.len(),
                1,
                "{label} swatch disc must paint fill and border in a single quad (got {})",
                disc_quads.len()
            );

            let disc = disc_quads[0];
            let fill = disc
                .background
                .as_solid()
                .expect("swatch disc must have solid background");
            assert!(
                fill.a > 0.99,
                "{label} swatch disc fill must be opaque (a={})",
                fill.a
            );
            assert!(
                disc.border_color.a > 0.99,
                "{label} swatch disc border must be opaque (a={})",
                disc.border_color.a
            );
            assert!(
                (disc.border_widths.top.0 - expected_border).abs() <= 0.5
                    && (disc.border_widths.right.0 - expected_border).abs() <= 0.5
                    && (disc.border_widths.bottom.0 - expected_border).abs() <= 0.5
                    && (disc.border_widths.left.0 - expected_border).abs() <= 0.5,
                "{label} swatch disc border must be 2px on all sides: {:?}",
                disc.border_widths
            );
            assert!(
                (disc.corner_radii.top_left.0 - expected_radius).abs() <= 0.5
                    && (disc.corner_radii.top_right.0 - expected_radius).abs() <= 0.5
                    && (disc.corner_radii.bottom_right.0 - expected_radius).abs() <= 0.5
                    && (disc.corner_radii.bottom_left.0 - expected_radius).abs() <= 0.5,
                "{label} swatch disc must be fully circular: {:?}",
                disc.corner_radii
            );
        }
    })
    .unwrap();
}
