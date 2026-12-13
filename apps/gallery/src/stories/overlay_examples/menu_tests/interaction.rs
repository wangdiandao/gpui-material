use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AccessibleAction, App, AppContext, Context, ElementId, InputEvent as _, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Render, Role,
    StatefulInteractiveElement, TestAppContext, Window, WindowOptions, div, point, px,
};
use gpui_base::{TestSupportExt as _, test_support::find};
use gpui_material::test::TestAppContextExt as _;
use gpui_material::{Menu, MenuItem};

use super::super::MenuTooltipExamples;
use crate::story::Story;

#[gpui::test]
fn menu_skips_disabled_items_and_restores_trigger(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init_gallery(cx);
    });
    let (window, view) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        cx.new(|cx| MenuTooltipExamples::new(Story::Menu, cx))
    });
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    frame(cx);
    cx.update_window(window.into(), |_, window, cx| {
        view.read(cx).trigger.clone().focus(window, cx);
    })
    .unwrap();
    frame(cx);
    cx.simulate_keystrokes(window.into(), "enter");
    frame(cx);
    frame(cx);
    let bounds = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, _| {
            find(window, &[], &"menu".into()).unwrap().bounds()
        })
        .unwrap()
    };
    let collapsed = bounds(cx);
    cx.executor().advance_clock(Duration::from_millis(250));
    frame(cx);
    let expanded = bounds(cx);
    assert!(collapsed.size.width < expanded.size.width);
    assert!(collapsed.size.height < expanded.size.height);
    assert_eq!(collapsed.top(), expanded.top());
    cx.update_window(window.into(), |_, window, _| {
        let row = find(window, &[], &"labels".into()).unwrap();
        assert_eq!(
            row.bounds().size.height,
            px(48.),
            "Compose MenuListItemContainerHeight"
        );
    })
    .unwrap();
    cx.simulate_keystrokes(window.into(), "down");
    frame(cx);
    cx.simulate_keystrokes(window.into(), "right");
    frame(cx);
    frame(cx);
    cx.update_window(window.into(), |_, window, _| {
        assert!(
            find(window, &[], &"submenu-content".into()).is_some(),
            "submenu opened"
        );
    })
    .unwrap();
    cx.simulate_keystrokes(window.into(), "down enter");
    frame(cx);
    cx.update_window(window.into(), |_, window, cx| {
        let view = view.read(cx);
        assert_eq!(view.output.as_ref(), "Sort by date modified");
        assert!(view.trigger.is_focused(window));
    })
    .unwrap();
}

#[gpui::test]
fn submenu_accepts_pointer_selection_before_dismissing_its_parent(cx: &mut TestAppContext) {
    let submenu_exit = (ElementId::from("options"), "submenu-exit-1").into();

    cx.update(|cx| {
        crate::init_gallery(cx);
    });
    let (window, view) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        cx.new(|cx| MenuTooltipExamples::new(Story::Menu, cx))
    });
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    frame(cx);
    cx.update_window(window.into(), |_, window, cx| {
        view.read(cx).trigger.clone().focus(window, cx);
    })
    .unwrap();
    cx.simulate_keystrokes(window.into(), "enter");
    frame(cx);
    frame(cx);
    cx.simulate_keystrokes(window.into(), "down right");
    frame(cx);
    frame(cx);
    cx.executor().advance_clock(Duration::from_millis(250));
    frame(cx);
    cx.update_window(window.into(), |_, window, cx| {
        let submenu = find(window, &[], &"submenu-content".into())
            .unwrap()
            .bounds();
        let position = point(submenu.center().x, submenu.top() + px(68.));
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"submenu-content".into()).is_some());
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(cx);
    cx.update_window(window.into(), |_, window, cx| {
        assert_eq!(view.read(cx).output.as_ref(), "Sort by date modified");
        assert!(find(window, &[], &"menu".into()).is_none());
        assert!(find(window, &[], &submenu_exit).is_some());
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(250));
    frame(cx);
    cx.update_window(window.into(), |_, window, _| {
        assert!(find(window, &[], &submenu_exit).is_none());
    })
    .unwrap();
}

#[gpui::test]
fn composed_menu_toggles_live_visibility_before_redraw(cx: &mut TestAppContext) {
    type Activate = Rc<dyn Fn(&mut Window, &mut App)>;
    struct Example {
        activate: Rc<RefCell<Option<Activate>>>,
        requests: Rc<RefCell<Vec<bool>>>,
    }

    impl Render for Example {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let activate = self.activate.clone();
            let requests = self.requests.clone();
            Menu::composed(
                "menu",
                [MenuItem::new("entry", "Entry")],
                move |_, toggle| {
                    *activate.borrow_mut() = Some(toggle);
                    gpui_base::Button::new("trigger")
                        .child("Open menu")
                        .into_any_element()
                },
            )
            .on_open_change(move |open, _, _| requests.borrow_mut().push(open))
        }
    }

    let activate = Rc::new(RefCell::new(None::<Activate>));
    let requests = Rc::new(RefCell::new(Vec::new()));
    let activate_init = activate.clone();
    let requests_init = requests.clone();
    cx.update(|cx| {
        crate::init_gallery(cx);
    });
    let (window, _) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
        cx.new(|_| Example {
            activate: activate_init,
            requests: requests_init,
        })
    });
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let toggle = activate.borrow().as_ref().unwrap().clone();
        toggle(window, cx);
        toggle(window, cx);
    })
    .unwrap();
    assert_eq!(*requests.borrow(), [true, false]);
}

#[gpui::test]
fn controlled_menu_applies_only_accepted_requests_and_keeps_nested_escape_local(
    cx: &mut TestAppContext,
) {
    #[derive(Default)]
    struct Example {
        open: bool,
        accept: bool,
        checked: bool,
        requests: Vec<bool>,
        checked_requests: Vec<bool>,
        dismissals: usize,
    }

    impl Render for Example {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.entity().downgrade();
            let dismiss = owner.clone();
            let checked = owner.clone();
            let toggles = MenuItem::new("controlled-check", "Show labels")
                .checked(self.checked)
                .content(|| "Visible check label")
                .supporting(|| div().id("item-support").test_support().child("More detail"))
                .on_checked_change(move |value, _, cx| {
                    let _ = checked.update(cx, |state, cx| {
                        state.checked_requests.push(value);
                        state.checked = value;
                        cx.notify();
                    });
                });
            Menu::composed(
                "controlled-menu",
                [
                    toggles,
                    MenuItem::new("controlled-submenu", "Sort by")
                        .submenu([MenuItem::new("controlled-descending", "Descending")]),
                ],
                |_, toggle| {
                    gpui_base::Button::new("controlled-trigger")
                        .child("Open menu")
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            toggle(window, cx);
                        })
                        .into_any_element()
                },
            )
            .open(self.open)
            .on_open_change(move |value, _, cx| {
                let _ = owner.update(cx, |state, cx| {
                    state.requests.push(value);
                    if state.accept {
                        state.open = value;
                    }
                    cx.notify();
                });
            })
            .on_dismiss_request(move |_, cx| {
                let _ = dismiss.update(cx, |state, _| state.dismissals += 1);
            })
        }
    }

    let view = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);

        cx.new(|_| Example::default())
    });
    let view_for_window = view.clone();
    let (window, _) =
        cx.open_material_window(WindowOptions::default(), move |_, _| view_for_window);
    let window = window.into();
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    let read_open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            find(window, &[], &"menu".into()).is_some()
        })
        .unwrap()
    };
    frame(cx);
    cx.update_window(window, |_, window, cx| window.focus_next(cx))
        .unwrap();
    let focus = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, cx| window.focused(cx))
            .unwrap()
    };
    let trigger = focus(cx).expect("the trigger is focusable");
    cx.update_window(window, |_, window, cx| {
        let target = find(window, &[], &"controlled-trigger".into()).unwrap();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: target.bounds().center(),
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(cx);
    assert!(!read_open(cx));
    assert_eq!(focus(cx).as_ref(), Some(&trigger));

    cx.update(|cx| view.update(cx, |state, _| state.accept = true));
    cx.simulate_keystrokes(window, "enter");
    frame(cx);
    frame(cx);
    assert!(read_open(cx));
    cx.update_window(window, |_, window, _| {
        let row = find(window, &[], &"controlled-check".into()).unwrap();
        assert_eq!(row.role(), Some(Role::MenuItemCheckBox));
        assert_eq!(row.label(), Some("Show labels"));
        assert!(find(window, &[], &"item-support".into()).is_some());
    })
    .unwrap();

    cx.simulate_keystrokes(window, "down right");
    frame(cx);
    frame(cx);
    let nested_open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| {
            find(window, &[], &"submenu-content".into()).is_some()
        })
        .unwrap()
    };
    assert!(nested_open(cx));
    cx.simulate_keystrokes(window, "escape");
    frame(cx);
    assert!(!nested_open(cx));
    assert!(read_open(cx));
    cx.update(|cx| {
        assert_eq!(view.read(cx).requests, [true, true]);
        assert_eq!(view.read(cx).dismissals, 0);
        view.update(cx, |state, _| state.accept = false);
    });
    let active_item = focus(cx).expect("closing the submenu returns focus to its row");
    cx.simulate_keystrokes(window, "escape");
    frame(cx);
    assert!(read_open(cx));
    assert_eq!(focus(cx), Some(active_item));

    cx.simulate_keystrokes(window, "up enter");
    frame(cx);
    cx.update(|cx| {
        let state = view.read(cx);
        assert_eq!(state.requests, [true, true, false, false]);
        assert_eq!(state.dismissals, 2);
        assert_eq!(state.checked_requests, [true]);
        view.update(cx, |state, cx| {
            state.open = false;
            cx.notify();
        });
    });
    frame(cx);
    assert!(!read_open(cx));
    assert_eq!(focus(cx).as_ref(), Some(&trigger));
    cx.update(|cx| {
        let state = view.read(cx);
        assert_eq!(state.requests, [true, true, false, false]);
        assert_eq!(state.dismissals, 2);
        view.update(cx, |state, cx| {
            state.accept = true;
            state.open = true;
            cx.notify();
        });
    });
    frame(cx);
    assert!(read_open(cx));
    cx.update_window(window, |_, window, cx| {
        let viewport = window.viewport_size();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: point(viewport.width - px(10.), viewport.height - px(10.)),
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(cx);
    assert!(!read_open(cx));
    assert_eq!(focus(cx).as_ref(), Some(&trigger));
    cx.update(|cx| {
        let state = view.read(cx);
        assert_eq!(state.requests, [true, true, false, false, false]);
        assert_eq!(state.dismissals, 3);
    });
}

#[gpui::test]
fn menu_trigger_accessibility_metadata_and_submenu_label_forwarding(cx: &mut TestAppContext) {
    use gpui::{Styled as _, VisualTestContext};

    struct Host {
        open: bool,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    Menu::new_with(
                        "primary-menu",
                        gpui_base::Button::new("primary-btn").child("Primary"),
                        |_, _| {
                            [
                                MenuItem::new("item-rename", "Rename"),
                                MenuItem::new("item-sort", "Sort by")
                                    .submenu([MenuItem::new("sort-name", "Name")]),
                            ]
                        },
                    )
                    .accessible_label("Primary actions")
                    .accessibility_id("primary-menu-custom-id")
                    .open(self.open),
                )
                .child(
                    Menu::new_with(
                        "secondary-menu",
                        gpui_base::Button::new("secondary-btn").child("Secondary"),
                        |_, _| [MenuItem::new("item-export", "Export")],
                    )
                    .accessible_label("   ")
                    .accessibility_id("   "),
                )
        }
    }

    cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
    });
    let (window, view) = cx.open_material_window(WindowOptions::default(), |_, cx| {
        cx.new(|_| Host { open: false })
    });
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_accessibility_activation();

    let frame = |visual: &mut VisualTestContext| {
        for _ in 0..2 {
            visual.update(|window, cx| {
                window.activate_window();
                window.refresh();
                window.draw(cx).clear(cx);
            });
            visual.run_until_parked();
        }
    };
    frame(&mut visual);

    let primary_trigger = ElementId::from((ElementId::from("primary-menu"), "trigger"));
    let secondary_trigger = ElementId::from((ElementId::from("secondary-menu"), "trigger"));
    visual.update(|window, _| {
        let primary = find(window, &[], &primary_trigger).unwrap();
        assert_eq!(primary.role(), Some(Role::Group));
        assert_eq!(primary.label(), Some("Primary actions"));
        assert_eq!(primary.expanded(), Some(false));

        let secondary = find(window, &[], &secondary_trigger).unwrap();
        assert_eq!(secondary.role(), Some(Role::Group));
        assert_eq!(secondary.label(), None);
        assert_eq!(secondary.expanded(), Some(false));

        let tree = window
            .debug_a11y_tree_json()
            .expect("a11y tree available after activation");
        let primary_escaped = format!("{primary_trigger:?}")
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let secondary_escaped = format!("{secondary_trigger:?}")
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        assert!(tree.contains(&format!("\"element_id\": \"{primary_escaped}\"")));
        assert!(tree.contains(&format!("\"element_id\": \"{secondary_escaped}\"")));
    });

    // Opening primary menu exposes Collapse on the trigger container and forwards
    // the submenu item label to the nested submenu's trigger container.
    visual.update(|_, cx| {
        view.update(cx, |host, cx| {
            host.open = true;
            cx.notify();
        });
    });
    frame(&mut visual);

    let submenu_trigger = ElementId::from((
        ElementId::from((ElementId::from("item-sort"), "submenu")),
        "trigger",
    ));
    visual.update(|window, _| {
        let primary = find(window, &[], &primary_trigger).unwrap();
        assert_eq!(primary.expanded(), Some(true));

        let submenu = find(window, &[], &submenu_trigger).unwrap();
        assert_eq!(submenu.role(), Some(Role::Group));
        assert_eq!(submenu.label(), Some("Sort by"));
        assert_eq!(submenu.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("\"Collapse\""));
        assert!(tree.contains("\"Expand\""));
    });
}
