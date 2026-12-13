//! Multi-select Material 3 [`Combobox`] / tag input with inline removable [`Chip`](gpui_material_components::Chip) tokens.

mod popup;
mod render;
mod state;

use std::{cell::RefCell, fmt, rc::Rc};

use gpui::{App, ElementId, Entity, IntoElement, Pixels, SharedString, Window, px};
use gpui_material_components::{Icon, MenuSurfaceStyle, TextFieldVariant};

pub use state::ComboboxState;

/// Events emitted by [`ComboboxState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComboboxEvent {
    /// The list of selected option values / custom tags changed.
    Change(Vec<SharedString>),
}

/// A selectable option displayed in a [`Combobox`] menu.
#[derive(Clone)]
pub struct ComboboxOption {
    /// Stable value identifier stored in the selected values list.
    pub value: SharedString,
    /// Visible and searchable option label.
    pub label: SharedString,
    /// Whether this option is disabled and skipped by pointer and keyboard selection.
    pub disabled: bool,
    /// Optional supporting text rendered beneath the label in the popup menu.
    pub supporting: Option<SharedString>,
    icon: Option<Rc<RefCell<Option<Icon>>>>,
}

impl fmt::Debug for ComboboxOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComboboxOption")
            .field("value", &self.value)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .field("supporting", &self.supporting)
            .field("has_icon", &self.icon.is_some())
            .finish()
    }
}

impl PartialEq for ComboboxOption {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.label == other.label
            && self.disabled == other.disabled
            && self.supporting == other.supporting
            && self.icon.is_some() == other.icon.is_some()
    }
}

impl Eq for ComboboxOption {}

impl ComboboxOption {
    /// Creates a combobox option with a stable value identifier and visible label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            supporting: None,
            icon: None,
        }
    }

    /// Creates a combobox option whose value and visible label are identical.
    pub fn from_label(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self::new(label.clone(), label)
    }

    /// Marks this option as disabled, preventing pointer and keyboard toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets a leading decorative icon displayed beside the option label in the popup menu.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(Rc::new(RefCell::new(Some(icon))));
        self
    }

    /// Sets supporting text displayed beneath the option label in the popup menu.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    pub(super) fn has_icon(&self) -> bool {
        self.icon.is_some()
    }

    pub(super) fn take_icon(&self) -> Option<Icon> {
        self.icon.as_ref().and_then(|slot| slot.borrow_mut().take())
    }
}

pub(super) type OnChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
pub(super) type ActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Multi-select Material 3 combobox / tag input combining Filled or Outlined field chrome,
/// inline removable [`Chip::input`](gpui_material_components::Chip::input) tokens,
/// live query filtering, optional custom tag creation, and an anchored Material menu.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    label: SharedString,
    state: Entity<ComboboxState>,
    options: Rc<[ComboboxOption]>,
    variant: TextFieldVariant,
    placeholder: Option<SharedString>,
    supporting_text: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    clearable: bool,
    allow_custom_tags: bool,
    max_selected: Option<usize>,
    empty_label: Option<SharedString>,
    match_anchor_width: bool,
    popup_width: Pixels,
    appearance: MenuSurfaceStyle,
    on_change: Option<OnChange>,
}

impl Combobox {
    /// Creates an outlined multi-select combobox bound to `state` and populated from `options`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<ComboboxState>,
        options: impl IntoIterator<Item = ComboboxOption>,
    ) -> Self {
        Self::with_shared_options(id, label, state, options.into_iter().collect::<Vec<_>>())
    }

    /// Creates a [`TextFieldVariant::Filled`] multi-select combobox.
    pub fn filled(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<ComboboxState>,
        options: impl IntoIterator<Item = ComboboxOption>,
    ) -> Self {
        Self::new(id, label, state, options).variant(TextFieldVariant::Filled)
    }

    /// Creates a [`TextFieldVariant::Outlined`] multi-select combobox.
    pub fn outlined(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<ComboboxState>,
        options: impl IntoIterator<Item = ComboboxOption>,
    ) -> Self {
        Self::new(id, label, state, options).variant(TextFieldVariant::Outlined)
    }

    /// Uses a caller-retained option slice to avoid per-render collection.
    pub fn with_shared_options(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<ComboboxState>,
        options: impl Into<Rc<[ComboboxOption]>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            options: options.into(),
            variant: TextFieldVariant::Outlined,
            placeholder: None,
            supporting_text: None,
            error: None,
            disabled: false,
            clearable: false,
            allow_custom_tags: false,
            max_selected: None,
            empty_label: None,
            match_anchor_width: true,
            popup_width: px(240.),
            appearance: MenuSurfaceStyle::default(),
            on_change: None,
        }
    }

    /// Sets the Material text-field chrome variant (`Filled` or `Outlined`, default `Outlined`).
    pub fn variant(mut self, variant: TextFieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets placeholder text displayed when no tags are selected and the query is empty.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.placeholder = (!text.trim().is_empty()).then_some(text);
        self
    }

    /// Sets helper text rendered beneath the field when no error message is active.
    pub fn supporting_text(mut self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.supporting_text = (!text.trim().is_empty()).then_some(text);
        self
    }

    /// Marks the combobox invalid and displays an error message beneath the field.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        let message = message.into();
        self.error = (!message.trim().is_empty()).then_some(message);
        self
    }

    /// Disables the combobox, its inline query input, tag removal, and dropdown popup.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a trailing clear button when tags or query text are present. Defaults to `false`.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Allows pressing `Enter` (or clicking the creation row) to add custom tags not present in `options`.
    /// Defaults to `false`.
    pub fn allow_custom_tags(mut self, allow: bool) -> Self {
        self.allow_custom_tags = allow;
        self
    }

    /// Caps the maximum number of selected tags.
    pub fn max_selected(mut self, max: usize) -> Self {
        self.max_selected = Some(max);
        self
    }

    /// Overrides the empty-state message shown when no options match the filter (defaults to
    /// [`gpui_material_theme::MaterialStrings::no_matching_options`]).
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = Some(label.into());
        self
    }

    /// Sizes the popup menu to match the anchor field's width when `true` (default), or uses [`Self::popup_width`] when `false`.
    pub fn match_anchor_width(mut self, matches: bool) -> Self {
        self.match_anchor_width = matches;
        self
    }

    /// Sets the independent popup width used with [`Self::match_anchor_width`]`(false)`.
    pub fn popup_width(mut self, width: Pixels) -> Self {
        if f32::from(width).is_finite() && width > px(0.) {
            self.popup_width = width;
        }
        self
    }

    /// Overrides the popup menu surface shape, elevation, padding, and border styling.
    pub fn appearance(mut self, appearance: MenuSurfaceStyle) -> Self {
        self.appearance = appearance;
        self
    }

    /// Invoked whenever the selected tags change via menu toggle, chip removal, `Backspace`,
    /// custom tag creation, or clearing.
    pub fn on_change(
        mut self,
        callback: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::state::{OptionSnapshot, contains_ignore_case};
    use super::*;

    #[test]
    fn combobox_option_snapshot_filters_by_label_and_value_case_insensitively() {
        let mut snapshot = OptionSnapshot::default();
        let options: Rc<[ComboboxOption]> = vec![
            ComboboxOption::new("rs", "Rust").supporting("Systems programming"),
            ComboboxOption::new("ts", "TypeScript"),
            ComboboxOption::new("py", "Python").disabled(true),
        ]
        .into();

        assert!(snapshot.reconcile(&options, &SharedString::default()));
        assert_eq!(snapshot.visible.len(), 3);

        // Filter by label substring
        assert!(snapshot.reconcile(&options, &"script".into()));
        assert_eq!(snapshot.visible.len(), 1);
        assert_eq!(snapshot.visible[0].value.as_ref(), "ts");

        // Filter by value
        assert!(snapshot.reconcile(&options, &"RS".into()));
        assert_eq!(snapshot.visible.len(), 1);
        assert_eq!(snapshot.visible[0].label.as_ref(), "Rust");

        // Unicode case-insensitive match
        assert!(contains_ignore_case("Café", "CAFÉ", "café"));
    }
}
