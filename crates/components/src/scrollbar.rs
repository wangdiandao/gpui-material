use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, Pixels, Size, Window, px,
};
use gpui_base::{ScrollbarHandle, ScrollbarStyles};
use gpui_material_foundation::{current_base_theme, current_material_theme, is_bounds_visible};
use gpui_material_theme::Direction;

/// Scrollbar axes supported by [`Scrollbar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollbarAxis {
    /// Vertical scrollbar only (default).
    #[default]
    Vertical,
    /// Horizontal scrollbar only.
    Horizontal,
    /// Both vertical and horizontal scrollbars.
    Both,
}

impl From<Axis> for ScrollbarAxis {
    fn from(axis: Axis) -> Self {
        match axis {
            Axis::Vertical => Self::Vertical,
            Axis::Horizontal => Self::Horizontal,
        }
    }
}

impl ScrollbarAxis {
    /// Returns `true` if only the vertical axis is enabled.
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Vertical)
    }

    /// Returns `true` if only the horizontal axis is enabled.
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Horizontal)
    }

    /// Returns `true` if both vertical and horizontal axes are enabled.
    pub const fn is_both(self) -> bool {
        matches!(self, Self::Both)
    }

    /// Returns `true` if the vertical axis is included.
    pub const fn has_vertical(self) -> bool {
        matches!(self, Self::Vertical | Self::Both)
    }

    /// Returns `true` if the horizontal axis is included.
    pub const fn has_horizontal(self) -> bool {
        matches!(self, Self::Horizontal | Self::Both)
    }

    pub(crate) const fn to_base(self) -> gpui_base::ScrollbarAxis {
        match self {
            Self::Vertical => gpui_base::ScrollbarAxis::Vertical,
            Self::Horizontal => gpui_base::ScrollbarAxis::Horizontal,
            Self::Both => gpui_base::ScrollbarAxis::Both,
        }
    }
}

/// Visibility behavior for an interactive [`Scrollbar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollbarMode {
    /// Reveal while scrolling or dragging and fade out after idle (default).
    #[default]
    Scrolling,
    /// Reveal when hovering over the scrollbar track or thumb.
    Hover,
    /// Stay visible whenever content overflows the viewport.
    Always,
}

impl ScrollbarMode {
    pub(crate) const fn to_base(self) -> gpui_base::ScrollbarMode {
        match self {
            Self::Scrolling => gpui_base::ScrollbarMode::Scrolling,
            Self::Hover => gpui_base::ScrollbarMode::Hover,
            Self::Always => gpui_base::ScrollbarMode::Always,
        }
    }
}

/// Edge placement for [`Scrollbar`] tracks inside the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollbarPlacement {
    /// Logical trailing edge for vertical (right in LTR, left in RTL) and bottom
    /// edge for horizontal (default).
    #[default]
    Logical,
    /// Physical right edge for vertical, bottom edge for horizontal.
    BottomRight,
    /// Physical left edge for vertical, bottom edge for horizontal.
    BottomLeft,
    /// Physical right edge for vertical, top edge for horizontal.
    TopRight,
    /// Physical left edge for vertical, top edge for horizontal.
    TopLeft,
}

impl ScrollbarPlacement {
    pub(crate) const fn resolve(self, direction: Direction) -> gpui_base::ScrollbarPlacement {
        match self {
            Self::Logical => match direction {
                Direction::Ltr => gpui_base::ScrollbarPlacement::BottomRight,
                Direction::Rtl => gpui_base::ScrollbarPlacement::BottomLeft,
            },
            Self::BottomRight => gpui_base::ScrollbarPlacement::BottomRight,
            Self::BottomLeft => gpui_base::ScrollbarPlacement::BottomLeft,
            Self::TopRight => gpui_base::ScrollbarPlacement::TopRight,
            Self::TopLeft => gpui_base::ScrollbarPlacement::TopLeft,
        }
    }
}

/// Optional color overrides for an interactive [`Scrollbar`].
///
/// Omitted fields inherit the Material 3 state colors projected by
/// `project_base_theme` / `current_base_theme`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollbarColors {
    /// Resting thumb fill color (default: `OnSurfaceVariant` at 38% opacity).
    pub thumb: Option<Hsla>,
    /// Hovered thumb fill color (default: `OnSurfaceVariant` at 56% opacity).
    pub thumb_hover: Option<Hsla>,
    /// Dragged/active thumb fill color (default: `OnSurfaceVariant` at 72% opacity).
    pub thumb_active: Option<Hsla>,
    /// Resting track fill color (default: transparent).
    pub track: Option<Hsla>,
    /// Hovered track fill color (default: `OnSurface` at `StateLayer::Hover` opacity).
    pub track_hover: Option<Hsla>,
    /// Active/thumb-hovered track fill color (default: `OnSurface` at `StateLayer::Pressed` opacity).
    pub track_active: Option<Hsla>,
}

/// Dimension and corner-radius overrides for an interactive [`Scrollbar`].
/// Lengths are in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarStyle {
    /// Cross-axis track hit-test width. Defaults to `12 px`.
    pub track_width: Pixels,
    /// Resting thumb thickness. Defaults to `4 px`.
    pub thumb_width: Pixels,
    /// Expanded thumb thickness when hovered or dragged. Defaults to `8 px`.
    pub thumb_active_width: Pixels,
    /// Inset from the viewport edge to the thumb. Defaults to `2 px`.
    pub thumb_inset: Pixels,
    /// Corner radius of the thumb. Defaults to `CornerRole::Full` (`9999 px`, clamped to half width).
    pub thumb_radius: Pixels,
    /// Minimum thumb length along the scroll axis. Defaults to `24 px`.
    pub thumb_min_length: Pixels,
}

impl Default for ScrollbarStyle {
    fn default() -> Self {
        Self {
            track_width: px(12.),
            thumb_width: px(4.),
            thumb_active_width: px(8.),
            thumb_inset: px(2.),
            thumb_radius: px(9999.),
            thumb_min_length: px(24.),
        }
    }
}

impl ScrollbarStyle {
    fn sanitize(self) -> Self {
        let defaults = Self::default();
        let positive = |value: Pixels, fallback: Pixels| {
            let raw = f32::from(value);
            if raw.is_finite() && raw > 0. {
                value
            } else {
                fallback
            }
        };
        let non_negative = |value: Pixels, fallback: Pixels| {
            let raw = f32::from(value);
            if raw.is_finite() && raw >= 0. {
                value
            } else {
                fallback
            }
        };
        Self {
            track_width: positive(self.track_width, defaults.track_width),
            thumb_width: positive(self.thumb_width, defaults.thumb_width),
            thumb_active_width: positive(self.thumb_active_width, defaults.thumb_active_width),
            thumb_inset: non_negative(self.thumb_inset, defaults.thumb_inset),
            thumb_radius: non_negative(self.thumb_radius, defaults.thumb_radius),
            thumb_min_length: positive(self.thumb_min_length, defaults.thumb_min_length),
        }
    }
}

/// An interactive Material 3 scrollbar wrapping `gpui_base::Scrollbar`.
///
/// Supports hover expansion, thumb dragging, track click-to-jump, touch drag,
/// automatic RTL placement (`ScrollbarPlacement::Logical`), local `ThemeScope`
/// colors, `MotionScheme` timing, and 0 fps protection when hidden, clipped
/// off-screen, non-overflowing, or under reduced motion.
///
/// Mount it after the scroll viewport as an overlay sibling inside the same
/// `relative()` parent container. For a non-interactive, paint-only scroll
/// position indicator, use [`crate::DisplayScrollbar`].
pub struct Scrollbar {
    id: ElementId,
    axis: ScrollbarAxis,
    placement: ScrollbarPlacement,
    mode: Option<ScrollbarMode>,
    colors: ScrollbarColors,
    style: Option<ScrollbarStyle>,
    scroll_size: Option<Size<Pixels>>,
    viewport_bounds: Option<Bounds<Pixels>>,
    use_layout_bounds: bool,
    max_fps: Option<usize>,
    handle: Rc<dyn ScrollbarHandle>,
    base: Option<gpui_base::Scrollbar>,
}

impl Scrollbar {
    /// Creates an interactive scrollbar bound to `handle` (`ScrollHandle`,
    /// `UniformListScrollHandle`, `ListState`, or any [`ScrollbarHandle`]).
    pub fn new(
        id: impl Into<ElementId>,
        axis: impl Into<ScrollbarAxis>,
        handle: &(impl ScrollbarHandle + Clone),
    ) -> Self {
        let axis = axis.into();
        let base = gpui_base::Scrollbar::new(handle)
            .id("base")
            .axis(axis.to_base());
        Self {
            id: id.into(),
            axis,
            placement: ScrollbarPlacement::default(),
            mode: None,
            colors: ScrollbarColors::default(),
            style: None,
            scroll_size: None,
            viewport_bounds: None,
            use_layout_bounds: false,
            max_fps: None,
            handle: Rc::new(handle.clone()),
            base: Some(base),
        }
    }

    /// Creates an interactive vertical scrollbar bound to `handle`.
    pub fn vertical(id: impl Into<ElementId>, handle: &(impl ScrollbarHandle + Clone)) -> Self {
        Self::new(id, ScrollbarAxis::Vertical, handle)
    }

    /// Creates an interactive horizontal scrollbar bound to `handle`.
    pub fn horizontal(id: impl Into<ElementId>, handle: &(impl ScrollbarHandle + Clone)) -> Self {
        Self::new(id, ScrollbarAxis::Horizontal, handle)
    }

    /// Creates interactive vertical and horizontal scrollbars bound to `handle`.
    pub fn both(id: impl Into<ElementId>, handle: &(impl ScrollbarHandle + Clone)) -> Self {
        Self::new(id, ScrollbarAxis::Both, handle)
    }

    /// Sets which scroll axes are rendered.
    pub fn axis(mut self, axis: impl Into<ScrollbarAxis>) -> Self {
        let axis = axis.into();
        self.axis = axis;
        if let Some(base) = self.base.take() {
            self.base = Some(base.axis(axis.to_base()));
        }
        self
    }

    /// Sets the visibility behavior (`Scrolling`, `Hover`, or `Always`).
    ///
    /// When unset, inherits the active Base theme's scrollbar mode (defaulting
    /// to [`ScrollbarMode::Scrolling`]).
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Sets track edge placement. Defaults to [`ScrollbarPlacement::Logical`],
    /// which mirrors the vertical track to the left in RTL windows and scopes.
    pub fn placement(mut self, placement: ScrollbarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Overrides individual Material scrollbar state colors.
    pub fn colors(mut self, colors: ScrollbarColors) -> Self {
        self.colors = colors;
        self
    }

    /// Overrides scrollbar track/thumb dimensions and corner radius.
    pub fn style(mut self, style: ScrollbarStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Overrides the scrollable content size instead of reading it from the handle.
    pub fn scroll_size(mut self, size: Size<Pixels>) -> Self {
        self.scroll_size = Some(size);
        if let Some(base) = self.base.take() {
            self.base = Some(base.scroll_size(size));
        }
        self
    }

    /// Overrides the viewport bounds that this scrollbar overlays.
    pub fn viewport_bounds(mut self, bounds: Bounds<Pixels>) -> Self {
        self.viewport_bounds = Some(bounds);
        if let Some(base) = self.base.take() {
            self.base = Some(base.viewport_bounds(bounds));
        }
        self
    }

    /// Uses this element's own layout bounds as its viewport bounds instead of
    /// querying [`ScrollbarHandle::viewport_bounds`].
    pub fn viewport_from_layout(mut self) -> Self {
        self.use_layout_bounds = true;
        if let Some(base) = self.base.take() {
            self.base = Some(base.viewport_from_layout());
        }
        self
    }

    /// Limits drag-update notifications to `max_fps` (clamped to `30..=120`).
    pub fn max_fps(mut self, max_fps: usize) -> Self {
        self.max_fps = Some(max_fps);
        if let Some(base) = self.base.take() {
            self.base = Some(base.max_fps(max_fps));
        }
        self
    }

    fn apply_overrides(&self, mut styles: ScrollbarStyles) -> ScrollbarStyles {
        let colors = self.colors;
        if let Some(bg) = colors.track {
            styles = styles.track(|t| t.bg(bg));
        }
        if let Some(bg) = colors.track_hover {
            styles = styles.track_hover(|t| t.bg(bg));
        }
        if let Some(bg) = colors.track_active {
            styles = styles.track_active(|t| t.bg(bg));
        }
        if let Some(bg) = colors.thumb {
            styles = styles.thumb(|t| t.bg(bg));
        }
        if let Some(bg) = colors.thumb_hover {
            styles = styles.thumb_hover(|t| t.bg(bg));
        }
        if let Some(bg) = colors.thumb_active {
            styles = styles.thumb_active(|t| t.bg(bg));
        }
        if let Some(style) = self.style.map(ScrollbarStyle::sanitize) {
            styles = styles
                .track(|t| t.width(style.track_width))
                .track_hover(|t| t.width(style.track_width))
                .track_active(|t| t.width(style.track_width))
                .thumb(|t| {
                    t.width(style.thumb_width)
                        .inset(style.thumb_inset)
                        .radius(style.thumb_radius)
                        .min_length(style.thumb_min_length)
                })
                .thumb_hover(|t| {
                    t.width(style.thumb_active_width)
                        .inset(style.thumb_inset)
                        .radius(style.thumb_radius)
                        .min_length(style.thumb_min_length)
                })
                .thumb_active(|t| {
                    t.width(style.thumb_active_width)
                        .inset(style.thumb_inset)
                        .radius(style.thumb_radius)
                        .min_length(style.thumb_min_length)
                });
        }
        styles
    }

    fn resolved_viewport_bounds(&self, layout_bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        self.viewport_bounds.unwrap_or_else(|| {
            if self.use_layout_bounds {
                layout_bounds
            } else {
                self.handle.viewport_bounds()
            }
        })
    }

    fn overflows(&self, viewport_size: Size<Pixels>) -> bool {
        let content_size = self
            .scroll_size
            .unwrap_or_else(|| self.handle.content_size());
        let vertical = self.axis.has_vertical() && content_size.height > viewport_size.height;
        let horizontal = self.axis.has_horizontal() && content_size.width > viewport_size.width;
        vertical || horizontal
    }
}

#[doc(hidden)]
pub struct ScrollbarRequestLayoutState {
    inner: AnyElement,
}

#[doc(hidden)]
pub struct ScrollbarPrepaintState {
    visible: bool,
}

impl Element for Scrollbar {
    type RequestLayoutState = ScrollbarRequestLayoutState;
    type PrepaintState = ScrollbarPrepaintState;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let direction = current_material_theme(window, cx).layout.direction;
        let base_theme = current_base_theme(window, cx);
        let placement = self.placement.resolve(direction);
        let mode = self
            .mode
            .map(ScrollbarMode::to_base)
            .unwrap_or_else(|| base_theme.scrollbar.mode());
        let styles = self.apply_overrides(base_theme.scrollbar.styles().clone());
        let mut base = self
            .base
            .take()
            .expect("Scrollbar::request_layout called once per frame")
            .placement(placement)
            .mode(mode)
            .styles(move |_| styles);
        if let Some(max_fps) = self.max_fps {
            base = base.max_fps(max_fps);
        }
        let mut inner = base.into_any_element();
        let layout_id = inner.request_layout(window, cx);
        (layout_id, ScrollbarRequestLayoutState { inner })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout_state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let viewport = self.resolved_viewport_bounds(bounds);
        if !is_bounds_visible(viewport, window) || !self.overflows(viewport.size) {
            return ScrollbarPrepaintState { visible: false };
        }
        layout_state.inner.prepaint(window, cx);
        ScrollbarPrepaintState { visible: true }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        layout_state: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if prepaint.visible {
            layout_state.inner.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_placement_and_style_sanitize_preserve_material_contracts() {
        assert_eq!(ScrollbarAxis::from(Axis::Vertical), ScrollbarAxis::Vertical);
        assert_eq!(
            ScrollbarAxis::from(Axis::Horizontal),
            ScrollbarAxis::Horizontal
        );
        assert!(ScrollbarAxis::Both.has_vertical());
        assert!(ScrollbarAxis::Both.has_horizontal());
        assert!(!ScrollbarAxis::Vertical.has_horizontal());
        assert!(!ScrollbarAxis::Horizontal.has_vertical());

        assert_eq!(
            ScrollbarPlacement::Logical.resolve(Direction::Ltr),
            gpui_base::ScrollbarPlacement::BottomRight
        );
        assert_eq!(
            ScrollbarPlacement::Logical.resolve(Direction::Rtl),
            gpui_base::ScrollbarPlacement::BottomLeft
        );
        assert_eq!(
            ScrollbarPlacement::TopLeft.resolve(Direction::Ltr),
            gpui_base::ScrollbarPlacement::TopLeft
        );

        let defaults = ScrollbarStyle::default();
        let malformed = ScrollbarStyle {
            track_width: px(-4.),
            thumb_width: px(f32::NAN),
            thumb_active_width: px(0.),
            thumb_inset: px(-1.),
            thumb_radius: px(f32::INFINITY),
            thumb_min_length: px(f32::NEG_INFINITY),
        };
        assert_eq!(malformed.sanitize(), defaults);

        let zero_inset_and_radius = ScrollbarStyle {
            thumb_inset: px(0.),
            thumb_radius: px(0.),
            ..defaults
        };
        assert_eq!(zero_inset_and_radius.sanitize(), zero_inset_and_radius);
    }
}
