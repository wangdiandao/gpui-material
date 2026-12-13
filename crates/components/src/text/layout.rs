use std::{
    cell::RefCell,
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
};

use gpui::{
    App, Global, Hsla, ParentElement, Pixels, SharedString, Styled, TextAlign, Window, canvas, div,
    px,
};
use gpui_material_foundation::{
    ShapedText, current_material_theme, font_cache_revision, shape_text_with_family,
};
use gpui_material_theme::{Direction, TypeStyle, Typography};

const ELLIPSIS_CACHE_SLOTS: usize = 256;
const ELLIPSIS_CACHE_MAX_BYTES: usize = 1024;

#[derive(PartialEq)]
pub(super) struct EllipsisKey {
    pub(super) text: SharedString,
    pub(super) width: Pixels,
    pub(super) style: TypeStyle,
    pub(super) typography: Typography,
    pub(super) font_family: Option<SharedString>,
    pub(super) font_scale: f32,
    pub(super) scale_factor: f32,
    pub(super) font_revision: u64,
    pub(super) tint: Hsla,
}

impl EllipsisKey {
    fn slot(&self) -> usize {
        let mut hasher = DefaultHasher::new();
        self.text.hash(&mut hasher);
        f32::from(self.width).to_bits().hash(&mut hasher);
        self.style.size.to_bits().hash(&mut hasher);
        self.style.line_height.to_bits().hash(&mut hasher);
        self.style.tracking.to_bits().hash(&mut hasher);
        self.style.weight.hash(&mut hasher);
        std::mem::discriminant(&self.style.typeface).hash(&mut hasher);
        self.font_family.hash(&mut hasher);
        self.font_scale.to_bits().hash(&mut hasher);
        self.scale_factor.to_bits().hash(&mut hasher);
        self.font_revision.hash(&mut hasher);
        self.tint.h.to_bits().hash(&mut hasher);
        self.tint.s.to_bits().hash(&mut hasher);
        self.tint.l.to_bits().hash(&mut hasher);
        self.tint.a.to_bits().hash(&mut hasher);
        hasher.finish() as usize % ELLIPSIS_CACHE_SLOTS
    }
}

type EllipsisEntry = (EllipsisKey, Option<Rc<ShapedText>>);

pub(super) struct EllipsisCache(pub(super) RefCell<Vec<Option<EllipsisEntry>>>);

impl Global for EllipsisCache {}

impl Default for EllipsisCache {
    fn default() -> Self {
        Self(RefCell::new(
            std::iter::repeat_with(|| None)
                .take(ELLIPSIS_CACHE_SLOTS)
                .collect(),
        ))
    }
}

impl EllipsisCache {
    pub(super) fn get_or_shape(
        &self,
        key: EllipsisKey,
        shape: impl FnOnce(&EllipsisKey) -> Option<ShapedText>,
    ) -> Option<Rc<ShapedText>> {
        if key.text.len() > ELLIPSIS_CACHE_MAX_BYTES {
            return shape(&key).map(Rc::new);
        }
        let slot = key.slot();
        if let Some((stored, result)) = &self.0.borrow()[slot]
            && *stored == key
        {
            return result.clone();
        }
        let result = shape(&key).map(Rc::new);
        self.0.borrow_mut()[slot] = Some((key, result.clone()));
        result
    }
}

fn clean_line(value: SharedString) -> SharedString {
    if value.contains(['\r', '\n']) {
        value.replace(['\r', '\n'], " ").into()
    } else {
        value
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum SingleLineWidth {
    Natural {
        max_width: Option<Pixels>,
        expansion: f32,
    },
    Container,
}

pub(super) struct SingleLineOptions {
    pub(super) width: SingleLineWidth,
    pub(super) opacity: f32,
    pub(super) align_override: Option<TextAlign>,
    pub(super) family_override: Option<SharedString>,
}

#[cfg(any(feature = "actions", test))]
pub(crate) fn shape_single_line(
    value: SharedString,
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    window: &Window,
    cx: &App,
) -> Option<(SharedString, ShapedText)> {
    shape_single_line_with_family(value, style, font_scale, tint, None, window, cx)
}

fn shape_single_line_with_family(
    value: SharedString,
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    family_override: Option<&SharedString>,
    window: &Window,
    cx: &App,
) -> Option<(SharedString, ShapedText)> {
    let clean = clean_line(value);
    let theme = current_material_theme(window, cx);
    let shaped = shape_text_with_family(
        clean.clone(),
        style,
        &theme.typography,
        font_scale,
        tint,
        family_override,
        window,
        cx,
    )?;
    Some((clean, shaped))
}

pub(super) fn single_line_aligned(
    value: SharedString,
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    options: SingleLineOptions,
    window: &Window,
    cx: &App,
) -> gpui::Div {
    let Some(shaped) = shape_single_line_with_family(
        value,
        style,
        font_scale,
        tint,
        options.family_override.as_ref(),
        window,
        cx,
    ) else {
        return div().min_w_0();
    };
    single_line_with_shaped_and_align(shaped, style, font_scale, tint, options, window, cx)
}

pub(crate) fn single_line(
    value: SharedString,
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    (max_width, expansion, opacity): (Option<Pixels>, f32, f32),
    window: &Window,
    cx: &App,
) -> gpui::Div {
    single_line_aligned(
        value,
        style,
        font_scale,
        tint,
        SingleLineOptions {
            width: SingleLineWidth::Natural {
                max_width,
                expansion,
            },
            opacity,
            align_override: None,
            family_override: None,
        },
        window,
        cx,
    )
}

#[cfg(feature = "actions")]
pub(crate) fn single_line_with_shaped(
    shaped: (SharedString, ShapedText),
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    (max_width, expansion, opacity): (Option<Pixels>, f32, f32),
    window: &Window,
    cx: &App,
) -> gpui::Div {
    single_line_with_shaped_and_align(
        shaped,
        style,
        font_scale,
        tint,
        SingleLineOptions {
            width: SingleLineWidth::Natural {
                max_width,
                expansion,
            },
            opacity,
            align_override: None,
            family_override: None,
        },
        window,
        cx,
    )
}

fn normalized_scale_factor(scale_factor: f32) -> f32 {
    if scale_factor.is_finite() && scale_factor > 0. {
        scale_factor
    } else {
        1.
    }
}

/// Rounds a shaped logical width up to the next whole device pixel so GPUI's
/// pre-layout half-toward-zero snapping never shrinks a natural-width single-line
/// container below its shaped glyphs under fractional DPI scaling.
pub(super) fn ceil_to_device_pixels(width: Pixels, scale_factor: f32) -> Pixels {
    let width = f32::from(width);
    if !width.is_finite() || width <= 0. {
        return px(0.);
    }
    let scale = f64::from(normalized_scale_factor(scale_factor));
    let device_pixels = (f64::from(width) * scale).ceil();
    px((device_pixels / scale) as f32)
}

/// Subpixel overflow tolerance strictly below 1 device pixel (and 1 logical
/// pixel) so Taffy pre/post-layout edge snapping never triggers spurious
/// ellipsization, while a genuine >= 1 device-pixel deficit still truncates
/// despite `f32` rounding of `device_pixels / scale_factor`.
pub(super) const SUB_DEVICE_PIXEL_TOLERANCE: f32 = 1. - 1e-3;

pub(super) fn single_line_overflow_tolerance(scale_factor: f32) -> Pixels {
    px(SUB_DEVICE_PIXEL_TOLERANCE / normalized_scale_factor(scale_factor).max(1.))
}

pub(super) fn fits_single_line_width(
    shaped_width: Pixels,
    available_width: Pixels,
    scale_factor: f32,
) -> bool {
    if shaped_width <= available_width {
        return true;
    }
    if available_width <= px(0.) {
        return false;
    }
    shaped_width - available_width < single_line_overflow_tolerance(scale_factor)
}

fn single_line_with_shaped_and_align(
    (clean, shaped): (SharedString, ShapedText),
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    options: SingleLineOptions,
    window: &Window,
    cx: &App,
) -> gpui::Div {
    let theme = current_material_theme(window, cx);
    let typography = theme.typography.clone();
    let align = options
        .align_override
        .unwrap_or(if theme.layout.direction == Direction::Rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        });
    let width = ceil_to_device_pixels(shaped.line().width, window.scale_factor());
    let height = shaped.line_height();
    let container = div().min_w_0();
    let (container, expansion) = match options.width {
        SingleLineWidth::Container => (container.w_full(), 1.),
        SingleLineWidth::Natural {
            max_width,
            expansion,
        } => {
            let container = if options.align_override.is_some() {
                match max_width {
                    Some(max) => container.w(max * expansion),
                    None => container.w_full(),
                }
            } else {
                container.w(max_width.map_or(width, |max| width.min(max)) * expansion)
            };
            (container, expansion)
        }
    };
    let font_family = options.family_override;
    container
        .max_w_full()
        .h(height)
        .overflow_hidden()
        .opacity(options.opacity)
        .child(
            canvas(
                move |bounds, window, cx| {
                    let maximum = bounds.size.width;
                    let scale_factor = window.scale_factor();
                    if fits_single_line_width(shaped.line().width, maximum, scale_factor)
                        || expansion < 1.
                    {
                        return Some(Ok(shaped));
                    }
                    let key = EllipsisKey {
                        text: clean,
                        width: maximum,
                        style,
                        typography,
                        font_family,
                        font_scale,
                        scale_factor,
                        font_revision: font_cache_revision(cx),
                        tint,
                    };
                    if cx.try_global::<EllipsisCache>().is_none() {
                        cx.set_global(EllipsisCache::default());
                    }
                    cx.global::<EllipsisCache>()
                        .get_or_shape(key, |key| ellipsize(&shaped, key, window, cx))
                        .map(Err)
                },
                move |bounds, shaped, window, cx| {
                    if let Some(shaped) = shaped {
                        let shaped = match &shaped {
                            Ok(line) => line,
                            Err(line) => line.as_ref(),
                        };
                        let _ =
                            shaped.paint(bounds.origin, align, Some(bounds.size.width), window, cx);
                    }
                },
            )
            .size_full(),
        )
}

pub(super) fn find_ellipsis_fit<T>(
    ends: &[usize],
    mut try_fit: impl FnMut(usize) -> Option<T>,
) -> Option<T> {
    let mut last_fitting: Option<(usize, T)> = None;
    let cut = ends.partition_point(|&end| {
        if let Some(fitted) = try_fit(end) {
            last_fitting = Some((end, fitted));
            true
        } else {
            false
        }
    });
    if cut == 0 {
        return None;
    }
    let target = ends[cut - 1];
    if let Some((end, fitted)) = last_fitting
        && end == target
    {
        Some(fitted)
    } else {
        try_fit(target)
    }
}

fn ellipsize(
    shaped: &ShapedText,
    key: &EllipsisKey,
    window: &Window,
    cx: &App,
) -> Option<ShapedText> {
    let shape = |value: SharedString| {
        shape_text_with_family(
            value,
            key.style,
            &key.typography,
            key.font_scale,
            key.tint,
            key.font_family.as_ref(),
            window,
            cx,
        )
    };
    let ellipsis = shape("…".into())?;
    if ellipsis.line().width > key.width {
        return None;
    }
    let mut ends = shaped
        .line()
        .runs
        .iter()
        .flat_map(|run| &run.glyphs)
        .map(|glyph| glyph.index)
        .filter(|&index| index > 0 && key.text.is_char_boundary(index))
        .collect::<Vec<_>>();
    ends.sort_unstable();
    ends.dedup();
    find_ellipsis_fit(&ends, |end| {
        let line = shape(format!("{}…", &key.text[..end]).into())?;
        (line.line().width <= key.width).then_some(line)
    })
    .or(Some(ellipsis))
}
