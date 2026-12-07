use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, Entity, FocusHandle, Hsla, IntoElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window,
    accesskit::Toggled, div, prelude::FluentBuilder, px,
};
use gpui_base::{Button, Toggle};
use gpui_material_foundation::{
    InteractionSource, InteractionState, InteractionTracker, ThemeScope,
    control_feedback::{FeedbackState, activate_feedback, feedback_target},
    current_material_theme,
};
use gpui_material_theme::{MotionKind, MotionSpeed};

use super::{
    style::{ActionLayout, ActionStyle, animate_visuals, resolve_palette},
    surface::render_visual_surface,
};

pub(crate) type Activate = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type Change = Rc<dyn Fn(bool, &mut Window, &mut App)>;

pub(crate) enum InvokeAction {
    Full(Activate),
    AccessibleOnly(Activate),
}

impl InvokeAction {
    pub(crate) fn into_parts(self) -> (Activate, bool) {
        match self {
            Self::Full(callback) => (callback, false),
            Self::AccessibleOnly(callback) => (callback, true),
        }
    }

    pub(crate) fn into_callback(self) -> Activate {
        match self {
            Self::Full(callback) | Self::AccessibleOnly(callback) => callback,
        }
    }
}

pub(crate) enum Action {
    Invoke(Option<InvokeAction>),
    Toggle {
        selected: bool,
        on_change: Option<Change>,
    },
    Select {
        role: Role,
        selected: bool,
        set_position: Option<(usize, usize)>,
        on_activate: Option<InvokeAction>,
    },
}

pub(crate) struct ActionControl {
    pub(crate) id: ElementId,
    pub(crate) label: SharedString,
    pub(crate) focus: Option<FocusHandle>,
    pub(crate) disabled: bool,
    pub(crate) action: Action,
    pub(crate) style: ActionStyle,
    pub(crate) content: AnyElement,
}

impl ActionControl {
    fn feedback(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) -> (Rc<RefCell<FeedbackState>>, FocusHandle) {
        let (feedback, focus) = window
            .use_keyed_state((self.id.clone(), "material-feedback"), cx, |_, cx| {
                (
                    Rc::new(RefCell::new(FeedbackState::default())),
                    cx.focus_handle(),
                )
            })
            .read(cx);
        (
            feedback.clone(),
            self.focus.as_ref().unwrap_or(focus).clone(),
        )
    }

    #[cfg(feature = "selection")]
    pub(crate) fn focus_handle(&self, window: &mut Window, cx: &mut App) -> FocusHandle {
        self.feedback(window, cx).1
    }

    pub(crate) fn clear_interaction(&self, window: &mut Window, cx: &mut App) {
        let (feedback, focus) = self.feedback(window, cx);
        let mut state = feedback.borrow_mut();
        state.clear();
        if focus.is_focused(window) {
            window.defer(cx, move |window, cx| {
                if focus.is_focused(window) {
                    window.blur(cx);
                }
            });
        }
    }

    pub(crate) fn render_layout(
        self,
        scale: f32,
        layout: ActionLayout,
        interaction_source: Option<&Entity<InteractionSource>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let tracker =
            interaction_source.map(|source| InteractionSource::track(source, &self.id, window, cx));
        self.render_with_tracker(scale, layout, tracker, window, cx)
    }

    pub(crate) fn interaction_snapshot(
        &self,
        dragged: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> InteractionState {
        let (feedback, focus) = self.feedback(window, cx);
        let mut state = feedback.borrow_mut();
        let enabled = !self.disabled;
        state.cancel_unavailable(enabled, window);
        state.set_dragged(enabled && dragged);
        state.interaction(enabled, &focus, window)
    }

    pub(crate) fn render_with_tracker(
        self,
        scale: f32,
        layout: ActionLayout,
        tracker: Option<InteractionTracker>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (feedback, focus) = self.feedback(window, cx);
        let style = self.style;
        let theme = current_material_theme(window, cx);
        let density = theme.layout.density;
        let direction = theme.layout.direction;
        let reduced = cx.reduce_motion();
        let (corner_kind, corner_speed) = style.corner_motion;
        let motion = theme.motion.spec(corner_kind, corner_speed, reduced);
        let effects = theme
            .motion
            .spec(MotionKind::Effects, MotionSpeed::Fast, reduced);
        let selected = layout.presentation_selected.unwrap_or(matches!(
            &self.action,
            Action::Toggle { selected: true, .. } | Action::Select { selected: true, .. }
        ));
        let palette = resolve_palette(style, layout, self.disabled, selected, window, cx);
        let visual_height = px(density.visual_size(style.height) * scale);
        let visual_width = layout
            .width
            .unwrap_or_else(|| px(density.visual_size(style.min_width) * scale));
        let target_height = px(density.interactive_size(style.height) * scale);
        let target_width = layout
            .width
            .unwrap_or_else(|| px(density.interactive_size(style.min_width.max(1.)) * scale));

        let interactive = !self.disabled && !layout.loading;
        let interaction = record_interaction(
            &feedback,
            &focus,
            tracker,
            self.disabled,
            layout.loading,
            layout.dragged,
            layout.decorative,
            window,
            cx,
        );
        let visuals = animate_visuals(
            &self.id,
            style,
            layout,
            interaction,
            selected,
            interactive,
            scale,
            motion,
            effects,
            reduced,
            window,
            cx,
        );
        let visual = render_visual_surface(
            style,
            layout,
            direction,
            scale,
            palette,
            visuals,
            interaction,
            reduced,
            &feedback,
        );

        // The visual may be smaller than the interactive target. GPUI and Base
        // retain a single target and semantic node as the shape changes.
        let content = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .min_w(visual_width)
            .max_w_full()
            .min_h(visual_height)
            .child(visual)
            .child(self.content);
        if layout.decorative {
            return div()
                .min_h(target_height)
                .min_w(target_width)
                .max_w_full()
                .text_color(palette.foreground)
                .child(content)
                .into_any_element();
        }
        render_action_control(
            self.id,
            self.label,
            self.disabled,
            focus,
            layout,
            self.action,
            content,
            feedback,
            palette.foreground,
            target_height,
            (target_width, layout.width.is_some()),
            window,
            cx,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn record_interaction(
    feedback: &RefCell<FeedbackState>,
    focus: &FocusHandle,
    tracker: Option<InteractionTracker>,
    disabled: bool,
    loading: bool,
    dragged: bool,
    decorative: bool,
    window: &Window,
    cx: &mut App,
) -> InteractionState {
    let interactive = !disabled && !loading;
    let mut state = feedback.borrow_mut();
    state.cancel_unavailable(interactive, window);
    state.set_dragged(interactive && dragged);
    let interaction = if decorative {
        let mut interaction = InteractionState::default();
        interaction.disabled = disabled;
        interaction
    } else if loading {
        // Keep keyboard focus ring visible while busy unless also disabled.
        let focus_state = state.interaction(!disabled, focus, window);
        let mut interaction = InteractionState::default();
        interaction.disabled = disabled;
        interaction.focus_visible = focus_state.focus_visible;
        interaction
    } else {
        state.interaction(interactive, focus, window)
    };
    state.track_snapshot(interaction, focus, tracker, cx);
    interaction
}

#[allow(clippy::too_many_arguments)]
fn render_action_control(
    id: ElementId,
    label: SharedString,
    disabled: bool,
    focus: FocusHandle,
    layout: ActionLayout,
    action: Action,
    content: impl IntoElement,
    feedback: Rc<RefCell<FeedbackState>>,
    foreground: Hsla,
    target_height: Pixels,
    width: (Pixels, bool),
    window: &Window,
    cx: &App,
) -> AnyElement {
    let interactive = !disabled && !layout.loading;
    match action {
        Action::Invoke(on_activate) => {
            let control = Button::new(id)
                .track_focus(&focus)
                .tab_stop(layout.tab_stop)
                .disabled(disabled)
                .accessibility_label(label)
                .when(layout.loading, |control| {
                    control.a11y_synthetic_children(|tree| {
                        tree.parent_node().set_busy();
                    })
                });
            let control =
                attach_invoke_handlers(control, on_activate, interactive, &feedback, window, cx);
            decorate(
                control,
                content,
                feedback,
                foreground,
                target_height,
                width,
                interactive,
            )
        }
        Action::Select {
            role,
            selected,
            set_position,
            on_activate,
        } => {
            let control = build_select_button(
                id,
                label,
                role,
                selected,
                set_position,
                disabled,
                &focus,
                layout,
                on_activate,
                interactive,
                &feedback,
                window,
                cx,
            );
            decorate(
                control,
                content,
                feedback,
                foreground,
                target_height,
                width,
                interactive,
            )
        }
        Action::Toggle {
            selected,
            on_change,
        } => {
            let control = Toggle::new(id)
                .track_focus(&focus)
                .tab_stop(layout.tab_stop)
                .pressed(selected)
                .disabled(disabled)
                .accessibility_label(label)
                .when(layout.loading, |control| {
                    control.a11y_synthetic_children(|tree| {
                        tree.parent_node().set_busy();
                    })
                });
            let control = match on_change {
                Some(on_change) if interactive => {
                    let pending = Rc::new(Cell::new(!selected));
                    let pending_arg = pending.clone();
                    let on_change = Rc::new(ThemeScope::bind_action(
                        move |window, cx| on_change(pending_arg.get(), window, cx),
                        window,
                        cx,
                    ));
                    let click_feedback = feedback.clone();
                    let semantic_feedback = feedback.clone();
                    let toggle = on_change.clone();
                    let semantic_pending = pending.clone();
                    control
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            if !semantic_feedback.borrow().is_dragged() {
                                semantic_pending.set(!selected);
                                toggle(window, cx);
                            }
                        })
                        .on_change(move |selected, event, window, cx| {
                            cx.stop_propagation();
                            if !click_feedback.borrow().blocks_activation(event) {
                                activate_feedback(event, &click_feedback, window, cx);
                                pending.set(selected);
                                on_change(window, cx);
                            }
                        })
                }
                _ => control,
            };
            decorate(
                control,
                content,
                feedback,
                foreground,
                target_height,
                width,
                interactive,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_select_button(
    id: ElementId,
    label: SharedString,
    role: Role,
    selected: bool,
    set_position: Option<(usize, usize)>,
    disabled: bool,
    focus: &FocusHandle,
    layout: ActionLayout,
    on_activate: Option<InvokeAction>,
    interactive: bool,
    feedback: &Rc<RefCell<FeedbackState>>,
    window: &Window,
    cx: &App,
) -> Button {
    let control = Button::new(id)
        .role(role)
        .track_focus(focus)
        .tab_stop(layout.tab_stop)
        .selected(selected)
        .disabled(disabled)
        .accessibility_label(label)
        .when(role == Role::Tab, |control| control.aria_selected(selected))
        .when(role != Role::Tab, |control| {
            control.aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
        })
        .when_some(set_position, |control, (position, size)| {
            control
                .aria_position_in_set(position)
                .aria_size_of_set(size)
        })
        .when(layout.loading, |control| {
            control.a11y_synthetic_children(|tree| {
                tree.parent_node().set_busy();
            })
        });
    attach_invoke_handlers(control, on_activate, interactive, feedback, window, cx)
}

fn attach_invoke_handlers(
    control: Button,
    on_activate: Option<InvokeAction>,
    interactive: bool,
    feedback: &Rc<RefCell<FeedbackState>>,
    window: &Window,
    cx: &App,
) -> Button {
    match on_activate {
        Some(action) if interactive => {
            let (on_activate, semantic_only) = action.into_parts();
            let on_activate = Rc::new(ThemeScope::bind_action(
                move |window, cx| on_activate(window, cx),
                window,
                cx,
            ));
            let click_feedback = feedback.clone();
            let semantic_feedback = feedback.clone();
            let invoke = on_activate.clone();
            control
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    if !semantic_feedback.borrow().is_dragged() {
                        invoke(window, cx);
                    }
                })
                .when(!semantic_only, |control| {
                    control.on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        if !click_feedback.borrow().blocks_activation(event) {
                            activate_feedback(event, &click_feedback, window, cx);
                            on_activate(window, cx);
                        }
                    })
                })
        }
        _ => control,
    }
}

fn decorate(
    control: impl Styled + StatefulInteractiveElement + ParentElement + IntoElement,
    content: impl IntoElement,
    feedback: Rc<RefCell<FeedbackState>>,
    foreground: Hsla,
    height: Pixels,
    (width, fixed_width): (Pixels, bool),
    enabled: bool,
) -> AnyElement {
    control
        .min_h(height)
        .min_w(width)
        .when(fixed_width, |control| control.w(width))
        .max_w_full()
        .text_color(foreground)
        .child(content)
        .when(enabled, |control| {
            feedback_target(control, feedback, true, None)
        })
        .into_any_element()
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use std::sync::{Arc, Mutex};

    use gpui::{
        AppContext as _, Context, Element as _, Render, RenderOnce as _, TestAppContext,
        WindowOptions, accesskit, canvas,
    };
    use gpui_material_foundation::MaterialRoot;
    use gpui_material_theme::MaterialTheme;

    use super::*;

    #[gpui::test]
    fn select_button_writes_expected_accesskit_role_set_and_click_action(cx: &mut TestAppContext) {
        type Captured = Arc<Mutex<Option<Vec<accesskit::Node>>>>;

        struct Probe {
            captured: Captured,
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let captured = self.captured.clone();
                canvas(
                    move |_, window, cx| {
                        let feedback = Rc::new(RefCell::new(FeedbackState::default()));
                        let focus = cx.focus_handle();
                        let inspect = |button: Button, window: &mut Window, cx: &mut App| {
                            let rendered = button.render(window, cx).into_element();
                            let role = rendered.a11y_role().unwrap_or(Role::Unknown);
                            let mut node = accesskit::Node::new(role);
                            rendered.write_a11y_info(&mut node);
                            node
                        };
                        let radio_selected = inspect(
                            build_select_button(
                                "r1".into(),
                                "Rule".into(),
                                Role::RadioButton,
                                true,
                                Some((1, 3)),
                                false,
                                &focus,
                                ActionLayout::default(),
                                None,
                                true,
                                &feedback,
                                window,
                                cx,
                            ),
                            window,
                            cx,
                        );
                        let radio_unselected = inspect(
                            build_select_button(
                                "r2".into(),
                                "Global".into(),
                                Role::RadioButton,
                                false,
                                Some((2, 3)),
                                false,
                                &focus,
                                ActionLayout::default(),
                                Some(InvokeAction::Full(Rc::new(|_, _| {}))),
                                true,
                                &feedback,
                                window,
                                cx,
                            ),
                            window,
                            cx,
                        );
                        let radio_disabled = inspect(
                            build_select_button(
                                "r3".into(),
                                "Direct".into(),
                                Role::RadioButton,
                                false,
                                Some((3, 3)),
                                true,
                                &focus,
                                ActionLayout::default(),
                                Some(InvokeAction::Full(Rc::new(|_, _| {}))),
                                false,
                                &feedback,
                                window,
                                cx,
                            ),
                            window,
                            cx,
                        );
                        let tab_selected = inspect(
                            build_select_button(
                                "t1".into(),
                                "Overview".into(),
                                Role::Tab,
                                true,
                                Some((1, 2)),
                                false,
                                &focus,
                                ActionLayout::default(),
                                None,
                                true,
                                &feedback,
                                window,
                                cx,
                            ),
                            window,
                            cx,
                        );
                        let tab_unselected = inspect(
                            build_select_button(
                                "t2".into(),
                                "Details".into(),
                                Role::Tab,
                                false,
                                Some((2, 2)),
                                false,
                                &focus,
                                ActionLayout::default(),
                                Some(InvokeAction::Full(Rc::new(|_, _| {}))),
                                true,
                                &feedback,
                                window,
                                cx,
                            ),
                            window,
                            cx,
                        );
                        *captured.lock().unwrap() = Some(vec![
                            radio_selected,
                            radio_unselected,
                            radio_disabled,
                            tab_selected,
                            tab_unselected,
                        ]);
                    },
                    |_, _, _, _| {},
                )
            }
        }

        let captured: Captured = Arc::new(Mutex::new(None));
        let result = captured.clone();
        let handle = cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| Probe { captured })
            })
            .unwrap()
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
        })
        .unwrap();

        let nodes = result.lock().unwrap().take().unwrap();
        let [
            radio_selected,
            radio_unselected,
            radio_disabled,
            tab_selected,
            tab_unselected,
        ] = nodes.as_slice()
        else {
            panic!("expected 5 nodes");
        };

        assert_eq!(radio_selected.role(), Role::RadioButton);
        assert_eq!(radio_selected.toggled(), Some(Toggled::True));
        assert_eq!(radio_selected.is_selected(), None);
        assert_eq!(radio_selected.position_in_set(), Some(1));
        assert_eq!(radio_selected.size_of_set(), Some(3));
        assert!(!radio_selected.supports_action(accesskit::Action::Click));

        assert_eq!(radio_unselected.role(), Role::RadioButton);
        assert_eq!(radio_unselected.toggled(), Some(Toggled::False));
        assert_eq!(radio_unselected.position_in_set(), Some(2));
        assert_eq!(radio_unselected.size_of_set(), Some(3));
        assert!(radio_unselected.supports_action(accesskit::Action::Click));

        assert_eq!(radio_disabled.role(), Role::RadioButton);
        assert!(radio_disabled.is_disabled());
        assert!(!radio_disabled.supports_action(accesskit::Action::Click));

        assert_eq!(tab_selected.role(), Role::Tab);
        assert_eq!(tab_selected.is_selected(), Some(true));
        assert_eq!(tab_selected.toggled(), None);
        assert_eq!(tab_selected.position_in_set(), Some(1));
        assert_eq!(tab_selected.size_of_set(), Some(2));
        assert!(!tab_selected.supports_action(accesskit::Action::Click));

        assert_eq!(tab_unselected.role(), Role::Tab);
        assert_eq!(tab_unselected.is_selected(), Some(false));
        assert_eq!(tab_unselected.toggled(), None);
        assert_eq!(tab_unselected.position_in_set(), Some(2));
        assert_eq!(tab_unselected.size_of_set(), Some(2));
        assert!(tab_unselected.supports_action(accesskit::Action::Click));
    }
}
