use std::{cell::RefCell, collections::HashSet, sync::Arc};

use gpui::{
    App, Font, FontFallbacks, FontWeight, Global, Hsla, ParentElement, Pixels, Point, ShapedLine,
    SharedString, Styled, TextAlign, TextRun, Window, div, px,
};
use gpui_material_theme::{Direction, FontFamilies, LayoutPolicy, TypeStyle, Typography};

/// Native wrapping with Material font metrics and fallback, including explicit
/// line breaks. GPUI owns shaping, Unicode line breaking, measurement and paint.
/// The pinned GPUI has no letter-spacing option for wrapped text; unlike
/// [`shape_text`], this path uses the font's native tracking.
pub fn wrapped_text(
    text: impl Into<SharedString>,
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    window: &Window,
    cx: &App,
) -> gpui::Div {
    wrapped_text_with_family(text, style, font_scale, tint, None, window, cx)
}

/// Native wrapping with Material font metrics and fallback, optionally overriding
/// the primary font family.
///
/// Like [`wrapped_text`], GPUI owns shaping, Unicode line breaking, measurement,
/// and paint, while preserving Material size, line height, weight, direction, and
/// fallback families.
pub fn wrapped_text_with_family(
    text: impl Into<SharedString>,
    style: TypeStyle,
    font_scale: f32,
    tint: Hsla,
    family_override: Option<&SharedString>,
    window: &Window,
    cx: &App,
) -> gpui::Div {
    text_style_with_family(
        div().min_w_0(),
        style,
        font_scale,
        family_override,
        window,
        cx,
    )
    .text_color(tint)
    .whitespace_normal()
    .child(text.into())
}

/// Applies Material family, fallback, weight, size, line height and direction to
/// native GPUI text. Native wrapping does not support custom tracking.
pub fn text_style<E: Styled>(
    element: E,
    style: TypeStyle,
    font_scale: f32,
    window: &Window,
    cx: &App,
) -> E {
    text_style_with_family(element, style, font_scale, None, window, cx)
}

/// Applies Material family, fallback, weight, size, line height, and direction to
/// native GPUI text, optionally overriding the primary font family.
///
/// When `family_override` is `Some` and non-blank, that family is used as the
/// primary font while keeping the active typography's fallback chain, weight,
/// size, line height, and direction. Native wrapping does not support custom tracking.
pub fn text_style_with_family<E: Styled>(
    element: E,
    style: TypeStyle,
    font_scale: f32,
    family_override: Option<&SharedString>,
    window: &Window,
    cx: &App,
) -> E {
    let theme = crate::current_material_theme(window, cx);
    let style = LayoutPolicy::scale_text(theme.typography.scale_style(style), font_scale);
    let font = font_for_style_with_family(&theme.typography, style, family_override, cx);
    element
        .font(font)
        .text_size(px(style.size))
        .line_height(px(style.line_height))
        .text_align(if theme.layout.direction == Direction::Rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        })
}

const MONOSPACE_CANDIDATES: [(&str, &str); 7] = [
    ("Cascadia Mono", "cascadia mono"),
    ("JetBrains Mono", "jetbrains mono"),
    ("Consolas", "consolas"),
    ("SF Mono", "sf mono"),
    ("Menlo", "menlo"),
    ("DejaVu Sans Mono", "dejavu sans mono"),
    ("Liberation Mono", "liberation mono"),
];

fn resolve_monospace_from(installed: &HashSet<String>) -> SharedString {
    MONOSPACE_CANDIDATES
        .iter()
        .find(|(_, lower)| installed.contains(*lower))
        .map_or_else(
            || SharedString::new_static("monospace"),
            |(name, _)| SharedString::new_static(name),
        )
}

type ResolvedFontEntry = (FontFamilies, SharedString, Option<FontFallbacks>);

struct InstalledFonts {
    families: HashSet<String>,
    revision: u64,
    monospace: SharedString,
    resolved: RefCell<Vec<ResolvedFontEntry>>,
}

impl Global for InstalledFonts {}

thread_local! {
    static FALLBACK_INSTALLED_FONTS: RefCell<Option<InstalledFonts>> = const { RefCell::new(None) };
}

impl InstalledFonts {
    fn enumerate(cx: &App) -> Self {
        let families: HashSet<String> = cx
            .text_system()
            .all_font_names()
            .into_iter()
            .map(|name| name.to_ascii_lowercase())
            .collect();
        let monospace = resolve_monospace_from(&families);
        Self {
            families,
            revision: font_cache_revision(cx).wrapping_add(1),
            monospace,
            resolved: RefCell::new(Vec::new()),
        }
    }

    fn resolve_family(&self, families: &FontFamilies) -> (SharedString, Option<FontFallbacks>) {
        if let Some((_, family, fallbacks)) = self
            .resolved
            .borrow()
            .iter()
            .find(|(cached, _, _)| cached == families)
        {
            return (family.clone(), fallbacks.clone());
        }
        let family = std::iter::once(&families.primary)
            .chain(families.fallback.iter())
            .find(|name| {
                name.as_ref() == ".SystemUIFont"
                    || self.families.contains(&name.to_ascii_lowercase())
            })
            .map_or_else(
                || SharedString::new_static(".SystemUIFont"),
                |name| SharedString::from(name.as_ref().to_owned()),
            );
        let fallbacks = Some(FontFallbacks::from_fonts(
            families
                .fallback
                .iter()
                .map(|name| name.as_ref().to_owned())
                .collect(),
        ));
        let mut resolved = self.resolved.borrow_mut();
        if resolved.len() < 32 {
            resolved.push((families.clone(), family.clone(), fallbacks.clone()));
        }
        (family, fallbacks)
    }
}

/// Refreshes the installed-font snapshot and bumps [`font_cache_revision`].
/// Returns `true` when the set of installed font families changed from the previous snapshot.
pub(crate) fn refresh_installed_fonts(cx: &mut App) -> bool {
    let next = InstalledFonts::enumerate(cx);
    let changed = cx
        .try_global::<InstalledFonts>()
        .is_none_or(|prev| prev.families != next.families);
    cx.set_global(next);
    FALLBACK_INSTALLED_FONTS.with_borrow_mut(|slot| *slot = None);
    changed
}

/// Cache invalidation key for Material's installed-font snapshot. Setting an
/// application or window theme refreshes this key, even for identical values,
/// so registering fonts and reapplying a theme invalidates retained metrics.
#[doc(hidden)]
pub fn font_cache_revision(cx: &App) -> u64 {
    cx.try_global::<InstalledFonts>()
        .map_or(0, |fonts| fonts.revision)
}

/// Resolves the first installed system monospace font family, falling back to `"monospace"`.
///
/// Candidate priority is `"Cascadia Mono"`, `"JetBrains Mono"`, `"Consolas"`,
/// `"SF Mono"`, `"Menlo"`, `"DejaVu Sans Mono"`, `"Liberation Mono"`, then `"monospace"`.
/// Uses Material's installed-font snapshot, which automatically refreshes whenever
/// the application or window theme is reapplied.
pub fn monospace_font_family(cx: &App) -> SharedString {
    match cx.try_global::<InstalledFonts>() {
        Some(installed) => installed.monospace.clone(),
        None => FALLBACK_INSTALLED_FONTS.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| InstalledFonts::enumerate(cx))
                .monospace
                .clone()
        }),
    }
}

/// Resolves the first available Material font family for a text style.
///
/// Material snapshots installed families when setting the application or window
/// theme. Set the theme again after registering additional fonts with GPUI.
pub fn font_for_style(typography: &Typography, style: TypeStyle, cx: &App) -> Font {
    font_for_style_with_family(typography, style, None, cx)
}

/// Resolves a Material [`Font`] for a text style, optionally overriding the primary family.
///
/// When `family_override` is `Some` and non-blank, it replaces the primary font family
/// while preserving Material weight and the resolved typography fallback families.
/// Material snapshots installed families when setting the application or window
/// theme; set the theme again after registering additional fonts with GPUI.
pub fn font_for_style_with_family(
    typography: &Typography,
    style: TypeStyle,
    family_override: Option<&SharedString>,
    cx: &App,
) -> Font {
    let families = typography.families(style.typeface);
    let (resolved_family, fallbacks) = match cx.try_global::<InstalledFonts>() {
        Some(installed) => installed.resolve_family(families),
        None => FALLBACK_INSTALLED_FONTS.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| InstalledFonts::enumerate(cx))
                .resolve_family(families)
        }),
    };
    let family = match family_override {
        Some(override_family) if !override_family.trim().is_empty() => override_family.clone(),
        _ => resolved_family,
    };
    Font {
        family,
        features: Default::default(),
        fallbacks,
        weight: FontWeight(f32::from(style.weight)),
        style: Default::default(),
    }
}

/// A single line shaped by GPUI. The same glyph layout supplies metrics and paint.
pub struct ShapedText {
    line: ShapedLine,
    line_height: Pixels,
}

impl ShapedText {
    /// Returns the underlying GPUI [`ShapedLine`].
    pub fn line(&self) -> &ShapedLine {
        &self.line
    }

    /// Returns the resolved line height in logical pixels.
    pub fn line_height(&self) -> Pixels {
        self.line_height
    }

    /// Paints the shaped text line at `origin` with the given horizontal alignment.
    pub fn paint(
        &self,
        origin: Point<Pixels>,
        align: TextAlign,
        align_width: Option<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Result<()> {
        self.line
            .paint(origin, self.line_height, align, align_width, window, cx)
    }
}

const TRACKED_LAYOUT_CACHE_LEN: usize = 512;
type TrackedLayoutSlot = Option<(Arc<gpui::LineLayout>, u32, Arc<gpui::LineLayout>)>;

struct TrackedLayoutCache {
    revision: u64,
    slots: Vec<TrackedLayoutSlot>,
}

impl TrackedLayoutCache {
    fn new() -> Self {
        Self {
            revision: 0,
            slots: vec![None; TRACKED_LAYOUT_CACHE_LEN],
        }
    }

    fn sync_revision(&mut self, revision: u64) {
        if self.revision != revision {
            self.slots.fill(None);
            self.revision = revision;
        }
    }
}

thread_local! {
    static TRACKED_LAYOUT_CACHE: RefCell<TrackedLayoutCache> =
        RefCell::new(TrackedLayoutCache::new());
}

/// Shapes one line of application-localized text. Returns `None` for multiline input.
/// The caller supplies the current user font scale and may override font families.
/// Tracking is applied between shaped glyph clusters in visual order.
pub fn shape_text(
    text: impl Into<SharedString>,
    style: TypeStyle,
    typography: &Typography,
    font_scale: f32,
    color: Hsla,
    window: &Window,
    cx: &App,
) -> Option<ShapedText> {
    shape_text_with_family(text, style, typography, font_scale, color, None, window, cx)
}

/// Shapes one line of application-localized text, optionally overriding the primary font family.
///
/// Returns `None` for multiline input. Preserves Material weight, size, line height,
/// tracking, and fallback families.
#[allow(clippy::too_many_arguments)]
pub fn shape_text_with_family(
    text: impl Into<SharedString>,
    style: TypeStyle,
    typography: &Typography,
    font_scale: f32,
    color: Hsla,
    family_override: Option<&SharedString>,
    window: &Window,
    cx: &App,
) -> Option<ShapedText> {
    let text = text.into();
    if text.contains(['\r', '\n']) {
        return None;
    }
    let style = LayoutPolicy::scale_text(typography.scale_style(style), font_scale);
    let run = TextRun {
        len: text.len(),
        font: font_for_style_with_family(typography, style, family_override, cx),
        color,
        ..Default::default()
    };
    let mut line = window
        .text_system()
        .shape_line(text, px(style.size), &[run], None);
    if style.tracking != 0. && line.len() > 1 {
        let revision = font_cache_revision(cx);
        let tracking_bits = style.tracking.to_bits();
        let raw_ptr = Arc::as_ptr(&*line) as usize;
        let hash =
            (raw_ptr >> 4) ^ (raw_ptr >> 13) ^ (tracking_bits as usize).wrapping_mul(0x9e37_79b9);
        let slot_index = hash & (TRACKED_LAYOUT_CACHE_LEN - 1);
        let cached = TRACKED_LAYOUT_CACHE.with(|cache| {
            let mut cache = cache.borrow_mut();
            cache.sync_revision(revision);
            cache.slots[slot_index]
                .as_ref()
                .and_then(|(untracked, bits, tracked)| {
                    (*bits == tracking_bits && Arc::ptr_eq(untracked, &*line))
                        .then(|| tracked.clone())
                })
        });
        if let Some(tracked) = cached {
            *line = tracked;
        } else {
            let mut first_cluster = None;
            let has_multiple_clusters =
                line.runs
                    .iter()
                    .flat_map(|run| &run.glyphs)
                    .any(|glyph| match first_cluster {
                        None => {
                            first_cluster = Some(glyph.index);
                            false
                        }
                        Some(first) => glyph.index != first,
                    });
            let tracked = if has_multiple_clusters {
                let mut previous_cluster = None;
                let mut offset = px(0.);
                let runs = line
                    .runs
                    .iter()
                    .map(|run| {
                        let glyphs = run
                            .glyphs
                            .iter()
                            .map(|glyph| {
                                if previous_cluster.is_some_and(|index| index != glyph.index) {
                                    offset += px(style.tracking);
                                }
                                let mut glyph = glyph.clone();
                                glyph.position.x += offset;
                                previous_cluster = Some(glyph.index);
                                glyph
                            })
                            .collect();
                        gpui::ShapedRun {
                            font_id: run.font_id,
                            glyphs,
                        }
                    })
                    .collect();
                let layout = gpui::LineLayout {
                    font_size: line.font_size,
                    width: (line.width + offset).max(px(0.)),
                    ascent: line.ascent,
                    descent: line.descent,
                    runs,
                    len: line.len(),
                };
                Arc::new(layout)
            } else {
                (*line).clone()
            };
            let untracked = std::mem::replace(&mut *line, tracked.clone());
            TRACKED_LAYOUT_CACHE.with(|cache| {
                let mut cache = cache.borrow_mut();
                cache.sync_revision(revision);
                cache.slots[slot_index] = Some((untracked, tracking_bits, tracked));
            });
        }
    }
    Some(ShapedText {
        line,
        line_height: px(style.line_height),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_monospace_prefers_candidates_in_order_and_falls_back() {
        let from = |names: &[&str]| {
            let set: HashSet<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
            resolve_monospace_from(&set)
        };

        assert_eq!(from(&[]), SharedString::new_static("monospace"));
        assert_eq!(
            from(&["Roboto", "Segoe UI"]),
            SharedString::new_static("monospace")
        );
        assert_eq!(
            from(&["Liberation Mono"]),
            SharedString::new_static("Liberation Mono")
        );
        assert_eq!(
            from(&["Liberation Mono", "DejaVu Sans Mono"]),
            SharedString::new_static("DejaVu Sans Mono")
        );
        assert_eq!(
            from(&["DejaVu Sans Mono", "Menlo"]),
            SharedString::new_static("Menlo")
        );
        assert_eq!(
            from(&["Menlo", "SF Mono"]),
            SharedString::new_static("SF Mono")
        );
        assert_eq!(
            from(&["SF Mono", "Consolas"]),
            SharedString::new_static("Consolas")
        );
        assert_eq!(
            from(&["Consolas", "JetBrains Mono"]),
            SharedString::new_static("JetBrains Mono")
        );
        assert_eq!(
            from(&["JetBrains Mono", "Cascadia Mono"]),
            SharedString::new_static("Cascadia Mono")
        );
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn monospace_and_font_family_override_preserve_material_metrics(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext, Context, IntoElement, Render, WindowOptions, white};
        use gpui_material_theme::{MaterialTheme, TypeRole, TypographyEmphasis};

        struct Empty;
        impl Render for Empty {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        use crate::test::TestAppContextExt as _;

        cx.update(|cx| crate::MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty));

        cx.update_window(handle.into(), |_, window, cx| {
            let resolved_mono = monospace_font_family(cx);
            assert!(
                MONOSPACE_CANDIDATES
                    .iter()
                    .any(|(name, _)| *name == resolved_mono.as_ref())
                    || resolved_mono.as_ref() == "monospace",
                "unexpected monospace family: {resolved_mono}"
            );

            let rev_before = font_cache_revision(cx);
            crate::set_material_theme(MaterialTheme::default(), cx);
            let rev_after = font_cache_revision(cx);
            assert!(rev_after > rev_before);
            assert_eq!(monospace_font_family(cx), resolved_mono);

            let typography = Typography::default();
            let style = TypeRole::TitleMedium.style(TypographyEmphasis::Emphasized);
            let base_font = font_for_style(&typography, style, cx);
            let custom_family = SharedString::new_static("JetBrains Mono");
            let custom_font =
                font_for_style_with_family(&typography, style, Some(&custom_family), cx);
            assert_eq!(custom_font.family, custom_family);
            assert_eq!(custom_font.weight, base_font.weight);
            assert_eq!(custom_font.fallbacks, base_font.fallbacks);

            let blank_family = SharedString::new_static("   ");
            let blank_font =
                font_for_style_with_family(&typography, style, Some(&blank_family), cx);
            assert_eq!(blank_font.family, base_font.family);

            let shaped = shape_text_with_family(
                "host-01.prod.internal",
                style,
                &typography,
                1.,
                white(),
                Some(&custom_family),
                window,
                cx,
            );
            assert!(shaped.is_some());
            assert!(
                shape_text_with_family(
                    "line 1\nline 2",
                    style,
                    &typography,
                    1.,
                    white(),
                    Some(&custom_family),
                    window,
                    cx,
                )
                .is_none()
            );

            let _wrapped = wrapped_text_with_family(
                "wrapped monospace line",
                style,
                1.,
                white(),
                Some(&resolved_mono),
                window,
                cx,
            );
        })
        .unwrap();
    }
}
