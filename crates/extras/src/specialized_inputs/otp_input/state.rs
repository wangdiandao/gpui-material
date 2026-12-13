use gpui::{
    App, AppContext, Context, Empty, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, Render, SharedString, Subscription, Window,
};
use gpui_base::{OtpEvent as BaseOtpEvent, OtpState as BaseOtpState};

/// Events emitted by [`OtpInputState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OtpInputEvent {
    /// The verification code changed.
    Change(SharedString),
    /// All verification code slots are filled.
    Complete(SharedString),
    /// The OTP input gained keyboard focus.
    Focus,
    /// The OTP input lost keyboard focus.
    Blur,
}

/// Retained state for a Material 3 segmented [`super::OtpInput`].
///
/// Wraps the underlying base OTP focus/blinking state while adding slot-cursor
/// navigation (`Left`, `Right`, `Home`, `End`), in-place slot replacement, `Delete`,
/// and clipboard paste (`Ctrl/Cmd+V`).
pub struct OtpInputState {
    pub(super) base: Entity<BaseOtpState>,
    length: usize,
    active_slot: usize,
    alphanumeric: bool,
    _subscriptions: Vec<Subscription>,
}

impl OtpInputState {
    /// Creates a new OTP state with `length` digit slots (minimum `1`).
    pub fn new(length: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let length = length.max(1);
        let base = cx.new(|cx| BaseOtpState::new(length, window, cx));
        let subscriptions = vec![
            cx.observe(&base, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &base,
                window,
                |this, base, event: &BaseOtpEvent, _, cx| match event {
                    BaseOtpEvent::Change => {
                        let value = base.read(cx).value().clone();
                        this.active_slot = value.chars().count().min(this.length - 1);
                        cx.emit(OtpInputEvent::Change(value));
                        cx.notify();
                    }
                    BaseOtpEvent::Complete => {
                        let value = base.read(cx).value().clone();
                        this.active_slot = this.length - 1;
                        cx.emit(OtpInputEvent::Complete(value));
                        cx.notify();
                    }
                    BaseOtpEvent::Focus => {
                        let count = base.read(cx).value().chars().count();
                        this.active_slot = count.min(this.length - 1);
                        cx.emit(OtpInputEvent::Focus);
                        cx.notify();
                    }
                    BaseOtpEvent::Blur => {
                        cx.emit(OtpInputEvent::Blur);
                        cx.notify();
                    }
                },
            ),
        ];
        Self {
            base,
            length,
            active_slot: 0,
            alphanumeric: false,
            _subscriptions: subscriptions,
        }
    }

    /// Enables or disables alphanumeric (`A-Z`, `0-9`, uppercase-normalized) code entry
    /// during construction (defaults to `false`, digit-only).
    pub fn alphanumeric(mut self, alphanumeric: bool) -> Self {
        self.alphanumeric = alphanumeric;
        self
    }

    /// Sets an initial code value during construction (unsupported characters are stripped
    /// and truncated to `length`).
    pub fn default_value(
        mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let sanitized = sanitize_code(value.into().as_str(), self.length, self.alphanumeric);
        self.active_slot = sanitized.chars().count().min(self.length - 1);
        self.base
            .update(cx, |base, cx| base.set_value(sanitized, window, cx));
        self
    }

    /// Enables or disables masked bullet display during construction.
    pub fn masked(self, masked: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        self.base
            .update(cx, |base, cx| base.set_masked(masked, window, cx));
        self
    }

    /// Returns the current entered digits.
    pub fn value(&self, cx: &App) -> SharedString {
        self.base.read(cx).value().clone()
    }

    /// Returns the total number of code slots.
    pub fn length(&self) -> usize {
        self.length
    }

    /// Returns whether no digits have been entered.
    pub fn is_empty(&self, cx: &App) -> bool {
        self.base.read(cx).is_empty()
    }

    /// Returns whether all slots contain a digit.
    pub fn is_complete(&self, cx: &App) -> bool {
        self.base.read(cx).value().chars().count() >= self.length
    }

    /// Returns whether digits are masked with bullets.
    pub fn is_masked(&self, cx: &App) -> bool {
        self.base.read(cx).is_masked()
    }

    /// Returns the currently targeted slot index (`0..length()`).
    pub fn active_slot(&self) -> usize {
        self.active_slot
    }

    /// Sets whether digits are masked with bullets.
    pub fn set_masked(&mut self, masked: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.base
            .update(cx, |base, cx| base.set_masked(masked, window, cx));
        cx.notify();
    }

    /// Returns whether alphanumeric (`A-Z`/`0-9`) code entry is enabled.
    pub fn is_alphanumeric(&self) -> bool {
        self.alphanumeric
    }

    /// Enables or disables alphanumeric (`A-Z`/`0-9`) code entry.
    pub fn set_alphanumeric(&mut self, alphanumeric: bool, cx: &mut Context<Self>) {
        if self.alphanumeric != alphanumeric {
            self.alphanumeric = alphanumeric;
            cx.notify();
        }
    }

    /// Replaces the entered code programmatically without emitting [`OtpInputEvent::Change`].
    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sanitized = sanitize_code(value.into().as_str(), self.length, self.alphanumeric);
        self.active_slot = sanitized.chars().count().min(self.length - 1);
        self.base
            .update(cx, |base, cx| base.set_value(sanitized, window, cx));
        cx.notify();
    }

    /// Clears all entered digits without emitting [`OtpInputEvent::Change`].
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_value("", window, cx);
    }

    /// Moves the active slot index, clamped to the reachable slot range.
    pub fn set_active_slot(&mut self, index: usize, cx: &mut Context<Self>) {
        let filled = self.base.read(cx).value().chars().count();
        let max_slot = filled.min(self.length - 1);
        self.active_slot = index.min(max_slot);
        cx.notify();
    }

    /// Pastes characters extracted from `text` starting at the active slot (or replacing
    /// the whole code when `text` contains at least `length()` valid characters).
    ///
    /// Returns `true` if the value changed.
    pub fn paste(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.paste_with_mode(text, self.alphanumeric, window, cx)
    }

    fn paste_with_mode(
        &mut self,
        text: &str,
        alphanumeric: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let current = self.base.read(cx).value().clone();
        let Some((next, next_slot)) = apply_paste(
            current.as_str(),
            self.active_slot,
            text,
            self.length,
            alphanumeric,
        ) else {
            return false;
        };
        if next == current.as_str() {
            return false;
        }
        let shared: SharedString = next.into();
        self.active_slot = next_slot;
        self.base
            .update(cx, |base, cx| base.set_value(shared.clone(), window, cx));
        cx.emit(OtpInputEvent::Change(shared.clone()));
        if shared.chars().count() == self.length {
            cx.emit(OtpInputEvent::Complete(shared));
        }
        cx.notify();
        true
    }

    pub(super) fn apply_a11y_set_value(
        &mut self,
        text: &str,
        alphanumeric: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(SharedString, bool)> {
        let current = self.base.read(cx).value().clone();
        let next = sanitize_code(text, self.length, alphanumeric);
        if next == current.as_str() {
            return None;
        }
        let shared: SharedString = next.into();
        let complete = shared.chars().count() == self.length;
        self.active_slot = shared.chars().count().min(self.length - 1);
        self.base
            .update(cx, |base, cx| base.set_value(shared.clone(), window, cx));
        cx.emit(OtpInputEvent::Change(shared.clone()));
        if complete {
            cx.emit(OtpInputEvent::Complete(shared.clone()));
        }
        cx.notify();
        Some((shared, complete))
    }

    /// Focuses the OTP input.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.base.update(cx, |base, cx| base.focus(window, cx));
    }

    pub(super) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        alphanumeric: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(SharedString, bool)> {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;

        if (modifiers.control || modifiers.platform) && key.eq_ignore_ascii_case("v") {
            if let Some(item) = cx.read_from_clipboard()
                && let Some(text) = item.text()
            {
                let changed = self.paste_with_mode(&text, alphanumeric, window, cx);
                window.prevent_default();
                cx.stop_propagation();
                if changed {
                    let val = self.value(cx);
                    let complete = val.chars().count() == self.length;
                    return Some((val, complete));
                }
            }
            return None;
        }

        if modifiers.control || modifiers.platform || modifiers.alt {
            return None;
        }

        let current = self.base.read(cx).value().clone();
        let filled = current.chars().count();
        let max_slot = filled.min(self.length - 1);

        match key {
            "left" => {
                self.active_slot = self.active_slot.saturating_sub(1);
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
                return None;
            }
            "right" => {
                self.active_slot = (self.active_slot + 1).min(max_slot);
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
                return None;
            }
            "home" => {
                self.active_slot = 0;
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
                return None;
            }
            "end" => {
                self.active_slot = max_slot;
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
                return None;
            }
            "delete" => {
                if let Some((next, next_slot)) =
                    delete_at(current.as_str(), self.active_slot, self.length)
                {
                    let shared: SharedString = next.into();
                    self.active_slot = next_slot;
                    self.base
                        .update(cx, |base, cx| base.set_value(shared.clone(), window, cx));
                    cx.emit(OtpInputEvent::Change(shared.clone()));
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                    return Some((shared, false));
                }
                window.prevent_default();
                cx.stop_propagation();
                return None;
            }
            "backspace" => {
                if filled == 0 {
                    window.prevent_default();
                    cx.stop_propagation();
                    return None;
                }
                let target = if self.active_slot < filled {
                    self.active_slot
                } else {
                    filled - 1
                };
                if let Some((next, next_slot)) = delete_at(current.as_str(), target, self.length) {
                    let shared: SharedString = next.into();
                    self.active_slot = next_slot;
                    self.base
                        .update(cx, |base, cx| base.set_value(shared.clone(), window, cx));
                    cx.emit(OtpInputEvent::Change(shared.clone()));
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                    return Some((shared, false));
                }
                return None;
            }
            _ => {}
        }

        // Handle character entry synchronously so `active_slot` stays exact even across
        // rapid multi-key input within a single frame.
        if let Some(ch) =
            extract_single_code_char(key, event.keystroke.key_char.as_deref(), alphanumeric)
        {
            if self.active_slot >= self.length {
                return None;
            }
            let (next, next_slot) = replace_at(current.as_str(), self.active_slot, ch, self.length);
            let shared: SharedString = next.into();
            let complete = shared.chars().count() == self.length;
            self.active_slot = next_slot;
            self.base
                .update(cx, |base, cx| base.set_value(shared.clone(), window, cx));
            cx.emit(OtpInputEvent::Change(shared.clone()));
            if complete {
                cx.emit(OtpInputEvent::Complete(shared.clone()));
            }
            window.prevent_default();
            cx.stop_propagation();
            cx.notify();
            return Some((shared, complete));
        }

        // Handle multi-character IME commits via paste when key_char contains multiple characters.
        if let Some(kc) = event.keystroke.key_char.as_deref()
            && kc.chars().count() > 1
            && self.paste_with_mode(kc, alphanumeric, window, cx)
        {
            window.prevent_default();
            cx.stop_propagation();
            let val = self.value(cx);
            let complete = val.chars().count() == self.length;
            return Some((val, complete));
        }

        None
    }
}

impl Focusable for OtpInputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.base.read(cx).focus_handle(cx)
    }
}

impl EventEmitter<OtpInputEvent> for OtpInputState {}

impl Render for OtpInputState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

fn to_digit_char(ch: char) -> Option<char> {
    if ch.is_ascii_digit() {
        Some(ch)
    } else {
        let digit = (ch as u32).checked_sub('０' as u32)?;
        char::from_digit(digit, 10)
    }
}

fn to_code_char(ch: char, alphanumeric: bool) -> Option<char> {
    if let Some(digit) = to_digit_char(ch) {
        return Some(digit);
    }
    if !alphanumeric {
        return None;
    }
    if ch.is_ascii_alphabetic() {
        return Some(ch.to_ascii_uppercase());
    }
    let code = ch as u32;
    if let Some(offset) = code.checked_sub('Ａ' as u32)
        && offset < 26
    {
        return char::from_u32(('A' as u32) + offset);
    }
    if let Some(offset) = code.checked_sub('ａ' as u32)
        && offset < 26
    {
        return char::from_u32(('A' as u32) + offset);
    }
    None
}

fn extract_single_code_char(key: &str, key_char: Option<&str>, alphanumeric: bool) -> Option<char> {
    let from_key = if key.chars().count() == 1 {
        key.chars()
            .next()
            .and_then(|c| to_code_char(c, alphanumeric))
    } else {
        None
    };
    from_key.or_else(|| {
        let kc = key_char?;
        if kc.chars().count() == 1 {
            kc.chars()
                .next()
                .and_then(|c| to_code_char(c, alphanumeric))
        } else {
            None
        }
    })
}

pub(super) fn sanitize_code(input: &str, max_len: usize, alphanumeric: bool) -> String {
    input
        .chars()
        .filter_map(|c| to_code_char(c, alphanumeric))
        .take(max_len)
        .collect()
}

#[cfg(test)]
pub(super) fn sanitize_digits(input: &str, max_len: usize) -> String {
    sanitize_code(input, max_len, false)
}

pub(super) fn replace_at(
    current: &str,
    slot: usize,
    digit: char,
    length: usize,
) -> (String, usize) {
    let mut chars: Vec<char> = current.chars().take(length).collect();
    if slot < chars.len() {
        chars[slot] = digit;
    } else if chars.len() < length {
        chars.push(digit);
    }
    let next_slot = (slot + 1).min(length - 1);
    (chars.into_iter().collect(), next_slot)
}

pub(super) fn delete_at(current: &str, slot: usize, length: usize) -> Option<(String, usize)> {
    let mut chars: Vec<char> = current.chars().take(length).collect();
    if slot >= chars.len() {
        return None;
    }
    chars.remove(slot);
    let next_slot = slot.min(chars.len()).min(length - 1);
    Some((chars.into_iter().collect(), next_slot))
}

pub(super) fn apply_paste(
    current: &str,
    slot: usize,
    pasted: &str,
    length: usize,
    alphanumeric: bool,
) -> Option<(String, usize)> {
    let chars_in: Vec<char> = pasted
        .chars()
        .filter_map(|c| to_code_char(c, alphanumeric))
        .collect();
    if chars_in.is_empty() {
        return None;
    }
    if chars_in.len() >= length {
        let next: String = chars_in.into_iter().take(length).collect();
        return Some((next, length - 1));
    }
    let mut chars: Vec<char> = current.chars().take(length).collect();
    let mut cursor = slot.min(chars.len()).min(length - 1);
    for ch in chars_in {
        if cursor < chars.len() {
            chars[cursor] = ch;
        } else if chars.len() < length {
            chars.push(ch);
        }
        if cursor + 1 < length {
            cursor += 1;
        }
    }
    let next_slot = cursor.min(chars.len()).min(length - 1);
    Some((chars.into_iter().collect(), next_slot))
}
