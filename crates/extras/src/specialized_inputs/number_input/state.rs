use gpui::{
    App, AppContext, Context, Empty, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, SharedString, Subscription, Window,
};
use gpui_base::{StepAction as BaseStepAction, step_value};
use gpui_material_components::{TextFieldEvent, TextFieldState};

/// Direction of a discrete step on [`super::NumberInput`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberStepAction {
    /// Decrease the numeric value by one step.
    Decrement,
    /// Increase the numeric value by one step.
    Increment,
}

impl From<BaseStepAction> for NumberStepAction {
    fn from(action: BaseStepAction) -> Self {
        match action {
            BaseStepAction::Decrement => Self::Decrement,
            BaseStepAction::Increment => Self::Increment,
        }
    }
}

impl From<NumberStepAction> for BaseStepAction {
    fn from(action: NumberStepAction) -> Self {
        match action {
            NumberStepAction::Decrement => Self::Decrement,
            NumberStepAction::Increment => Self::Increment,
        }
    }
}

/// Events emitted by [`NumberInputState`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberInputEvent {
    /// The parsed numeric value changed (either by typing or stepping).
    Change(Option<f64>),
    /// A stepper button or `Up`/`Down` key stepped the value.
    Step(NumberStepAction),
    /// The user pressed `Enter` in the numeric editor.
    Submit(Option<f64>),
}

/// Retained state for a Material 3 [`super::NumberInput`].
///
/// Owns the inner [`TextFieldState`], numeric bounds, step size, and optional fixed
/// decimal precision. Subscribe to [`NumberInputEvent`] to react to edits and steps.
pub struct NumberInputState {
    editor: Entity<TextFieldState>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    precision: Option<usize>,
    _subscriptions: Vec<Subscription>,
}

impl NumberInputState {
    /// Creates an empty numeric input state with a default step of `1.0`.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            let mut state = TextFieldState::new(window, cx);
            state.ensure_number_mask();
            state
        });
        let subscriptions = vec![
            cx.observe(&editor, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &editor,
                window,
                |_, editor, event: &TextFieldEvent, _, cx| match event {
                    TextFieldEvent::Change => {
                        let parsed = parse_number(editor.read(cx).unmask_value().as_str());
                        cx.emit(NumberInputEvent::Change(parsed));
                        cx.notify();
                    }
                    TextFieldEvent::PressEnter { .. } => {
                        let parsed = parse_number(editor.read(cx).unmask_value().as_str());
                        cx.emit(NumberInputEvent::Submit(parsed));
                    }
                    _ => {}
                },
            ),
        ];
        Self {
            editor,
            min: None,
            max: None,
            step: 1.0,
            precision: None,
            _subscriptions: subscriptions,
        }
    }

    /// Sets the initial numeric value during state construction.
    pub fn default_value(self, value: f64, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let clamped = clamp_value(value, self.min, self.max);
        let formatted = format_number(clamped, self.step, self.precision, "");
        self.editor
            .update(cx, |editor, cx| editor.set_value(formatted, window, cx));
        self
    }

    /// Sets the inclusive lower bound during construction. Non-finite values are ignored.
    pub fn min(mut self, min: f64) -> Self {
        if min.is_finite() {
            self.min = Some(min);
        }
        self
    }

    /// Sets the inclusive upper bound during construction. Non-finite values are ignored.
    pub fn max(mut self, max: f64) -> Self {
        if max.is_finite() {
            self.max = Some(max);
        }
        self
    }

    /// Sets inclusive lower and upper bounds during construction.
    ///
    /// If `min > max`, the bounds are swapped so `min <= max`.
    pub fn bounds(mut self, min: f64, max: f64) -> Self {
        if min.is_finite() && max.is_finite() {
            let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
            self.min = Some(lo);
            self.max = Some(hi);
        }
        self
    }

    /// Sets the step increment used by buttons and `Up`/`Down` keys.
    /// Non-finite or non-positive steps are ignored.
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }

    /// Fixes the number of decimal digits formatted after stepping or calling [`Self::set_value`].
    pub fn precision(mut self, digits: usize) -> Self {
        self.precision = Some(digits.min(12));
        self
    }

    /// Updates the inclusive lower bound.
    pub fn set_min(&mut self, min: Option<f64>, cx: &mut Context<Self>) {
        self.min = min.filter(|v| v.is_finite());
        cx.notify();
    }

    /// Updates the inclusive upper bound.
    pub fn set_max(&mut self, max: Option<f64>, cx: &mut Context<Self>) {
        self.max = max.filter(|v| v.is_finite());
        cx.notify();
    }

    /// Updates the step size. Non-finite or non-positive values are ignored.
    pub fn set_step(&mut self, step: f64, cx: &mut Context<Self>) {
        if step.is_finite() && step > 0.0 {
            self.step = step;
            cx.notify();
        }
    }

    /// Returns the configured lower bound, if any.
    pub fn min_value(&self) -> Option<f64> {
        self.min
    }

    /// Returns the configured upper bound, if any.
    pub fn max_value(&self) -> Option<f64> {
        self.max
    }

    /// Returns the configured step size.
    pub fn step_value(&self) -> f64 {
        self.step
    }

    /// Returns the current parsed numeric value, or `None` when empty or incomplete.
    pub fn value(&self, cx: &App) -> Option<f64> {
        parse_number(self.editor.read(cx).unmask_value().as_str())
    }

    /// Returns the current formatted text in the editor.
    pub fn text(&self, cx: &App) -> SharedString {
        self.editor.read(cx).value()
    }

    /// Replaces the numeric value, clamping to configured bounds without emitting [`NumberInputEvent::Change`].
    pub fn set_value(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        if !value.is_finite() {
            return;
        }
        let clamped = clamp_value(value, self.min, self.max);
        let current = self.editor.read(cx).unmask_value();
        let formatted = format_number(clamped, self.step, self.precision, current.as_str());
        self.editor
            .update(cx, |editor, cx| editor.set_value(formatted, window, cx));
        cx.notify();
    }

    /// Replaces the raw editor text without emitting [`NumberInputEvent::Change`].
    pub fn set_text(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text: SharedString = text.into();
        self.editor
            .update(cx, |editor, cx| editor.set_value(text, window, cx));
        cx.notify();
    }

    /// Returns whether the editor is disabled.
    pub fn is_disabled(&self, cx: &App) -> bool {
        self.editor.read(cx).presentation().is_disabled()
    }

    /// Sets whether the editor is disabled.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |editor, cx| editor.set_disabled(disabled, cx));
        cx.notify();
    }

    /// Returns whether the editor is read-only.
    pub fn is_readonly(&self, cx: &App) -> bool {
        self.editor.read(cx).presentation().is_readonly()
    }

    /// Sets whether the editor is read-only.
    pub fn set_readonly(&mut self, readonly: bool, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |editor, cx| editor.set_readonly(readonly, cx));
        cx.notify();
    }

    /// Returns whether stepping upward is currently permitted.
    pub fn can_increment(&self, cx: &App) -> bool {
        if self.is_disabled(cx) || self.is_readonly(cx) {
            return false;
        }
        match (self.value(cx), self.max) {
            (Some(value), Some(max)) => value < max,
            _ => true,
        }
    }

    /// Returns whether stepping downward is currently permitted.
    pub fn can_decrement(&self, cx: &App) -> bool {
        if self.is_disabled(cx) || self.is_readonly(cx) {
            return false;
        }
        match (self.value(cx), self.min) {
            (Some(value), Some(min)) => value > min,
            _ => true,
        }
    }

    /// Steps the current value in `action` direction, clamping to configured bounds.
    ///
    /// Returns `true` when the value changed.
    pub fn step_by(
        &mut self,
        action: NumberStepAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.is_disabled(cx) || self.is_readonly(cx) {
            return false;
        }
        let raw = self.editor.read(cx).unmask_value();
        let next = compute_step(
            raw.as_str(),
            action,
            self.step,
            self.min,
            self.max,
            self.precision,
        );
        let Some(next) = next else {
            return false;
        };
        let parsed = parse_number(&next);
        self.editor
            .update(cx, |editor, cx| editor.set_value(next, window, cx));
        cx.emit(NumberInputEvent::Step(action));
        cx.emit(NumberInputEvent::Change(parsed));
        cx.notify();
        true
    }

    /// Increments the numeric value by one step.
    pub fn increment(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.step_by(NumberStepAction::Increment, window, cx)
    }

    /// Decrements the numeric value by one step.
    pub fn decrement(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.step_by(NumberStepAction::Decrement, window, cx)
    }

    /// Moves keyboard focus to the inner numeric text editor.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |editor, cx| editor.focus(window, cx));
    }

    /// Returns the underlying retained [`TextFieldState`] editor entity.
    pub fn editor(&self) -> &Entity<TextFieldState> {
        &self.editor
    }
}

impl Focusable for NumberInputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.read(cx).focus_handle(cx)
    }
}

impl EventEmitter<NumberInputEvent> for NumberInputState {}

impl Render for NumberInputState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

pub(super) fn parse_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = trimmed.parse::<f64>().ok()?;
    parsed.is_finite().then_some(parsed)
}

pub(super) fn clamp_value(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let mut clamped = value;
    if let Some(min) = min {
        clamped = clamped.max(min);
    }
    if let Some(max) = max {
        clamped = clamped.min(max);
    }
    if clamped == 0.0 { 0.0 } else { clamped }
}

fn fraction_digits(value: &str) -> usize {
    value.split('.').nth(1).map_or(0, |frac| frac.len())
}

fn format_number(value: f64, step: f64, precision: Option<usize>, current_text: &str) -> String {
    let clean = if value == 0.0 { 0.0 } else { value };
    if let Some(digits) = precision {
        return format!("{clean:.digits$}");
    }
    let digits = fraction_digits(current_text).max(fraction_digits(&step.to_string()));
    format!("{clean:.digits$}")
}

pub(super) fn compute_step(
    current_text: &str,
    action: NumberStepAction,
    step: f64,
    min: Option<f64>,
    max: Option<f64>,
    precision: Option<usize>,
) -> Option<String> {
    let stepped = step_value(current_text, action.into(), step, min, max)?;
    if let Some(digits) = precision {
        let parsed = parse_number(&stepped)?;
        let clean = if parsed == 0.0 { 0.0 } else { parsed };
        Some(format!("{clean:.digits$}"))
    } else if stepped == "-0" || stepped.starts_with("-0.") && parse_number(&stepped) == Some(0.0) {
        Some(stepped.trim_start_matches('-').to_owned())
    } else {
        Some(stepped)
    }
}
