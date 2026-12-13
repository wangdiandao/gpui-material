use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{Element as _, accesskit};

use super::*;

type RecordedActions = HashMap<ElementId, (AccessibleAction, Action)>;

thread_local! {
    static TRIGGER_A11Y_ACTIONS: RefCell<RecordedActions> = RefCell::new(HashMap::new());
}

pub(super) fn record_trigger_a11y_action(
    trigger_id: ElementId,
    action: AccessibleAction,
    handler: Action,
) {
    TRIGGER_A11Y_ACTIONS.with(|map| {
        map.borrow_mut().insert(trigger_id, (action, handler));
    });
}

#[cfg(feature = "test-support")]
fn trigger_recorded_a11y_action(
    trigger_id: &ElementId,
    expected: AccessibleAction,
    window: &mut Window,
    cx: &mut App,
) {
    let (recorded_action, handler) = TRIGGER_A11Y_ACTIONS.with(|map| {
        map.borrow()
            .get(trigger_id)
            .cloned()
            .unwrap_or_else(|| panic!("missing recorded a11y action for {trigger_id:?}"))
    });
    assert_eq!(
        recorded_action, expected,
        "unexpected a11y action registered on {trigger_id:?}"
    );
    handler(window, cx);
}

#[test]
fn trigger_container_a11y_attributes_and_actions() {
    let bounds = Rc::new(PopupBounds::default());
    let noop: Change = Rc::new(|_, _, _| {});

    // Default accessibility_id derived from menu ElementId, no label, closed -> Expand.
    let closed = build_trigger_container(
        &ElementId::from("file-menu"),
        None,
        None,
        false,
        false,
        bounds.clone(),
        noop.clone(),
    );
    let mut node = accesskit::Node::new(Role::Group);
    closed.write_a11y_info(&mut node);
    assert_eq!(closed.a11y_role(), Some(Role::Group));
    assert_eq!(node.author_id(), Some("file-menu-trigger"));
    assert_eq!(node.label(), None);
    assert_eq!(node.is_expanded(), Some(false));
    assert!(node.supports_action(accesskit::Action::Expand));
    assert!(!node.supports_action(accesskit::Action::Collapse));

    // Open state exposes Collapse instead of Expand.
    let open = build_trigger_container(
        &ElementId::from("file-menu"),
        Some("File actions".into()),
        Some("custom-file-trigger".into()),
        true,
        false,
        bounds.clone(),
        noop.clone(),
    );
    let mut open_node = accesskit::Node::new(Role::Group);
    open.write_a11y_info(&mut open_node);
    assert_eq!(open_node.author_id(), Some("custom-file-trigger"));
    assert_eq!(open_node.label(), Some("File actions"));
    assert_eq!(open_node.is_expanded(), Some(true));
    assert!(open_node.supports_action(accesskit::Action::Collapse));
    assert!(!open_node.supports_action(accesskit::Action::Expand));

    // Blank label and accessibility_id overrides are ignored / fall back to default.
    let blank_overrides = build_trigger_container(
        &ElementId::from("edit-menu"),
        Some("   \t ".into()),
        Some("   ".into()),
        false,
        true,
        bounds.clone(),
        noop.clone(),
    );
    let mut blank_node = accesskit::Node::new(Role::Group);
    blank_overrides.write_a11y_info(&mut blank_node);
    assert_eq!(blank_node.author_id(), Some("edit-menu-trigger"));
    assert_eq!(blank_node.label(), None);
    assert!(blank_node.supports_action(accesskit::Action::Expand));

    // Sibling menus derive distinct accessibility_ids.
    let sibling_a = build_trigger_container(
        &ElementId::from("sibling-a"),
        None,
        None,
        false,
        false,
        bounds.clone(),
        noop.clone(),
    );
    let sibling_b = build_trigger_container(
        &ElementId::from("sibling-b"),
        None,
        None,
        false,
        false,
        bounds,
        noop,
    );
    let mut node_a = accesskit::Node::new(Role::Group);
    let mut node_b = accesskit::Node::new(Role::Group);
    sibling_a.write_a11y_info(&mut node_a);
    sibling_b.write_a11y_info(&mut node_b);
    assert_eq!(node_a.author_id(), Some("sibling-a-trigger"));
    assert_eq!(node_b.author_id(), Some("sibling-b-trigger"));
    assert_ne!(node_a.author_id(), node_b.author_id());
}

#[cfg(feature = "test-support")]
fn node_block_for_element_id<'a>(tree_json: &'a str, element_id: &ElementId) -> &'a str {
    let escaped = format!("{element_id:?}")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let needle = format!("\"element_id\": \"{escaped}\"");
    let start = tree_json
        .find(&needle)
        .unwrap_or_else(|| panic!("missing {needle} in a11y tree:\n{tree_json}"));
    let rest = &tree_json[start..];
    let end = rest.find("\n    },").unwrap_or(rest.len());
    &rest[..end]
}

#[cfg(feature = "test-support")]
#[gpui::test]
fn menu_a11y_expand_collapse_covers_lazy_uncontrolled_controlled_and_context(
    cx: &mut gpui::TestAppContext,
) {
    use std::cell::Cell;

    use gpui::{
        AppContext, Context, InputEvent as _, MouseDownEvent, MouseUpEvent, Render,
        VisualTestContext, WindowBounds, WindowOptions, point, px, size,
    };
    use gpui_base::test_support::find;
    use gpui_material_foundation::{
        MaterialRoot,
        test::{TestAppContextExt as _, TestWindowExt as _},
    };
    use gpui_material_theme::MaterialTheme;

    use super::super::{Menu, MenuItem};

    struct Host {
        lazy_focus: FocusHandle,
        controlled_focus: FocusHandle,
        context_focus: FocusHandle,
        lazy_builds: Rc<Cell<usize>>,
        context_builds: Rc<Cell<usize>>,
        controlled_open: bool,
        controlled_accept: bool,
        controlled_requests: Vec<bool>,
        controlled_dismissals: usize,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let lazy_builds = self.lazy_builds.clone();
            let context_builds = self.context_builds.clone();
            let owner = cx.entity().downgrade();
            let dismiss_owner = owner.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    Menu::new_with(
                        "lazy-menu",
                        gpui_base::Button::new("lazy-btn")
                            .track_focus(&self.lazy_focus)
                            .child("Lazy"),
                        move |_, _| {
                            lazy_builds.set(lazy_builds.get() + 1);
                            [MenuItem::new("lazy-item", "Lazy action")]
                        },
                    )
                    .accessible_label("Lazy actions")
                    .accessibility_id("lazy-custom-id"),
                )
                .child(
                    Menu::new_with(
                        "sibling-lazy-menu",
                        gpui_base::Button::new("sibling-btn").child("Sibling"),
                        |_, _| [MenuItem::new("sibling-item", "Sibling action")],
                    )
                    .accessible_label("   ")
                    .accessibility_id("   "),
                )
                .child(
                    Menu::new(
                        "ctrl-menu",
                        gpui_base::Button::new("ctrl-btn")
                            .track_focus(&self.controlled_focus)
                            .child("Controlled"),
                        [MenuItem::new("ctrl-item", "Controlled action")],
                    )
                    .accessible_label("Controlled actions")
                    .open(self.controlled_open)
                    .on_open_change(move |requested, _, cx| {
                        let _ = owner.update(cx, |host, cx| {
                            host.controlled_requests.push(requested);
                            if host.controlled_accept {
                                host.controlled_open = requested;
                            }
                            cx.notify();
                        });
                    })
                    .on_dismiss_request(move |_, cx| {
                        let _ = dismiss_owner.update(cx, |host, _| {
                            host.controlled_dismissals += 1;
                        });
                    }),
                )
                .child(
                    Menu::new_with(
                        "ctx-menu",
                        div()
                            .id("ctx-area")
                            .test_support()
                            .w(px(360.))
                            .h(px(220.))
                            .child(
                                gpui_base::Button::new("ctx-btn")
                                    .track_focus(&self.context_focus)
                                    .child("Context"),
                            ),
                        move |_, _| {
                            context_builds.set(context_builds.get() + 1);
                            [MenuItem::new("ctx-item", "Context action")]
                        },
                    )
                    .accessible_label("Canvas context menu")
                    .context(),
                )
        }
    }

    let lazy_builds = Rc::new(Cell::new(0));
    let context_builds = Rc::new(Cell::new(0));
    let lb = lazy_builds.clone();
    let cb = context_builds.clone();
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let (handle, view) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: size(px(800.), px(600.)),
            })),
            ..Default::default()
        },
        move |_, cx| {
            cx.new(|cx| Host {
                lazy_focus: cx.focus_handle(),
                controlled_focus: cx.focus_handle(),
                context_focus: cx.focus_handle(),
                lazy_builds: lb,
                context_builds: cb,
                controlled_open: false,
                controlled_accept: false,
                controlled_requests: Vec::new(),
                controlled_dismissals: 0,
            })
        },
    );
    let mut visual = VisualTestContext::from_window(handle.into(), cx);
    visual.simulate_accessibility_activation();

    let render_twice = |visual: &mut VisualTestContext| {
        for _ in 0..2 {
            visual.update(|window, cx| {
                window.activate_window();
                window.render_frame(cx);
            });
            visual.run_until_parked();
        }
    };

    render_twice(&mut visual);
    assert_eq!(lazy_builds.get(), 0);
    assert_eq!(context_builds.get(), 0);

    let lazy_trigger_id = ElementId::from((ElementId::from("lazy-menu"), "trigger"));
    let sibling_trigger_id = ElementId::from((ElementId::from("sibling-lazy-menu"), "trigger"));
    let ctrl_trigger_id = ElementId::from((ElementId::from("ctrl-menu"), "trigger"));
    let ctx_trigger_id = ElementId::from((ElementId::from("ctx-menu"), "trigger"));

    // Verify initial trigger container roles, labels (including blank override ignored),
    // expanded states, and AccessKit Expand actions.
    visual.update(|window, _| {
        let lazy_node = window.find(lazy_trigger_id.clone());
        assert_eq!(lazy_node.role(), Some(Role::Group));
        assert_eq!(lazy_node.label(), Some("Lazy actions"));
        assert_eq!(lazy_node.expanded(), Some(false));

        let sibling_node = window.find(sibling_trigger_id.clone());
        assert_eq!(sibling_node.role(), Some(Role::Group));
        assert_eq!(sibling_node.label(), None);
        assert_eq!(sibling_node.expanded(), Some(false));

        let tree = window
            .debug_a11y_tree_json()
            .expect("a11y tree active after simulate_accessibility_activation");
        let lazy_block = node_block_for_element_id(&tree, &lazy_trigger_id);
        assert!(lazy_block.contains("\"Expand\""), "block:\n{lazy_block}");
        assert!(!lazy_block.contains("\"Collapse\""), "block:\n{lazy_block}");
        let sibling_block = node_block_for_element_id(&tree, &sibling_trigger_id);
        assert!(
            sibling_block.contains("\"Expand\""),
            "block:\n{sibling_block}"
        );
        assert!(
            !sibling_block.contains("\"label\":"),
            "blank label must not be emitted:\n{sibling_block}"
        );
    });

    // 1. Uncontrolled Menu::new_with: Expand opens + builds lazy items; Collapse closes + restores focus.
    visual.update(|window, cx| {
        view.read(cx).lazy_focus.clone().focus(window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&lazy_trigger_id, AccessibleAction::Expand, window, cx);
    });
    render_twice(&mut visual);
    assert!(lazy_builds.get() >= 1);
    visual.update(|window, _| {
        assert!(find(window, &[], &"menu".into()).is_some());
        assert!(find(window, &[], &"lazy-item".into()).is_some());
        assert_eq!(window.find(lazy_trigger_id.clone()).expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &lazy_trigger_id);
        assert!(block.contains("\"Collapse\""), "block:\n{block}");
        assert!(!block.contains("\"Expand\""), "block:\n{block}");
    });

    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&lazy_trigger_id, AccessibleAction::Collapse, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(find(window, &[], &"menu".into()).is_none());
        assert_eq!(window.find(lazy_trigger_id.clone()).expanded(), Some(false));
        assert!(view.read(cx).lazy_focus.is_focused(window));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &lazy_trigger_id);
        assert!(block.contains("\"Expand\""), "block:\n{block}");
    });

    // 2. Controlled Menu: rejects when owner declines, opens & closes with on_dismiss_request when accepted.
    visual.update(|window, cx| {
        view.read(cx).controlled_focus.clone().focus(window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&ctrl_trigger_id, AccessibleAction::Expand, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(find(window, &[], &"menu".into()).is_none());
        assert_eq!(window.find(ctrl_trigger_id.clone()).expanded(), Some(false));
        assert_eq!(view.read(cx).controlled_requests, [true]);
        assert_eq!(view.read(cx).controlled_dismissals, 0);
        view.update(cx, |host, _| host.controlled_accept = true);
    });

    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&ctrl_trigger_id, AccessibleAction::Expand, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(find(window, &[], &"menu".into()).is_some());
        assert_eq!(window.find(ctrl_trigger_id.clone()).expanded(), Some(true));
        assert_eq!(view.read(cx).controlled_requests, [true, true]);
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &ctrl_trigger_id);
        assert!(block.contains("\"Collapse\""), "block:\n{block}");
    });

    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&ctrl_trigger_id, AccessibleAction::Collapse, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(find(window, &[], &"menu".into()).is_none());
        assert_eq!(window.find(ctrl_trigger_id.clone()).expanded(), Some(false));
        assert!(view.read(cx).controlled_focus.is_focused(window));
        assert_eq!(view.read(cx).controlled_requests, [true, true, false]);
        assert_eq!(view.read(cx).controlled_dismissals, 1);
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &ctrl_trigger_id);
        assert!(block.contains("\"Expand\""), "block:\n{block}");
    });

    // 3. Context menu: right-click records pointer coords, dismiss, then a11y Expand clears
    // context_position and anchors cleanly to the trigger, and Collapse dismisses + restores focus.
    let right_click_point = visual.update(|window, _| {
        let area = window.find("ctx-area").bounds();
        point(area.origin.x + px(240.), area.origin.y + px(140.))
    });
    visual.update(|window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Right,
                position: right_click_point,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Right,
                position: right_click_point,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    });
    render_twice(&mut visual);
    assert!(context_builds.get() >= 1);
    visual.update(|window, _| {
        let menu_origin = find(window, &[], &"menu".into()).unwrap().bounds().origin;
        assert_eq!(menu_origin, right_click_point);
    });
    // Close via a11y Collapse first.
    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&ctx_trigger_id, AccessibleAction::Collapse, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, _| {
        assert!(find(window, &[], &"menu".into()).is_none());
        assert_eq!(window.find(ctx_trigger_id.clone()).expanded(), Some(false));
    });

    // Focus trigger, then expand via a11y Expand: must anchor to trigger (not right_click_point).
    visual.update(|window, cx| {
        view.read(cx).context_focus.clone().focus(window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&ctx_trigger_id, AccessibleAction::Expand, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, _| {
        let menu_origin = find(window, &[], &"menu".into()).unwrap().bounds().origin;
        assert_ne!(
            menu_origin, right_click_point,
            "a11y Expand on context menu must anchor to trigger rather than stale right-click point"
        );
        assert_eq!(window.find(ctx_trigger_id.clone()).expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &ctx_trigger_id);
        assert!(block.contains("\"Collapse\""), "block:\n{block}");
    });

    visual.update(|window, cx| {
        trigger_recorded_a11y_action(&ctx_trigger_id, AccessibleAction::Collapse, window, cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(find(window, &[], &"menu".into()).is_none());
        assert_eq!(window.find(ctx_trigger_id.clone()).expanded(), Some(false));
        assert!(view.read(cx).context_focus.is_focused(window));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &ctx_trigger_id);
        assert!(block.contains("\"Expand\""), "block:\n{block}");
    });
}
