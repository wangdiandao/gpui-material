use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};

use crate::action::{Action, InvokeAction};

use super::{
    appearance::button_appearance,
    appearance_builders, common_builders, labeled_button_builders, slot_builders,
    slots::{Slots, loading_overlay},
    types::{ButtonLoadingStyle, ButtonVariant, Common},
};

/// A labeled Material action. Activation uses Base's pointer, keyboard and
/// accessibility behavior and invokes the application callback once.
#[derive(IntoElement)]
pub struct Button {
    pub(super) common: Common,
    pub(super) variant: ButtonVariant,
    pub(super) slots: Slots,
    on_activate: Option<InvokeAction>,
    scale: f32,
}

impl Button {
    /// Creates a button with the default [`ButtonVariant::Filled`] emphasis.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            common: Common::new(id, label),
            variant: ButtonVariant::default(),
            slots: Slots::default(),
            on_activate: None,
            scale: 1.,
        }
    }

    /// Creates a Filled button.
    pub fn filled(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Filled)
    }

    /// Creates a Filled Tonal button.
    pub fn tonal(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::FilledTonal)
    }

    /// Creates an Elevated button.
    pub fn elevated(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Elevated)
    }

    /// Creates an Outlined button.
    pub fn outlined(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Outlined)
    }

    /// Creates a Text button.
    pub fn text(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Text)
    }

    common_builders!();
    appearance_builders!();
    slot_builders!();
    labeled_button_builders!();

    /// Sets the visual emphasis variant. Defaults to [`ButtonVariant::Filled`].
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Shows a centered inline loading indicator while suppressing activation and preserving the
    /// button's resting width. Keeps the active palette unless `.disabled(true)` is also set.
    ///
    /// Indicator appearance is controlled by [`Self::loading_style`], defaulting to
    /// [`ButtonLoadingStyle::Auto`].
    pub fn loading(mut self, loading: bool) -> Self {
        self.common.loading = loading;
        self
    }

    /// Selects the indicator rendered when `.loading(true)` is active. Defaults to
    /// [`ButtonLoadingStyle::Auto`].
    pub fn loading_style(mut self, style: ButtonLoadingStyle) -> Self {
        self.common.loading_style = style;
        self
    }

    #[cfg(feature = "feedback")]
    pub(crate) fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    #[cfg(feature = "feedback")]
    pub(crate) fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        let id = id.into();
        self.common.accessibility_id = (!id.trim().is_empty()).then_some(id);
        self
    }

    #[cfg(feature = "feedback")]
    pub(crate) fn aria_expanded(mut self, expanded: bool) -> Self {
        self.common.aria_expanded = Some(expanded);
        self
    }

    /// Invoked once when the button is activated via pointer click, keyboard Enter/Space, or assistive technology.
    ///
    /// Replaces any previously registered `.on_activate(...)` or `.on_accessible_activate(...)` handler.
    pub fn on_activate(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_activate = Some(InvokeAction::Full(Rc::new(handler)));
        self
    }

    /// Registers only the accessibility click action (`AccessibleAction::Click`), leaving pointer
    /// and keyboard activation to an enclosing trigger container such as `Menu::composed` or
    /// `gpui_base::Popover`.
    ///
    /// Press feedback and focus remain active while avoiding `on_click` conflicts with container
    /// `on_mouse_down` handlers. Replaces any previously registered `.on_activate(...)` or
    /// `.on_accessible_activate(...)` handler.
    pub fn on_accessible_activate(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(InvokeAction::AccessibleOnly(Rc::new(handler)));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut metrics = self.common.size.metrics();
        if self.variant == ButtonVariant::Text
            && self.common.size == crate::control_style::ControlSize::Small
        {
            metrics.padding = 12.;
        }
        let appearance = button_appearance(self.variant, None, self.common.tone);
        let style = appearance.style(
            metrics,
            self.common.shape.corner(metrics.square, false),
            58.,
        );
        let tint = self
            .common
            .appearance
            .colors
            .content(self.common.disabled, false)
            .unwrap_or_else(|| style.foreground(self.common.disabled, window, cx));
        let full_width = self.common.full_width;
        let mut slots = self.slots;
        slots.full_width = full_width;
        let resting_content = slots.render(
            self.common.label.clone(),
            metrics,
            self.scale,
            window,
            tint,
            cx,
        );
        let content = if self.common.loading {
            loading_overlay(
                &self.common.id,
                resting_content,
                metrics.icon * self.scale,
                tint,
                self.common.loading_style,
                full_width,
                window,
                cx,
            )
        } else {
            resting_content
        };
        self.common.render_scaled(
            content,
            style,
            Action::Invoke(self.on_activate),
            self.scale,
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_activation_modes_replace_each_other() {
        let button = Button::new("b", "Open").on_accessible_activate(|_, _| {});
        assert!(matches!(
            button.on_activate,
            Some(InvokeAction::AccessibleOnly(_))
        ));
        let button = button.on_activate(|_, _| {});
        assert!(matches!(button.on_activate, Some(InvokeAction::Full(_))));
        let button = button.on_accessible_activate(|_, _| {});
        assert!(matches!(
            button.on_activate,
            Some(InvokeAction::AccessibleOnly(_))
        ));
    }
}
