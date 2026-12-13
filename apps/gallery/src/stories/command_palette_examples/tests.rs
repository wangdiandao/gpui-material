use std::time::Duration;

use gpui::{
    AppContext, Context, ElementId, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, WindowOptions, div,
};
use gpui_material::test::TestAppContextExt as _;
use gpui_material::{
    Button, CommandGroup, CommandItem, CommandPalette, CommandPaletteEvent, CommandPaletteState,
    IconName, MaterialStrings, MaterialTheme, ReduceMotionPreference, ThemeScope,
    set_reduce_motion_preference, set_window_material_theme, test::TestWindowExt, theme::Direction,
};

struct PaletteHarness {
    palette: Entity<CommandPaletteState>,
    trigger_focus: FocusHandle,
    executed: Vec<SharedString>,
    events: Vec<SharedString>,
    query_events: Vec<SharedString>,
    use_custom_filter: bool,
    clearable: bool,
    clear_label: Option<SharedString>,
    custom_strings: Option<MaterialStrings>,
    _sub: Subscription,
}

impl PaletteHarness {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let palette = cx.new(|cx| CommandPaletteState::new(window, cx));
        let sub = cx.subscribe(&palette, |this, _, event, _| match event {
            CommandPaletteEvent::Execute(item) => {
                this.events.push(item.id().clone());
            }
            CommandPaletteEvent::QueryChange(query) => {
                this.query_events.push(query.clone());
            }
            CommandPaletteEvent::Close(_) => {}
        });
        Self {
            palette,
            trigger_focus: cx.focus_handle(),
            executed: Vec::new(),
            events: Vec::new(),
            query_events: Vec::new(),
            use_custom_filter: false,
            clearable: true,
            clear_label: None,
            custom_strings: None,
            _sub: sub,
        }
    }
}

impl Render for PaletteHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open_palette = self.palette.clone();
        let entity = cx.entity();
        let groups = vec![
            CommandGroup::new(
                "Navigation",
                [
                    CommandItem::new("open-inbox", "Open Inbox")
                        .supporting("Jump to unread messages")
                        .icon(IconName::Inbox)
                        .shortcut("G I")
                        .keywords(["mail", "messages"]),
                    CommandItem::new("locked", "Locked Command")
                        .icon(IconName::Archive)
                        .disabled(true),
                    CommandItem::new("open-docs", "Open Documentation")
                        .supporting("Browse component guide")
                        .icon(IconName::Description)
                        .shortcut("Ctrl+D")
                        .keywords(["guide", "reference"]),
                ],
            ),
            CommandGroup::new(
                "Theme",
                [CommandItem::new("dark-mode", "Switch to Dark Mode")
                    .icon(IconName::DarkMode)
                    .shortcut("Ctrl+Shift+L")
                    .keywords(["night"])],
            ),
        ];

        let mut palette = CommandPalette::grouped("cp", &self.palette, groups)
            .clearable(self.clearable)
            .on_select(move |item, _, cx| {
                let id = item.id().clone();
                entity.update(cx, |this, cx| {
                    this.executed.push(id);
                    cx.notify();
                });
            });
        if let Some(clear_label) = &self.clear_label {
            palette = palette.clear_label(clear_label.clone());
        }
        if self.use_custom_filter {
            palette = palette
                .filter(|item, query| query.is_empty() || item.id().as_ref() == query.trim());
        }

        let content = div()
            .p_4()
            .child(
                Button::new("open-btn", "Open palette")
                    .track_focus(&self.trigger_focus)
                    .on_activate(move |window, cx| {
                        open_palette.update(cx, |state, cx| state.open(window, cx));
                    }),
            )
            .child(palette);

        if let Some(strings) = &self.custom_strings {
            ThemeScope::new(content)
                .strings(strings.clone())
                .into_any_element()
        } else {
            content.into_any_element()
        }
    }
}

#[gpui::test]
fn command_palette_open_filter_keyboard_nav_execute_and_focus_restoration(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        crate::init_gallery(cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    let (handle, view) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| PaletteHarness::new(window, cx))
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        // Focus trigger and click to open palette.
        let trigger_focus = view.read(cx).trigger_focus.clone();
        trigger_focus.focus(window, cx);
        window.render_frame(cx);
        window.click("open-btn", cx);

        let palette_state = view.read(cx).palette.clone();
        assert!(palette_state.read(cx).is_open(cx));
        assert!(palette_state.read(cx).input_focus(cx).is_focused(window));

        // First enabled item ("open-inbox") is active by default.
        let id_inbox = ElementId::from((ElementId::from("cp"), SharedString::from("open-inbox")));
        let id_locked = ElementId::from((ElementId::from("cp"), SharedString::from("locked")));
        let id_docs = ElementId::from((ElementId::from("cp"), SharedString::from("open-docs")));
        let id_dark = ElementId::from((ElementId::from("cp"), SharedString::from("dark-mode")));

        assert_eq!(window.find(id_inbox.clone()).selected(), Some(true));
        assert_eq!(window.find(id_locked).disabled(), Some(true));

        // Down skips disabled "locked" and highlights "open-docs".
        window.press("down", cx);
        assert_eq!(window.find(id_docs.clone()).selected(), Some(true));

        // End jumps to "dark-mode", Home returns to "open-inbox".
        window.press("end", cx);
        assert_eq!(window.find(id_dark.clone()).selected(), Some(true));
        window.press("home", cx);
        assert_eq!(window.find(id_inbox).selected(), Some(true));

        // Up wraps to "dark-mode".
        window.press("up", cx);
        assert_eq!(window.find(id_dark.clone()).selected(), Some(true));

        // Type keyword "night" -> filters down to "dark-mode" only, Enter executes & restores focus.
        window.input("night", cx);
        assert!(window.try_find(id_docs).is_none());
        assert_eq!(window.find(id_dark).selected(), Some(true));

        window.press("enter", cx);
        assert!(!palette_state.read(cx).is_open(cx));
        assert_eq!(
            view.read(cx).executed,
            vec![SharedString::from("dark-mode")]
        );
        assert!(
            view.read(cx).trigger_focus.is_focused(window),
            "closing command palette must restore focus to prior trigger"
        );
    })
    .unwrap();

    cx.update(|cx| {
        assert_eq!(view.read(cx).events, vec![SharedString::from("dark-mode")]);
    });
}

#[gpui::test]
fn command_palette_escape_empty_state_strings_and_custom_filter(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        crate::init_gallery(cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    let (handle, view) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| PaletteHarness::new(window, cx))
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        view.update(cx, |this, cx| {
            this.custom_strings = Some(MaterialStrings::default().no_results("Nothing matched"));
            cx.notify();
        });
        window.render_frame(cx);

        let trigger_focus = view.read(cx).trigger_focus.clone();
        trigger_focus.focus(window, cx);
        window.render_frame(cx);
        let palette_state = view.read(cx).palette.clone();
        palette_state.update(cx, |state, cx| state.open(window, cx));
        window.render_frame(cx);

        // Non-matching query displays scoped MaterialStrings::no_results.
        window.input("zzzz-unknown", cx);
        let empty = window.find(ElementId::from((ElementId::from("cp"), "empty")));
        assert_eq!(empty.label(), Some("Nothing matched"));

        // Pressing Escape dismisses and restores trigger focus.
        window.press("escape", cx);
        assert!(!palette_state.read(cx).is_open(cx));
        assert!(view.read(cx).trigger_focus.is_focused(window));

        // Custom filter matches exact ID only.
        view.update(cx, |this, cx| {
            this.use_custom_filter = true;
            cx.notify();
        });
        palette_state.update(cx, |state, cx| state.open(window, cx));
        window.render_frame(cx);
        // Re-opening cleared the previous query by default.
        assert_eq!(palette_state.read(cx).query().as_ref(), "");

        window.input("open-docs", cx);
        assert!(
            window
                .try_find(ElementId::from((
                    ElementId::from("cp"),
                    SharedString::from("open-docs")
                )))
                .is_some()
        );
        assert!(
            window
                .try_find(ElementId::from((
                    ElementId::from("cp"),
                    SharedString::from("open-inbox")
                )))
                .is_none()
        );
    })
    .unwrap();
}

#[gpui::test]
fn command_palette_pointer_click_disabled_and_rtl(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        crate::init_gallery(cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    let (handle, view) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        set_window_material_theme(
            Some(MaterialTheme::default().direction(Direction::Rtl)),
            window,
            cx,
        );

        cx.new(|cx| PaletteHarness::new(window, cx))
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        let palette_state = view.read(cx).palette.clone();
        palette_state.update(cx, |state, cx| state.open(window, cx));
        window.render_frame(cx);

        // In RTL, close button is placed at logical end (left of input).
        let input_x = window
            .find(ElementId::from((ElementId::from("cp"), "input")))
            .bounds()
            .origin
            .x;
        let close_x = window
            .find(ElementId::from((ElementId::from("cp"), "close")))
            .bounds()
            .origin
            .x;
        assert!(
            close_x < input_x,
            "in RTL close button ({close_x:?}) must appear left of input ({input_x:?})"
        );

        // Clicking disabled command keeps palette open and does not execute.
        window.click(
            ElementId::from((ElementId::from("cp"), SharedString::from("locked"))),
            cx,
        );
        assert!(palette_state.read(cx).is_open(cx));
        assert!(view.read(cx).executed.is_empty());

        // Clicking enabled command executes and closes palette.
        window.click(
            ElementId::from((ElementId::from("cp"), SharedString::from("open-docs"))),
            cx,
        );
        assert!(!palette_state.read(cx).is_open(cx));
        assert_eq!(
            view.read(cx).executed,
            vec![SharedString::from("open-docs")]
        );
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(16));
}

#[gpui::test]
fn command_palette_clear_button_visibility_labels_click_and_clearable(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        crate::init_gallery(cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    let (handle, view) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| PaletteHarness::new(window, cx))
    });

    let input_id = ElementId::from((ElementId::from("cp"), "input"));
    let embedded_clear_id = ElementId::from((input_id.clone(), "clear-button"));
    let clear_id = ElementId::from((ElementId::from("cp"), "clear"));
    let divider_id = ElementId::from((ElementId::from("cp"), "clear-divider"));
    let close_id = ElementId::from((ElementId::from("cp"), "close"));
    let id_inbox = ElementId::from((ElementId::from("cp"), SharedString::from("open-inbox")));
    let id_docs = ElementId::from((ElementId::from("cp"), SharedString::from("open-docs")));
    let id_dark = ElementId::from((ElementId::from("cp"), SharedString::from("dark-mode")));
    let palette_state = cx.read_entity(&view, |this, _| this.palette.clone());

    // Open palette and type a query.
    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        palette_state.update(cx, |state, cx| state.open(window, cx));
        window.render_frame(cx);

        // With an empty query, neither the palette clear action, its divider, nor the embedded
        // TextField clear button is rendered.
        assert!(window.try_find(clear_id.clone()).is_none());
        assert!(window.try_find(divider_id.clone()).is_none());
        assert!(window.try_find(embedded_clear_id.clone()).is_none());

        window.input("night", cx);
    })
    .unwrap();

    // Verify clear button appearance, label precedence, and click-to-clear.
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        assert_eq!(palette_state.read(cx).query().as_ref(), "night");
        assert!(
            window.try_find(embedded_clear_id.clone()).is_none(),
            "embedded TextField clear-button must stay disabled to avoid duplicate close icons"
        );
        assert!(window.try_find(id_docs.clone()).is_none());
        assert!(window.try_find(id_dark.clone()).is_some());

        let clear = window.find(clear_id.clone());
        assert_eq!(clear.label(), Some("Clear"));
        let input_bounds = window.find(input_id.clone()).bounds();
        let clear_bounds = clear.bounds();
        let divider_bounds = window.find(divider_id.clone()).bounds();
        let close_bounds = window.find(close_id.clone()).bounds();
        assert!(
            input_bounds.right() <= clear_bounds.left()
                && clear_bounds.right() <= divider_bounds.left()
                && divider_bounds.right() <= close_bounds.left(),
            "in LTR header controls must be ordered [input] [clear] | [close] without overlap: \
             input={input_bounds:?}, clear={clear_bounds:?}, divider={divider_bounds:?}, close={close_bounds:?}"
        );

        // ThemeScope MaterialStrings::clear overrides the default label.
        view.update(cx, |this, cx| {
            this.custom_strings = Some(MaterialStrings::default().clear("清空输入"));
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(window.find(clear_id.clone()).label(), Some("清空输入"));

        // Explicit CommandPalette::clear_label takes precedence over MaterialStrings.
        view.update(cx, |this, cx| {
            this.clear_label = Some(SharedString::from("清空查询"));
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(window.find(clear_id.clone()).label(), Some("清空查询"));

        // Clicking the clear button clears the query without leaving the search field.
        window.click(clear_id.clone(), cx);
    })
    .unwrap();

    // Verify cleared state, restored results, retained focus, and clearable(false).
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        assert!(palette_state.read(cx).is_open(cx));
        assert_eq!(palette_state.read(cx).query().as_ref(), "");
        assert_eq!(
            palette_state.read(cx).editor().read(cx).value().as_ref(),
            ""
        );
        assert!(
            palette_state.read(cx).input_focus(cx).is_focused(window),
            "clicking clear must keep focus on the search input"
        );
        assert!(window.try_find(clear_id.clone()).is_none());
        assert!(window.try_find(divider_id.clone()).is_none());
        assert!(window.try_find(embedded_clear_id.clone()).is_none());
        assert!(window.try_find(id_inbox).is_some());
        assert!(window.try_find(id_docs).is_some());
        assert!(window.try_find(id_dark).is_some());

        // clearable(false) suppresses the clear action and divider even when query is non-empty.
        view.update(cx, |this, cx| {
            this.clearable = false;
            cx.notify();
        });
        window.render_frame(cx);
        window.input("night", cx);
    })
    .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        assert_eq!(palette_state.read(cx).query().as_ref(), "night");
        assert!(window.try_find(clear_id).is_none());
        assert!(window.try_find(divider_id).is_none());
        assert!(window.try_find(embedded_clear_id).is_none());
    })
    .unwrap();

    cx.update(|cx| {
        assert_eq!(
            view.read(cx).query_events,
            vec![
                SharedString::from("night"),
                SharedString::from(""),
                SharedString::from("night"),
            ]
        );
    });
}

#[gpui::test]
fn command_palette_clear_button_rtl_layout(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        crate::init_gallery(cx);
        set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    });
    let (handle, view) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        set_window_material_theme(
            Some(MaterialTheme::default().direction(Direction::Rtl)),
            window,
            cx,
        );

        cx.new(|cx| PaletteHarness::new(window, cx))
    });

    let input_id = ElementId::from((ElementId::from("cp"), "input"));
    let embedded_clear_id = ElementId::from((input_id.clone(), "clear-button"));
    let clear_id = ElementId::from((ElementId::from("cp"), "clear"));
    let divider_id = ElementId::from((ElementId::from("cp"), "clear-divider"));
    let close_id = ElementId::from((ElementId::from("cp"), "close"));
    let palette_state = cx.read_entity(&view, |this, _| this.palette.clone());

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);

        palette_state.update(cx, |state, cx| state.open(window, cx));
        window.render_frame(cx);
        window.input("docs", cx);
    })
    .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(embedded_clear_id).is_none());

        let close_bounds = window.find(close_id).bounds();
        let divider_bounds = window.find(divider_id).bounds();
        let clear_bounds = window.find(clear_id.clone()).bounds();
        let input_bounds = window.find(input_id).bounds();

        assert!(
            close_bounds.right() <= divider_bounds.left()
                && divider_bounds.right() <= clear_bounds.left()
                && clear_bounds.right() <= input_bounds.left(),
            "in RTL header controls must mirror to [close] | [clear] [input] without overlap: \
             close={close_bounds:?}, divider={divider_bounds:?}, clear={clear_bounds:?}, input={input_bounds:?}"
        );

        window.click(clear_id.clone(), cx);
    })
    .unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(palette_state.read(cx).is_open(cx));
        assert_eq!(palette_state.read(cx).query().as_ref(), "");
        assert!(palette_state.read(cx).input_focus(cx).is_focused(window));
        assert!(window.try_find(clear_id).is_none());
    })
    .unwrap();
}
