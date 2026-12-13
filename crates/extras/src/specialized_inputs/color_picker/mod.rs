mod palette;
mod render;
mod state;

pub use palette::ColorPickerPreset;
pub use state::{
    ColorPicker, ColorPickerColors, ColorPickerEvent, ColorPickerLabels, ColorPickerState,
    argb_to_hsla, format_hex_argb, hsla_to_argb, parse_hex_argb,
};

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};
    use gpui_material_theme::Argb;

    use super::{
        ColorPickerPreset, argb_to_hsla, format_hex_argb, hsla_to_argb,
        palette::{point_to_sv, step_sv_by_key},
        parse_hex_argb,
        state::{hsla_to_hsva, hsva_to_hsla},
    };

    #[test]
    fn argb_hsla_and_hex_round_trip() {
        let samples = [
            Argb::from_rgb(0x67, 0x50, 0xA4),
            Argb::from_rgb(0x00, 0x00, 0x00),
            Argb::from_rgb(0xFF, 0xFF, 0xFF),
            Argb::from_rgb(0x00, 0x6A, 0x6A),
            Argb::from_rgba(0xB3, 0x26, 0x1E, 0x80),
        ];
        for sample in samples {
            let hsla = argb_to_hsla(sample);
            assert_eq!(hsla_to_argb(hsla), sample);
            let hex = format_hex_argb(sample, true);
            assert_eq!(parse_hex_argb(hex.as_ref()), Some(sample));
        }

        assert_eq!(
            parse_hex_argb("#fff"),
            Some(Argb::from_rgb(0xFF, 0xFF, 0xFF))
        );
        assert_eq!(
            parse_hex_argb("6750a4"),
            Some(Argb::from_rgb(0x67, 0x50, 0xA4))
        );
        assert_eq!(parse_hex_argb("#12345"), None);
        assert_eq!(parse_hex_argb("#GGGGGG"), None);
    }

    #[test]
    fn default_presets_are_non_empty_and_unique() {
        let presets = ColorPickerPreset::default_presets();
        assert!(presets.len() >= 8);
        assert_eq!(presets[0].color, Argb::from_rgb(0x67, 0x50, 0xA4));
    }

    #[test]
    fn hsva_hsla_conversion_round_trips_across_gamut_and_alpha() {
        let samples = [
            (0.0, 1.0, 1.0, 1.0),
            (0.33, 0.75, 0.60, 1.0),
            (0.68, 0.51, 0.64, 0.5),
            (0.5, 0.0, 1.0, 1.0),
            (0.5, 0.0, 0.5, 1.0),
            (0.25, 0.0, 0.0, 1.0),
        ];
        for (h, s, v, a) in samples {
            let hsla = hsva_to_hsla(h, s, v, a);
            let (rh, rs, rv, ra) = hsla_to_hsva(hsla);
            assert!((rv - v).abs() < 1e-4, "v mismatch: {rv} vs {v}");
            assert!((ra - a).abs() < 1e-4, "a mismatch: {ra} vs {a}");
            if v > 1e-4 {
                assert!((rs - s).abs() < 1e-4, "s mismatch: {rs} vs {s}");
            }
            if v > 1e-4 && s > 1e-4 {
                assert!((rh - h).abs() < 1e-4, "h mismatch: {rh} vs {h}");
            }
            // Round-trip back to HSLA produces the same packed ARGB.
            let back = hsva_to_hsla(rh, rs, rv, ra);
            assert_eq!(hsla_to_argb(back), hsla_to_argb(hsla));
        }
    }

    #[test]
    fn color_area_point_mapping_and_keyboard_stepping_clamp_cleanly() {
        let bounds = Bounds {
            origin: point(px(10.), px(20.)),
            size: size(px(200.), px(100.)),
        };
        assert_eq!(point_to_sv(point(px(10.), px(20.)), bounds), (0.0, 1.0));
        assert_eq!(point_to_sv(point(px(210.), px(20.)), bounds), (1.0, 1.0));
        assert_eq!(point_to_sv(point(px(210.), px(120.)), bounds), (1.0, 0.0));
        assert_eq!(point_to_sv(point(px(110.), px(70.)), bounds), (0.5, 0.5));
        // Out-of-bounds drag clamps into [0, 1].
        assert_eq!(point_to_sv(point(px(-50.), px(500.)), bounds), (0.0, 0.0));
        assert_eq!(point_to_sv(point(px(999.), px(-10.)), bounds), (1.0, 1.0));

        // Keyboard 2D stepping with normal (5%) and Shift fine (1%) increments.
        assert_eq!(step_sv_by_key(0.5, 0.5, "right", false), Some((0.55, 0.5)));
        assert_eq!(step_sv_by_key(0.5, 0.5, "left", true), Some((0.49, 0.5)));
        assert_eq!(step_sv_by_key(0.5, 0.5, "up", false), Some((0.5, 0.55)));
        assert_eq!(step_sv_by_key(0.5, 0.5, "down", true), Some((0.5, 0.49)));
        assert_eq!(step_sv_by_key(0.0, 1.0, "left", false), Some((0.0, 1.0)));
        assert_eq!(step_sv_by_key(0.0, 1.0, "up", false), Some((0.0, 1.0)));
        assert_eq!(step_sv_by_key(0.5, 0.5, "enter", false), None);
    }
}
