use gpui::{
    App, ClickEvent, Context, Hsla, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder,
};
use gpui_base::TestSupportExt as _;
use gpui_material_foundation::{
    FocusRingPlacement, OverlayMotion, ThemeScope, apply_scaled_corner_shape, color,
    control_feedback::{activate_feedback, feedback_overlay, feedback_target, ripple_state},
    current_material_strings, current_material_theme, elevation_shadows, resolve_edges,
};
use gpui_material_theme::{ColorRole, CornerRole, Direction, Elevation, LogicalEdges, TypeRole};

use crate::SemanticTone;

use super::host::{Entry, SnackbarHost};
use super::{HostRenderer, Snackbar, SnackbarParts, SnackbarResult};

fn snackbar_tone_roles(tone: SemanticTone) -> (ColorRole, ColorRole, ColorRole) {
    tone.roles().map_or(
        (
            ColorRole::InverseSurface,
            ColorRole::InverseOnSurface,
            ColorRole::InversePrimary,
        ),
        |(role, _, container, on_container)| (container, on_container, role),
    )
}

fn snackbar_live_semantics(tone: SemanticTone) -> (Role, gpui::accesskit::Live) {
    if tone == SemanticTone::Danger {
        (Role::Alert, gpui::accesskit::Live::Assertive)
    } else {
        (Role::Status, gpui::accesskit::Live::Polite)
    }
}

pub(super) fn snackbar_surface(
    entry: &Entry,
    motion: OverlayMotion,
    width: Pixels,
    active: bool,
    renderer: Option<&HostRenderer>,
    window: &mut Window,
    cx: &mut Context<SnackbarHost>,
) -> impl IntoElement {
    let id = entry.id;
    let serial = id.sequence;
    let message = &entry.message;
    let theme = current_material_theme(window, cx);
    let direction = theme.layout.direction;
    let tone = |role| color(theme.colors.color(role));
    let (_, content_role, action_role) = snackbar_tone_roles(message.tone);
    let default_content = tone(content_role);
    let default_action = tone(action_role);
    let content_color = message.colors.content.unwrap_or(default_content);
    let action_color = message.colors.action.unwrap_or(default_action);
    let dismiss_color = message.colors.dismiss.unwrap_or(default_content);
    let dismiss_feedback = message.colors.dismiss.unwrap_or(default_action);
    drop(theme);
    let spacing = motion.px(16.);
    let message_content = message.message_content.as_ref().map_or_else(
        || message.message.clone().into_any_element(),
        |content| content(window, cx),
    );
    let (live_role, live_politeness) = snackbar_live_semantics(message.tone);
    let message_part = div()
        .id(("snackbar-message", serial))
        .test_support()
        .when(active, |label| {
            label
                .role(live_role)
                .aria_label(message.message.clone())
                .a11y_synthetic_children(move |tree| {
                    let node = tree.parent_node();
                    node.set_live(live_politeness);
                    node.set_live_atomic();
                })
        })
        .min_w_0()
        .flex_1()
        .py(motion.px(14.))
        .text_color(content_color)
        .child(message_content)
        .into_any_element();

    let render_control = |index: usize,
                          id_name: &'static str,
                          label,
                          content,
                          foreground: Hsla,
                          feedback_tint: Hsla,
                          result,
                          window: &mut Window,
                          cx: &mut Context<SnackbarHost>| {
        if active {
            let focus = entry.controls[index].clone();
            let control_id = gpui::ElementId::from((id_name, serial));
            let feedback = ripple_state(&control_id, true, window, cx);
            let interaction = feedback.borrow().interaction(true, &focus, window);
            let click_feedback = feedback.clone();
            let host_entity = cx.entity().downgrade();
            let finish = ThemeScope::bind_action(
                move |window, cx| {
                    let _ = host_entity.update(cx, |host, cx| {
                        host.finish(id, result, window, cx);
                    });
                },
                window,
                cx,
            );
            let button = super::super::text_style(
                gpui_base::Button::new(id_name)
                    .relative()
                    .min_h(motion.px(48.))
                    .px(spacing * 0.5)
                    .rounded_full()
                    .text_color(foreground)
                    .track_focus(&focus)
                    .accessibility_label(label)
                    .on_click(move |event: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        activate_feedback(event, &click_feedback, window, cx);
                        finish(window, cx);
                    })
                    .child(
                        feedback_overlay(
                            feedback.clone(),
                            CornerRole::Full.shape(),
                            direction,
                            interaction,
                            feedback_tint,
                            feedback_tint,
                        )
                        .focus_ring_placement(FocusRingPlacement::Inset),
                    )
                    .child(content),
                TypeRole::LabelLarge,
                motion.scale,
                window,
                cx,
            );
            feedback_target(button, feedback, true, Some(focus)).into_any_element()
        } else {
            super::super::text_style(
                div()
                    .min_h(motion.px(48.))
                    .px(spacing * 0.5)
                    .flex()
                    .items_center()
                    .line_height(gpui::relative(1.))
                    .text_color(foreground)
                    .child(content),
                TypeRole::LabelLarge,
                motion.scale,
                window,
                cx,
            )
            .into_any_element()
        }
    };
    let action_part = message.action_label().map(|label| {
        let content = message.action_content.as_ref().map_or_else(
            || label.clone().into_any_element(),
            |content| content(window, cx),
        );
        let control = render_control(
            0,
            "snackbar-action",
            label.clone(),
            content,
            action_color,
            action_color,
            SnackbarResult::ActionPerformed,
            window,
            cx,
        );
        if active {
            div()
                .id("snackbar-action-region")
                .test_support()
                .child(control)
                .into_any_element()
        } else {
            control
        }
    });
    let dismiss_part = message.show_dismiss.then(|| {
        let (label, content) = match message.dismiss_content.as_ref() {
            None => (
                message.dismiss_label.clone().unwrap_or_else(|| {
                    SharedString::from(current_material_strings(window, cx).dismiss_message.clone())
                }),
                crate::Icon::new(crate::IconName::Close)
                    .size(motion.px(24.))
                    .into_any_element(),
            ),
            Some((label, content)) => (label.clone(), content(window, cx)),
        };
        render_control(
            1,
            "snackbar-dismiss",
            label,
            content,
            dismiss_color,
            dismiss_feedback,
            SnackbarResult::Dismissed,
            window,
            cx,
        )
    });
    let parts = SnackbarParts {
        message: message_part,
        action: action_part,
        dismiss: dismiss_part,
        scale: motion.scale,
    };
    let rendered = match renderer {
        Some(render) => render(message, parts, window, cx),
        None => default_layout(message, parts, motion, window, cx).into_any_element(),
    };
    let surface = div()
        .id((if active { "snackbar" } else { "snackbar-exit" }, serial))
        .test_support()
        .w(width * motion.scale)
        .opacity(motion.alpha)
        .when(active, |surface| {
            surface
                .occlude()
                .on_hover(cx.listener(move |host, hovering: &bool, window, cx| {
                    if host.active.as_ref().is_some_and(|entry| entry.id == id) {
                        host.set_hovered(*hovering, window, cx);
                    }
                }))
                .capture_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" && host.dismiss_message(id, window, cx) {
                        cx.stop_propagation();
                    }
                }))
        })
        .child(rendered);
    super::super::text_style(surface, TypeRole::BodyMedium, motion.scale, window, cx)
}

fn default_layout(
    message: &Snackbar,
    parts: SnackbarParts,
    motion: OverlayMotion,
    window: &Window,
    cx: &App,
) -> gpui::Div {
    let SnackbarParts {
        message: content,
        action,
        dismiss,
        ..
    } = parts;
    let theme = current_material_theme(window, cx);
    let direction = theme.layout.direction;
    let rtl = direction == Direction::Rtl;
    let tone = |role| color(theme.colors.color(role));
    let spacing = motion.px(16.);
    let (container_role, _, _) = snackbar_tone_roles(message.tone);
    let has_trailing = action.is_some() || dismiss.is_some();
    let edges = resolve_edges(
        LogicalEdges::new(0., if has_trailing { 8. } else { 16. }, 0., 16.),
        direction,
    );
    let container = message
        .colors
        .container
        .unwrap_or_else(|| tone(container_role));
    let mut base = div()
        .bg(container)
        .flex()
        .min_h(motion.px(48.))
        .gap(spacing * 0.5)
        .pl(motion.px(f32::from(edges.left)))
        .pr(motion.px(f32::from(edges.right)))
        .when(rtl, Styled::flex_row_reverse);
    if crate::has_visible_fill(container) {
        let shadows = elevation_shadows(
            Elevation::Level3.dp(),
            motion.scale,
            tone(ColorRole::Shadow),
        );
        if !shadows.is_empty() {
            base = base.shadow(shadows);
        }
    }
    let surface = apply_scaled_corner_shape(base, message.shape, motion.safe_scale(), direction);
    match (message.action_on_new_line, action) {
        (true, Some(action)) => surface
            .flex_col()
            .items_stretch()
            .gap_0()
            .child(content)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(spacing * 0.5)
                    .when(rtl, Styled::flex_row_reverse)
                    .child(action)
                    .children(dismiss),
            ),
        (_, action) => surface
            .items_center()
            .child(content)
            .children(action)
            .children(dismiss),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snackbar_tone_roles_map_inverse_default_and_semantic_palettes() {
        use ColorRole::*;
        assert_eq!(
            snackbar_tone_roles(SemanticTone::Default),
            (InverseSurface, InverseOnSurface, InversePrimary)
        );
        assert_eq!(
            snackbar_tone_roles(SemanticTone::Danger),
            (ErrorContainer, OnErrorContainer, Error)
        );
        assert_eq!(
            snackbar_tone_roles(SemanticTone::Success),
            (SuccessContainer, OnSuccessContainer, Success)
        );
        assert_eq!(
            snackbar_tone_roles(SemanticTone::Warning),
            (WarningContainer, OnWarningContainer, Warning)
        );
        assert_eq!(
            snackbar_tone_roles(SemanticTone::Info),
            (InfoContainer, OnInfoContainer, Info)
        );
    }

    #[test]
    fn snackbar_danger_tone_uses_alert_role_and_assertive_live_region() {
        assert_eq!(
            snackbar_live_semantics(SemanticTone::Danger),
            (Role::Alert, gpui::accesskit::Live::Assertive)
        );
        for tone in [
            SemanticTone::Default,
            SemanticTone::Success,
            SemanticTone::Warning,
            SemanticTone::Info,
        ] {
            assert_eq!(
                snackbar_live_semantics(tone),
                (Role::Status, gpui::accesskit::Live::Polite)
            );
        }
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn snackbar_default_layout_omits_shadow_for_transparent_container(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::{cell::Cell, rc::Rc};

        use crate::overlay::SnackbarColors;
        use gpui::{IntoElement as _, Render};
        use gpui_material_foundation::MaterialRoot;
        use gpui_material_theme::MaterialTheme;

        struct SnackbarProbe(Rc<Cell<bool>>);

        impl Render for SnackbarProbe {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                let motion = OverlayMotion {
                    scale: 1.,
                    alpha: 1.,
                };
                let make_parts = || SnackbarParts {
                    message: div().into_any_element(),
                    action: None,
                    dismiss: None,
                    scale: 1.,
                };

                let opaque = Snackbar::new("Saved");
                let mut opaque_surface = default_layout(&opaque, make_parts(), motion, window, cx);
                assert!(
                    opaque_surface
                        .style()
                        .box_shadow
                        .as_ref()
                        .is_some_and(|shadows| !shadows.is_empty()),
                    "default opaque snackbar should attach drop shadows"
                );

                let transparent = Snackbar::new("Saved").colors(SnackbarColors {
                    container: Some(gpui::transparent_black()),
                    ..Default::default()
                });
                let mut transparent_surface =
                    default_layout(&transparent, make_parts(), motion, window, cx);
                assert!(
                    transparent_surface.style().box_shadow.is_none(),
                    "transparent snackbar must not attach drop shadows"
                );

                self.0.set(true);
                div()
            }
        }

        let verified = Rc::new(Cell::new(false));
        let flag = verified.clone();
        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (_, cx) = cx.add_window_view(move |_, _| SnackbarProbe(flag));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        assert!(verified.get());
    }
}
