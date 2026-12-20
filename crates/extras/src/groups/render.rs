use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui::{
    App, AppContext, Axis, BorderStyle, Bounds, ContentMask, Corners, ElementId, Entity,
    FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, point, prelude::FluentBuilder,
    px, quad, size,
};
use gpui_base::TestSupportExt as _;
use gpui_material_components::{
    ButtonVariant, ControlShapes, Icon, IconName,
    button_composition::{ButtonPart, Segment, split_trailing_size},
};
use gpui_material_foundation::{
    InteractionSource, animate, animate_with_status, clamp_sliding_span, color,
    current_material_theme, elevation_shadow_pair, font_cache_revision, move_roving_focus,
};
use gpui_material_theme::{
    ColorRole, CornerRole, Direction, Elevation, MotionKind, MotionSpec, MotionSpeed,
};

use super::{
    ButtonGroup, ButtonGroupItem, ButtonGroupRole, ButtonGroupSelection, ButtonGroupVariant,
    ButtonGroupVerticalAlignment, ButtonGroupWidth, ButtonSegmentStyle, Command, ItemBehavior,
    ItemContent, SelectionChange,
    layout::{
        effective_expanded_ratio, nonnegative, pressed_widths, snap_device_pixels, weighted_widths,
    },
    measure::{
        LabelWidthCache, LayoutMeasure, MeasuredIndicatorBounds, UnifiedTrackStyle,
        analytical_segment_x_and_width, apply_segment_indicator_style, control_size_height,
        default_indicator_color, is_opaque_variant, outer_corner_shape, record_measured_width,
        resting_track_color, visual_bounds_for_segment,
    },
    overflow::{
        OverflowMenuParams, ResolvedOverflow, build_overflow_trigger, reconcile_overflow_focus,
        resolve_overflow,
    },
};
use crate::ContentArrangement;

struct GroupState {
    measure: Rc<Cell<LayoutMeasure>>,
    last_preferred: RefCell<Vec<Pixels>>,
    last_gap: Cell<Pixels>,
    last_scale_factor: Cell<f32>,
    last_width_mode: Cell<ButtonGroupWidth>,
    indicator_visible: Rc<Cell<bool>>,
    indicator_direction: Rc<Cell<Direction>>,
    indicator_animating: Rc<Cell<bool>>,
    focus: HashMap<SharedString, FocusHandle>,
    scope: FocusHandle,
    overflow_focus: FocusHandle,
    overflow_open: Rc<Cell<bool>>,
    shown: Option<usize>,
    source: Entity<InteractionSource>,
    label_widths: RefCell<Option<LabelWidthCache>>,
}

pub(super) struct SyncedGroupState {
    pub(super) handles: Vec<FocusHandle>,
    pub(super) scope: FocusHandle,
    pub(super) overflow_focus: FocusHandle,
    pub(super) menu_open: Rc<Cell<bool>>,
    pub(super) previous_visible: Option<usize>,
    pub(super) source: Entity<InteractionSource>,
}

impl ButtonGroupItem {
    fn selected(&self, mode: ButtonGroupSelection, selected: &[SharedString]) -> Option<bool> {
        match self.behavior {
            ItemBehavior::Grouped(_) if mode != ButtonGroupSelection::Actions => {
                Some(selected.contains(&self.id))
            }
            ItemBehavior::Toggle(value, _) => Some(value),
            _ => None,
        }
    }

    fn activation(
        &self,
        mode: ButtonGroupSelection,
        selected: &[SharedString],
        on_change: Option<SelectionChange>,
    ) -> Option<Command> {
        match &self.behavior {
            ItemBehavior::Grouped(command) if mode == ButtonGroupSelection::Actions => {
                command.clone()
            }
            ItemBehavior::Grouped(_) => {
                mode.next(selected, &self.id)
                    .zip(on_change)
                    .map(|(next, callback)| {
                        Rc::new(move |window: &mut Window, cx: &mut App| {
                            callback(next.clone(), window, cx)
                        }) as Command
                    })
            }
            ItemBehavior::Action(command) => Some(command.clone()),
            ItemBehavior::Toggle(value, callback) => {
                let (next, callback) = (!value, callback.clone());
                Some(Rc::new(move |window, cx| callback(next, window, cx)))
            }
        }
    }

    fn render_member(
        &self,
        group_id: &ElementId,
        button: ButtonPart,
        shapes: ControlShapes,
        style: ButtonSegmentStyle,
        show_checkmark: bool,
    ) -> ButtonPart {
        let button = match &self.content {
            ItemContent::Label | ItemContent::LeadingIcon(_) if show_checkmark => button
                .leading_icon(
                    div()
                        .id((
                            ElementId::from((group_id.clone(), "selected-checkmark")),
                            self.id.clone(),
                        ))
                        .test_support()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(IconName::Check).size(px(18.))),
                ),
            ItemContent::Label => button,
            ItemContent::LeadingIcon(icon) => button.leading_icon(icon()),
            ItemContent::Icon(icon) => button.icon_width(self.icon_width).icon(icon()),
            ItemContent::Custom(_, content) => button.content(content()),
        };
        style.apply(button, shapes)
    }
}

fn segment_at(connected: bool, index: usize, count: usize) -> Option<Segment> {
    connected.then_some(match (index == 0, index + 1 == count) {
        (true, true) => Segment::Only,
        (true, false) => Segment::Leading,
        (false, true) => Segment::Trailing,
        (false, false) => Segment::Middle,
    })
}

fn sync_group_state(
    state: &Entity<GroupState>,
    items: &[ButtonGroupItem],
    shown: usize,
    cx: &mut App,
) -> SyncedGroupState {
    let needs_update = {
        let state = state.read(cx);
        let keys_match = items.len() == state.focus.len()
            && items.iter().all(|item| state.focus.contains_key(&item.id));
        !keys_match || state.shown != Some(shown)
    };
    if !needs_update {
        let state = state.read(cx);
        let handles = items
            .iter()
            .map(|item| state.focus[&item.id].clone())
            .collect();
        return SyncedGroupState {
            handles,
            scope: state.scope.clone(),
            overflow_focus: state.overflow_focus.clone(),
            menu_open: state.overflow_open.clone(),
            previous_visible: state.shown,
            source: state.source.clone(),
        };
    }
    state.update(cx, |state, cx| {
        let keys_match = items.len() == state.focus.len()
            && items.iter().all(|item| state.focus.contains_key(&item.id));
        if !keys_match {
            let mut prior = std::mem::take(&mut state.focus);
            state.focus = items
                .iter()
                .map(|item| {
                    let handle = prior.remove(&item.id).unwrap_or_else(|| cx.focus_handle());
                    (item.id.clone(), handle)
                })
                .collect();
        }
        let previous_visible = state.shown.replace(shown);
        let handles = items
            .iter()
            .map(|item| state.focus[&item.id].clone())
            .collect();
        SyncedGroupState {
            handles,
            scope: state.scope.clone(),
            overflow_focus: state.overflow_focus.clone(),
            menu_open: state.overflow_open.clone(),
            previous_visible,
            source: state.source.clone(),
        }
    })
}

fn resolve_selected(
    items: &[ButtonGroupItem],
    selection: ButtonGroupSelection,
    selected: &[SharedString],
) -> Vec<SharedString> {
    items
        .iter()
        .filter(|item| {
            matches!(item.behavior, ItemBehavior::Grouped(_)) && selected.contains(&item.id)
        })
        .map(|item| item.id.clone())
        .take(
            if matches!(
                selection,
                ButtonGroupSelection::Single | ButtonGroupSelection::SingleRequired
            ) {
                1
            } else {
                usize::MAX
            },
        )
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn build_group_row(
    id: ElementId,
    role: Role,
    label: SharedString,
    scope: &FocusHandle,
    gap: Pixels,
    width: ButtonGroupWidth,
    direction: Direction,
    alignment: ContentArrangement,
    vertical_alignment: ButtonGroupVerticalAlignment,
    focus: Vec<(FocusHandle, bool)>,
) -> impl ParentElement + IntoElement + use<> {
    let mut row = div()
        .id(id)
        .role(role)
        .aria_label(label)
        .test_support()
        .track_focus(scope)
        .relative()
        .flex()
        .when(width == ButtonGroupWidth::Fill, Styled::w_full)
        .when(width == ButtonGroupWidth::FitContent, Styled::max_w_full)
        .min_w_0()
        .gap(gap)
        .when(direction == Direction::Rtl, Styled::flex_row_reverse)
        .on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let handles = focus
                .iter()
                .map(|(handle, enabled)| (handle, *enabled))
                .collect::<Vec<_>>();
            if move_roving_focus(
                &handles,
                &event.keystroke.key,
                Axis::Horizontal,
                direction,
                window,
                cx,
            )
            .is_some()
            {
                window.refresh();
                cx.stop_propagation();
            }
        });
    row = match alignment {
        ContentArrangement::Start => row.justify_start(),
        ContentArrangement::Center => row.justify_center(),
        ContentArrangement::End => row.justify_end(),
        ContentArrangement::SpaceBetween => row.justify_between(),
        ContentArrangement::SpaceAround => row.justify_around(),
        ContentArrangement::SpaceEvenly => row.justify_evenly(),
    };
    match vertical_alignment {
        ButtonGroupVerticalAlignment::Top => row.items_start(),
        ButtonGroupVerticalAlignment::Center => row.items_center(),
        ButtonGroupVerticalAlignment::Bottom => row.items_end(),
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let direction = theme.layout.direction;
        let density = theme.layout.density;
        let minimum = px(density.interactive_size(1.));
        let spec = theme
            .motion
            .spec(MotionKind::Spatial, MotionSpeed::Fast, cx.reduce_motion());
        let connected = self.variant == ButtonGroupVariant::Connected;
        let gap = self
            .spacing
            .unwrap_or(if connected { px(2.) } else { px(8.) });
        let selected = resolve_selected(&self.items, self.selection, &self.selected);
        let scale_factor = window.scale_factor();
        let viewport_width = window.viewport_size().width;
        let state =
            window.use_keyed_state((self.id.clone(), "group-state"), cx, |_, cx| GroupState {
                measure: Rc::new(Cell::new(LayoutMeasure::reset(viewport_width))),
                last_preferred: RefCell::new(Vec::new()),
                last_gap: Cell::new(px(0.)),
                last_scale_factor: Cell::new(scale_factor),
                last_width_mode: Cell::new(self.width),
                indicator_visible: Rc::new(Cell::new(false)),
                indicator_direction: Rc::new(Cell::new(direction)),
                indicator_animating: Rc::new(Cell::new(false)),
                focus: HashMap::new(),
                scope: cx.focus_handle(),
                overflow_focus: cx.focus_handle(),
                overflow_open: Rc::new(Cell::new(false)),
                shown: None,
                source: cx.new(|_| InteractionSource::new()),
                label_widths: RefCell::new(None),
            });
        let preferred = {
            let group_state = state.read(cx);
            let rem_size = window.rem_size();
            let font_revision = font_cache_revision(cx);
            let mut slot = group_state.label_widths.borrow_mut();
            let cache_valid = slot.as_ref().is_some_and(|cached| {
                cached.size == self.size
                    && cached.density == density
                    && cached.rem_size == rem_size
                    && cached.font_revision == font_revision
                    && cached.typography == theme.typography
            });
            if !cache_valid {
                *slot = Some(LabelWidthCache {
                    size: self.size,
                    density,
                    rem_size,
                    font_revision,
                    typography: theme.typography.clone(),
                    entries: Vec::with_capacity(self.items.len()),
                });
            }
            let cache = slot.as_mut().expect("label width cache initialized");
            if cache.entries.len() > self.items.len().saturating_mul(2).max(16) {
                cache.entries.clear();
            }
            self.items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let show_checkmark = self.show_selected_checkmark
                        && connected
                        && item.selected(self.selection, &selected) == Some(true);
                    item.preferred_width(
                        index,
                        self.size,
                        minimum,
                        show_checkmark,
                        cache,
                        window,
                        cx,
                    )
                })
                .collect::<Vec<_>>()
        };
        let preferred_trigger = self
            .overflow_trigger
            .as_ref()
            .and_then(|(width, _)| nonnegative(*width))
            .filter(|width| *width > px(0.))
            .unwrap_or_else(|| px(density.interactive_size(split_trailing_size(self.size).1)));
        let (measure, indicator_visible, indicator_direction, indicator_animating) = {
            let group_state = state.read(cx);
            let mut last_preferred = group_state.last_preferred.borrow_mut();
            let preferred_changed = *last_preferred != preferred;
            let gap_changed = group_state.last_gap.get() != gap;
            let scale_changed = group_state.last_scale_factor.get() != scale_factor;
            let width_mode_changed = group_state.last_width_mode.get() != self.width;
            if preferred_changed || gap_changed || scale_changed || width_mode_changed {
                if preferred_changed {
                    *last_preferred = preferred.clone();
                }
                group_state.last_gap.set(gap);
                group_state.last_scale_factor.set(scale_factor);
                group_state.last_width_mode.set(self.width);
                group_state
                    .measure
                    .set(LayoutMeasure::reset(viewport_width));
            }
            (
                group_state.measure.clone(),
                group_state.indicator_visible.clone(),
                group_state.indicator_direction.clone(),
                group_state.indicator_animating.clone(),
            )
        };
        let ResolvedOverflow {
            measured,
            available,
            overflow_width,
            shown,
            overflow,
            is_probe,
        } = resolve_overflow(
            &measure,
            &preferred,
            gap,
            preferred_trigger,
            viewport_width,
            scale_factor,
        );
        let count = shown + usize::from(overflow);
        let synced = sync_group_state(&state, &self.items, shown, cx);
        let focus: Vec<_> = self.items[..shown]
            .iter()
            .zip(&synced.handles[..shown])
            .map(|(item, handle)| (handle.clone(), !item.disabled))
            .chain(overflow.then(|| (synced.overflow_focus.clone(), true)))
            .collect();
        let tab_stop = focus
            .iter()
            .position(|(handle, enabled)| *enabled && handle.is_focused(window))
            .or_else(|| {
                self.items[..shown].iter().position(|item| {
                    !item.disabled && item.selected(self.selection, &selected) == Some(true)
                })
            })
            .or_else(|| focus.iter().position(|(_, enabled)| *enabled));
        reconcile_overflow_focus(
            shown,
            overflow,
            &synced,
            &focus,
            &self.on_overflow_open_change,
            window,
            cx,
        );

        let container_role = match self.role {
            ButtonGroupRole::Group => Role::Group,
            ButtonGroupRole::RadioGroup => Role::RadioGroup,
            ButtonGroupRole::TabList => Role::TabList,
        };
        let mut row = build_group_row(
            self.id.clone(),
            container_role,
            self.label,
            &synced.scope,
            gap,
            self.width,
            direction,
            self.alignment,
            self.vertical_alignment,
            focus,
        );

        let window_id = window.window_handle().window_id();
        let active = self.items[..shown].iter().position(|item| {
            !item.disabled
                && item
                    .source
                    .as_ref()
                    .unwrap_or(&synced.source)
                    .read(cx)
                    .state(
                        window_id,
                        &ElementId::from((self.id.clone(), item.id.clone())),
                    )
                    .is_some_and(|state| state.pressed)
        });
        let weights = self.items[..shown]
            .iter()
            .map(|item| item.weight)
            .collect::<Vec<_>>();
        let limits = self.items[..shown]
            .iter()
            .map(|item| item.compression_limit)
            .collect::<Vec<_>>();
        let occupied =
            (if overflow { overflow_width } else { px(0.) }) + gap * count.saturating_sub(1) as f32;
        let widths = if let Some(measured) = measured {
            weighted_widths(&preferred[..shown], &weights, measured - occupied)
        } else {
            preferred[..shown].to_vec()
        };
        let ratio = effective_expanded_ratio(self.variant, self.expanded_ratio);
        let targets = pressed_widths(&widths, &limits, active, ratio);
        let selection_role_for = |behavior: &ItemBehavior| -> Option<Role> {
            if !matches!(behavior, ItemBehavior::Grouped(_))
                || self.selection == ButtonGroupSelection::Actions
            {
                return None;
            }
            match self.role {
                ButtonGroupRole::TabList => Some(Role::Tab),
                ButtonGroupRole::Group | ButtonGroupRole::RadioGroup => matches!(
                    self.selection,
                    ButtonGroupSelection::Single | ButtonGroupSelection::SingleRequired
                )
                .then_some(Role::RadioButton),
            }
        };
        let set_size = self
            .items
            .iter()
            .filter(|item| selection_role_for(&item.behavior).is_some())
            .count();
        let gap_dp = snap_device_pixels(gap, scale_factor);
        let mut rendered_dp = if overflow {
            gap_dp * shown as f32 + snap_device_pixels(overflow_width, scale_factor)
        } else {
            gap_dp * shown.saturating_sub(1) as f32
        };
        let item_widths: Vec<Pixels> = self.items[..shown]
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let id = ElementId::from((self.id.clone(), item.id.clone()));
                let width = if measured.is_some() {
                    px(animate(
                        (id, "group-width"),
                        f32::from(targets[index]),
                        spec,
                        window,
                        cx,
                    )
                    .max(1.))
                } else {
                    targets[index].max(px(1.))
                };
                rendered_dp += snap_device_pixels(width, scale_factor);
                width
            })
            .collect();

        let single_select = matches!(
            self.selection,
            ButtonGroupSelection::Single | ButtonGroupSelection::SingleRequired
        );
        let indicator_enabled = self.sliding_indicator && single_select;
        let active_selected_index = indicator_enabled
            .then(|| {
                self.items[..shown].iter().position(|item| {
                    !item.disabled
                        && matches!(item.behavior, ItemBehavior::Grouped(_))
                        && selected.first().is_some_and(|id| id == &item.id)
                })
            })
            .flatten();
        let use_unified_track =
            indicator_enabled && connected && is_opaque_variant(self.appearance);
        let measured_bounds =
            indicator_enabled.then(|| Rc::new(MeasuredIndicatorBounds::default()));
        let capsule_shape = self
            .indicator_style
            .and_then(|style| style.shape)
            .unwrap_or_else(|| CornerRole::Full.shape());
        let inset = self
            .indicator_style
            .and_then(|style| nonnegative(style.inset))
            .unwrap_or(px(0.));
        let indicator_motion = self
            .indicator_style
            .and_then(|style| style.motion)
            .unwrap_or(spec);
        let fg_motion = if matches!(indicator_motion, MotionSpec::Instant) {
            MotionSpec::Instant
        } else {
            theme
                .motion
                .spec(MotionKind::Effects, MotionSpeed::Fast, cx.reduce_motion())
        };

        if let Some(measured_bounds) = &measured_bounds {
            let tier_height = control_size_height(self.size);
            let visual_height = px(density.visual_size(tier_height));
            let target_height = px(density.interactive_size(tier_height));
            let capsule_color = active_selected_index.map(|index| {
                let item = &self.items[index];
                let item_variant = item.variant.unwrap_or(self.appearance);
                let item_tone = item.tone.unwrap_or(self.tone);
                self.indicator_style
                    .and_then(|style| style.color)
                    .or(item.style.colors.checked_container)
                    .unwrap_or_else(|| default_indicator_color(item_variant, item_tone, &theme))
            });
            let track_style = use_unified_track
                .then(|| {
                    resting_track_color(self.appearance, self.tone, &theme).map(|track_color| {
                        UnifiedTrackStyle {
                            color: track_color,
                            shape: outer_corner_shape(self.shape, self.size),
                            elevation: if self.appearance == ButtonVariant::Elevated {
                                Elevation::Level1.dp()
                            } else {
                                0.
                            },
                            shadow: color(theme.colors.color(ColorRole::Shadow)),
                        }
                    })
                })
                .flatten();
            let mut all_widths = item_widths.clone();
            if overflow {
                all_widths.push(overflow_width);
            }
            let group_id = self.id.clone();
            let alignment = self.alignment;
            let prepaint_bounds = measured_bounds.clone();
            let paint_bounds = measured_bounds.clone();
            let prepaint_animating = indicator_animating.clone();
            let indicator_layer = gpui::canvas(
                move |row_bounds, window, cx| {
                    prepaint_bounds.clear();
                    let Some(active_index) = active_selected_index else {
                        indicator_visible.set(false);
                        indicator_direction.set(direction);
                        set_indicator_animating(&prepaint_animating, false, window);
                        return None;
                    };
                    let was_visible = indicator_visible.replace(true);
                    let prev_direction = indicator_direction.replace(direction);
                    let (target_center, target_width) = analytical_segment_x_and_width(
                        row_bounds,
                        &all_widths,
                        active_index,
                        gap,
                        alignment,
                        direction,
                        scale_factor,
                    );
                    let effective_motion =
                        if cx.reduce_motion() || !was_visible || prev_direction != direction {
                            MotionSpec::Instant
                        } else {
                            indicator_motion
                        };
                    let center_sample = animate_with_status(
                        (group_id.clone(), "indicator-center"),
                        target_center,
                        effective_motion,
                        window,
                        cx,
                    );
                    let width_sample = animate_with_status(
                        (group_id, "indicator-width"),
                        target_width,
                        effective_motion,
                        window,
                        cx,
                    );
                    let animating = center_sample.is_running() || width_sample.is_running();
                    set_indicator_animating(&prepaint_animating, animating, window);
                    Some((center_sample.value, width_sample.value.max(0.), animating))
                },
                move |row_bounds, prepared, window, _| {
                    if let Some(track) = track_style
                        && let Some(raw_track) = paint_bounds.track.get()
                    {
                        let track_rect =
                            visual_bounds_for_segment(raw_track, visual_height, target_height);
                        if track_rect.size.width > px(0.) && track_rect.size.height > px(0.) {
                            let [top_left, top_right, bottom_right, bottom_left] = track
                                .shape
                                .radii(
                                    f32::from(track_rect.size.width),
                                    f32::from(track_rect.size.height),
                                    direction,
                                )
                                .map(px);
                            let radii = Corners {
                                top_left,
                                top_right,
                                bottom_left,
                                bottom_right,
                            };
                            if track.elevation > 0.
                                && track.color.a.is_finite()
                                && track.color.a > 0.
                                && let Some(shadows) =
                                    elevation_shadow_pair(track.elevation, 1., track.shadow)
                            {
                                window.paint_drop_shadows(track_rect, radii, &shadows);
                            }
                            window.paint_quad(quad(
                                track_rect,
                                radii,
                                track.color,
                                px(0.),
                                gpui::transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                    }

                    if let Some((anim_center, anim_width, animating)) = prepared
                        && let Some(active_color) = capsule_color
                        && let Some(raw_active) = paint_bounds.active.get()
                    {
                        let active_visual =
                            visual_bounds_for_segment(raw_active, visual_height, target_height);
                        let (raw_left, raw_width) = if animating {
                            let width = px(anim_width);
                            let left = row_bounds.left() + px(anim_center) - width / 2.;
                            let clamp_bounds = paint_bounds
                                .indicator_span
                                .get()
                                .or_else(|| paint_bounds.track.get())
                                .unwrap_or(row_bounds);
                            let min_x = clamp_bounds.left().max(row_bounds.left());
                            let max_x = clamp_bounds.right().min(row_bounds.right());
                            clamp_sliding_span(left, width, min_x, max_x)
                        } else {
                            (active_visual.origin.x, active_visual.size.width)
                        };
                        let width = (raw_width - inset * 2.).max(px(0.));
                        let height = (active_visual.size.height - inset * 2.).max(px(0.));
                        if width > px(0.) && height > px(0.) {
                            let rect = Bounds::new(
                                point(raw_left + inset, active_visual.origin.y + inset),
                                size(width, height),
                            );
                            let [top_left, top_right, bottom_right, bottom_left] = capsule_shape
                                .radii(f32::from(width), f32::from(height), direction)
                                .map(px);
                            let mask = ContentMask { bounds: row_bounds };
                            window.with_content_mask(Some(mask), |window| {
                                window.paint_quad(quad(
                                    rect,
                                    Corners {
                                        top_left,
                                        top_right,
                                        bottom_left,
                                        bottom_right,
                                    },
                                    active_color,
                                    px(0.),
                                    gpui::transparent_black(),
                                    BorderStyle::Solid,
                                ));
                            });
                        }
                    }
                },
            )
            .absolute()
            .inset_0();
            row = row.child(indicator_layer);
        } else {
            indicator_visible.set(false);
            indicator_direction.set(direction);
            set_indicator_animating(&indicator_animating, false, window);
        }

        let mut set_index = 0usize;
        let mut hidden = Vec::new();
        for (index, item) in self.items.into_iter().enumerate() {
            let selected_state = item.selected(self.selection, &selected);
            let selection_role = selection_role_for(&item.behavior);
            let set_position = selection_role.map(|_| {
                set_index += 1;
                (set_index, set_size)
            });
            let action = item.activation(self.selection, &selected, self.on_change.clone());
            if index >= shown {
                hidden.push(item.render_overflow(selected_state, action, self.tone));
                continue;
            }
            let id = ElementId::from((self.id.clone(), item.id.clone()));
            let width = item_widths[index];
            let shape = segment_at(connected, index, count);
            let item_variant = item.variant.unwrap_or(self.appearance);
            let item_tone = item.tone.unwrap_or(self.tone);
            let is_grouped = matches!(item.behavior, ItemBehavior::Grouped(_));
            let fg_progress = (indicator_enabled && is_grouped && !item.disabled).then(|| {
                animate(
                    (id.clone(), "indicator-fg"),
                    f32::from(selected_state == Some(true)),
                    fg_motion,
                    window,
                    cx,
                )
                .clamp(0., 1.)
            });
            let mut item_style = item.style;
            apply_segment_indicator_style(
                &mut item_style,
                item_variant,
                item_tone,
                is_grouped,
                selected_state,
                indicator_enabled,
                use_unified_track,
                fg_progress,
                &theme,
            );
            let is_active_indicator_segment = active_selected_index == Some(index);
            let button = ButtonPart::new(id, item.label.clone(), width)
                .size(self.size)
                .shape(self.shape)
                .variant(item_variant)
                .tone(item_tone)
                .segment(shape)
                .disabled(item.disabled)
                .track_focus(&synced.handles[index])
                .tab_stop(tab_stop == Some(index))
                .selected(selected_state)
                .selection_role(selection_role)
                .set_position(set_position)
                .interaction_source(item.source.as_ref().unwrap_or(&synced.source))
                .when(indicator_enabled, |button| {
                    button.suppress_state_layer(indicator_animating.clone())
                })
                .when(is_active_indicator_segment, |button| {
                    button
                        .feedback_inset(inset)
                        .feedback_shape(Some(capsule_shape))
                })
                .when_some(action, |button, action| {
                    button.on_activate(move |window, cx| action(window, cx))
                });
            let part = div()
                .id((
                    ElementId::from((self.id.clone(), "group-item")),
                    item.id.clone(),
                ))
                .flex_none()
                .when_some(measured_bounds.clone(), |part, bounds_sink| {
                    let is_active = active_selected_index == Some(index);
                    part.relative().child(
                        gpui::canvas(
                            move |bounds, _, _| {
                                bounds_sink.record_segment(bounds, is_grouped, is_active)
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                })
                .child(item.render_member(
                    &self.id,
                    button,
                    self.shapes.for_segment(shape),
                    item_style,
                    self.show_selected_checkmark && connected && selected_state == Some(true),
                ));
            row = row.child(match item.vertical_alignment {
                Some(ButtonGroupVerticalAlignment::Top) => part.self_start(),
                Some(ButtonGroupVerticalAlignment::Center) => part.self_center(),
                Some(ButtonGroupVerticalAlignment::Bottom) => part.self_end(),
                None => part,
            });
        }
        if overflow {
            let segment = segment_at(connected, shown, count);
            row = row.child(build_overflow_trigger(
                OverflowMenuParams {
                    group_id: self.id.clone(),
                    hidden,
                    segment,
                    shapes: self.shapes.for_segment(segment),
                    size: self.size,
                    button_shape: self.shape,
                    appearance: self.appearance,
                    tone: self.tone,
                    use_unified_track,
                    overflow_width,
                    tab_stop: tab_stop == Some(shown),
                    menu_open: synced.menu_open,
                    overflow_focus: synced.overflow_focus,
                    overflow_label: self.overflow_label,
                    overflow_trigger: self.overflow_trigger.map(|(_, content)| content),
                    overflow_open: self.overflow_open,
                    on_overflow_open_change: self.on_overflow_open_change,
                    overflow_content: self.overflow_content,
                    measured_bounds,
                },
                window,
                cx,
            ));
        }
        let view = window.current_view();
        row.child(
            gpui::canvas(
                move |bounds, window, _| {
                    if record_measured_width(
                        &measure,
                        bounds.size.width,
                        rendered_dp,
                        available,
                        is_probe,
                        scale_factor,
                        viewport_width,
                    ) {
                        window.on_next_frame(move |_, cx| cx.notify(view));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}

fn should_request_hover_recovery_frame(slot: &Cell<bool>, animating: bool, visible: bool) -> bool {
    slot.replace(animating) && !animating && visible
}

fn set_indicator_animating(slot: &Cell<bool>, animating: bool, window: &mut Window) {
    if should_request_hover_recovery_frame(slot, animating, window.is_visible()) {
        window.request_animation_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_recovery_frame_fires_only_on_visible_true_to_false_edge() {
        let slot = Cell::new(false);
        assert!(!should_request_hover_recovery_frame(&slot, false, true));
        assert!(!should_request_hover_recovery_frame(&slot, true, true));
        assert!(slot.get());
        assert!(!should_request_hover_recovery_frame(&slot, true, true));
        assert!(should_request_hover_recovery_frame(&slot, false, true));
        assert!(!slot.get());
        assert!(!should_request_hover_recovery_frame(&slot, false, true));

        // Hidden window does not schedule an animation frame on settle.
        slot.set(true);
        assert!(!should_request_hover_recovery_frame(&slot, false, false));
        assert!(!slot.get());
    }
}
