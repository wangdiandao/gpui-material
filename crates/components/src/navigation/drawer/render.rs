use gpui::{
    AccessibleAction, AnyElement, App, Axis, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_base::{Button as BaseButton, TestSupportExt};
use gpui_material_foundation::{
    InteractionSource, Surface, ThemeScope, animate, color,
    control_feedback::{activate_feedback, feedback_target, ripple_state},
    current_material_theme, motion_duration, move_roving_focus, overlay_presence,
};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, DISABLED_CONTENT_OPACITY, Direction, MotionKind,
    MotionSpec, MotionSpeed, TypeRole,
};

use crate::{
    Badge, Divider, Sheet, SheetColors, SheetEdge, SheetMode, Text,
    control_style::mix_color,
    navigation::items::{NavigationItem, Select, render_feedback_surface, row_state_for},
};

use super::{
    NavigationDrawer, NavigationDrawerColors, NavigationDrawerEntry, NavigationDrawerMode,
};

#[derive(Default)]
struct DrawerScrollState {
    scroll: ScrollHandle,
}

#[derive(Clone, Copy)]
struct ResolvedDrawerColors {
    container: Option<Hsla>,
    content: Option<Hsla>,
    header: Hsla,
    divider: Option<Hsla>,
    active_indicator: Hsla,
    active_content: Hsla,
    inactive_content: Hsla,
    disabled_content: Hsla,
    state_layer: Hsla,
    ring: Hsla,
}

impl NavigationDrawerColors {
    fn resolve(self, window: &Window, cx: &App) -> ResolvedDrawerColors {
        use ColorRole::*;
        let theme = current_material_theme(window, cx);
        let role = |r| color(theme.colors.color(r));
        ResolvedDrawerColors {
            container: self.container,
            content: self.content,
            header: self.header.unwrap_or_else(|| role(OnSurfaceVariant)),
            divider: self.divider,
            active_indicator: self
                .active_indicator
                .unwrap_or_else(|| role(SecondaryContainer)),
            active_content: self
                .active_content
                .unwrap_or_else(|| role(OnSecondaryContainer)),
            inactive_content: self
                .inactive_content
                .or(self.content)
                .unwrap_or_else(|| role(OnSurfaceVariant)),
            disabled_content: role(OnSurface).opacity(DISABLED_CONTENT_OPACITY),
            state_layer: role(OnSurface),
            ring: role(Secondary),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_destination(
    collection_id: &ElementId,
    mut item: NavigationItem,
    selected: bool,
    position: usize,
    total: usize,
    focus: &FocusHandle,
    is_tab_stop: bool,
    on_select: Option<Select>,
    colors: &ResolvedDrawerColors,
    row_height: Pixels,
    font_scale: f32,
    rtl: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let disabled = item.disabled;
    let id: ElementId = (collection_id.clone(), item.id.clone()).into();
    let description = item.badge.as_mut().and_then(Badge::take_accessible_label);
    let theme = current_material_theme(window, cx);
    let direction = theme.layout.direction;
    let reduced = cx.reduce_motion();
    let effects = theme
        .motion
        .spec(MotionKind::Effects, MotionSpeed::Fast, reduced);
    let spatial = theme
        .motion
        .spec(MotionKind::Spatial, MotionSpeed::Fast, reduced);

    let feedback = ripple_state(&id, !disabled, window, cx);
    let tracker = item
        .interaction_source
        .as_ref()
        .map(|source| InteractionSource::track(source, &id, window, cx));
    let interaction = feedback
        .borrow_mut()
        .track(!disabled, focus, tracker, window, cx);

    let selection = animate(
        (id.clone(), "indicator"),
        f32::from(selected),
        effects,
        window,
        cx,
    )
    .clamp(0., 1.);
    let expand = animate(
        (id.clone(), "indicator-expand"),
        f32::from(selected),
        spatial,
        window,
        cx,
    )
    .clamp(0., 1.);
    let layer = animate(
        (id.clone(), "state-layer"),
        interaction
            .layer_with_ripple(reduced)
            .map_or(0., |layer| layer.opacity()),
        if !disabled {
            effects
        } else {
            MotionSpec::Instant
        },
        window,
        cx,
    )
    .clamp(0., 1.);

    let active_indicator = item
        .colors
        .selected_indicator
        .unwrap_or(colors.active_indicator)
        .opacity(if disabled {
            DISABLED_CONTENT_OPACITY
        } else {
            1.
        });
    let icon_color = if disabled {
        item.colors.disabled_icon.unwrap_or(colors.disabled_content)
    } else {
        let unselected = item
            .colors
            .unselected_icon
            .unwrap_or(colors.inactive_content);
        let selected_icon = item.colors.selected_icon.unwrap_or(colors.active_content);
        mix_color(unselected, selected_icon, selection)
    };
    let label_color = if disabled {
        item.colors
            .disabled_label
            .unwrap_or(colors.disabled_content)
    } else {
        let unselected = item
            .colors
            .unselected_label
            .unwrap_or(colors.inactive_content);
        let selected_label = item
            .colors
            .selected_label_start
            .or(item.colors.selected_label_top)
            .unwrap_or(colors.active_content);
        mix_color(unselected, selected_label, selection)
    };
    let state_layer = mix_color(colors.state_layer, colors.active_content, selection);
    let ring = colors.ring;
    let feedback_surface = render_feedback_surface(
        feedback.clone(),
        interaction,
        CornerShape::Full,
        direction,
        disabled,
        Some((active_indicator, selection, expand)),
        state_layer,
        ring,
        layer,
        reduced,
    );

    let label_elem = item.label_content.unwrap_or_else(|| {
        Text::new(item.label.clone())
            .id((id.clone(), "drawer-label"))
            .role(if selected {
                TypeRole::LabelLarge
            } else {
                TypeRole::TitleSmall
            })
            .font_scale(font_scale)
            .into_any_element()
    });

    let icon = if selected {
        item.selected_icon.or(item.icon)
    } else {
        item.icon
    };
    let icon_elem = icon.map(|icon| {
        div()
            .flex_none()
            .text_size(px(24.))
            .text_color(icon_color)
            .child(icon.size(px(24.)).inherit_color())
    });

    let badge_elem = item.badge.map(|badge| div().flex_none().child(badge));

    let row = div()
        .relative()
        .w_full()
        .min_h(row_height)
        .px(px(16.))
        .rounded_full()
        .flex()
        .items_center()
        .gap(px(12.))
        .when(rtl, Styled::flex_row_reverse)
        .child(feedback_surface)
        .children(icon_elem)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .when(rtl, Styled::justify_end)
                .text_color(label_color)
                .child(label_elem),
        )
        .children(badge_elem);

    let item_id = item.id.clone();

    BaseButton::new(id)
        .role(Role::ListBoxOption)
        .accessibility_label(item.label)
        .when_some(description, |button, desc| button.aria_description(desc))
        .aria_selected(selected)
        .aria_position_in_set(position)
        .aria_size_of_set(total)
        .track_focus(focus)
        .tab_stop(is_tab_stop)
        .disabled(disabled)
        .w_full()
        .rounded_full()
        .border_2()
        .border_color(gpui::transparent_black())
        .when(!disabled, |button| {
            let click_feedback = feedback.clone();
            let click_handler = on_select.as_ref().map(|handler| {
                let handler = handler.clone();
                let click_id = item_id.clone();
                ThemeScope::bind_action(
                    move |window, cx| handler(&click_id, window, cx),
                    window,
                    cx,
                )
            });
            let a11y_handler = on_select.map(|handler| {
                let a11y_id = item_id;
                ThemeScope::bind_action(move |window, cx| handler(&a11y_id, window, cx), window, cx)
            });
            let button = button
                .focus_visible(move |style| style.border_color(ring))
                .when_some(click_handler, |button, handler| {
                    button.on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        activate_feedback(event, &click_feedback, window, cx);
                        handler(window, cx);
                    })
                })
                .when_some(a11y_handler, |button, handler| {
                    button.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        handler(window, cx);
                    })
                });
            feedback_target(button, feedback, true, Some(focus.clone()))
        })
        .child(row)
        .into_any_element()
}

impl RenderOnce for NavigationDrawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let row_height = px(theme.layout.density.interactive_size(56.));
        let viewport_width = window.viewport_size().width;
        let resolved_width = self.width.min(viewport_width.max(px(0.)));
        let colors = self.colors.resolve(window, cx);

        let is_modal = self.mode == NavigationDrawerMode::Modal;
        let standard_scope = (!is_modal).then(|| {
            window
                .use_keyed_state((self.id.clone(), "drawer-docked-focus"), cx, |_, cx| {
                    cx.focus_handle().tab_stop(false)
                })
                .read(cx)
                .clone()
        });
        let animated_width = if is_modal {
            resolved_width
        } else {
            let width_motion = theme.motion.spec(
                MotionKind::Spatial,
                MotionSpeed::Default,
                cx.reduce_motion(),
            );
            let target_width = if self.open { resolved_width } else { px(0.) };
            px(animate(
                (self.id.clone(), "drawer-width"),
                target_width.into(),
                width_motion,
                window,
                cx,
            ))
            .clamp(px(0.), viewport_width.max(px(0.)))
        };
        if !is_modal && !self.open && animated_width <= px(0.) {
            if let Some(scope) = standard_scope
                && scope.contains_focused(window, cx)
            {
                let focus = window.focused(cx);
                window.defer(cx, move |window, cx| {
                    if window
                        .focused(cx)
                        .is_none_or(|current| Some(current) == focus)
                    {
                        window.focus_next(cx);
                    }
                });
            }
            return div()
                .id(self.id)
                .test_support()
                .w(px(0.))
                .h_full()
                .flex_none()
                .overflow_hidden()
                .into_any_element();
        }

        let (
            collection_id,
            nav_label,
            initial_items,
            selected,
            on_select,
            font_scale,
            retained_state,
        ) = self.items.into_drawer_parts();

        let mut combined: Vec<NavigationDrawerEntry> =
            Vec::with_capacity(initial_items.len() + self.entries.len());
        for item in initial_items {
            if self.dividers_before.contains(&item.id) {
                combined.push(NavigationDrawerEntry::Divider);
            }
            combined.push(NavigationDrawerEntry::item(item));
        }
        for entry in self.entries {
            if let NavigationDrawerEntry::Item(ref item) = entry
                && self.dividers_before.contains(&item.id)
            {
                combined.push(NavigationDrawerEntry::Divider);
            }
            combined.push(entry);
        }

        let nav_state = retained_state.unwrap_or_else(|| row_state_for(&collection_id, window, cx));
        let scroll = window
            .use_keyed_state((self.id.clone(), "navigation-drawer-scroll"), cx, |_, _| {
                DrawerScrollState::default()
            })
            .read(cx)
            .scroll
            .clone();

        let item_ids: Vec<(SharedString, bool)> = combined
            .iter()
            .filter_map(|entry| match entry {
                NavigationDrawerEntry::Item(item) => Some((item.id.clone(), !item.disabled)),
                _ => None,
            })
            .collect();
        let ordered_ids: Vec<SharedString> = item_ids.iter().map(|(id, _)| id.clone()).collect();
        let handles = nav_state.update(cx, |state, cx| state.sync_focus_map(&ordered_ids, cx));

        let enabled_items: Vec<(SharedString, FocusHandle)> = item_ids
            .iter()
            .filter(|(_, enabled)| *enabled)
            .map(|(id, _)| (id.clone(), handles[id].clone()))
            .collect();

        let tab_stop = enabled_items
            .iter()
            .find(|(_, handle)| handle.is_focused(window))
            .map(|(id, _)| id.clone())
            .or_else(|| {
                selected
                    .as_ref()
                    .filter(|sel| enabled_items.iter().any(|(id, _)| id == *sel))
                    .cloned()
            })
            .or_else(|| enabled_items.first().map(|(id, _)| id.clone()));

        let nav_handles: Vec<FocusHandle> =
            item_ids.iter().map(|(id, _)| handles[id].clone()).collect();
        let nav_enabled: Vec<bool> = item_ids.iter().map(|(_, enabled)| *enabled).collect();
        let total = item_ids.len();

        let mut rows: Vec<AnyElement> = Vec::with_capacity(combined.len());
        let mut dest_row_indices: Vec<usize> = Vec::with_capacity(total);
        let mut destination_index = 0usize;
        for (entry_index, entry) in combined.into_iter().enumerate() {
            match entry {
                NavigationDrawerEntry::Item(item) => {
                    let item = *item;
                    destination_index += 1;
                    let is_selected = selected.as_ref() == Some(&item.id);
                    let handle = &handles[&item.id];
                    let is_tab_stop = tab_stop.as_ref() == Some(&item.id);
                    dest_row_indices.push(rows.len());
                    rows.push(render_destination(
                        &collection_id,
                        item,
                        is_selected,
                        destination_index,
                        total,
                        handle,
                        is_tab_stop,
                        on_select.clone(),
                        &colors,
                        row_height,
                        font_scale,
                        rtl,
                        window,
                        cx,
                    ));
                }
                NavigationDrawerEntry::Header(title) => {
                    rows.push(
                        div()
                            .id((self.id.clone(), format!("drawer-header-{entry_index}")))
                            .w_full()
                            .px(px(16.))
                            .pt(px(16.))
                            .pb(px(8.))
                            .flex()
                            .when(rtl, Styled::justify_end)
                            .text_color(colors.header)
                            .child(
                                Text::new(title)
                                    .id((
                                        self.id.clone(),
                                        format!("drawer-header-text-{entry_index}"),
                                    ))
                                    .role(TypeRole::TitleSmall)
                                    .font_scale(font_scale),
                            )
                            .into_any_element(),
                    );
                }
                NavigationDrawerEntry::Divider => {
                    let mut divider = Divider::horizontal().inset(px(16.), px(16.));
                    if let Some(color) = colors.divider {
                        divider = divider.color_override(color);
                    }
                    rows.push(
                        div()
                            .id((self.id.clone(), format!("drawer-divider-{entry_index}")))
                            .w_full()
                            .py(px(8.))
                            .child(divider)
                            .into_any_element(),
                    );
                }
            }
        }

        let title = self.headline.clone().unwrap_or_else(|| nav_label.clone());

        let key_scroll = scroll.clone();
        let destination_list = div()
            .id((self.id.clone(), "drawer-destinations"))
            .test_support()
            .role(Role::ListBox)
            .aria_label(nav_label)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .px(px(12.))
            .py(px(8.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                if !nav_handles.iter().any(|handle| handle.is_focused(window)) {
                    return;
                }
                let items: Vec<_> = nav_handles
                    .iter()
                    .zip(&nav_enabled)
                    .map(|(handle, enabled)| (handle, *enabled))
                    .collect();
                if let Some(target) = move_roving_focus(
                    &items,
                    &event.keystroke.key,
                    Axis::Vertical,
                    direction,
                    window,
                    cx,
                ) {
                    if let Some(&row_index) = dest_row_indices.get(target) {
                        key_scroll.scroll_to_item(row_index);
                    }
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .children(rows);

        let panel = div()
            .id((self.id.clone(), "drawer-panel"))
            .test_support()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .when(!is_modal, |panel| {
                panel.children(self.headline.map(|headline| {
                    div()
                        .id((self.id.clone(), "drawer-headline"))
                        .px(px(28.))
                        .pt(px(18.))
                        .pb(px(10.))
                        .flex()
                        .when(rtl, Styled::justify_end)
                        .text_color(colors.header)
                        .child(
                            Text::new(headline)
                                .id((self.id.clone(), "drawer-headline-text"))
                                .role(TypeRole::TitleSmall)
                                .font_scale(font_scale),
                        )
                }))
            })
            .children(self.header.map(|header| {
                div()
                    .id((self.id.clone(), "drawer-custom-header"))
                    .flex_none()
                    .px(px(16.))
                    .pt(px(12.))
                    .pb(px(8.))
                    .child(header)
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(destination_list)
                    .child(crate::Scrollbar::vertical(
                        (self.id.clone(), "drawer-scrollbar"),
                        &scroll,
                    )),
            )
            .children(self.footer.map(|footer| {
                div()
                    .id((self.id.clone(), "drawer-footer"))
                    .flex_none()
                    .px(px(16.))
                    .py(px(12.))
                    .child(footer)
            }));

        if is_modal {
            let Some(state) = self.modal_state else {
                return div().id(self.id).into_any_element();
            };
            let open = state.read(cx).is_open();
            let duration_ms = motion_duration(theme.motion.spec(
                MotionKind::Spatial,
                if open {
                    MotionSpeed::Slow
                } else {
                    MotionSpeed::Default
                },
                cx.reduce_motion(),
            ))
            .as_millis() as u64;
            let presence_id = (self.id.clone(), "drawer-modal").into();
            let presence = overlay_presence(&presence_id, open, duration_ms, window, cx);
            if !presence.should_render() {
                return div().id(self.id).into_any_element();
            }
            return Sheet::new(self.id, &state, title, panel)
                .mode(SheetMode::Modal)
                .edge(SheetEdge::Start)
                .extent(resolved_width)
                .properties(self.modal_properties)
                .viewport_insets(self.viewport_insets)
                .sampled_presence(presence)
                .colors(SheetColors {
                    container: self.colors.container,
                    content: self.colors.content,
                    header: self.colors.header,
                    divider: self.colors.divider,
                    scrim: self.colors.scrim,
                })
                .when_some(self.colors.scrim_opacity, Sheet::scrim_opacity)
                .when_some(self.shape, Sheet::shape)
                .when_some(self.on_dismiss_request, |sheet, cb| {
                    sheet.on_dismiss_request(move |reason, window, cx| cb(reason, window, cx))
                })
                .when_some(self.on_closed, |sheet, cb| {
                    sheet.on_closed(move |reason, window, cx| cb(reason, window, cx))
                })
                .into_any_element();
        }

        let default_shape = self.shape.unwrap_or_else(|| CornerRole::None.shape());
        let surface_width = resolved_width.max(animated_width);
        let surface = Surface::new(ColorRole::SurfaceContainerLow)
            .shape(default_shape)
            .when_some(colors.container, Surface::container_color)
            .when_some(colors.content, Surface::content_color)
            .w(surface_width)
            .h_full()
            .flex_none()
            .overflow_hidden()
            .child(panel);

        div()
            .id(self.id)
            .test_support()
            .when_some(standard_scope, |drawer, scope| drawer.track_focus(&scope))
            .role(Role::Navigation)
            .aria_label(title)
            .w(animated_width)
            .h_full()
            .flex_none()
            .overflow_hidden()
            .flex()
            .when(!rtl, Styled::justify_end)
            .when(rtl, Styled::justify_start)
            .child(surface)
            .into_any_element()
    }
}
