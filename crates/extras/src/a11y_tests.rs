use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Point,
    Render, Role, SharedString, Styled as _, TestAppContext, VisualTestContext, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use gpui_material_components::{IconName, MenuItem};
use gpui_material_foundation::{
    MaterialRoot,
    test::{TestAppContextExt as _, TestQueryExt as _, TestWindowExt as _},
};
use gpui_material_theme::{Appearance, Argb, MaterialTheme};
use jiff::civil::{Date, Time};

use crate::{
    Accordion, AccordionItem, AccordionMode, ButtonGroup, ButtonGroupItem, Collapsible,
    ColorPicker, ColorPickerState, CommandItem, CommandPalette, CommandPaletteState, SearchBar,
    SearchEvent, SearchOutcome, SearchResult, SearchState, SplitButton, Toolbar, ToolbarAction,
    data_views::{Tree, TreeNode, TreeState},
    date_time::{
        DatePicker, DatePickerState, DatePickerVariant, DateSelection, TimePicker, TimePickerState,
    },
};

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
