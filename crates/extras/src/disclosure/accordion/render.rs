use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Axis, ElementId, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use gpui_base::{
    Accordion as BaseAccordion, AccordionHeader as BaseAccordionHeader,
    AccordionItem as BaseAccordionItem, AccordionPanel as BaseAccordionPanel,
    AccordionTrigger as BaseAccordionTrigger, MotionReveal, TestSupportExt,
};
use gpui_material_components::{Divider, Text};
use gpui_material_foundation::{
    FocusRingPlacement, InteractionSource, Surface, SurfaceBorder, ThemeScope, color,
    control_feedback::{
        activate_feedback, feedback_overlay, feedback_target, keyed_focus_in_scope, ripple_state,
    },
    current_material_theme_rc, move_roving_focus, resolve_edges,
};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, DISABLED_CONTENT_OPACITY, Direction, TypeRole,
};

use super::{Accordion, AccordionVariant, next_expanded_ids};
use crate::disclosure::{
    bottom_only_corners, disclosure_chevron, disclosure_motion, top_only_corners,
};

type ToggleCallback = Rc<dyn Fn(&mut Window, &mut App)>;

fn segmented_corners(index: usize, count: usize) -> CornerShape {
    let outer = CornerRole::Large
        .shape()
        .radii(100.0, 100.0, Direction::Ltr)[0];
    let inner = CornerRole::ExtraSmall
        .shape()
        .radii(100.0, 100.0, Direction::Ltr)[0];
    if count <= 1 {
        CornerRole::Large.shape()
    } else if index == 0 {
        CornerShape::Radii([outer, outer, inner, inner])
    } else if index + 1 == count {
        CornerShape::Radii([inner, inner, outer, outer])
    } else {
        CornerRole::ExtraSmall.shape()
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let direction = theme.layout.direction;
        let rtl = direction == Direction::Rtl;
        let density = theme.layout.density;

        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));
        let outline_variant = color(theme.colors.color(ColorRole::OutlineVariant));
        let focus_ring = color(theme.colors.color(ColorRole::Secondary));
        let disabled_fg = on_surface.opacity(DISABLED_CONTENT_OPACITY);
        let border_color = self.colors.border.unwrap_or(outline_variant);
        let divider_color = self.colors.divider.unwrap_or(outline_variant);

        let item_count = self.items.len();
        let item_order: Vec<SharedString> = self.items.iter().map(|item| item.id.clone()).collect();
        let padding = resolve_edges(self.content_padding, direction);

        let mut focus_entries: Vec<(FocusHandle, bool, bool)> = Vec::with_capacity(item_count);
        for item in &self.items {
            let enabled = !self.disabled && !item.disabled;
            let open = self.expanded.iter().any(|id| id == &item.id);
            let handle =
                keyed_focus_in_scope(&self.id, item.id.clone(), item.focus.clone(), window, cx);
            focus_entries.push((handle, enabled, open));
        }

        let active_tab_stop = focus_entries
            .iter()
            .position(|(focus, enabled, _)| *enabled && focus.is_focused(window))
            .or_else(|| {
                focus_entries
                    .iter()
                    .position(|(_, enabled, open)| *enabled && *open)
            })
            .or_else(|| focus_entries.iter().position(|(_, enabled, _)| *enabled));

        let roving_handles: Vec<(FocusHandle, bool)> = focus_entries
            .iter()
            .map(|(focus, enabled, _)| (focus.clone(), *enabled))
            .collect();

        let root_a11y_id = self.id.to_string();
        let mut base = BaseAccordion::new(self.id.clone())
            .accessibility_id(root_a11y_id)
            .w_full()
            .flex()
            .flex_col()
            .when_some(
                self.accessible_label
                    .clone()
                    .filter(|label| !label.trim().is_empty()),
                |this, label| this.aria_label(label),
            )
            .when(self.variant == AccordionVariant::Segmented, |this| {
                this.gap(self.spacing.unwrap_or(px(2.)))
            });

        if !roving_handles.is_empty() {
            let roving = roving_handles.clone();
            base = base.on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                if !roving
                    .iter()
                    .any(|(focus, enabled)| *enabled && focus.is_focused(window))
                {
                    return;
                }
                let refs: Vec<(&FocusHandle, bool)> = roving
                    .iter()
                    .map(|(focus, enabled)| (focus, *enabled))
                    .collect();
                if move_roving_focus(
                    &refs,
                    event.keystroke.key.as_str(),
                    Axis::Vertical,
                    direction,
                    window,
                    cx,
                )
                .is_some()
                {
                    cx.stop_propagation();
                }
            });
        }

        let standard_shape = CornerRole::Medium.shape();
        let mode = self.mode;
        let expanded_ids = Rc::new(self.expanded);
        let order_rc = Rc::new(item_order);
        let on_change = self.on_change;

        for (ix, item) in self.items.into_iter().enumerate() {
            let (focus, enabled, open) = focus_entries[ix].clone();
            let is_tab_stop = active_tab_stop == Some(ix);
            let trigger_id = ElementId::from((self.id.clone(), item.id.clone()));
            let header_id = ElementId::from((self.id.clone(), format!("{}-header", item.id)));
            let panel_id = ElementId::from((self.id.clone(), format!("{}-panel", item.id)));
            let motion_id = ElementId::from((self.id.clone(), format!("{}-motion", item.id)));
            let reveal_id = ElementId::from((self.id.clone(), format!("{}-reveal", item.id)));

            let motion = disclosure_motion(motion_id, open, window, cx);
            let feedback = ripple_state(&trigger_id, enabled, window, cx);
            let tracker = item
                .interaction_source
                .as_ref()
                .map(|source| InteractionSource::track(source, &trigger_id, window, cx));
            let interaction = feedback
                .borrow_mut()
                .track(enabled, &focus, tracker, window, cx);

            let title_color = if !enabled {
                self.colors.disabled_title.unwrap_or(disabled_fg)
            } else {
                self.colors.title.unwrap_or(on_surface)
            };
            let supporting_color = if !enabled {
                self.colors.disabled_title.unwrap_or(disabled_fg)
            } else {
                self.colors.supporting.unwrap_or(on_surface_variant)
            };
            let icon_color = if !enabled {
                self.colors.disabled_icon.unwrap_or(disabled_fg)
            } else {
                self.colors.icon.unwrap_or(on_surface_variant)
            };

            let item_shape = match self.variant {
                AccordionVariant::Standard => {
                    if item_count <= 1 {
                        standard_shape
                    } else if ix == 0 {
                        top_only_corners(standard_shape)
                    } else if ix + 1 == item_count {
                        bottom_only_corners(standard_shape)
                    } else {
                        CornerRole::None.shape()
                    }
                }
                AccordionVariant::Segmented => segmented_corners(ix, item_count),
            };
            let trigger_corners = if open || motion.value > 0.01 {
                top_only_corners(item_shape)
            } else {
                item_shape
            };

            let request_toggle: Option<ToggleCallback> = (enabled)
                .then_some(on_change.as_ref())
                .flatten()
                .map(|handler| {
                    let handler = handler.clone();
                    let current = expanded_ids.clone();
                    let order = order_rc.clone();
                    let toggled_id = item.id.clone();
                    let action: ToggleCallback = Rc::new(ThemeScope::bind_action(
                        move |window, cx| {
                            if let Some(next) =
                                next_expanded_ids(mode, &current, &order, &toggled_id)
                            {
                                handler(next, window, cx);
                            }
                        },
                        window,
                        cx,
                    ));
                    action
                });

            let header_min_h = px(density.interactive_size(if item.supporting.is_some() {
                56.0
            } else {
                48.0
            }));

            let header_label_block = match item.header_content {
                Some(custom) => div().flex_1().min_w_0().child(custom),
                None => div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .when(rtl, Styled::items_end)
                    .child(
                        Text::new(item.title.clone())
                            .role(TypeRole::TitleMedium)
                            .color_override(title_color)
                            .wrap(),
                    )
                    .children(item.supporting.map(|supporting| {
                        Text::new(supporting)
                            .role(TypeRole::BodySmall)
                            .color_override(supporting_color)
                            .wrap()
                    })),
            };

            let trigger_a11y_id = format!("{}-{}-trigger", self.id, item.id);
            let mut trigger = BaseAccordionTrigger::new(trigger_id)
                .open(open)
                .disabled(!enabled)
                .accessibility_id(trigger_a11y_id)
                .relative()
                .w_full()
                .min_h(header_min_h)
                .px(px(16.))
                .py(px(10.))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .when(rtl, Styled::flex_row_reverse)
                .when(!item.title.trim().is_empty(), |this| {
                    this.aria_label(item.title.clone())
                })
                .when(enabled, |this| {
                    this.cursor_pointer()
                        .track_focus(&focus)
                        .tab_stop(is_tab_stop)
                })
                .when(!enabled, |this| {
                    this.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                })
                .child(
                    feedback_overlay(
                        feedback.clone(),
                        trigger_corners,
                        direction,
                        interaction,
                        on_surface,
                        focus_ring,
                    )
                    .focus_ring_placement(FocusRingPlacement::Inset),
                )
                .children(item.leading.map(|leading| {
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(icon_color)
                        .child(leading)
                }))
                .child(header_label_block)
                .children(item.trailing.map(|trailing| {
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(icon_color)
                        .child(trailing)
                }))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(icon_color)
                        .child(disclosure_chevron(motion.value)),
                );

            if enabled {
                trigger = feedback_target(trigger, feedback.clone(), true, Some(focus.clone()));
                if let Some(toggle) = request_toggle {
                    let click_toggle = toggle.clone();
                    let click_feedback = feedback.clone();
                    let a11y_click_toggle = toggle.clone();
                    let a11y_expand_toggle = toggle;
                    let expand_action = if open {
                        AccessibleAction::Collapse
                    } else {
                        AccessibleAction::Expand
                    };
                    trigger = trigger
                        .on_change(move |_, event, window, cx| {
                            if click_feedback.borrow().blocks_activation(event) {
                                return;
                            }
                            activate_feedback(event, &click_feedback, window, cx);
                            click_toggle(window, cx);
                            cx.stop_propagation();
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            a11y_click_toggle(window, cx);
                        })
                        .on_a11y_action(expand_action, move |_, window, cx| {
                            a11y_expand_toggle(window, cx);
                        });
                }
            }

            let header = BaseAccordionHeader::new(trigger)
                .id(header_id)
                .level(item.heading_level)
                .w_full();

            let panel_title = item.title;
            let panel_a11y_id = format!("{}-{}-panel", self.id, item.id);
            let panel = item.content.map(|content| {
                let inner = div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(Divider::horizontal().color_override(divider_color))
                    .child(
                        div()
                            .w_full()
                            .pt(padding.top)
                            .pr(padding.right)
                            .pb(padding.bottom)
                            .pl(padding.left)
                            .child(content),
                    );
                let panel_child: AnyElement = if motion.is_running() || (item.keep_mounted && !open)
                {
                    MotionReveal::new(reveal_id, motion.value, inner.into_any_element())
                        .into_any_element()
                } else {
                    inner.into_any_element()
                };
                let region = div()
                    .id(panel_id)
                    .test_support()
                    .role(Role::Region)
                    .accessibility_id(panel_a11y_id)
                    .when(!panel_title.trim().is_empty(), |el| {
                        el.aria_label(panel_title)
                    })
                    .w_full()
                    .child(panel_child);
                BaseAccordionPanel::new()
                    .open(open)
                    .keep_mounted(item.keep_mounted || motion.is_running())
                    .w_full()
                    .child(region)
            });

            let mut base_item = BaseAccordionItem::new()
                .open(open)
                .disabled(!enabled)
                .w_full()
                .flex()
                .flex_col()
                .header(header);
            if let Some(panel) = panel {
                base_item = base_item.panel(panel);
            }

            match self.variant {
                AccordionVariant::Standard => {
                    if ix > 0 {
                        base = base.child(Divider::horizontal().color_override(divider_color));
                    }
                    let expanded_bg = if open {
                        self.colors.expanded_container
                    } else {
                        None
                    };
                    base = base.child(
                        div()
                            .w_full()
                            .when_some(expanded_bg, Styled::bg)
                            .child(base_item),
                    );
                }
                AccordionVariant::Segmented => {
                    let mut card = Surface::new(ColorRole::SurfaceContainerLow)
                        .w_full()
                        .flex()
                        .flex_col()
                        .shape(item_shape);
                    let custom_bg = if open {
                        self.colors.expanded_container.or(self.colors.container)
                    } else {
                        self.colors.container
                    };
                    if let Some(bg) = custom_bg {
                        card = card.container_color(bg);
                    }
                    if self.bordered {
                        card = card.border(SurfaceBorder {
                            width: px(1.),
                            color: border_color,
                        });
                    }
                    base = base.child(card.child(base_item));
                }
            }
        }

        match self.variant {
            AccordionVariant::Standard => {
                let mut container = Surface::new(ColorRole::SurfaceContainerLow)
                    .w_full()
                    .flex()
                    .flex_col()
                    .shape(standard_shape);
                if let Some(bg) = self.colors.container {
                    container = container.container_color(bg);
                }
                if self.bordered {
                    container = container.border(SurfaceBorder {
                        width: px(1.),
                        color: border_color,
                    });
                }
                container.child(base).into_any_element()
            }
            AccordionVariant::Segmented => base.into_any_element(),
        }
    }
}
