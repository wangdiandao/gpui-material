use gpui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_material::{
    AppBar, AppBarAlignment, AppBarColumn, AppBarItem, AppBarRow, AppBarScrollBehavior,
    AppBarScrollState, AppBarVariant, Badge, BottomAppBar, BreadcrumbItem, Breadcrumbs, Button,
    ButtonVariant, DialogState, Divider, Fab, Icon, IconButton, IconName, LogicalEdges,
    NavigationBar, NavigationBarArrangement, NavigationBarLayout, NavigationDrawer,
    NavigationDrawerMode, NavigationItem, NavigationItemIconPosition, NavigationItems,
    NavigationRail, NavigationRailColors, NavigationRailShapes, NavigationRailState,
    RailModalOptions, RailMode, Scaffold, StepItem, StepStatus, Stepper, StepperOrientation,
    TabIndicatorStyle, TabIndicatorWidth, TabVariant, Tabs, Text,
    theme::{ColorRole, CornerRole, CornerShape, TypeRole},
};

use crate::story::{Story, section, stack};

#[cfg(all(test, feature = "test-support"))]
mod app_bar_tests;

#[cfg(all(test, feature = "test-support"))]
mod bar_tests;

#[cfg(all(test, feature = "test-support"))]
mod bottom_app_bar_tests;

#[cfg(all(test, feature = "test-support"))]
mod breadcrumbs_tests;

#[cfg(all(test, feature = "test-support"))]
mod drawer_tests;

#[cfg(all(test, feature = "test-support"))]
mod stepper_tests;

#[cfg(all(test, feature = "test-support"))]
mod tabs_tests;

#[cfg(all(test, feature = "test-support"))]
mod rail_tests;

const DESTINATIONS: &[(&str, &str, IconName)] = &[
    ("inbox", "Inbox", IconName::Inbox),
    ("favorites", "Favorites", IconName::Favorite),
    ("archive", "Archive", IconName::Archive),
    ("documents", "Documents", IconName::Description),
    ("notifications", "Notifications", IconName::Notifications),
    ("info", "Information", IconName::Info),
];

pub(crate) struct NavigationExamples {
    story: Story,
    selected: SharedString,
    rail_state: Entity<NavigationRailState>,
    standard_drawer_open: bool,
    font_scale: f32,
    modal: Entity<DialogState>,
    scroll: ScrollHandle,
    tab_scroll: ScrollHandle,
    app_bar_scroll: Entity<AppBarScrollState>,
    bottom_bar_scroll: Entity<AppBarScrollState>,
    active_step: usize,
    vertical_step: usize,
    bottom_bar_action: SharedString,
    breadcrumb_selected: SharedString,
}

impl NavigationExamples {
    pub(crate) fn new(story: Story, cx: &mut Context<Self>) -> Self {
        Self {
            story,
            selected: "inbox".into(),
            rail_state: cx.new(|_| NavigationRailState::default()),
            standard_drawer_open: true,
            font_scale: 1.,
            modal: cx.new(DialogState::new),
            scroll: ScrollHandle::new(),
            tab_scroll: ScrollHandle::new(),
            app_bar_scroll: cx.new(|_| AppBarScrollState::new()),
            bottom_bar_scroll: cx.new(|_| AppBarScrollState::new()),
            active_step: 1,
            vertical_step: 0,
            bottom_bar_action: "Ready".into(),
            breadcrumb_selected: "q4-plan".into(),
        }
    }

    fn items(
        &self,
        id: &'static str,
        label: &'static str,
        count: usize,
        icons: bool,
        close_modal: bool,
        cx: &mut Context<Self>,
    ) -> NavigationItems {
        NavigationItems::new(
            id,
            label,
            DESTINATIONS.iter().take(count).map(|&(id, label, glyph)| {
                let item = NavigationItem::new(id, label).disabled(id == "favorites");
                if icons {
                    item.icon(Icon::new(glyph))
                } else {
                    item
                }
            }),
        )
        .selected(self.selected.clone())
        .font_scale(self.font_scale)
        .on_select(cx.listener(move |this, id: &SharedString, window, cx| {
            this.selected = id.clone();
            if close_modal {
                this.modal.update(cx, |state, cx| state.close(window, cx));
            }
            cx.notify();
        }))
    }

    fn tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let custom = NavigationItems::new(
            "workspace-tabs",
            "Workspace tabs",
            [
                NavigationItem::new("inbox", "Messages")
                    .icon(Icon::new(IconName::Inbox))
                    .icon_position(NavigationItemIconPosition::Start)
                    .badge(
                        Badge::standalone()
                            .content("workspace-count", "3")
                            .accessible_label("workspace-status", "3 unread messages"),
                    ),
                NavigationItem::new("favorites", "Starred").disabled(true),
                NavigationItem::new("archive", "Shared papers")
                    .label_content(div().child("Shared papers")),
            ],
        )
        .selected(self.selected.clone())
        .font_scale(self.font_scale)
        .on_select(cx.listener(|this, id: &SharedString, _, cx| {
            this.selected = id.clone();
            cx.notify();
        }));
        stack()
            .child(section("Fixed primary").child(Tabs::new(self.items(
                "fixed-primary",
                "Fixed primary tabs",
                3,
                true,
                false,
                cx,
            ))))
            .child(
                section("Fixed secondary").child(
                    Tabs::new(self.items(
                        "fixed-secondary",
                        "Fixed secondary tabs",
                        3,
                        false,
                        false,
                        cx,
                    ))
                    .variant(TabVariant::Secondary),
                ),
            )
            .child(
                section("Scrolling primary")
                    .description(
                        "Scroll the tab strip or use the arrow keys to reach more destinations.",
                    )
                    .child(
                        div().max_w(px(320.)).child(
                            Tabs::new(self.items(
                                "scroll-tabs",
                                "Scrolling tabs",
                                6,
                                true,
                                false,
                                cx,
                            ))
                            .scrollable(true),
                        ),
                    ),
            )
            .child(
                section("Scrolling secondary").child(
                    Tabs::new(custom)
                        .variant(TabVariant::Secondary)
                        .scrollable(true)
                        .scroll_handle(&self.tab_scroll)
                        .edge_padding(px(12.))
                        .min_tab_width(px(112.))
                        .divider(Divider::horizontal())
                        .indicator_style(TabIndicatorStyle {
                            width: TabIndicatorWidth::Content,
                            height: Some(px(3.)),
                            shape: Some(CornerShape::Full),
                            ..Default::default()
                        }),
                ),
            )
            .into_any_element()
    }

    fn bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let centered = NavigationItems::new(
            "horizontal-bar",
            "Centered navigation",
            [
                NavigationItem::new("inbox", "Inbox")
                    .icon(Icon::new(IconName::Inbox))
                    .badge(
                        Badge::standalone()
                            .content("inbox-count", "3")
                            .accessible_label("inbox-status", "3 unread messages"),
                    ),
                NavigationItem::new("favorites", "Favorites")
                    .icon(Icon::new(IconName::Favorite))
                    .disabled(true),
                NavigationItem::new("archive", "Archive")
                    .icon(Icon::new(IconName::Archive))
                    .icon_position(NavigationItemIconPosition::Top)
                    .label_content(div().child("Archive")),
            ],
        )
        .selected(self.selected.clone())
        .font_scale(self.font_scale)
        .on_select(cx.listener(|this, id: &SharedString, _, cx| {
            this.selected = id.clone();
            cx.notify();
        }));
        stack()
            .child(
                section("Vertical items").child(NavigationBar::new(self.items(
                    "vertical-bar",
                    "Vertical navigation",
                    3,
                    true,
                    false,
                    cx,
                ))),
            )
            .child(
                section("Centered items").child(
                    NavigationBar::new(centered)
                        .layout(NavigationBarLayout::Horizontal)
                        .arrangement(NavigationBarArrangement::Centered),
                ),
            )
            .into_any_element()
    }

    fn rail(&self, cx: &mut Context<Self>) -> AnyElement {
        let modal = self.modal.clone();
        let rail = self.rail_state.clone();
        let hide = rail.clone();
        let mode = rail.read(cx).target_value();
        let fab_owner = cx.weak_entity();
        let items = NavigationItems::new(
            "rail-items",
            "Destinations",
            DESTINATIONS.iter().map(|&(id, label, glyph)| {
                let item = NavigationItem::new(id, label)
                    .icon(Icon::new(glyph))
                    .disabled(id == "favorites");
                if id == "inbox" {
                    item.badge(
                        Badge::standalone()
                            .accessible_label("rail-unread-status", "Unread updates"),
                    )
                    .indicator_padding(
                        LogicalEdges {
                            start: 12.,
                            end: 12.,
                            top: 4.,
                            bottom: 4.,
                        },
                        LogicalEdges {
                            start: 18.,
                            end: 12.,
                            top: 4.,
                            bottom: 4.,
                        },
                    )
                } else {
                    item
                }
            }),
        )
        .selected(self.selected.clone())
        .on_select(cx.listener(|this, id: &SharedString, _, cx| {
            this.selected = id.clone();
            cx.notify();
        }));
        let toolbar = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("rail-modal-open", "Open modal rail")
                    .variant(ButtonVariant::Outlined)
                    .on_activate(move |window, cx| {
                        modal.update(cx, |state, cx| state.open(window, cx));
                    }),
            )
            .child(
                Button::new(
                    "rail-toggle",
                    if mode == RailMode::Expanded {
                        "Collapse rail"
                    } else {
                        "Expand rail"
                    },
                )
                .variant(ButtonVariant::Outlined)
                .on_activate(move |_, cx| {
                    rail.update(cx, |state, cx| state.toggle(cx));
                }),
            )
            .child(
                Button::new(
                    "rail-visibility",
                    if mode == RailMode::Hidden {
                        "Show rail"
                    } else {
                        "Hide rail"
                    },
                )
                .variant(ButtonVariant::Text)
                .on_activate(move |_, cx| {
                    hide.update(cx, |state, cx| {
                        if state.target_value() == RailMode::Hidden {
                            state.collapse(cx);
                        } else {
                            state.hide(cx);
                        }
                    });
                }),
            );
        let selected = DESTINATIONS
            .iter()
            .find(|(id, _, _)| *id == self.selected.as_ref())
            .map_or("Inbox", |(_, label, _)| *label);
        section("Inline and modal rails")
            .child(toolbar)
            .child(
                div()
                    .flex()
                    .h(px(288.))
                    .min_w_0()
                    .gap_2()
                    .child(
                        NavigationRail::new("standard-rail", items)
                            .state(&self.rail_state)
                            .shapes(NavigationRailShapes {
                                expanded: Some(CornerRole::Medium.shape()),
                                ..Default::default()
                            })
                            .divider_after("archive", Divider::horizontal())
                            .title("Workspace")
                            .fab(
                                Fab::new(
                                    "rail-create",
                                    "Create document",
                                    Icon::new(IconName::Add),
                                )
                                .on_activate(move |_, cx| {
                                    fab_owner
                                        .update(cx, |this, cx| {
                                            this.selected = "documents".into();
                                            cx.notify();
                                        })
                                        .ok();
                                }),
                            )
                            .footer(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(Divider::horizontal())
                                    .child(
                                        div().px_3().py_1().child(
                                            Text::new(if mode == RailMode::Expanded {
                                                "Storage: 64% used"
                                            } else {
                                                "64%"
                                            })
                                            .id("rail-footer-status")
                                            .role(TypeRole::LabelSmall)
                                            .muted(),
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .pt_3()
                            .child(Text::new(selected).role(TypeRole::TitleMedium).wrap()),
                    ),
            )
            .child(
                NavigationRail::new(
                    "modal-rail",
                    self.items("modal-rail-items", "Modal destinations", 6, true, true, cx),
                )
                .mode(RailMode::Hidden)
                .modal_state(&self.modal)
                .modal_options(RailModalOptions {
                    placement: gpui_material::SheetPlacement::Detached,
                    ..Default::default()
                })
                .colors(NavigationRailColors {
                    scrim_opacity: Some(0.25),
                    ..Default::default()
                })
                .title("Workspace navigation"),
            )
            .into_any_element()
    }

    fn app_bar(&self) -> AnyElement {
        let scroll = self.scroll.clone();
        stack()
            .child(
                section("Small and centered")
                    .child(AppBar::new("small-app-bar", "Inbox"))
                    .child(
                        AppBar::new("centered-app-bar", "Favorites")
                            .variant(AppBarVariant::Centered),
                    ),
            )
            .child(
                section("Medium flexible").child(
                    AppBar::new("medium-app-bar", "Shared documents")
                        .variant(AppBarVariant::MediumFlexible)
                        .subtitle("Workspace"),
                ),
            )
            .child(
                section("Two rows and responsive actions")
                    .child(
                        AppBar::new("two-row-app-bar", "Project workspace")
                            .variant(AppBarVariant::TwoRows)
                            .title_max_lines(2)
                            .subtitle_content(
                                Text::new("Design and engineering").role(TypeRole::BodyMedium),
                            )
                            .subtitle_alignment(AppBarAlignment::End)
                            .expanded_height(px(152.))
                            .logo(Icon::new(IconName::Description).size(px(22.)))
                            .actions(
                                AppBarRow::new(
                                    "workspace-app-bar-actions",
                                    [
                                        AppBarItem::clickable(
                                            "workspace-favorite",
                                            "Favorite workspace",
                                            || Icon::new(IconName::Favorite),
                                        ),
                                        AppBarItem::clickable(
                                            "workspace-notifications",
                                            "Workspace notifications",
                                            || Icon::new(IconName::Notifications),
                                        ),
                                        AppBarItem::clickable(
                                            "workspace-details",
                                            "Workspace details",
                                            || Icon::new(IconName::Info),
                                        ),
                                    ],
                                )
                                .max_item_count(2)
                                .overflow_label("More workspace actions"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                Text::new("Vertical action strip (AppBarColumn)")
                                    .id("app-bar-column-label")
                                    .role(TypeRole::BodySmall)
                                    .color(ColorRole::OnSurfaceVariant),
                            )
                            .child(
                                div().h(px(120.)).child(
                                    AppBarColumn::new(
                                        "workspace-app-bar-column",
                                        [
                                            AppBarItem::clickable(
                                                "column-search",
                                                "Search workspace",
                                                || Icon::new(IconName::Search),
                                            ),
                                            AppBarItem::clickable(
                                                "column-favorite",
                                                "Favorite workspace",
                                                || Icon::new(IconName::Favorite),
                                            ),
                                            AppBarItem::clickable(
                                                "column-details",
                                                "Workspace details",
                                                || Icon::new(IconName::Info),
                                            ),
                                        ],
                                    )
                                    .max_item_count(2)
                                    .overflow_label("More vertical actions"),
                                ),
                            ),
                    ),
            )
            .child(
                section("Large flexible")
                    .description("Scroll the example content to collapse the app bar.")
                    .child(
                        div()
                            .h(px(320.))
                            .flex()
                            .flex_col()
                            .child(
                                AppBar::new(
                                    "large-app-bar",
                                    "Documents shared across your workspace",
                                )
                                .variant(AppBarVariant::LargeFlexible)
                                .subtitle("Workspace")
                                .font_scale(self.font_scale)
                                .navigation(
                                    IconButton::new(
                                        "app-bar-back",
                                        "Scroll to top",
                                        Icon::new(IconName::ArrowForward)
                                            .mirror_in_rtl(true)
                                            .rotate(gpui::radians(std::f32::consts::PI)),
                                    )
                                    .on_activate(
                                        move |window, _| {
                                            scroll.set_offset(gpui::point(px(0.), px(0.)));
                                            window.refresh();
                                        },
                                    ),
                                )
                                .track_scroll(&self.scroll)
                                .scroll_state(&self.app_bar_scroll)
                                .scroll_behavior(AppBarScrollBehavior::EnterAlways),
                            )
                            .child(
                                div()
                                    .id("app-bar-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .occlude()
                                    .track_scroll(&self.scroll)
                                    .children(
                                        DESTINATIONS.iter().cycle().take(24).enumerate().map(
                                            |(index, (_, title, _))| {
                                                div().p_3().child(
                                                    Text::new(*title).id(("app-bar-line", index)),
                                                )
                                            },
                                        ),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
    fn bottom_app_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let on_search = cx.entity();
        let on_archive = cx.entity();
        let on_add = cx.entity();
        let bar = BottomAppBar::new("gallery-bottom-app-bar")
            .action(
                IconButton::new("bottom-search", "Search", Icon::new(IconName::Search))
                    .on_activate(move |_, cx| {
                        on_search.update(cx, |this, cx| {
                            this.bottom_bar_action = "Search activated".into();
                            cx.notify();
                        });
                    }),
            )
            .action(
                IconButton::new("bottom-archive", "Archive", Icon::new(IconName::Archive))
                    .on_activate(move |_, cx| {
                        on_archive.update(cx, |this, cx| {
                            this.bottom_bar_action = "Archive activated".into();
                            cx.notify();
                        });
                    }),
            )
            .fab(
                Fab::new("bottom-fab", "Create", Icon::new(IconName::Add)).on_activate(
                    move |_, cx| {
                        on_add.update(cx, |this, cx| {
                            this.bottom_bar_action = "FAB activated".into();
                            cx.notify();
                        });
                    },
                ),
            )
            .scroll_behavior(AppBarScrollBehavior::EnterAlways, &self.bottom_bar_scroll)
            .track_scroll(&self.scroll);

        stack()
            .child(
                section("Bottom app bar in Scaffold")
                    .description(
                        "Dock leading icon actions and a trailing FAB along the bottom edge.",
                    )
                    .child(Text::new(self.bottom_bar_action.clone()).role(TypeRole::BodySmall))
                    .child(
                        div().h(px(260.)).w_full().child(
                            Scaffold::new(
                                "bottom-app-bar-scaffold",
                                div()
                                    .id("bottom-bar-scroll-content")
                                    .size_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .children((1..=12).map(|i| {
                                        div().p_3().child(Text::new(format!("Document item {i}")))
                                    })),
                            )
                            .bottom_bar(bar),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn drawer(&self, cx: &mut Context<Self>) -> AnyElement {
        let open_modal = self.modal.clone();
        let toggle_standard = cx.entity();
        let standard_open = self.standard_drawer_open;
        let make_drawer_items = |id: &'static str, close_modal: bool| {
            NavigationItems::new(id, "Workspace navigation", [])
                .selected(self.selected.clone())
                .on_select(cx.listener(move |this, id: &SharedString, window, cx| {
                    this.selected = id.clone();
                    if close_modal {
                        this.modal.update(cx, |state, cx| state.close(window, cx));
                    }
                    cx.notify();
                }))
        };
        let populate = |drawer: NavigationDrawer| {
            drawer
                .headline("Workspace")
                .section(
                    "Mail",
                    [
                        NavigationItem::new("inbox", "Inbox")
                            .icon(Icon::new(IconName::Inbox))
                            .badge(
                                Badge::standalone()
                                    .content("drawer-inbox-count", "12")
                                    .accessible_label("drawer-inbox-unread", "12 unread"),
                            ),
                        NavigationItem::new("archive", "Archive")
                            .icon(Icon::new(IconName::Archive)),
                        NavigationItem::new("favorites", "Starred")
                            .icon(Icon::new(IconName::Favorite))
                            .disabled(true),
                    ],
                )
                .divider()
                .section(
                    "Resources",
                    [
                        NavigationItem::new("documents", "Documents")
                            .icon(Icon::new(IconName::Description)),
                        NavigationItem::new("notifications", "Notifications")
                            .icon(Icon::new(IconName::Notifications)),
                    ],
                )
        };

        stack()
            .child(
                section("Standard navigation drawer")
                    .description("Docked 360 dp drawer with animated open/close width transitions, grouped sections, dividers, and pill indicators.")
                    .child(
                        Button::new(
                            "toggle-standard-drawer",
                            if standard_open {
                                "Collapse drawer"
                            } else {
                                "Expand drawer"
                            },
                        )
                        .variant(ButtonVariant::Outlined)
                        .on_activate(move |_, cx| {
                            toggle_standard.update(cx, |this, cx| {
                                this.standard_drawer_open = !this.standard_drawer_open;
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        div().h(px(360.)).flex().child(
                            populate(NavigationDrawer::new(
                                "standard-drawer",
                                make_drawer_items("standard-drawer-items", false),
                            ))
                            .open(standard_open),
                        ),
                    ),
            )
            .child(
                section("Modal navigation drawer")
                    .description("Opens as a modal side sheet with scrim, Escape dismissal, and focus restoration.")
                    .child(
                        Button::new("open-modal-drawer", "Open modal drawer").on_activate(
                            move |window, cx| {
                                open_modal.update(cx, |state, cx| state.open(window, cx));
                            },
                        ),
                    )
                    .child(
                        populate(NavigationDrawer::new(
                            "modal-drawer",
                            make_drawer_items("modal-drawer-items", true),
                        ))
                        .mode(NavigationDrawerMode::Modal)
                        .modal_state(&self.modal),
                    ),
            )
            .into_any_element()
    }

    fn stepper(&self, cx: &mut Context<Self>) -> AnyElement {
        let on_horiz = cx.entity();
        let on_vert = cx.entity();
        let next_view = cx.entity();
        let prev_view = cx.entity();
        stack()
            .child(
                section("Horizontal linear stepper")
                    .description("Advance or revisit completed steps with pointer or arrow keys.")
                    .child(
                        Stepper::new(
                            "horizontal-stepper",
                            [
                                StepItem::new("account", "Account").supporting("Credentials"),
                                StepItem::new("profile", "Profile").supporting("Team details"),
                                StepItem::new("review", "Review").supporting("Confirm setup"),
                            ],
                        )
                        .active_step(self.active_step)
                        .on_select(move |index, _, cx| {
                            on_horiz.update(cx, |this, cx| {
                                this.active_step = index;
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                Button::new("step-back", "Back")
                                    .variant(ButtonVariant::Outlined)
                                    .disabled(self.active_step == 0)
                                    .on_activate(move |_, cx| {
                                        prev_view.update(cx, |this, cx| {
                                            this.active_step = this.active_step.saturating_sub(1);
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("step-next", "Next")
                                    .disabled(self.active_step >= 2)
                                    .on_activate(move |_, cx| {
                                        next_view.update(cx, |this, cx| {
                                            this.active_step = (this.active_step + 1).min(2);
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
            )
            .child(
                section("Vertical non-linear stepper")
                    .description(
                        "Supports expandable step content, error status, and disabled steps.",
                    )
                    .child(
                        Stepper::new(
                            "vertical-stepper",
                            [
                                StepItem::new("source", "Select source")
                                    .supporting("Choose workspace repository")
                                    .content(Text::new("Repository configured cleanly.")),
                                StepItem::new("validate", "Validate schema")
                                    .supporting("Check required fields")
                                    .status(StepStatus::Error)
                                    .content(Text::new("Schema check reported one warning.")),
                                StepItem::new("deploy", "Deploy")
                                    .supporting("Requires approval")
                                    .status(StepStatus::Disabled),
                            ],
                        )
                        .orientation(StepperOrientation::Vertical)
                        .active_step(self.vertical_step)
                        .non_linear(true)
                        .on_select(move |index, _, cx| {
                            on_vert.update(cx, |this, cx| {
                                this.vertical_step = index;
                                cx.notify();
                            });
                        }),
                    ),
            )
            .into_any_element()
    }
    fn breadcrumbs(&self, cx: &mut Context<Self>) -> AnyElement {
        let on_full = cx.entity();
        let on_compact = cx.entity();
        stack()
            .child(
                section("Breadcrumbs")
                    .description("Desktop path navigation with RTL-mirrored separators and current-item semantics.")
                    .child(
                        Text::new(format!("Last navigated segment: {}", self.breadcrumb_selected))
                            .muted(),
                    )
                    .child(
                        Breadcrumbs::new(
                            "gallery-breadcrumbs-full",
                            [
                                BreadcrumbItem::new("home", "Workspace")
                                    .icon(|| Icon::new(IconName::Inbox)),
                                BreadcrumbItem::new("projects", "Projects"),
                                BreadcrumbItem::new("2026", "2026 Roadmap"),
                                BreadcrumbItem::new("q4-plan", "Q4 Plan"),
                            ],
                        )
                        .on_select(move |id, _, cx| {
                            on_full.update(cx, |this, cx| {
                                this.breadcrumb_selected = id;
                                cx.notify();
                            });
                        }),
                    ),
            )
            .child(
                section("Collapsed overflow menu")
                    .description("Middle segments collapse automatically into an anchored Material menu when max_items or available width is constrained.")
                    .child(
                        div().w(px(280.)).child(
                            Breadcrumbs::new(
                                "gallery-breadcrumbs-compact",
                                [
                                    BreadcrumbItem::new("root", "Home"),
                                    BreadcrumbItem::new("org", "Engineering"),
                                    BreadcrumbItem::new("team", "Desktop UI"),
                                    BreadcrumbItem::new("crate", "Components"),
                                    BreadcrumbItem::new("file", "breadcrumbs.rs"),
                                ],
                            )
                            .on_select(move |id, _, cx| {
                                on_compact.update(cx, |this, cx| {
                                    this.breadcrumb_selected = id;
                                    cx.notify();
                                });
                            }),
                        ),
                    ),
            )
            .into_any_element()
    }
}

impl Render for NavigationExamples {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let examples = match self.story {
            Story::Tabs => self.tabs(cx),
            Story::NavigationBar => self.bar(cx),
            Story::NavigationRail => self.rail(cx),
            Story::AppBar => self.app_bar(),
            Story::BottomAppBar => self.bottom_app_bar(cx),
            Story::Breadcrumbs => self.breadcrumbs(cx),
            Story::NavigationDrawer => self.drawer(cx),
            Story::Stepper => self.stepper(cx),
            _ => unreachable!(),
        };
        stack()
            .child(
                Button::new(
                    "navigation-font-scale",
                    if self.font_scale == 1. {
                        "Enlarge labels"
                    } else {
                        "Reset label size"
                    },
                )
                .variant(ButtonVariant::Outlined)
                .on_activate(move |_, cx| {
                    owner
                        .update(cx, |this, cx| {
                            this.font_scale = if this.font_scale == 1. { 1.5 } else { 1. };
                            cx.notify();
                        })
                        .ok();
                }),
            )
            .child(examples)
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use gpui::{ElementId, InputEvent, Role, TestAppContext, WindowOptions, size};
    use gpui_base::test_support::find;
    use gpui_material::test::TestAppContextExt as _;
    use gpui_material::{
        foundation::{material_theme, set_material_theme},
        theme::Direction,
    };

    use super::*;

    #[gpui::test]
    fn tabs_move_focus_without_selecting_and_reveal_the_last_tab(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init_gallery(cx);
        });
        let (window, _) = cx.open_material_window(WindowOptions::default(), |_, cx| {
            cx.new(|cx| NavigationExamples::new(Story::Tabs, cx))
        });
        cx.simulate_window_resize(window.into(), size(px(480.), px(520.)));
        let tab = |cx: &mut TestAppContext, row: &'static str, id: &'static str| {
            cx.update_window(window.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                find(window, &[], &(ElementId::from(row), id).into()).unwrap()
            })
            .unwrap()
        };
        let click = |cx: &mut TestAppContext, row, id| {
            let position = tab(cx, row, id).bounds().center();
            cx.update_window(window.into(), |_, window, cx| {
                window.dispatch_event(
                    gpui::MouseDownEvent {
                        button: gpui::MouseButton::Left,
                        position,
                        click_count: 1,
                        first_mouse: false,
                        modifiers: Default::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
                window.dispatch_event(
                    gpui::MouseUpEvent {
                        button: gpui::MouseButton::Left,
                        position,
                        click_count: 1,
                        modifiers: Default::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
            })
            .unwrap();
            cx.run_until_parked();
        };
        let activate = |cx: &mut TestAppContext, key: &'static str| {
            cx.update_window(window.into(), |_, window, cx| {
                let keystroke = gpui::Keystroke::parse(key).unwrap();
                window.dispatch_event(
                    gpui::KeyDownEvent {
                        keystroke: keystroke.clone(),
                        is_held: false,
                        prefer_character_input: false,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.dispatch_event(gpui::KeyUpEvent { keystroke }.to_platform_input(), cx);
            })
            .unwrap();
            cx.run_until_parked();
        };
        let first = tab(cx, "fixed-primary", "inbox");
        assert_eq!(first.role(), Some(Role::Tab));
        assert_eq!(first.selected(), Some(true));
        assert_eq!(tab(cx, "fixed-primary", "favorites").disabled(), Some(true));
        click(cx, "fixed-primary", "inbox");
        cx.simulate_keystrokes(window.into(), "right");
        assert_eq!(tab(cx, "fixed-primary", "archive").focused(), Some(true));
        assert_eq!(tab(cx, "fixed-primary", "inbox").selected(), Some(true));
        activate(cx, "enter");
        assert_eq!(tab(cx, "fixed-primary", "archive").selected(), Some(true));

        cx.update(|cx| {
            let mut theme = material_theme(cx).clone();
            theme.layout.direction = Direction::Rtl;
            set_material_theme(theme, cx);
        });
        tab(cx, "fixed-primary", "archive");
        cx.simulate_keystrokes(window.into(), "right");
        assert_eq!(tab(cx, "fixed-primary", "inbox").focused(), Some(true));
        click(cx, "scroll-tabs", "archive");
        cx.simulate_keystrokes(window.into(), "end");
        let last = tab(cx, "scroll-tabs", "info");
        assert_eq!(last.focused(), Some(true));
        assert!(last.visible());
        activate(cx, "space");
        assert_eq!(tab(cx, "scroll-tabs", "info").selected(), Some(true));
    }
}
