use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Focusable, InteractiveElement, IntoElement, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, accesskit, div,
    prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_material_components::Text;
use gpui_material_foundation::{ThemeScope, color, current_material_theme_rc};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY,
    DISABLED_FILLED_CONTAINER_OPACITY, Density, Direction, TypeRole,
};

use super::{OtpCallback, OtpInput, OtpInputVariant};

impl RenderOnce for OtpInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let rtl = theme.layout.direction == Direction::Rtl;
        let reduce_motion = cx.reduce_motion();
        let disabled = self.disabled;
        let required = self.required;
        let error_active = self.invalid && !disabled;
        let alphanumeric = self
            .alphanumeric_override
            .unwrap_or_else(|| self.state.read(cx).is_alphanumeric());

        let (slot_w, slot_h) = self.slot_size.unwrap_or(match theme.layout.density {
            Density::Compact => (px(44.), px(48.)),
            Density::Standard => (px(48.), px(56.)),
            Density::Comfortable => (px(52.), px(60.)),
        });
        let radius = px(CornerRole::Medium.shape().radii(
            f32::from(slot_w),
            f32::from(slot_h),
            Direction::Ltr,
        )[0]);

        let base_entity = self.state.read(cx).base.clone();
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let focused = !disabled && focus_handle.is_focused(window);
        let length = self.state.read(cx).length();
        let value = self.state.read(cx).value(cx);
        let chars: Vec<char> = value.chars().collect();
        let active_slot = self.state.read(cx).active_slot().min(length - 1);
        let masked = self
            .masked_override
            .unwrap_or_else(|| self.state.read(cx).is_masked(cx));
        let cursor_visible = focused && (reduce_motion || base_entity.read(cx).cursor_visible(cx));

        let surface_highest = color(theme.colors.color(ColorRole::SurfaceContainerHighest));
        let surface_container = color(theme.colors.color(ColorRole::SurfaceContainerLow));
        let outline = color(theme.colors.color(ColorRole::Outline));
        let primary = color(theme.colors.color(ColorRole::Primary));
        let error_color = color(theme.colors.color(ColorRole::Error));
        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));

        let resting_bg = self.colors.container.unwrap_or(match self.variant {
            OtpInputVariant::Outlined => gpui::transparent_black(),
            OtpInputVariant::Filled => surface_highest,
        });
        let filled_bg = self.colors.filled_container.unwrap_or(match self.variant {
            OtpInputVariant::Outlined => surface_container,
            OtpInputVariant::Filled => surface_highest,
        });
        let resting_border = self.colors.border.unwrap_or(outline);
        let active_border = self.colors.active_border.unwrap_or(primary);
        let err_border = self.colors.error_border.unwrap_or(error_color);
        let digit_color = self.colors.text.unwrap_or(on_surface);
        let caret_color = self.colors.caret.unwrap_or(primary);
        let disabled_bg = self
            .colors
            .disabled_container
            .unwrap_or(on_surface.opacity(DISABLED_FILLED_CONTAINER_OPACITY));
        let disabled_border = self
            .colors
            .disabled_border
            .unwrap_or(on_surface.opacity(DISABLED_CONTAINER_OPACITY));
        let disabled_text = self
            .colors
            .disabled_text
            .unwrap_or(on_surface.opacity(DISABLED_CONTENT_OPACITY));

        let on_change_cb: Option<OtpCallback> = self.on_change.map(|cb| {
            let bound =
                ThemeScope::bind_arg(move |value, window, cx| cb(value, window, cx), window, cx);
            Rc::new(bound) as OtpCallback
        });
        let on_complete_cb: Option<OtpCallback> = self.on_complete.map(|cb| {
            let bound =
                ThemeScope::bind_arg(move |value, window, cx| cb(value, window, cx), window, cx);
            Rc::new(bound) as OtpCallback
        });
        let state_for_key = self.state.clone();
        let state_for_a11y = self.state.clone();
        let on_change_a11y = on_change_cb.clone();
        let on_complete_a11y = on_complete_cb.clone();

        let mut slot_elements =
            Vec::with_capacity(length + usize::from(self.separator_after.is_some()));
        for index in 0..length {
            if self.separator_after == Some(index) && index < length {
                slot_elements.push(
                    div()
                        .w(px(12.))
                        .h(px(2.))
                        .rounded_full()
                        .bg(if disabled {
                            disabled_border
                        } else {
                            on_surface_variant
                        })
                        .into_any_element(),
                );
            }

            let digit = chars.get(index).copied();
            let is_active = focused && index == active_slot;
            let bg = if disabled {
                disabled_bg
            } else if digit.is_some() {
                filled_bg
            } else {
                resting_bg
            };
            let border = if disabled {
                disabled_border
            } else if error_active {
                err_border
            } else if is_active {
                active_border
            } else {
                resting_border
            };
            let border_width = if is_active || error_active {
                px(2.)
            } else {
                px(1.)
            };
            let show_caret = is_active && digit.is_none() && cursor_visible;
            let slot_state = self.state.clone();

            let slot = div()
                .id((self.id.clone(), format!("slot-{index}")))
                .test_support()
                .w(slot_w)
                .h(slot_h)
                .rounded(radius)
                .bg(bg)
                .border(border_width)
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .when(!disabled, |this| {
                    this.cursor_text()
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            slot_state.update(cx, |state, cx| {
                                state.set_active_slot(index, cx);
                                state.focus(window, cx);
                            });
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                })
                .when_some(digit, |this, ch| {
                    let display = if masked {
                        SharedString::new_static("•")
                    } else {
                        ch.to_string().into()
                    };
                    this.child(
                        Text::new(display)
                            .role(TypeRole::HeadlineSmall)
                            .color_override(if disabled { disabled_text } else { digit_color }),
                    )
                })
                .when(show_caret, |this| {
                    this.child(div().w(px(2.)).h(px(22.)).rounded_full().bg(caret_color))
                });

            slot_elements.push(slot.into_any_element());
        }

        let display_value: SharedString = if masked {
            "•".repeat(chars.len()).into()
        } else {
            value
        };

        let caption = if error_active {
            self.error.or(self.supporting)
        } else {
            self.supporting
        };

        let input_row = div()
            .id((self.id.clone(), "input"))
            .test_support()
            .role(if masked {
                Role::PasswordInput
            } else {
                Role::TextInput
            })
            .aria_label(self.label.clone())
            .aria_value(display_value)
            .when_some(caption.clone(), |el, desc| el.aria_description(desc))
            .a11y_synthetic_children(move |tree| {
                let node = tree.parent_node();
                if disabled {
                    node.set_disabled();
                }
                if error_active {
                    node.set_invalid(accesskit::Invalid::True);
                }
                if required {
                    node.set_required();
                }
            })
            .when(!disabled, |this| {
                this.track_focus(&focus_handle)
                    .tab_stop(true)
                    .on_key_down(move |event, window, cx| {
                        let handled = state_for_key.update(cx, |state, cx| {
                            state.handle_key_down(event, alphanumeric, window, cx)
                        });
                        if let Some((next_value, complete)) = handled {
                            if let Some(cb) = on_change_cb.as_ref() {
                                cb(next_value.clone(), window, cx);
                            }
                            if complete && let Some(cb) = on_complete_cb.as_ref() {
                                cb(next_value, window, cx);
                            }
                        }
                    })
                    .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                        if let Some(accesskit::ActionData::Value(value)) = data {
                            let handled = state_for_a11y.update(cx, |state, cx| {
                                state.apply_a11y_set_value(value.as_ref(), alphanumeric, window, cx)
                            });
                            if let Some((next_value, complete)) = handled {
                                if let Some(cb) = on_change_a11y.as_ref() {
                                    cb(next_value.clone(), window, cx);
                                }
                                if complete && let Some(cb) = on_complete_a11y.as_ref() {
                                    cb(next_value, window, cx);
                                }
                            }
                        }
                    })
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(self.gap)
            .children(slot_elements);

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .gap_1p5()
            .when(rtl, Styled::items_end)
            .when(self.show_label, |this| {
                this.child(
                    Text::new(self.label.clone())
                        .role(TypeRole::LabelLarge)
                        .color_override(if disabled {
                            disabled_text
                        } else if error_active {
                            err_border
                        } else {
                            on_surface_variant
                        }),
                )
            })
            .child(input_row)
            .when_some(caption, |this, text| {
                this.child(
                    div()
                        .id((self.id.clone(), "supporting"))
                        .test_support()
                        .role(if error_active {
                            Role::Alert
                        } else {
                            Role::Status
                        })
                        .aria_label(text.clone())
                        .child(Text::new(text).role(TypeRole::BodySmall).color_override(
                            if disabled {
                                disabled_text
                            } else if error_active {
                                err_border
                            } else {
                                on_surface_variant
                            },
                        )),
                )
            })
    }
}
