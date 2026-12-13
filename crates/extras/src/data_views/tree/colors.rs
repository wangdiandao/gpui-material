use gpui::Hsla;
use gpui_material_foundation::color;
use gpui_material_theme::{ColorRole, ColorScheme, DISABLED_CONTENT_OPACITY};

/// Optional per-instance color overrides for [`super::Tree`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreeColors {
    /// Outer container fill (defaults to `SurfaceContainerLow`).
    pub container: Option<Hsla>,
    /// Outer container border color (defaults to `OutlineVariant`).
    pub border: Option<Hsla>,
    /// Default row label color (defaults to `OnSurface`).
    pub content: Option<Hsla>,
    /// Default icon and chevron color (defaults to `OnSurfaceVariant`).
    pub icon: Option<Hsla>,
    /// Selected row pill fill (defaults to `SecondaryContainer`).
    pub selected_container: Option<Hsla>,
    /// Selected row label, icon, and state-layer ink color (defaults to `OnSecondaryContainer`).
    pub selected_content: Option<Hsla>,
    /// Disabled row label and icon color (defaults to `OnSurface` at 38% opacity).
    pub disabled_content: Option<Hsla>,
}

pub(super) struct ResolvedTreeColors {
    pub(super) container: Hsla,
    pub(super) border: Hsla,
    pub(super) content: Hsla,
    pub(super) icon: Hsla,
    pub(super) selected_container: Hsla,
    pub(super) selected_content: Hsla,
    pub(super) disabled_content: Hsla,
    pub(super) focus_ring: Hsla,
}

impl TreeColors {
    pub(super) fn resolve(self, scheme: &ColorScheme) -> ResolvedTreeColors {
        let tone = |role| color(scheme.color(role));
        ResolvedTreeColors {
            container: self
                .container
                .unwrap_or_else(|| tone(ColorRole::SurfaceContainerLow)),
            border: self
                .border
                .unwrap_or_else(|| tone(ColorRole::OutlineVariant)),
            content: self.content.unwrap_or_else(|| tone(ColorRole::OnSurface)),
            icon: self
                .icon
                .unwrap_or_else(|| tone(ColorRole::OnSurfaceVariant)),
            selected_container: self
                .selected_container
                .unwrap_or_else(|| tone(ColorRole::SecondaryContainer)),
            selected_content: self
                .selected_content
                .unwrap_or_else(|| tone(ColorRole::OnSecondaryContainer)),
            disabled_content: self
                .disabled_content
                .unwrap_or_else(|| tone(ColorRole::OnSurface).opacity(DISABLED_CONTENT_OPACITY)),
            focus_ring: tone(ColorRole::Secondary),
        }
    }
}
