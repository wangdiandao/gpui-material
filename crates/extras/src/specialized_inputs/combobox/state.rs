use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    ListAlignment, ListOffset, ListState, Pixels, SharedString, Subscription, Window, px,
};
use gpui_material_components::{TextFieldEvent, TextFieldState};

use super::{ComboboxEvent, ComboboxOption};

/// Retains the filtered option snapshot so unchanged queries/options avoid re-filtering.
#[derive(Default)]
pub(super) struct OptionSnapshot {
    pub(super) source: Rc<[ComboboxOption]>,
    query: SharedString,
    pub(super) visible: Rc<[ComboboxOption]>,
}

impl OptionSnapshot {
    pub(super) fn reconcile(
        &mut self,
        source: &Rc<[ComboboxOption]>,
        query: &SharedString,
    ) -> bool {
        let has_fresh_icons =
            !Rc::ptr_eq(&self.source, source) && source.iter().any(ComboboxOption::has_icon);
        let source_unchanged = !has_fresh_icons
            && (Rc::ptr_eq(&self.source, source) || self.source.as_ref() == source.as_ref());
        if !Rc::ptr_eq(&self.source, source) {
            self.source = source.clone();
        }
        if source_unchanged && &self.query == query {
            return false;
        }
        let trimmed = query.trim();
        self.visible = if trimmed.is_empty() {
            self.source.clone()
        } else {
            let query_lower = trimmed.to_lowercase();
            self.source
                .iter()
                .filter(|option| {
                    contains_ignore_case(&option.label, trimmed, &query_lower)
                        || contains_ignore_case(&option.value, trimmed, &query_lower)
                })
                .cloned()
                .collect()
        };
        self.query = query.clone();
        true
    }
}

pub(super) fn contains_ignore_case(haystack: &str, needle_raw: &str, needle_lower: &str) -> bool {
    if haystack.is_ascii() && needle_raw.is_ascii() {
        needle_raw.is_empty()
            || haystack
                .as_bytes()
                .windows(needle_raw.len())
                .any(|window| window.eq_ignore_ascii_case(needle_raw.as_bytes()))
    } else {
        haystack.to_lowercase().contains(needle_lower)
    }
}

/// Retained state for a multi-select [`super::Combobox`] / tag input.
///
/// Owns the inline filter query [`TextFieldState`], ordered selected values,
/// popup visibility, active keyboard option, and dropdown list scroll state.
pub struct ComboboxState {
    pub(super) input: Entity<TextFieldState>,
    pub(super) selected: Vec<SharedString>,
    pub(super) open: bool,
    pub(super) disabled: bool,
    pub(super) active: Option<SharedString>,
    active_index: Option<usize>,
    pub(super) toggle_focus: FocusHandle,
    pub(super) scroll: ListState,
    presented: Rc<[ComboboxOption]>,
    presented_count: usize,
    metrics: Option<(Pixels, Pixels, gpui_material_theme::Typography, u64)>,
    options: OptionSnapshot,
    _subscriptions: Vec<Subscription>,
}

impl ComboboxState {
    /// Creates an empty combobox state with an internal single-line query input.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextFieldState::new(window, cx));
        let observe_input = cx.observe(&input, |_, _, cx| cx.notify());
        let subscribe_input = cx.subscribe_in(&input, window, |state, input, event, window, cx| {
            if !matches!(event, TextFieldEvent::Change) || state.disabled {
                return;
            }
            if input.update(cx, |input, cx| {
                input.marked_text_range(window, cx).is_some()
            }) {
                return;
            }
            state.active = None;
            state.active_index = None;
            if !state.open {
                state.open = true;
            }
            cx.notify();
        });
        Self {
            input,
            selected: Vec::new(),
            open: false,
            disabled: false,
            active: None,
            active_index: None,
            toggle_focus: cx.focus_handle(),
            scroll: ListState::new(0, ListAlignment::Top, px(280.)),
            presented: Rc::default(),
            presented_count: 0,
            metrics: None,
            options: OptionSnapshot::default(),
            _subscriptions: vec![observe_input, subscribe_input],
        }
    }

    /// Pre-populates the initial selected values, preserving order and ignoring blank or duplicate entries.
    pub fn default_selected(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected = deduplicate_values(values);
        self
    }

    /// Returns the currently selected values in insertion order.
    pub fn selected(&self) -> &[SharedString] {
        &self.selected
    }

    /// Returns `true` if `value` is currently selected.
    pub fn is_selected(&self, value: &str) -> bool {
        self.selected.iter().any(|item| item.as_ref() == value)
    }

    /// Replaces the selected values, preserving order and deduplicating entries.
    pub fn set_selected(
        &mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) {
        let next = deduplicate_values(values);
        if self.selected != next {
            self.selected = next;
            cx.emit(ComboboxEvent::Change(self.selected.clone()));
            cx.notify();
        }
    }

    /// Toggles `value` in the selection, respecting an optional `max_selected` cap.
    ///
    /// Deselecting an already-selected value always succeeds even at the limit.
    /// Returns `true` if the selection changed.
    pub fn toggle_value(
        &mut self,
        value: impl Into<SharedString>,
        max_selected: Option<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        let value = value.into();
        if let Some(pos) = self.selected.iter().position(|item| item == &value) {
            self.selected.remove(pos);
            cx.emit(ComboboxEvent::Change(self.selected.clone()));
            cx.notify();
            return true;
        }
        if max_selected.is_some_and(|limit| self.selected.len() >= limit) {
            return false;
        }
        if value.trim().is_empty() {
            return false;
        }
        self.selected.push(value);
        cx.emit(ComboboxEvent::Change(self.selected.clone()));
        cx.notify();
        true
    }

    /// Adds a trimmed custom tag if non-empty, not already selected, and within `max_selected`.
    ///
    /// Returns `true` if the tag was added.
    pub fn add_tag(
        &mut self,
        value: impl Into<SharedString>,
        max_selected: Option<usize>,
        cx: &mut Context<Self>,
    ) -> bool {
        let raw = value.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return false;
        }
        if self
            .selected
            .iter()
            .any(|item| item.as_ref().eq_ignore_ascii_case(trimmed))
        {
            return false;
        }
        if max_selected.is_some_and(|limit| self.selected.len() >= limit) {
            return false;
        }
        self.selected.push(SharedString::from(trimmed.to_owned()));
        cx.emit(ComboboxEvent::Change(self.selected.clone()));
        cx.notify();
        true
    }

    /// Removes `value` from the selection. Returns `true` if it was present.
    pub fn remove_value(&mut self, value: &str, cx: &mut Context<Self>) -> bool {
        let Some(pos) = self.selected.iter().position(|item| item.as_ref() == value) else {
            return false;
        };
        self.selected.remove(pos);
        cx.emit(ComboboxEvent::Change(self.selected.clone()));
        cx.notify();
        true
    }

    /// Removes and returns the last selected tag, if any.
    pub fn remove_last(&mut self, cx: &mut Context<Self>) -> Option<SharedString> {
        let removed = self.selected.pop()?;
        cx.emit(ComboboxEvent::Change(self.selected.clone()));
        cx.notify();
        Some(removed)
    }

    /// Clears all selected values. Returns `true` if any values were removed.
    pub fn clear_selected(&mut self, cx: &mut Context<Self>) -> bool {
        if self.selected.is_empty() {
            return false;
        }
        self.selected.clear();
        cx.emit(ComboboxEvent::Change(self.selected.clone()));
        cx.notify();
        true
    }

    /// Returns the current inline filter query text.
    pub fn query(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    /// Replaces the inline filter query text.
    pub fn set_query(
        &mut self,
        query: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = query.into();
        self.input.update(cx, |input, cx| {
            if input.value() != query {
                input.set_value(query, window, cx);
            }
        });
        cx.notify();
    }

    /// Returns `true` if the dropdown popup menu is currently open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the dropdown popup menu without discarding query text or selected tags.
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        let open = open && !self.disabled;
        if self.open != open {
            self.open = open;
            if !open {
                self.active = None;
                self.active_index = None;
            }
            cx.notify();
        }
    }

    /// Returns the underlying single-line query [`TextFieldState`].
    pub fn input(&self) -> &Entity<TextFieldState> {
        &self.input
    }

    /// Returns the retained scroll state for the dropdown options list.
    pub fn scroll_state(&self) -> &ListState {
        &self.scroll
    }

    pub(super) fn sync_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled && self.open {
            self.open = false;
            self.active = None;
            self.active_index = None;
        }
    }

    fn active_position(&self, choices: &[ComboboxOption]) -> Option<usize> {
        let value = self.active.as_ref()?;
        self.active_index
            .filter(|&index| {
                choices
                    .get(index)
                    .is_some_and(|choice| !choice.disabled && &choice.value == value)
            })
            .or_else(|| {
                choices
                    .iter()
                    .position(|choice| !choice.disabled && &choice.value == value)
            })
    }

    pub(super) fn reconcile_options(
        &mut self,
        source: &Rc<[ComboboxOption]>,
        query: &SharedString,
    ) -> (Rc<[ComboboxOption]>, Option<SharedString>) {
        if self.options.reconcile(source, query) {
            self.active_index = self.active_position(&self.options.visible);
            if self.active_index.is_none() {
                self.active = None;
            }
        }
        (self.options.visible.clone(), self.active.clone())
    }

    pub(super) fn sync_presented_list(
        &mut self,
        options: &Rc<[ComboboxOption]>,
        total_rows: usize,
        active: Option<&SharedString>,
        metrics: (Pixels, Pixels, gpui_material_theme::Typography, u64),
    ) {
        if !Rc::ptr_eq(&self.presented, options) || self.presented_count != total_rows {
            let old_top = self.scroll.logical_scroll_top();
            let old_value = self
                .presented
                .get(old_top.item_ix)
                .map(|option| &option.value);
            let anchor = if active.is_some() && Rc::ptr_eq(options, &self.options.visible) {
                self.active_position(options)
            } else {
                active
                    .or(old_value)
                    .and_then(|val| options.iter().position(|option| &option.value == val))
            };
            self.scroll.reset(total_rows);
            if let Some(index) = anchor {
                self.scroll.scroll_to(ListOffset {
                    item_ix: index,
                    offset_in_item: if active.is_some() {
                        px(0.)
                    } else {
                        old_top.offset_in_item
                    },
                });
            }
            self.presented = options.clone();
            self.presented_count = total_rows;
        } else if self.metrics.as_ref() != Some(&metrics) {
            let anchor = self.scroll.logical_scroll_top();
            self.scroll.remeasure();
            self.scroll.scroll_to(anchor);
        }
        self.metrics = Some(metrics);
    }

    pub(super) fn navigate(&mut self, backwards: bool, cx: &mut Context<Self>) {
        let choices = &self.options.visible;
        if choices.is_empty() {
            self.active = None;
            self.active_index = None;
            cx.notify();
            return;
        }
        let len = choices.len();
        let next = match self.active_position(choices) {
            None => {
                if backwards {
                    choices.iter().rposition(|choice| !choice.disabled)
                } else {
                    choices.iter().position(|choice| !choice.disabled)
                }
            }
            Some(start) => (1..=len).find_map(|offset| {
                let ix = if backwards {
                    (start + len - offset) % len
                } else {
                    (start + offset) % len
                };
                (!choices[ix].disabled).then_some(ix)
            }),
        };
        if let Some(next) = next {
            self.focus_option_at(next, cx);
        } else {
            self.active = None;
            self.active_index = None;
            cx.notify();
        }
    }

    fn focus_option_at(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(choice) = self.options.visible.get(index).filter(|c| !c.disabled) {
            self.active = Some(choice.value.clone());
            self.active_index = Some(index);
        } else {
            self.active = None;
            self.active_index = None;
        }
        if self.scroll.bounds_for_item(index).is_some() {
            self.scroll.scroll_to_reveal_item(index);
        } else {
            self.scroll.scroll_to(ListOffset {
                item_ix: index,
                offset_in_item: px(0.),
            });
        }
        cx.notify();
    }

    /// Returns the explicitly highlighted enabled option, if any.
    pub(super) fn active_option(&self) -> Option<ComboboxOption> {
        let choices = &self.options.visible;
        let index = self.active_position(choices)?;
        choices.get(index).filter(|c| !c.disabled).cloned()
    }

    /// Returns the first enabled visible option, if any.
    pub(super) fn first_enabled_option(&self) -> Option<ComboboxOption> {
        self.options
            .visible
            .iter()
            .find(|choice| !choice.disabled)
            .cloned()
    }

    /// Finds an enabled option whose label or value matches `query` case-insensitively.
    pub(super) fn exact_match(&self, query: &str) -> Option<ComboboxOption> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return None;
        }
        self.options
            .source
            .iter()
            .find(|choice| {
                !choice.disabled
                    && (choice.label.as_ref().eq_ignore_ascii_case(trimmed)
                        || choice.value.as_ref().eq_ignore_ascii_case(trimmed)
                        || choice.label.to_lowercase() == trimmed.to_lowercase())
            })
            .cloned()
    }

    /// Returns `true` if `query` can be offered as a new custom tag row.
    pub(super) fn can_create_custom_tag(&self, query: &str, max_selected: Option<usize>) -> bool {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return false;
        }
        if max_selected.is_some_and(|limit| self.selected.len() >= limit) {
            return false;
        }
        let query_lower = trimmed.to_lowercase();
        let already_selected = self
            .selected
            .iter()
            .any(|item| item.to_lowercase() == query_lower);
        let matches_existing = self.options.source.iter().any(|opt| {
            opt.label.to_lowercase() == query_lower || opt.value.to_lowercase() == query_lower
        });
        !already_selected && !matches_existing
    }
}

impl Focusable for ComboboxState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl EventEmitter<ComboboxEvent> for ComboboxState {}

fn deduplicate_values(
    values: impl IntoIterator<Item = impl Into<SharedString>>,
) -> Vec<SharedString> {
    let mut result = Vec::new();
    for value in values {
        let value = value.into();
        if !value.trim().is_empty() && !result.contains(&value) {
            result.push(value);
        }
    }
    result
}
