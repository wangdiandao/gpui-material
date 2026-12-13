use gpui::Hsla;
use gpui_material_foundation::color;
use gpui_material_theme::{ColorRole, DISABLED_CONTENT_OPACITY, MaterialTheme};

use crate::control_style::mix_color;

use super::{super::tabs::TabVariant, NavigationItem, Presentation};

pub(super) struct ItemPalette {
    pub(super) icon_color: Hsla,
    pub(super) label_color: Hsla,
    pub(super) selected_indicator: Hsla,
    pub(super) state_layer: Hsla,
}

pub(super) fn resolve_palette(
    presentation: Presentation,
    selection: f32,
    tab_content: Option<Hsla>,
    styled_item: bool,
    theme: &MaterialTheme,
    item: &NavigationItem,
    horizontal: bool,
) -> ItemPalette {
    let tone = |role| color(theme.colors.color(role));
    let selection = selection.clamp(0., 1.);
    let active_foreground_role = match presentation {
        Presentation::Tabs(TabVariant::Primary, _) => ColorRole::Primary,
        Presentation::Tabs(TabVariant::Secondary, _) => ColorRole::OnSurface,
        _ => ColorRole::Secondary,
    };
    let active_icon_role = if !presentation.is_tab() {
        ColorRole::OnSecondaryContainer
    } else {
        active_foreground_role
    };
    let active_label_role = if !presentation.is_tab() && horizontal {
        ColorRole::OnSecondaryContainer
    } else {
        active_foreground_role
    };
    let active_state_layer_role = match presentation {
        Presentation::Tabs(TabVariant::Primary, _) => ColorRole::Primary,
        Presentation::Tabs(TabVariant::Secondary, _) => ColorRole::OnSurface,
        _ => ColorRole::OnSecondaryContainer,
    };
    let bar = presentation.item_colors();
    let fallback = bar.and_then(|colors| colors.content).or(tab_content);
    let (icon_color, label_color, selected_indicator) = if styled_item {
        let colors = item.colors;
        let resolve = |selected_color: Option<Hsla>,
                       unselected: Option<Hsla>,
                       disabled: Option<Hsla>,
                       active_role| {
            let unselected = unselected
                .or(fallback)
                .unwrap_or_else(|| tone(ColorRole::OnSurfaceVariant));
            if item.disabled {
                disabled.unwrap_or_else(|| unselected.opacity(DISABLED_CONTENT_OPACITY))
            } else {
                let selected = selected_color
                    .or(fallback)
                    .unwrap_or_else(|| tone(active_role));
                mix_color(unselected, selected, selection)
            }
        };
        let icon = resolve(
            colors.selected_icon,
            colors.unselected_icon,
            colors.disabled_icon,
            active_icon_role,
        );
        let label = resolve(
            if horizontal {
                colors.selected_label_start
            } else {
                colors.selected_label_top
            },
            colors.unselected_label,
            colors.disabled_label,
            active_label_role,
        );
        let selected_indicator = colors
            .selected_indicator
            .unwrap_or_else(|| tone(ColorRole::SecondaryContainer));
        (
            icon,
            label,
            selected_indicator.opacity(if item.disabled {
                DISABLED_CONTENT_OPACITY
            } else {
                1.
            }),
        )
    } else {
        let unselected = tone(ColorRole::OnSurfaceVariant);
        (
            mix_color(unselected, tone(active_icon_role), selection),
            mix_color(unselected, tone(active_label_role), selection),
            tone(ColorRole::SecondaryContainer),
        )
    };
    let state_layer = mix_color(
        tone(ColorRole::OnSurface),
        tone(active_state_layer_role),
        selection,
    );
    ItemPalette {
        icon_color,
        label_color,
        selected_indicator,
        state_layer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation::items::{
        NavigationBarArrangement, NavigationBarColors, NavigationBarLayout,
    };
    use crate::navigation::rail::{NavigationRailArrangement, RailPresentation};
    use gpui::px;
    use gpui_material_theme::Appearance;

    #[test]
    fn horizontal_nav_bar_and_expanded_rail_use_on_secondary_container_for_active_label() {
        let theme = MaterialTheme::baseline(Appearance::Light);
        let on_secondary_container = color(theme.colors.color(ColorRole::OnSecondaryContainer));
        let secondary = color(theme.colors.color(ColorRole::Secondary));
        let item = NavigationItem::new("home", "Home");

        let bar_vertical = resolve_palette(
            Presentation::Bar {
                layout: NavigationBarLayout::Vertical,
                arrangement: NavigationBarArrangement::EqualWeight,
                colors: NavigationBarColors::default(),
            },
            1.0,
            None,
            false,
            &theme,
            &item,
            false,
        );
        assert_eq!(bar_vertical.label_color, secondary);
        assert_eq!(bar_vertical.icon_color, on_secondary_container);

        let bar_horizontal = resolve_palette(
            Presentation::Bar {
                layout: NavigationBarLayout::Horizontal,
                arrangement: NavigationBarArrangement::EqualWeight,
                colors: NavigationBarColors::default(),
            },
            1.0,
            None,
            false,
            &theme,
            &item,
            true,
        );
        assert_eq!(bar_horizontal.label_color, on_secondary_container);
        assert_eq!(bar_horizontal.icon_color, on_secondary_container);

        let rail_expanded = resolve_palette(
            Presentation::Rail(RailPresentation {
                expanded: true,
                arrangement: NavigationRailArrangement::Start,
                spacing: px(4.),
                content: None,
            }),
            1.0,
            None,
            true,
            &theme,
            &item,
            true,
        );
        assert_eq!(rail_expanded.label_color, on_secondary_container);
        assert_eq!(rail_expanded.icon_color, on_secondary_container);
    }
}
