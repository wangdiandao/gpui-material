use std::time::Duration;

use gpui::{App, px, transparent_black};
use gpui_base::{
    ResizableTheme, ScrollbarEntrance, ScrollbarMotion, ScrollbarStyles, ScrollbarTheme, Theme,
    ThemeAppearance,
};
use gpui_material_theme::{
    Appearance, ColorRole, CornerRole, DISABLED_CONTENT_OPACITY, MaterialTheme, MotionKind,
    MotionScheme, MotionSpeed, StateLayer, TypeRole, TypographyEmphasis,
};

use crate::{color, font_for_style, monospace_font_family, motion_duration};

const SCROLLBAR_TRACK_WIDTH: f32 = 12.;
const SCROLLBAR_THUMB_WIDTH: f32 = 4.;
const SCROLLBAR_THUMB_ACTIVE_WIDTH: f32 = 8.;
const SCROLLBAR_THUMB_INSET: f32 = 2.;
const SCROLLBAR_THUMB_MIN_LENGTH: f32 = 24.;
const SCROLLBAR_FULL_RADIUS: f32 = 9999.;

/// Projects a [`MaterialTheme`] into a matching `gpui_base::Theme` without
/// mutating the application-global Base theme.
///
/// Projects M3 semantic colors, corner radii (`CornerRole::Full` pill scrollbar
/// rounding and `RadiusTokens`), M3 state-layer scrollbar colors, and
/// `MotionScheme` scrollbar timing (collapsing to zero-duration under reduced
/// motion). Use this (or [`crate::current_base_theme`]) when styling standalone
/// Base controls inside a window override or [`crate::ThemeScope`].
pub fn project_base_theme(theme: &MaterialTheme, cx: &App) -> Theme {
    project_base_theme_with_motion(theme, cx, !cx.reduce_motion())
}

pub(crate) fn project_base_theme_with_motion(
    theme: &MaterialTheme,
    cx: &App,
    allow_motion: bool,
) -> Theme {
    let mut projected = Theme::global(cx);
    project_base_colors(&mut projected, theme, !allow_motion);
    project_base_metrics(&mut projected, theme, cx);
    projected
}

pub(super) fn material_scrollbar_motion(
    scheme: MotionScheme,
    suppress_motion: bool,
) -> ScrollbarMotion {
    if suppress_motion {
        return ScrollbarMotion::default()
            .with_enter(Duration::ZERO)
            .with_exit(Duration::ZERO)
            .with_expand(Duration::ZERO)
            .with_entrance(ScrollbarEntrance::Fade)
            .with_thumb_hover_entrance(ScrollbarEntrance::Fade);
    }

    let enter = motion_duration(scheme.spec(MotionKind::Effects, MotionSpeed::Fast, false));
    let exit = motion_duration(scheme.spec(MotionKind::Effects, MotionSpeed::Slow, false));
    let expand = motion_duration(scheme.spec(MotionKind::Spatial, MotionSpeed::Fast, false));
    let thumb_hover_entrance = match scheme {
        MotionScheme::Standard => ScrollbarEntrance::Fade,
        MotionScheme::Expressive => ScrollbarEntrance::SlideAndFade,
    };

    ScrollbarMotion::default()
        .with_enter(enter)
        .with_exit(exit)
        .with_expand(expand)
        .with_entrance(ScrollbarEntrance::Fade)
        .with_thumb_hover_entrance(thumb_hover_entrance)
}

pub(super) fn project_base_colors(
    projected: &mut Theme,
    theme: &MaterialTheme,
    suppress_motion: bool,
) {
    use ColorRole::*;

    projected.appearance = match theme.colors.appearance() {
        Appearance::Light => ThemeAppearance::Light,
        Appearance::Dark => ThemeAppearance::Dark,
    };
    let role = |role| color(theme.colors.color(role));
    let colors = &mut projected.tokens.colors;
    colors.background = role(Surface);
    colors.foreground = role(OnSurface);
    colors.surface = role(SurfaceContainer);
    colors.surface_foreground = role(OnSurface);
    colors.primary = role(Primary);
    colors.primary_foreground = role(OnPrimary);
    colors.secondary = role(Secondary);
    colors.secondary_foreground = role(OnSecondary);
    colors.muted = role(SurfaceContainerHighest);
    colors.muted_foreground = role(OnSurfaceVariant);
    colors.accent = role(SecondaryContainer);
    colors.accent_foreground = role(OnSecondaryContainer);
    colors.destructive = role(Error);
    colors.destructive_foreground = role(OnError);
    colors.border = role(OutlineVariant);
    colors.input = role(Outline);
    colors.ring = role(Secondary);
    colors.selection = role(Primary).opacity(0.3);
    projected.tokens.shadow = gpui_base::ShadowTokens::elevations(role(Shadow).opacity(0.22));

    let thumb = role(OnSurfaceVariant);
    let state_tint = role(OnSurface);
    let track_width = px(SCROLLBAR_TRACK_WIDTH);
    let pill_radius = px(SCROLLBAR_FULL_RADIUS);
    let thumb_inset = px(SCROLLBAR_THUMB_INSET);
    let thumb_min_length = px(SCROLLBAR_THUMB_MIN_LENGTH);
    let styles = ScrollbarStyles::default()
        .track(|track| {
            track
                .bg(transparent_black())
                .border_color(transparent_black())
                .width(track_width)
        })
        .track_hover(|track| {
            track
                .bg(state_tint.opacity(StateLayer::Hover.opacity()))
                .border_color(transparent_black())
                .width(track_width)
        })
        .track_active(|track| {
            track
                .bg(state_tint.opacity(StateLayer::Pressed.opacity()))
                .border_color(transparent_black())
                .width(track_width)
        })
        .thumb(|t| {
            t.bg(thumb.opacity(DISABLED_CONTENT_OPACITY))
                .width(px(SCROLLBAR_THUMB_WIDTH))
                .inset(thumb_inset)
                .radius(pill_radius)
                .min_length(thumb_min_length)
        })
        .thumb_hover(|t| {
            t.bg(thumb.opacity(0.56))
                .width(px(SCROLLBAR_THUMB_ACTIVE_WIDTH))
                .inset(thumb_inset)
                .radius(pill_radius)
                .min_length(thumb_min_length)
        })
        .thumb_active(|t| {
            t.bg(thumb.opacity(0.72))
                .width(px(SCROLLBAR_THUMB_ACTIVE_WIDTH))
                .inset(thumb_inset)
                .radius(pill_radius)
                .min_length(thumb_min_length)
        });
    projected.scrollbar = ScrollbarTheme::new()
        .with_mode(projected.scrollbar.mode())
        .with_motion(material_scrollbar_motion(theme.motion, suppress_motion))
        .with_styles(styles);

    let mut resizable = ResizableTheme::default();
    resizable.handle = Some(role(OutlineVariant));
    resizable.active_handle = Some(role(Primary));
    projected.resizable = resizable;
}

pub(super) fn project_base_metrics(projected: &mut Theme, theme: &MaterialTheme, cx: &App) {
    let typography = &theme.typography;
    let radii = &mut projected.tokens.radius;
    let radius = |role: CornerRole| px(role.shape().radii(100., 100., Default::default())[0]);
    radii.none = radius(CornerRole::None);
    radii.sm = radius(CornerRole::ExtraSmall);
    radii.md = radius(CornerRole::Small);
    radii.lg = radius(CornerRole::Medium);
    radii.xl = radius(CornerRole::Large);
    radii.full = px(SCROLLBAR_FULL_RADIUS);
    let text = &mut projected.tokens.typography;
    text.sans = font_for_style(
        typography,
        TypeRole::BodyMedium.style(TypographyEmphasis::Baseline),
        cx,
    )
    .family;
    text.mono = monospace_font_family(cx);
    for (slot, role) in [
        (&mut text.xs, TypeRole::BodySmall),
        (&mut text.sm, TypeRole::BodyMedium),
        (&mut text.md, TypeRole::BodyLarge),
        (&mut text.lg, TypeRole::TitleMedium),
        (&mut text.xl, TypeRole::TitleLarge),
    ] {
        let style = typography.style(role, TypographyEmphasis::Baseline);
        slot.size = px(style.size);
        slot.line_height = px(style.line_height);
        slot.weight = gpui::FontWeight(f32::from(style.weight));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollbar_motion_projects_scheme_and_zeroes_when_suppressed() {
        let standard = material_scrollbar_motion(MotionScheme::Standard, false);
        let expressive = material_scrollbar_motion(MotionScheme::Expressive, false);
        let suppressed = material_scrollbar_motion(MotionScheme::Expressive, true);

        assert!(standard.enter() > Duration::ZERO);
        assert!(standard.exit() > standard.enter());
        assert!(standard.expand() > Duration::ZERO);
        assert_eq!(standard.entrance(), ScrollbarEntrance::Fade);
        assert_eq!(standard.thumb_hover_entrance(), ScrollbarEntrance::Fade);

        assert!(expressive.expand() > standard.expand());
        assert_eq!(expressive.entrance(), ScrollbarEntrance::Fade);
        assert_eq!(
            expressive.thumb_hover_entrance(),
            ScrollbarEntrance::SlideAndFade
        );

        assert_eq!(suppressed.enter(), Duration::ZERO);
        assert_eq!(suppressed.exit(), Duration::ZERO);
        assert_eq!(suppressed.expand(), Duration::ZERO);
        assert_eq!(suppressed.entrance(), ScrollbarEntrance::Fade);
        assert_eq!(suppressed.thumb_hover_entrance(), ScrollbarEntrance::Fade);
        assert_eq!(suppressed.idle(), ScrollbarMotion::default().idle());
    }
}
