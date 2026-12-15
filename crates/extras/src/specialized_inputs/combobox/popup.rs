use std::{cell::Cell, rc::Rc};

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, Bounds, Div, ElementId, Entity, Hsla,
    InteractiveElement, IntoElement, ListSizingBehavior, ListState, ParentElement, Pixels, Point,
    Role, SharedString, StatefulInteractiveElement, Styled, Window, div, list, point,
    prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_material_components::{Icon, IconName, MenuSurfaceStyle, Scrollbar};
use gpui_material_foundation::{
    OverlayMotion, ScaledOverlay, ThemeScope, apply_scaled_corner_shape, color,
    current_material_strings, elevation_shadows, logical_anchor, resolve_edges, text_style,
};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTENT_OPACITY, Direction, Elevation, LogicalEdges,
    MaterialTheme, StateLayer, TypeRole, TypographyEmphasis,
};

use super::{ActionCallback, ComboboxOption, OnChange, state::ComboboxState};

pub(super) struct PopupGeometry {
    pub(super) anchor: Anchor,
    pub(super) height: Pixels,
    pub(super) width: Pixels,
    pub(super) gap: Pixels,
}

pub(super) fn resolve_popup_geometry(
    measured: Bounds<Pixels>,
    viewport: gpui::Size<Pixels>,
    direction: Direction,
    match_anchor_width: bool,
    popup_width: Pixels,
) -> PopupGeometry {
    let default_height = (viewport.height * 0.55).min(px(280.));
    let gap = px(4.);
    let margin = px(8.);
    let (anchor, height) = if measured.size.height > px(0.) {
        let below = (viewport.height - measured.bottom() - gap - margin).max(px(0.));
        let above = (measured.top() - gap - margin).max(px(0.));
        if below < default_height && above > below {
            (Anchor::BottomLeft, default_height.min(above))
        } else {
            (Anchor::TopLeft, default_height.min(below))
        }
    } else {
        (Anchor::TopLeft, default_height)
    };
    let anchor = logical_anchor(anchor, direction);
    let width = if match_anchor_width {
        if measured.size.width > px(0.) {
            measured.size.width
        } else {
            px(240.)
        }
    } else {
        popup_width
    };
    let width = width.min((viewport.width - margin * 2.).max(px(0.)));
    PopupGeometry {
        anchor,
        height,
        width,
        gap,
    }
}

fn menu_pivot(menu: Bounds<Pixels>, anchor: Bounds<Pixels>) -> Point<f32> {
    fn axis(start: Pixels, end: Pixels, anchor_start: Pixels, anchor_end: Pixels) -> f32 {
        if start >= anchor_end || start == end {
            0.
        } else if end <= anchor_start {
            1.
        } else {
            ((start.max(anchor_start) + end.min(anchor_end)) / 2. - start) / (end - start)
        }
    }
    point(
        axis(menu.left(), menu.right(), anchor.left(), anchor.right()),
        axis(menu.top(), menu.bottom(), anchor.top(), anchor.bottom()),
    )
}

fn popup_vertical_insets(style: MenuSurfaceStyle) -> Pixels {
    let padding = style
        .padding
        .unwrap_or(LogicalEdges::symmetric(0., 8.))
        .sanitize();
    let length = |value: Pixels| {
        if f32::from(value).is_finite() {
            value.max(px(0.))
        } else {
            px(0.)
        }
    };
    px(padding.top + padding.bottom) + style.border.map_or(px(0.), |(width, _)| length(width) * 2.)
}

fn menu_surface(style: MenuSurfaceStyle, theme: &MaterialTheme, motion: OverlayMotion) -> Div {
    let direction = theme.layout.direction;
    let container_role = style.container.unwrap_or(ColorRole::SurfaceContainer);
    let background = if container_role == ColorRole::Surface {
        color(theme.colors.surface_at_elevation(style.tonal_elevation))
    } else {
        color(theme.colors.color(container_role))
    };
    let shadow = style.shadow_elevation.unwrap_or(Elevation::Level2);
    let mut surface = div()
        .flex()
        .flex_col()
        .bg(background)
        .text_color(color(theme.colors.color(ColorRole::OnSurface)));
    if should_paint_menu_shadow(background) {
        surface = surface.shadow(elevation_shadows(
            shadow.dp(),
            motion.scale,
            color(theme.colors.color(ColorRole::Shadow)),
        ));
    }
    if let Some((width, role)) = style.border {
        let width_px = motion.px(if f32::from(width).is_finite() {
            f32::from(width).max(0.)
        } else {
            0.
        });
        surface = surface.border_color(color(theme.colors.color(role)));
        let borders = &mut surface.style().border_widths;
        let w = Some(width_px.into());
        borders.top = w;
        borders.right = w;
        borders.bottom = w;
        borders.left = w;
    }
    let shape = style
        .shape
        .unwrap_or_else(|| CornerRole::ExtraSmall.shape());
    let surface = apply_scaled_corner_shape(surface, shape, motion.safe_scale(), direction);
    let edges = resolve_edges(
        style
            .padding
            .unwrap_or_else(|| LogicalEdges::symmetric(0., 8.)),
        direction,
    );
    surface
        .pt(motion.px(f32::from(edges.top).max(0.)))
        .pr(motion.px(f32::from(edges.right).max(0.)))
        .pb(motion.px(f32::from(edges.bottom).max(0.)))
        .pl(motion.px(f32::from(edges.left).max(0.)))
}

pub(super) struct PopupContentConfig {
    pub(super) id: ElementId,
    pub(super) state: Entity<ComboboxState>,
    pub(super) scroll: ListState,
    pub(super) open: bool,
    pub(super) options: Rc<[ComboboxOption]>,
    pub(super) selected: Rc<[SharedString]>,
    pub(super) active: Option<SharedString>,
    pub(super) custom_tag_candidate: Option<SharedString>,
    pub(super) max_selected: Option<usize>,
    pub(super) options_label: String,
    pub(super) empty_label: Option<SharedString>,
    pub(super) bounds: Rc<Cell<Bounds<Pixels>>>,
    pub(super) placement: Rc<Cell<(Bounds<Pixels>, Bounds<Pixels>)>>,
    pub(super) last_trigger: Bounds<Pixels>,
    pub(super) width: Pixels,
    pub(super) height: Pixels,
    pub(super) appearance: MenuSurfaceStyle,
    pub(super) on_change: Option<OnChange>,
    pub(super) on_dismiss_outside: ActionCallback,
    pub(super) parent: gpui::EntityId,
    pub(super) theme: Rc<MaterialTheme>,
    pub(super) ink: Hsla,
    pub(super) muted_ink: Hsla,
    pub(super) primary: Hsla,
    pub(super) on_primary: Hsla,
    pub(super) outline: Hsla,
    pub(super) selected_bg: Hsla,
    pub(super) selected_ink: Hsla,
}

pub(super) fn build_popup_content(
    config: PopupContentConfig,
    motion: OverlayMotion,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let dp = move |value| motion.px(value);
    let spacing = dp(16.);
    let scroll_height =
        (config.height - popup_vertical_insets(config.appearance)).max(px(0.)) * motion.scale;
    let font_revision = gpui_material_foundation::font_cache_revision(cx);
    let total_rows = config.options.len() + usize::from(config.custom_tag_candidate.is_some());
    config.state.update(cx, |state, _| {
        state.sync_presented_list(
            &config.options,
            total_rows,
            config.active.as_ref(),
            (
                config.width,
                window.rem_size(),
                config.theme.typography.clone(),
                font_revision,
            ),
        );
    });
    let scroll_region_id = (config.id.clone(), "combobox-options-scroll");
    let options = config.options;
    let selected = config.selected;
    let active = config.active;
    let custom_tag = config.custom_tag_candidate;
    let open = config.open;
    let rtl = config.theme.layout.direction == Direction::Rtl;
    let at_limit = config
        .max_selected
        .is_some_and(|limit| selected.len() >= limit);

    let list_body = if total_rows == 0 {
        let empty_text = config.empty_label.unwrap_or_else(|| {
            SharedString::from(
                current_material_strings(window, cx)
                    .no_matching_options
                    .clone(),
            )
        });
        let non_blank = !empty_text.trim().is_empty();
        div()
            .id(scroll_region_id)
            .test_support()
            .max_h(scroll_height)
            .overflow_hidden()
            .child(
                div()
                    .id((config.id.clone(), "empty-options"))
                    .test_support()
                    .when(open && non_blank, |el| {
                        el.role(Role::Label)
                            .aria_value(empty_text.clone())
                            .aria_label(empty_text.clone())
                    })
                    .px(spacing * 0.75)
                    .py(spacing * 0.5)
                    .text_color(config.muted_ink)
                    .child(empty_text),
            )
            .into_any_element()
    } else {
        let state = config.state;
        let on_change = config.on_change;
        let parent = config.parent;
        let max_selected = config.max_selected;
        let ink = config.ink;
        let muted_ink = config.muted_ink;
        let primary = config.primary;
        let on_primary = config.on_primary;
        let outline = config.outline;
        let selected_bg = config.selected_bg;
        let selected_ink = config.selected_ink;
        let base_id = config.id.clone();
        let scrollbar_handle = config.scroll.clone();
        let scrollbar_id = (config.id.clone(), "combobox-scrollbar");

        div()
            .id(scroll_region_id)
            .test_support()
            .relative()
            .max_h(scroll_height)
            .overflow_hidden()
            .child(
                list(config.scroll, move |index, window, cx| {
                    if index < options.len() {
                        let choice = options[index].clone();
                        let is_selected = selected.iter().any(|v| v == &choice.value);
                        let is_highlighted =
                            !choice.disabled && active.as_ref() == Some(&choice.value);
                        let is_disabled = choice.disabled || (at_limit && !is_selected);
                        render_option_row(
                            &base_id,
                            choice,
                            index,
                            total_rows,
                            is_selected,
                            is_highlighted,
                            is_disabled,
                            open,
                            rtl,
                            motion,
                            &state,
                            max_selected,
                            &on_change,
                            parent,
                            ink,
                            muted_ink,
                            primary,
                            on_primary,
                            outline,
                            selected_bg,
                            selected_ink,
                            window,
                            cx,
                        )
                    } else if let Some(tag_label) = &custom_tag {
                        render_create_tag_row(
                            &base_id,
                            tag_label.clone(),
                            index,
                            total_rows,
                            open,
                            rtl,
                            motion,
                            &state,
                            max_selected,
                            &on_change,
                            parent,
                            ink,
                            primary,
                            window,
                            cx,
                        )
                    } else {
                        div().into_any_element()
                    }
                })
                .with_sizing_behavior(ListSizingBehavior::Infer)
                .w_full()
                .max_h(scroll_height),
            )
            .when(open, |region| {
                region.child(Scrollbar::vertical(scrollbar_id, &scrollbar_handle))
            })
            .into_any_element()
    };

    let bounds = config.bounds;
    let on_dismiss_outside = config.on_dismiss_outside;
    let content = div()
        .id((
            config.id,
            if open {
                "combobox-options"
            } else {
                "combobox-options-exit"
            },
        ))
        .test_support()
        .opacity(motion.alpha)
        .w(config.width * motion.scale)
        .text_color(config.ink)
        .max_h(config.height * motion.scale)
        .when(open, |list| {
            list.role(Role::ListBox)
                .aria_label(config.options_label)
                .on_mouse_down_out(move |event, window, cx| {
                    if !bounds.get().contains(&event.position) {
                        on_dismiss_outside(window, cx);
                    }
                })
        })
        .child(
            menu_surface(config.appearance, &config.theme, motion)
                .w_full()
                .child(list_body),
        )
        .when(!open, |list| {
            list.child(div().absolute().inset_0().occlude())
        });

    let label_style = TypeRole::LabelLarge.style(TypographyEmphasis::Baseline);
    let content = text_style(content, label_style, motion.scale, window, cx);
    let placement = config.placement;
    let last_trigger = config.last_trigger;
    let scaled = ScaledOverlay::new(content, motion, move |menu| {
        menu_pivot(
            menu,
            if open {
                placement.get().1
            } else {
                last_trigger
            },
        )
    })
    .width(config.width);
    ThemeScope::inherit(scaled, window, cx)
}

#[allow(clippy::too_many_arguments)]
fn render_option_row(
    base_id: &ElementId,
    choice: ComboboxOption,
    index: usize,
    total: usize,
    is_selected: bool,
    is_highlighted: bool,
    is_disabled: bool,
    open: bool,
    rtl: bool,
    motion: OverlayMotion,
    state: &Entity<ComboboxState>,
    max_selected: Option<usize>,
    on_change: &Option<OnChange>,
    parent: gpui::EntityId,
    ink: Hsla,
    muted_ink: Hsla,
    primary: Hsla,
    on_primary: Hsla,
    outline: Hsla,
    selected_bg: Hsla,
    selected_ink: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let hover_opacity = StateLayer::Hover.opacity();
    let box_size = motion.px(18.);
    let icon_size = motion.px(20.);
    let row_gap = motion.px(12.);
    let check_bg = if is_selected {
        if is_disabled {
            ink.opacity(DISABLED_CONTENT_OPACITY)
        } else {
            primary
        }
    } else {
        gpui::transparent_black()
    };
    let check_border = if is_selected {
        check_bg
    } else if is_disabled {
        ink.opacity(DISABLED_CONTENT_OPACITY)
    } else {
        outline
    };
    let checkbox_indicator = div()
        .flex_none()
        .w(box_size)
        .h(box_size)
        .rounded(motion.px(2.))
        .border(motion.px(2.))
        .border_color(check_border)
        .bg(check_bg)
        .flex()
        .items_center()
        .justify_center()
        .when(is_selected, |el| {
            el.text_color(on_primary).child(
                Icon::new(IconName::Check)
                    .size(motion.px(14.))
                    .inherit_color(),
            )
        });

    let leading_icon = choice.take_icon().map(|icon| {
        div()
            .flex_none()
            .w(icon_size)
            .h(icon_size)
            .flex()
            .items_center()
            .justify_center()
            .text_color(if is_disabled {
                ink.opacity(DISABLED_CONTENT_OPACITY)
            } else if is_highlighted {
                selected_ink
            } else {
                muted_ink
            })
            .child(icon.size(icon_size).inherit_color())
    });

    let supporting_color = if is_disabled {
        ink.opacity(DISABLED_CONTENT_OPACITY)
    } else if is_highlighted {
        selected_ink
    } else {
        muted_ink
    };
    let text_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().truncate().child(choice.label.clone()))
        .children(choice.supporting.as_ref().map(|supporting| {
            text_style(
                div().truncate().text_color(supporting_color),
                TypeRole::BodySmall.style(TypographyEmphasis::Baseline),
                motion.safe_scale(),
                window,
                cx,
            )
            .child(supporting.clone())
        }));

    let row_id: ElementId = (base_id.clone(), format!("option-{}", choice.value)).into();
    let value_for_click = choice.value.clone();
    let mut row = div()
        .id(row_id)
        .test_support()
        .min_h(motion.px(44.))
        .w_full()
        .px(motion.px(12.))
        .py(motion.px(if choice.supporting.is_some() { 6. } else { 4. }))
        .flex()
        .items_center()
        .gap(row_gap)
        .when(rtl, Styled::flex_row_reverse)
        .when(open, |el| {
            el.role(Role::ListBoxOption)
                .aria_label(choice.label.clone())
                .aria_selected(is_selected)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(total)
                .when(is_disabled, |el| {
                    el.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                })
        })
        .when(is_disabled, |el| {
            el.text_color(ink.opacity(DISABLED_CONTENT_OPACITY))
        })
        .when(is_highlighted && !is_disabled, |el| {
            el.bg(selected_bg).text_color(selected_ink)
        })
        .when(open && is_highlighted && !is_disabled, |el| {
            el.aria_active_descendant()
        })
        .when(open && !is_disabled, |el| {
            el.cursor_pointer().hover(move |style| {
                style.bg(if is_highlighted {
                    selected_bg.blend(selected_ink.opacity(hover_opacity))
                } else {
                    ink.opacity(hover_opacity)
                })
            })
        })
        .child(checkbox_indicator)
        .children(leading_icon)
        .child(text_col);

    if open && !is_disabled {
        let state = state.clone();
        let on_change = on_change.clone();
        let toggle = Rc::new(ThemeScope::bind_action(
            move |window: &mut Window, cx: &mut App| {
                let changed = state.update(cx, |state, cx| {
                    let changed = state.toggle_value(value_for_click.clone(), max_selected, cx);
                    if changed {
                        state.set_query("", window, cx);
                    }
                    changed
                });
                if changed {
                    if let Some(callback) = &on_change {
                        let snapshot = state.read(cx).selected().to_vec();
                        callback(&snapshot, window, cx);
                    }
                    cx.notify(parent);
                }
            },
            window,
            cx,
        ));
        let a11y_toggle = toggle.clone();
        row = row
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                a11y_toggle(window, cx);
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                toggle(window, cx);
            });
    }
    row.into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_create_tag_row(
    base_id: &ElementId,
    tag_label: SharedString,
    index: usize,
    total: usize,
    open: bool,
    rtl: bool,
    motion: OverlayMotion,
    state: &Entity<ComboboxState>,
    max_selected: Option<usize>,
    on_change: &Option<OnChange>,
    parent: gpui::EntityId,
    ink: Hsla,
    primary: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let hover_opacity = StateLayer::Hover.opacity();
    let display = SharedString::from(format!("Add \"{tag_label}\""));
    let row_id: ElementId = (base_id.clone(), "create-tag").into();
    let mut row = div()
        .id(row_id)
        .test_support()
        .min_h(motion.px(44.))
        .w_full()
        .px(motion.px(12.))
        .py(motion.px(4.))
        .flex()
        .items_center()
        .gap(motion.px(10.))
        .when(rtl, Styled::flex_row_reverse)
        .when(open, |el| {
            el.role(Role::ListBoxOption)
                .aria_label(display.clone())
                .aria_selected(false)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(total)
                .cursor_pointer()
                .hover(move |style| style.bg(ink.opacity(hover_opacity)))
        })
        .child(
            div().flex_none().text_color(primary).child(
                Icon::new(IconName::Add)
                    .size(motion.px(18.))
                    .inherit_color(),
            ),
        )
        .child(div().truncate().text_color(primary).child(display));

    if open {
        let state = state.clone();
        let on_change = on_change.clone();
        let create = Rc::new(ThemeScope::bind_action(
            move |window: &mut Window, cx: &mut App| {
                let added = state.update(cx, |state, cx| {
                    let added = state.add_tag(tag_label.clone(), max_selected, cx);
                    if added {
                        state.set_query("", window, cx);
                    }
                    added
                });
                if added {
                    if let Some(callback) = &on_change {
                        let snapshot = state.read(cx).selected().to_vec();
                        callback(&snapshot, window, cx);
                    }
                    cx.notify(parent);
                }
            },
            window,
            cx,
        ));
        let a11y_create = create.clone();
        row = row
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                a11y_create(window, cx);
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                create(window, cx);
            });
    }
    row.into_any_element()
}

fn should_paint_menu_shadow(background: Hsla) -> bool {
    background.a.is_finite() && background.a > 0.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combobox_menu_surface_shadow_requires_visible_background() {
        assert!(should_paint_menu_shadow(gpui::hsla(0.1, 0.2, 0.9, 1.0)));
        assert!(!should_paint_menu_shadow(gpui::transparent_black()));
        assert!(!should_paint_menu_shadow(gpui::hsla(
            0.1,
            0.2,
            0.9,
            f32::NAN
        )));
    }
}
