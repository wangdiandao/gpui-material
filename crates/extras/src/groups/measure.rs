use std::cell::Cell;

use gpui::{App, Bounds, Hsla, Pixels, SharedString, Window, point, px, size};
use gpui_material_components::{
    ButtonShape, ButtonVariant, ControlElevations, ControlSize, LogicalEdges, SemanticTone,
    button_composition::{foreground_role, group_icon_width, group_label_width},
};
use gpui_material_foundation::{color, mix_color};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, Density, Direction, Elevation, MaterialTheme, Typography,
};

use super::{
    ButtonGroupItem, ButtonSegmentStyle, ItemContent,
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
    pub(super) indicator_span: Cell<Option<Bounds<Pixels>>>,
    pub(super) active: Cell<Option<Bounds<Pixels>>>,
}

impl MeasuredIndicatorBounds {
    pub(super) fn clear(&self) {
        self.track.set(None);
        self.indicator_span.set(None);
        self.active.set(None);
    }

    pub(super) fn record_segment(&self, bounds: Bounds<Pixels>, is_grouped: bool, is_active: bool) {
        let next = match self.track.get() {
            Some(existing) => existing.union(&bounds),
            None => bounds,
        };
        self.track.set(Some(next));
        if is_grouped {
            let next_span = match self.indicator_span.get() {
                Some(existing) => existing.union(&bounds),
                None => bounds,
            };
            self.indicator_span.set(Some(next_span));
        }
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

pub(super) fn is_transparent_color(fill: Hsla) -> bool {
    !fill.a.is_finite() || fill.a <= 0.
}

/// Suppresses default hover/press/focus/drag/resting elevation levels on segments whose container
/// surface is transparent while preserving any explicit caller elevation overrides.
pub(super) fn suppress_unset_elevations(elevations: &mut ControlElevations) {
    elevations.resting.get_or_insert(Elevation::Level0);
    elevations.hovered.get_or_insert(Elevation::Level0);
    elevations.focused.get_or_insert(Elevation::Level0);
    elevations.pressed.get_or_insert(Elevation::Level0);
    elevations.dragged.get_or_insert(Elevation::Level0);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_segment_indicator_style(
    item_style: &mut ButtonSegmentStyle,
    item_variant: ButtonVariant,
    item_tone: SemanticTone,
    is_grouped: bool,
    selected_state: Option<bool>,
    indicator_enabled: bool,
    use_unified_track: bool,
    fg_progress: Option<f32>,
    theme: &MaterialTheme,
) {
    if indicator_enabled {
        if use_unified_track
            && is_opaque_variant(item_variant)
            && item_style.colors.container.is_none()
        {
            item_style.colors.container = Some(gpui::transparent_black());
        }
        if is_grouped {
            item_style.colors.checked_container = Some(gpui::transparent_black());
            if let Some(progress) = fg_progress {
                let unselected_fg = item_style.colors.content.unwrap_or_else(|| {
                    default_segment_foreground(item_variant, false, item_tone, theme)
                });
                let selected_fg = item_style.colors.checked_content.unwrap_or_else(|| {
                    default_segment_foreground(item_variant, true, item_tone, theme)
                });
                let blended = mix_color(unselected_fg, selected_fg, progress);
                item_style.colors.content = Some(blended);
                item_style.colors.checked_content = Some(blended);
            }
        }
    }
    let active_container_transparent = match selected_state {
        Some(true) => item_style
            .colors
            .checked_container
            .is_some_and(is_transparent_color),
        _ => item_style
            .colors
            .container
            .is_some_and(is_transparent_color),
    };
    if active_container_transparent {
        suppress_unset_elevations(&mut item_style.elevations);
    }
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

pub(super) fn default_segment_foreground(
    variant: ButtonVariant,
    selected: bool,
    tone: SemanticTone,
    theme: &MaterialTheme,
) -> Hsla {
    let role = if variant == ButtonVariant::Text && selected {
        tone.roles().map_or(
            ColorRole::OnSecondaryContainer,
            |(_, _, _, on_container)| on_container,
        )
    } else {
        foreground_role(variant, Some(selected), tone)
    };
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

#[cfg(test)]
mod tests {
    use gpui::hsla;
    use gpui_material_components::ButtonColors;
    use gpui_material_theme::Appearance;

    use super::*;

    #[test]
    fn suppress_unset_elevations_fills_all_active_states_and_preserves_overrides() {
        let mut default = ControlElevations::default();
        suppress_unset_elevations(&mut default);
        assert_eq!(default.resting, Some(Elevation::Level0));
        assert_eq!(default.hovered, Some(Elevation::Level0));
        assert_eq!(default.focused, Some(Elevation::Level0));
        assert_eq!(default.pressed, Some(Elevation::Level0));
        assert_eq!(default.dragged, Some(Elevation::Level0));
        assert_eq!(default.disabled, None);

        let mut custom = ControlElevations {
            resting: Some(Elevation::Level2),
            hovered: None,
            focused: Some(Elevation::Level1),
            pressed: None,
            dragged: Some(Elevation::Level4),
            disabled: Some(Elevation::Level0),
        };
        suppress_unset_elevations(&mut custom);
        assert_eq!(custom.resting, Some(Elevation::Level2));
        assert_eq!(custom.hovered, Some(Elevation::Level0));
        assert_eq!(custom.focused, Some(Elevation::Level1));
        assert_eq!(custom.pressed, Some(Elevation::Level0));
        assert_eq!(custom.dragged, Some(Elevation::Level4));
        assert_eq!(custom.disabled, Some(Elevation::Level0));
    }

    #[test]
    fn apply_segment_indicator_style_suppresses_elevations_for_transparent_containers() {
        let theme = MaterialTheme::baseline(Appearance::Light);

        // Connected unified track suppresses elevations for all opaque variants (grouped & action).
        for variant in [
            ButtonVariant::Filled,
            ButtonVariant::FilledTonal,
            ButtonVariant::Elevated,
        ] {
            for (is_grouped, selected_state) in
                [(true, Some(false)), (true, Some(true)), (false, None)]
            {
                let mut style = ButtonSegmentStyle::default();
                apply_segment_indicator_style(
                    &mut style,
                    variant,
                    SemanticTone::Default,
                    is_grouped,
                    selected_state,
                    true,
                    true,
                    is_grouped.then_some(if selected_state == Some(true) {
                        1.0
                    } else {
                        0.0
                    }),
                    &theme,
                );
                assert_eq!(style.colors.container, Some(gpui::transparent_black()));
                if is_grouped {
                    assert_eq!(
                        style.colors.checked_container,
                        Some(gpui::transparent_black())
                    );
                }
                assert_eq!(style.elevations.resting, Some(Elevation::Level0));
                assert_eq!(style.elevations.hovered, Some(Elevation::Level0));
                assert_eq!(style.elevations.focused, Some(Elevation::Level0));
                assert_eq!(style.elevations.pressed, Some(Elevation::Level0));
                assert_eq!(style.elevations.dragged, Some(Elevation::Level0));
            }
        }

        // Standard mode: only selected segment clears checked_container and suppresses elevations.
        let mut std_selected = ButtonSegmentStyle::default();
        apply_segment_indicator_style(
            &mut std_selected,
            ButtonVariant::Elevated,
            SemanticTone::Default,
            true,
            Some(true),
            true,
            false,
            Some(1.0),
            &theme,
        );
        assert_eq!(
            std_selected.colors.checked_container,
            Some(gpui::transparent_black())
        );
        assert_eq!(std_selected.elevations.resting, Some(Elevation::Level0));
        assert_eq!(std_selected.elevations.hovered, Some(Elevation::Level0));

        let mut std_unselected = ButtonSegmentStyle::default();
        apply_segment_indicator_style(
            &mut std_unselected,
            ButtonVariant::Elevated,
            SemanticTone::Default,
            true,
            Some(false),
            true,
            false,
            Some(0.0),
            &theme,
        );
        assert_eq!(std_unselected.colors.container, None);
        assert_eq!(std_unselected.elevations, ControlElevations::default());

        // Caller opaque container override on unified track keeps elevations while unselected.
        let opaque = hsla(0.3, 0.7, 0.5, 1.0);
        let mut custom_opaque = ButtonSegmentStyle {
            colors: ButtonColors {
                container: Some(opaque),
                ..Default::default()
            },
            ..Default::default()
        };
        apply_segment_indicator_style(
            &mut custom_opaque,
            ButtonVariant::Elevated,
            SemanticTone::Default,
            true,
            Some(false),
            true,
            true,
            Some(0.0),
            &theme,
        );
        assert_eq!(custom_opaque.colors.container, Some(opaque));
        assert_eq!(custom_opaque.elevations, ControlElevations::default());

        // Caller explicit elevation override is preserved even when container is transparent.
        let mut explicit_elev = ButtonSegmentStyle {
            elevations: ControlElevations {
                hovered: Some(Elevation::Level3),
                ..Default::default()
            },
            ..Default::default()
        };
        apply_segment_indicator_style(
            &mut explicit_elev,
            ButtonVariant::Filled,
            SemanticTone::Default,
            true,
            Some(false),
            true,
            true,
            Some(0.0),
            &theme,
        );
        assert_eq!(explicit_elev.elevations.hovered, Some(Elevation::Level3));
        assert_eq!(explicit_elev.elevations.resting, Some(Elevation::Level0));
        assert_eq!(explicit_elev.elevations.pressed, Some(Elevation::Level0));
    }

    #[test]
    fn apply_segment_indicator_style_crossfades_foreground_and_respects_overrides() {
        let theme = MaterialTheme::baseline(Appearance::Light);

        // Filled default tone crossfades OnSurfaceVariant -> OnPrimary.
        let unselected = color(theme.colors.color(ColorRole::OnSurfaceVariant));
        let selected = color(theme.colors.color(ColorRole::OnPrimary));
        let mut mid = ButtonSegmentStyle::default();
        apply_segment_indicator_style(
            &mut mid,
            ButtonVariant::Filled,
            SemanticTone::Default,
            true,
            Some(true),
            true,
            true,
            Some(0.5),
            &theme,
        );
        let expected_mid = mix_color(unselected, selected, 0.5);
        assert_eq!(mid.colors.content, Some(expected_mid));
        assert_eq!(mid.colors.checked_content, Some(expected_mid));

        // Text variant with Danger tone crossfades Error -> OnErrorContainer.
        let danger_off = color(theme.colors.color(ColorRole::Error));
        let danger_on = color(theme.colors.color(ColorRole::OnErrorContainer));
        let mut text_mid = ButtonSegmentStyle::default();
        apply_segment_indicator_style(
            &mut text_mid,
            ButtonVariant::Text,
            SemanticTone::Danger,
            true,
            Some(false),
            true,
            false,
            Some(0.25),
            &theme,
        );
        assert_eq!(
            text_mid.colors.content,
            Some(mix_color(danger_off, danger_on, 0.25))
        );

        // Caller content & checked_content overrides are respected; disabled_content is preserved.
        let custom_off = hsla(0.1, 0.8, 0.4, 1.0);
        let custom_on = hsla(0.6, 0.8, 0.6, 1.0);
        let custom_disabled = hsla(0.0, 0.0, 0.5, 0.5);
        let mut custom = ButtonSegmentStyle {
            colors: ButtonColors {
                content: Some(custom_off),
                checked_content: Some(custom_on),
                disabled_content: Some(custom_disabled),
                ..Default::default()
            },
            ..Default::default()
        };
        apply_segment_indicator_style(
            &mut custom,
            ButtonVariant::Filled,
            SemanticTone::Default,
            true,
            Some(true),
            true,
            true,
            Some(0.5),
            &theme,
        );
        assert_eq!(
            custom.colors.content,
            Some(mix_color(custom_off, custom_on, 0.5))
        );
        assert_eq!(custom.colors.disabled_content, Some(custom_disabled));

        // Disabled item (`fg_progress == None`) does not overwrite caller colors.
        let mut disabled = ButtonSegmentStyle {
            colors: ButtonColors {
                disabled_content: Some(custom_disabled),
                ..Default::default()
            },
            ..Default::default()
        };
        apply_segment_indicator_style(
            &mut disabled,
            ButtonVariant::Filled,
            SemanticTone::Default,
            true,
            Some(true),
            true,
            true,
            None,
            &theme,
        );
        assert_eq!(disabled.colors.content, None);
        assert_eq!(disabled.colors.checked_content, None);
        assert_eq!(disabled.colors.disabled_content, Some(custom_disabled));
    }
}
