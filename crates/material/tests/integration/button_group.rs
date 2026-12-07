//! Public-facade integration tests for `ButtonGroup` width invalidation, test visibility,
//! and single-selection / tab-list accessibility semantics.

use gpui::{
    AppContext, Context, ElementId, IntoElement, ParentElement, Render, Role, SharedString, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_material::{
    ButtonGroup, ButtonGroupItem, ButtonGroupRole, MaterialRoot, MaterialTheme,
    test::{TestQueryExt as _, TestWindowExt as _},
};

fn render_settled(window: &mut Window, cx: &mut gpui::App) {
    for _ in 0..3 {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
    }
}

#[gpui::test]
fn button_group_facade_exposes_group_roles_selection_and_width_invalidation(
    cx: &mut TestAppContext,
) {
    struct Harness {
        english: bool,
        mode: SharedString,
        tab: SharedString,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mode_labels = if self.english {
                [
                    ("rule", "Rule mode"),
                    ("global", "Global proxy"),
                    ("direct", "Direct connect"),
                ]
            } else {
                [("rule", "规则"), ("global", "全局"), ("direct", "直连")]
            };
            let mode_view = cx.weak_entity();
            let tab_view = cx.weak_entity();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(
                    div().flex().child(
                        div().flex_none().child(
                            ButtonGroup::connected(
                                "mode-group",
                                "Proxy mode",
                                mode_labels
                                    .into_iter()
                                    .map(|(id, label)| ButtonGroupItem::new(id, label)),
                            )
                            .single_select(
                                self.mode.clone(),
                                move |next, _, cx| {
                                    let _ = mode_view.update(cx, |this, cx| {
                                        this.mode = next;
                                        cx.notify();
                                    });
                                },
                            ),
                        ),
                    ),
                )
                .child(
                    ButtonGroup::connected(
                        "view-tabs",
                        "View sections",
                        [
                            ButtonGroupItem::new("summary", "Summary"),
                            ButtonGroupItem::new("logs", "Logs"),
                        ],
                    )
                    .role(ButtonGroupRole::TabList)
                    .single_select(self.tab.clone(), move |next, _, cx| {
                        let _ = tab_view.update(cx, |this, cx| {
                            this.tab = next;
                            cx.notify();
                        });
                    }),
                )
        }
    }

    let (handle, view) = cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
        let mut entity = None;
        let bounds = gpui::Bounds {
            origin: gpui::Point::default(),
            size: size(px(720.), px(420.)),
        };
        let handle = MaterialRoot::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            |_, cx| {
                let view = cx.new(|_| Harness {
                    english: false,
                    mode: "rule".into(),
                    tab: "summary".into(),
                });
                entity = Some(view.clone());
                view
            },
        )
        .unwrap();
        (handle, entity.unwrap())
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.activate_window();
        render_settled(window, cx);

        // Role::Group container is discoverable via `find` and `find_all_by_role`.
        let group = window.find("mode-group");
        assert_eq!(group.role(), Some(Role::Group));
        assert_eq!(group.label(), Some("Proxy mode"));
        assert!(
            window
                .find_all_by_role(Role::Group)
                .iter()
                .any(|node| node.label() == Some("Proxy mode"))
        );

        // SingleRequired items expose Role::RadioButton with checked state.
        let radios = window.find_all_by_role(Role::RadioButton);
        assert_eq!(radios.len(), 3);
        let rule_id = ElementId::from((ElementId::from("mode-group"), SharedString::from("rule")));
        let global_id =
            ElementId::from((ElementId::from("mode-group"), SharedString::from("global")));
        assert_eq!(window.find(rule_id.clone()).checked(), Some(true));
        assert_eq!(window.find(global_id.clone()).checked(), Some(false));

        window.click(global_id.clone(), cx);
        render_settled(window, cx);
        assert_eq!(window.find(global_id).checked(), Some(true));
        assert_eq!(window.find(rule_id).checked(), Some(false));

        // TabList exposes Role::TabList + Role::Tab with selected().
        let tab_list = window.find("view-tabs");
        assert_eq!(tab_list.role(), Some(Role::TabList));
        assert_eq!(window.find_all_by_role(Role::TabList).len(), 1);
        assert_eq!(window.find_all_by_role(Role::Tab).len(), 2);
        let summary_id =
            ElementId::from((ElementId::from("view-tabs"), SharedString::from("summary")));
        let logs_id = ElementId::from((ElementId::from("view-tabs"), SharedString::from("logs")));
        assert_eq!(window.find(summary_id.clone()).selected(), Some(true));
        assert_eq!(window.find(logs_id.clone()).selected(), Some(false));

        window.click(logs_id.clone(), cx);
        render_settled(window, cx);
        assert_eq!(window.find(logs_id).selected(), Some(true));
        assert_eq!(window.find(summary_id).selected(), Some(false));

        // Growing labels inside flex_none() re-expand with zero overflow.
        let before_width = window.find("mode-group").bounds().size.width;
        view.update(cx, |this, cx| {
            this.english = true;
            cx.notify();
        });
        render_settled(window, cx);
        let overflow_id = ElementId::from((ElementId::from("mode-group"), "overflow"));
        assert!(window.try_find(overflow_id).is_none());
        assert_eq!(window.find_all_by_role(Role::RadioButton).len(), 3);
        assert!(window.find("mode-group").bounds().size.width > before_width);
    })
    .unwrap();
}
