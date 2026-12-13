mod layout;
#[cfg(test)]
mod tests;

use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    panic::Location,
};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TextAlign, Window, WindowId, prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_material_foundation::{
    color, current_material_theme, monospace_font_family, wrapped_text_with_family,
};
use gpui_material_theme::{ColorRole, TypeRole, TypographyEmphasis};

#[cfg(any(feature = "actions", test))]
pub(crate) use layout::shape_single_line;
pub(crate) use layout::single_line;
#[cfg(feature = "actions")]
pub(crate) use layout::single_line_with_shaped;

use layout::{SingleLineOptions, SingleLineWidth, single_line_aligned};

#[derive(Default)]
struct WindowAnonymousTextIds {
    counts: HashMap<u64, u32>,
    reset_on_next_render: bool,
    defer_scheduled: bool,
}

#[derive(Default)]
struct AnonymousTextIds(RefCell<HashMap<WindowId, WindowAnonymousTextIds>>);

impl Global for AnonymousTextIds {}

fn caller_hash(caller: &'static Location<'static>) -> u64 {
    let mut hasher = DefaultHasher::new();
    caller.hash(&mut hasher);
    hasher.finish()
}

fn anonymous_text_element_id(base_hash: u64, occurrence: u32) -> ElementId {
    let mut hasher = DefaultHasher::new();
    base_hash.hash(&mut hasher);
    occurrence.hash(&mut hasher);
    ElementId::NamedInteger(
        SharedString::new_static("__gpui_material_text"),
        hasher.finish(),
    )
}

fn next_anonymous_text_id(
    window_id: WindowId,
    caller: &'static Location<'static>,
    cx: &mut App,
) -> ElementId {
    let base_hash = caller_hash(caller);
    if cx.try_global::<AnonymousTextIds>().is_none() {
        cx.set_global(AnonymousTextIds::default());
    }
    let (occurrence, schedule_defer) = {
        let mut windows = cx.global::<AnonymousTextIds>().0.borrow_mut();
        let entry = windows.entry(window_id).or_default();
        if entry.reset_on_next_render {
            entry.counts.clear();
            entry.reset_on_next_render = false;
        }
        let count = entry.counts.entry(base_hash).or_insert(0);
        let occurrence = *count;
        *count = count.wrapping_add(1);
        let schedule_defer = !entry.defer_scheduled;
        entry.defer_scheduled = true;
        (occurrence, schedule_defer)
    };
    if schedule_defer {
        cx.defer(move |cx| {
            if let Some(state) = cx.try_global::<AnonymousTextIds>() {
                state.0.borrow_mut().remove(&window_id);
            }
        });
    }
    anonymous_text_element_id(base_hash, occurrence)
}

fn mark_anonymous_text_frame_painted(window_id: WindowId, cx: &App) {
    if let Some(state) = cx.try_global::<AnonymousTextIds>()
        && let Some(entry) = state.0.borrow_mut().get_mut(&window_id)
    {
        entry.reset_on_next_render = true;
    }
}

/// Single-line Material text. Measurement and painting share Foundation's
/// shaped glyphs, including font fallback and letter spacing.
#[derive(IntoElement)]
pub struct Text {
    value: SharedString,
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    role: TypeRole,
    emphasis: TypographyEmphasis,
    font_scale: f32,
    monospace: bool,
    font_family: Option<SharedString>,
    color: Option<ColorRole>,
    color_override: Option<Hsla>,
    align: Option<TextAlign>,
    max_lines: Option<usize>,
    max_width: Option<gpui::Pixels>,
    truncate_to_container: bool,
    wrap: bool,
}

impl Text {
    /// Creates text with the default [`TypeRole::BodyLarge`] typography role.
    #[track_caller]
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            id: None,
            caller: Location::caller(),
            role: TypeRole::BodyLarge,
            emphasis: TypographyEmphasis::Baseline,
            font_scale: 1.,
            monospace: false,
            font_family: None,
            color: None,
            color_override: None,
            align: None,
            max_lines: None,
            max_width: None,
            truncate_to_container: false,
            wrap: false,
        }
    }

    /// Creates text styled with [`TypeRole::DisplayLarge`].
    #[track_caller]
    pub fn display_large(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::DisplayLarge)
    }

    /// Creates text styled with [`TypeRole::DisplayMedium`].
    #[track_caller]
    pub fn display_medium(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::DisplayMedium)
    }

    /// Creates text styled with [`TypeRole::DisplaySmall`].
    #[track_caller]
    pub fn display_small(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::DisplaySmall)
    }

    /// Creates text styled with [`TypeRole::HeadlineLarge`].
    #[track_caller]
    pub fn headline_large(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::HeadlineLarge)
    }

    /// Creates text styled with [`TypeRole::HeadlineMedium`].
    #[track_caller]
    pub fn headline_medium(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::HeadlineMedium)
    }

    /// Creates text styled with [`TypeRole::HeadlineSmall`].
    #[track_caller]
    pub fn headline_small(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::HeadlineSmall)
    }

    /// Creates text styled with [`TypeRole::TitleLarge`].
    #[track_caller]
    pub fn title_large(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::TitleLarge)
    }

    /// Creates text styled with [`TypeRole::TitleMedium`].
    #[track_caller]
    pub fn title_medium(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::TitleMedium)
    }

    /// Creates text styled with [`TypeRole::TitleSmall`].
    #[track_caller]
    pub fn title_small(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::TitleSmall)
    }

    /// Creates text styled with [`TypeRole::BodyLarge`].
    #[track_caller]
    pub fn body_large(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::BodyLarge)
    }

    /// Creates text styled with [`TypeRole::BodyMedium`].
    #[track_caller]
    pub fn body_medium(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::BodyMedium)
    }

    /// Creates text styled with [`TypeRole::BodySmall`].
    #[track_caller]
    pub fn body_small(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::BodySmall)
    }

    /// Creates text styled with [`TypeRole::LabelLarge`].
    #[track_caller]
    pub fn label_large(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::LabelLarge)
    }

    /// Creates text styled with [`TypeRole::LabelMedium`].
    #[track_caller]
    pub fn label_medium(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::LabelMedium)
    }

    /// Creates text styled with [`TypeRole::LabelSmall`].
    #[track_caller]
    pub fn label_small(value: impl Into<SharedString>) -> Self {
        Self::new(value).role(TypeRole::LabelSmall)
    }

    /// Supplies a stable ID for this label within its parent.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the Material typography scale role. Defaults to [`TypeRole::BodyLarge`].
    pub fn role(mut self, role: TypeRole) -> Self {
        self.role = role;
        self
    }

    /// Selects emphasized typography weight when `true`, or baseline weight when `false`.
    pub fn emphasized(mut self, emphasized: bool) -> Self {
        self.emphasis = if emphasized {
            TypographyEmphasis::Emphasized
        } else {
            TypographyEmphasis::Baseline
        };
        self
    }

    /// Applies an additional font-size multiplier on top of the window theme's typography scale. Defaults to `1.0`.
    /// Non-finite or non-positive scales are ignored.
    pub fn font_scale(mut self, scale: f32) -> Self {
        if scale.is_finite() && scale > 0. {
            self.font_scale = scale;
        }
        self
    }

    /// Switches to the resolved system monospace font family when `true`, while
    /// preserving the active Material type role's size, line height, weight, tracking,
    /// color, and fallback families.
    ///
    /// An explicit non-blank [`Self::font_family`] takes precedence over `.monospace(true)`.
    pub fn monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }

    /// Overrides the primary font family explicitly while preserving the active
    /// Material type role's size, line height, weight, tracking, color, and fallbacks.
    ///
    /// Takes precedence over [`Self::monospace`] when non-blank; blank strings clear
    /// the explicit override.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        let family = family.into();
        self.font_family = (!family.trim().is_empty()).then_some(family);
        self
    }

    /// Resolves the text color from the window theme's semantic color role.
    pub fn color(mut self, role: ColorRole) -> Self {
        self.color = Some(role);
        self.color_override = None;
        self
    }

    /// Sets a literal text color. A later call to [`Self::color`] restores theme-role lookup.
    pub fn color_override(mut self, color: impl Into<Hsla>) -> Self {
        self.color_override = Some(color.into());
        self
    }

    /// Sets the text color to [`ColorRole::OnSurfaceVariant`].
    pub fn muted(self) -> Self {
        self.color(ColorRole::OnSurfaceVariant)
    }

    /// Sets explicit horizontal text alignment. Defaults to the window's logical start edge.
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }

    /// Clamps wrapped text to at most `lines` lines (minimum 1) when `.wrap()` is enabled.
    pub fn max_lines(mut self, lines: usize) -> Self {
        self.max_lines = Some(lines.max(1));
        self
    }

    /// Limits single-line text to `max_width` logical pixels, ellipsizing overflow and disabling wrapping.
    pub fn truncate(mut self, max_width: gpui::Pixels) -> Self {
        self.max_width = Some(max_width.max(px(0.)));
        self.truncate_to_container = false;
        self.wrap = false;
        self
    }

    /// Enables container-aware single-line ellipsization constrained by the parent
    /// container's laid-out width, disabling wrapping and clearing any fixed pixel cap.
    ///
    /// Unlike [`Self::truncate`], no hardcoded pixel width is needed: the text fills
    /// its parent width flexibly (`w_full().min_w_0()`) and dynamically ellipsizes
    /// whenever the shaped line exceeds the laid-out container bounds.
    pub fn truncate_to_container(mut self) -> Self {
        self.truncate_to_container = true;
        self.max_width = None;
        self.wrap = false;
        self
    }

    /// Wraps at the available width and preserves explicit line breaks.
    /// This uses GPUI's native Unicode layout, whose pinned version does not
    /// expose custom tracking for wrapped text. Single-line text retains tracking.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self.max_width = None;
        self.truncate_to_container = false;
        self
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tint = self.color_override.unwrap_or_else(|| {
            self.color.map_or_else(
                || window.text_style().color,
                |role| color(current_material_theme(window, cx).colors.color(role)),
            )
        });
        let family_override = self
            .font_family
            .filter(|family| !family.trim().is_empty())
            .or_else(|| self.monospace.then(|| monospace_font_family(cx)));
        let text = if self.wrap {
            wrapped_text_with_family(
                self.value.clone(),
                self.role.style(self.emphasis),
                self.font_scale,
                tint,
                family_override.as_ref(),
                window,
                cx,
            )
            .when_some(self.align, |text, align| text.w_full().text_align(align))
            .when_some(self.max_lines, |text, lines| {
                text.line_clamp(lines).text_ellipsis()
            })
        } else {
            single_line_aligned(
                self.value.clone(),
                self.role.style(self.emphasis),
                self.font_scale,
                tint,
                SingleLineOptions {
                    width: if self.truncate_to_container {
                        SingleLineWidth::Container
                    } else {
                        SingleLineWidth::Natural {
                            max_width: self.max_width,
                            expansion: 1.,
                        }
                    },
                    opacity: 1.,
                    align_override: self.align,
                    family_override,
                },
                window,
                cx,
            )
        };
        if let Some(id) = self.id {
            let non_blank = !self.value.trim().is_empty();
            text.id(id)
                .test_support()
                .when(non_blank, |text| {
                    text.role(Role::Label)
                        .aria_value(self.value.clone())
                        .aria_label(self.value)
                })
                .into_any_element()
        } else if self.value.trim().is_empty() {
            // Avoid emitting empty unnamed statictext nodes in platform accessibility trees.
            text.into_any_element()
        } else {
            let window_id = window.window_handle().window_id();
            let id = next_anonymous_text_id(window_id, self.caller, cx);
            AccessibleTextElement {
                id,
                caller: self.caller,
                window_id,
                child: text.into_any_element(),
                value: self.value,
            }
            .into_any_element()
        }
    }
}

/// Accessible label wrapper for single-line and wrapped [`Text`] when no explicit element ID is
/// supplied. Assigns a caller-derived, per-frame-unique `ElementId` so GPUI's AccessKit builder
/// (`Drawable::prepaint`) includes the `Role::Label` node instead of skipping it.
struct AccessibleTextElement {
    id: ElementId,
    caller: &'static Location<'static>,
    window_id: WindowId,
    child: AnyElement,
    value: SharedString,
}

impl Element for AccessibleTextElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        Some(self.caller)
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Label)
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        node.set_value(self.value.to_string());
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        mark_anonymous_text_frame_painted(self.window_id, cx);
        self.child.paint(window, cx);
    }
}
