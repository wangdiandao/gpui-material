use gpui::{Pixels, px};

use super::ButtonGroupVariant;

pub(super) fn nonnegative(value: Pixels) -> Option<Pixels> {
    (f32::from(value).is_finite() && value >= px(0.)).then_some(value)
}

pub(super) fn effective_expanded_ratio(variant: ButtonGroupVariant, ratio: f32) -> f32 {
    match variant {
        ButtonGroupVariant::Standard if ratio.is_finite() && ratio > 0. => ratio,
        ButtonGroupVariant::Standard | ButtonGroupVariant::Connected => 0.,
    }
}

pub(super) fn sanitize_scale_factor(scale_factor: f32) -> f32 {
    if scale_factor.is_finite() && scale_factor > 0. {
        scale_factor
    } else {
        1.
    }
}

/// Matches GPUI's pre-layout device-pixel snapping (`round_half_toward_zero(logical * scale)`).
pub(super) fn snap_device_pixels(length: Pixels, scale_factor: f32) -> f32 {
    let scale = sanitize_scale_factor(scale_factor);
    let value = f32::from(length).max(0.) * scale;
    (value - 0.5).ceil().max(0.)
}

pub(super) fn required_device_pixels(
    widths: &[Pixels],
    gap: Pixels,
    overflow: Option<Pixels>,
    scale_factor: f32,
) -> f32 {
    let scale = sanitize_scale_factor(scale_factor);
    let gap_dp = snap_device_pixels(gap, scale);
    let items_dp: f32 = widths
        .iter()
        .map(|&width| snap_device_pixels(width, scale))
        .sum();
    match overflow {
        Some(trigger) => {
            items_dp + gap_dp * widths.len() as f32 + snap_device_pixels(trigger, scale)
        }
        None => items_dp + gap_dp * widths.len().saturating_sub(1) as f32,
    }
}

pub(super) fn visible_count(
    widths: &[Pixels],
    gap: Pixels,
    overflow: Pixels,
    available: Pixels,
    scale_factor: f32,
) -> usize {
    const FLOAT_EPSILON_DP: f32 = 1e-2;
    let scale = sanitize_scale_factor(scale_factor);
    let gap_dp = snap_device_pixels(gap, scale);
    let available_dp = f32::from(available) * scale + FLOAT_EPSILON_DP;
    let required_dp = required_device_pixels(widths, gap, None, scale);
    if required_dp <= available_dp {
        return widths.len();
    }
    let mut remaining_dp = available_dp - snap_device_pixels(overflow, scale);
    widths
        .iter()
        .take_while(|&&width| {
            remaining_dp -= snap_device_pixels(width, scale) + gap_dp;
            remaining_dp >= 0.
        })
        .count()
}

pub(super) fn weighted_widths(base: &[Pixels], weights: &[f32], available: Pixels) -> Vec<Pixels> {
    let total_weight = weights.iter().map(|&weight| f64::from(weight)).sum::<f64>();
    if total_weight == 0. {
        return base.to_vec();
    }
    let spare = (available - base.iter().copied().sum::<Pixels>()).max(px(0.));
    base.iter()
        .zip(weights)
        .map(|(&width, &weight)| width + spare * (f64::from(weight) / total_weight) as f32)
        .collect()
}

pub(super) fn pressed_widths(
    widths: &[Pixels],
    limits: &[Option<Pixels>],
    active: Option<usize>,
    ratio: f32,
) -> Vec<Pixels> {
    let mut resolved = widths.to_vec();
    if !ratio.is_finite() || ratio <= 0. {
        return resolved;
    }
    let Some(active) = active.filter(|&index| index < widths.len()) else {
        return resolved;
    };
    let neighbors = active
        .checked_sub(1)
        .into_iter()
        .chain((active + 1 < widths.len()).then_some(active + 1));
    let count = neighbors.clone().count().max(1) as f32;
    let requested = widths[active] * (ratio / count);
    for index in neighbors {
        let available = (widths[index] - px(24.)).max(px(0.));
        let contribution =
            requested.min(limits[index].map_or(available, |limit| limit.min(available)));
        resolved[index] -= contribution;
        resolved[active] += contribution;
    }
    resolved
}

#[cfg(test)]
mod tests {
    use gpui::SharedString;

    use super::*;
    use crate::groups::ButtonGroupSelection;

    #[test]
    fn required_selection_preserves_last_choice_and_single_mode_replaces_it() {
        let a = SharedString::from("a");
        let b = SharedString::from("b");
        for mode in [
            ButtonGroupSelection::SingleRequired,
            ButtonGroupSelection::MultipleRequired,
        ] {
            assert_eq!(mode.next(std::slice::from_ref(&a), &a), None);
        }
        assert_eq!(
            ButtonGroupSelection::SingleRequired.next(std::slice::from_ref(&a), &b),
            Some(vec![b.clone()])
        );
        assert_eq!(
            ButtonGroupSelection::MultipleRequired.next(std::slice::from_ref(&a), &b),
            Some(vec![a, b])
        );
    }

    #[test]
    fn overflow_reserves_the_trigger_and_press_preserves_total_width() {
        let widths = [px(60.), px(90.), px(80.)];
        assert_eq!(visible_count(&widths, px(2.), px(48.), px(234.), 1.), 3);
        assert_eq!(visible_count(&widths, px(2.), px(48.), px(233.), 1.), 2);
        assert_eq!(visible_count(&widths, px(2.), px(48.), px(202.), 1.), 2);
        assert_eq!(visible_count(&widths, px(2.), px(48.), px(201.), 1.), 1);
        assert_eq!(visible_count(&widths, px(2.), px(48.), px(30.), 1.), 0);
        let adjusted = pressed_widths(&widths, &[None; 3], Some(1), 0.15);
        assert_eq!(
            adjusted.iter().copied().sum::<Pixels>(),
            widths.iter().copied().sum::<Pixels>()
        );
        assert!(adjusted[1] > widths[1]);
        assert!(adjusted[0] < widths[0] && adjusted[2] < widths[2]);
    }

    #[test]
    fn visible_count_accounts_for_fractional_dpi_device_pixel_snapping() {
        // 125% DPI: 4 * 74px + 3 * 2px = 302px logical, but GPUI snaps 74*1.25=92.5 -> 92dp
        // and 2*1.25=2.5 -> 2dp, yielding 374dp = 299.2px (2.8px below logical sum).
        let widths_125 = [px(74.), px(74.), px(74.), px(74.)];
        assert_eq!(
            visible_count(&widths_125, px(2.), px(48.), px(374. / 1.25), 1.25),
            4
        );
        assert_eq!(
            visible_count(&widths_125, px(2.), px(48.), px(373. / 1.25), 1.25),
            3
        );
        // Overflowing 2 items + trigger at 125%: 2*(92+2) + 60 = 248dp = 198.4px
        // must remain 2 rather than cascading down to 1.
        assert_eq!(
            visible_count(&widths_125, px(2.), px(48.), px(248. / 1.25), 1.25),
            2
        );
        assert_eq!(
            visible_count(&widths_125, px(2.), px(48.), px(247. / 1.25), 1.25),
            1
        );

        // 150% DPI: [65, 81, 97] + 2*2px = 247px logical -> 97+121+145+6 = 369dp = 246px.
        let widths_150 = [px(65.), px(81.), px(97.)];
        assert_eq!(
            visible_count(&widths_150, px(2.), px(48.), px(369. / 1.5), 1.5),
            3
        );
        assert_eq!(
            visible_count(&widths_150, px(2.), px(48.), px(368. / 1.5), 1.5),
            2
        );

        // 175% DPI: 4 * 75px + 3 * 2px = 306px logical -> 4*131 + 3*3 = 533dp ~= 304.57px.
        let widths_175 = [px(75.), px(75.), px(75.), px(75.)];
        assert_eq!(
            visible_count(&widths_175, px(2.), px(48.), px(533. / 1.75), 1.75),
            4
        );
        assert_eq!(
            visible_count(&widths_175, px(2.), px(48.), px(532. / 1.75), 1.75),
            3
        );
    }

    #[test]
    fn weighted_space_and_neighbor_compression_preserve_the_available_width() {
        let widths = weighted_widths(&[px(48.), px(48.), px(60.)], &[1., 3., 0.], px(236.));
        assert_eq!(widths, [px(68.), px(108.), px(60.)]);
        assert_eq!(
            pressed_widths(&widths, &[Some(px(4.)), None, Some(px(0.))], Some(1), 0.5),
            [px(64.), px(112.), px(60.)]
        );
    }

    #[test]
    fn connected_variant_disables_press_width_borrowing() {
        let widths = [px(60.), px(90.), px(80.)];
        assert_eq!(
            effective_expanded_ratio(ButtonGroupVariant::Standard, 0.15),
            0.15
        );
        let ratio = effective_expanded_ratio(ButtonGroupVariant::Connected, 0.15);
        assert_eq!(ratio, 0.);
        assert_eq!(pressed_widths(&widths, &[None; 3], Some(1), ratio), widths);
    }
}
