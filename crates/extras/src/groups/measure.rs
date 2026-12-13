use std::cell::Cell;

use gpui::{App, Bounds, Hsla, Pixels, SharedString, Window, point, px, size};
use gpui_material_components::{
    ButtonShape, ButtonVariant, ControlSize, LogicalEdges, SemanticTone,
    button_composition::{group_icon_width, group_label_width},
};
use gpui_material_foundation::color;
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, Density, Direction, MaterialTheme, Typography,
};

use super::{
    ButtonGroupItem, ItemContent,
    layout::{nonnegative, sanitize_scale_factor, snap_device_pixels},
};
use crate::ContentArrangement;

pub(super) struct LabelWidthEntry {
    pub(super) label: SharedString,
    pub(super) padding: Option<LogicalEdges>,
    pub(super) leading_icon: bool,
    pub(super) width: Pixels,
}

pub(super) struct LabelWidthCache {
    pub(super) size: ControlSize,
    pub(super) density: Density,
    pub(super) rem_size: Pixels,
    pub(super) font_revision: u64,
    pub(super) typography: Typography,
    pub(super) entries: Vec<LabelWidthEntry>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct LayoutMeasure {
    pub(super) width: Option<Pixels>,
    pub(super) known_space: Pixels,
    pub(super) clamped_ceiling: Option<Pixels>,
    pub(super) viewport_anchor: Pixels,
    pub(super) constrained: bool,
    pub(super) settling_after_clamp: bool,
}

impl LayoutMeasure {
    pub(super) fn reset(viewport_width: Pixels) -> Self {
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

pub(super) fn record_measured_width(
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

#[derive(Default)]
pub(super) struct MeasuredIndicatorBounds {
    pub(super) track: Cell<Option<Bounds<Pixels>>>,
    pub(super) active: Cell<Option<Bounds<Pixels>>>,
}

impl MeasuredIndicatorBounds {
    pub(super) fn clear(&self) {
        self.track.set(None);
        self.active.set(None);
    }

    pub(super) fn record_segment(&self, bounds: Bounds<Pixels>, is_active: bool) {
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
pub(super) struct UnifiedTrackStyle {
    pub(super) color: Hsla,
    pub(super) shape: CornerShape,
    pub(super) elevation: f32,
    pub(super) shadow: Hsla,
}

pub(super) fn is_opaque_variant(variant: ButtonVariant) -> bool {
    matches!(
        variant,
        ButtonVariant::Filled | ButtonVariant::FilledTonal | ButtonVariant::Elevated
    )
}

pub(super) fn control_size_height(size: ControlSize) -> f32 {
    match size {
        ControlSize::ExtraSmall => 32.,
        ControlSize::Small => 40.,
        ControlSize::Medium => 56.,
        ControlSize::Large => 96.,
        ControlSize::ExtraLarge => 136.,
    }
}

pub(super) fn outer_corner_shape(shape: ButtonShape, size: ControlSize) -> CornerShape {
    match shape {
        ButtonShape::Round => CornerRole::Full.shape(),
        ButtonShape::Square => match size {
            ControlSize::ExtraSmall | ControlSize::Small => CornerRole::Medium.shape(),
            ControlSize::Medium => CornerRole::Large.shape(),
            ControlSize::Large | ControlSize::ExtraLarge => CornerRole::ExtraLarge.shape(),
        },
    }
}

pub(super) fn resting_track_color(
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

pub(super) fn default_indicator_color(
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

pub(super) fn default_text_checked_content(tone: SemanticTone, theme: &MaterialTheme) -> Hsla {
    let role = tone.roles().map_or(
        ColorRole::OnSecondaryContainer,
        |(_, _, _, on_container)| on_container,
    );
    color(theme.colors.color(role))
}

pub(super) fn visual_bounds_for_segment(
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

pub(super) fn analytical_segment_x_and_width(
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

impl ButtonGroupItem {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn preferred_width(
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
}
