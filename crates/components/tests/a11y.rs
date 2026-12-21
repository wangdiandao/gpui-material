#![cfg(all(feature = "full", feature = "test-support"))]

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

use std::time::Duration;

use gpui::{
    AnyWindowHandle, AppContext, Context, ElementId, Entity, FocusHandle, IntoElement,
    ParentElement, Render, Role, Styled, TestAppContext, VisualTestContext, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use gpui_base::test_support::find;
use gpui_material_components::{
    AdaptivePane, AdaptivePaneLayout, AdaptivePaneState, AppBar, AppBarItem, AppBarRow, Badge,
    BottomSheetState, BottomSheetValue, BreadcrumbItem, Breadcrumbs, Button, Card, ChoiceOption,
    ChoiceTile, Dialog, DialogState, DropdownOption, EmptyView, ExposedDropdown,
    ExposedDropdownState, Icon, IconName, List, ListItem, Menu, MenuItem, NavigationDrawer,
    NavigationDrawerMode, NavigationItem, NavigationItems, PaneDestination, PaneRole, Popover,
    PopoverState, SemanticTone, Sheet, SheetEdge, SheetMode, Snackbar, SnackbarHost, SplitPane,
    SplitPaneState, TabVariant, Tabs, Text, TextField, TextFieldState, Tooltip, TooltipState,
};
use gpui_material_foundation::{
    MaterialRoot,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_material_theme::{LogicalEdges, MaterialTheme};

fn open_test_window<V: Render + 'static>(
    cx: &mut TestAppContext,
    reduce_motion: bool,
    build: impl FnOnce(&mut Window, &mut gpui::App) -> Entity<V> + 'static,
) -> AnyWindowHandle {
    open_test_window_with_view(cx, reduce_motion, build).0
}

fn open_test_window_with_view<V: Render + 'static>(
    cx: &mut TestAppContext,
    reduce_motion: bool,
    build: impl FnOnce(&mut Window, &mut gpui::App) -> Entity<V> + 'static,
) -> (AnyWindowHandle, Entity<V>) {
    use gpui_material_foundation::test::TestAppContextExt as _;

    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(reduce_motion);
    });
    let (handle, view) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(gpui::Bounds {
                origin: gpui::Point::default(),
                size: size(px(800.), px(600.)),
            })),
            ..Default::default()
        },
        build,
    );
    (handle, view)
}

fn assert_all_labels_have_non_blank_value(window: &Window) {
    let hidden_field_label = ElementId::from("label-text");
    for node in window.find_all_by_role(Role::Label) {
        if node.path().last() == Some(&hidden_field_label) {
            // TextField's floating label intentionally calls set_hidden() on its a11y node.
            continue;
        }
        let value = node
            .value()
            .unwrap_or_else(|| panic!("Role::Label at {:?} must expose aria_value", node.path()));
        assert!(
            !value.trim().is_empty(),
            "Role::Label at {:?} must not expose blank value {:?}",
            node.path(),
            value
        );
    }
}

#[gpui::test]
fn static_label_components_populate_aria_value_and_skip_blank_strings(cx: &mut TestAppContext) {
    struct StaticLabelsHost;

    impl Render for StaticLabelsHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .child(Badge::standalone_label("3").accessible_label("badge-active", "3 unread"))
                .child(Badge::standalone_label(" ").accessible_label("badge-blank", "   "))
                .child(Breadcrumbs::new(
                    "crumbs",
                    [
                        BreadcrumbItem::new("root", "Workspace"),
                        BreadcrumbItem::new("leaf", "Settings"),
                    ],
                ))
                .child(Text::body_medium("Visible text").id("text-visible"))
                .child(Text::body_medium("   ").id("text-blank"))
                .child(
                    EmptyView::new("empty-populated", "No messages")
                        .supporting("Check back later."),
                )
                .child(EmptyView::new("empty-blank", "   ").supporting(" \t "))
                .child(AppBar::new("main-bar", "Projects").subtitle("12 active"))
                .child(AppBar::new("blank-bar", "   ").subtitle("   "))
        }
    }

    let handle = open_test_window(cx, true, |_, cx| cx.new(|_| StaticLabelsHost));
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        assert_all_labels_have_non_blank_value(window);

        let badge = window.find("badge-active");
        assert_eq!(badge.role(), Some(Role::Label));
        assert_eq!(badge.value(), Some("3 unread"));
        assert_eq!(badge.label(), Some("3 unread"));
        assert_eq!(window.find("badge-blank").role(), None);

        let crumb_leaf = window.find(ElementId::from((ElementId::from("crumbs"), "leaf")));
        assert_eq!(crumb_leaf.role(), Some(Role::Label));
        assert_eq!(crumb_leaf.value(), Some("Settings, current page"));
        assert_eq!(crumb_leaf.label(), Some("Settings, current page"));

        let visible_text = window.find("text-visible");
        assert_eq!(visible_text.role(), Some(Role::Label));
        assert_eq!(visible_text.value(), Some("Visible text"));
        assert_eq!(visible_text.label(), Some("Visible text"));
        assert_eq!(window.find("text-blank").role(), None);

        let empty_title = window.find(ElementId::from((
            ElementId::from("empty-populated"),
            "title",
        )));
        assert_eq!(empty_title.role(), Some(Role::Label));
        assert_eq!(empty_title.value(), Some("No messages"));
        let empty_supporting = window.find(ElementId::from((
            ElementId::from("empty-populated"),
            "supporting",
        )));
        assert_eq!(empty_supporting.role(), Some(Role::Label));
        assert_eq!(empty_supporting.value(), Some("Check back later."));
        assert_eq!(
            window
                .find(ElementId::from((ElementId::from("empty-blank"), "title")))
                .role(),
            None
        );
        assert_eq!(
            window
                .find(ElementId::from((
                    ElementId::from("empty-blank"),
                    "supporting",
                )))
                .role(),
            None
        );

        let bar_title = window.find(ElementId::from((ElementId::from("main-bar"), "title")));
        assert_eq!(bar_title.role(), Some(Role::Label));
        assert_eq!(bar_title.value(), Some("Projects"));
        assert_eq!(bar_title.label(), Some("Projects"));
        let bar_subtitle = window.find(ElementId::from((ElementId::from("main-bar"), "subtitle")));
        assert_eq!(bar_subtitle.role(), Some(Role::Label));
        assert_eq!(bar_subtitle.value(), Some("12 active"));
        assert_eq!(bar_subtitle.label(), Some("12 active"));

        assert_eq!(
            window
                .find(ElementId::from((ElementId::from("blank-bar"), "title")))
                .role(),
            None
        );
        assert_eq!(
            window
                .find(ElementId::from((ElementId::from("blank-bar"), "subtitle")))
                .role(),
            None
        );
    })
    .unwrap();
}

#[gpui::test]
fn dialog_menu_dropdown_and_tooltip_expose_label_values(cx: &mut TestAppContext) {
    struct OverlaysHost {
        dialog_state: Entity<DialogState>,
        blank_dialog_state: Entity<DialogState>,
        menu_open: bool,
        dropdown_state: Entity<ExposedDropdownState>,
        dropdown_open: bool,
        tooltip_state: Entity<TooltipState>,
        blank_tooltip_state: Entity<TooltipState>,
    }

    impl Render for OverlaysHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    Dialog::new("confirm-dialog", &self.dialog_state, "Delete file")
                        .description("This cannot be undone."),
                )
                .child(
                    Dialog::new("blank-dialog", &self.blank_dialog_state, "Blank desc")
                        .description("   "),
                )
                .child(
                    Menu::new(
                        "actions-menu",
                        Button::new("menu-trigger", "Open menu"),
                        [
                            MenuItem::group("menu-heading", "Section A"),
                            MenuItem::group("menu-blank-heading", "   "),
                            MenuItem::new("menu-item", "Rename"),
                        ],
                    )
                    .open(self.menu_open),
                )
                .child(
                    ExposedDropdown::new(
                        "empty-dropdown",
                        "Country",
                        &self.dropdown_state,
                        Vec::<DropdownOption>::new(),
                    )
                    .open(self.dropdown_open),
                )
                .child(
                    Tooltip::rich(
                        "rich-tip",
                        Button::new("rich-tip-trigger", "Palette"),
                        "Command Palette",
                        "Run any workspace action.",
                    )
                    .shortcut("Shift+P")
                    .persistent(&self.tooltip_state),
                )
                .child(
                    Tooltip::rich(
                        "blank-tip",
                        Button::new("blank-tip-trigger", "Blank"),
                        "   ",
                        "Body only",
                    )
                    .shortcut("   ")
                    .persistent(&self.blank_tooltip_state),
                )
        }
    }

    let (dialog_state, blank_dialog_state, tooltip_state, blank_tooltip_state) = cx.update(|cx| {
        (
            cx.new(DialogState::new),
            cx.new(DialogState::new),
            cx.new(|_| TooltipState::new()),
            cx.new(|_| TooltipState::new()),
        )
    });
    let ds = dialog_state.clone();
    let bds = blank_dialog_state.clone();
    let ts = tooltip_state.clone();
    let bts = blank_tooltip_state.clone();
    let (handle, host_entity) = open_test_window_with_view(cx, true, move |window, cx| {
        let dropdown_state = cx.new(|cx| ExposedDropdownState::new("", false, window, cx));
        cx.new(|cx| {
            cx.observe(&ds, |_, _, cx| cx.notify()).detach();
            cx.observe(&bds, |_, _, cx| cx.notify()).detach();
            cx.observe(&dropdown_state, |_, _, cx| cx.notify()).detach();
            cx.observe(&ts, |_, _, cx| cx.notify()).detach();
            cx.observe(&bts, |_, _, cx| cx.notify()).detach();
            OverlaysHost {
                dialog_state: ds,
                blank_dialog_state: bds,
                menu_open: false,
                dropdown_state,
                dropdown_open: false,
                tooltip_state: ts,
                blank_tooltip_state: bts,
            }
        })
    });

    // Dialog non-blank description
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        dialog_state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);
        assert_all_labels_have_non_blank_value(window);

        let desc = window.find("description");
        assert_eq!(desc.role(), Some(Role::Label));
        assert_eq!(desc.value(), Some("This cannot be undone."));
        assert_eq!(desc.label(), Some("This cannot be undone."));
        dialog_state.update(cx, |s, cx| s.close(window, cx));
        window.render_frame(cx);
    })
    .unwrap();

    // Dialog blank description emits no Role::Label
    cx.update_window(handle, |_, window, cx| {
        blank_dialog_state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);
        assert_all_labels_have_non_blank_value(window);
        assert_eq!(window.find("description").role(), None);
        blank_dialog_state.update(cx, |s, cx| s.close(window, cx));
        window.render_frame(cx);
    })
    .unwrap();

    // Menu headings (non-blank vs blank)
    cx.update_window(handle, |_, window, cx| {
        host_entity.update(cx, |host, cx| {
            host.menu_open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_all_labels_have_non_blank_value(window);

        let heading = window.find("menu-heading");
        assert_eq!(heading.role(), Some(Role::Label));
        assert_eq!(heading.value(), Some("Section A"));
        assert_eq!(heading.label(), Some("Section A"));
        assert_eq!(window.find("menu-blank-heading").role(), None);

        host_entity.update(cx, |host, cx| {
            host.menu_open = false;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();

    // ExposedDropdown empty state
    cx.update_window(handle, |_, window, cx| {
        host_entity.update(cx, |host, cx| {
            host.dropdown_open = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_all_labels_have_non_blank_value(window);

        let empty = window.find(ElementId::from((
            ElementId::from("empty-dropdown"),
            "empty-options",
        )));
        assert_eq!(empty.role(), Some(Role::Label));
        assert!(empty.value().is_some_and(|v| !v.trim().is_empty()));
        assert_eq!(empty.label(), empty.value());

        host_entity.update(cx, |host, cx| {
            host.dropdown_open = false;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();

    // Tooltip rich title + shortcut pill (non-blank vs blank)
    cx.update_window(handle, |_, window, cx| {
        tooltip_state.update(cx, |s, cx| s.show(cx));
        window.render_frame(cx);
        assert_all_labels_have_non_blank_value(window);

        let tip = window.find("tooltip");
        assert_eq!(tip.role(), Some(Role::Tooltip));
        assert_eq!(tip.label(), Some("Run any workspace action."));

        let title = find(window, tip.path(), &"tooltip-title".into()).unwrap();
        assert_eq!(title.role(), Some(Role::Label));
        assert_eq!(title.value(), Some("Command Palette"));
        assert_eq!(title.label(), Some("Command Palette"));

        let shortcut = find(window, tip.path(), &"tooltip-shortcut".into()).unwrap();
        assert_eq!(shortcut.role(), Some(Role::Label));
        assert_eq!(shortcut.value(), Some("Shift+P"));
        assert_eq!(shortcut.label(), Some("Shift+P"));

        tooltip_state.update(cx, |s, cx| s.dismiss(cx));
        window.render_frame(cx);

        blank_tooltip_state.update(cx, |s, cx| s.show(cx));
        window.render_frame(cx);
        assert_all_labels_have_non_blank_value(window);

        let tip = window.find("tooltip");
        assert_eq!(
            find(window, tip.path(), &"tooltip-title".into())
                .unwrap()
                .role(),
            None
        );
        assert_eq!(
            find(window, tip.path(), &"tooltip-shortcut".into())
                .unwrap()
                .role(),
            None
        );
        blank_tooltip_state.update(cx, |s, cx| s.dismiss(cx));
        window.render_frame(cx);
    })
    .unwrap();
}

#[gpui::test]
fn sheet_handle_and_app_bar_custom_item_expose_focus_roles(cx: &mut TestAppContext) {
    struct FocusRolesHost {
        modal_state: Entity<DialogState>,
        standard_state: Entity<DialogState>,
        expandable_state: Entity<DialogState>,
        standard_open: bool,
    }

    impl Render for FocusRolesHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(div().w(px(300.)).flex().child(AppBarRow::new(
                    "custom-row",
                    [AppBarItem::custom(
                        "custom-slot",
                        Button::new("custom-btn", "Export"),
                        |_| MenuItem::new("export-menu", "Export"),
                    )],
                )))
                .child(
                    Sheet::new(
                        "expandable-sheet",
                        &self.expandable_state,
                        "Notes",
                        div().child("Body"),
                    )
                    .handle_label("Resize notes")
                    .expandable(false, |_, _, _| {}),
                )
                .child(
                    Sheet::new(
                        "std-exiting-sheet",
                        &self.standard_state,
                        "Inspector",
                        div().child("Details"),
                    )
                    .edge(SheetEdge::End)
                    .mode(SheetMode::Standard)
                    .extent(px(240.))
                    .open(self.standard_open),
                )
                .child(
                    Sheet::new(
                        "modal-sheet",
                        &self.modal_state,
                        "Modal inspector",
                        div().child("Modal body"),
                    )
                    .edge(SheetEdge::End)
                    .mode(SheetMode::Modal)
                    .extent(px(280.)),
                )
        }
    }

    let (modal_state, standard_state, expandable_state) = cx.update(|cx| {
        (
            cx.new(DialogState::new),
            cx.new(DialogState::new),
            cx.new(DialogState::new),
        )
    });
    let ms = modal_state.clone();
    let ss = standard_state.clone();
    let es = expandable_state.clone();
    let (handle, host_entity) = open_test_window_with_view(cx, false, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&ms, |_, _, cx| cx.notify()).detach();
            FocusRolesHost {
                modal_state: ms,
                standard_state: ss,
                expandable_state: es,
                standard_open: true,
            }
        })
    });

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        // #13: AppBarRow custom item wrapper has Role::Group
        let custom_wrapper = window.find(ElementId::from((
            ElementId::from("custom-row"),
            "custom-slot",
        )));
        assert_eq!(custom_wrapper.role(), Some(Role::Group));

        // #12: Expandable bottom sheet drag handle has Role::Button + label
        let drag_handle = window.find("drag-handle");
        assert_eq!(drag_handle.role(), Some(Role::Button));
        assert_eq!(drag_handle.label(), Some("Resize notes"));

        // #10: Modal Sheet tracks focus on its Role::Dialog panel (not roleless sheet-host)
        modal_state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);
        let dialogs = window.find_all_by_role(Role::Dialog);
        assert_eq!(dialogs.len(), 1);
        let sheet = window.find("modal-sheet");
        assert_eq!(sheet.role(), Some(Role::Dialog));
        assert_eq!(sheet.label(), Some("Modal inspector"));
        assert_eq!(sheet.focused(), Some(true));
        assert_eq!(window.find("sheet-host").focused(), None);

        modal_state.update(cx, |s, cx| s.close(window, cx));
        window.render_frame(cx);
    })
    .unwrap();

    // #11: Standard Sheet keeps Role::Group during exit animation so set_hidden() runs
    cx.executor().advance_clock(Duration::from_millis(450));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("std-exiting-sheet").role(), Some(Role::Group));
        host_entity.update(cx, |host, cx| {
            host.standard_open = false;
            cx.notify();
        });
        window.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(60));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let exiting = window.find("std-exiting-sheet");
        assert_eq!(exiting.role(), Some(Role::Group));
    })
    .unwrap();
}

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

#[gpui::test]
fn list_item_expand_collapse_and_sibling_disclosure_focus_isolation(cx: &mut TestAppContext) {
    struct ListA11yHost {
        choice_state: Entity<DialogState>,
        row_a_open: bool,
        row_b_open: bool,
        row_a_focus: FocusHandle,
        row_b_focus: FocusHandle,
        child_a_focus: FocusHandle,
        child_b_focus: FocusHandle,
    }

    impl Render for ListA11yHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = cx.entity();
            let toggle_a = entity.clone();
            let toggle_b = entity;
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .child(
                    ChoiceTile::new(
                        "theme-choice",
                        "Theme",
                        [
                            ChoiceOption::new("light", "Light"),
                            ChoiceOption::new("dark", "Dark"),
                        ],
                        "light",
                    )
                    .menu_state(&self.choice_state),
                )
                .child(
                    List::new("expandable-list")
                        .item(
                            ListItem::new("row-a", "Section A")
                                .track_focus(&self.row_a_focus)
                                .expanded_content(
                                    self.row_a_open,
                                    Button::new("child-a", "Action A")
                                        .track_focus(&self.child_a_focus),
                                )
                                .on_expanded_change(move |next, _, cx| {
                                    toggle_a.update(cx, |host, cx| {
                                        host.row_a_open = next;
                                        cx.notify();
                                    });
                                }),
                        )
                        .item(
                            ListItem::new("row-b", "Section B")
                                .track_focus(&self.row_b_focus)
                                .expanded_content(
                                    self.row_b_open,
                                    Button::new("child-b", "Action B")
                                        .track_focus(&self.child_b_focus),
                                )
                                .on_activate(move |_, cx| {
                                    toggle_b.update(cx, |host, cx| {
                                        host.row_b_open = !host.row_b_open;
                                        cx.notify();
                                    });
                                }),
                        ),
                )
        }
    }

    let choice_state = cx.update(|cx| cx.new(DialogState::new));
    let cs = choice_state.clone();
    let (handle, host) = open_test_window_with_view(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&cs, |_, _, cx| cx.notify()).detach();
            ListA11yHost {
                choice_state: cs,
                row_a_open: true,
                row_b_open: true,
                row_a_focus: cx.focus_handle(),
                row_b_focus: cx.focus_handle(),
                child_a_focus: cx.focus_handle(),
                child_b_focus: cx.focus_handle(),
            }
        })
    });

    let mut visual = VisualTestContext::from_window(handle, cx);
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

    let choice_activate = ElementId::from((ElementId::from("theme-choice"), "activate"));
    let row_b_activate = ElementId::from((ElementId::from("row-b"), "activate"));

    // ChoiceTile closed -> Expand; row-b expanded with primary only -> Collapse.
    visual.update(|window, _| {
        let tree = window
            .debug_a11y_tree_json()
            .expect("a11y tree available after activation");
        let choice_block = node_block_for_element_id(&tree, &choice_activate);
        assert!(
            choice_block.contains("\"expanded\": false"),
            "block:\n{choice_block}"
        );
        assert!(
            choice_block.contains("\"Expand\""),
            "block:\n{choice_block}"
        );
        assert!(
            !choice_block.contains("\"Collapse\""),
            "block:\n{choice_block}"
        );

        let row_b_block = node_block_for_element_id(&tree, &row_b_activate);
        assert!(
            row_b_block.contains("\"expanded\": true"),
            "block:\n{row_b_block}"
        );
        assert!(
            row_b_block.contains("\"Collapse\""),
            "block:\n{row_b_block}"
        );
        assert!(!row_b_block.contains("\"Expand\""), "block:\n{row_b_block}");
    });

    // Opening ChoiceTile switches its ListItem::menu_trigger action to Collapse.
    visual.update(|window, cx| {
        choice_state.update(cx, |s, cx| s.open(window, cx));
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        let tree = window.debug_a11y_tree_json().unwrap();
        let choice_block = node_block_for_element_id(&tree, &choice_activate);
        assert!(
            choice_block.contains("\"expanded\": true"),
            "block:\n{choice_block}"
        );
        assert!(
            choice_block.contains("\"Collapse\""),
            "block:\n{choice_block}"
        );
        assert!(
            !choice_block.contains("\"Expand\""),
            "block:\n{choice_block}"
        );
        choice_state.update(cx, |s, cx| s.close(window, cx));
    });
    render_twice(&mut visual);

    // Sibling disclosure focus handles are independent: focusing child-b and collapsing row-a
    // keeps focus on child-b; collapsing row-b returns focus to row-b.
    visual.update(|window, cx| {
        host.read(cx).child_b_focus.clone().focus(window, cx);
        window.render_frame(cx);
        assert!(host.read(cx).child_b_focus.is_focused(window));

        host.update(cx, |h, cx| {
            h.row_a_open = false;
            cx.notify();
        });
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(
            host.read(cx).child_b_focus.is_focused(window),
            "collapsing sibling row-a must not steal focus from row-b's disclosure content"
        );
        assert!(!host.read(cx).row_a_focus.is_focused(window));

        host.update(cx, |h, cx| {
            h.row_b_open = false;
            cx.notify();
        });
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(
            host.read(cx).row_b_focus.is_focused(window),
            "collapsing row-b restores focus to row-b"
        );
        let tree = window.debug_a11y_tree_json().unwrap();
        let row_b_block = node_block_for_element_id(&tree, &row_b_activate);
        assert!(
            row_b_block.contains("\"expanded\": false"),
            "block:\n{row_b_block}"
        );
        assert!(row_b_block.contains("\"Expand\""), "block:\n{row_b_block}");
    });
}

#[gpui::test]
fn bottom_handle_localized_label_and_sheet_expand_collapse_a11y(cx: &mut TestAppContext) {
    struct SheetA11yHost {
        retained_state: Entity<BottomSheetState>,
        expandable_state: Entity<DialogState>,
        expanded: bool,
    }

    impl Render for SheetA11yHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.entity();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    Sheet::bottom(
                        "localized-sheet",
                        &self.retained_state,
                        "Filters",
                        div().child("Filter body"),
                    )
                    .mode(SheetMode::Standard)
                    .show_handle(false)
                    .handle_label("调整面板高度"),
                )
                .child(
                    Sheet::new(
                        "expandable-a11y-sheet",
                        &self.expandable_state,
                        "Notes",
                        div().child("Notes body"),
                    )
                    .handle_label("Resize notes")
                    .expandable(self.expanded, move |next, _, cx| {
                        owner.update(cx, |host, cx| {
                            host.expanded = next;
                            cx.notify();
                        });
                    }),
                )
        }
    }

    let (retained_state, expandable_state) = cx.update(|cx| {
        (
            cx.new(|cx| {
                BottomSheetState::new(BottomSheetValue::PartiallyExpanded, cx).enabled_values([
                    BottomSheetValue::PartiallyExpanded,
                    BottomSheetValue::Expanded,
                ])
            }),
            cx.new(DialogState::new),
        )
    });
    let rs = retained_state.clone();
    let es = expandable_state.clone();
    let (handle, host) = open_test_window_with_view(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&rs, |_, _, cx| cx.notify()).detach();
            cx.observe(&es, |_, _, cx| cx.notify()).detach();
            SheetA11yHost {
                retained_state: rs,
                expandable_state: es,
                expanded: false,
            }
        })
    });

    let mut visual = VisualTestContext::from_window(handle, cx);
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

    // Localized visible label when show_handle(false), plus aria_expanded + Expand on both
    // expandable drag-handle and header expand button.
    visual.update(|window, _| {
        let visible_label = window.find("sheet-height-label");
        assert_eq!(visible_label.value(), Some("调整面板高度"));
        assert_eq!(visible_label.label(), Some("调整面板高度"));

        let resize = window.find("bottom-sheet-resize");
        assert_eq!(resize.role(), Some(Role::Button));
        assert_eq!(resize.label(), Some("调整面板高度"));

        let drag = window.find("drag-handle");
        assert_eq!(drag.role(), Some(Role::Button));
        assert_eq!(drag.expanded(), Some(false));

        let expand_btn = window.find("expand");
        assert_eq!(expand_btn.role(), Some(Role::Button));
        assert_eq!(expand_btn.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().unwrap();
        let drag_block = node_block_for_element_id(&tree, &ElementId::from("drag-handle"));
        assert!(
            drag_block.contains("\"expanded\": false"),
            "block:\n{drag_block}"
        );
        assert!(drag_block.contains("\"Expand\""), "block:\n{drag_block}");
        assert!(!drag_block.contains("\"Collapse\""), "block:\n{drag_block}");

        let expand_block = node_block_for_element_id(&tree, &ElementId::from("expand"));
        assert!(
            expand_block.contains("\"expanded\": false"),
            "block:\n{expand_block}"
        );
        assert!(
            expand_block.contains("\"Expand\""),
            "block:\n{expand_block}"
        );
        assert!(
            !expand_block.contains("\"Collapse\""),
            "block:\n{expand_block}"
        );
    });

    // Clicking drag-handle toggles expanded -> true and updates both nodes to Collapse.
    visual.update(|window, cx| {
        window.click("drag-handle", cx);
    });
    render_twice(&mut visual);
    visual.update(|window, cx| {
        assert!(host.read(cx).expanded);
        assert_eq!(window.find("drag-handle").expanded(), Some(true));
        assert_eq!(window.find("expand").expanded(), Some(true));

        let tree = window.debug_a11y_tree_json().unwrap();
        let drag_block = node_block_for_element_id(&tree, &ElementId::from("drag-handle"));
        assert!(drag_block.contains("\"Collapse\""), "block:\n{drag_block}");
        assert!(!drag_block.contains("\"Expand\""), "block:\n{drag_block}");

        let expand_block = node_block_for_element_id(&tree, &ElementId::from("expand"));
        assert!(
            expand_block.contains("\"Collapse\""),
            "block:\n{expand_block}"
        );
        assert!(
            !expand_block.contains("\"Expand\""),
            "block:\n{expand_block}"
        );
    });
}

#[gpui::test]
fn persistent_tooltip_exposes_expand_collapse_while_transient_omits_group(cx: &mut TestAppContext) {
    struct TooltipA11yHost {
        persistent_state: Entity<TooltipState>,
    }

    impl Render for TooltipA11yHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .gap_6()
                .p_6()
                .child(Tooltip::plain(
                    "transient-tip",
                    Button::new("transient-btn", "Hover help"),
                    "Plain hint",
                ))
                .child(
                    Tooltip::rich(
                        "persist-tip",
                        Button::new("persist-btn", "More info"),
                        "Details",
                        "Persistent body",
                    )
                    .persistent(&self.persistent_state),
                )
        }
    }

    let persistent_state = cx.update(|cx| cx.new(|_| TooltipState::new()));
    let ps = persistent_state.clone();
    let (handle, _) = open_test_window_with_view(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&ps, |_, _, cx| cx.notify()).detach();
            TooltipA11yHost {
                persistent_state: ps,
            }
        })
    });

    let mut visual = VisualTestContext::from_window(handle, cx);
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

    let persist_trigger_id = ElementId::from((ElementId::from("persist-tip"), "trigger"));
    let transient_trigger_id = ElementId::from((ElementId::from("transient-tip"), "trigger"));

    visual.update(|window, cx| {
        assert!(window.try_find(transient_trigger_id).is_none());
        let trigger = window.find(persist_trigger_id.clone());
        assert_eq!(trigger.role(), Some(Role::Group));
        assert_eq!(trigger.label(), Some("Details"));
        assert_eq!(trigger.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(
            !tree.contains("\"tooltip-trigger\""),
            "transient tooltip must not emit an outer Role::Group container"
        );
        let block = node_block_for_element_id(&tree, &persist_trigger_id);
        assert!(block.contains("\"Click\""), "block:\n{block}");
        assert!(block.contains("\"Expand\""), "block:\n{block}");
        assert!(!block.contains("\"Collapse\""), "block:\n{block}");

        persistent_state.update(cx, |s, cx| s.show(cx));
    });
    render_twice(&mut visual);

    visual.update(|window, _| {
        let trigger = window.find(persist_trigger_id.clone());
        assert_eq!(trigger.expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &persist_trigger_id);
        assert!(block.contains("\"Click\""), "block:\n{block}");
        assert!(block.contains("\"Collapse\""), "block:\n{block}");
        assert!(!block.contains("\"Expand\""), "block:\n{block}");
    });
}

#[gpui::test]
fn sheet_dialog_card_multipane_and_app_bar_guard_blank_labels(cx: &mut TestAppContext) {
    struct BlankGuardsHost {
        blank_sheet_state: Entity<DialogState>,
        blank_dialog_state: Entity<DialogState>,
        pane_state: Entity<AdaptivePaneState>,
    }

    impl Render for BlankGuardsHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div().w(px(300.)).flex().child(AppBarRow::new(
                        "guard-row",
                        [
                            AppBarItem::custom(
                                "named-slot",
                                Button::new("named-slot-btn", "Filter"),
                                |_| MenuItem::new("m1", "Filter"),
                            )
                            .accessible_label("Filter tools"),
                            AppBarItem::custom(
                                "blank-slot",
                                Button::new("blank-slot-btn", "Sort"),
                                |_| MenuItem::new("m2", "Sort"),
                            )
                            .accessible_label("   "),
                        ],
                    )),
                )
                .child(
                    Card::outlined("static-named")
                        .accessible_label("Summary")
                        .child("Body"),
                )
                .child(
                    Card::outlined("static-blank")
                        .accessible_label("   ")
                        .child("Body"),
                )
                .child(
                    Card::filled("action-blank")
                        .accessible_label(" \t ")
                        .on_activate(|_, _| {})
                        .child("Action"),
                )
                .child(
                    Sheet::new(
                        "blank-title-sheet",
                        &self.blank_sheet_state,
                        "   ",
                        div().child("Sheet content"),
                    )
                    .mode(SheetMode::Standard),
                )
                .child(
                    Dialog::new("blank-title-dialog", &self.blank_dialog_state, "   ")
                        .confirm("OK", |_, _| true),
                )
                .child(
                    AdaptivePaneLayout::new("panes", size(px(1200.), px(200.)), &self.pane_state)
                        .pane(
                            PaneRole::Primary,
                            AdaptivePane::new("pane-named", div().child("List"))
                                .accessible_label("Messages"),
                        )
                        .pane(
                            PaneRole::Secondary,
                            AdaptivePane::new("pane-blank", div().child("Detail"))
                                .accessible_label("   "),
                        ),
                )
        }
    }

    let (blank_sheet_state, blank_dialog_state, pane_state) = cx.update(|cx| {
        (
            cx.new(DialogState::new),
            cx.new(DialogState::new),
            cx.new(|_| AdaptivePaneState::new(PaneDestination::new(PaneRole::Primary))),
        )
    });
    let bs = blank_sheet_state.clone();
    let bd = blank_dialog_state.clone();
    let ps = pane_state.clone();
    let handle = open_test_window(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&bd, |_, _, cx| cx.notify()).detach();
            BlankGuardsHost {
                blank_sheet_state: bs,
                blank_dialog_state: bd,
                pane_state: ps,
            }
        })
    });

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        blank_dialog_state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        let named_slot = window.find(ElementId::from((
            ElementId::from("guard-row"),
            "named-slot",
        )));
        assert_eq!(named_slot.role(), Some(Role::Group));
        assert_eq!(named_slot.label(), Some("Filter tools"));

        let blank_slot = window.find(ElementId::from((
            ElementId::from("guard-row"),
            "blank-slot",
        )));
        assert_eq!(blank_slot.role(), Some(Role::Group));
        assert_eq!(blank_slot.label(), None);

        assert_eq!(window.find("static-named").label(), Some("Summary"));
        assert_eq!(window.find("static-blank").label(), None);
        assert_eq!(window.find("action-blank").label(), None);

        let blank_sheet = window.find("blank-title-sheet");
        assert_eq!(blank_sheet.role(), Some(Role::Group));
        assert_eq!(blank_sheet.label(), None);

        let blank_dialog = window.find(ElementId::from((
            ElementId::from("blank-title-dialog"),
            "dialog-host",
        )));
        assert_eq!(blank_dialog.role(), Some(Role::Dialog));
        assert_eq!(blank_dialog.label(), None);

        let pane_named = window.find("pane-named");
        assert_eq!(pane_named.role(), Some(Role::Group));
        assert_eq!(pane_named.label(), Some("Messages"));

        let pane_blank = window.find("pane-blank");
        assert_eq!(pane_blank.role(), Some(Role::Group));
        assert_eq!(pane_blank.label(), None);

        blank_dialog_state.update(cx, |s, cx| s.close(window, cx));
        window.render_frame(cx);
    })
    .unwrap();
}

#[gpui::test]
fn modal_navigation_drawer_honors_reduced_motion_and_viewport_insets(cx: &mut TestAppContext) {
    struct DrawerHost {
        state: Entity<DialogState>,
    }

    impl Render for DrawerHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let items = NavigationItems::new(
                "drawer-items",
                "Sections",
                [
                    NavigationItem::new("inbox", "Inbox")
                        .icon(Icon::new(IconName::Inbox))
                        .selected_icon(Icon::new(IconName::Inbox).filled(true)),
                    NavigationItem::new("archive", "Archive").icon(Icon::new(IconName::Archive)),
                ],
            )
            .selected("inbox");
            div().size_full().child(
                NavigationDrawer::new("modal-drawer", items)
                    .mode(NavigationDrawerMode::Modal)
                    .modal_state(&self.state)
                    .headline("Workspace")
                    .viewport_insets(LogicalEdges {
                        top: 48.,
                        bottom: 16.,
                        start: 20.,
                        end: 0.,
                    }),
            )
        }
    }

    let state = cx.update(|cx| cx.new(DialogState::new));
    let drawer_state = state.clone();
    let handle = open_test_window(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&drawer_state, |_, _, cx| cx.notify()).detach();
            DrawerHost {
                state: drawer_state,
            }
        })
    });

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        state.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        // With reduced motion enabled, the modal drawer opens immediately at full inset viewport.
        let host = window.find("sheet-host");
        assert_eq!(host.bounds().origin.x, px(20.));
        assert_eq!(host.bounds().origin.y, px(48.));
        assert_eq!(host.bounds().size.height, px(600. - 48. - 16.));

        // Closing under reduced motion removes the modal host on the very next frame (no 240ms exit).
        state.update(cx, |s, cx| s.close(window, cx));
        window.render_frame(cx);
        assert!(
            window.try_find("sheet-host").is_none(),
            "reduced-motion modal NavigationDrawer must unmount immediately on close"
        );
    })
    .unwrap();
}

#[gpui::test]
fn snackbar_danger_tone_exposes_alert_role_and_assertive_live_region(cx: &mut TestAppContext) {
    struct SnackbarView {
        host: Entity<SnackbarHost>,
    }

    impl Render for SnackbarView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.host.clone())
        }
    }

    let host = cx.update(|cx| cx.new(|_| SnackbarHost::default()));
    let view_host = host.clone();
    let handle = open_test_window(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&view_host, |_, _, cx| cx.notify()).detach();
            SnackbarView { host: view_host }
        })
    });

    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    visual.update(|window, cx| {
        host.update(cx, |host, cx| {
            host.enqueue(
                Snackbar::new("Deletion failed").tone(SemanticTone::Danger),
                window,
                cx,
            );
        });
        window.activate_window();
        window.render_frame(cx);
    });
    visual.run_until_parked();

    visual.update(|window, _| {
        let msg_id = ElementId::from(("snackbar-message", 1usize));
        let msg = window.find(msg_id.clone());
        assert_eq!(msg.role(), Some(Role::Alert));
        assert_eq!(msg.label(), Some("Deletion failed"));
    });

    visual.update(|window, cx| {
        host.update(cx, |host, cx| {
            host.replace(Snackbar::new("Saved changes"), window, cx);
        });
        window.render_frame(cx);
    });
    visual.run_until_parked();

    visual.update(|window, _| {
        let msg_id = ElementId::from(("snackbar-message", 2usize));
        let msg = window.find(msg_id.clone());
        assert_eq!(msg.role(), Some(Role::Status));
        assert_eq!(msg.label(), Some("Saved changes"));
    });
}

#[gpui::test]
fn menu_item_radio_exposes_menu_item_radio_role_and_toggled_state(cx: &mut TestAppContext) {
    struct RadioMenuHost;

    impl Render for RadioMenuHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                Menu::new(
                    "sort-menu",
                    Button::new("sort-trigger", "Sort"),
                    [
                        MenuItem::new("sort-name", "Name").radio(true),
                        MenuItem::new("sort-date", "Date").radio(false),
                    ],
                )
                .open(true),
            )
        }
    }

    let handle = open_test_window(cx, true, |_, cx| cx.new(|_| RadioMenuHost));
    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    visual.update(|window, cx| {
        window.activate_window();
        window.render_frame(cx);
    });
    visual.run_until_parked();

    visual.update(|window, _| {
        let selected = window.find("sort-name");
        let unselected = window.find("sort-date");
        assert_eq!(selected.role(), Some(Role::MenuItemRadio));
        assert_eq!(unselected.role(), Some(Role::MenuItemRadio));

        let tree = window.debug_a11y_tree_json().unwrap();
        let selected_block = node_block_for_element_id(&tree, &"sort-name".into());
        let unselected_block = node_block_for_element_id(&tree, &"sort-date".into());
        assert!(
            selected_block.contains("\"toggled\": \"True\""),
            "selected radio menu item must be toggled True:\n{selected_block}"
        );
        assert!(
            unselected_block.contains("\"toggled\": \"False\""),
            "unselected radio menu item must be toggled False:\n{unselected_block}"
        );
    });
}

#[gpui::test]
fn structured_dialog_sizes_naturally_within_280_to_560_dp_and_respects_explicit_width(
    cx: &mut TestAppContext,
) {
    struct DialogSizingHost {
        natural: Entity<DialogState>,
        explicit: Entity<DialogState>,
    }

    impl Render for DialogSizingHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(
                    Dialog::new("natural-dialog", &self.natural, "Confirm")
                        .description("Save?")
                        .confirm("OK", |_, _| true),
                )
                .child(
                    Dialog::new("explicit-dialog", &self.explicit, "Date")
                        .width(px(360.))
                        .confirm("OK", |_, _| true),
                )
        }
    }

    let (natural, explicit) = cx.update(|cx| (cx.new(DialogState::new), cx.new(DialogState::new)));
    let n = natural.clone();
    let e = explicit.clone();
    let handle = open_test_window(cx, true, move |_, cx| {
        cx.new(|cx| {
            cx.observe(&n, |_, _, cx| cx.notify()).detach();
            cx.observe(&e, |_, _, cx| cx.notify()).detach();
            DialogSizingHost {
                natural: n,
                explicit: e,
            }
        })
    });

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        natural.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        let natural_bounds = window.find("natural-dialog").bounds();
        assert!(
            natural_bounds.size.width >= px(280.) && natural_bounds.size.width < px(560.),
            "short structured dialog should size naturally in 280..560dp, got {:?}",
            natural_bounds.size.width
        );

        natural.update(cx, |s, cx| s.close(window, cx));
        explicit.update(cx, |s, cx| s.open(window, cx));
        window.render_frame(cx);

        let explicit_bounds = window.find("explicit-dialog").bounds();
        assert!(
            (explicit_bounds.size.width - px(360.)).abs() <= px(1.),
            "explicit .width(360) must be respected, got {:?}",
            explicit_bounds.size.width
        );
    })
    .unwrap();
}

#[gpui::test]
fn tabs_primary_and_secondary_with_icons_apply_64_and_48_dp_heights(cx: &mut TestAppContext) {
    struct TabsHost;

    impl Render for TabsHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let primary_items = NavigationItems::new(
                "primary-tabs",
                "Primary sections",
                [
                    NavigationItem::new("home", "Home").icon(Icon::new(IconName::Inbox)),
                    NavigationItem::new("saved", "Saved").icon(Icon::new(IconName::Favorite)),
                ],
            )
            .selected("home");
            let secondary_items = NavigationItems::new(
                "secondary-tabs",
                "Secondary sections",
                [
                    NavigationItem::new("all", "All").icon(Icon::new(IconName::Inbox)),
                    NavigationItem::new("recent", "Recent").icon(Icon::new(IconName::Archive)),
                ],
            )
            .selected("all");
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(Tabs::new(primary_items).variant(TabVariant::Primary))
                .child(Tabs::new(secondary_items).variant(TabVariant::Secondary))
        }
    }

    let handle = open_test_window(cx, true, |_, cx| cx.new(|_| TabsHost));
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let primary_height = window.find("primary-tabs").bounds().size.height;
        let secondary_height = window.find("secondary-tabs").bounds().size.height;
        assert!(
            primary_height >= px(64.),
            "Primary tabs with icons must be >= 64dp tall, got {primary_height:?}"
        );
        assert!(
            (secondary_height - px(48.)).abs() <= px(2.),
            "Secondary tabs with icons must remain 48dp inline height, got {secondary_height:?}"
        );
    })
    .unwrap();
}

#[gpui::test]
fn text_field_placeholder_and_read_only_builders_wire_accessibility(cx: &mut TestAppContext) {
    struct TextFieldHost {
        ro_state: Entity<TextFieldState>,
        rw_state: Entity<TextFieldState>,
    }

    impl Render for TextFieldHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    TextField::outlined("ro-field", "API Key", &self.ro_state)
                        .placeholder("sk-live-...")
                        .read_only(true),
                )
                .child(
                    TextField::outlined("rw-field", "Name", &self.rw_state)
                        .placeholder("Enter name"),
                )
        }
    }

    let (handle, view) = open_test_window_with_view(cx, true, |window, cx| {
        let ro_state = cx.new(|cx| TextFieldState::new(window, cx));
        let rw_state = cx.new(|cx| TextFieldState::new(window, cx));
        cx.new(|_| TextFieldHost { ro_state, rw_state })
    });
    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    visual.update(|window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let ro_state = view.read(cx).ro_state.clone();
        let rw_state = view.read(cx).rw_state.clone();
        assert!(ro_state.read(cx).presentation().is_readonly());
        assert!(!rw_state.read(cx).presentation().is_readonly());

        let field = window.find("ro-field");
        assert_eq!(field.role(), Some(Role::TextInput));
        let tree = window.debug_a11y_tree_json().unwrap();
        let ro_block = node_block_for_element_id(&tree, &"ro-field".into());
        assert!(
            ro_block.contains("\"placeholder\": \"sk-live-...\""),
            "placeholder builder must populate aria_placeholder:\n{ro_block}"
        );
        assert!(
            !ro_block.contains("\"SetValue\""),
            "read_only(true) field must suppress SetValue accessibility action:\n{ro_block}"
        );
        let rw_block = node_block_for_element_id(&tree, &"rw-field".into());
        assert!(
            rw_block.contains("\"placeholder\": \"Enter name\""),
            "placeholder builder must populate aria_placeholder:\n{rw_block}"
        );
        assert!(
            rw_block.contains("\"SetValue\""),
            "editable field must expose SetValue accessibility action:\n{rw_block}"
        );
    });
}

#[gpui::test]
fn dropdown_option_disabled_skips_selection_and_exposes_disabled_state(cx: &mut TestAppContext) {
    struct DropdownHost {
        state: Entity<ExposedDropdownState>,
        selected: std::rc::Rc<std::cell::RefCell<Option<ElementId>>>,
    }

    impl Render for DropdownHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let selected = self.selected.clone();
            div().size_full().p_4().child(
                ExposedDropdown::new(
                    "tier-dropdown",
                    "Plan",
                    &self.state,
                    [
                        DropdownOption::new("free", "Free")
                            .disabled(true)
                            .supporting("Unavailable"),
                        DropdownOption::new("pro", "Pro")
                            .icon(Icon::new(IconName::Check))
                            .supporting("Recommended"),
                    ],
                )
                .open(true)
                .on_select(move |option, _, _| {
                    *selected.borrow_mut() = Some(option.id.clone());
                }),
            )
        }
    }

    let selected = std::rc::Rc::new(std::cell::RefCell::new(None::<ElementId>));
    let selected_host = selected.clone();
    let (handle, view) = open_test_window_with_view(cx, true, move |window, cx| {
        let state = cx.new(|cx| ExposedDropdownState::new("", false, window, cx));
        cx.new(|_| DropdownHost {
            state,
            selected: selected_host,
        })
    });
    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    visual.update(|window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let tree = window.debug_a11y_tree_json().unwrap();
        let free_block = node_block_for_element_id(&tree, &"free".into());
        assert!(
            !free_block.contains("\"Click\""),
            "disabled DropdownOption must not register Click action:\n{free_block}"
        );
        let pro_block = node_block_for_element_id(&tree, &"pro".into());
        assert!(
            pro_block.contains("\"Click\""),
            "enabled DropdownOption must register Click action:\n{pro_block}"
        );
    });

    // Clicking the disabled option must not select it; clicking the enabled option selects "pro".
    let free_center = visual.update(|window, _| window.find("free").bounds().center());
    visual.simulate_click(free_center, gpui::Modifiers::none());
    visual.run_until_parked();
    assert_eq!(*selected.borrow(), None);
    assert_eq!(
        visual.read_entity(&view, |host, cx| host
            .state
            .read(cx)
            .selected_option_id()
            .cloned()),
        None
    );

    let pro_center = visual.update(|window, _| window.find("pro").bounds().center());
    visual.simulate_click(pro_center, gpui::Modifiers::none());
    visual.run_until_parked();
    assert_eq!(*selected.borrow(), Some(ElementId::from("pro")));
    assert_eq!(
        visual.read_entity(&view, |host, cx| host
            .state
            .read(cx)
            .selected_option_id()
            .cloned()),
        Some(ElementId::from("pro"))
    );
}

#[gpui::test]
fn popover_a11y_expand_collapse_and_surface_metadata(cx: &mut TestAppContext) {
    struct PopoverHost {
        state: Entity<PopoverState>,
    }

    impl Render for PopoverHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    Popover::new("info-popover")
                        .state(&self.state)
                        .accessible_label("Account details")
                        .accessibility_id("account-popover-trigger")
                        .trigger(Button::new("open-account", "Account"))
                        .content(Text::body_medium("Signed in as Ada")),
                )
                .child(
                    Popover::new("disabled-popover")
                        .disabled(true)
                        .accessible_label("Disabled popover")
                        .trigger(Button::new("disabled-btn", "Locked"))
                        .content(Text::body_medium("Hidden")),
                )
        }
    }

    let (handle, view) = open_test_window_with_view(cx, true, |_, cx| {
        let state = cx.new(|_| PopoverState::new());
        cx.new(|_| PopoverHost { state })
    });
    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    let trigger_id = ElementId::from((ElementId::from("info-popover"), "trigger"));
    let surface_id = ElementId::from((ElementId::from("info-popover"), "surface"));

    visual.update(|window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let trigger = window.find(trigger_id.clone());
        assert_eq!(trigger.role(), Some(Role::Group));
        assert_eq!(trigger.label(), Some("Account details"));
        assert_eq!(trigger.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let trigger_block = node_block_for_element_id(&tree, &trigger_id);
        assert!(
            trigger_block.contains("\"Expand\""),
            "closed Popover must expose Expand action:\n{trigger_block}"
        );
        assert!(
            !trigger_block.contains("\"Collapse\""),
            "closed Popover must not expose Collapse action:\n{trigger_block}"
        );
    });

    visual.update(|_, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| state.open(cx));
    });
    for _ in 0..2 {
        visual.update(|window, cx| window.render_frame(cx));
        visual.run_until_parked();
    }

    visual.update(|window, _| {
        assert_eq!(window.find(trigger_id.clone()).expanded(), Some(true));
        let surface = window.find(surface_id.clone());
        assert_eq!(surface.role(), Some(Role::Region));
        assert_eq!(surface.label(), Some("Account details"));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let trigger_block = node_block_for_element_id(&tree, &trigger_id);
        assert!(
            trigger_block.contains("\"Collapse\""),
            "open Popover must expose Collapse action:\n{trigger_block}"
        );
        assert!(
            !trigger_block.contains("\"Expand\""),
            "open Popover must not expose Expand action:\n{trigger_block}"
        );
    });
}

#[gpui::test]
fn split_pane_keyboard_resize_clamping_double_click_reset_and_a11y(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, MouseDownEvent, point};
    use std::{cell::RefCell, rc::Rc};

    struct SplitHost {
        outer: Entity<SplitPaneState>,
        inner: Entity<SplitPaneState>,
        reported: Rc<RefCell<Vec<f32>>>,
    }

    impl Render for SplitHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let reported = self.reported.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div().w(px(416.)).h(px(240.)).child(
                        SplitPane::horizontal(
                            "main-split",
                            div().size_full().child(Text::body_medium("First pane")),
                            SplitPane::vertical(
                                "nested-split",
                                div().size_full().child(Text::body_medium("Top right")),
                                div().size_full().child(Text::body_medium("Bottom right")),
                            )
                            .state(&self.inner)
                            .default_ratio(0.4)
                            .handle_accessible_label("Vertical editor split"),
                        )
                        .state(&self.outer)
                        .default_ratio(0.5)
                        .min_first(px(100.))
                        .min_second(px(100.))
                        .keyboard_step(0.05)
                        .handle_accessible_label("Editor split")
                        .on_ratio_change(move |ratio, _, _| {
                            reported.borrow_mut().push(ratio);
                        }),
                    ),
                )
                .child(
                    div().w(px(300.)).h(px(60.)).child(
                        SplitPane::horizontal("locked-split", div().size_full(), div().size_full())
                            .ratio(0.3)
                            .resizable(false),
                    ),
                )
        }
    }

    let reported = Rc::new(RefCell::new(Vec::new()));
    let reported_host = reported.clone();
    let (handle, view) = open_test_window_with_view(cx, true, move |_, cx| {
        let outer = cx.new(|_| SplitPaneState::new(0.5));
        let inner = cx.new(|_| SplitPaneState::new(0.4));
        cx.new(|cx| {
            cx.observe(&outer, |_, _, cx| cx.notify()).detach();
            cx.observe(&inner, |_, _, cx| cx.notify()).detach();
            SplitHost {
                outer,
                inner,
                reported: reported_host,
            }
        })
    });
    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    // Two frames so the bounds probe measures the 416px container and settles clamping.
    for _ in 0..3 {
        visual.update(|window, cx| {
            window.activate_window();
            window.render_frame(cx);
        });
        visual.run_until_parked();
    }

    let handle_id: ElementId = (ElementId::from("main-split"), "handle").into();
    let locked_handle_id: ElementId = (ElementId::from("locked-split"), "handle").into();
    visual.update(|window, _| {
        let splitter = window.find(handle_id.clone());
        assert_eq!(splitter.role(), Some(Role::Splitter));
        assert_eq!(splitter.label(), Some("Editor split"));
        assert_eq!(splitter.value(), Some("50%"));

        let locked = window.find(locked_handle_id.clone());
        assert_eq!(locked.role(), None);

        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &handle_id);
        assert!(
            block.contains("\"Increment\""),
            "missing Increment:\n{block}"
        );
        assert!(
            block.contains("\"Decrement\""),
            "missing Decrement:\n{block}"
        );
        assert!(block.contains("\"SetValue\""), "missing SetValue:\n{block}");
    });

    // Focus the outer handle via Tab and test ArrowRight, Home, End, Enter reset.
    visual.update(|window, cx| window.focus_next(cx));
    visual.update(|window, cx| window.render_frame(cx));

    for (key, expected) in [
        ("right", 0.55_f32),
        ("left", 0.50_f32),
        ("home", 0.25_f32),
        ("end", 0.75_f32),
        ("enter", 0.50_f32),
    ] {
        visual.simulate_keystrokes(key);
        visual.update(|window, cx| window.render_frame(cx));
        visual.run_until_parked();
        let actual = visual.read_entity(&view, |host, cx| host.outer.read(cx).ratio());
        assert!(
            (actual - expected).abs() < 1e-4,
            "after key `{key}`, expected ratio {expected}, got {actual}"
        );
    }

    // Drag the handle right by 40px on 400px usable space -> +0.10 (to 0.60).
    let origin = visual.update(|window, _| window.find(handle_id.clone()).bounds().center());
    visual.simulate_mouse_down(origin, MouseButton::Left, Modifiers::none());
    visual.update(|window, cx| window.render_frame(cx));
    visual.simulate_mouse_move(
        origin + point(px(40.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    visual.update(|window, cx| window.render_frame(cx));
    visual.simulate_mouse_up(
        origin + point(px(40.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    visual.update(|window, cx| window.render_frame(cx));
    visual.run_until_parked();
    let dragged = visual.read_entity(&view, |host, cx| host.outer.read(cx).ratio());
    assert!(
        (dragged - 0.60).abs() < 0.01,
        "expected dragged ratio ~0.60, got {dragged}"
    );

    // Double-click the handle to reset back to default_ratio (0.50).
    let new_center = visual.update(|window, _| window.find(handle_id.clone()).bounds().center());
    visual.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: new_center,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    visual.update(|window, cx| window.render_frame(cx));
    visual.run_until_parked();
    let after_dblclick = visual.read_entity(&view, |host, cx| host.outer.read(cx).ratio());
    assert!(
        (after_dblclick - 0.50).abs() < 1e-4,
        "double-click should reset ratio to 0.50, got {after_dblclick}"
    );
    assert!(!reported.borrow().is_empty());

    // Tab to nested vertical splitter and resize with ArrowDown.
    visual.update(|window, cx| window.focus_next(cx));
    visual.update(|window, cx| window.render_frame(cx));
    visual.simulate_keystrokes("down");
    visual.update(|window, cx| window.render_frame(cx));
    visual.run_until_parked();
    let nested_ratio = visual.read_entity(&view, |host, cx| host.inner.read(cx).ratio());
    assert!(
        (nested_ratio - 0.45).abs() < 1e-4,
        "nested vertical split should grow on ArrowDown to 0.45, got {nested_ratio}"
    );
}

#[gpui::test]
fn split_pane_rtl_mirrors_layout_and_keyboard_direction(cx: &mut TestAppContext) {
    use gpui_material_foundation::ThemeScope;
    use gpui_material_theme::Direction;

    struct RtlSplitHost {
        state: Entity<SplitPaneState>,
    }

    impl Render for RtlSplitHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ThemeScope::new(
                div().w(px(416.)).h(px(200.)).child(
                    SplitPane::horizontal("rtl-split", div().size_full(), div().size_full())
                        .state(&self.state)
                        .default_ratio(0.5)
                        .keyboard_step(0.1),
                ),
            )
            .direction(Direction::Rtl)
        }
    }

    let (handle, view) = open_test_window_with_view(cx, true, |_, cx| {
        let state = cx.new(|_| SplitPaneState::new(0.5));
        cx.new(|cx| {
            cx.observe(&state, |_, _, cx| cx.notify()).detach();
            RtlSplitHost { state }
        })
    });
    let mut visual = VisualTestContext::from_window(handle, cx);
    visual.simulate_accessibility_activation();

    for _ in 0..3 {
        visual.update(|window, cx| {
            window.activate_window();
            window.render_frame(cx);
        });
        visual.run_until_parked();
    }

    let first_id: ElementId = (ElementId::from("rtl-split"), "first").into();
    let second_id: ElementId = (ElementId::from("rtl-split"), "second").into();
    visual.update(|window, _| {
        let first_bounds = window.find(first_id.clone()).bounds();
        let second_bounds = window.find(second_id.clone()).bounds();
        assert!(
            first_bounds.left() > second_bounds.left(),
            "in RTL, first pane ({first_bounds:?}) must sit to the right of second pane ({second_bounds:?})"
        );
    });

    // Focus the splitter handle; pressing ArrowLeft in RTL grows the logical start (first) pane.
    visual.update(|window, cx| window.focus_next(cx));
    visual.update(|window, cx| window.render_frame(cx));
    visual.simulate_keystrokes("left");
    visual.update(|window, cx| window.render_frame(cx));
    visual.run_until_parked();
    let ratio = visual.read_entity(&view, |host, cx| host.state.read(cx).ratio());
    assert!(
        (ratio - 0.6).abs() < 1e-4,
        "in RTL, ArrowLeft must grow first pane to 0.6, got {ratio}"
    );
}
