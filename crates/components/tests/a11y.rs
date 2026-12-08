#![cfg(all(feature = "full", feature = "test-support"))]

use std::time::Duration;

use gpui::{
    AnyWindowHandle, AppContext, Context, ElementId, Entity, IntoElement, ParentElement, Render,
    Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_base::test_support::find;
use gpui_material_components::{
    AppBar, AppBarItem, AppBarRow, Badge, BreadcrumbItem, Breadcrumbs, Button, Dialog, DialogState,
    DropdownOption, EmptyView, ExposedDropdown, ExposedDropdownState, Menu, MenuItem, Sheet,
    SheetEdge, SheetMode, Text, Tooltip, TooltipState,
};
use gpui_material_foundation::{
    MaterialRoot,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui_material_theme::MaterialTheme;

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
    (handle.into(), view)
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
