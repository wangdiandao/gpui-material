use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, Hsla,
    InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt as _;
use gpui_material_foundation::{
    ContainerSurfaceFeedback, ContainerSurfaceStyle, InteractionFeedback, InteractionSource,
    InteractionState, Shape, SurfaceBorder, ThemeScope, animate, apply_corner_shape, color,
    control_feedback::keyed_focus, current_material_theme, paint_container_surface, resolve_edges,
    sanitize_non_negative_px,
};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY,
    Elevation, LogicalEdges, MotionKind, MotionSpec, MotionSpeed,
};

use crate::{
    action::{Activate, activate_feedback, feedback_target, ripple_state},
    control_style::{ControlBorder, ControlElevations},
};

/// Visual container style for [`Card`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardVariant {
    /// Raised low-container surface with resting drop shadow.
    Elevated,
    /// Solid `SurfaceContainerHighest` fill with no resting shadow (default).
    #[default]
    Filled,
    /// `Surface` fill framed by a 1 px `OutlineVariant` border.
    Outlined,
}

/// Per-instance colors. Omitted fields keep their variant and window defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CardColors {
    /// Enabled background color of the card surface.
    pub container: Option<Hsla>,
    /// Enabled foreground text and icon color inherited by card children.
    pub content: Option<Hsla>,
    /// Disabled background color of the card surface.
    pub disabled_container: Option<Hsla>,
    /// Disabled foreground text and icon color inherited by card children.
    pub disabled_content: Option<Hsla>,
}

fn resolve_card_background(
    variant: CardVariant,
    disabled: bool,
    colors: CardColors,
    tone: impl Fn(ColorRole) -> Hsla,
) -> Hsla {
    let container = match variant {
        CardVariant::Elevated => ColorRole::SurfaceContainerLow,
        CardVariant::Filled => ColorRole::SurfaceContainerHighest,
        CardVariant::Outlined => ColorRole::Surface,
    };
    if disabled {
        colors.disabled_container.unwrap_or_else(|| match variant {
            CardVariant::Elevated => {
                tone(container).blend(tone(ColorRole::Surface).opacity(DISABLED_CONTENT_OPACITY))
            }
            CardVariant::Filled => tone(container)
                .blend(tone(ColorRole::SurfaceVariant).opacity(DISABLED_CONTENT_OPACITY)),
            CardVariant::Outlined => tone(ColorRole::Surface),
        })
    } else {
        colors.container.unwrap_or_else(|| tone(container))
    }
}

fn resolve_card_elevation(
    elevations: ControlElevations,
    variant: CardVariant,
    state: InteractionState,
) -> Elevation {
    let (resting, hovered, dragged) = match variant {
        CardVariant::Elevated => (Elevation::Level1, Elevation::Level2, Elevation::Level4),
        CardVariant::Filled => (Elevation::Level0, Elevation::Level1, Elevation::Level3),
        CardVariant::Outlined => (Elevation::Level0, Elevation::Level0, Elevation::Level3),
    };
    let default = if state.disabled {
        resting
    } else if state.dragged {
        dragged
    } else if state.pressed || state.focus_visible {
        resting
    } else if state.hovered {
        hovered
    } else {
        resting
    };
    elevations.for_state(state).unwrap_or(default)
}

/// A static surface or a keyboard-operable action with independent child controls.
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    variant: CardVariant,
    children: Vec<AnyElement>,
    activation: Option<Activate>,
    accessible_label: Option<SharedString>,
    disabled: bool,
    dragged: bool,
    shape: CornerShape,
    border: Option<ControlBorder>,
    colors: CardColors,
    elevations: ControlElevations,
    content_padding: LogicalEdges,
    gap: Pixels,
    focus: Option<FocusHandle>,
    source: Option<Entity<InteractionSource>>,
}

impl Card {
    /// Creates a static card with the default [`CardVariant::Filled`] style and 16 dp padding.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: CardVariant::default(),
            children: Vec::new(),
            activation: None,
            accessible_label: None,
            disabled: false,
            dragged: false,
            shape: CornerRole::Medium.shape(),
            border: None,
            colors: CardColors::default(),
            elevations: ControlElevations::default(),
            content_padding: LogicalEdges::all(16.),
            gap: px(8.),
            focus: None,
            source: None,
        }
    }

    /// Creates an Elevated card.
    pub fn elevated(id: impl Into<ElementId>) -> Self {
        Self::new(id).variant(CardVariant::Elevated)
    }

    /// Creates a Filled card.
    pub fn filled(id: impl Into<ElementId>) -> Self {
        Self::new(id).variant(CardVariant::Filled)
    }

    /// Creates an Outlined card.
    pub fn outlined(id: impl Into<ElementId>) -> Self {
        Self::new(id).variant(CardVariant::Outlined)
    }

    /// Sets the visual container variant. Defaults to [`CardVariant::Filled`].
    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Disables card activation, drag elevation, and interactive state layers.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes the card a focusable, keyboard-operable action with the given callback.
    ///
    /// Supply an accessible name with [`Card::accessible_label`].
    pub fn on_activate(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.activation = Some(Rc::new(handler));
        self
    }

    /// Sets the logical corner shape of the card surface. Defaults to `CornerRole::Medium`.
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = shape;
        self
    }

    /// Overrides the card's border width and color.
    pub fn border(mut self, border: ControlBorder) -> Self {
        self.border = Some(border);
        self
    }

    /// Overrides enabled and disabled container and content colors.
    pub fn colors(mut self, colors: CardColors) -> Self {
        self.colors = colors;
        self
    }

    /// Overrides drop-shadow elevation levels per interaction state.
    pub fn elevations(mut self, elevations: ControlElevations) -> Self {
        self.elevations = elevations;
        self
    }

    /// Sets the card's logical inner padding in density-independent units.
    /// Defaults to 16 dp on all sides.
    pub fn content_padding(mut self, padding: LogicalEdges) -> Self {
        self.content_padding = padding.sanitize();
        self
    }

    /// Sets the vertical gap between child elements. Defaults to 8 dp.
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = if f32::from(gap).is_finite() && gap >= px(0.) {
            gap
        } else {
            px(8.)
        };
        self
    }

    /// Sets the accessible name exposed to assistive technology for static or actionable cards.
    /// Blank strings are ignored.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.accessible_label = (!label.trim().is_empty()).then_some(label);
        self
    }

    /// Displays a caller-owned drag. Clear the flag after drop or cancellation.
    pub fn dragged(mut self, dragged: bool) -> Self {
        self.dragged = dragged;
        self
    }

    /// Uses the caller's focus handle when the card is actionable.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Reports hover, focus, press, drag, and disabled states through a caller-owned source.
    pub fn interaction_source(mut self, source: &Entity<InteractionSource>) -> Self {
        self.source = Some(source.clone());
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let actionable = self.activation.is_some();
        let enabled = !self.disabled;
        let dragged = enabled && self.dragged;
        let interactive_state = actionable.then(|| {
            let feedback = ripple_state(&self.id, enabled, window, cx);
            let focus = keyed_focus(self.id.clone(), self.focus, window, cx);
            (feedback, focus)
        });
        let tracker = self
            .source
            .as_ref()
            .map(|source| InteractionSource::track(source, &self.id, window, cx));
        let interaction = if let Some((feedback, focus)) = &interactive_state {
            let mut feedback = feedback.borrow_mut();
            feedback.set_dragged(dragged);
            feedback.track(enabled, focus, tracker, window, cx)
        } else {
            let mut state = InteractionState::default();
            state.disabled = !enabled;
            state.dragged = dragged;
            if let Some(tracker) = tracker {
                tracker.record(state, cx);
            }
            state
        };

        let theme = current_material_theme(window, cx);
        let direction = theme.layout.direction;
        let reduced = cx.reduce_motion();
        let tone = |role| color(theme.colors.color(role));
        let background = resolve_card_background(self.variant, self.disabled, self.colors, tone);
        let foreground = if self.disabled {
            self.colors
                .disabled_content
                .unwrap_or_else(|| tone(ColorRole::OnSurface).opacity(DISABLED_CONTENT_OPACITY))
        } else {
            self.colors
                .content
                .unwrap_or_else(|| tone(ColorRole::OnSurface))
        };
        let border = self.border.unwrap_or_else(|| ControlBorder {
            // Keep the default card content inset across variants.
            width: px(1.),
            color: if self.variant != CardVariant::Outlined {
                gpui::transparent_black()
            } else if self.disabled {
                tone(ColorRole::SurfaceContainerLow)
                    .blend(tone(ColorRole::Outline).opacity(DISABLED_CONTAINER_OPACITY))
            } else {
                tone(ColorRole::OutlineVariant)
            },
        });
        let border_width = sanitize_non_negative_px(border.width);
        let border_color = if border_width > px(0.) {
            border.color
        } else {
            gpui::transparent_black()
        };
        let ring = tone(ColorRole::Secondary);
        let shadow = tone(ColorRole::Shadow);
        let elevation_motion = theme
            .motion
            .spec(MotionKind::Effects, MotionSpeed::Fast, reduced);
        let layer_motion = theme
            .motion
            .spec(MotionKind::Effects, MotionSpeed::Fast, reduced);
        let elevation = animate(
            (self.id.clone(), "card-shadow"),
            resolve_card_elevation(self.elevations, self.variant, interaction).dp(),
            if enabled {
                elevation_motion
            } else {
                MotionSpec::Instant
            },
            window,
            cx,
        )
        .max(0.);
        let layer = animate(
            (self.id.clone(), "card-state-layer"),
            interaction
                .layer_with_ripple(reduced)
                .map_or(0., |layer| layer.opacity()),
            if enabled {
                layer_motion
            } else {
                MotionSpec::Instant
            },
            window,
            cx,
        )
        .clamp(0., 1.);
        let geometry = interactive_state
            .as_ref()
            .map(|(feedback, _)| feedback.clone());
        let paint_feedback = interactive_state
            .as_ref()
            .map(|(feedback, _)| feedback.clone());
        let shape = self.shape;
        let visual = canvas(
            move |bounds, window, _| {
                if let Some(geometry) = &geometry {
                    if enabled {
                        geometry
                            .borrow_mut()
                            .set_rounded_shape(bounds, shape, direction, window);
                    } else {
                        geometry.borrow_mut().set_shape(None, window);
                    }
                }
                shape
                    .radii(
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                        direction,
                    )
                    .map(px)
            },
            move |bounds, radii, window, cx| {
                let surface_style = ContainerSurfaceStyle {
                    radii,
                    elevation,
                    scale: 1.,
                    shadow,
                    background,
                    border: (border_width > px(0.)).then_some(SurfaceBorder {
                        width: border_width,
                        color: border_color,
                    }),
                };
                if let Some(paint_feedback) = &paint_feedback {
                    let feedback = paint_feedback.borrow();
                    let surface_feedback = feedback.shape().map(|shape| ContainerSurfaceFeedback {
                        shape,
                        feedback: InteractionFeedback::new(interaction, foreground, ring),
                        ripple: feedback.ripple(),
                        state_layer_opacity: Some(layer),
                        now: cx.background_executor().now(),
                        reduced_motion: reduced,
                    });
                    paint_container_surface(
                        bounds,
                        &surface_style,
                        surface_feedback.as_ref(),
                        window,
                    );
                } else {
                    let drag_shape = dragged
                        .then(|| Shape::rounded(bounds, shape, direction))
                        .flatten();
                    let surface_feedback =
                        drag_shape.as_ref().map(|shape| ContainerSurfaceFeedback {
                            shape,
                            feedback: InteractionFeedback::new(interaction, foreground, ring),
                            ripple: None,
                            state_layer_opacity: Some(layer),
                            now: cx.background_executor().now(),
                            reduced_motion: reduced,
                        });
                    paint_container_surface(
                        bounds,
                        &surface_style,
                        surface_feedback.as_ref(),
                        window,
                    );
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();
        let padding = resolve_edges(self.content_padding, direction);
        let content = apply_corner_shape(
            div()
                .relative()
                .w_full()
                .overflow_hidden()
                .text_color(foreground)
                .pt(padding.top + border_width)
                .pr(padding.right + border_width)
                .pb(padding.bottom + border_width)
                .pl(padding.left + border_width)
                .flex()
                .flex_col()
                .gap(self.gap),
            self.shape,
            direction,
        )
        .children(self.children);
        let surface = div()
            .id("card-surface")
            .relative()
            .w_full()
            .child(visual)
            .child(content);
        let card_a11y_id = self.id.to_string();
        let accessible_label = self
            .accessible_label
            .filter(|label| !label.trim().is_empty());
        match (self.activation, interactive_state) {
            (Some(activate), Some((feedback, focus))) => {
                let activate = Rc::new(ThemeScope::bind_action(
                    move |window, cx| activate(window, cx),
                    window,
                    cx,
                ));
                let invoke = activate.clone();
                let press = feedback.clone();
                gpui_base::Button::new(self.id)
                    .accessibility_id(card_a11y_id)
                    .track_focus(&focus)
                    .tab_stop(true)
                    .disabled(self.disabled)
                    .w_full()
                    .when_some(accessible_label, |control, label| {
                        control.accessibility_label(label)
                    })
                    .when(enabled && !dragged, |control| {
                        feedback_target(control, feedback, true, Some(focus))
                    })
                    .when(enabled, |control| {
                        control
                            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                if !dragged {
                                    invoke(window, cx);
                                }
                            })
                            .on_click(move |event, window, cx| {
                                cx.stop_propagation();
                                let native_drag =
                                    matches!(event, ClickEvent::Mouse(_)) && cx.has_active_drag();
                                if !dragged
                                    && !native_drag
                                    && !press.borrow().blocks_activation(event)
                                {
                                    activate_feedback(event, &press, window, cx);
                                    activate(window, cx);
                                }
                            })
                    })
                    .child(surface)
                    .into_any_element()
            }
            _ => build_static_card_shell(self.id, accessible_label, surface)
                .test_support()
                .into_any_element(),
        }
    }
}

fn build_static_card_shell(
    id: ElementId,
    accessible_label: Option<SharedString>,
    surface: impl IntoElement,
) -> gpui::Stateful<gpui::Div> {
    let card_a11y_id = id.to_string();
    div()
        .id(id)
        .role(Role::Group)
        .accessibility_id(card_a11y_id)
        .when_some(
            accessible_label.filter(|label| !label.trim().is_empty()),
            |card, label| card.aria_label(label),
        )
        .child(surface)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Elevation::*;

    #[test]
    fn elevation_overrides_resolve_each_state_and_precedence() {
        let levels = ControlElevations {
            resting: Some(Level0),
            hovered: Some(Level1),
            focused: Some(Level2),
            pressed: Some(Level3),
            dragged: Some(Level4),
            disabled: Some(Level5),
        };
        for variant in [
            CardVariant::Elevated,
            CardVariant::Filled,
            CardVariant::Outlined,
        ] {
            let mut state = InteractionState::default();
            assert_eq!(resolve_card_elevation(levels, variant, state), Level0);
            state.hovered = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), Level1);
            state.focus_visible = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), Level2);
            state.pressed = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), Level3);
            state.dragged = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), Level4);
            state.disabled = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), Level5);
        }
    }

    #[test]
    fn omitted_elevations_keep_the_pinned_variant_values() {
        let levels = ControlElevations::default();
        for (variant, resting, hovered, dragged) in [
            (CardVariant::Elevated, Level1, Level2, Level4),
            (CardVariant::Filled, Level0, Level1, Level3),
            (CardVariant::Outlined, Level0, Level0, Level3),
        ] {
            let mut state = InteractionState::default();
            assert_eq!(resolve_card_elevation(levels, variant, state), resting);
            state.hovered = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), hovered);
            state.focus_visible = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), resting);
            state.pressed = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), resting);
            state.dragged = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), dragged);
            state.disabled = true;
            assert_eq!(resolve_card_elevation(levels, variant, state), resting);
        }
    }

    #[test]
    fn card_variant_shorthands_set_expected_variants() {
        assert_eq!(Card::elevated("c1").variant, CardVariant::Elevated);
        assert_eq!(Card::filled("c2").variant, CardVariant::Filled);
        assert_eq!(Card::outlined("c3").variant, CardVariant::Outlined);
    }

    #[test]
    fn static_cards_expose_distinct_accessibility_ids_and_ignore_blank_labels() {
        use gpui::{Element as _, accesskit};

        let named = build_static_card_shell("card-a".into(), Some("Overview".into()), div());
        let mut node_a = accesskit::Node::new(Role::Group);
        named.write_a11y_info(&mut node_a);
        assert_eq!(node_a.author_id(), Some("card-a"));
        assert_eq!(node_a.label(), Some("Overview"));

        let blank = build_static_card_shell("card-b".into(), Some("  \t ".into()), div());
        let mut node_b = accesskit::Node::new(Role::Group);
        blank.write_a11y_info(&mut node_b);
        assert_eq!(node_b.author_id(), Some("card-b"));
        assert_eq!(node_b.label(), None);
        assert_ne!(node_a.author_id(), node_b.author_id());

        assert_eq!(
            Card::new("c-blank")
                .accessible_label("   ")
                .accessible_label,
            None
        );
        assert_eq!(
            Card::new("c-named")
                .accessible_label("Stats")
                .accessible_label,
            Some("Stats".into())
        );
    }

    #[test]
    fn disabled_elevated_card_blends_surface_over_surface_container_low() {
        let surface: Hsla = gpui::rgb(0xFEF7FF).into();
        let surface_low: Hsla = gpui::rgb(0xF7F2FA).into();
        let surface_high: Hsla = gpui::rgb(0xE6E0E9).into();
        let surface_variant: Hsla = gpui::rgb(0xE7E0EC).into();
        let role = |r: ColorRole| match r {
            ColorRole::Surface => surface,
            ColorRole::SurfaceContainerLow => surface_low,
            ColorRole::SurfaceContainerHighest => surface_high,
            ColorRole::SurfaceVariant => surface_variant,
            _ => surface,
        };

        let elevated =
            resolve_card_background(CardVariant::Elevated, true, CardColors::default(), role);
        assert_eq!(
            elevated,
            surface_low.blend(surface.opacity(DISABLED_CONTENT_OPACITY))
        );
        assert_ne!(elevated, surface);

        let filled =
            resolve_card_background(CardVariant::Filled, true, CardColors::default(), role);
        assert_eq!(
            filled,
            surface_high.blend(surface_variant.opacity(DISABLED_CONTENT_OPACITY))
        );

        let outlined =
            resolve_card_background(CardVariant::Outlined, true, CardColors::default(), role);
        assert_eq!(outlined, surface);
    }
}
