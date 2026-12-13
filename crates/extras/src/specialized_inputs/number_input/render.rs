use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, Focusable, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_base::{Button as BaseButton, NumberInput as BaseNumberInput, TestSupportExt};
use gpui_material_components::{Icon, IconName, Text, TextField};
use gpui_material_foundation::{
    FocusRingPlacement, ThemeScope, color,
    control_feedback::{activate_feedback, feedback_overlay, feedback_target, ripple_state},
    current_material_strings, current_material_theme_rc,
};
use gpui_material_theme::{ColorRole, CornerRole, DISABLED_CONTENT_OPACITY, Density, Direction};

use super::{NumberInput, NumberInputStepper, NumberStepAction, StepCallback};

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let button_side = match theme.layout.density {
            Density::Compact => px(32.),
            Density::Standard => px(36.),
            Density::Comfortable => px(40.),
        };
        let editor = self.state.read(cx).editor().clone();
        let editor_focus = self.state.read(cx).focus_handle(cx);
        let state_disabled = self.state.read(cx).is_disabled(cx);
        let state_readonly = self.state.read(cx).is_readonly(cx);
        let disabled = self.disabled || state_disabled;
        let can_dec = !disabled && !state_readonly && self.state.read(cx).can_decrement(cx);
        let can_inc = !disabled && !state_readonly && self.state.read(cx).can_increment(cx);

        let icon_enabled = color(theme.colors.color(ColorRole::OnSurfaceVariant));
        let icon_disabled =
            color(theme.colors.color(ColorRole::OnSurface)).opacity(DISABLED_CONTENT_OPACITY);
        let state_ink = color(theme.colors.color(ColorRole::OnSurface));
        let focus_ring = color(theme.colors.color(ColorRole::Secondary));

        let state_for_step = self.state.clone();
        let on_step_cb = self.on_step.map(|cb| {
            ThemeScope::bind_arg(move |action, window, cx| cb(action, window, cx), window, cx)
        });
        let on_change_cb = self.on_change.map(|cb| {
            ThemeScope::bind_arg(move |value, window, cx| cb(value, window, cx), window, cx)
        });
        let perform_step: StepCallback = Rc::new(move |action, window, cx| {
            let changed = state_for_step.update(cx, |state, cx| {
                state.focus(window, cx);
                state.step_by(action, window, cx)
            });
            if changed {
                if let Some(cb) = on_step_cb.as_ref() {
                    cb(action, window, cx);
                }
                if let Some(cb) = on_change_cb.as_ref() {
                    let value = state_for_step.read(cx).value(cx);
                    cb(value, window, cx);
                }
            }
        });

        let build_step_button = |suffix: &'static str,
                                 label: SharedString,
                                 icon: IconName,
                                 enabled: bool,
                                 action: NumberStepAction,
                                 perform: StepCallback,
                                 window: &mut Window,
                                 cx: &mut App| {
            let tint = if enabled { icon_enabled } else { icon_disabled };
            let btn_id = ElementId::from((self.id.clone(), suffix));
            let feedback = ripple_state(&btn_id, enabled, window, cx);
            let mut interaction = feedback
                .borrow()
                .interaction(enabled, &editor_focus, window);
            interaction.focus_visible = false;
            let button = BaseButton::new(btn_id)
                .focusable(false)
                .disabled(!enabled)
                .accessibility_label(label)
                .relative()
                .overflow_hidden()
                .w(button_side)
                .h(button_side)
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(tint)
                .child(
                    feedback_overlay(
                        feedback.clone(),
                        CornerRole::Full.shape(),
                        direction,
                        interaction,
                        state_ink,
                        focus_ring,
                    )
                    .focus_ring_placement(FocusRingPlacement::Inset),
                )
                .child(Icon::new(icon).size(px(18.)).inherit_color());

            if enabled {
                let click_feedback = feedback.clone();
                feedback_target(
                    button
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_click(move |event: &ClickEvent, window, cx| {
                            if click_feedback.borrow().blocks_activation(event) {
                                return;
                            }
                            activate_feedback(event, &click_feedback, window, cx);
                            cx.stop_propagation();
                            perform(action, window, cx);
                        }),
                    feedback,
                    true,
                    None,
                )
            } else {
                button
            }
        };

        let mut field = TextField::new((self.id.clone(), "field"), self.label.clone(), &editor)
            .variant(self.variant)
            .disabled(disabled)
            .invalid(self.invalid)
            .required(self.required)
            .show_label(self.show_label)
            .colors(self.colors);

        if let Some(placeholder) = self.placeholder {
            field = field.placeholder_content(placeholder.clone(), Text::new(placeholder));
        }
        if let Some(prefix) = self.prefix {
            field = field.prefix(prefix);
        }
        if let Some(suffix) = self.suffix {
            field = field.suffix(suffix);
        }
        if let Some(error) = self.error {
            field = field.error(error);
        } else if let Some(supporting) = self.supporting {
            field = field.supporting_text(supporting);
        }

        let strings = current_material_strings(window, cx);
        let decrement_label = self
            .decrement_label
            .unwrap_or_else(|| SharedString::from(strings.decrease.clone()));
        let increment_label = self
            .increment_label
            .unwrap_or_else(|| SharedString::from(strings.increase.clone()));
        drop(strings);

        match self.stepper {
            NumberInputStepper::Split => {
                let dec = build_step_button(
                    "decrement",
                    decrement_label,
                    IconName::Remove,
                    can_dec,
                    NumberStepAction::Decrement,
                    perform_step.clone(),
                    window,
                    cx,
                );
                let inc = build_step_button(
                    "increment",
                    increment_label,
                    IconName::Add,
                    can_inc,
                    NumberStepAction::Increment,
                    perform_step.clone(),
                    window,
                    cx,
                );
                field = field.leading(dec).trailing(inc);
            }
            NumberInputStepper::Trailing => {
                let dec = build_step_button(
                    "decrement",
                    decrement_label,
                    IconName::Remove,
                    can_dec,
                    NumberStepAction::Decrement,
                    perform_step.clone(),
                    window,
                    cx,
                );
                let inc = build_step_button(
                    "increment",
                    increment_label,
                    IconName::Add,
                    can_inc,
                    NumberStepAction::Increment,
                    perform_step.clone(),
                    window,
                    cx,
                );
                let group = div()
                    .flex()
                    .items_center()
                    .gap_0p5()
                    .when(rtl, Styled::flex_row_reverse)
                    .child(dec)
                    .child(inc);
                field = field.trailing(group);
            }
            NumberInputStepper::None => {}
        }

        let base_step = perform_step.clone();
        div().id(self.id).test_support().w_full().min_w_0().child(
            BaseNumberInput::new(&editor)
                .w_full()
                .min_w_0()
                .stepper(false)
                .disabled(disabled)
                .accessibility_label(self.label)
                .on_step(move |action, window, cx| {
                    base_step(action.into(), window, cx);
                })
                .input(field),
        )
    }
}
