use std::{rc::Rc, time::Duration};

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Bounds, Div, ElementId, Entity, EntityId,
    FocusHandle, Focusable, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    Point, Role, SharedString, Size, Stateful, StatefulInteractiveElement, Styled, Task, Window,
    div, prelude::FluentBuilder,
};
use gpui_base::{
    Popover, PopoverState, Popup, Positioner, TestSupportExt,
    actions::{Cancel, Confirm},
};
use gpui_material_foundation::{OverlayMotion, ScaledOverlay, ThemeScope};
use gpui_material_theme::Direction;

use crate::menu_appearance::menu_pivot;

use super::content::menu_content;
use super::item::{Action, Change, ComposedTrigger, MenuItem};
use super::state::{MenuPresentation, PopupBounds};

const SUBMENU_HOVER_OPEN_DELAY: Duration = Duration::from_millis(150);
const SUBMENU_HOVER_CLOSE_DELAY: Duration = Duration::from_millis(250);

#[derive(Default)]
struct SubmenuHoverState {
    trigger_hovered: bool,
    popup_hovered: bool,
    timer: Option<Task<()>>,
}

fn has_open_child(bounds: &PopupBounds) -> bool {
    bounds
        .child
        .borrow()
        .as_ref()
        .is_some_and(|child| child.open.get())
}

fn schedule_submenu_close(
    hover: &Entity<SubmenuHoverState>,
    bounds: Rc<PopupBounds>,
    request: Change,
    window: &mut Window,
    cx: &mut App,
) {
    let weak = hover.downgrade();
    let executor = cx.background_executor().clone();
    let task = window.spawn(cx, async move |cx| {
        executor.timer(SUBMENU_HOVER_CLOSE_DELAY).await;
        let _ = cx.update(|window, cx| {
            let should_close = weak
                .read_with(cx, |state, _| {
                    !state.trigger_hovered && !state.popup_hovered
                })
                .unwrap_or(false);
            if should_close && bounds.open.get() && !has_open_child(&bounds) {
                request(false, window, cx);
            }
        });
    });
    hover.update(cx, |state, _| state.timer = Some(task));
}

pub(super) struct PopupHostConfig {
    pub(super) id: ElementId,
    pub(super) trigger: AnyElement,
    pub(super) composed_trigger: Option<ComposedTrigger>,
    pub(super) items: Option<Vec<MenuItem>>,
    pub(super) mouse_button: MouseButton,
    pub(super) anchor: Anchor,
    pub(super) offset: Pixels,
    pub(super) explicit_position: Option<Point<Pixels>>,
    pub(super) open: bool,
    pub(super) controlled: bool,
    pub(super) submenu: bool,
    pub(super) direction: Direction,
    pub(super) motion: Option<OverlayMotion>,
    pub(super) presentation: MenuPresentation,
    pub(super) bounds: Rc<PopupBounds>,
    pub(super) ancestor: Option<Rc<PopupBounds>>,
    pub(super) close_parent: Option<Action>,
    pub(super) request: Change,
    pub(super) view: EntityId,
    pub(super) trigger_label: Option<SharedString>,
    pub(super) trigger_accessibility_id: Option<SharedString>,
}

fn resolve_trigger_accessibility_id(
    menu_id: &ElementId,
    override_id: Option<SharedString>,
) -> SharedString {
    override_id
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| format!("{menu_id}-trigger").into())
}

fn resolve_trigger_label(label: Option<SharedString>) -> Option<SharedString> {
    label.filter(|text| !text.trim().is_empty())
}

fn expand_collapse_action(open: bool) -> AccessibleAction {
    if open {
        AccessibleAction::Collapse
    } else {
        AccessibleAction::Expand
    }
}

fn trigger_expand_collapse(
    open: bool,
    is_context: bool,
    bounds: &PopupBounds,
    request: &Change,
    window: &mut Window,
    cx: &mut App,
) {
    let requested = !open;
    if is_context && requested {
        bounds.context_position.set(None);
    }
    request(requested, window, cx);
}

fn build_trigger_container(
    menu_id: &ElementId,
    trigger_label: Option<SharedString>,
    trigger_accessibility_id: Option<SharedString>,
    open: bool,
    is_context: bool,
    bounds: Rc<PopupBounds>,
    request: Change,
) -> Stateful<Div> {
    let trigger_id: ElementId = (menu_id.clone(), "trigger").into();
    let resolved_id = resolve_trigger_accessibility_id(menu_id, trigger_accessibility_id);
    let resolved_label = resolve_trigger_label(trigger_label);
    let action_kind = expand_collapse_action(open);
    let handler: Action = Rc::new(move |window, cx| {
        trigger_expand_collapse(open, is_context, &bounds, &request, window, cx);
    });
    #[cfg(test)]
    tests::record_trigger_a11y_action(trigger_id.clone(), action_kind, handler.clone());
    div()
        .id(trigger_id)
        .role(Role::Group)
        .accessibility_id(resolved_id)
        .when_some(resolved_label, |el, label| el.aria_label(label))
        .aria_expanded(open)
        .on_a11y_action(action_kind, move |_, window, cx| handler(window, cx))
}

#[allow(clippy::too_many_arguments)]
fn build_popup_overlay(
    menu_id: ElementId,
    items: Vec<MenuItem>,
    close_level: Action,
    close_parent: Option<Action>,
    submenu: bool,
    submenu_hover: Option<(Entity<SubmenuHoverState>, Change)>,
    is_context: bool,
    controlled: bool,
    content_focus: FocusHandle,
    direction: Direction,
    bounds: Rc<PopupBounds>,
    presentation: MenuPresentation,
    motion: OverlayMotion,
    anchor: Anchor,
    explicit_position: Option<Point<Pixels>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let close: Action = {
        let close_level = close_level.clone();
        Rc::new(move |window, cx| {
            close_level(window, cx);
            if let Some(close_parent) = &close_parent {
                close_parent(window, cx);
            }
        })
    };
    let dismissal = close_level.clone();
    let escape = close_level.clone();
    let item_bounds = bounds.clone();
    let hover_bounds = bounds.clone();
    let body = window.with_id(menu_id, |window| {
        menu_content(
            items,
            close,
            submenu.then_some(close_level),
            content_focus,
            (direction, bounds.clone(), presentation, motion),
            window,
            cx,
        )
    });
    let dismiss_shell = div()
        .id("dismiss-menu")
        .opacity(motion.alpha)
        .when_some(submenu_hover, |shell, (hover_state, hover_request)| {
            shell.on_hover(move |hovered, window, cx| {
                let trigger_hovered = hover_state.update(cx, |state, _| {
                    state.popup_hovered = *hovered;
                    state.timer = None;
                    state.trigger_hovered
                });
                if !*hovered && !trigger_hovered && hover_bounds.open.get() {
                    schedule_submenu_close(
                        &hover_state,
                        hover_bounds.clone(),
                        hover_request.clone(),
                        window,
                        cx,
                    );
                }
            })
        })
        .when(is_context, |shell| {
            let escape = escape.clone();
            shell.on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    escape(window, cx);
                    cx.stop_propagation();
                }
            })
        })
        .when(!is_context && controlled, |shell| {
            shell.on_action(move |_: &Cancel, window, cx| escape(window, cx))
        })
        .on_mouse_down_out(move |event, window, cx| {
            let point = &event.position;
            let inside = if is_context {
                bounds.popup_contains(point)
                    || (event.button == MouseButton::Right && bounds.trigger.get().contains(point))
            } else {
                bounds.contains(point)
            };
            if inside {
                return;
            }
            dismissal(window, cx);
        })
        .child(body);
    let pivot = item_bounds.clone();
    let overlay = ScaledOverlay::new(dismiss_shell, motion, move |menu| {
        let anchor_bounds = explicit_position.map_or_else(
            || pivot.trigger.get(),
            |pos| Bounds::new(pos, Size::default()),
        );
        menu_pivot(menu, anchor_bounds)
    });
    let overlay = ThemeScope::inherit(overlay, window, cx);
    if let Some(position) = explicit_position {
        Positioner::corner(anchor, position)
            .on_position(move |resolved| item_bounds.popup.set(resolved.bounds))
            .occlude()
            .child(overlay)
            .into_any_element()
    } else {
        overlay
    }
}

pub(super) fn render_popup_host(
    config: PopupHostConfig,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let is_context = config.mouse_button == MouseButton::Right;
    let open = config.open;
    let controlled = config.controlled;
    let trigger_state = config.bounds.open.clone();
    let trigger: Action = {
        let request = config.request.clone();
        Rc::new(move |window, cx| {
            let displayed = if controlled {
                open
            } else {
                trigger_state.get()
            };
            request(!displayed, window, cx);
        })
    };
    let position = config.bounds.clone();
    let ancestor = config.ancestor.clone();
    let explicit_position = config.explicit_position;
    let on_position = move |resolved_bounds: Bounds<Pixels>, trigger_bounds: Bounds<Pixels>| {
        position.trigger.set(trigger_bounds);
        if explicit_position.is_none() {
            position.popup.set(resolved_bounds);
        }
        if let Some(ancestor) = &ancestor {
            *ancestor.child.borrow_mut() = Some(position.clone());
        }
    };

    if is_context {
        let content_focus = {
            let mut slot = config.bounds.context_focus.borrow_mut();
            slot.get_or_insert_with(|| cx.focus_handle()).clone()
        };
        let was_open = config.bounds.context_was_open.replace(open);
        if open && !was_open {
            *config.bounds.context_previous_focus.borrow_mut() = window.focused(cx);
            content_focus.focus(window, cx);
        } else if !open && was_open {
            let previous = config.bounds.context_previous_focus.borrow_mut().take();
            if content_focus.contains_focused(window, cx) {
                match previous {
                    Some(previous) => previous.focus(window, cx),
                    None => window.blur(cx),
                }
            }
        }
        let context_mouse_bounds = config.bounds.clone();
        let context_key_bounds = config.bounds.clone();
        let context_open_state = config.bounds.open.clone();
        let context_open: Action = {
            let request = config.request.clone();
            Rc::new(move |window, cx| request(true, window, cx))
        };
        let context_key_open = context_open.clone();
        let view = config.view;
        let content = config
            .composed_trigger
            .map_or(config.trigger, |build| build(open, trigger));
        let trigger_el = build_trigger_container(
            &config.id,
            config.trigger_label,
            config.trigger_accessibility_id,
            open,
            true,
            config.bounds.clone(),
            config.request.clone(),
        )
        .test_support()
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            cx.stop_propagation();
            context_mouse_bounds
                .context_position
                .set(Some(event.position));
            if context_open_state.get() {
                cx.notify(view);
            } else {
                context_open(window, cx);
            }
        })
        .on_key_down(move |event, window, cx| {
            if is_context_menu_key(&event.keystroke) {
                context_key_bounds.context_position.set(None);
                context_key_open(window, cx);
                cx.stop_propagation();
            }
        })
        .child(content);

        let menu_id = config.id.clone();
        let popup = Popup::new(config.id, trigger_el)
            .anchor(config.anchor)
            .offset(config.offset)
            .on_position(move |resolved, trigger| on_position(resolved.bounds, trigger));

        if open {
            let motion = config.motion.expect("open menu has motion");
            let popup_request = config.request;
            let close_level: Action = Rc::new(move |window, cx| popup_request(false, window, cx));
            let positioned = build_popup_overlay(
                menu_id,
                config.items.unwrap_or_default(),
                close_level,
                config.close_parent,
                config.submenu,
                None,
                true,
                controlled,
                content_focus.clone(),
                config.direction,
                config.bounds,
                config.presentation,
                motion,
                config.anchor,
                explicit_position,
                window,
                cx,
            );
            popup
                .content(
                    div()
                        .id("content")
                        .role(Role::Dialog)
                        .occlude()
                        .tab_group()
                        .track_focus(&content_focus)
                        .child(positioned),
                )
                .into_any_element()
        } else {
            popup.into_any_element()
        }
    } else {
        let forward = if config.direction == Direction::Rtl {
            "left"
        } else {
            "right"
        };
        let key_trigger = trigger.clone();
        let mouse_trigger = trigger.clone();
        let key_state = config.bounds.open.clone();
        let forward_request = config.request.clone();
        let hover_request = config.request.clone();
        let popup_hover_request = config.request.clone();
        let a11y_request = config.request.clone();
        let popover_request = config.request.clone();
        let popup_request = config.request;
        let menu_id = config.id.clone();
        let trigger_menu_id = config.id.clone();
        let trigger_label = config.trigger_label;
        let trigger_accessibility_id = config.trigger_accessibility_id;
        let trigger_bounds = config.bounds.clone();
        let hover_bounds = config.bounds.clone();
        let mouse_button = config.mouse_button;
        let submenu = config.submenu;
        let submenu_hover = submenu.then(|| {
            let state = window.use_keyed_state((config.id.clone(), "submenu-hover"), cx, |_, _| {
                SubmenuHoverState::default()
            });
            if !open {
                state.update(cx, |state, _| {
                    state.popup_hovered = false;
                });
            }
            state
        });
        let trigger_submenu_hover = submenu_hover.clone();
        Popover::new(config.id)
            .open(open)
            .on_open_change(move |requested, window, cx| popover_request(*requested, window, cx))
            .anchor(config.anchor)
            .offset(config.offset)
            .mouse_button(mouse_button)
            .overlay_closable(false)
            .on_position(move |resolved, trigger| on_position(resolved.bounds, trigger))
            .trigger_with(move |open, _, _| {
                let content = config
                    .composed_trigger
                    .map_or(config.trigger, |build| build(open, trigger));
                build_trigger_container(
                    &trigger_menu_id,
                    trigger_label,
                    trigger_accessibility_id,
                    open,
                    false,
                    trigger_bounds,
                    a11y_request,
                )
                .test_support()
                .when(controlled, |trigger| {
                    // Accepting the request through Popover::open applies
                    // the Base focus lifecycle only after the owner agrees.
                    trigger
                        .on_action(move |_: &Confirm, window, cx| key_trigger(window, cx))
                        .on_mouse_down(mouse_button, move |_, window, cx| {
                            cx.stop_propagation();
                            mouse_trigger(window, cx);
                        })
                })
                .when_some(trigger_submenu_hover, |trigger, hover_state| {
                    trigger.on_hover(move |hovered, window, cx| {
                        let (was_hovered, popup_hovered) = hover_state.update(cx, |state, _| {
                            let prev = state.trigger_hovered;
                            state.trigger_hovered = *hovered;
                            state.timer = None;
                            (prev, state.popup_hovered)
                        });
                        if *hovered {
                            if !hover_bounds.open.get() {
                                let weak = hover_state.downgrade();
                                let bounds = hover_bounds.clone();
                                let request = hover_request.clone();
                                let executor = cx.background_executor().clone();
                                let task = window.spawn(cx, async move |cx| {
                                    executor.timer(SUBMENU_HOVER_OPEN_DELAY).await;
                                    let _ = cx.update(|window, cx| {
                                        let still_hovered = weak
                                            .read_with(cx, |state, _| state.trigger_hovered)
                                            .unwrap_or(false);
                                        if still_hovered && !bounds.open.get() {
                                            request(true, window, cx);
                                        }
                                    });
                                });
                                hover_state.update(cx, |state, _| state.timer = Some(task));
                            }
                        } else if was_hovered && hover_bounds.open.get() && !popup_hovered {
                            schedule_submenu_close(
                                &hover_state,
                                hover_bounds.clone(),
                                hover_request.clone(),
                                window,
                                cx,
                            );
                        }
                    })
                })
                .on_key_down(move |event, window, cx| {
                    if submenu && event.keystroke.key == forward && !key_state.get() {
                        forward_request(true, window, cx);
                        cx.stop_propagation();
                    }
                })
                .child(content)
                .into_any_element()
            })
            .content(move |state, window, cx| {
                let motion = config.motion.expect("open menu has motion");
                let close_level: Action = if controlled {
                    Rc::new(move |window, cx| popup_request(false, window, cx))
                } else {
                    let own = cx.entity().downgrade();
                    Rc::new(move |window, cx| {
                        let _ = own.update(cx, |state: &mut PopoverState, cx| {
                            state.dismiss(window, cx);
                        });
                    })
                };
                build_popup_overlay(
                    menu_id,
                    config.items.unwrap_or_default(),
                    close_level,
                    config.close_parent,
                    submenu,
                    submenu_hover.map(|hover| (hover, popup_hover_request)),
                    false,
                    controlled,
                    state.focus_handle(cx),
                    config.direction,
                    config.bounds,
                    config.presentation,
                    motion,
                    config.anchor,
                    explicit_position,
                    window,
                    cx,
                )
            })
            .into_any_element()
    }
}

fn is_context_menu_key(keystroke: &gpui::Keystroke) -> bool {
    let mods = &keystroke.modifiers;
    if keystroke.key == "contextmenu" && !mods.modified() {
        return true;
    }
    keystroke.key == "f10"
        && mods.shift
        && !mods.control
        && !mods.alt
        && !mods.platform
        && !mods.function
}

#[cfg(test)]
mod tests {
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
}
