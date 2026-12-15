use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString,
    Styled, Window, div, px,
};
use gpui_material_foundation::{current_material_theme, sanitize_non_negative_px};
use gpui_material_theme::{
    ColorRole, CornerRole, CornerShape, LogicalEdges, TypographyEmphasis, non_negative_f32,
};

use crate::SemanticTone;
use crate::action::{
    Action, ActionControl, ActionLayout, Change, InvokeAction, SegmentShape, icon_slot,
};
use crate::control_style::ControlSize;

use super::{
    appearance::button_appearance,
    appearance_builders, common_builders, slot_builders,
    slots::Slots,
    types::{ButtonVariant, Common, IconButtonWidth},
};

/// Logical position within a connected horizontal group.
#[derive(Clone, Copy)]
pub enum Segment {
    Only,
    Leading,
    Middle,
    Trailing,
    SplitLeading,
    SplitTrailing,
}

/// A Material action with a composed shape and a width assigned by its group.
#[derive(IntoElement)]
pub struct ButtonPart {
    common: Common,
    variant: ButtonVariant,
    selected: Option<bool>,
    selection_role: Option<Role>,
    set_position: Option<(usize, usize)>,
    presentation_selected: Option<bool>,
    on_activate: Option<InvokeAction>,
    on_change: Option<Change>,
    segment: Option<Segment>,
    icon: Option<AnyElement>,
    slots: Slots,
    width: Option<Pixels>,
    tab_stop: bool,
    icon_width: Option<IconButtonWidth>,
    feedback_inset: Pixels,
    feedback_shape: Option<CornerShape>,
    suppress_state_layer: Option<Rc<Cell<bool>>>,
}

impl ButtonPart {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, width: Pixels) -> Self {
        Self {
            common: Common::new(id, label),
            variant: ButtonVariant::default(),
            selected: None,
            selection_role: None,
            set_position: None,
            presentation_selected: None,
            on_activate: None,
            on_change: None,
            segment: None,
            icon: None,
            slots: Slots::default(),
            width: Some(width),
            tab_stop: true,
            icon_width: None,
            feedback_inset: px(0.),
            feedback_shape: None,
            suppress_state_layer: None,
        }
    }

    pub fn intrinsic(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let mut part = Self::new(id, label, px(0.));
        part.width = None;
        part
    }

    common_builders!();
    appearance_builders!();
    slot_builders!();

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.common.height = crate::action::sanitize_positive_pixels(height);
        self
    }

    pub fn segment(mut self, segment: Option<Segment>) -> Self {
        self.segment = segment;
        self
    }

    pub fn selected(mut self, selected: Option<bool>) -> Self {
        self.selected = selected;
        self
    }

    pub fn selection_role(mut self, role: Option<Role>) -> Self {
        self.selection_role = role;
        self
    }

    pub fn set_position(mut self, position: Option<(usize, usize)>) -> Self {
        self.set_position = position;
        self
    }

    pub fn presentation_selected(mut self, selected: bool) -> Self {
        self.presentation_selected = Some(selected);
        self
    }

    pub fn on_change(mut self, callback: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn icon_width(mut self, width: IconButtonWidth) -> Self {
        self.icon_width = Some(width);
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub fn on_activate(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_activate = Some(InvokeAction::Full(Rc::new(callback)));
        self
    }

    pub fn on_accessible_activate(
        mut self,
        callback: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(InvokeAction::AccessibleOnly(Rc::new(callback)));
        self
    }

    /// Insets interaction feedback geometry on all four sides while keeping container bounds unchanged.
    pub fn feedback_inset(mut self, inset: Pixels) -> Self {
        self.feedback_inset = sanitize_non_negative_px(inset);
        self
    }

    /// Overrides the interaction feedback shape without changing the container corner geometry.
    pub fn feedback_shape(mut self, shape: Option<CornerShape>) -> Self {
        self.feedback_shape = shape;
        self
    }

    /// Suppresses painted state-layer opacity whenever `suppress.get()` is `true`.
    pub fn suppress_state_layer(mut self, suppress: Rc<Cell<bool>>) -> Self {
        self.suppress_state_layer = Some(suppress);
        self
    }
}

impl RenderOnce for ButtonPart {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut metrics = self.icon_width.map_or_else(
            || self.common.size.metrics(),
            |width| self.common.size.icon_metrics(width).0,
        );
        let segment = self.segment.map(|segment| {
            use CornerRole::*;
            let (inner, pressed) = match segment {
                Segment::SplitLeading | Segment::SplitTrailing => match self.common.size {
                    ControlSize::ExtraSmall => (ExtraSmall, Small),
                    ControlSize::Small | ControlSize::Medium => (ExtraSmall, Medium),
                    ControlSize::Large => (Small, LargeIncreased),
                    ControlSize::ExtraLarge => (Medium, LargeIncreased),
                },
                _ => (Small, ExtraSmall),
            };
            SegmentShape {
                leading: matches!(
                    segment,
                    Segment::Only | Segment::Leading | Segment::SplitLeading
                ),
                trailing: matches!(
                    segment,
                    Segment::Only | Segment::Trailing | Segment::SplitTrailing
                ),
                outer: self.common.shape.corner(metrics.square, false),
                inner,
                pressed,
            }
        });
        let split = matches!(
            self.segment,
            Some(Segment::SplitLeading | Segment::SplitTrailing)
        );
        let palette_selection = if split { None } else { self.selected };
        let mut style = button_appearance(self.variant, palette_selection, self.common.tone).style(
            metrics,
            self.common.shape.corner(metrics.square, false),
            0.,
        );
        if self.selected.is_some() || self.presentation_selected.is_some() {
            style.selected_corner = Some(self.common.shape.corner(metrics.square, true));
        }
        if matches!(self.segment, Some(Segment::SplitTrailing)) {
            metrics.icon = split_trailing_size(self.common.size).0;
        }
        if split {
            let colors = &mut self.common.appearance.colors;
            colors.checked_content = colors.checked_content.or(colors.content);
            colors.checked_container = colors.checked_container.or(colors.container);
        }
        let checked = self
            .presentation_selected
            .or(self.selected)
            .unwrap_or(false);
        let tint = self
            .common
            .appearance
            .colors
            .content(self.common.disabled, checked)
            .unwrap_or_else(|| style.foreground(self.common.disabled, window, cx));
        let has_slots = self.slots.content.is_some()
            || self.slots.leading.is_some()
            || self.slots.trailing.is_some()
            || self.slots.trailing_content.is_some()
            || self.slots.padding.is_some();
        let content = if let Some(width) = self.width.filter(|_| !has_slots) {
            if let Some(icon) = self.icon {
                icon_slot(icon, metrics.icon).into_any_element()
            } else {
                let typography = metrics.label.style(TypographyEmphasis::Baseline);
                let padding = metrics.padding.min((f32::from(width) - 16.).max(0.) / 2.);
                let label_width = (width - px(2. * padding)).max(px(0.));
                div()
                    .flex()
                    .min_w_0()
                    .max_w_full()
                    .w(width)
                    .justify_center()
                    .px(px(padding))
                    .child(crate::text::single_line(
                        self.common.label.clone(),
                        typography,
                        1.,
                        tint,
                        (Some(label_width), 1., 1.),
                        window,
                        cx,
                    ))
                    .into_any_element()
            }
        } else {
            self.slots.width = self.width;
            if let Some(icon) = self.icon {
                self.slots.content = Some(icon_slot(icon, metrics.icon).into_any_element());
            }
            self.slots.padding = self
                .slots
                .padding
                .or_else(|| split_padding(self.common.size, self.segment));
            self.slots
                .render(self.common.label.clone(), metrics, 1., window, tint, cx)
        };
        let action = if let Some(selected) = self.selected {
            if let Some(role) = self.selection_role {
                Action::Select {
                    role,
                    selected,
                    set_position: self.set_position,
                    on_activate: self.on_activate.or_else(|| {
                        self.on_change.map(|on_change| {
                            let next = !selected;
                            InvokeAction::Full(Rc::new(move |window, cx| {
                                on_change(next, window, cx)
                            }))
                        })
                    }),
                }
            } else {
                Action::Toggle {
                    selected,
                    on_change: self.on_change.or_else(|| {
                        self.on_activate.map(|action| {
                            let callback = action.into_callback();
                            Rc::new(move |_, window: &mut Window, cx: &mut App| {
                                callback(window, cx)
                            }) as Change
                        })
                    }),
                }
            }
        } else {
            Action::Invoke(self.on_activate)
        };
        ActionControl {
            id: self.common.id,
            label: self.common.label,
            focus: self.common.focus,
            disabled: self.common.disabled,
            action,
            style,
            content,
        }
        .render_layout(
            1.,
            ActionLayout {
                segment,
                width: self.width,
                height: self.common.height,
                tab_stop: self.tab_stop,
                appearance: self.common.appearance,
                presentation_selected: self.presentation_selected,
                feedback_inset: self.feedback_inset,
                feedback_shape: self.feedback_shape,
                suppress_state_layer: self.suppress_state_layer,
                ..Default::default()
            },
            self.common.interaction_source.as_ref(),
            window,
            cx,
        )
    }
}

fn split_padding(size: ControlSize, segment: Option<Segment>) -> Option<LogicalEdges> {
    let (start, end) = match segment {
        Some(Segment::SplitLeading) => match size {
            ControlSize::ExtraSmall => (12., 10.),
            ControlSize::Small => (16., 12.),
            ControlSize::Medium => (24., 24.),
            ControlSize::Large => (48., 48.),
            ControlSize::ExtraLarge => (64., 64.),
        },
        Some(Segment::SplitTrailing) => {
            let (icon, footprint) = split_trailing_size(size);
            let edge = (footprint - icon) / 2.;
            (edge, edge)
        }
        _ => return None,
    };
    Some(LogicalEdges::new(0., end, 0., start))
}

/// Returns the default Material foreground color role for a button variant, selection state, and tone.
pub fn foreground_role(
    variant: ButtonVariant,
    selected: Option<bool>,
    tone: SemanticTone,
) -> ColorRole {
    button_appearance(variant, selected, tone).foreground
}

pub fn label_width(size: ControlSize, label: SharedString, window: &Window, cx: &App) -> Pixels {
    group_label_width(size, label, None, false, window, cx)
}

pub fn group_label_width(
    size: ControlSize,
    label: SharedString,
    padding: Option<LogicalEdges>,
    icon: bool,
    window: &Window,
    cx: &App,
) -> Pixels {
    let metrics = size.metrics();
    let theme = current_material_theme(window, cx);
    let style = metrics.label.style(TypographyEmphasis::Baseline);
    let width = gpui_material_foundation::shape_text(
        if label.contains(['\r', '\n']) {
            label.replace(['\r', '\n'], " ").into()
        } else {
            label
        },
        style,
        &theme.typography,
        1.,
        gpui::transparent_black(),
        window,
        cx,
    )
    .map_or(px(0.), |text| text.line().width.ceil());
    let padding = padding.map_or(px(metrics.padding * 2.), |padding| {
        px(non_negative_f32(padding.start) + non_negative_f32(padding.end))
    });
    (width
        + padding
        + if icon {
            px(metrics.icon + metrics.gap)
        } else {
            px(0.)
        })
    .max(px(theme.layout.density.interactive_size(1.)))
}

pub fn group_icon_width(
    size: ControlSize,
    width: IconButtonWidth,
    padding: Option<LogicalEdges>,
) -> Pixels {
    let (metrics, width) = size.icon_metrics(width);
    padding.map_or(px(width), |padding| {
        px(metrics.icon + non_negative_f32(padding.start) + non_negative_f32(padding.end))
    })
}

pub fn split_trailing_size(size: ControlSize) -> (f32, f32) {
    // Trailing icon and sum of the two horizontal spaces from SplitButton*Tokens.
    match size {
        ControlSize::ExtraSmall | ControlSize::Small => (22., 48.),
        ControlSize::Medium => (26., 56.),
        ControlSize::Large => (38., 96.),
        ControlSize::ExtraLarge => (50., 136.),
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, WindowOptions};
    use gpui_base::test_support::find;
    use gpui_material_foundation::MaterialRoot;
    use gpui_material_theme::MaterialTheme;

    use super::*;

    #[gpui::test]
    fn selectable_button_part_exposes_radio_and_tab_semantics(cx: &mut TestAppContext) {
        struct Probe;

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .gap_2()
                    .child(
                        ButtonPart::new("r1", "Rule", px(80.))
                            .selected(Some(true))
                            .selection_role(Some(Role::RadioButton))
                            .set_position(Some((1, 3))),
                    )
                    .child(
                        ButtonPart::new("r2", "Global", px(80.))
                            .selected(Some(false))
                            .selection_role(Some(Role::RadioButton))
                            .set_position(Some((2, 3)))
                            .on_activate(|_, _| {}),
                    )
                    .child(
                        ButtonPart::new("r3", "Direct", px(80.))
                            .selected(Some(false))
                            .selection_role(Some(Role::RadioButton))
                            .set_position(Some((3, 3)))
                            .disabled(true)
                            .on_activate(|_, _| {}),
                    )
                    .child(
                        ButtonPart::new("t1", "Overview", px(90.))
                            .selected(Some(true))
                            .selection_role(Some(Role::Tab))
                            .set_position(Some((1, 2))),
                    )
                    .child(
                        ButtonPart::new("t2", "Details", px(90.))
                            .selected(Some(false))
                            .selection_role(Some(Role::Tab))
                            .set_position(Some((2, 2)))
                            .on_activate(|_, _| {}),
                    )
            }
        }

        use gpui_material_foundation::test::TestAppContextExt as _;

        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) =
            cx.open_material_window(WindowOptions::default(), |_, cx| cx.new(|_| Probe));
        cx.update_window(handle, |_, window, cx| {
            window.draw(cx).clear(cx);
            let r1 = find(window, &[], &"r1".into()).expect("r1 snapshot");
            let r2 = find(window, &[], &"r2".into()).expect("r2 snapshot");
            let r3 = find(window, &[], &"r3".into()).expect("r3 snapshot");
            let t1 = find(window, &[], &"t1".into()).expect("t1 snapshot");
            let t2 = find(window, &[], &"t2".into()).expect("t2 snapshot");

            assert_eq!(r1.role(), Some(Role::RadioButton));
            assert_eq!(r1.checked(), Some(true));
            assert_eq!(r1.selected(), None);

            assert_eq!(r2.role(), Some(Role::RadioButton));
            assert_eq!(r2.checked(), Some(false));

            assert_eq!(r3.role(), Some(Role::RadioButton));
            assert_eq!(r3.disabled(), Some(true));

            assert_eq!(t1.role(), Some(Role::Tab));
            assert_eq!(t1.selected(), Some(true));
            assert_eq!(t1.checked(), None);

            assert_eq!(t2.role(), Some(Role::Tab));
            assert_eq!(t2.selected(), Some(false));
            assert_eq!(t2.checked(), None);
        })
        .unwrap();
    }

    #[gpui::test]
    fn composition_hooks_expose_foreground_role_and_configure_feedback_overrides(
        cx: &mut TestAppContext,
    ) {
        // foreground_role matches button_appearance across variants, selection states, and tones.
        for variant in [
            ButtonVariant::Elevated,
            ButtonVariant::Filled,
            ButtonVariant::FilledTonal,
            ButtonVariant::Outlined,
            ButtonVariant::Text,
        ] {
            for selected in [None, Some(false), Some(true)] {
                for tone in [
                    SemanticTone::Default,
                    SemanticTone::Danger,
                    SemanticTone::Success,
                    SemanticTone::Warning,
                    SemanticTone::Info,
                ] {
                    assert_eq!(
                        foreground_role(variant, selected, tone),
                        button_appearance(variant, selected, tone).foreground
                    );
                }
            }
        }

        // feedback_inset sanitizes negative and non-finite inputs.
        assert_eq!(
            ButtonPart::new("neg", "Neg", px(80.))
                .feedback_inset(px(-5.))
                .feedback_inset,
            px(0.)
        );
        assert_eq!(
            ButtonPart::new("nan", "NaN", px(80.))
                .feedback_inset(px(f32::NAN))
                .feedback_inset,
            px(0.)
        );
        let suppress = Rc::new(Cell::new(true));
        let shaped = ButtonPart::new("part", "Part", px(80.))
            .feedback_inset(px(3.))
            .feedback_shape(Some(CornerRole::Medium.shape()))
            .suppress_state_layer(suppress.clone());
        assert_eq!(shaped.feedback_inset, px(3.));
        assert_eq!(shaped.feedback_shape, Some(CornerRole::Medium.shape()));
        assert!(
            shaped
                .suppress_state_layer
                .as_ref()
                .is_some_and(|s| s.get())
        );

        struct HookHost(Rc<Cell<bool>>);

        impl Render for HookHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().flex().gap_2().child(
                    ButtonPart::new("hooked", "Hooked", px(96.))
                        .selected(Some(true))
                        .feedback_inset(px(4.))
                        .feedback_shape(Some(CornerRole::Full.shape()))
                        .suppress_state_layer(self.0.clone())
                        .on_activate(|_, _| {}),
                )
            }
        }

        use gpui_material_foundation::test::TestAppContextExt as _;

        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (handle, _) = cx.open_material_window(WindowOptions::default(), move |_, cx| {
            cx.new(|_| HookHost(suppress))
        });
        cx.update_window(handle, |_, window, cx| {
            window.draw(cx).clear(cx);
            assert!(find(window, &[], &"hooked".into()).is_some());
        })
        .unwrap();
    }
}
