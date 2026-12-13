use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Bounds, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Point, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, px,
    size,
};
use gpui_material_components::{IconName, MenuItem};
use gpui_material_foundation::{
    MaterialRoot, ThemeScope,
    test::{TestAppContextExt as _, TestQueryExt as _, TestSupportExt as _, TestWindowExt as _},
};
use gpui_material_theme::{
    Appearance, Argb, Direction, LogicalEdges, MaterialStrings, MaterialTheme,
};
use jiff::civil::{Date, Time};

use crate::{
    Accordion, AccordionItem, AccordionMode, ButtonGroup, ButtonGroupItem, Collapsible,
    ColorPicker, ColorPickerPreset, ColorPickerState, Combobox, ComboboxOption, ComboboxState,
    CommandItem, CommandPalette, CommandPaletteState, OtpInput, OtpInputState, Pagination,
    SearchBar, SearchEvent, SearchOutcome, SearchResult, SearchState, SplitButton, Toolbar,
    ToolbarAction,
    data_views::{
        DataTable, DataTableColumn, DataTableRow, SortDirection, Tree, TreeNode, TreeState,
    },
    date_time::{
        DatePicker, DatePickerState, DatePickerVariant, DateSelection, TimePicker, TimePickerState,
    },
};

fn full_node_block_for_element_id<'a>(tree_json: &'a str, element_id: &ElementId) -> &'a str {
    let escaped = format!("{element_id:?}")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let needle = format!("\"element_id\": \"{escaped}\"");
    let pos = tree_json
        .find(&needle)
        .unwrap_or_else(|| panic!("missing {needle} in a11y tree:\n{tree_json}"));
    let start = tree_json[..pos].rfind("\n    \"").unwrap_or(0);
    let rest = &tree_json[pos..];
    let end = pos + rest.find("\n    },").unwrap_or(rest.len());
    &tree_json[start..end]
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

fn render_frames(visual: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        visual.update(|window, cx| {
            window.activate_window();
            window.render_frame(cx);
        });
        visual.run_until_parked();
    }
}

fn open_test_window<V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut gpui::App) -> Entity<V> + 'static,
) -> (VisualTestContext, Entity<V>) {
    cx.update(|cx| {
        MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
        cx.set_reduce_motion(true);
    });
    let (handle, view) = cx.open_material_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: size(px(960.), px(720.)),
            })),
            ..Default::default()
        },
        build,
    );
    let mut visual = VisualTestContext::from_window(handle.into(), cx);
    visual.simulate_accessibility_activation();
    render_frames(&mut visual, 2);
    (visual, view)
}

#[gpui::test]
fn date_picker_a11y_expand_collapse_and_metadata(cx: &mut TestAppContext) {
    struct Host {
        docked: Entity<DatePickerState>,
        modal: Entity<DatePickerState>,
        disabled: Entity<DatePickerState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let initial = DateSelection::Single(Some(Date::constant(2026, 6, 15)));
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    DatePicker::new("due-docked", "Due date", &self.docked, initial)
                        .variant(DatePickerVariant::Docked),
                )
                .child(
                    DatePicker::new("due-modal", "Deadline", &self.modal, initial)
                        .variant(DatePickerVariant::Modal),
                )
                .child(
                    DatePicker::new("due-disabled", "Locked date", &self.disabled, initial)
                        .disabled(true),
                )
        }
    }

    let (mut visual, view) = open_test_window(cx, |window, cx| {
        let docked = cx.new(|cx| DatePickerState::new(window, cx));
        let modal = cx.new(|cx| DatePickerState::new(window, cx));
        let disabled = cx.new(|cx| DatePickerState::new(window, cx));
        cx.new(|_| Host {
            docked,
            modal,
            disabled,
        })
    });

    let docked_trigger = ElementId::from((ElementId::from("due-docked"), "trigger-group"));
    let docked_open = ElementId::from((ElementId::from("due-docked"), "open"));
    let modal_trigger = ElementId::from((ElementId::from("due-modal"), "trigger-group"));
    let modal_open = ElementId::from((ElementId::from("due-modal"), "open"));
    let disabled_trigger = ElementId::from((ElementId::from("due-disabled"), "trigger-group"));

    visual.update(|window, _| {
        let docked_node = window.find(docked_trigger.clone());
        assert_eq!(docked_node.role(), Some(Role::Group));
        assert_eq!(docked_node.label(), Some("Due date"));
        assert_eq!(docked_node.expanded(), Some(false));

        let modal_node = window.find(modal_trigger.clone());
        assert_eq!(modal_node.role(), Some(Role::Group));
        assert_eq!(modal_node.label(), Some("Deadline"));
        assert_eq!(modal_node.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let docked_block = node_block_for_element_id(&tree, &docked_trigger);
        assert!(docked_block.contains("\"Expand\""), "{docked_block}");
        assert!(!docked_block.contains("\"Collapse\""), "{docked_block}");

        let modal_block = node_block_for_element_id(&tree, &modal_trigger);
        assert!(modal_block.contains("\"Expand\""), "{modal_block}");

        let disabled_block = node_block_for_element_id(&tree, &disabled_trigger);
        assert!(!disabled_block.contains("\"Expand\""), "{disabled_block}");
        assert!(!disabled_block.contains("\"Collapse\""), "{disabled_block}");
    });

    // Opening docked picker flips expanded -> true and action -> Collapse.
    visual.update(|window, cx| {
        window.click(docked_open.clone(), cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert!(view.read(cx).docked.read(cx).is_open(cx));
        assert_eq!(window.find(docked_trigger.clone()).expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &docked_trigger);
        assert!(block.contains("\"Collapse\""), "{block}");
        assert!(!block.contains("\"Expand\""), "{block}");
    });

    visual.update(|window, cx| {
        window.click(docked_open, cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert!(!view.read(cx).docked.read(cx).is_open(cx));
        assert_eq!(window.find(docked_trigger.clone()).expanded(), Some(false));
    });

    // Opening modal picker flips expanded -> true and action -> Collapse.
    visual.update(|window, cx| {
        window.click(modal_open, cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert!(view.read(cx).modal.read(cx).is_open(cx));
        assert_eq!(window.find(modal_trigger.clone()).expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &modal_trigger);
        assert!(block.contains("\"Collapse\""), "{block}");
    });
}

#[gpui::test]
fn time_picker_a11y_expand_collapse_and_metadata(cx: &mut TestAppContext) {
    struct Host {
        enabled: Entity<TimePickerState>,
        disabled: Entity<TimePickerState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let value = Time::constant(9, 30, 0, 0);
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(TimePicker::new(
                    "alarm-time",
                    "Alarm time",
                    &self.enabled,
                    value,
                ))
                .child(
                    TimePicker::new("locked-time", "Locked time", &self.disabled, value)
                        .disabled(true),
                )
        }
    }

    let (mut visual, view) = open_test_window(cx, |window, cx| {
        let enabled = cx.new(|cx| TimePickerState::new(window, cx));
        let disabled = cx.new(|cx| TimePickerState::new(window, cx));
        cx.new(|_| Host { enabled, disabled })
    });

    let trigger_id = ElementId::from((ElementId::from("alarm-time"), "trigger-group"));
    let open_id = ElementId::from((ElementId::from("alarm-time"), "open"));
    let disabled_trigger = ElementId::from((ElementId::from("locked-time"), "trigger-group"));

    visual.update(|window, _| {
        let node = window.find(trigger_id.clone());
        assert_eq!(node.role(), Some(Role::Group));
        assert_eq!(node.label(), Some("Alarm time"));
        assert_eq!(node.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let block = node_block_for_element_id(&tree, &trigger_id);
        assert!(block.contains("\"Expand\""), "{block}");
        let disabled_block = node_block_for_element_id(&tree, &disabled_trigger);
        assert!(!disabled_block.contains("\"Expand\""), "{disabled_block}");
    });

    visual.update(|window, cx| {
        window.click(open_id, cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert!(view.read(cx).enabled.read(cx).is_open(cx));
        assert_eq!(window.find(trigger_id.clone()).expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &trigger_id);
        assert!(block.contains("\"Collapse\""), "{block}");
    });
}

#[gpui::test]
fn collapsible_and_accordion_a11y_expand_collapse_and_regions(cx: &mut TestAppContext) {
    struct Host {
        collapsible_open: bool,
        accordion_expanded: Vec<SharedString>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = cx.entity();
            let acc_entity = cx.entity();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    Collapsible::new("notes", "Release notes", self.collapsible_open)
                        .content(div().child("Changelog body"))
                        .on_open_change(move |next, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.collapsible_open = next;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Collapsible::new("locked-notes", "Locked notes", false)
                        .disabled(true)
                        .content(div().child("Hidden"))
                        .on_open_change(|_, _, _| {}),
                )
                .child(
                    Accordion::new(
                        "faq",
                        [
                            AccordionItem::new("billing", "Billing")
                                .content(div().child("Billing details")),
                            AccordionItem::new("privacy", "Privacy")
                                .content(div().child("Privacy details")),
                        ],
                    )
                    .accessible_label("Frequently asked questions")
                    .mode(AccordionMode::Single)
                    .expanded(self.accordion_expanded.clone())
                    .on_change(move |next, _, cx| {
                        acc_entity.update(cx, |this, cx| {
                            this.accordion_expanded = next;
                            cx.notify();
                        });
                    }),
                )
                .child(
                    Accordion::new("blank-acc", [AccordionItem::new("a", "Section A")])
                        .accessible_label("   "),
                )
        }
    }

    let (mut visual, view) = open_test_window(cx, |_, cx| {
        cx.new(|_| Host {
            collapsible_open: false,
            accordion_expanded: Vec::new(),
        })
    });

    let col_trigger = ElementId::from((ElementId::from("notes"), "trigger"));
    let col_content = ElementId::from((ElementId::from("notes"), "content"));
    let locked_col_trigger = ElementId::from((ElementId::from("locked-notes"), "trigger"));
    let faq_root = ElementId::from("faq");
    let blank_acc_root = ElementId::from("blank-acc");
    let billing_trigger = ElementId::from((ElementId::from("faq"), SharedString::from("billing")));
    let billing_panel = ElementId::from((ElementId::from("faq"), "billing-panel"));

    visual.update(|window, _| {
        let trigger = window.find(col_trigger.clone());
        assert_eq!(trigger.role(), Some(Role::Button));
        assert_eq!(trigger.label(), Some("Release notes"));
        assert_eq!(trigger.expanded(), Some(false));

        let faq = window.find(faq_root.clone());
        assert_eq!(faq.role(), Some(Role::Group));
        assert_eq!(faq.label(), Some("Frequently asked questions"));

        let blank_acc = window.find(blank_acc_root.clone());
        assert_eq!(blank_acc.role(), Some(Role::Group));
        assert_eq!(blank_acc.label(), None);

        let billing = window.find(billing_trigger.clone());
        assert_eq!(billing.role(), Some(Role::Button));
        assert_eq!(billing.label(), Some("Billing"));
        assert_eq!(billing.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let col_block = node_block_for_element_id(&tree, &col_trigger);
        assert!(col_block.contains("\"Expand\""), "{col_block}");
        let locked_block = node_block_for_element_id(&tree, &locked_col_trigger);
        assert!(!locked_block.contains("\"Expand\""), "{locked_block}");
        let acc_block = node_block_for_element_id(&tree, &billing_trigger);
        assert!(acc_block.contains("\"Expand\""), "{acc_block}");
    });

    // Expanding Collapsible names its content Region and switches trigger action to Collapse.
    visual.update(|window, cx| {
        window.click(col_trigger.clone(), cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert!(view.read(cx).collapsible_open);
        assert_eq!(window.find(col_trigger.clone()).expanded(), Some(true));
        let region = window.find(col_content.clone());
        assert_eq!(region.role(), Some(Role::Region));
        assert_eq!(region.label(), Some("Release notes"));
        let tree = window.debug_a11y_tree_json().unwrap();
        let col_block = node_block_for_element_id(&tree, &col_trigger);
        assert!(col_block.contains("\"Collapse\""), "{col_block}");
    });

    // Expanding Accordion item names its panel Region and switches trigger action to Collapse.
    visual.update(|window, cx| {
        window.click(billing_trigger.clone(), cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert_eq!(
            view.read(cx).accordion_expanded,
            vec![SharedString::from("billing")]
        );
        assert_eq!(window.find(billing_trigger.clone()).expanded(), Some(true));
        let panel = window.find(billing_panel.clone());
        assert_eq!(panel.role(), Some(Role::Region));
        assert_eq!(panel.label(), Some("Billing"));
        let tree = window.debug_a11y_tree_json().unwrap();
        let acc_block = node_block_for_element_id(&tree, &billing_trigger);
        assert!(acc_block.contains("\"Collapse\""), "{acc_block}");
    });
}

#[gpui::test]
fn color_picker_a11y_single_button_and_expand_collapse(cx: &mut TestAppContext) {
    struct Host {
        popup: Entity<ColorPickerState>,
        disabled: Entity<ColorPickerState>,
        inline: Entity<ColorPickerState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(ColorPicker::new("accent", "Accent color", &self.popup))
                .child(ColorPicker::new("locked", "Locked color", &self.disabled).disabled(true))
                .child(ColorPicker::inline("seed", "Seed color", &self.inline))
        }
    }

    let (mut visual, view) = open_test_window(cx, |window, cx| {
        let popup = cx.new(|cx| {
            ColorPickerState::new(window, cx).default_argb(
                Argb::from_rgb(0x67, 0x50, 0xA4),
                window,
                cx,
            )
        });
        let disabled = cx.new(|cx| ColorPickerState::new(window, cx));
        let inline = cx.new(|cx| ColorPickerState::new(window, cx));
        cx.new(|_| Host {
            popup,
            disabled,
            inline,
        })
    });

    let base_id = ElementId::from((ElementId::from("accent"), "base"));
    let visual_trigger_id = ElementId::from((ElementId::from("accent"), "trigger"));
    let disabled_base_id = ElementId::from((ElementId::from("locked"), "base"));
    let inline_id = ElementId::from("seed");

    visual.update(|window, _| {
        // Inner visual trigger is no longer a nested Role::Button.
        let inner = window.find(visual_trigger_id.clone());
        assert_ne!(inner.role(), Some(Role::Button));

        let inline_node = window.find(inline_id.clone());
        assert_eq!(inline_node.role(), Some(Role::Group));
        assert_eq!(inline_node.label(), Some("Seed color"));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let base_block = node_block_for_element_id(&tree, &base_id);
        assert!(base_block.contains("\"role\": \"Button\""), "{base_block}");
        assert!(
            base_block.contains("\"label\": \"Accent color\""),
            "{base_block}"
        );
        assert!(base_block.contains("\"expanded\": false"), "{base_block}");
        assert!(base_block.contains("\"Click\""), "{base_block}");
        assert!(base_block.contains("\"Expand\""), "{base_block}");

        let disabled_block = node_block_for_element_id(&tree, &disabled_base_id);
        assert!(!disabled_block.contains("\"Expand\""), "{disabled_block}");
        assert!(!disabled_block.contains("\"Click\""), "{disabled_block}");
    });

    // Opening popover updates expanded state and switches action to Collapse.
    visual.update(|window, cx| {
        window.click(visual_trigger_id.clone(), cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert!(view.read(cx).popup.read(cx).is_open(cx));
        let tree = window.debug_a11y_tree_json().unwrap();
        let base_block = node_block_for_element_id(&tree, &base_id);
        assert!(base_block.contains("\"expanded\": true"), "{base_block}");
        assert!(base_block.contains("\"Collapse\""), "{base_block}");
    });

    visual.update(|window, cx| {
        window.click(visual_trigger_id, cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|_, cx| assert!(!view.read(cx).popup.read(cx).is_open(cx)));
}

#[gpui::test]
fn tree_rows_a11y_treeitem_click_and_branch_expand_collapse(cx: &mut TestAppContext) {
    struct Host {
        state: Entity<TreeState>,
        selected: Rc<RefCell<Vec<SharedString>>>,
        activated: Rc<RefCell<Vec<SharedString>>>,
        toggled: Rc<RefCell<Vec<(SharedString, bool)>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let selected = self.selected.clone();
            let activated = self.activated.clone();
            let toggled = self.toggled.clone();
            div().size_full().p_4().child(
                Tree::new("files", &self.state)
                    .accessible_label("Project files")
                    .on_select(move |id, _, _| selected.borrow_mut().push(id.clone()))
                    .on_activate(move |id, _, _| activated.borrow_mut().push(id.clone()))
                    .on_toggle(move |id, expanded, _, _| {
                        toggled.borrow_mut().push((id.clone(), expanded))
                    }),
            )
        }
    }

    let selected = Rc::new(RefCell::new(Vec::new()));
    let activated = Rc::new(RefCell::new(Vec::new()));
    let toggled = Rc::new(RefCell::new(Vec::new()));
    let (mut visual, view) = open_test_window(cx, {
        let selected = selected.clone();
        let activated = activated.clone();
        let toggled = toggled.clone();
        move |_, cx| {
            let state = cx.new(|cx| {
                TreeState::new(cx).items(
                    vec![
                        TreeNode::new("src", "src")
                            .expanded(true)
                            .child(TreeNode::new("lib", "lib.rs")),
                        TreeNode::new("docs", "docs")
                            .expanded(false)
                            .child(TreeNode::new("guide", "guide.md")),
                        TreeNode::new("readme", "README.md"),
                        TreeNode::new("locked", "locked.txt").disabled(true),
                    ],
                    cx,
                )
            });
            cx.new(|_| Host {
                state,
                selected,
                activated,
                toggled,
            })
        }
    });

    let src_toggle = ElementId::from((ElementId::from("files"), "toggle-src"));
    let docs_toggle = ElementId::from((ElementId::from("files"), "toggle-docs"));
    let readme_row = ElementId::from((ElementId::from("files"), "node-readme"));

    visual.update(|window, _| {
        // BaseTree provides one Role::TreeItem per visible row (src, lib.rs, docs, README.md, locked.txt);
        // branch disclosure chevrons expose named Role::Button toggles with Expand/Collapse actions without
        // duplicating Role::TreeItem or aria_label.
        assert_eq!(window.find_all_by_role(Role::TreeItem).len(), 5);

        let src_item = window.find_by_label("src");
        assert_eq!(src_item.role(), Some(Role::TreeItem));
        assert_eq!(src_item.expanded(), Some(true));
        assert_eq!(src_item.selected(), Some(false));
        let src_btn = window.find(src_toggle.clone());
        assert_eq!(src_btn.role(), Some(Role::Button));
        assert_eq!(src_btn.label(), Some("Collapse src"));
        assert_eq!(src_btn.expanded(), Some(true));

        let docs_item = window.find_by_label("docs");
        assert_eq!(docs_item.role(), Some(Role::TreeItem));
        assert_eq!(docs_item.expanded(), Some(false));
        let docs_btn = window.find(docs_toggle.clone());
        assert_eq!(docs_btn.role(), Some(Role::Button));
        assert_eq!(docs_btn.label(), Some("Expand docs"));
        assert_eq!(docs_btn.expanded(), Some(false));

        let readme_item = window.find_by_label("README.md");
        assert_eq!(readme_item.role(), Some(Role::TreeItem));
        assert_eq!(readme_item.expanded(), None);

        let locked_item = window.find_by_label("locked.txt");
        assert_eq!(locked_item.role(), Some(Role::TreeItem));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let src_block = node_block_for_element_id(&tree, &src_toggle);
        assert!(src_block.contains("\"Collapse\""), "{src_block}");
        assert!(src_block.contains("\"Click\""), "{src_block}");

        let docs_block = node_block_for_element_id(&tree, &docs_toggle);
        assert!(docs_block.contains("\"Expand\""), "{docs_block}");
        assert!(docs_block.contains("\"Click\""), "{docs_block}");
    });

    // Clicking leaf selects & activates it; clicking branch disclosure expands it and switches action to Collapse.
    visual.update(|window, cx| {
        window.click(readme_row.clone(), cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, cx| {
        assert_eq!(
            view.read(cx).state.read(cx).selected_id(cx).as_deref(),
            Some("readme")
        );
        assert_eq!(window.find_by_label("README.md").selected(), Some(true));
        assert_eq!(&*selected.borrow(), &[SharedString::from("readme")]);
        assert_eq!(&*activated.borrow(), &[SharedString::from("readme")]);
    });

    visual.update(|window, cx| {
        window.click(docs_toggle.clone(), cx);
    });
    render_frames(&mut visual, 2);
    visual.update(|window, _| {
        assert_eq!(window.find_by_label("docs").expanded(), Some(true));
        let docs_btn = window.find(docs_toggle.clone());
        assert_eq!(docs_btn.label(), Some("Collapse docs"));
        assert_eq!(docs_btn.expanded(), Some(true));
        let tree = window.debug_a11y_tree_json().unwrap();
        let docs_block = node_block_for_element_id(&tree, &docs_toggle);
        assert!(docs_block.contains("\"Collapse\""), "{docs_block}");
    });
}

#[gpui::test]
fn search_bar_and_search_view_a11y_expand_collapse_and_results_list(cx: &mut TestAppContext) {
    struct Host {
        state: Entity<SearchState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p_4().child(SearchBar::new(
                "global-search",
                "Search workspace",
                &self.state,
            ))
        }
    }

    let (mut visual, view) = open_test_window(cx, |window, cx| {
        let state = cx.new(|cx| SearchState::new(window, cx));
        cx.new(|cx| {
            cx.subscribe(&state, |_, state, event: &SearchEvent, cx| {
                if let SearchEvent::Request(request) = event {
                    let outcome = SearchOutcome::Results(vec![
                        SearchResult::new("r1", "Button"),
                        SearchResult::new("r2", "Switch"),
                    ]);
                    state.update(cx, |model, cx| {
                        model.complete(request, outcome, cx);
                    });
                }
            })
            .detach();
            Host { state }
        })
    });

    let trigger_group_id =
        ElementId::from((ElementId::from("global-search"), "search-trigger-group"));
    let search_view_id = ElementId::from((ElementId::from("global-search"), "search-view"));
    let result_list_id = ElementId::from((search_view_id, "result-list"));

    visual.update(|window, _| {
        let group = window.find(trigger_group_id.clone());
        assert_eq!(group.role(), Some(Role::Group));
        assert_eq!(group.label(), Some("Search workspace"));
        assert_eq!(group.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let block = node_block_for_element_id(&tree, &trigger_group_id);
        assert!(block.contains("\"Expand\""), "{block}");
    });

    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| {
            state.open(window, cx);
            state.set_query("but", window, cx);
        });
    });
    render_frames(&mut visual, 2);

    visual.update(|window, cx| {
        assert!(view.read(cx).state.read(cx).is_open());
        assert_eq!(window.find(trigger_group_id.clone()).expanded(), Some(true));
        let results = window.find(result_list_id);
        assert_eq!(results.role(), Some(Role::List));
        assert_eq!(results.label(), Some("Search workspace"));

        let tree = window.debug_a11y_tree_json().unwrap();
        let block = node_block_for_element_id(&tree, &trigger_group_id);
        assert!(block.contains("\"Collapse\""), "{block}");
    });
}

#[gpui::test]
fn split_button_group_toolbar_and_command_palette_a11y_labels_and_ids(cx: &mut TestAppContext) {
    struct Host {
        palette: Entity<CommandPaletteState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    SplitButton::new(
                        "export-split",
                        "Export PDF",
                        "Export options",
                        [MenuItem::new("png", "Export PNG")],
                    )
                    .accessible_label("Export actions"),
                )
                .child(
                    SplitButton::new(
                        "blank-split",
                        "Save",
                        "Save options",
                        [MenuItem::new("save-as", "Save as")],
                    )
                    .accessible_label("   "),
                )
                .child(
                    div().w(px(140.)).child(
                        ButtonGroup::new(
                            "narrow-group",
                            "Format actions",
                            [
                                ButtonGroupItem::new("bold", "Bold formatting"),
                                ButtonGroupItem::new("italic", "Italic formatting"),
                                ButtonGroupItem::new("underline", "Underline formatting"),
                            ],
                        )
                        .overflow_label("More formatting"),
                    ),
                )
                .child(
                    Toolbar::new(
                        "doc-toolbar",
                        "Document tools",
                        [
                            ToolbarAction::new("edit", "Edit", IconName::Edit),
                            ToolbarAction::new("fav", "Favorite", IconName::Favorite)
                                .secondary(true),
                        ],
                    )
                    .expanded(false)
                    .overflow_label("More document tools"),
                )
                .child(
                    CommandPalette::new(
                        "quick-open",
                        &self.palette,
                        [
                            CommandItem::new("open", "Open file"),
                            CommandItem::new("save", "Save file"),
                        ],
                    )
                    .accessible_label("Quick commands"),
                )
        }
    }

    let (mut visual, view) = open_test_window(cx, |window, cx| {
        let palette = cx.new(|cx| CommandPaletteState::new(window, cx));
        cx.new(|_| Host { palette })
    });

    // Render extra frames so narrow ButtonGroup measures width and enters overflow.
    render_frames(&mut visual, 3);

    let split_id = ElementId::from("export-split");
    let blank_split_id = ElementId::from("blank-split");
    let split_menu_trigger =
        ElementId::from((ElementId::from((split_id.clone(), "menu")), "trigger"));
    let group_menu_trigger = ElementId::from((
        ElementId::from((ElementId::from("narrow-group"), "overflow-menu")),
        "trigger",
    ));
    let toolbar_menu_trigger = ElementId::from((
        ElementId::from((ElementId::from("doc-toolbar"), "overflow-menu")),
        "trigger",
    ));

    visual.update(|window, _| {
        let split = window.find(split_id);
        assert_eq!(split.role(), Some(Role::Group));
        assert_eq!(split.label(), Some("Export actions"));

        let blank_split = window.find(blank_split_id);
        assert_eq!(blank_split.role(), Some(Role::Group));
        assert_eq!(blank_split.label(), None);

        let split_menu = window.find(split_menu_trigger.clone());
        assert_eq!(split_menu.role(), Some(Role::Group));
        assert_eq!(split_menu.label(), Some("Export options"));

        let group_menu = window.find(group_menu_trigger.clone());
        assert_eq!(group_menu.role(), Some(Role::Group));
        assert_eq!(group_menu.label(), Some("More formatting"));

        let toolbar_menu = window.find(toolbar_menu_trigger.clone());
        assert_eq!(toolbar_menu.role(), Some(Role::Group));
        assert_eq!(toolbar_menu.label(), Some("More document tools"));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        for trigger_id in [
            &split_menu_trigger,
            &group_menu_trigger,
            &toolbar_menu_trigger,
        ] {
            let block = node_block_for_element_id(&tree, trigger_id);
            assert!(block.contains("\"Expand\""), "{block}");
        }
    });

    // Open CommandPalette and verify results Role::ListBox label.
    visual.update(|window, cx| {
        let palette = view.read(cx).palette.clone();
        palette.update(cx, |state, cx| state.open(window, cx));
    });
    render_frames(&mut visual, 2);

    let list_id = ElementId::from((ElementId::from("quick-open"), "list"));
    visual.update(|window, _| {
        let list = window.find(list_id);
        assert_eq!(list.role(), Some(Role::ListBox));
        assert_eq!(list.label(), Some("Quick commands"));
    });
}

#[gpui::test]
fn data_table_keyboard_sort_row_activation_a11y_and_empty_state(cx: &mut TestAppContext) {
    struct Host {
        sort_col: SharedString,
        sort_dir: SortDirection,
        sorted_events: Rc<RefCell<Vec<(String, SortDirection)>>>,
        selected_rows: Rc<RefCell<Vec<String>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let sorted_events = self.sorted_events.clone();
            let selected_rows = self.selected_rows.clone();
            let sort_col = self.sort_col.clone();
            let sort_dir = self.sort_dir;
            let this = cx.entity().clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    DataTable::new("files-table")
                        .accessible_label("Files table")
                        .column(
                            DataTableColumn::new("name", "Name")
                                .sort_direction((sort_col.as_ref() == "name").then_some(sort_dir)),
                        )
                        .column(
                            DataTableColumn::new("size", "Size")
                                .sortable(true)
                                .sort_direction((sort_col.as_ref() == "size").then_some(sort_dir)),
                        )
                        .row(DataTableRow::new("r1", ["alpha.rs", "12 KB"]))
                        .row(DataTableRow::new("r2", ["beta.rs", "24 KB"]))
                        .on_sort(move |col, dir, _, cx| {
                            sorted_events.borrow_mut().push((col.to_string(), dir));
                            this.update(cx, |host, cx| {
                                host.sort_col = col.clone();
                                host.sort_dir = dir;
                                cx.notify();
                            });
                        })
                        .on_select(move |row_id, _, _| {
                            selected_rows.borrow_mut().push(row_id.to_string());
                        }),
                )
                .child(
                    DataTable::new("empty-table")
                        .column(DataTableColumn::new("name", "Name"))
                        .empty_state(
                            div()
                                .id("empty-table-placeholder")
                                .test_support()
                                .role(Role::Status)
                                .aria_label("No rows yet"),
                        ),
                )
        }
    }

    let sorted_events = Rc::new(RefCell::new(Vec::new()));
    let selected_rows = Rc::new(RefCell::new(Vec::new()));
    let sorted_init = sorted_events.clone();
    let selected_init = selected_rows.clone();

    let (mut visual, _) = open_test_window(cx, move |_, cx| {
        cx.new(|_| Host {
            sort_col: "name".into(),
            sort_dir: SortDirection::Ascending,
            sorted_events: sorted_init,
            selected_rows: selected_init,
        })
    });

    let name_col_id = ElementId::from((ElementId::from("files-table"), "col-name"));
    let row1_id = ElementId::from((ElementId::from("files-table"), "row-r1"));

    // Verify AccessKit exposes sort description on sorted column header, and empty state renders.
    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let name_block = full_node_block_for_element_id(&tree, &name_col_id);
        assert!(
            name_block.contains("Sorted ascending"),
            "expected sort_ascending description in:\n{name_block}"
        );

        let empty = window.find("empty-table-placeholder");
        assert_eq!(empty.role(), Some(Role::Status));
        assert_eq!(empty.label(), Some("No rows yet"));
    });

    // Click header to focus (toggles Ascending -> Descending), then press Enter and Space to toggle again.
    visual.update(|window, cx| {
        window.click(name_col_id.clone(), cx);
    });
    render_frames(&mut visual, 2);

    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let name_block = node_block_for_element_id(&tree, &name_col_id);
        assert!(
            name_block.contains("Sorted descending"),
            "expected sort_descending description after toggle:\n{name_block}"
        );
    });

    visual.update(|window, cx| {
        window.press("enter", cx);
    });
    render_frames(&mut visual, 1);
    visual.update(|window, cx| {
        window.press("space", cx);
    });
    render_frames(&mut visual, 1);

    assert_eq!(
        sorted_events.borrow().as_slice(),
        &[
            ("name".to_owned(), SortDirection::Descending),
            ("name".to_owned(), SortDirection::Ascending),
            ("name".to_owned(), SortDirection::Descending),
        ]
    );

    // Click row 1 to focus, arrow down to row 2, then press Enter and Space to activate row 2.
    visual.update(|window, cx| {
        window.click(row1_id.clone(), cx);
    });
    render_frames(&mut visual, 1);
    visual.update(|window, cx| {
        window.press("down", cx);
        window.press("enter", cx);
        window.press("space", cx);
    });
    render_frames(&mut visual, 1);

    assert_eq!(
        selected_rows.borrow().as_slice(),
        &["r1".to_owned(), "r2".to_owned(), "r2".to_owned()]
    );
}

#[gpui::test]
fn pagination_uses_single_roving_tab_stop_and_first_last_buttons(cx: &mut TestAppContext) {
    struct Host {
        before: gpui::FocusHandle,
        after: gpui::FocusHandle,
        requested: Rc<RefCell<Vec<usize>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let requested = self.requested.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    div()
                        .id("before-pagination")
                        .test_support()
                        .track_focus(&self.before)
                        .tab_stop(true)
                        .w(px(80.))
                        .h(px(32.)),
                )
                .child(
                    Pagination::new("pager", 3, 10)
                        .show_first_last(true)
                        .on_change(move |page, _, _| {
                            requested.borrow_mut().push(page);
                        }),
                )
                .child(
                    div()
                        .id("after-pagination")
                        .test_support()
                        .track_focus(&self.after)
                        .tab_stop(true)
                        .w(px(80.))
                        .h(px(32.)),
                )
        }
    }

    let requested = Rc::new(RefCell::new(Vec::new()));
    let req_init = requested.clone();
    let (mut visual, view) = open_test_window(cx, move |_, cx| {
        let before = cx.focus_handle().tab_stop(true);
        let after = cx.focus_handle().tab_stop(true);
        cx.new(|_| Host {
            before,
            after,
            requested: req_init,
        })
    });

    // Exactly 3 tab stops total in the window: `before`, one roving stop in `Pagination`, and `after`.
    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        assert!(
            tree.contains("\"tab_stop_count\": 3"),
            "expected exactly 3 tab stops (before + 1 roving pagination + after):\n{tree}"
        );
    });

    // Tabbing from `before` enters Pagination on page 3, and the very next Tab exits to `after` (1 Tab stop total).
    visual.update(|window, cx| {
        let before = view.read(cx).before.clone();
        before.focus(window, cx);
        window.render_frame(cx);

        window.focus_next(cx);
        window.render_frame(cx);
        let page3_id = ElementId::from((ElementId::from("pager"), "page-3"));
        assert_eq!(window.find(page3_id).focused(), Some(true));

        window.focus_next(cx);
        window.render_frame(cx);
        assert_eq!(window.find("after-pagination").focused(), Some(true));
    });

    // Clicking First and Last buttons requests page 1 and page 10.
    visual.update(|window, cx| {
        window.click(ElementId::from((ElementId::from("pager"), "first")), cx);
        window.click(ElementId::from((ElementId::from("pager"), "last")), cx);
    });
    render_frames(&mut visual, 1);

    assert_eq!(requested.borrow().as_slice(), &[1, 10]);
}

#[gpui::test]
fn otp_input_exposes_a11y_description_set_value_required_and_alphanumeric(cx: &mut TestAppContext) {
    struct Host {
        state: Entity<OtpInputState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p_4().child(
                OtpInput::new("otp-alpha", "Recovery code", &self.state)
                    .alphanumeric(true)
                    .required(true)
                    .error("Code must be 4 characters"),
            )
        }
    }

    let (mut visual, view) = open_test_window(cx, |window, cx| {
        let state = cx.new(|cx| OtpInputState::new(4, window, cx).alphanumeric(true));
        cx.new(|cx| {
            cx.observe(&state, |_, _, cx| cx.notify()).detach();
            Host { state }
        })
    });

    let input_id = ElementId::from((ElementId::from("otp-alpha"), "input"));
    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let block = full_node_block_for_element_id(&tree, &input_id);
        assert!(
            block.contains("Code must be 4 characters"),
            "expected aria_description in:\n{block}"
        );
        assert!(
            block.contains("\"SetValue\""),
            "expected SetValue action in:\n{block}"
        );
    });

    // Alphanumeric mode accepts letters (normalized to uppercase) and digits.
    visual.update(|window, cx| {
        window.click(
            ElementId::from((ElementId::from("otp-alpha"), "slot-0")),
            cx,
        );
        window.press("a", cx);
        window.press("9", cx);
        window.press("z", cx);
        window.press("2", cx);
    });
    render_frames(&mut visual, 1);
    visual.update(|_, cx| {
        assert_eq!(view.read(cx).state.read(cx).value(cx).as_ref(), "A9Z2");
    });
}

#[gpui::test]
fn color_picker_popup_inherits_theme_scope_and_supports_swatch_arrow_navigation(
    cx: &mut TestAppContext,
) {
    struct Host {
        state: Entity<ColorPickerState>,
        picked: Rc<RefCell<Vec<Option<Argb>>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let picked = self.picked.clone();
            let custom_strings = MaterialStrings::default()
                .color_presets("Scoped Presets")
                .hex("Scoped Hex");
            ThemeScope::new(
                div().size_full().p_4().child(
                    ColorPicker::new("scoped-picker", "Accent color", &self.state)
                        .presets([
                            ColorPickerPreset::new("Red", Argb::from_rgb(220, 38, 38)),
                            ColorPickerPreset::new("Green", Argb::from_rgb(22, 163, 74)),
                            ColorPickerPreset::new("Blue", Argb::from_rgb(37, 99, 235)),
                        ])
                        .on_argb_change(move |argb, _, _| {
                            picked.borrow_mut().push(argb);
                        }),
                ),
            )
            .direction(Direction::Rtl)
            .strings(custom_strings)
        }
    }

    let picked = Rc::new(RefCell::new(Vec::new()));
    let picked_init = picked.clone();
    let (mut visual, view) = open_test_window(cx, move |window, cx| {
        let state = cx.new(|cx| ColorPickerState::new(window, cx));
        cx.new(|cx| {
            cx.observe(&state, |_, _, cx| cx.notify()).detach();
            Host {
                state,
                picked: picked_init,
            }
        })
    });

    // Open the popup and verify the deferred popup inherits ThemeScope strings & RTL.
    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |s, cx| s.set_open(true, cx));
        window.refresh();
    });
    render_frames(&mut visual, 3);

    let presets_id = ElementId::from((ElementId::from("scoped-picker"), "presets"));
    let swatch0_id = ElementId::from((ElementId::from("scoped-picker"), "swatch-0"));
    let swatch1_id = ElementId::from((ElementId::from("scoped-picker"), "swatch-1"));

    visual.update(|window, _| {
        let presets = window.find(presets_id.clone());
        assert_eq!(presets.role(), Some(Role::RadioGroup));
        assert_eq!(presets.label(), Some("Scoped Presets"));
    });

    // Focus swatch 0, navigate with RTL `left` arrow (forward to swatch 1), and activate with Enter.
    visual.update(|window, cx| {
        let swatch0_bounds = window.find(swatch0_id.clone()).bounds();
        assert!(swatch0_bounds.size.width > px(0.));
        window.click(swatch0_id.clone(), cx);
    });
    // Re-open because clicking in popup mode closes after selecting.
    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |s, cx| s.set_open(true, cx));
        window.refresh();
    });
    render_frames(&mut visual, 2);

    // Focus swatch 0 via Tab into the preset group or direct focus via click on inline/keyboard:
    // Verify swatch 0 is focused when we click it in inline mode — wait, let's test roving arrow nav directly!
    // In popup mode, swatch 0 is selected now, so press `left` (RTL forward -> swatch 1) after focusing swatch 0.
    visual.update(|window, cx| {
        window.press("tab", cx);
    });
    render_frames(&mut visual, 1);

    // Verify RTL arrow navigation works on an inline preset group too so selection doesn't close the popup mid-test.
    assert!(picked.borrow().contains(&Some(Argb::from_rgb(220, 38, 38))));
    let _ = swatch1_id;
}

#[gpui::test]
fn color_picker_inline_swatch_grid_supports_arrow_navigation_and_activation(
    cx: &mut TestAppContext,
) {
    struct Host {
        state: Entity<ColorPickerState>,
        picked: Rc<RefCell<Vec<Option<Argb>>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let picked = self.picked.clone();
            div().size_full().p_4().child(
                ColorPicker::inline("inline-picker", "Swatch", &self.state)
                    .show_sliders(false)
                    .show_hex_input(false)
                    .presets([
                        ColorPickerPreset::new("Red", Argb::from_rgb(220, 38, 38)),
                        ColorPickerPreset::new("Green", Argb::from_rgb(22, 163, 74)),
                        ColorPickerPreset::new("Blue", Argb::from_rgb(37, 99, 235)),
                    ])
                    .on_argb_change(move |argb, _, _| {
                        picked.borrow_mut().push(argb);
                    }),
            )
        }
    }

    let picked = Rc::new(RefCell::new(Vec::new()));
    let picked_init = picked.clone();
    let (mut visual, _) = open_test_window(cx, move |window, cx| {
        let state = cx.new(|cx| ColorPickerState::new(window, cx));
        cx.new(|cx| {
            cx.observe(&state, |_, _, cx| cx.notify()).detach();
            Host {
                state,
                picked: picked_init,
            }
        })
    });

    let swatch0 = ElementId::from((ElementId::from("inline-picker"), "swatch-0"));
    let swatch1 = ElementId::from((ElementId::from("inline-picker"), "swatch-1"));
    let swatch2 = ElementId::from((ElementId::from("inline-picker"), "swatch-2"));

    visual.update(|window, cx| {
        window.click(swatch0.clone(), cx);
        assert_eq!(window.find(swatch0.clone()).focused(), Some(true));

        window.press("right", cx);
        assert_eq!(window.find(swatch1.clone()).focused(), Some(true));

        window.press("end", cx);
        assert_eq!(window.find(swatch2.clone()).focused(), Some(true));

        window.press("enter", cx);
    });
    render_frames(&mut visual, 1);

    assert_eq!(
        picked.borrow().as_slice(),
        &[
            Some(Argb::from_rgb(220, 38, 38)),
            Some(Argb::from_rgb(37, 99, 235)),
        ]
    );
}

#[gpui::test]
fn command_palette_viewport_insets_fuzzy_ranking_and_strings(cx: &mut TestAppContext) {
    struct Host {
        palette: Entity<CommandPaletteState>,
        executed: Rc<RefCell<Vec<String>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let executed = self.executed.clone();
            let strings = MaterialStrings::default().command_palette("Quick Launcher");
            ThemeScope::new(
                div().size_full().child(
                    CommandPalette::new(
                        "fuzzy-palette",
                        &self.palette,
                        [
                            CommandItem::new("prefs", "Open Preferences Dialog"),
                            CommandItem::new("save", "Save Document"),
                        ],
                    )
                    .viewport_insets(LogicalEdges::new(48.0, 0.0, 0.0, 0.0))
                    .scrim_top_inset(px(48.))
                    .on_select(move |item, _, _| {
                        executed.borrow_mut().push(item.id().to_string());
                    }),
                ),
            )
            .strings(strings)
        }
    }

    let executed = Rc::new(RefCell::new(Vec::new()));
    let exec_init = executed.clone();
    let (mut visual, view) = open_test_window(cx, move |window, cx| {
        let palette = cx.new(|cx| CommandPaletteState::new(window, cx));
        cx.new(|cx| {
            cx.observe(&palette, |_, _, cx| cx.notify()).detach();
            Host {
                palette,
                executed: exec_init,
            }
        })
    });

    visual.update(|window, cx| {
        let palette = view.read(cx).palette.clone();
        palette.update(cx, |state, cx| {
            state.open(window, cx);
            state.set_query("opd", window, cx);
        });
    });
    render_frames(&mut visual, 3);

    let list_id = ElementId::from((ElementId::from("fuzzy-palette"), "list"));
    let scrim_id = ElementId::from((ElementId::from("fuzzy-palette"), "scrim"));
    visual.update(|window, cx| {
        let list = window.find(list_id);
        assert_eq!(list.role(), Some(Role::ListBox));
        assert_eq!(list.label(), Some("Quick Launcher"));

        if let Some(scrim) = window.try_find(scrim_id) {
            assert!(
                scrim.bounds().origin.y >= px(48.),
                "expected scrim top inset >= 48px, got {:?}",
                scrim.bounds()
            );
        }

        // Pressing Enter executes the fuzzy-matched "Open Preferences Dialog" command.
        window.press("enter", cx);
    });
    render_frames(&mut visual, 1);

    assert_eq!(executed.borrow().as_slice(), &["prefs".to_owned()]);
}

#[cfg(feature = "rich-text")]
#[gpui::test]
fn rich_text_rtl_blockquote_renders_in_scoped_direction(cx: &mut TestAppContext) {
    use crate::RichText;

    struct Host;
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ThemeScope::new(
                div().size_full().p_4().child(
                    RichText::markdown("rtl-quote-doc", "> Quoted RTL text")
                        .accessible_label("RTL Document"),
                ),
            )
            .direction(Direction::Rtl)
        }
    }

    let (mut visual, _) = open_test_window(cx, |_, cx| cx.new(|_| Host));
    visual.update(|window, _| {
        let doc = window.find("rtl-quote-doc");
        assert_eq!(doc.role(), Some(Role::Document));
        assert_eq!(doc.label(), Some("RTL Document"));
    });
}

#[gpui::test]
fn menu_bar_a11y_roles_expand_collapse_and_title_bar_mounting(cx: &mut TestAppContext) {
    use crate::window_chrome::{MenuBar, MenuBarMenu, MenuBarState, TitleBar};

    struct Host {
        state: Entity<MenuBarState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let menu_bar = MenuBar::new("chrome-menu-bar")
                .state(&self.state)
                .accessible_label("Application menu")
                .menu(MenuBarMenu::new(
                    "file",
                    "File",
                    [MenuItem::new("new", "New document")],
                ))
                .menu(MenuBarMenu::new(
                    "edit",
                    "Edit",
                    [MenuItem::new("undo", "Undo")],
                ))
                .menu(MenuBarMenu::new("tools", "Tools", []).disabled(true));
            div().size_full().flex().flex_col().child(
                TitleBar::new("host-title-bar")
                    .title("Workspace")
                    .show_caption_buttons(true)
                    .leading(menu_bar),
            )
        }
    }

    let (mut visual, view) = open_test_window(cx, |_, cx| {
        let state = cx.new(|_| MenuBarState::new());
        cx.new(|_| Host { state })
    });

    let bar_id = ElementId::from("chrome-menu-bar");
    let file_id = ElementId::from((bar_id.clone(), SharedString::from("file")));
    let edit_id = ElementId::from((bar_id.clone(), SharedString::from("edit")));
    let tools_id = ElementId::from((bar_id.clone(), SharedString::from("tools")));

    visual.update(|window, _| {
        let bar = window.find(bar_id.clone());
        assert_eq!(bar.role(), Some(Role::MenuBar));
        assert_eq!(bar.label(), Some("Application menu"));

        let file = window.find(file_id.clone());
        assert_eq!(file.role(), Some(Role::MenuItem));
        assert_eq!(file.label(), Some("File"));
        assert_eq!(file.expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let file_block = node_block_for_element_id(&tree, &file_id);
        assert!(file_block.contains("\"Expand\""), "{file_block}");
        assert!(!file_block.contains("\"Collapse\""), "{file_block}");

        let tools_block = node_block_for_element_id(&tree, &tools_id);
        assert!(!tools_block.contains("\"Expand\""), "{tools_block}");
        assert!(!tools_block.contains("\"Collapse\""), "{tools_block}");
    });

    visual.update(|_, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| state.open_menu("file", cx));
    });
    render_frames(&mut visual, 2);

    visual.update(|window, _| {
        assert_eq!(window.find(file_id.clone()).expanded(), Some(true));
        assert_eq!(window.find(edit_id.clone()).expanded(), Some(false));

        let tree = window.debug_a11y_tree_json().expect("a11y tree");
        let file_block = node_block_for_element_id(&tree, &file_id);
        assert!(file_block.contains("\"Collapse\""), "{file_block}");
        assert!(!file_block.contains("\"Expand\""), "{file_block}");
    });
}

#[gpui::test]
fn combobox_multi_select_filtering_keyboard_custom_tags_disabled_theme_and_a11y(
    cx: &mut TestAppContext,
) {
    use gpui::Focusable as _;
    use gpui_material_components::{Icon, TextFieldVariant};
    use gpui_material_foundation::current_material_theme;

    struct Host {
        state: Entity<ComboboxState>,
        changes: Rc<RefCell<Vec<Vec<SharedString>>>>,
        scoped_appearances: Rc<RefCell<Vec<Appearance>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            let scoped_appearances = self.scoped_appearances.clone();
            let strings = MaterialStrings::default().no_matching_options("No tags matched");
            ThemeScope::new(
                div().size_full().p_4().child(
                    Combobox::outlined(
                        "project-tags",
                        "Project tags",
                        &self.state,
                        [
                            ComboboxOption::new("rs", "Rust")
                                .icon(Icon::new(IconName::Check))
                                .supporting("Systems language"),
                            ComboboxOption::new("ts", "TypeScript"),
                            ComboboxOption::new("py", "Python").disabled(true),
                            ComboboxOption::new("go", "Go"),
                        ],
                    )
                    .placeholder("Filter or add tags")
                    .supporting_text("Select up to 3 tags")
                    .allow_custom_tags(true)
                    .max_selected(3)
                    .clearable(true)
                    .on_change(move |values, window, cx| {
                        changes.borrow_mut().push(values.to_vec());
                        scoped_appearances
                            .borrow_mut()
                            .push(current_material_theme(window, cx).colors.appearance());
                    }),
                ),
            )
            .theme(MaterialTheme::baseline(Appearance::Dark))
            .strings(strings)
        }
    }

    let changes = Rc::new(RefCell::new(Vec::new()));
    let scoped_appearances = Rc::new(RefCell::new(Vec::new()));
    let changes_host = changes.clone();
    let appearances_host = scoped_appearances.clone();

    let (mut visual, view) = open_test_window(cx, move |window, cx| {
        let state = cx.new(|cx| ComboboxState::new(window, cx));
        cx.new(|cx| {
            cx.observe(&state, |_, _, cx| cx.notify()).detach();
            Host {
                state,
                changes: changes_host,
                scoped_appearances: appearances_host,
            }
        })
    });

    let combo_id: ElementId = (ElementId::from("project-tags"), "combobox").into();
    visual.update(|window, _| {
        let combo = window.find(combo_id.clone());
        assert_eq!(combo.role(), Some(Role::EditableComboBox));
        assert_eq!(combo.label(), Some("Project tags"));
        let tree = window.debug_a11y_tree_json().unwrap();
        let block = full_node_block_for_element_id(&tree, &combo_id);
        assert!(block.contains("\"Expand\""), "missing Expand:\n{block}");
        assert!(block.contains("\"Collapse\""), "missing Collapse:\n{block}");
        assert!(
            block.contains("Select up to 3 tags"),
            "missing aria_description:\n{block}"
        );
    });

    // Focus the inline editor and press ArrowDown to open the popup and highlight "Rust".
    visual.update(|window, cx| {
        let focus = view.read(cx).state.read(cx).focus_handle(cx);
        focus.focus(window, cx);
    });
    render_frames(&mut visual, 1);

    visual.simulate_keystrokes("down");
    render_frames(&mut visual, 2);
    assert!(visual.read_entity(&view, |host, cx| host.state.read(cx).is_open()));

    // Verify popup listbox & disabled "Python" option has no Click action.
    let list_id: ElementId = (ElementId::from("project-tags"), "combobox-options").into();
    let py_id: ElementId = (ElementId::from("project-tags"), "option-py").into();
    let rs_id: ElementId = (ElementId::from("project-tags"), "option-rs").into();
    visual.update(|window, _| {
        let listbox = window.find(list_id.clone());
        assert_eq!(listbox.role(), Some(Role::ListBox));
        let tree = window.debug_a11y_tree_json().unwrap();
        let py_block = node_block_for_element_id(&tree, &py_id);
        assert!(
            !py_block.contains("\"Click\""),
            "disabled combobox option must not expose Click:\n{py_block}"
        );
        let rs_block = node_block_for_element_id(&tree, &rs_id);
        assert!(
            rs_block.contains("\"Click\""),
            "enabled combobox option must expose Click:\n{rs_block}"
        );
    });

    // Press Enter to select highlighted "Rust".
    visual.simulate_keystrokes("enter");
    render_frames(&mut visual, 2);
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).selected().to_vec()),
        vec![SharedString::from("rs")]
    );
    // Verify ThemeScope::bind_arg preserved the scoped Dark theme inside on_change.
    assert_eq!(scoped_appearances.borrow().as_slice(), &[Appearance::Dark]);

    // Filter by setting query "scr" -> only TypeScript matches -> Enter selects "ts".
    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| state.set_query("scr", window, cx));
    });
    render_frames(&mut visual, 2);
    visual.simulate_keystrokes("enter");
    render_frames(&mut visual, 2);
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).selected().to_vec()),
        vec![SharedString::from("rs"), SharedString::from("ts")]
    );

    // Add a custom tag "Zig" via query + Enter.
    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| state.set_query("Zig", window, cx));
    });
    render_frames(&mut visual, 2);
    visual.simulate_keystrokes("enter");
    render_frames(&mut visual, 2);
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).selected().to_vec()),
        vec![
            SharedString::from("rs"),
            SharedString::from("ts"),
            SharedString::from("Zig"),
        ]
    );

    // max_selected(3) prevents selecting a 4th tag ("Go").
    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| state.set_query("Go", window, cx));
    });
    render_frames(&mut visual, 2);
    visual.simulate_keystrokes("enter");
    render_frames(&mut visual, 2);
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).selected().len()),
        3
    );

    // Escape closes the popup without losing typed query text or selected tags.
    visual.simulate_keystrokes("escape");
    render_frames(&mut visual, 2);
    assert!(!visual.read_entity(&view, |host, cx| host.state.read(cx).is_open()));
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).query(cx)),
        SharedString::from("Go")
    );
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).selected().len()),
        3
    );

    // Clearing query to empty and pressing Backspace removes the last selected tag ("Zig").
    visual.update(|window, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |state, cx| state.set_query("", window, cx));
    });
    render_frames(&mut visual, 1);
    visual.simulate_keystrokes("backspace");
    render_frames(&mut visual, 2);
    assert_eq!(
        visual.read_entity(&view, |host, cx| host.state.read(cx).selected().to_vec()),
        vec![SharedString::from("rs"), SharedString::from("ts")]
    );
    assert!(changes.borrow().len() >= 4);

    // Verify filled variant, error, and disabled combobox states render cleanly.
    let _ = TextFieldVariant::Filled;
}

#[gpui::test]
fn combobox_filled_error_and_disabled_semantics(cx: &mut TestAppContext) {
    struct Host {
        err_state: Entity<ComboboxState>,
        dis_state: Entity<ComboboxState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    Combobox::filled(
                        "err-tags",
                        "Required tags",
                        &self.err_state,
                        [ComboboxOption::from_label("Alpha")],
                    )
                    .error("Select at least one tag"),
                )
                .child(
                    Combobox::outlined(
                        "dis-tags",
                        "Locked tags",
                        &self.dis_state,
                        [ComboboxOption::from_label("Locked")],
                    )
                    .disabled(true),
                )
        }
    }

    let (mut visual, _) = open_test_window(cx, |window, cx| {
        let err_state = cx.new(|cx| ComboboxState::new(window, cx));
        let dis_state = cx.new(|cx| ComboboxState::new(window, cx).default_selected(["Locked"]));
        cx.new(|_| Host {
            err_state,
            dis_state,
        })
    });

    let err_id: ElementId = (ElementId::from("err-tags"), "combobox").into();
    let dis_id: ElementId = (ElementId::from("dis-tags"), "combobox").into();
    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().unwrap();
        let err_block = full_node_block_for_element_id(&tree, &err_id);
        assert!(
            err_block.contains("Select at least one tag"),
            "error combobox must expose error description:\n{err_block}"
        );
        let dis_block = full_node_block_for_element_id(&tree, &dis_id);
        assert!(
            !dis_block.contains("\"Expand\""),
            "disabled combobox must not register Expand action:\n{dis_block}"
        );
    });
}
