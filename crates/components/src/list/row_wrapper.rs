use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, ClickEvent, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, Keystroke, ParentElement, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, accesskit::Toggled, div, prelude::FluentBuilder,
};
use gpui_base::TestSupportExt;
use gpui_material_foundation::ThemeScope;

use crate::action::{Activate, FeedbackState, activate_feedback, feedback_target};

use super::long_press::LongPress;
use super::{Expansion, SecondaryAction, ValueChange};

pub(super) fn merge_aria_descriptions(
    primary: Option<SharedString>,
    secondary: Option<SharedString>,
) -> Option<SharedString> {
    match (
        primary.filter(|text| !text.is_empty()),
        secondary.filter(|text| !text.is_empty()),
    ) {
        (Some(a), Some(b)) if a == b => Some(a),
        (Some(a), Some(b)) => Some(format!("{a}. {b}").into()),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

pub(super) fn render_expanded_content(
    id: &ElementId,
    expansion: Option<Expansion>,
    interactive: bool,
    enabled: bool,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<Stateful<Div>> {
    expansion.and_then(|expansion| {
        let scope = window
            .use_keyed_state((id.clone(), "disclosure-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(false)
            })
            .read(cx)
            .clone();
        if !expansion.expanded && interactive && enabled && scope.contains_focused(window, cx) {
            focus.focus(window, cx);
        }
        expansion.expanded.then(|| {
            div()
                .id((id.clone(), "expanded-content"))
                .track_focus(&scope)
                .child(expansion.content)
        })
    })
}

pub(super) fn interactive_row_role(
    checked: Option<Toggled>,
    checked_role: Role,
    selectable: bool,
) -> Role {
    if checked.is_some() {
        checked_role
    } else if selectable {
        Role::ListBoxOption
    } else {
        Role::Button
    }
}

#[allow(clippy::too_many_arguments)]
fn build_interactive_row_control(
    id: &ElementId,
    label: SharedString,
    aria_description: Option<SharedString>,
    surface: Stateful<Div>,
    focus: FocusHandle,
    tab_stop: bool,
    selected: bool,
    selectable: bool,
    enabled: bool,
    dragged: bool,
    checked: Option<Toggled>,
    checked_role: Role,
    invalid: bool,
    expanded: Option<bool>,
    menu_a11y_toggle: Option<Activate>,
    ring: Hsla,
    feedback: Rc<RefCell<FeedbackState>>,
    primary: Option<Activate>,
    expanded_change: Option<ValueChange>,
    secondary_action: Option<SecondaryAction>,
    long_press: Option<Rc<LongPress>>,
    window: &Window,
    cx: &App,
) -> gpui_base::Button {
    let activate = feedback.clone();
    let secondary_label = secondary_action
        .as_ref()
        .filter(|_| enabled && !dragged)
        .map(|secondary| secondary.label.clone());
    let merged_description = merge_aria_descriptions(aria_description, secondary_label);
    let role = interactive_row_role(checked, checked_role, selectable);

    let mut control = gpui_base::Button::new((id.clone(), "activate"))
        .track_focus(&focus)
        .tab_stop(tab_stop)
        .w_full()
        .role(role)
        .accessibility_label(label)
        .when_some(merged_description, |control, description| {
            control.aria_description(description)
        })
        .disabled(!enabled)
        .selected(selected)
        .when(selectable, |control| control.aria_selected(selected))
        .when_some(checked, |control, checked| control.aria_toggled(checked))
        .when(invalid, |control| {
            control.a11y_synthetic_children(|tree| {
                tree.parent_node()
                    .set_invalid(gpui::accesskit::Invalid::True);
            })
        })
        .when_some(expanded, |control, expanded| {
            control.aria_expanded(expanded)
        })
        .border_2()
        .border_color(gpui::transparent_black())
        .rounded_md()
        .focus_visible(move |style| style.border_color(ring))
        .when(enabled && !dragged, |control| {
            feedback_target(control, feedback, true, Some(focus.clone()))
        });
    let mut wired_expand_collapse = false;
    if let Some(toggle) = menu_a11y_toggle.filter(|_| enabled && !dragged) {
        let click_focus = focus.clone();
        let click_toggle = toggle.clone();
        control = control.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            click_focus.focus(window, cx);
            click_toggle(window, cx);
        });
        if let Some(is_open) = expanded {
            let expand_focus = focus.clone();
            let action_kind = if is_open {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            };
            let expand_handler: Activate = Rc::new(move |window, cx| {
                expand_focus.focus(window, cx);
                toggle(window, cx);
            });
            #[cfg(test)]
            tests::record_row_a11y_action(id.clone(), action_kind, expand_handler.clone());
            control = control
                .on_a11y_action(action_kind, move |_, window, cx| expand_handler(window, cx));
            wired_expand_collapse = true;
        }
    } else if let Some(primary) = primary.filter(|_| enabled && !dragged) {
        let invoke = primary.clone();
        let expand_invoke = primary.clone();
        let hold = long_press.clone();
        control = control
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                invoke(window, cx)
            })
            .on_click(move |event, window, cx| {
                cx.stop_propagation();
                let native_drag = matches!(event, ClickEvent::Mouse(_)) && cx.has_active_drag();
                let allowed = !native_drag
                    && !activate.borrow().blocks_activation(event)
                    && !hold
                        .as_ref()
                        .is_some_and(|hold| hold.blocks_activation(event));
                if allowed || matches!(event, ClickEvent::Mouse(_)) {
                    activate_feedback(event, &activate, window, cx);
                }
                if allowed {
                    primary(window, cx);
                }
            });
        if let Some(is_open) = expanded
            && expanded_change.is_none()
        {
            let action_kind = if is_open {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            };
            #[cfg(test)]
            tests::record_row_a11y_action(id.clone(), action_kind, expand_invoke.clone());
            control =
                control.on_a11y_action(action_kind, move |_, window, cx| expand_invoke(window, cx));
            wired_expand_collapse = true;
        }
    }
    if !wired_expand_collapse
        && let Some((expanded, change)) = expanded
            .zip(expanded_change)
            .filter(|_| enabled && !dragged)
    {
        let change: Activate = Rc::new(ThemeScope::bind_action(
            move |window, cx| change(!expanded, window, cx),
            window,
            cx,
        ));
        let action_kind = if expanded {
            AccessibleAction::Collapse
        } else {
            AccessibleAction::Expand
        };
        #[cfg(test)]
        tests::record_row_a11y_action(id.clone(), action_kind, change.clone());
        control = control.on_a11y_action(action_kind, move |_, window, cx| change(window, cx));
    }
    if let Some((secondary, hold)) = secondary_action
        .zip(long_press)
        .filter(|_| enabled && !dragged)
    {
        let invoke = secondary.handler.clone();
        control = control
            .on_a11y_action(AccessibleAction::ShowContextMenu, move |_, window, cx| {
                invoke(window, cx)
            })
            .on_key_down(move |event, window, cx| {
                if !focus.is_focused(window) {
                    return;
                }
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    hold.cancel();
                }
                if is_long_press_shortcut(&event.keystroke) {
                    cx.stop_propagation();
                    if !event.is_held {
                        (secondary.handler)(window, cx);
                    }
                }
            });
    }
    control.child(surface)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn wrap_interactive_row(
    id: &ElementId,
    label: SharedString,
    aria_description: Option<SharedString>,
    surface: Stateful<Div>,
    focus: FocusHandle,
    tab_stop: bool,
    selected: bool,
    selectable: bool,
    enabled: bool,
    dragged: bool,
    checked: Option<Toggled>,
    checked_role: Role,
    invalid: bool,
    expanded: Option<bool>,
    menu_a11y_toggle: Option<Activate>,
    ring: Hsla,
    feedback: Rc<RefCell<FeedbackState>>,
    primary: Option<Activate>,
    expanded_change: Option<ValueChange>,
    secondary_action: Option<SecondaryAction>,
    long_press: Option<Rc<LongPress>>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    build_interactive_row_control(
        id,
        label,
        aria_description,
        surface,
        focus,
        tab_stop,
        selected,
        selectable,
        enabled,
        dragged,
        checked,
        checked_role,
        invalid,
        expanded,
        menu_a11y_toggle,
        ring,
        feedback,
        primary,
        expanded_change,
        secondary_action,
        long_press,
        window,
        cx,
    )
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn wrap_static_row(
    id: ElementId,
    label: SharedString,
    aria_description: Option<SharedString>,
    selected: bool,
    selectable: bool,
    disabled: bool,
    checked: Option<Toggled>,
    checked_role: Role,
    invalid: bool,
    expanded: Option<bool>,
    surface: Stateful<Div>,
    expanded_content: Option<Stateful<Div>>,
) -> AnyElement {
    let role = if checked.is_some() {
        checked_role
    } else {
        Role::ListItem
    };
    div()
        .id(id)
        .role(role)
        .test_support()
        .aria_label(label)
        .when(selectable, |row| row.aria_selected(selected))
        .when_some(aria_description, |row, description| {
            row.aria_description(description)
        })
        .when_some(checked, |row, checked| row.aria_toggled(checked))
        .when_some(expanded, |row, expanded| row.aria_expanded(expanded))
        .when(
            invalid || (disabled && (checked.is_some() || expanded.is_some())),
            |row| {
                row.a11y_synthetic_children(move |tree| {
                    let node = tree.parent_node();
                    if disabled && (checked.is_some() || expanded.is_some()) {
                        node.set_disabled();
                    }
                    if invalid {
                        node.set_invalid(gpui::accesskit::Invalid::True);
                    }
                })
            },
        )
        .flex()
        .flex_col()
        .w_full()
        .child(surface)
        .children(expanded_content)
        .into_any_element()
}

fn is_long_press_shortcut(keystroke: &Keystroke) -> bool {
    let modifiers = keystroke.modifiers;
    let is_shift_f10 = keystroke.key == "f10"
        && modifiers.shift
        && !modifiers.control
        && !modifiers.alt
        && !modifiers.platform;
    let is_context_menu = keystroke.key == "contextmenu" && !modifiers.modified();
    is_shift_f10 || is_context_menu
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    thread_local! {
        static ROW_A11Y_ACTIONS: RefCell<HashMap<ElementId, (AccessibleAction, Activate)>> =
            RefCell::new(HashMap::new());
    }

    pub(super) fn record_row_a11y_action(
        id: ElementId,
        action: AccessibleAction,
        handler: Activate,
    ) {
        ROW_A11Y_ACTIONS.with(|map| {
            map.borrow_mut().insert(id, (action, handler));
        });
    }

    #[test]
    fn merge_aria_descriptions_preserves_caller_and_secondary_descriptions() {
        assert_eq!(merge_aria_descriptions(None, None), None);
        assert_eq!(
            merge_aria_descriptions(Some("Current: Dark".into()), None),
            Some("Current: Dark".into())
        );
        assert_eq!(
            merge_aria_descriptions(None, Some("More actions".into())),
            Some("More actions".into())
        );
        assert_eq!(
            merge_aria_descriptions(Some("Current: Dark".into()), Some("More actions".into())),
            Some("Current: Dark. More actions".into())
        );
        assert_eq!(
            merge_aria_descriptions(Some("Same".into()), Some("Same".into())),
            Some("Same".into())
        );
        assert_eq!(
            merge_aria_descriptions(Some("".into()), Some("Only".into())),
            Some("Only".into())
        );
    }

    #[test]
    fn interactive_row_role_maps_selectable_checked_and_action_rows() {
        assert_eq!(
            interactive_row_role(None, Role::CheckBox, false),
            Role::Button
        );
        assert_eq!(
            interactive_row_role(None, Role::CheckBox, true),
            Role::ListBoxOption
        );
        assert_eq!(
            interactive_row_role(Some(Toggled::True), Role::CheckBox, true),
            Role::CheckBox
        );
        assert_eq!(
            interactive_row_role(Some(Toggled::False), Role::Switch, false),
            Role::Switch
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn menu_trigger_and_primary_expanded_rows_wire_expand_and_collapse_actions(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::Cell;

        use gpui::{
            AppContext as _, Context, Element as _, Render, RenderOnce as _, WindowOptions,
            accesskit, canvas,
        };
        use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
        use gpui_material_theme::MaterialTheme;

        struct Probe {
            menu_open: Rc<Cell<bool>>,
            primary_open: Rc<Cell<bool>>,
            menu_toggles: Rc<Cell<usize>>,
            primary_toggles: Rc<Cell<usize>>,
            menu_focus: FocusHandle,
            captured: Rc<RefCell<Option<(accesskit::Node, accesskit::Node)>>>,
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let menu_open = self.menu_open.clone();
                let primary_open = self.primary_open.clone();
                let menu_toggles = self.menu_toggles.clone();
                let primary_toggles = self.primary_toggles.clone();
                let menu_focus = self.menu_focus.clone();
                let captured = self.captured.clone();
                canvas(
                    move |_, window, cx| {
                        let inspect = |button: gpui_base::Button,
                                       window: &mut Window,
                                       cx: &mut App| {
                            let rendered = button.render(window, cx).into_element();
                            let mut node =
                                accesskit::Node::new(rendered.a11y_role().unwrap_or(Role::Unknown));
                            rendered.write_a11y_info(&mut node);
                            node
                        };
                        let mo = menu_open.clone();
                        let mt = menu_toggles.clone();
                        let menu_btn = build_interactive_row_control(
                            &ElementId::from("menu-row"),
                            "Theme".into(),
                            None,
                            div().id("menu-surface"),
                            menu_focus.clone(),
                            true,
                            false,
                            false,
                            true,
                            false,
                            None,
                            Role::CheckBox,
                            false,
                            Some(menu_open.get()),
                            Some(Rc::new(move |_, _| {
                                mo.set(!mo.get());
                                mt.set(mt.get() + 1);
                            })),
                            gpui::transparent_black(),
                            Rc::new(RefCell::new(FeedbackState::default())),
                            None,
                            None,
                            None,
                            None,
                            window,
                            cx,
                        );
                        let po = primary_open.clone();
                        let pt = primary_toggles.clone();
                        let primary_btn = build_interactive_row_control(
                            &ElementId::from("primary-row"),
                            "Details".into(),
                            None,
                            div().id("primary-surface"),
                            cx.focus_handle(),
                            true,
                            false,
                            false,
                            true,
                            false,
                            None,
                            Role::CheckBox,
                            false,
                            Some(primary_open.get()),
                            None,
                            gpui::transparent_black(),
                            Rc::new(RefCell::new(FeedbackState::default())),
                            Some(Rc::new(move |_, _| {
                                po.set(!po.get());
                                pt.set(pt.get() + 1);
                            })),
                            None,
                            None,
                            None,
                            window,
                            cx,
                        );
                        *captured.borrow_mut() = Some((
                            inspect(menu_btn, window, cx),
                            inspect(primary_btn, window, cx),
                        ));
                    },
                    |_, _, _, _| {},
                )
            }
        }

        let menu_open = Rc::new(Cell::new(false));
        let primary_open = Rc::new(Cell::new(false));
        let menu_toggles = Rc::new(Cell::new(0));
        let primary_toggles = Rc::new(Cell::new(0));
        let captured = Rc::new(RefCell::new(None));
        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let mo = menu_open.clone();
        let po = primary_open.clone();
        let mt = menu_toggles.clone();
        let pt = primary_toggles.clone();
        let cap = captured.clone();
        let (handle, view) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
            cx.new(|cx| Probe {
                menu_open: mo,
                primary_open: po,
                menu_toggles: mt,
                primary_toggles: pt,
                menu_focus: cx.focus_handle(),
                captured: cap,
            })
        });

        let invoke_recorded =
            |id: &'static str, expected: AccessibleAction, window: &mut Window, cx: &mut App| {
                let (action, handler) = ROW_A11Y_ACTIONS.with(|map| {
                    map.borrow()
                        .get(&ElementId::from(id))
                        .cloned()
                        .unwrap_or_else(|| panic!("missing recorded a11y action for {id}"))
                });
                assert_eq!(action, expected);
                handler(window, cx);
            };

        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
            let (menu_node, primary_node) = captured.borrow_mut().take().unwrap();
            assert_eq!(menu_node.is_expanded(), Some(false));
            assert!(menu_node.supports_action(accesskit::Action::Expand));
            assert!(!menu_node.supports_action(accesskit::Action::Collapse));
            assert_eq!(primary_node.is_expanded(), Some(false));
            assert!(primary_node.supports_action(accesskit::Action::Expand));
            assert!(!primary_node.supports_action(accesskit::Action::Collapse));

            invoke_recorded("menu-row", AccessibleAction::Expand, window, cx);
            assert!(menu_open.get());
            assert_eq!(menu_toggles.get(), 1);
            assert!(view.read(cx).menu_focus.is_focused(window));

            invoke_recorded("primary-row", AccessibleAction::Expand, window, cx);
            assert!(primary_open.get());
            assert_eq!(primary_toggles.get(), 1);

            window.refresh();
            window.draw(cx).clear(cx);
            let (menu_node, primary_node) = captured.borrow_mut().take().unwrap();
            assert_eq!(menu_node.is_expanded(), Some(true));
            assert!(menu_node.supports_action(accesskit::Action::Collapse));
            assert!(!menu_node.supports_action(accesskit::Action::Expand));
            assert_eq!(primary_node.is_expanded(), Some(true));
            assert!(primary_node.supports_action(accesskit::Action::Collapse));
            assert!(!primary_node.supports_action(accesskit::Action::Expand));

            invoke_recorded("menu-row", AccessibleAction::Collapse, window, cx);
            assert!(!menu_open.get());
            assert_eq!(menu_toggles.get(), 2);

            invoke_recorded("primary-row", AccessibleAction::Collapse, window, cx);
            assert!(!primary_open.get());
            assert_eq!(primary_toggles.get(), 2);
        })
        .unwrap();
    }
}
