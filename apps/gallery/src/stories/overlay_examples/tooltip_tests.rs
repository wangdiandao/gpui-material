use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    Anchor, AnyWindowHandle, AppContext, Bounds, Context, Entity, FocusHandle, InputEvent,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, Render, Role, Styled, TestAppContext, Window, WindowOptions, div,
    point, px, rgb, size,
};
use gpui_base::{TestSupportExt, test_support::find};
use gpui_material::{
    Button, MaterialRoot, Tooltip, TooltipCaret, TooltipColors, TooltipPlacement,
    TooltipPositioner, TooltipState,
    foundation::{set_window_material_theme, window_material_theme},
    theme::{CornerShape, Direction, Elevation},
};

use super::MenuTooltipExamples;
use crate::story::Story;

fn frame(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(handle, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.simulate_next_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn element(
    handle: AnyWindowHandle,
    id: &'static str,
    cx: &mut TestAppContext,
) -> Option<gpui_base::test_support::ElementSnapshot> {
    cx.update_window(handle, |_, window, _| find(window, &[], &id.into()))
        .unwrap()
}

fn click(handle: AnyWindowHandle, id: &'static str, cx: &mut TestAppContext) {
    let position = element(handle, id, cx).unwrap().bounds().center();
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                first_mouse: false,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(handle, cx);
}

fn activate_focused(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        let key = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
        window.dispatch_event(
            gpui::KeyDownEvent {
                keystroke: key.clone(),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(gpui::KeyUpEvent { keystroke: key }.to_platform_input(), cx);
    })
    .unwrap();
    frame(handle, cx);
}

fn move_pointer(handle: AnyWindowHandle, position: Point<Pixels>, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position,
                pressed_button: None,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(handle, cx);
}

#[gpui::test]
fn transient_tooltip_keeps_hover_delay_and_exit_grace(cx: &mut TestAppContext) {
    let handle: AnyWindowHandle = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|cx| MenuTooltipExamples::new(Story::Tooltip, cx))
        })
        .unwrap()
        .into()
    });
    cx.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    frame(handle, cx);
    let center = element(handle, "pin", cx).unwrap().bounds().center();
    move_pointer(handle, center, cx);
    cx.executor().advance_clock(Duration::from_millis(490));
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());
    cx.executor().advance_clock(Duration::from_millis(20));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Keep this roadmap at the top of the project list")
    );

    move_pointer(handle, point(px(1.), px(1.)), cx);
    assert!(element(handle, "tooltip", cx).is_some());
    cx.executor().advance_clock(Duration::from_millis(210));
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());
}

struct PersistentFixture {
    state: Entity<TooltipState>,
    trigger: FocusHandle,
    action: FocusHandle,
    automatic: bool,
    auto_focus: bool,
    accept_dismiss: bool,
    dismissals: usize,
    activations: usize,
    link_activations: usize,
    outside_activations: usize,
}

impl Render for PersistentFixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dismiss = cx.entity();
        let action = cx.entity();
        let link = cx.entity();
        let outside = cx.entity();
        let underneath = outside.clone();
        div()
            .relative()
            .flex()
            .items_start()
            .gap_20()
            .p_4()
            .child(div().absolute().left(px(110.)).top(px(104.)).child(
                Button::new("tooltip-underlay", "Underlay").on_activate(move |_, cx| {
                    underneath.update(cx, |model, _| model.outside_activations += 1);
                }),
            ))
            .child(
                Tooltip::rich(
                    "persistent-test",
                    Button::new("persistent-trigger", "Sharing help")
                        .track_focus(&self.trigger)
                        .on_activate(|_, _| {}),
                    "Sharing settings",
                    "Tooltip description",
                )
                .persistent(&self.state)
                .enable_user_input(self.automatic)
                .track_focus(&self.trigger)
                .focus_target(&self.action)
                .focusable(self.auto_focus)
                .positioner(|_, _, _| {
                    TooltipPositioner::corner(Anchor::TopLeft, point(px(100.), px(100.)))
                })
                .title_content(
                    div()
                        .id("custom-tooltip-title")
                        .test_support()
                        .child("Custom title"),
                )
                .body_content(
                    div()
                        .id("custom-tooltip-body")
                        .test_support()
                        .child("Custom body"),
                )
                .action_content(
                    Button::new("custom-tooltip-action", "Apply sharing setting")
                        .track_focus(&self.action)
                        .on_activate(move |_, cx| {
                            action.update(cx, |model, _| model.activations += 1)
                        }),
                )
                .link("Sharing guide", move |_, cx| {
                    link.update(cx, |model, _| model.link_activations += 1)
                })
                .on_dismiss_request(move |_, cx| {
                    let accepted = dismiss.update(cx, |model, _| {
                        model.dismissals += 1;
                        model.accept_dismiss.then(|| model.state.clone())
                    });
                    if let Some(state) = accepted {
                        state.update(cx, |state, cx| state.dismiss(cx));
                    }
                }),
            )
            .child(
                Button::new("tooltip-outside", "Outside target").on_activate(move |_, cx| {
                    outside.update(cx, |model, _| model.outside_activations += 1);
                }),
            )
    }
}

#[gpui::test]
fn persistent_tooltip_uses_owner_visibility_input_and_focus_policy(cx: &mut TestAppContext) {
    let (handle, model, state) = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        let state = cx.new(|_| TooltipState::new());
        let model = cx.new(|cx| PersistentFixture {
            state: state.clone(),
            trigger: cx.focus_handle(),
            action: cx.focus_handle(),
            automatic: true,
            auto_focus: false,
            accept_dismiss: true,
            dismissals: 0,
            activations: 0,
            link_activations: 0,
            outside_activations: 0,
        });
        let handle =
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, _| model.clone()).unwrap();
        (handle.into(), model, state)
    });
    frame(handle, cx);
    let location = element(handle, "persistent-trigger", cx)
        .unwrap()
        .bounds()
        .center();
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.dispatch_event(
            MouseMoveEvent {
                position: location,
                pressed_button: None,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        model.read(cx).trigger.clone().focus(window, cx);
    })
    .unwrap();
    frame(handle, cx);
    cx.executor().advance_clock(Duration::from_millis(650));
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());
    assert!(!cx.update(|cx| state.read(cx).is_visible()));

    click(handle, "persistent-trigger", cx);
    let tip = element(handle, "tooltip", cx).unwrap();
    assert_eq!(tip.role(), Some(Role::Tooltip));
    assert_eq!(tip.label(), Some("Tooltip description"));
    assert!(element(handle, "custom-tooltip-title", cx).is_some());
    assert!(element(handle, "custom-tooltip-body", cx).is_some());
    assert_eq!(
        element(handle, "persistent-trigger", cx).unwrap().focused(),
        Some(true)
    );
    cx.simulate_keystrokes(handle, "tab");
    frame(handle, cx);
    assert_eq!(
        element(handle, "custom-tooltip-action", cx)
            .unwrap()
            .focused(),
        Some(true)
    );
    activate_focused(handle, cx);
    cx.update(|cx| assert_eq!(model.read(cx).activations, 1));
    cx.simulate_keystrokes(handle, "tab");
    frame(handle, cx);
    activate_focused(handle, cx);
    cx.update(|cx| assert_eq!(model.read(cx).link_activations, 1));

    cx.simulate_keystrokes(handle, "escape");
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());
    assert_eq!(
        element(handle, "persistent-trigger", cx).unwrap().focused(),
        Some(true)
    );
    cx.update(|cx| assert_eq!(model.read(cx).dismissals, 1));

    activate_focused(handle, cx);
    assert!(element(handle, "tooltip", cx).is_some());
    cx.update(|cx| {
        cx.set_reduce_motion(false);
        state.update(cx, |state, cx| state.dismiss(cx));
    });
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());
    let fading = element(handle, "tooltip-exit", cx).unwrap().bounds();
    let underlay = element(handle, "tooltip-underlay", cx).unwrap().bounds();
    assert!(fading.contains(&underlay.center()));
    click(handle, "tooltip-underlay", cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    frame(handle, cx);

    cx.update(|cx| {
        model.update(cx, |model, cx| {
            model.automatic = false;
            model.auto_focus = true;
            model.accept_dismiss = false;
            cx.notify();
        })
    });
    frame(handle, cx);
    click(handle, "persistent-trigger", cx);
    assert!(element(handle, "tooltip", cx).is_none());
    cx.update(|cx| state.update(cx, |state, cx| state.show(cx)));
    frame(handle, cx);
    assert_eq!(
        element(handle, "custom-tooltip-action", cx)
            .unwrap()
            .focused(),
        Some(true)
    );
    cx.simulate_keystrokes(handle, "escape");
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_some());
    cx.update(|cx| assert_eq!(model.read(cx).dismissals, 2));

    cx.update(|cx| state.update(cx, |state, cx| state.dismiss(cx)));
    frame(handle, cx);
    assert!(element(handle, "custom-tooltip-action", cx).is_none());
    assert_eq!(
        element(handle, "persistent-trigger", cx).unwrap().focused(),
        Some(true)
    );
    cx.update(|cx| {
        assert_eq!(model.read(cx).dismissals, 2);
        model.update(cx, |model, cx| {
            model.accept_dismiss = true;
            cx.notify();
        });
        state.update(cx, |state, cx| state.show(cx));
    });
    frame(handle, cx);
    click(handle, "tooltip-outside", cx);
    assert!(element(handle, "tooltip", cx).is_none());
    assert_eq!(
        element(handle, "tooltip-outside", cx).unwrap().focused(),
        Some(true)
    );
    cx.update(|cx| {
        assert_eq!(model.read(cx).dismissals, 3);
        assert_eq!(model.read(cx).outside_activations, 2);
    });
}

struct PositionFixture {
    state: Entity<TooltipState>,
    origin: Point<Pixels>,
    placement: TooltipPlacement,
    override_position: Option<Anchor>,
    caret_side: Rc<Cell<Option<TooltipPlacement>>>,
}

impl Render for PositionFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let observed_caret = self.caret_side.clone();
        let tooltip = Tooltip::rich(
            "placement-test",
            div()
                .id("placement-trigger")
                .test_support()
                .w(px(52.))
                .h(px(24.)),
            "Position",
            "A description to wrap to the configured width.",
        )
        .persistent(&self.state)
        .placement(self.placement)
        .offset(px(12.))
        .caret(
            TooltipCaret::new(size(px(18.), px(7.))).path(move |bounds, side| {
                assert!(bounds.size.width <= px(18.) && bounds.size.height <= px(18.));
                observed_caret.set(Some(side));
                let mut path = gpui::PathBuilder::fill();
                path.move_to(bounds.origin);
                path.line_to(bounds.top_right());
                path.line_to(bounds.bottom_right());
                path.line_to(bounds.bottom_left());
                path.close();
                path.build().ok()
            }),
        )
        .max_width(px(112.))
        .shape(CornerShape::Radii([4., 8., 9., 6.]))
        .colors(TooltipColors {
            container: Some(rgb(0x456789).into()),
            ..Default::default()
        })
        .tonal_elevation(Elevation::Level2)
        .shadow_elevation(Elevation::Level0);
        let tooltip = if let Some(anchor) = self.override_position {
            tooltip.positioner(move |_, viewport, _| {
                let x = if matches!(anchor, Anchor::TopLeft | Anchor::BottomLeft) {
                    px(-200.)
                } else {
                    viewport.width + px(200.)
                };
                let y = if matches!(anchor, Anchor::TopLeft | Anchor::TopRight) {
                    px(-200.)
                } else {
                    viewport.height + px(200.)
                };
                TooltipPositioner::corner(anchor, point(x, y))
            })
        } else {
            tooltip
        };
        div().relative().size_full().child(
            div()
                .absolute()
                .left(self.origin.x)
                .top(self.origin.y)
                .child(tooltip),
        )
    }
}

#[gpui::test]
fn tooltip_placement_flips_mirrors_and_clamps_a_custom_positioner(cx: &mut TestAppContext) {
    let (handle, view, caret) = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        let state = cx.new(|cx| {
            let mut state = TooltipState::new();
            state.show(cx);
            state
        });
        let caret = Rc::new(Cell::new(None));
        let view = cx.new(|_| PositionFixture {
            state,
            origin: point(px(160.), px(120.)),
            placement: TooltipPlacement::Start,
            override_position: None,
            caret_side: caret.clone(),
        });
        let handle =
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, _| view.clone()).unwrap();
        (handle.into(), view, caret)
    });
    let viewport = size(px(360.), px(320.));
    cx.simulate_window_resize(handle, viewport);
    let bounds = |cx: &mut TestAppContext| -> Bounds<Pixels> {
        element(handle, "tooltip", cx).unwrap().bounds()
    };
    frame(handle, cx);
    assert_eq!(caret.get(), Some(TooltipPlacement::Left));
    assert!(bounds(cx).right() < px(160.));
    cx.update_window(handle, |_, window, cx| {
        let mut theme = window_material_theme(window, cx).clone();
        theme.layout.direction = Direction::Rtl;
        set_window_material_theme(Some(theme), window, cx);
    })
    .unwrap();
    frame(handle, cx);
    assert_eq!(caret.get(), Some(TooltipPlacement::Right));
    assert!(bounds(cx).left() > px(212.));

    for (x, y, requested, expected) in [
        (0., 120., TooltipPlacement::Left, TooltipPlacement::Right),
        (306., 120., TooltipPlacement::Right, TooltipPlacement::Left),
        (160., 0., TooltipPlacement::Above, TooltipPlacement::Below),
        (160., 296., TooltipPlacement::Below, TooltipPlacement::Above),
    ] {
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.origin = point(px(x), px(y));
                view.placement = requested;
                cx.notify();
            })
        });
        frame(handle, cx);
        assert_eq!(caret.get(), Some(expected));
    }

    for anchor in [
        Anchor::TopLeft,
        Anchor::TopRight,
        Anchor::BottomLeft,
        Anchor::BottomRight,
    ] {
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.override_position = Some(anchor);
                cx.notify();
            })
        });
        frame(handle, cx);
        let tip = bounds(cx);
        assert!(tip.size.width <= px(112.));
        assert!(tip.left() >= px(8.) && tip.top() >= px(8.));
        assert!(tip.right() <= viewport.width - px(8.) && tip.bottom() <= viewport.height - px(8.));
    }
    cx.update_window(handle, |_, window, _| {
        let fill: gpui::Hsla = rgb(0x456789).into();
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|quad| quad.background == fill.into())
        );
    })
    .unwrap();
}

#[gpui::test]
fn rich_tooltip_keeps_its_action_available_while_focused(cx: &mut TestAppContext) {
    use super::MenuTooltipExamples;
    use crate::story::Story;
    use std::time::Duration;

    let (window, view) = cx.update(|cx| {
        crate::init_gallery(cx);
        let mut view = None;
        let window = MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
            let entity = cx.new(|cx| MenuTooltipExamples::new(Story::Tooltip, cx));
            view = Some(entity.clone());
            entity
        })
        .unwrap();
        (window, view.unwrap())
    });
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            find(window, &[], &"tooltip".into()).is_some()
        })
        .unwrap()
    };
    assert!(!frame(cx));
    cx.update_window(window.into(), |_, window, cx| {
        view.read(cx).rich_trigger.clone().focus(window, cx);
    })
    .unwrap();
    frame(cx);
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(10));
    cx.run_until_parked();
    assert!(frame(cx));
    let bounds = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, _| {
            find(window, &[], &"tooltip".into()).unwrap().bounds()
        })
        .unwrap()
    };
    let collapsed = bounds(cx);
    cx.simulate_keystrokes(window.into(), "tab");
    frame(cx);
    cx.update_window(window.into(), |_, window, cx| {
        assert!(
            view.read(cx).rich_action.is_focused(window),
            "tooltip action focused"
        );
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(250));
    cx.run_until_parked();
    assert!(frame(cx));
    let expanded = bounds(cx);
    assert!(collapsed.size.width < expanded.size.width);
    assert!(collapsed.size.height < expanded.size.height);
    assert!((collapsed.center().x - expanded.center().x).abs() <= px(1.));
    cx.simulate_keystrokes(window.into(), "enter");
    cx.update(|cx| assert_eq!(view.read(cx).output.as_ref(), "30 days"));
    cx.simulate_keystrokes(window.into(), "escape");
    assert!(!frame(cx));
    cx.update_window(window.into(), |_, window, cx| {
        assert!(view.read(cx).rich_trigger.is_focused(window));
        assert!(find(window, &[], &"tooltip-exit".into()).is_some());
        assert!(find(window, &[], &"tooltip-action".into()).is_none());
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(200));
    assert!(!frame(cx));
    cx.update_window(window.into(), |_, window, _| {
        assert!(find(window, &[], &"tooltip-exit".into()).is_none());
    })
    .unwrap();
}

#[gpui::test]
fn tooltip_delays_entrance_motion_until_anchor_is_measured(cx: &mut TestAppContext) {
    use gpui_material::Label;

    struct OffscreenLabel {
        offscreen: bool,
    }

    impl Render for OffscreenLabel {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().h(px(100.)).w(px(300.)).overflow_hidden().child(
                div()
                    .mt(if self.offscreen { px(240.) } else { px(16.) })
                    .child(
                        Label::new(
                            "clipped-label",
                            Button::new("clipped-trigger", "Anchor"),
                            "Persistent label copy",
                        )
                        .persistent(true),
                    ),
            )
        }
    }

    let (window, view) = cx.update(|cx| {
        crate::init_gallery(cx);
        let mut view = None;
        let window = MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
            let entity = cx.new(|_| OffscreenLabel { offscreen: true });
            view = Some(entity.clone());
            entity
        })
        .unwrap();
        (window, view.unwrap())
    });

    // While clipped outside the content mask, anchor is None and motion must not start.
    cx.executor().advance_clock(Duration::from_millis(300));
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(find(window, &[], &"label".into()).is_none());
    })
    .unwrap();

    // Bring the anchor into the content mask: first draw measures anchor, second starts motion at scale 0.8.
    let initial = cx
        .update_window(window.into(), |_, window, cx| {
            view.update(cx, |view, cx| {
                view.offscreen = false;
                cx.notify();
            });
            window.refresh();
            window.draw(cx).clear(cx);
            window.refresh();
            window.draw(cx).clear(cx);
            find(window, &[], &"label".into()).unwrap().bounds()
        })
        .unwrap();
    cx.executor().advance_clock(Duration::from_millis(250));
    let settled = cx
        .update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            find(window, &[], &"label".into()).unwrap().bounds()
        })
        .unwrap();
    assert!(initial.size.width < settled.size.width);
}

#[gpui::test]
fn tooltip_shortcut_and_element_ext_chaining(cx: &mut TestAppContext) {
    use gpui_material::{MaterialElementExt, MenuItem};

    struct ShortcutTooltips {
        plain_state: Entity<TooltipState>,
        rich_state: Entity<TooltipState>,
        empty_state: Entity<TooltipState>,
    }

    impl Render for ShortcutTooltips {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap_4()
                .p_6()
                .child(
                    Button::filled("chained-btn", "Search")
                        .badge_dot()
                        .tooltip("plain-ext-tip", "Search files")
                        .shortcut("Ctrl+K")
                        .persistent(&self.plain_state)
                        .context_menu(
                            "chained-menu",
                            [MenuItem::new("chained-action", "Open").shortcut("Enter")],
                        ),
                )
                .child(
                    Tooltip::rich(
                        "rich-shortcut-tip",
                        Button::tonal("rich-shortcut-trigger", "Palette"),
                        "Command Palette",
                        "Run any workspace action.",
                    )
                    .shortcut("Shift+P")
                    .persistent(&self.rich_state),
                )
                .child(
                    Button::text("empty-shortcut-trigger", "No Shortcut")
                        .tooltip("empty-shortcut-tip", "Just text")
                        .shortcut("")
                        .persistent(&self.empty_state),
                )
        }
    }

    let (handle, plain_state, rich_state, empty_state) = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        let plain = cx.new(|_| TooltipState::new());
        let rich = cx.new(|_| TooltipState::new());
        let empty = cx.new(|_| TooltipState::new());
        let p = plain.clone();
        let r = rich.clone();
        let e = empty.clone();
        let handle = MaterialRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
            cx.new(|_| ShortcutTooltips {
                plain_state: p,
                rich_state: r,
                empty_state: e,
            })
        })
        .unwrap();
        (handle.into(), plain, rich, empty)
    });
    frame(handle, cx);

    // Show plain tooltip with shortcut created via MaterialElementExt::tooltip.
    cx.update(|cx| plain_state.update(cx, |state, cx| state.show(cx)));
    frame(handle, cx);
    cx.update_window(handle, |_, window, _| {
        let tip = find(window, &[], &"tooltip".into()).unwrap();
        assert_eq!(tip.role(), Some(Role::Tooltip));
        assert!(
            find(window, tip.path(), &"tooltip-shortcut".into()).is_some(),
            "plain tooltip renders formatted shortcut pill"
        );
    })
    .unwrap();
    cx.update(|cx| plain_state.update(cx, |state, cx| state.dismiss(cx)));
    frame(handle, cx);

    // Show rich tooltip with title and shortcut.
    cx.update(|cx| rich_state.update(cx, |state, cx| state.show(cx)));
    frame(handle, cx);
    cx.update_window(handle, |_, window, _| {
        let tip = find(window, &[], &"tooltip".into()).unwrap();
        assert!(
            find(window, tip.path(), &"tooltip-shortcut".into()).is_some(),
            "rich tooltip renders formatted shortcut pill in header"
        );
    })
    .unwrap();
    cx.update(|cx| rich_state.update(cx, |state, cx| state.dismiss(cx)));
    frame(handle, cx);

    // Empty shortcut string is ignored.
    cx.update(|cx| empty_state.update(cx, |state, cx| state.show(cx)));
    frame(handle, cx);
    cx.update_window(handle, |_, window, _| {
        let tip = find(window, &[], &"tooltip".into()).unwrap();
        assert!(
            find(window, tip.path(), &"tooltip-shortcut".into()).is_none(),
            "empty shortcut must not render a shortcut pill"
        );
    })
    .unwrap();
    cx.update(|cx| empty_state.update(cx, |state, cx| state.dismiss(cx)));
    frame(handle, cx);

    // Chained .badge_dot().tooltip(...).context_menu(...) opens context menu on right click.
    cx.update_window(handle, |_, window, cx| {
        let trigger = find(window, &[], &"chained-btn".into()).unwrap();
        let pos = trigger.bounds().center();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Right,
                position: pos,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Right,
                position: pos,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(handle, cx);
    assert!(element(handle, "chained-action", cx).is_some());
}

#[gpui::test]
fn tooltip_custom_show_and_hide_delays(cx: &mut TestAppContext) {
    struct DelayTooltipView;

    impl Render for DelayTooltipView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().p_8().child(
                Tooltip::plain(
                    "fast-tip",
                    div()
                        .id("fast-trigger")
                        .test_support()
                        .w(px(80.))
                        .h(px(32.)),
                    "Fast tooltip",
                )
                .show_delay(Duration::from_millis(100))
                .hide_delay(Duration::from_millis(50)),
            )
        }
    }

    let handle = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| DelayTooltipView)
        })
        .unwrap()
        .into()
    });
    frame(handle, cx);

    let trigger_center = cx
        .update_window(handle, |_, window, _| {
            find(window, &[], &"fast-trigger".into())
                .unwrap()
                .bounds()
                .center()
        })
        .unwrap();
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: trigger_center,
                pressed_button: None,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(handle, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    cx.update_window(handle, |_, window, _| {
        assert!(
            find(window, &[], &"tooltip".into()).is_some(),
            "custom 100 ms show_delay opens before default 500 ms"
        );
    })
    .unwrap();

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: point(px(2.), px(2.)),
                pressed_button: None,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(handle, cx);
    cx.executor().advance_clock(Duration::from_millis(70));
    frame(handle, cx);
    cx.update_window(handle, |_, window, _| {
        assert!(
            find(window, &[], &"tooltip".into()).is_none(),
            "custom 50 ms hide_delay closes before default 200 ms"
        );
    })
    .unwrap();
}

#[gpui::test]
fn transient_tooltip_suppressed_by_descendant_menu_controlled_and_uncontrolled(
    cx: &mut TestAppContext,
) {
    use gpui_material::{Menu, MenuItem};

    struct MenuTooltipFixture {
        controlled_open: bool,
    }

    impl Render for MenuTooltipFixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = cx.entity();
            div()
                .flex()
                .gap_12()
                .p_12()
                .child(
                    Tooltip::plain(
                        "uncontrolled-menu-tip",
                        Menu::new(
                            "uncontrolled-menu",
                            Button::filled("uncontrolled-trigger", "Actions"),
                            [MenuItem::new("uncontrolled-item", "Rename")],
                        ),
                        "Open uncontrolled actions",
                    )
                    .show_delay(Duration::from_millis(100))
                    .hide_delay(Duration::from_millis(50)),
                )
                .child(
                    Tooltip::plain(
                        "controlled-menu-tip",
                        Menu::new(
                            "controlled-menu",
                            Button::filled("controlled-trigger", "Controlled"),
                            [MenuItem::new("controlled-item", "Duplicate")],
                        )
                        .open(self.controlled_open)
                        .on_open_change(move |open, _, cx| {
                            entity.update(cx, |model, cx| {
                                model.controlled_open = open;
                                cx.notify();
                            });
                        }),
                        "Open controlled actions",
                    )
                    .show_delay(Duration::from_millis(100))
                    .hide_delay(Duration::from_millis(50)),
                )
        }
    }

    let (handle, view) = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(false);
        let view = cx.new(|_| MenuTooltipFixture {
            controlled_open: false,
        });
        let handle =
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, _| view.clone()).unwrap();
        (handle.into(), view)
    });
    cx.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    frame(handle, cx);

    // --- Uncontrolled Menu ---
    let uncontrolled_center = element(handle, "uncontrolled-trigger", cx)
        .unwrap()
        .bounds()
        .center();
    move_pointer(handle, uncontrolled_center, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Open uncontrolled actions")
    );

    // Clicking the trigger opens the menu while pointer stays on the trigger.
    // Even on the very first draw after opening, no tooltip or exit animation overlaps the menu.
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: uncontrolled_center,
                click_count: 1,
                first_mouse: false,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: uncontrolled_center,
                click_count: 1,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(
            find(window, &[], &"uncontrolled-item".into()).is_some(),
            "uncontrolled menu opened"
        );
        assert!(
            find(window, &[], &"tooltip".into()).is_none(),
            "tooltip must be suppressed on the exact frame menu opens"
        );
        assert!(
            find(window, &[], &"tooltip-exit".into()).is_none(),
            "tooltip exit animation must not linger over open menu"
        );
    })
    .unwrap();
    frame(handle, cx);

    // Moving pointer off and back onto the trigger while menu stays open must stay suppressed.
    move_pointer(handle, point(px(2.), px(2.)), cx);
    move_pointer(handle, uncontrolled_center, cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    frame(handle, cx);
    assert!(element(handle, "uncontrolled-item", cx).is_some());
    assert!(
        element(handle, "tooltip", cx).is_none(),
        "tooltip remains suppressed while uncontrolled menu is open"
    );

    // Closing the menu clears suppression without flashing the tooltip open on close.
    cx.simulate_keystrokes(handle, "escape");
    frame(handle, cx);
    assert!(element(handle, "uncontrolled-item", cx).is_none());
    assert!(
        element(handle, "tooltip", cx).is_none(),
        "tooltip does not flash open on menu close frame"
    );

    // Hovering fresh after close shows the tooltip normally again.
    move_pointer(handle, point(px(2.), px(2.)), cx);
    move_pointer(handle, uncontrolled_center, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Open uncontrolled actions")
    );
    move_pointer(handle, point(px(2.), px(2.)), cx);
    cx.executor().advance_clock(Duration::from_millis(250));
    frame(handle, cx);

    // --- Controlled Menu ---
    let controlled_center = element(handle, "controlled-trigger", cx)
        .unwrap()
        .bounds()
        .center();
    move_pointer(handle, controlled_center, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Open controlled actions")
    );

    // Flipping .open(true) suppresses the tooltip on the exact first draw (zero 1-frame overlap).
    cx.update(|cx| {
        view.update(cx, |model, cx| {
            model.controlled_open = true;
            cx.notify();
        });
    });
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(
            find(window, &[], &"controlled-item".into()).is_some(),
            "controlled menu opened"
        );
        assert!(
            find(window, &[], &"tooltip".into()).is_none(),
            "tooltip must be suppressed on exact frame controlled menu opens"
        );
        assert!(
            find(window, &[], &"tooltip-exit".into()).is_none(),
            "no tooltip exit animation while controlled menu is open"
        );
    })
    .unwrap();
    frame(handle, cx);

    // Hovering trigger while controlled menu remains open stays suppressed.
    move_pointer(handle, point(px(2.), px(2.)), cx);
    move_pointer(handle, controlled_center, cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());

    // Closing controlled menu restores tooltip behavior for subsequent hovers.
    cx.update(|cx| {
        view.update(cx, |model, cx| {
            model.controlled_open = false;
            cx.notify();
        });
    });
    frame(handle, cx);
    assert!(element(handle, "controlled-item", cx).is_none());
    assert!(element(handle, "tooltip", cx).is_none());

    move_pointer(handle, point(px(2.), px(2.)), cx);
    move_pointer(handle, controlled_center, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Open controlled actions")
    );
}

#[gpui::test]
fn transient_tooltip_suppressed_by_descendant_split_button_and_exposed_dropdown(
    cx: &mut TestAppContext,
) {
    use gpui_material::{
        DropdownOption, ExposedDropdown, ExposedDropdownState, MenuItem, SplitButton,
    };

    struct PopupControlFixture {
        dropdown: Entity<ExposedDropdownState>,
        dropdown_open: bool,
    }

    impl Render for PopupControlFixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap_12()
                .p_12()
                .child(
                    Tooltip::plain(
                        "split-tip",
                        SplitButton::new(
                            "split-btn",
                            "Send",
                            "More send options",
                            [MenuItem::new("split-schedule", "Schedule send")],
                        ),
                        "Send message or choose schedule",
                    )
                    .show_delay(Duration::from_millis(100))
                    .hide_delay(Duration::from_millis(50)),
                )
                .child(
                    Tooltip::plain(
                        "dropdown-tip",
                        ExposedDropdown::new(
                            "dropdown-field",
                            "Priority",
                            &self.dropdown,
                            [
                                DropdownOption::new("opt-low", "Low"),
                                DropdownOption::new("opt-high", "High"),
                            ],
                        )
                        .open(self.dropdown_open),
                        "Choose task priority",
                    )
                    .show_delay(Duration::from_millis(100))
                    .hide_delay(Duration::from_millis(50)),
                )
        }
    }

    let (handle, view) = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        let mut view = None;
        let handle = MaterialRoot::open_window(WindowOptions::default(), cx, |window, cx| {
            let dropdown = cx.new(|cx| ExposedDropdownState::new("", false, window, cx));
            let entity = cx.new(|_| PopupControlFixture {
                dropdown,
                dropdown_open: false,
            });
            view = Some(entity.clone());
            entity
        })
        .unwrap();
        (handle.into(), view.unwrap())
    });
    cx.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    frame(handle, cx);

    // SplitButton trailing dropdown menu suppresses ancestor tooltip.
    let split_trailing = cx
        .update_window(handle, |_, window, _| {
            find(
                window,
                &[],
                &(gpui::ElementId::from("split-btn"), "secondary").into(),
            )
            .unwrap()
            .bounds()
            .center()
        })
        .unwrap();
    move_pointer(handle, split_trailing, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Send message or choose schedule")
    );

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: split_trailing,
                click_count: 1,
                first_mouse: false,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: split_trailing,
                click_count: 1,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    frame(handle, cx);
    assert!(element(handle, "split-schedule", cx).is_some());
    assert!(
        element(handle, "tooltip", cx).is_none(),
        "opening SplitButton menu immediately suppresses ancestor tooltip"
    );

    cx.simulate_keystrokes(handle, "escape");
    frame(handle, cx);
    assert!(element(handle, "split-schedule", cx).is_none());

    // ExposedDropdown popup suppresses ancestor tooltip.
    let dropdown_center = cx
        .update_window(handle, |_, window, _| {
            find(
                window,
                &[],
                &(gpui::ElementId::from("dropdown-field"), "combobox").into(),
            )
            .unwrap()
            .bounds()
            .center()
        })
        .unwrap();
    move_pointer(handle, dropdown_center, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Choose task priority")
    );

    cx.update(|cx| {
        view.update(cx, |model, cx| {
            model.dropdown_open = true;
            cx.notify();
        });
    });
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        assert!(
            find(window, &[], &"tooltip".into()).is_none(),
            "opening ExposedDropdown suppresses ancestor tooltip on same frame"
        );
    })
    .unwrap();
    frame(handle, cx);
    move_pointer(handle, point(px(2.), px(2.)), cx);
    move_pointer(handle, dropdown_center, cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    frame(handle, cx);
    assert!(element(handle, "tooltip", cx).is_none());

    cx.update(|cx| {
        view.update(cx, |model, cx| {
            model.dropdown_open = false;
            cx.notify();
        });
    });
    frame(handle, cx);
    move_pointer(handle, point(px(2.), px(2.)), cx);
    move_pointer(handle, dropdown_center, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Choose task priority")
    );
}

#[gpui::test]
fn nested_and_sibling_tooltips_scope_suppression_to_transient_ancestors_only(
    cx: &mut TestAppContext,
) {
    use gpui_material::{Menu, MenuItem};

    struct ScopedTooltipFixture {
        menu_a_open: bool,
        persistent_menu_open: bool,
        persistent_tip: Entity<TooltipState>,
    }

    impl Render for ScopedTooltipFixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap_12()
                .p_12()
                .child(
                    Tooltip::plain(
                        "outer-tip-a",
                        Tooltip::plain(
                            "inner-tip-a",
                            Menu::new(
                                "menu-a",
                                Button::filled("trigger-a", "Menu A"),
                                [MenuItem::new("item-a", "Action A")],
                            )
                            .open(self.menu_a_open),
                            "Inner tip A",
                        )
                        .show_delay(Duration::from_millis(100))
                        .hide_delay(Duration::from_millis(50)),
                        "Outer tip A",
                    )
                    .show_delay(Duration::from_millis(100))
                    .hide_delay(Duration::from_millis(50)),
                )
                .child(
                    Tooltip::plain(
                        "sibling-tip-b",
                        Button::filled("trigger-b", "Sibling B"),
                        "Sibling tip B",
                    )
                    .show_delay(Duration::from_millis(100))
                    .hide_delay(Duration::from_millis(50)),
                )
                .child(
                    Tooltip::rich(
                        "persistent-tip-c",
                        Menu::new(
                            "menu-c",
                            Button::filled("trigger-c", "Persistent C"),
                            [MenuItem::new("item-c", "Action C")],
                        )
                        .open(self.persistent_menu_open),
                        "Persistent title",
                        "Persistent body C",
                    )
                    .persistent(&self.persistent_tip),
                )
        }
    }

    let (handle, view, persistent_tip) = cx.update(|cx| {
        crate::init_gallery(cx);
        cx.set_reduce_motion(true);
        let persistent_tip = cx.new(|_| TooltipState::new());
        let view = cx.new(|_| ScopedTooltipFixture {
            menu_a_open: false,
            persistent_menu_open: false,
            persistent_tip: persistent_tip.clone(),
        });
        let handle =
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, _| view.clone()).unwrap();
        (handle.into(), view, persistent_tip)
    });
    cx.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    frame(handle, cx);

    // Open sibling Tooltip B via hover.
    let trigger_b = element(handle, "trigger-b", cx).unwrap().bounds().center();
    move_pointer(handle, trigger_b, cx);
    cx.executor().advance_clock(Duration::from_millis(120));
    frame(handle, cx);
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Sibling tip B")
    );

    // Open Menu A inside nested Tooltip A: sibling Tooltip B must remain unaffected!
    cx.update(|cx| {
        view.update(cx, |model, cx| {
            model.menu_a_open = true;
            cx.notify();
        });
    });
    frame(handle, cx);
    assert!(element(handle, "item-a", cx).is_some());
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Sibling tip B"),
        "opening menu inside Tooltip A must not suppress unrelated sibling Tooltip B"
    );

    // Moving pointer onto trigger A while Menu A is open suppresses both outer and inner Tooltip A.
    let trigger_a = element(handle, "trigger-a", cx).unwrap().bounds().center();
    move_pointer(handle, trigger_a, cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    frame(handle, cx);
    assert!(
        element(handle, "tooltip", cx).is_none(),
        "both outer and inner ancestor tooltips around Menu A must stay suppressed"
    );

    // Persistent tooltips are caller-controlled and NOT suppressed by descendant popups.
    cx.update(|cx| {
        persistent_tip.update(cx, |state, cx| state.show(cx));
        view.update(cx, |model, cx| {
            model.menu_a_open = false;
            model.persistent_menu_open = true;
            cx.notify();
        });
    });
    frame(handle, cx);
    assert!(element(handle, "item-c", cx).is_some());
    assert_eq!(
        element(handle, "tooltip", cx).unwrap().label(),
        Some("Persistent body C"),
        "caller-controlled persistent tooltips are not suppressed"
    );
}
