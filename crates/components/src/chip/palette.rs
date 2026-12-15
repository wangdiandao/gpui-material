use gpui::{App, ElementId, Hsla, Pixels, Window, px};
use gpui_material_foundation::{
    animate, color, current_material_theme, mix_color, sanitize_non_negative_px,
};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY, Elevation,
    MotionKind, MotionSpeed,
};

use crate::SemanticTone;
use crate::action::{ActionLayout, ActionStyle, DisabledStyle};
use crate::control_style::{
    ButtonColors, ButtonStyle, ControlBorder, ControlElevations, ControlShapes,
};

use super::{ChipColors, ChipVariant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ChipToneRoles {
    foreground: ColorRole,
    leading: ColorRole,
    trailing: ColorRole,
    selected_container: ColorRole,
    border: ColorRole,
}

fn chip_tone_roles(
    variant: ChipVariant,
    selected: bool,
    tonal: bool,
    tone: SemanticTone,
) -> ChipToneRoles {
    use ColorRole::*;
    if let Some((role, _, container, on_container)) = tone.roles() {
        let fg = if selected { on_container } else { role };
        ChipToneRoles {
            foreground: fg,
            leading: fg,
            trailing: fg,
            selected_container: container,
            border: role,
        }
    } else {
        ChipToneRoles {
            foreground: if selected {
                OnSecondaryContainer
            } else if variant == ChipVariant::Assist {
                OnSurface
            } else {
                OnSurfaceVariant
            },
            leading: match (variant, selected, tonal) {
                (ChipVariant::Input, false, _) | (ChipVariant::Filter, false, true) => {
                    OnSurfaceVariant
                }
                (ChipVariant::Filter | ChipVariant::Input, true, _) => OnSecondaryContainer,
                _ => Primary,
            },
            trailing: if selected {
                OnSecondaryContainer
            } else {
                OnSurfaceVariant
            },
            selected_container: SecondaryContainer,
            border: OutlineVariant,
        }
    }
}

fn default_idle_container_role(
    elevated: bool,
    tonal: bool,
    tone: SemanticTone,
    selected_container: ColorRole,
) -> (ColorRole, f32) {
    if elevated {
        (ColorRole::SurfaceContainerLow, 1.)
    } else if tonal {
        if tone == SemanticTone::Default {
            (ColorRole::SurfaceContainerHigh, 1.)
        } else {
            (selected_container, 0.35)
        }
    } else {
        (selected_container, 0.)
    }
}

fn default_disabled_container_opacity(selected: bool, elevated: bool, tonal: bool) -> f32 {
    if selected || elevated || tonal {
        DISABLED_CONTAINER_OPACITY
    } else {
        0.
    }
}

fn resolve_border_width(
    border: Option<ControlBorder>,
    elevated: bool,
    selected: bool,
    tonal: bool,
) -> Pixels {
    border.map_or(px(f32::from(!elevated && !selected && !tonal)), |border| {
        sanitize_non_negative_px(border.width)
    })
}

#[derive(Clone, Copy)]
pub(super) struct ChipPalette {
    pub(super) foreground: ColorRole,
    pub(super) label: Hsla,
    pub(super) leading: Hsla,
    pub(super) trailing: Hsla,
    pub(super) container: Hsla,
    pub(super) border_color: Hsla,
    pub(super) border_width: Pixels,
    pub(super) selection: f32,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_palette(
    id: &ElementId,
    variant: ChipVariant,
    selectable: bool,
    selected: bool,
    tonal: bool,
    tone: SemanticTone,
    elevated: bool,
    disabled: bool,
    chip_colors: ChipColors,
    border: Option<ControlBorder>,
    window: &mut Window,
    cx: &mut App,
) -> ChipPalette {
    use ColorRole::*;
    let colors = chip_colors.for_state(disabled, selected);
    let roles = chip_tone_roles(variant, selected, tonal, tone);
    let foreground = roles.foreground;
    let (on_surface, label, leading, trailing, idle, checked, border_color, effects) = {
        let theme = current_material_theme(window, cx);
        let theme_color = |role| color(theme.colors.color(role));
        let on_surface = theme_color(OnSurface);
        let label = colors.label.unwrap_or_else(|| {
            if disabled {
                on_surface.opacity(DISABLED_CONTENT_OPACITY)
            } else {
                theme_color(foreground)
            }
        });
        let leading = colors.leading.unwrap_or_else(|| {
            if disabled {
                on_surface.opacity(DISABLED_CONTENT_OPACITY)
            } else {
                theme_color(roles.leading)
            }
        });
        let trailing = colors.trailing.unwrap_or_else(|| {
            if disabled {
                on_surface.opacity(DISABLED_CONTENT_OPACITY)
            } else {
                theme_color(roles.trailing)
            }
        });
        let idle = chip_colors.enabled.container.unwrap_or_else(|| {
            let (role, opacity) =
                default_idle_container_role(elevated, tonal, tone, roles.selected_container);
            let pigment = theme_color(role);
            if opacity < 1. {
                pigment.opacity(opacity)
            } else {
                pigment
            }
        });
        let checked = chip_colors
            .selected
            .container
            .unwrap_or_else(|| theme_color(roles.selected_container));
        let border_color = colors
            .border
            .or(border.map(|border| border.color))
            .unwrap_or_else(|| {
                if disabled {
                    on_surface.opacity(DISABLED_CONTAINER_OPACITY)
                } else {
                    theme_color(roles.border)
                }
            });
        let effects = theme.motion.spec(
            MotionKind::Effects,
            MotionSpeed::Fast,
            cx.reduce_motion() || disabled,
        );
        (
            on_surface,
            label,
            leading,
            trailing,
            idle,
            checked,
            border_color,
            effects,
        )
    };
    let selection = if selectable {
        animate(
            (id.clone(), "chip-tint"),
            f32::from(selected),
            effects,
            window,
            cx,
        )
        .clamp(0., 1.)
    } else {
        0.
    };
    let container = if disabled {
        colors.container.unwrap_or_else(|| {
            on_surface.opacity(default_disabled_container_opacity(
                selected, elevated, tonal,
            ))
        })
    } else if selection == 0. {
        idle
    } else if selection == 1. {
        checked
    } else {
        mix_color(idle, checked, selection)
    };
    let border_width = resolve_border_width(border, elevated, selected, tonal);
    ChipPalette {
        foreground,
        label,
        leading,
        trailing,
        container,
        border_color,
        border_width,
        selection,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_chip_style(
    variant: ChipVariant,
    selectable: bool,
    selected: bool,
    tonal: bool,
    elevated: bool,
    shapes: ControlShapes,
    foreground: ColorRole,
) -> ActionStyle {
    ActionStyle {
        background: None,
        background_color: None,
        foreground,
        disabled: DisabledStyle {
            foreground: ColorRole::OnSurface,
            background: None,
            outline: (ColorRole::OnSurface, DISABLED_CONTAINER_OPACITY),
        },
        height: 32.,
        min_width: 0.,
        corner: if tonal {
            CornerRole::Medium
        } else {
            CornerRole::Small
        },
        pressed_corner: CornerRole::Small,
        selected_corner: if tonal && selectable {
            Some(CornerRole::Full)
        } else if selectable && shapes.checked.is_some() {
            Some(CornerRole::Small)
        } else {
            None
        },
        corner_motion: (MotionKind::Spatial, MotionSpeed::Fast),
        outline: 0.,
        outline_role: ColorRole::OutlineVariant,
        elevation: if elevated {
            Elevation::Level1
        } else {
            Elevation::Level0
        },
        hover_elevation: if elevated {
            Elevation::Level2
        } else if selected && variant == ChipVariant::Filter {
            Elevation::Level1
        } else {
            Elevation::Level0
        },
    }
}

pub(super) fn resolve_chip_elevations(
    elevations: ControlElevations,
    container: Hsla,
) -> ControlElevations {
    if crate::has_visible_fill(container) {
        ControlElevations {
            dragged: elevations.dragged.or(Some(Elevation::Level4)),
            ..elevations
        }
    } else {
        ControlElevations {
            resting: elevations.resting.or(Some(Elevation::Level0)),
            hovered: elevations.hovered.or(Some(Elevation::Level0)),
            focused: elevations.focused.or(Some(Elevation::Level0)),
            pressed: elevations.pressed.or(Some(Elevation::Level0)),
            dragged: elevations.dragged.or(Some(Elevation::Level0)),
            disabled: elevations.disabled,
        }
    }
}

pub(super) fn build_chip_layout(
    split: bool,
    tab_stop: bool,
    dragged: bool,
    shapes: ControlShapes,
    elevations: ControlElevations,
    palette: ChipPalette,
) -> ActionLayout {
    let resolved_elevations = resolve_chip_elevations(elevations, palette.container);
    ActionLayout {
        tab_stop,
        dragged,
        appearance: ButtonStyle {
            shapes,
            colors: action_colors(
                palette.label,
                if split {
                    gpui::transparent_black()
                } else {
                    palette.container
                },
            ),
            border: (!split).then_some(ControlBorder {
                width: palette.border_width,
                color: palette.border_color,
            }),
            elevations: if split {
                ControlElevations::default()
            } else {
                resolved_elevations
            },
        },
        ..Default::default()
    }
}

pub(super) fn action_colors(label: Hsla, container: Hsla) -> ButtonColors {
    ButtonColors {
        container: Some(container),
        content: Some(label),
        disabled_container: Some(container),
        disabled_content: Some(label),
        checked_container: Some(container),
        checked_content: Some(label),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chip_tone_roles_map_semantic_tones_and_preserve_defaults() {
        use ColorRole::*;
        let default_assist =
            chip_tone_roles(ChipVariant::Assist, false, false, SemanticTone::Default);
        assert_eq!(default_assist.foreground, OnSurface);
        assert_eq!(default_assist.border, OutlineVariant);
        assert_eq!(default_assist.selected_container, SecondaryContainer);

        let default_selected =
            chip_tone_roles(ChipVariant::Filter, true, false, SemanticTone::Default);
        assert_eq!(default_selected.foreground, OnSecondaryContainer);
        assert_eq!(default_selected.leading, OnSecondaryContainer);
        assert_eq!(default_selected.trailing, OnSecondaryContainer);

        let input_selected =
            chip_tone_roles(ChipVariant::Input, true, false, SemanticTone::Default);
        assert_eq!(input_selected.foreground, OnSecondaryContainer);
        assert_eq!(input_selected.leading, OnSecondaryContainer);
        assert_eq!(input_selected.trailing, OnSecondaryContainer);

        for (tone, role, container, on_container) in [
            (
                SemanticTone::Danger,
                Error,
                ErrorContainer,
                OnErrorContainer,
            ),
            (
                SemanticTone::Success,
                Success,
                SuccessContainer,
                OnSuccessContainer,
            ),
            (
                SemanticTone::Warning,
                Warning,
                WarningContainer,
                OnWarningContainer,
            ),
            (SemanticTone::Info, Info, InfoContainer, OnInfoContainer),
        ] {
            let unselected = chip_tone_roles(ChipVariant::Filter, false, false, tone);
            assert_eq!(unselected.foreground, role);
            assert_eq!(unselected.leading, role);
            assert_eq!(unselected.trailing, role);
            assert_eq!(unselected.border, role);
            assert_eq!(unselected.selected_container, container);

            let selected = chip_tone_roles(ChipVariant::Filter, true, false, tone);
            assert_eq!(selected.foreground, on_container);
            assert_eq!(selected.leading, on_container);
            assert_eq!(selected.trailing, on_container);
            assert_eq!(selected.selected_container, container);
        }
    }

    #[test]
    fn tonal_resting_surface_border_disabled_and_style_defaults() {
        use ColorRole::*;

        // Tonal non-elevated default tone uses SurfaceContainerHigh with 0px border.
        assert_eq!(
            default_idle_container_role(false, true, SemanticTone::Default, SecondaryContainer),
            (SurfaceContainerHigh, 1.)
        );
        assert_eq!(resolve_border_width(None, false, false, true), px(0.));
        assert_eq!(default_disabled_container_opacity(false, false, true), 0.12);

        // Tonal non-elevated semantic tones use a 35% tint of their semantic container.
        for (tone, container) in [
            (SemanticTone::Danger, ErrorContainer),
            (SemanticTone::Success, SuccessContainer),
            (SemanticTone::Warning, WarningContainer),
            (SemanticTone::Info, InfoContainer),
        ] {
            assert_eq!(
                default_idle_container_role(false, true, tone, container),
                (container, 0.35)
            );
        }

        // Non-tonal flat chips keep transparent container, 0 disabled fill, and 1px outline.
        assert_eq!(
            default_idle_container_role(false, false, SemanticTone::Default, SecondaryContainer),
            (SecondaryContainer, 0.)
        );
        assert_eq!(resolve_border_width(None, false, false, false), px(1.));
        assert_eq!(default_disabled_container_opacity(false, false, false), 0.);

        // Elevated chips keep SurfaceContainerLow and 0px border regardless of tonal.
        for tonal in [false, true] {
            assert_eq!(
                default_idle_container_role(true, tonal, SemanticTone::Default, SecondaryContainer),
                (SurfaceContainerLow, 1.)
            );
            assert_eq!(resolve_border_width(None, true, false, tonal), px(0.));
            assert_eq!(default_disabled_container_opacity(false, true, tonal), 0.12);
        }

        // Explicit ControlBorder overrides tonal, elevated, and selected borderless defaults.
        let custom = Some(ControlBorder {
            width: px(2.),
            color: gpui::rgb(0x112233).into(),
        });
        assert_eq!(resolve_border_width(custom, false, false, true), px(2.));
        assert_eq!(resolve_border_width(custom, true, false, true), px(2.));
        assert_eq!(resolve_border_width(custom, false, true, true), px(2.));

        // Tonal corner defaults apply across all four ChipVariant values.
        for (variant, selectable) in [
            (ChipVariant::Assist, false),
            (ChipVariant::Filter, true),
            (ChipVariant::Input, true),
            (ChipVariant::Suggestion, false),
        ] {
            let tonal_style = build_chip_style(
                variant,
                selectable,
                false,
                true,
                false,
                ControlShapes::default(),
                OnSurface,
            );
            assert_eq!(tonal_style.corner, CornerRole::Medium);
            assert_eq!(
                tonal_style.selected_corner,
                selectable.then_some(CornerRole::Full)
            );

            let flat_style = build_chip_style(
                variant,
                selectable,
                false,
                false,
                false,
                ControlShapes::default(),
                OnSurface,
            );
            assert_eq!(flat_style.corner, CornerRole::Small);
            assert_eq!(flat_style.selected_corner, None);
        }
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn resolve_palette_applies_tonal_surface_borderless_defaults_and_overrides(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::{cell::Cell, rc::Rc};

        use crate::chip::ChipStateColors;
        use gpui::{Render, div, rgb};
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        struct PaletteProbe(Rc<Cell<bool>>);

        impl Render for PaletteProbe {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                let theme = current_material_theme(window, cx);
                let surface_high = color(theme.colors.color(ColorRole::SurfaceContainerHigh));
                let surface_low = color(theme.colors.color(ColorRole::SurfaceContainerLow));
                let on_surface_disabled =
                    color(theme.colors.color(ColorRole::OnSurface)).opacity(0.12);
                let danger_resting =
                    color(theme.colors.color(ColorRole::ErrorContainer)).opacity(0.35);

                // All four ChipVariant values honor tonal resting fill and 0px border.
                for (ix, variant) in [
                    ChipVariant::Assist,
                    ChipVariant::Filter,
                    ChipVariant::Input,
                    ChipVariant::Suggestion,
                ]
                .into_iter()
                .enumerate()
                {
                    let selectable = matches!(variant, ChipVariant::Filter | ChipVariant::Input);
                    let id = ElementId::from(("tonal-variant", ix));
                    let palette = resolve_palette(
                        &id,
                        variant,
                        selectable,
                        false,
                        true,
                        SemanticTone::Default,
                        false,
                        false,
                        ChipColors::default(),
                        None,
                        window,
                        cx,
                    );
                    assert!(
                        palette.container.a > 0.,
                        "{variant:?} tonal chip must have non-transparent resting container"
                    );
                    assert_eq!(palette.container, surface_high);
                    assert_eq!(palette.border_width, px(0.));

                    // Disabled tonal chip gets OnSurface 12% fill and 0px border.
                    let disabled_id = ElementId::from(("tonal-disabled", ix));
                    let disabled_palette = resolve_palette(
                        &disabled_id,
                        variant,
                        selectable,
                        false,
                        true,
                        SemanticTone::Default,
                        false,
                        true,
                        ChipColors::default(),
                        None,
                        window,
                        cx,
                    );
                    assert_eq!(disabled_palette.container, on_surface_disabled);
                    assert_eq!(disabled_palette.border_width, px(0.));

                    // Non-tonal flat chip preserves transparent container and 1px border.
                    let flat_id = ElementId::from(("flat-variant", ix));
                    let flat_palette = resolve_palette(
                        &flat_id,
                        variant,
                        selectable,
                        false,
                        false,
                        SemanticTone::Default,
                        false,
                        false,
                        ChipColors::default(),
                        None,
                        window,
                        cx,
                    );
                    assert_eq!(flat_palette.container.a, 0.);
                    assert_eq!(flat_palette.border_width, px(1.));
                }

                // Semantic tonal chip gets tinted resting container and 0px border.
                let semantic_palette = resolve_palette(
                    &ElementId::from("tonal-danger"),
                    ChipVariant::Filter,
                    true,
                    false,
                    true,
                    SemanticTone::Danger,
                    false,
                    false,
                    ChipColors::default(),
                    None,
                    window,
                    cx,
                );
                assert_eq!(semantic_palette.container, danger_resting);
                assert_eq!(semantic_palette.border_width, px(0.));

                // Elevated tonal chip preserves SurfaceContainerLow fill and 0px border.
                let elevated_palette = resolve_palette(
                    &ElementId::from("tonal-elevated"),
                    ChipVariant::Filter,
                    true,
                    false,
                    true,
                    SemanticTone::Default,
                    true,
                    false,
                    ChipColors::default(),
                    None,
                    window,
                    cx,
                );
                assert_eq!(elevated_palette.container, surface_low);
                assert_eq!(elevated_palette.border_width, px(0.));

                // Explicit .colors() and .border() override tonal defaults.
                let custom_bg: Hsla = rgb(0x336699).into();
                let custom_border_color: Hsla = rgb(0x994422).into();
                let overridden = resolve_palette(
                    &ElementId::from("tonal-override"),
                    ChipVariant::Assist,
                    false,
                    false,
                    true,
                    SemanticTone::Default,
                    false,
                    false,
                    ChipColors {
                        enabled: ChipStateColors {
                            container: Some(custom_bg),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    Some(ControlBorder {
                        width: px(2.),
                        color: custom_border_color,
                    }),
                    window,
                    cx,
                );
                assert_eq!(overridden.container, custom_bg);
                assert_eq!(overridden.border_width, px(2.));
                assert_eq!(overridden.border_color, custom_border_color);

                self.0.set(true);
                div()
            }
        }

        let verified = Rc::new(Cell::new(false));
        let flag = verified.clone();
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            cx.set_reduce_motion(true);
        });
        let (_, cx) = cx.add_window_view(move |_, _| PaletteProbe(flag));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        assert!(verified.get());
    }

    #[test]
    fn resolve_chip_elevations_suppresses_unset_elevations_for_transparent_containers() {
        let transparent = gpui::transparent_black();
        let opaque: Hsla = gpui::rgb(0x336699).into();
        let translucent = opaque.opacity(0.35);
        let nan_alpha = Hsla {
            h: 0.,
            s: 0.,
            l: 0.,
            a: f32::NAN,
        };

        // Transparent outlined unselected chip suppresses unset dragged/active elevations to Level0.
        for empty_bg in [transparent, nan_alpha] {
            let resolved = resolve_chip_elevations(ControlElevations::default(), empty_bg);
            assert_eq!(resolved.resting, Some(Elevation::Level0));
            assert_eq!(resolved.hovered, Some(Elevation::Level0));
            assert_eq!(resolved.focused, Some(Elevation::Level0));
            assert_eq!(resolved.pressed, Some(Elevation::Level0));
            assert_eq!(resolved.dragged, Some(Elevation::Level0));
            assert_eq!(resolved.disabled, None);
        }

        // Explicit caller overrides are preserved even on transparent containers.
        let explicit = ControlElevations {
            dragged: Some(Elevation::Level5),
            ..Default::default()
        };
        assert_eq!(
            resolve_chip_elevations(explicit, transparent).dragged,
            Some(Elevation::Level5)
        );

        // Filled and tonal chips keep default dragged Level4 while leaving other unset slots None.
        for visible_bg in [opaque, translucent] {
            let resolved = resolve_chip_elevations(ControlElevations::default(), visible_bg);
            assert_eq!(resolved.resting, None);
            assert_eq!(resolved.hovered, None);
            assert_eq!(resolved.focused, None);
            assert_eq!(resolved.pressed, None);
            assert_eq!(resolved.dragged, Some(Elevation::Level4));
        }
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn outlined_unselected_dragged_chip_and_split_chip_render_with_zero_elevation(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::{cell::Cell, rc::Rc};

        use crate::chip::Chip;
        use gpui::{ParentElement as _, Render, div};
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        struct DraggedChipProbe(Rc<Cell<bool>>);

        impl Render for DraggedChipProbe {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                let outlined_palette = resolve_palette(
                    &ElementId::from("outlined-dragged"),
                    ChipVariant::Filter,
                    true,
                    false,
                    false,
                    SemanticTone::Default,
                    false,
                    false,
                    ChipColors::default(),
                    None,
                    window,
                    cx,
                );
                assert_eq!(outlined_palette.container.a, 0.);
                let outlined_layout = build_chip_layout(
                    false,
                    true,
                    true,
                    ControlShapes::default(),
                    ControlElevations::default(),
                    outlined_palette,
                );
                assert_eq!(
                    outlined_layout.appearance.elevations.dragged,
                    Some(Elevation::Level0)
                );

                let selected_palette = resolve_palette(
                    &ElementId::from("selected-dragged"),
                    ChipVariant::Filter,
                    true,
                    true,
                    false,
                    SemanticTone::Default,
                    false,
                    false,
                    ChipColors::default(),
                    None,
                    window,
                    cx,
                );
                assert!(selected_palette.container.a > 0.);
                let selected_layout = build_chip_layout(
                    false,
                    true,
                    true,
                    ControlShapes::default(),
                    ControlElevations::default(),
                    selected_palette,
                );
                assert_eq!(
                    selected_layout.appearance.elevations.dragged,
                    Some(Elevation::Level4)
                );

                self.0.set(true);
                div()
                    .child(
                        Chip::filter("dragged-outlined", "Tag")
                            .selected(false)
                            .dragged(true),
                    )
                    .child(
                        Chip::input("dragged-split", "Removable")
                            .selected(false)
                            .dragged(true)
                            .on_remove("Remove", None, |_, _| {}),
                    )
            }
        }

        let verified = Rc::new(Cell::new(false));
        let flag = verified.clone();
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::default(), cx);
            cx.set_reduce_motion(true);
        });
        let (_, cx) = cx.add_window_view(move |_, _| DraggedChipProbe(flag));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        assert!(verified.get());
    }
}
