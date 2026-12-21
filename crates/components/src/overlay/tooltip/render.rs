use std::{cell::Cell, rc::Rc};

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton, ParentElement,
    Pixels, RenderOnce, Role, StatefulInteractiveElement, Style, Styled, Window, canvas, deferred,
    div, point, prelude::FluentBuilder, px,
};
use gpui_base::{Placement, TestSupportExt};
use gpui_material_foundation::{
    OverlayMotion, ScaledOverlay, ThemeScope, TooltipSuppressionScope, current_material_theme,
};

use super::super::modal::ZLayer;
use super::interaction::{Dismiss, Interaction};
use super::surface::tooltip_surface;
use super::{DismissTooltip, FocusTooltipAction, FocusTooltipTrigger, Tooltip, TooltipPositioner};

#[derive(Clone, Default)]
struct Geometry {
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    placed: Rc<Cell<Bounds<Pixels>>>,
    side: Rc<Cell<Option<Placement>>>,
}

/// Skips layout, prepaint, and paint for a deferred transient tooltip overlay
/// when a descendant popup suppressed ancestor tooltips on the current frame.
struct SuppressedOverlay {
    child: AnyElement,
    suppressed: Rc<Cell<bool>>,
}

impl SuppressedOverlay {
    fn new(child: impl IntoElement, suppressed: Rc<Cell<bool>>) -> Self {
        Self {
            child: child.into_any_element(),
            suppressed,
        }
    }
}

impl Element for SuppressedOverlay {
    type RequestLayoutState = bool;
    type PrepaintState = bool;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, bool) {
        if self.suppressed.get() {
            return (window.request_layout(Style::default(), None, cx), false);
        }
        (self.child.request_layout(window, cx), true)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        mounted: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if !*mounted || self.suppressed.get() {
            return false;
        }
        self.child.prepaint(window, cx);
        true
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut bool,
        prepainted: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *prepainted && !self.suppressed.get() {
            self.child.paint(window, cx);
        }
    }
}

fn toggle_persistent_tooltip(
    open: bool,
    visibility: &gpui::Entity<super::TooltipState>,
    dismiss: &Dismiss,
    window: &mut Window,
    cx: &mut App,
) {
    if open {
        dismiss.request(window, cx);
    } else {
        visibility.update(cx, |state, cx| state.show(cx));
    }
}

impl RenderOnce for Tooltip {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = self.label_visible.is_some();
        let state = window.use_keyed_state(
            (self.id.clone(), "tooltip-interaction"),
            cx,
            Interaction::new,
        );
        let geometry = window
            .use_keyed_state((self.id.clone(), "tooltip-geometry"), cx, |_, _| {
                Geometry::default()
            })
            .read(cx)
            .clone();
        let transient = !label && self.enable_user_input && self.persistent.is_none();
        state.update(cx, |state, cx| {
            state.configure(
                transient,
                (self.show_delay, self.hide_delay),
                self.trigger_focus.as_ref(),
                self.persistent.as_ref(),
                window,
                cx,
            )
        });
        let open = self.label_visible.unwrap_or_else(|| {
            self.persistent.as_ref().map_or_else(
                || state.read(cx).is_open(window, cx),
                |state| state.read(cx).is_visible(),
            )
        });
        let surface = state.read(cx).surface.clone();
        let first = self.focus_target.clone().or_else(|| {
            self.action
                .as_ref()
                .filter(|_| self.action_content.is_none())
                .map(|action| action.focus.clone())
        });
        let anchor = geometry.anchor.get();
        state.update(cx, |state, cx| {
            state.present(
                !label && open && anchor.is_some(),
                self.trigger_focus.as_ref(),
                self.focusable
                    .then(|| first.clone().unwrap_or_else(|| surface.clone())),
                window,
                cx,
            )
        });

        let dismiss = Dismiss {
            transient: state.clone(),
            persistent: self.persistent.clone(),
            request: self.on_dismiss_request.clone(),
        };
        let on_escape = dismiss.clone();
        let dismiss_click = dismiss.clone();
        let dismiss_collapse = dismiss.clone();
        let hover = state.clone();
        let measured = geometry.anchor.clone();
        let persistent_trigger = self.persistent.is_some() && !label;
        let trigger_label = self
            .title
            .as_ref()
            .filter(|title| !title.trim().is_empty())
            .cloned()
            .or_else(|| (!self.text.trim().is_empty()).then(|| self.text.clone()));
        let trigger_id: ElementId = if label {
            "label-anchor".into()
        } else if persistent_trigger {
            (self.id.clone(), "trigger").into()
        } else {
            "tooltip-trigger".into()
        };
        let trigger_a11y_id = format!("{}-trigger", self.id);
        // Avoid setting an outer `Role::Group` wrapper around transient triggers so
        // Windows UIA does not emit a duplicate container node around controls.
        // Persistent tooltips expose a scoped `Role::Group` trigger container so
        // `aria_expanded` and `Expand`/`Collapse` actions are exported to AccessKit.
        let trigger = div()
            .id(trigger_id)
            .when(persistent_trigger, |trigger| {
                trigger
                    .role(Role::Group)
                    .accessibility_id(trigger_a11y_id)
                    .when_some(trigger_label, |trigger, label| trigger.aria_label(label))
                    .aria_expanded(open)
            })
            .when(!self.text.trim().is_empty(), |trigger| {
                trigger.aria_description(self.text.clone())
            })
            .when(open && !label, |trigger| {
                trigger.when_some(first.clone(), |trigger, first| {
                    trigger.key_context("MaterialTooltipTrigger").on_action(
                        move |_: &FocusTooltipAction, window, cx| first.focus(window, cx),
                    )
                })
            })
            .when(transient, |trigger| {
                trigger.on_hover(move |hovering, window, cx| {
                    hover.update(cx, |state, cx| state.hover(false, *hovering, window, cx));
                })
            })
            .when_some(
                self.persistent
                    .clone()
                    .filter(|_| self.enable_user_input && !label),
                |trigger, visibility| {
                    let press = state.clone();
                    let release = state.clone();
                    let release_outside = state.clone();
                    let key = visibility.clone();
                    let click_visibility = visibility.clone();
                    let expand_visibility = visibility.clone();
                    trigger
                        .capture_any_mouse_down(move |event, _, cx| {
                            if event.button == MouseButton::Left {
                                press.update(cx, |state, _| state.pressed = true);
                            }
                        })
                        .capture_any_mouse_up(move |event, _, cx| {
                            if event.button == MouseButton::Left
                                && release.update(cx, |state, _| std::mem::take(&mut state.pressed))
                            {
                                visibility.update(cx, |state, cx| state.show(cx));
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                            release_outside.update(cx, |state, _| state.pressed = false);
                        })
                        .capture_key_down(move |event, _, cx| {
                            if !event.is_held
                                && matches!(event.keystroke.key.as_str(), "enter" | "space")
                            {
                                key.update(cx, |state, cx| state.show(cx));
                            }
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            toggle_persistent_tooltip(
                                open,
                                &click_visibility,
                                &dismiss_click,
                                window,
                                cx,
                            );
                        })
                        .on_a11y_action(
                            if open {
                                AccessibleAction::Collapse
                            } else {
                                AccessibleAction::Expand
                            },
                            move |_, window, cx| {
                                toggle_persistent_tooltip(
                                    open,
                                    &expand_visibility,
                                    &dismiss_collapse,
                                    window,
                                    cx,
                                );
                            },
                        )
                },
            )
            .relative()
            .children(self.trigger.take())
            .child(
                canvas(
                    move |bounds, window, _| {
                        let anchor = (!label
                            || !bounds.intersect(&window.content_mask().bounds).is_empty())
                        .then_some(bounds);
                        if measured.replace(anchor) != anchor && open {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        let frame_suppressed = Rc::new(Cell::new(false));
        let trigger = if transient {
            let suppression_state = state.clone();
            let placed = geometry.placed.clone();
            TooltipSuppressionScope::new(trigger, frame_suppressed.clone())
                .on_finish(move |suppressed, window, cx| {
                    if suppressed {
                        placed.set(Bounds::default());
                    }
                    suppression_state.update(cx, |state, cx| {
                        state.set_descendant_suppressed(suppressed, window, cx);
                    });
                })
                .into_any_element()
        } else if persistent_trigger {
            trigger.test_support().into_any_element()
        } else {
            trigger.into_any_element()
        };
        let mut root =
            div()
                .id(self.id.clone())
                .relative()
                .child(trigger)
                .when(open && !label, |root| {
                    root.key_context("MaterialTooltip").on_action(
                        move |_: &DismissTooltip, window, cx| {
                            on_escape.request(window, cx);
                        },
                    )
                });
        let Some(anchor) = anchor else {
            return root;
        };
        let Some(motion) = OverlayMotion::sample(&self.id, open, window, cx) else {
            return root;
        };
        let last = geometry.placed.get();
        if !open && last.size.width <= px(0.) {
            return root;
        }

        let viewport = window.viewport_size();
        let theme = current_material_theme(window, cx);
        let direction = theme.layout.direction;
        let style = self.appearance.resolve(self.rich, viewport, motion, &theme);
        let view = tooltip_surface(
            &mut self,
            open || label,
            open && !label,
            style,
            motion,
            window,
            cx,
        );
        let margin = self.appearance.margin(viewport);
        let view = if label {
            // The overlay owns the accessible text for its decorative children.
            div()
                .id("label-content")
                .role(Role::Group)
                .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
                .child(
                    view.max_h((viewport.height - margin * 2.) * motion.scale)
                        .overflow_hidden(),
                )
                .into_any_element()
        } else {
            view.into_any_element()
        };
        let caret = self.appearance.caret.take();
        let resolved_side = geometry.side.clone();
        let shift_tab = first.clone();
        let return_focus = self.trigger_focus;
        let anchor_bounds = geometry.anchor.clone();
        let tip = div()
            .id(match (label, open) {
                (true, true) => "label",
                (true, false) => "label-exit",
                (false, true) => "tooltip",
                (false, false) => "tooltip-exit",
            })
            .relative()
            .test_support()
            .opacity(motion.alpha)
            .when(open, |tip| {
                tip.role(Role::Tooltip)
                    .accessibility_id(format!(
                        "{}-{}",
                        self.id,
                        if label { "label" } else { "tooltip" }
                    ))
                    .when(!self.text.trim().is_empty(), |tip| {
                        tip.aria_label(self.text)
                    })
                    .when(!label, |tip| {
                        tip.track_focus(&surface)
                            .key_context("MaterialTooltipContent")
                            .on_action(move |_: &FocusTooltipTrigger, window, cx| {
                                if let Some(trigger) = &return_focus
                                    && shift_tab
                                        .as_ref()
                                        .is_some_and(|first| first.is_focused(window))
                                {
                                    trigger.focus(window, cx);
                                } else {
                                    cx.propagate();
                                }
                            })
                    })
                    .when(transient, |tip| {
                        tip.on_hover(move |hovering, window, cx| {
                            state.update(cx, |state, cx| state.hover(true, *hovering, window, cx));
                        })
                    })
                    .when(!label && dismiss.persistent.is_some(), |tip| {
                        tip.on_mouse_down_out(move |event, window, cx| {
                            if !anchor_bounds
                                .get()
                                .is_some_and(|anchor| anchor.contains(&event.position))
                            {
                                dismiss.request(window, cx);
                            }
                        })
                    })
            })
            .child(view)
            .children(caret.map(|caret| {
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        caret.paint(bounds, anchor, resolved_side.get(), style, window);
                    },
                )
                .absolute()
                .inset_0()
            }));
        let scaled = ScaledOverlay::new(
            motion
                .text(tip, window)
                .when(!open, |tip| tip.w(last.size.width * motion.scale)),
            motion,
            |_| point(0.5, 0.5),
        );
        let positioner = if open {
            let positioner = self.positioner.map_or_else(
                || {
                    TooltipPositioner::side(anchor)
                        .placement(self.placement)
                        .offset(self.offset)
                },
                |positioner| positioner(anchor, viewport, direction),
            );
            positioner
                .into_base(direction)
                .margin(margin)
                .when(!label, gpui_base::Positioner::occlude)
                .on_position(move |resolved| {
                    geometry.placed.set(resolved.bounds);
                    geometry.side.set(resolved.placement);
                })
                .child(scaled)
        } else {
            gpui_base::Positioner::corner(Anchor::TopLeft, last.origin)
                .margin(margin)
                .child(scaled.width(last.size.width))
        };
        let overlay = ThemeScope::inherit(positioner, window, cx);
        let overlay = if transient {
            SuppressedOverlay::new(overlay, frame_suppressed).into_any_element()
        } else {
            overlay
        };
        root = root.child(deferred(overlay).with_priority(ZLayer::TOOLTIP.priority()));
        root
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use std::cell::Cell;

    use gpui::{AppContext as _, Context, Render, TestAppContext, WindowOptions};
    use gpui_material_foundation::{MaterialRoot, test::TestAppContextExt as _};
    use gpui_material_theme::MaterialTheme;

    use super::*;
    use crate::TooltipState;

    #[gpui::test]
    fn persistent_tooltip_toggle_shows_and_honors_dismiss_request(cx: &mut TestAppContext) {
        struct Empty;
        impl Render for Empty {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty));

        cx.update_window(handle, |_, window, cx| {
            let interaction = cx.new(|cx| Interaction::new(window, cx));
            let state = cx.new(|_| TooltipState::new());

            // Without on_dismiss_request, Expand opens and Collapse dismisses directly.
            let direct_dismiss = Dismiss {
                transient: interaction.clone(),
                persistent: Some(state.clone()),
                request: None,
            };
            toggle_persistent_tooltip(false, &state, &direct_dismiss, window, cx);
            assert!(state.read(cx).is_visible());
            toggle_persistent_tooltip(true, &state, &direct_dismiss, window, cx);
            assert!(!state.read(cx).is_visible());

            // With on_dismiss_request, Collapse delegates to the caller callback.
            let dismiss_calls = Rc::new(Cell::new(0));
            let calls = dismiss_calls.clone();
            let guarded_dismiss = Dismiss {
                transient: interaction,
                persistent: Some(state.clone()),
                request: Some(Rc::new(move |_, _| {
                    calls.set(calls.get() + 1);
                })),
            };
            toggle_persistent_tooltip(false, &state, &guarded_dismiss, window, cx);
            assert!(state.read(cx).is_visible());
            toggle_persistent_tooltip(true, &state, &guarded_dismiss, window, cx);
            assert_eq!(dismiss_calls.get(), 1);
            assert!(
                state.read(cx).is_visible(),
                "caller veto keeps persistent tooltip open"
            );
        })
        .unwrap();
    }
}
