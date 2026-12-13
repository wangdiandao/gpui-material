use gpui::{Hsla, transparent_black};
use gpui_material_foundation::color;
use gpui_material_theme::{ColorRole, ColorScheme, DISABLED_CONTENT_OPACITY};

/// Optional per-instance color overrides for [`super::DataTable`].
///
/// Any `None` field falls back to the active window [`gpui_material_theme::MaterialTheme`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataTableColors {
    /// Outer table container fill (defaults to `SurfaceContainerLow`).
    pub container: Option<Hsla>,
    /// Header strip fill (defaults to `SurfaceContainer`).
    pub header_container: Option<Hsla>,
    /// Header label color (defaults to `OnSurfaceVariant`).
    pub header_content: Option<Hsla>,
    /// Default body row fill (defaults to transparent over `container`).
    pub row_container: Option<Hsla>,
    /// Alternate row fill when [`super::DataTable::striped`] is enabled (defaults to `SurfaceContainerLowest`).
    pub striped_row_container: Option<Hsla>,
    /// Default body cell text color (defaults to `OnSurface`).
    pub row_content: Option<Hsla>,
    /// Selected row fill (defaults to `SecondaryContainer`).
    pub selected_row_container: Option<Hsla>,
    /// Selected row text and state-layer ink color (defaults to `OnSecondaryContainer`).
    pub selected_row_content: Option<Hsla>,
    /// Disabled row or header content color (defaults to `OnSurface` at 38% opacity).
    pub disabled_content: Option<Hsla>,
    /// Row divider color (defaults to `OutlineVariant`).
    pub divider: Option<Hsla>,
    /// Outer container border color (defaults to `OutlineVariant`).
    pub border: Option<Hsla>,
    /// Caption text color (defaults to `OnSurfaceVariant`).
    pub caption: Option<Hsla>,
    /// Active sort indicator icon tint (defaults to `Primary`).
    pub sort_indicator: Option<Hsla>,
}

#[derive(Clone, Copy)]
pub(super) struct ResolvedTableColors {
    pub container: Hsla,
    pub header_container: Hsla,
    pub header_content: Hsla,
    pub row_container: Hsla,
    pub striped_row_container: Hsla,
    pub row_content: Hsla,
    pub muted_content: Hsla,
    pub selected_row_container: Hsla,
    pub selected_row_content: Hsla,
    pub disabled_content: Hsla,
    pub divider: Hsla,
    pub border: Hsla,
    pub caption: Hsla,
    pub sort_indicator: Hsla,
    pub focus_ring: Hsla,
    pub resize_indicator: Hsla,
}

impl DataTableColors {
    pub(super) fn resolve(self, scheme: &ColorScheme) -> ResolvedTableColors {
        let tone = |role| color(scheme.color(role));
        ResolvedTableColors {
            container: self
                .container
                .unwrap_or_else(|| tone(ColorRole::SurfaceContainerLow)),
            header_container: self
                .header_container
                .unwrap_or_else(|| tone(ColorRole::SurfaceContainer)),
            header_content: self
                .header_content
                .unwrap_or_else(|| tone(ColorRole::OnSurfaceVariant)),
            row_container: self.row_container.unwrap_or_else(transparent_black),
            striped_row_container: self
                .striped_row_container
                .unwrap_or_else(|| tone(ColorRole::SurfaceContainerLowest)),
            row_content: self
                .row_content
                .unwrap_or_else(|| tone(ColorRole::OnSurface)),
            muted_content: tone(ColorRole::OnSurfaceVariant),
            selected_row_container: self
                .selected_row_container
                .unwrap_or_else(|| tone(ColorRole::SecondaryContainer)),
            selected_row_content: self
                .selected_row_content
                .unwrap_or_else(|| tone(ColorRole::OnSecondaryContainer)),
            disabled_content: self
                .disabled_content
                .unwrap_or_else(|| tone(ColorRole::OnSurface).opacity(DISABLED_CONTENT_OPACITY)),
            divider: self
                .divider
                .unwrap_or_else(|| tone(ColorRole::OutlineVariant)),
            border: self
                .border
                .unwrap_or_else(|| tone(ColorRole::OutlineVariant)),
            caption: self
                .caption
                .unwrap_or_else(|| tone(ColorRole::OnSurfaceVariant)),
            sort_indicator: self
                .sort_indicator
                .unwrap_or_else(|| tone(ColorRole::Primary)),
            focus_ring: tone(ColorRole::Secondary),
            resize_indicator: tone(ColorRole::Primary),
        }
    }
}
