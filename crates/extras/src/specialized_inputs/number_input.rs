mod render;
mod state;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::{AnyElement, App, ElementId, Entity, IntoElement, SharedString, Window};
use gpui_material_components::{TextFieldColors, TextFieldVariant};

pub use state::{NumberInputEvent, NumberInputState, NumberStepAction};

/// Layout of the decrement and increment stepper buttons on [`NumberInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberInputStepper {
    /// Places decrement at the logical start and increment at the logical end (default).
    #[default]
    Split,
    /// Groups decrement and increment together at the logical end of the field.
    Trailing,
    /// Omits visible stepper buttons while keeping keyboard `Up`/`Down` stepping.
    None,
}

pub(super) type StepCallback = Rc<dyn Fn(NumberStepAction, &mut Window, &mut App)>;
pub(super) type ChangeCallback = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;

/// Material 3 numeric input with Filled/Outlined presentation, decrement/increment
/// stepper buttons, bounds clamping, keyboard `Up`/`Down` stepping, and spinbutton
/// accessibility semantics.
#[derive(IntoElement)]
pub struct NumberInput {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) state: Entity<NumberInputState>,
    pub(super) variant: TextFieldVariant,
    pub(super) stepper: NumberInputStepper,
    pub(super) placeholder: Option<SharedString>,
    pub(super) prefix: Option<AnyElement>,
    pub(super) suffix: Option<AnyElement>,
    pub(super) supporting: Option<SharedString>,
    pub(super) error: Option<SharedString>,
    pub(super) invalid: bool,
    pub(super) disabled: bool,
    pub(super) required: bool,
    pub(super) show_label: bool,
    pub(super) decrement_label: Option<SharedString>,
    pub(super) increment_label: Option<SharedString>,
    pub(super) colors: TextFieldColors,
    pub(super) on_step: Option<StepCallback>,
    pub(super) on_change: Option<ChangeCallback>,
}

impl NumberInput {
    /// Creates a Filled Material 3 numeric input bound to `state`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<NumberInputState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            variant: TextFieldVariant::Filled,
            stepper: NumberInputStepper::Split,
            placeholder: None,
            prefix: None,
            suffix: None,
            supporting: None,
            error: None,
            invalid: false,
            disabled: false,
            required: false,
            show_label: true,
            decrement_label: None,
            increment_label: None,
            colors: TextFieldColors::default(),
            on_step: None,
            on_change: None,
        }
    }

    /// Creates a Filled Material 3 numeric input bound to `state`.
    pub fn filled(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<NumberInputState>,
    ) -> Self {
        Self::new(id, label, state).variant(TextFieldVariant::Filled)
    }

    /// Creates an Outlined Material 3 numeric input bound to `state`.
    pub fn outlined(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<NumberInputState>,
    ) -> Self {
        Self::new(id, label, state).variant(TextFieldVariant::Outlined)
    }

    /// Chooses Filled or Outlined container styling.
    pub fn variant(mut self, variant: TextFieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Configures the placement of the decrement and increment stepper buttons.
    pub fn stepper(mut self, stepper: NumberInputStepper) -> Self {
        self.stepper = stepper;
        self
    }

    /// Sets placeholder hint text shown when the field is empty.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Adds a decorative prefix element before the numeric text (such as a currency sign).
    pub fn prefix(mut self, element: impl IntoElement) -> Self {
        self.prefix = Some(element.into_any_element());
        self
    }

    /// Adds a decorative suffix element after the numeric text (such as a unit label).
    pub fn suffix(mut self, element: impl IntoElement) -> Self {
        self.suffix = Some(element.into_any_element());
        self
    }

    /// Sets supporting text below the field.
    pub fn supporting_text(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// Marks the input invalid and displays an error message below the field.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self.invalid = true;
        self
    }

    /// Marks the input invalid without replacing the supporting message.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Disables editing and stepper interaction for this render.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Exposes the field as required to assistive technology.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Controls whether the visible floating label is rendered. The constructor label
    /// continues to provide the accessible name.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Overrides the accessible label for the decrement button (defaults to
    /// [`gpui_material_theme::MaterialStrings::decrease`], `"Decrease"`).
    pub fn decrement_label(mut self, label: impl Into<SharedString>) -> Self {
        self.decrement_label = Some(label.into());
        self
    }

    /// Overrides the accessible label for the increment button (defaults to
    /// [`gpui_material_theme::MaterialStrings::increase`], `"Increase"`).
    pub fn increment_label(mut self, label: impl Into<SharedString>) -> Self {
        self.increment_label = Some(label.into());
        self
    }

    /// Supplies per-state color overrides for the underlying Material [`gpui_material_components::TextField`].
    pub fn colors(mut self, colors: TextFieldColors) -> Self {
        self.colors = colors;
        self
    }

    /// Invoked whenever a stepper button or `Up`/`Down` key requests a step.
    pub fn on_step(
        mut self,
        handler: impl Fn(NumberStepAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_step = Some(Rc::new(handler));
        self
    }

    /// Invoked whenever stepping changes the parsed numeric value.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}
