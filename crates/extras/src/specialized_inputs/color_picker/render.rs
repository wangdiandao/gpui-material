use std::rc::Rc;

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Axis, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, accesskit::Toggled, div, prelude::FluentBuilder,
    px,
};
use gpui_base::{
    ColorPicker as BaseColorPicker, ColorPickerState as BaseColorPickerState, Popover,
    TestSupportExt,
};
use gpui_material_components::{Icon, IconButton, IconName, Slider, Text, TextField};
use gpui_material_foundation::{
    FocusRingPlacement, Surface, SurfaceBorder, ThemeScope, color,
    control_feedback::{focus_ring_overlay, keyed_focus},
    current_material_strings, current_material_theme_rc, is_activation_key, logical_anchor,
    move_roving_focus, suppress_ancestor_tooltips,
};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTENT_OPACITY, DISABLED_FILLED_CONTAINER_OPACITY, Density,
    Direction, Elevation, TypeRole,
};

use super::{
    palette::{ColorAreaConfig, ColorPickerPreset, contrasting_ink, render_color_area},
    state::{
        ArgbChangeCallback, ClearCallback, ColorChangeCallback, ColorPicker, ColorPickerColors,
        ColorPickerLabels, ColorPickerState, argb_to_hsla, format_hex_argb, hsla_to_argb,
    },
};

#[derive(Clone)]
struct PanelConfig {
    id: ElementId,
    label: SharedString,
    state: Entity<ColorPickerState>,
    base: Entity<BaseColorPickerState>,
    presets: Vec<ColorPickerPreset>,
    show_presets: bool,
    show_color_area: bool,
    show_sliders: bool,
    show_alpha: bool,
    show_hex_input: bool,
    clearable: bool,
    disabled: bool,
    colors: ColorPickerColors,
    labels: ColorPickerLabels,
    inline: bool,
    on_change: Option<ColorChangeCallback>,
    on_argb_change: Option<ArgbChangeCallback>,
    on_clear: Option<ClearCallback>,
}

fn render_panel(config: &PanelConfig, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = current_material_theme_rc(window, cx);
    let direction = theme.layout.direction;
    let rtl = direction == Direction::Rtl;
    let swatch_side = match theme.layout.density {
        Density::Compact => px(26.),
        Density::Standard => px(30.),
        Density::Comfortable => px(34.),
    };
    let surface_role = if config.inline {
        ColorRole::SurfaceContainerLow
    } else {
        ColorRole::SurfaceContainerHigh
    };
    let outline_variant = config
        .colors
        .border
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OutlineVariant)));
    let selected_ring = config
        .colors
        .selected_ring
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::Primary)));
    let focus_ring_color = color(theme.colors.color(ColorRole::Secondary));
    let label_color = config
        .colors
        .label
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurface)));
    let muted_color = config
        .colors
        .supporting
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurfaceVariant)));
    let disabled_color =
        color(theme.colors.color(ColorRole::OnSurface)).opacity(DISABLED_CONTENT_OPACITY);

    let strings = current_material_strings(window, cx);
    let no_color_label = config
        .labels
        .no_color
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.no_color.clone()));
    let presets_label = config
        .labels
        .color_presets
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.color_presets.clone()));
    let hue_label = config
        .labels
        .hue
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.hue.clone()));
    let saturation_label = config
        .labels
        .saturation
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.saturation.clone()));
    let lightness_label = config
        .labels
        .lightness
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.lightness.clone()));
    let alpha_label = config
        .labels
        .alpha
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.alpha.clone()));
    let hex_field_label = config
        .labels
        .hex
        .clone()
        .unwrap_or_else(|| SharedString::from(strings.hex.clone()));

    let displayed = config.state.read(cx).displayed_color(cx);
    let displayed_argb = displayed.map(hsla_to_argb);
    let committed_argb = config.state.read(cx).argb(cx);
    let hex_label = displayed_argb
        .map(|argb| format_hex_argb(argb, config.show_alpha))
        .unwrap_or(no_color_label);
    let preview_swatch_color =
        displayed.unwrap_or_else(|| color(theme.colors.color(ColorRole::SurfaceContainerHighest)));

    let sliders = config.base.read(cx).sliders().clone();
    let hex_input = config.base.read(cx).hex_input().clone();

    let mut panel = Surface::new(surface_role)
        .shape(CornerRole::Large.shape())
        .border(SurfaceBorder {
            width: px(1.),
            color: outline_variant,
        })
        .when(!config.inline, |s| s.shadow_elevation(Elevation::Level3))
        .when_some(config.colors.container, |s, bg| s.container_color(bg))
        .w(px(304.))
        .max_w_full()
        .p_4()
        .flex()
        .flex_col()
        .gap_3();

    let clear_button = config.clearable.then(|| {
        let clear_base = config.base.clone();
        let on_clear = config.on_clear.clone();
        let on_change = config.on_change.clone();
        let on_argb_change = config.on_argb_change.clone();
        let can_clear = !config.disabled && committed_argb.is_some();
        IconButton::new(
            (config.id.clone(), "clear"),
            "Clear color",
            Icon::new(IconName::Close).size(px(18.)),
        )
        .disabled(!can_clear)
        .on_activate(move |window, cx| {
            clear_base.update(cx, |state, cx| state.clear_value(window, cx));
            if let Some(cb) = &on_clear {
                cb(window, cx);
            }
            if let Some(cb) = &on_change {
                cb(None, window, cx);
            }
            if let Some(cb) = &on_argb_change {
                cb(None, window, cx);
            }
        })
    });

    // Header row: live color preview chip + label + live hex readout + optional clear button
    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .when(rtl, Styled::flex_row_reverse)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2p5()
                .min_w_0()
                .when(rtl, Styled::flex_row_reverse)
                .child(
                    div()
                        .id((config.id.clone(), "preview"))
                        .test_support()
                        .w(px(36.))
                        .h(px(36.))
                        .flex_none()
                        .rounded_full()
                        .bg(preview_swatch_color)
                        .border_1()
                        .border_color(outline_variant),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .when(rtl, Styled::items_end)
                        .child(
                            Text::new(config.label.clone())
                                .role(TypeRole::TitleSmall)
                                .color_override(if config.disabled {
                                    disabled_color
                                } else {
                                    label_color
                                }),
                        )
                        .child(
                            Text::new(hex_label)
                                .id((config.id.clone(), "hex-preview"))
                                .role(TypeRole::BodySmall)
                                .color_override(if config.disabled {
                                    disabled_color
                                } else {
                                    muted_color
                                }),
                        ),
                ),
        )
        .children(clear_button);
    panel = panel.child(header);

    // Swatch presets grid
    if config.show_presets && !config.presets.is_empty() {
        let swatch_focuses: Vec<FocusHandle> = (0..config.presets.len())
            .map(|index| {
                keyed_focus(
                    (config.id.clone(), format!("swatch-focus-{index}")),
                    None,
                    window,
                    cx,
                )
            })
            .collect();
        let active_tab_stop = if config.disabled {
            None
        } else {
            swatch_focuses
                .iter()
                .position(|handle| handle.is_focused(window))
                .or_else(|| {
                    config
                        .presets
                        .iter()
                        .position(|preset| committed_argb == Some(preset.color))
                })
                .or(Some(0))
        };
        let grid_cols = ((272.0 + 8.0) / (f32::from(swatch_side) + 8.0))
            .floor()
            .max(1.0) as usize;
        let nav_focuses = swatch_focuses.clone();
        let grid_disabled = config.disabled;

        let mut grid = div()
            .id((config.id.clone(), "presets"))
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(presets_label)
            .flex()
            .flex_wrap()
            .when(rtl, Styled::flex_row_reverse)
            .gap_2()
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if grid_disabled || event.keystroke.modifiers.modified() {
                    return;
                }
                let Some(current) = nav_focuses.iter().position(|h| h.is_focused(window)) else {
                    return;
                };
                let len = nav_focuses.len();
                let key = event.keystroke.key.as_str();
                match key {
                    "left" | "right" | "home" | "end" => {
                        let items: Vec<_> = nav_focuses.iter().map(|h| (h, true)).collect();
                        if move_roving_focus(&items, key, Axis::Horizontal, direction, window, cx)
                            .is_some()
                        {
                            cx.stop_propagation();
                            window.prevent_default();
                            window.refresh();
                        }
                    }
                    "up" => {
                        let target = if current >= grid_cols {
                            current - grid_cols
                        } else {
                            let mut t = current;
                            while t + grid_cols < len {
                                t += grid_cols;
                            }
                            t
                        };
                        nav_focuses[target].focus(window, cx);
                        cx.stop_propagation();
                        window.prevent_default();
                        window.refresh();
                    }
                    "down" => {
                        let target = if current + grid_cols < len {
                            current + grid_cols
                        } else {
                            current % grid_cols
                        };
                        nav_focuses[target].focus(window, cx);
                        cx.stop_propagation();
                        window.prevent_default();
                        window.refresh();
                    }
                    _ => {}
                }
            });

        for (index, preset) in config.presets.iter().enumerate() {
            let swatch_hsla = argb_to_hsla(preset.color);
            let is_selected = committed_argb == Some(preset.color);
            let check_tint = contrasting_ink(preset.color);
            let focus = swatch_focuses[index].clone();
            let is_tab_stop = active_tab_stop == Some(index);
            let focus_visible =
                !config.disabled && focus.is_focused(window) && window.last_input_was_keyboard();
            let base_hover = config.base.clone();
            let base_select = config.base.clone();
            let on_change = config.on_change.clone();
            let on_argb_change = config.on_argb_change.clone();
            let inline = config.inline;

            type SwatchCommitCallback = Rc<dyn Fn(&mut Window, &mut App)>;
            let commit_swatch: SwatchCommitCallback = Rc::new(move |window, cx| {
                base_select.update(cx, |state, cx| {
                    if inline {
                        state.update_color(swatch_hsla, window, cx);
                    } else {
                        state.select_color(swatch_hsla, window, cx);
                    }
                });
                if let Some(cb) = on_change.as_ref() {
                    cb(Some(swatch_hsla), window, cx);
                }
                if let Some(cb) = on_argb_change.as_ref() {
                    cb(Some(hsla_to_argb(swatch_hsla)), window, cx);
                }
            });
            let click_commit = commit_swatch.clone();
            let key_commit = commit_swatch.clone();
            let a11y_commit = commit_swatch;
            let click_focus = focus.clone();

            let swatch = div()
                .id((config.id.clone(), format!("swatch-{index}")))
                .test_support()
                .role(Role::RadioButton)
                .aria_label(preset.label.clone())
                .aria_toggled(if is_selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .aria_selected(is_selected)
                .when(config.disabled, |el| {
                    el.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                })
                .relative()
                .w(swatch_side)
                .h(swatch_side)
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(swatch_hsla)
                .border(if is_selected { px(2.) } else { px(1.) })
                .border_color(if is_selected {
                    selected_ring
                } else {
                    outline_variant
                })
                .when(!config.disabled, |this| {
                    this.cursor_pointer()
                        .track_focus(&focus)
                        .tab_stop(is_tab_stop)
                        .on_hover(move |entered, window, cx| {
                            base_hover.update(cx, |state, cx| {
                                if *entered {
                                    state.preview_color(swatch_hsla, window, cx);
                                } else {
                                    state.clear_preview(window, cx);
                                }
                            });
                        })
                        .on_click(move |event, window, cx| {
                            if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                return;
                            }
                            click_focus.focus(window, cx);
                            click_commit(window, cx);
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if is_activation_key(event) {
                                cx.stop_propagation();
                                window.prevent_default();
                                key_commit(window, cx);
                            }
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            a11y_commit(window, cx);
                        })
                })
                .child(focus_ring_overlay(
                    focus_visible,
                    CornerRole::Full.shape(),
                    direction,
                    focus_ring_color,
                    FocusRingPlacement::Outer,
                ))
                .when(is_selected, |this| {
                    this.child(
                        Icon::new(IconName::Check)
                            .size(px(16.))
                            .color_override(check_tint),
                    )
                });
            grid = grid.child(swatch);
        }
        panel = panel.child(grid);
    }

    // Interactive 2D Saturation × Brightness (HSV) color area canvas above the channel sliders
    if config.show_color_area {
        let slider_hue = sliders.hue().read(cx).value().start().clamp(0.0, 1.0);
        let slider_alpha = sliders.alpha().read(cx).value().start().clamp(0.0, 1.0);
        panel = panel.child(render_color_area(
            ColorAreaConfig {
                id: &config.id,
                label: &config.label,
                base: &config.base,
                displayed,
                slider_hue,
                slider_alpha,
                direction,
                outline_variant,
                focus_ring_color,
                disabled: config.disabled,
                on_change: config.on_change.clone(),
                on_argb_change: config.on_argb_change.clone(),
            },
            window,
            cx,
        ));
    }

    // HSLA Sliders
    if config.show_sliders {
        let mut slider_rows = div().w_full().flex().flex_col().gap_2();
        let channels: [(
            &'static str,
            SharedString,
            &Entity<gpui_material_components::SliderState>,
            bool,
        ); 4] = [
            ("hue", hue_label, sliders.hue(), true),
            ("saturation", saturation_label, sliders.saturation(), true),
            ("lightness", lightness_label, sliders.lightness(), true),
            ("alpha", alpha_label, sliders.alpha(), config.show_alpha),
        ];

        for (key, name, slider_state, visible) in channels {
            if !visible {
                continue;
            }
            let pct =
                (slider_state.read(cx).value().start().clamp(0.0, 1.0) * 100.0).round() as u32;
            let value_text: SharedString = if key == "hue" {
                let deg =
                    (slider_state.read(cx).value().start().clamp(0.0, 1.0) * 360.0).round() as u32;
                format!("{deg}°").into()
            } else {
                format!("{pct}%").into()
            };
            let row = div()
                .w_full()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .when(rtl, Styled::flex_row_reverse)
                        .child(
                            Text::new(name.clone())
                                .role(TypeRole::LabelMedium)
                                .color_override(if config.disabled {
                                    disabled_color
                                } else {
                                    muted_color
                                }),
                        )
                        .child(
                            Text::new(value_text)
                                .role(TypeRole::LabelSmall)
                                .color_override(if config.disabled {
                                    disabled_color
                                } else {
                                    muted_color
                                }),
                        ),
                )
                .child(
                    Slider::new((config.id.clone(), key), name, slider_state)
                        .disabled(config.disabled)
                        .value_indicator(false),
                );
            slider_rows = slider_rows.child(row);
        }
        panel = panel.child(slider_rows);
    }

    // Hex TextField
    if config.show_hex_input {
        panel = panel.child(
            TextField::outlined((config.id.clone(), "hex"), hex_field_label, &hex_input)
                .placeholder_content("#6750A4", Text::new("#6750A4"))
                .disabled(config.disabled),
        );
    }

    panel.into_any_element()
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let base = self.state.read(cx).base.clone();
        base.update(cx, |state, cx| state.sync_pending_value(window, cx));

        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let outline_variant = self
            .colors
            .border
            .unwrap_or_else(|| color(theme.colors.color(ColorRole::OutlineVariant)));
        let label_color = self
            .colors
            .label
            .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurface)));
        let muted_color = self
            .colors
            .supporting
            .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurfaceVariant)));
        let disabled_color =
            color(theme.colors.color(ColorRole::OnSurface)).opacity(DISABLED_CONTENT_OPACITY);

        let select_color_label = self.labels.select_color.clone().unwrap_or_else(|| {
            SharedString::from(current_material_strings(window, cx).select_color.clone())
        });

        let on_change: Option<ColorChangeCallback> = self.on_change.map(|cb| {
            let bound =
                ThemeScope::bind_arg(move |color, window, cx| cb(color, window, cx), window, cx);
            Rc::new(bound) as ColorChangeCallback
        });
        let on_argb_change: Option<ArgbChangeCallback> = self.on_argb_change.map(|cb| {
            let bound =
                ThemeScope::bind_arg(move |argb, window, cx| cb(argb, window, cx), window, cx);
            Rc::new(bound) as ArgbChangeCallback
        });
        let on_clear: Option<ClearCallback> = self.on_clear.map(|cb| {
            let bound = ThemeScope::bind_action(move |window, cx| cb(window, cx), window, cx);
            Rc::new(bound) as ClearCallback
        });

        let panel_config = PanelConfig {
            id: self.id.clone(),
            label: self.label.clone(),
            state: self.state.clone(),
            base: base.clone(),
            presets: self.presets,
            show_presets: self.show_presets,
            show_color_area: self.show_color_area,
            show_sliders: self.show_sliders,
            show_alpha: self.show_alpha,
            show_hex_input: self.show_hex_input,
            clearable: self.clearable,
            disabled: self.disabled,
            colors: self.colors,
            labels: self.labels,
            inline: self.inline,
            on_change,
            on_argb_change,
            on_clear,
        };

        let content = if self.inline {
            div()
                .id(self.id.clone())
                .test_support()
                .role(Role::Group)
                .accessibility_id(self.id.to_string())
                .when(!self.label.trim().is_empty(), |el| {
                    el.aria_label(self.label.clone())
                })
                .child(render_panel(&panel_config, window, cx))
                .into_any_element()
        } else {
            let open = self.state.read(cx).is_open(cx);
            if open && !self.disabled {
                suppress_ancestor_tooltips(window, cx);
            }
            let focus_handle = self.state.read(cx).focus_handle(cx);
            let displayed = self.state.read(cx).displayed_color(cx);
            let hex_text = displayed
                .map(|c| format_hex_argb(hsla_to_argb(c), self.show_alpha))
                .unwrap_or(select_color_label);
            let swatch_fill = displayed
                .unwrap_or_else(|| color(theme.colors.color(ColorRole::SurfaceContainerHighest)));
            let trigger_bg = self.colors.container.unwrap_or_else(|| {
                if self.disabled {
                    color(theme.colors.color(ColorRole::OnSurface))
                        .opacity(DISABLED_FILLED_CONTAINER_OPACITY)
                } else {
                    color(theme.colors.color(ColorRole::SurfaceContainerLow))
                }
            });
            let trigger_h = match theme.layout.density {
                Density::Compact => px(40.),
                Density::Standard => px(48.),
                Density::Comfortable => px(52.),
            };
            let trigger_radius =
                px(CornerRole::Medium
                    .shape()
                    .radii(200., f32::from(trigger_h), direction)[0]);

            let state_popover = self.state.clone();
            let state_root = self.state.clone();
            let state_click = self.state.clone();
            let state_expand = self.state.clone();
            let click_focus = focus_handle.clone();
            let expand_focus = focus_handle.clone();
            let trigger_id = (self.id.clone(), "trigger");
            let label_for_trigger = self.label.clone();
            let disabled = self.disabled;

            let trigger = div()
                .id(trigger_id)
                .test_support()
                .min_h(trigger_h)
                .px_3()
                .py_1p5()
                .rounded(trigger_radius)
                .bg(trigger_bg)
                .border_1()
                .border_color(if open && !disabled {
                    color(theme.colors.color(ColorRole::Primary))
                } else {
                    outline_variant
                })
                .flex()
                .items_center()
                .gap_2p5()
                .when(rtl, Styled::flex_row_reverse)
                .when(!disabled, Styled::cursor_pointer)
                .child(
                    div()
                        .w(px(24.))
                        .h(px(24.))
                        .flex_none()
                        .rounded_full()
                        .bg(swatch_fill)
                        .border_1()
                        .border_color(outline_variant),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .when(rtl, Styled::items_end)
                        .child(
                            Text::new(label_for_trigger)
                                .role(TypeRole::LabelMedium)
                                .color_override(if disabled {
                                    disabled_color
                                } else {
                                    label_color
                                }),
                        )
                        .child(
                            Text::new(hex_text)
                                .id((self.id.clone(), "trigger-value"))
                                .role(TypeRole::BodySmall)
                                .color_override(if disabled {
                                    disabled_color
                                } else {
                                    muted_color
                                }),
                        ),
                )
                .child(
                    Icon::new(IconName::ArrowDropDown)
                        .size(px(20.))
                        .color_override(if disabled {
                            disabled_color
                        } else {
                            muted_color
                        }),
                );

            let build_panel = ThemeScope::bind_cb(
                move |window, cx| {
                    ThemeScope::inherit(render_panel(&panel_config, window, cx), window, cx)
                },
                window,
                cx,
            );
            let popover = Popover::new((self.id.clone(), "popover"))
                .anchor(logical_anchor(Anchor::BottomLeft, direction))
                .offset(px(6.))
                .open(open && !disabled)
                .on_open_change(move |next_open, _, cx| {
                    if !disabled {
                        state_popover.update(cx, |state, cx| state.set_open(*next_open, cx));
                    }
                })
                .trigger_with(move |_, _, _| trigger.into_any_element())
                .content(move |_, window, cx| build_panel(window, cx));

            let effective_open = open && !disabled;
            let expand_action = if effective_open {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            };
            let base_id = ElementId::from((self.id.clone(), "base"));
            let trigger_a11y_id = format!("{}-trigger", self.id);
            div()
                .id(self.id.clone())
                .test_support()
                .child(
                    BaseColorPicker::new(base_id)
                        .open(effective_open)
                        .disabled(disabled)
                        .track_focus(&focus_handle)
                        .accessibility_id(trigger_a11y_id)
                        .when(!self.label.trim().is_empty(), |picker| {
                            picker.accessibility_label(self.label.clone())
                        })
                        .when(disabled, |picker| {
                            picker.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                        })
                        .when(!disabled, |picker| {
                            picker
                                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                    if !effective_open {
                                        click_focus.focus(window, cx);
                                    }
                                    state_click.update(cx, |state, cx| {
                                        state.set_open(!effective_open, cx)
                                    });
                                })
                                .on_a11y_action(expand_action, move |_, window, cx| {
                                    if !effective_open {
                                        expand_focus.focus(window, cx);
                                    }
                                    state_expand.update(cx, |state, cx| {
                                        state.set_open(!effective_open, cx)
                                    });
                                })
                        })
                        .on_open_change(move |next_open, _, cx| {
                            state_root.update(cx, |state, cx| state.set_open(next_open, cx));
                        })
                        .child(popover),
                )
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap_1()
            .when(rtl, Styled::items_end)
            .child(content)
            .when_some(self.supporting, |this, text| {
                this.child(Text::new(text).role(TypeRole::BodySmall).color_override(
                    if self.disabled {
                        disabled_color
                    } else {
                        muted_color
                    },
                ))
            })
    }
}
