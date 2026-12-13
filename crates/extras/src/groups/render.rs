use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui::{
    App, AppContext, Axis, BorderStyle, Bounds, ContentMask, Corners, ElementId, Entity,
    FocusHandle, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, point, prelude::FluentBuilder,
    px, quad, size,
};
use gpui_base::TestSupportExt as _;
use gpui_material_components::{
    ButtonColors, ButtonShape, ButtonVariant, ControlElevations, ControlShapes, ControlSize, Icon,
    IconName, LogicalEdges, Menu, MenuItem, SemanticTone,
    button_composition::{
        ButtonPart, Segment, group_icon_width, group_label_width, split_trailing_size,
    },
};
use gpui_material_foundation::{
    InteractionSource, animate, animate_with_status, color, current_material_strings,
    current_material_theme, elevation_shadow_pair, font_cache_revision, move_roving_focus,
};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, Density, Direction, Elevation, MaterialTheme, MotionKind,
    MotionSpec, MotionSpeed, Typography,
};

use super::{
    ButtonGroup, ButtonGroupItem, ButtonGroupRole, ButtonGroupSelection, ButtonGroupVariant,
    ButtonGroupVerticalAlignment, ButtonGroupWidth, ButtonSegmentStyle, Command, ItemBehavior,
    ItemContent, SelectionChange, ToggleChange,
    layout::{
        effective_expanded_ratio, nonnegative, pressed_widths, required_device_pixels,
        sanitize_scale_factor, snap_device_pixels, visible_count, weighted_widths,
    },
};
use crate::ContentArrangement;

struct LabelWidthEntry {
    label: SharedString,
    padding: Option<LogicalEdges>,
    leading_icon: bool,
    width: Pixels,
}

struct LabelWidthCache {
    size: ControlSize,
    density: Density,
    rem_size: Pixels,
    font_revision: u64,
    typography: Typography,
    entries: Vec<LabelWidthEntry>,
}

#[derive(Clone, Copy, Debug)]
struct LayoutMeasure {
    width: Option<Pixels>,
    known_space: Pixels,
    clamped_ceiling: Option<Pixels>,
    viewport_anchor: Pixels,
    constrained: bool,
    settling_after_clamp: bool,
}

impl LayoutMeasure {
    fn reset(viewport_width: Pixels) -> Self {
        Self {
            width: None,
            known_space: viewport_width,
            clamped_ceiling: None,
            viewport_anchor: viewport_width,
            constrained: false,
            settling_after_clamp: false,
        }
    }
}

struct ResolvedOverflow {
    measured: Option<Pixels>,
    available: Pixels,
    overflow_width: Pixels,
    shown: usize,
    overflow: bool,
    is_probe: bool,
}

fn resolve_overflow(
    measure: &Cell<LayoutMeasure>,
    preferred: &[Pixels],
    gap: Pixels,
    preferred_trigger: Pixels,
    viewport_width: Pixels,
    scale_factor: f32,
) -> ResolvedOverflow {
    let mut current = measure.get();
    let measured = current.width;
    let mut available = measured.unwrap_or(viewport_width);
    let mut overflow_width = preferred_trigger.min(available.max(px(1.)));
    let mut shown = visible_count(preferred, gap, overflow_width, available, scale_factor);
    let mut overflow = shown < preferred.len();
    let mut is_probe = false;

    if let Some(measured_width) = measured {
        if !overflow {
            if current.viewport_anchor != viewport_width
                || current.known_space != measured_width
                || current.constrained
                || current.clamped_ceiling.is_some()
            {
                current.viewport_anchor = viewport_width;
                current.known_space = measured_width;
                current.constrained = false;
                current.clamped_ceiling = None;
                measure.set(current);
            }
        } else if viewport_width < current.viewport_anchor {
            current.viewport_anchor = viewport_width;
            current.known_space = current.known_space.min(viewport_width).max(measured_width);
            measure.set(current);
        } else if viewport_width > current.viewport_anchor && !current.constrained {
            let collapsed_dp = required_device_pixels(
                &preferred[..shown],
                gap,
                Some(overflow_width),
                scale_factor,
            );
            let measured_dp = f32::from(measured_width) * sanitize_scale_factor(scale_factor);
            let shrink_wrapped = measured_dp <= collapsed_dp + 1.;
            if shrink_wrapped {
                let delta = viewport_width - current.viewport_anchor;
                let base = current.known_space.max(measured_width);
                let probe_available = (base + delta).min(viewport_width);
                let probe_overflow_width = preferred_trigger.min(probe_available.max(px(1.)));
                let probe_shown = visible_count(
                    preferred,
                    gap,
                    probe_overflow_width,
                    probe_available,
                    scale_factor,
                );
                if probe_shown > shown {
                    available = probe_available;
                    overflow_width = probe_overflow_width;
                    shown = probe_shown;
                    overflow = shown < preferred.len();
                    is_probe = true;
                    current.viewport_anchor = viewport_width;
                    measure.set(current);
                }
            } else {
                current.viewport_anchor = viewport_width;
                current.known_space = measured_width;
                measure.set(current);
            }
        }
    }

    ResolvedOverflow {
        measured: (!is_probe).then_some(measured).flatten(),
        available,
        overflow_width,
        shown,
        overflow,
        is_probe,
    }
}

fn record_measured_width(
    measure: &Cell<LayoutMeasure>,
    new_width: Pixels,
    rendered_dp: f32,
    available: Pixels,
    is_probe: bool,
    scale_factor: f32,
    viewport_width: Pixels,
) -> bool {
    let new_dp = f32::from(new_width) * sanitize_scale_factor(scale_factor);
    let mut state = measure.get();
    let prev_width = state.width;
    let was_clamped = new_dp + 0.5 < rendered_dp;

    if is_probe {
        if was_clamped {
            let ceiling_unchanged = state
                .clamped_ceiling
                .or(prev_width)
                .is_some_and(|prev| new_width <= prev + px(0.5));
            state.clamped_ceiling = Some(new_width);
            state.known_space = new_width;
            if ceiling_unchanged {
                state.constrained = true;
            }
            state.settling_after_clamp = true;
            state.viewport_anchor = viewport_width;
            state.width = Some(new_width);
            measure.set(state);
            return true;
        }
        state.clamped_ceiling = None;
        state.known_space = available.max(new_width);
        state.constrained = false;
        state.settling_after_clamp = false;
        state.viewport_anchor = viewport_width;
        state.width = Some(new_width);
        measure.set(state);
        return prev_width != Some(new_width);
    }

    if was_clamped {
        state.clamped_ceiling = Some(new_width);
        state.known_space = new_width;
        state.constrained = false;
        state.settling_after_clamp = true;
        state.viewport_anchor = viewport_width;
    } else if state.settling_after_clamp {
        state.settling_after_clamp = false;
    } else if prev_width.is_none() {
        state.known_space = available.max(new_width);
        state.viewport_anchor = viewport_width;
    } else if prev_width != Some(new_width) {
        state.clamped_ceiling = None;
        state.known_space = new_width;
        state.constrained = false;
        state.viewport_anchor = viewport_width;
    }
    state.width = Some(new_width);
    measure.set(state);
    prev_width != Some(new_width)
}

struct GroupState {
    measure: Rc<Cell<LayoutMeasure>>,
    last_preferred: RefCell<Vec<Pixels>>,
    last_gap: Cell<Pixels>,
    last_scale_factor: Cell<f32>,
    last_width_mode: Cell<ButtonGroupWidth>,
    indicator_visible: Rc<Cell<bool>>,
    indicator_direction: Rc<Cell<Direction>>,
    focus: HashMap<SharedString, FocusHandle>,
    scope: FocusHandle,
    overflow_focus: FocusHandle,
    overflow_open: Rc<Cell<bool>>,
    shown: Option<usize>,
    source: Entity<InteractionSource>,
    label_widths: RefCell<Option<LabelWidthCache>>,
}

#[derive(Default)]
struct MeasuredIndicatorBounds {
    track: Cell<Option<Bounds<Pixels>>>,
    active: Cell<Option<Bounds<Pixels>>>,
}

impl MeasuredIndicatorBounds {
    fn clear(&self) {
        self.track.set(None);
        self.active.set(None);
    }

    fn record_segment(&self, bounds: Bounds<Pixels>, is_active: bool) {
        let next = match self.track.get() {
            Some(existing) => existing.union(&bounds),
            None => bounds,
        };
        self.track.set(Some(next));
        if is_active {
            self.active.set(Some(bounds));
        }
    }
}

#[derive(Clone, Copy)]
struct UnifiedTrackStyle {
    color: Hsla,
    shape: CornerShape,
    elevation: f32,
    shadow: Hsla,
}

fn is_opaque_variant(variant: ButtonVariant) -> bool {
    matches!(
        variant,
        ButtonVariant::Filled | ButtonVariant::FilledTonal | ButtonVariant::Elevated
    )
}

fn control_size_height(size: ControlSize) -> f32 {
    match size {
        ControlSize::ExtraSmall => 32.,
        ControlSize::Small => 40.,
        ControlSize::Medium => 56.,
        ControlSize::Large => 96.,
        ControlSize::ExtraLarge => 136.,
    }
}

fn outer_corner_shape(shape: ButtonShape, size: ControlSize) -> CornerShape {
    match shape {
        ButtonShape::Round => CornerRole::Full.shape(),
        ButtonShape::Square => match size {
            ControlSize::ExtraSmall | ControlSize::Small => CornerRole::Medium.shape(),
            ControlSize::Medium => CornerRole::Large.shape(),
            ControlSize::Large | ControlSize::ExtraLarge => CornerRole::ExtraLarge.shape(),
        },
    }
}

fn resting_track_color(
    variant: ButtonVariant,
    tone: SemanticTone,
    theme: &MaterialTheme,
) -> Option<Hsla> {
    let role = match variant {
        ButtonVariant::Filled => ColorRole::SurfaceContainer,
        ButtonVariant::FilledTonal => tone
            .roles()
            .map_or(ColorRole::SecondaryContainer, |(_, _, container, _)| {
                container
            }),
        ButtonVariant::Elevated => ColorRole::SurfaceContainerLow,
        ButtonVariant::Outlined | ButtonVariant::Text => return None,
    };
    Some(color(theme.colors.color(role)))
}

fn default_indicator_color(
    variant: ButtonVariant,
    tone: SemanticTone,
    theme: &MaterialTheme,
) -> Hsla {
    let role = if let Some((role, _, container, _)) = tone.roles() {
        match variant {
            ButtonVariant::Text => container,
            ButtonVariant::Filled
            | ButtonVariant::FilledTonal
            | ButtonVariant::Elevated
            | ButtonVariant::Outlined => role,
        }
    } else {
        match variant {
            ButtonVariant::Text => ColorRole::SecondaryContainer,
            ButtonVariant::Filled | ButtonVariant::Elevated => ColorRole::Primary,
            ButtonVariant::FilledTonal => ColorRole::Secondary,
            ButtonVariant::Outlined => ColorRole::InverseSurface,
        }
    };
    color(theme.colors.color(role))
}

fn default_text_checked_content(tone: SemanticTone, theme: &MaterialTheme) -> Hsla {
    let role = tone.roles().map_or(
        ColorRole::OnSecondaryContainer,
        |(_, _, _, on_container)| on_container,
    );
    color(theme.colors.color(role))
}

fn visual_bounds_for_segment(
    seg_bounds: Bounds<Pixels>,
    visual_height: Pixels,
    target_height: Pixels,
) -> Bounds<Pixels> {
    let height = if seg_bounds.size.height > target_height + px(0.5) {
        seg_bounds.size.height
    } else {
        visual_height.min(seg_bounds.size.height)
    };
    let top = seg_bounds.center().y - height / 2.;
    Bounds::new(
        point(seg_bounds.origin.x, top),
        size(seg_bounds.size.width, height),
    )
}

fn analytical_segment_x_and_width(
    row_bounds: Bounds<Pixels>,
    widths: &[Pixels],
    index: usize,
    gap: Pixels,
    alignment: ContentArrangement,
    direction: Direction,
    scale_factor: f32,
) -> (f32, f32) {
    let scale = sanitize_scale_factor(scale_factor);
    let snapped_widths: Vec<f32> = widths
        .iter()
        .map(|&width| snap_device_pixels(width, scale) / scale)
        .collect();
    let snapped_gap = snap_device_pixels(gap, scale) / scale;
    let n = snapped_widths.len();
    let total_w: f32 = snapped_widths.iter().sum();
    let base_gaps = snapped_gap * n.saturating_sub(1) as f32;
    let row_w = f32::from(row_bounds.size.width);
    let spare = (row_w - total_w - base_gaps).max(0.);
    let (leading_pad, step_gap) = match alignment {
        ContentArrangement::Start => (0., snapped_gap),
        ContentArrangement::Center => (spare / 2., snapped_gap),
        ContentArrangement::End => (spare, snapped_gap),
        ContentArrangement::SpaceBetween => (
            0.,
            if n > 1 {
                snapped_gap + spare / (n - 1) as f32
            } else {
                snapped_gap
            },
        ),
        ContentArrangement::SpaceAround => {
            let each = if n > 0 { spare / n as f32 } else { 0. };
            (each / 2., snapped_gap + each)
        }
        ContentArrangement::SpaceEvenly => {
            let each = spare / (n + 1) as f32;
            (each, snapped_gap + each)
        }
    };
    let offset_from_start: f32 =
        leading_pad + snapped_widths[..index].iter().sum::<f32>() + step_gap * index as f32;
    let seg_w = snapped_widths[index];
    let center_rel = match direction {
        Direction::Ltr => offset_from_start + seg_w / 2.,
        Direction::Rtl => row_w - offset_from_start - seg_w / 2.,
    };
    (center_rel, seg_w)
}

struct SyncedGroupState {
    handles: Vec<FocusHandle>,
    scope: FocusHandle,
    overflow_focus: FocusHandle,
    menu_open: Rc<Cell<bool>>,
    previous_visible: Option<usize>,
    source: Entity<InteractionSource>,
}

impl ButtonGroupItem {
    #[allow(clippy::too_many_arguments)]
    fn preferred_width(
        &self,
        index: usize,
        size: ControlSize,
        minimum: Pixels,
        show_checkmark: bool,
        cache: &mut LabelWidthCache,
        window: &Window,
        cx: &App,
    ) -> Pixels {
        if self.weight > 0. {
            return minimum;
        }
        let width = match self.content {
            ItemContent::Label | ItemContent::LeadingIcon(_) => {
                let leading_icon =
                    matches!(self.content, ItemContent::LeadingIcon(_)) || show_checkmark;
                let cached = cache
                    .entries
                    .get(index)
                    .filter(|entry| {
                        entry.label == self.label
                            && entry.padding == self.style.padding
                            && entry.leading_icon == leading_icon
                    })
                    .or_else(|| {
                        cache.entries.iter().find(|entry| {
                            entry.label == self.label
                                && entry.padding == self.style.padding
                                && entry.leading_icon == leading_icon
                        })
                    })
                    .map(|entry| entry.width);
                if let Some(width) = cached {
                    width
                } else {
                    let width = group_label_width(
                        size,
                        self.label.clone(),
                        self.style.padding,
                        leading_icon,
                        window,
                        cx,
                    );
                    cache.entries.push(LabelWidthEntry {
                        label: self.label.clone(),
                        padding: self.style.padding,
                        leading_icon,
                        width,
                    });
                    width
                }
            }
            ItemContent::Icon(_) => group_icon_width(size, self.icon_width, self.style.padding),
            ItemContent::Custom(width, _) => nonnegative(width).unwrap_or(minimum),
        };
        width.max(minimum)
    }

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

    fn render_overflow(
        self,
        selected: Option<bool>,
        command: Option<Command>,
        group_tone: SemanticTone,
    ) -> MenuItem {
        let mut entry = MenuItem::new(self.id, self.label.clone())
            .disabled(self.disabled)
            .tone(self.tone.unwrap_or(group_tone));
        if let Some(checked) = selected {
            entry = entry.checked(checked);
        }
        if let ItemContent::LeadingIcon(icon) | ItemContent::Icon(icon) = self.content {
            entry = entry.leading(move || icon());
        }
        if let Some(content) = self.overflow_content {
            entry = entry.content(move || content());
        }
        if let Some(command) = command {
            entry = entry.on_activate(move |window, cx| command(window, cx));
        }
        entry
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
fn reconcile_overflow_focus(
    shown: usize,
    overflow: bool,
    synced: &SyncedGroupState,
    focus: &[(FocusHandle, bool)],
    on_overflow_open_change: &Option<ToggleChange>,
    window: &mut Window,
    cx: &mut App,
) {
    if overflow {
        if let Some(displaced) = synced.handles[shown..]
            .iter()
            .find(|handle| handle.is_focused(window))
        {
            move_focus_after_layout(displaced.clone(), synced.overflow_focus.clone(), window);
        }
    } else if let Some(previous) = synced.previous_visible {
        let was_open = synced.menu_open.replace(false);
        if (synced.overflow_focus.is_focused(window)
            || was_open && synced.scope.contains_focused(window, cx))
            && let Some(replacement) = focus
                .iter()
                .skip(previous)
                .chain(focus)
                .find(|(_, enabled)| *enabled)
            && let Some(displaced) = window.focused(cx)
        {
            move_focus_after_layout(displaced, replacement.0.clone(), window);
        }
        if was_open && let Some(on_change) = on_overflow_open_change.clone() {
            window.defer(cx, move |window, cx| on_change(false, window, cx));
        }
    }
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
        let (measure, indicator_visible, indicator_direction) = {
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
                    matches!(item.behavior, ItemBehavior::Grouped(_))
                        && selected.first().is_some_and(|id| id == &item.id)
                })
            })
            .flatten();
        let use_unified_track =
            indicator_enabled && connected && is_opaque_variant(self.appearance);
        let measured_bounds =
            indicator_enabled.then(|| Rc::new(MeasuredIndicatorBounds::default()));
        let text_checked_contents: Vec<Option<Hsla>> = if indicator_enabled {
            let theme = current_material_theme(window, cx);
            self.items[..shown]
                .iter()
                .map(|item| {
                    let item_variant = item.variant.unwrap_or(self.appearance);
                    (item_variant == ButtonVariant::Text
                        && matches!(item.behavior, ItemBehavior::Grouped(_))
                        && item.style.colors.checked_content.is_none())
                    .then(|| default_text_checked_content(item.tone.unwrap_or(self.tone), &theme))
                })
                .collect()
        } else {
            Vec::new()
        };

        if let Some(measured_bounds) = &measured_bounds {
            let theme = current_material_theme(window, cx);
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
            let indicator_layer = gpui::canvas(
                move |row_bounds, window, cx| {
                    prepaint_bounds.clear();
                    let Some(active_index) = active_selected_index else {
                        indicator_visible.set(false);
                        indicator_direction.set(direction);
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
                    Some((
                        center_sample.value,
                        width_sample.value.max(0.),
                        center_sample.is_running() || width_sample.is_running(),
                    ))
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
                            (left, width)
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
            let mut item_style = item.style;
            if indicator_enabled {
                if use_unified_track && is_opaque_variant(item_variant) {
                    if item_style.colors.container.is_none() {
                        item_style.colors.container = Some(gpui::transparent_black());
                    }
                    if item_variant == ButtonVariant::Elevated
                        && item_style.elevations.resting.is_none()
                    {
                        item_style.elevations.resting = Some(Elevation::Level0);
                    }
                }
                if matches!(item.behavior, ItemBehavior::Grouped(_)) {
                    item_style.colors.checked_container = Some(gpui::transparent_black());
                    if let Some(checked_content) =
                        text_checked_contents.get(index).copied().flatten()
                    {
                        item_style.colors.checked_content = Some(checked_content);
                    }
                }
            }
            let button = ButtonPart::new(id, item.label.clone(), width)
                .size(self.size)
                .shape(self.shape)
                .variant(item_variant)
                .tone(item.tone.unwrap_or(self.tone))
                .segment(shape)
                .disabled(item.disabled)
                .track_focus(&synced.handles[index])
                .tab_stop(tab_stop == Some(index))
                .selected(selected_state)
                .selection_role(selection_role)
                .set_position(set_position)
                .interaction_source(item.source.as_ref().unwrap_or(&synced.source))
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
                            move |bounds, _, _| bounds_sink.record_segment(bounds, is_active),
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
            let trigger_id = ElementId::from((self.id.clone(), "overflow"));
            let shape = segment_at(connected, shown, count);
            let shapes = self.shapes.for_segment(shape);
            let content = self.overflow_trigger.map(|(_, content)| content);
            let menu_open = synced.menu_open;
            let overflow_focus = synced.overflow_focus;
            let overflow_label = self.overflow_label.unwrap_or_else(|| {
                SharedString::from(current_material_strings(window, cx).more_actions.clone())
            });
            let menu_label = overflow_label.clone();
            let menu = Menu::composed(
                (self.id.clone(), "overflow-menu"),
                hidden,
                move |open, toggle| {
                    menu_open.set(open);
                    let return_focus = overflow_focus.clone();
                    let button = ButtonPart::new(trigger_id, overflow_label, overflow_width)
                        .size(self.size)
                        .shape(self.shape)
                        .variant(self.appearance)
                        .tone(self.tone)
                        .segment(shape)
                        .shapes(shapes)
                        .when(use_unified_track, |button| {
                            button
                                .colors(ButtonColors {
                                    container: Some(gpui::transparent_black()),
                                    ..Default::default()
                                })
                                .when(self.appearance == ButtonVariant::Elevated, |button| {
                                    button.elevations(ControlElevations {
                                        resting: Some(Elevation::Level0),
                                        ..Default::default()
                                    })
                                })
                        })
                        .track_focus(&overflow_focus)
                        .tab_stop(tab_stop == Some(shown))
                        .on_accessible_activate(move |window, cx| {
                            return_focus.focus(window, cx);
                            toggle(window, cx);
                        });
                    match content {
                        Some(content) => button.content(content(open)),
                        None => button.icon(Icon::new(IconName::ArrowDropDown)),
                    }
                    .into_any_element()
                },
            )
            .accessible_label(menu_label)
            .when_some(self.overflow_open, Menu::open)
            .when_some(self.on_overflow_open_change, |menu, change| {
                menu.on_open_change(move |open, window, cx| change(open, window, cx))
            })
            .when_some(self.overflow_content, |menu, content| {
                menu.content(move || content())
            });
            if let Some(bounds_sink) = measured_bounds.filter(|_| use_unified_track) {
                row = row.child(
                    div()
                        .relative()
                        .flex_none()
                        .child(
                            gpui::canvas(
                                move |bounds, _, _| bounds_sink.record_segment(bounds, false),
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(menu),
                );
            } else {
                row = row.child(menu);
            }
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

fn move_focus_after_layout(from: FocusHandle, to: FocusHandle, window: &Window) {
    window.on_next_frame(move |window, cx| {
        if window.focused(cx).is_none() || from.is_focused(window) {
            to.focus(window, cx);
        }
    });
}
