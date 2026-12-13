use std::rc::Rc;

use gpui::{
    AccessibleAction, App, AppContext, Context, ElementId, Empty, Entity, EventEmitter,
    FocusHandle, Focusable, Hsla, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, Render, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Subscription, Window, accesskit, div, prelude::FluentBuilder, px,
};
use gpui_base::{OtpEvent as BaseOtpEvent, OtpState as BaseOtpState, TestSupportExt};
use gpui_material_components::Text;
use gpui_material_foundation::{ThemeScope, color, current_material_theme_rc};
use gpui_material_theme::{
    ColorRole, CornerRole, DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY,
    DISABLED_FILLED_CONTAINER_OPACITY, Density, Direction, TypeRole,
};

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

/// Visual container treatment for [`OtpInput`] slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpInputVariant {
    /// Transparent/surface slots framed by an outline stroke (default).
    #[default]
    Outlined,
    /// Filled `SurfaceContainerHighest` slots with an active bottom/perimeter accent.
    Filled,
}

/// Per-instance color overrides for [`OtpInput`]. Omitted fields resolve from the window theme.
#[derive(Clone, Copy, Debug, Default)]
pub struct OtpInputColors {
    /// Resting slot container color.
    pub container: Option<Hsla>,
    /// Container color for slots that contain a digit.
    pub filled_container: Option<Hsla>,
    /// Resting slot border color.
    pub border: Option<Hsla>,
    /// Border / focus ring color for the active slot while focused.
    pub active_border: Option<Hsla>,
    /// Border and message color when invalid and enabled.
    pub error_border: Option<Hsla>,
    /// Digit or mask-dot foreground color.
    pub text: Option<Hsla>,
    /// Caret bar color in an active empty slot.
    pub caret: Option<Hsla>,
    /// Slot container color when disabled.
    pub disabled_container: Option<Hsla>,
    /// Slot border color when disabled.
    pub disabled_border: Option<Hsla>,
    /// Digit foreground color when disabled.
    pub disabled_text: Option<Hsla>,
}

/// Retained state for a Material 3 segmented [`OtpInput`].
///
/// Wraps the underlying base OTP focus/blinking state while adding slot-cursor
/// navigation (`Left`, `Right`, `Home`, `End`), in-place slot replacement, `Delete`,
/// and clipboard paste (`Ctrl/Cmd+V`).
pub struct OtpInputState {
    base: Entity<BaseOtpState>,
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

    fn apply_a11y_set_value(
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

    fn handle_key_down(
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

type OtpCallback = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Material 3 segmented one-time-password / verification code input.
///
/// Numeric slots always remain in left-to-right order per Material 3 and Unicode BiDi
/// guidance, even inside right-to-left windows, while the label and supporting/error
/// caption follow the window's logical direction.
#[derive(IntoElement)]
pub struct OtpInput {
    id: ElementId,
    label: SharedString,
    state: Entity<OtpInputState>,
    variant: OtpInputVariant,
    masked_override: Option<bool>,
    alphanumeric_override: Option<bool>,
    disabled: bool,
    invalid: bool,
    required: bool,
    error: Option<SharedString>,
    supporting: Option<SharedString>,
    show_label: bool,
    separator_after: Option<usize>,
    slot_size: Option<(Pixels, Pixels)>,
    gap: Pixels,
    colors: OtpInputColors,
    on_change: Option<OtpCallback>,
    on_complete: Option<OtpCallback>,
}

impl OtpInput {
    /// Creates an Outlined segmented OTP input bound to `state`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<OtpInputState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            variant: OtpInputVariant::Outlined,
            masked_override: None,
            alphanumeric_override: None,
            disabled: false,
            invalid: false,
            required: false,
            error: None,
            supporting: None,
            show_label: true,
            separator_after: None,
            slot_size: None,
            gap: px(8.),
            colors: OtpInputColors::default(),
            on_change: None,
            on_complete: None,
        }
    }

    /// Selects Outlined or Filled slot styling.
    pub fn variant(mut self, variant: OtpInputVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides whether entered characters render as bullets (`•`).
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked_override = Some(masked);
        self
    }

    /// Enables or disables alphanumeric (`A-Z`, `a-z`, `0-9`, uppercase-normalized) code entry.
    ///
    /// Defaults to digit-only mode (`false`) unless enabled on [`OtpInputState::alphanumeric`].
    pub fn alphanumeric(mut self, alphanumeric: bool) -> Self {
        self.alphanumeric_override = Some(alphanumeric);
        self
    }

    /// Disables keyboard and pointer interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Exposes the code input as required to assistive technology.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Marks the code invalid and displays an error message below the slots.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self.invalid = true;
        self
    }

    /// Marks the code invalid without replacing the supporting message.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Displays supporting helper text below the slots.
    pub fn supporting_text(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// Controls whether the visible label above the slots is shown. The constructor
    /// label always remains the accessible group name.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Inserts a decorative dash separator after the `index`-th slot (1-based count,
    /// e.g. `separator_after(3)` renders `1 2 3 - 4 5 6` for a 6-digit code).
    pub fn separator_after(mut self, count: usize) -> Self {
        self.separator_after = (count > 0).then_some(count);
        self
    }

    /// Sets explicit slot width and height in logical pixels.
    pub fn slot_size(mut self, width: Pixels, height: Pixels) -> Self {
        if f32::from(width).is_finite()
            && f32::from(height).is_finite()
            && width > px(0.)
            && height > px(0.)
        {
            self.slot_size = Some((width, height));
        }
        self
    }

    /// Sets horizontal spacing between slots in logical pixels (defaults to `8 px`).
    pub fn gap(mut self, gap: Pixels) -> Self {
        if f32::from(gap).is_finite() && gap >= px(0.) {
            self.gap = gap;
        }
        self
    }

    /// Supplies per-instance color overrides.
    pub fn colors(mut self, colors: OtpInputColors) -> Self {
        self.colors = colors;
        self
    }

    /// Invoked when user interaction changes the verification code.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Invoked when user interaction fills the final verification code slot.
    pub fn on_complete(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for OtpInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme_rc(window, cx);
        let rtl = theme.layout.direction == Direction::Rtl;
        let reduce_motion = cx.reduce_motion();
        let disabled = self.disabled;
        let required = self.required;
        let error_active = self.invalid && !disabled;
        let alphanumeric = self
            .alphanumeric_override
            .unwrap_or_else(|| self.state.read(cx).is_alphanumeric());

        let (slot_w, slot_h) = self.slot_size.unwrap_or(match theme.layout.density {
            Density::Compact => (px(44.), px(48.)),
            Density::Standard => (px(48.), px(56.)),
            Density::Comfortable => (px(52.), px(60.)),
        });
        let radius = px(CornerRole::Medium.shape().radii(
            f32::from(slot_w),
            f32::from(slot_h),
            Direction::Ltr,
        )[0]);

        let base_entity = self.state.read(cx).base.clone();
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let focused = !disabled && focus_handle.is_focused(window);
        let length = self.state.read(cx).length();
        let value = self.state.read(cx).value(cx);
        let chars: Vec<char> = value.chars().collect();
        let active_slot = self.state.read(cx).active_slot().min(length - 1);
        let masked = self
            .masked_override
            .unwrap_or_else(|| self.state.read(cx).is_masked(cx));
        let cursor_visible = focused && (reduce_motion || base_entity.read(cx).cursor_visible(cx));

        let surface_highest = color(theme.colors.color(ColorRole::SurfaceContainerHighest));
        let surface_container = color(theme.colors.color(ColorRole::SurfaceContainerLow));
        let outline = color(theme.colors.color(ColorRole::Outline));
        let primary = color(theme.colors.color(ColorRole::Primary));
        let error_color = color(theme.colors.color(ColorRole::Error));
        let on_surface = color(theme.colors.color(ColorRole::OnSurface));
        let on_surface_variant = color(theme.colors.color(ColorRole::OnSurfaceVariant));

        let resting_bg = self.colors.container.unwrap_or(match self.variant {
            OtpInputVariant::Outlined => gpui::transparent_black(),
            OtpInputVariant::Filled => surface_highest,
        });
        let filled_bg = self.colors.filled_container.unwrap_or(match self.variant {
            OtpInputVariant::Outlined => surface_container,
            OtpInputVariant::Filled => surface_highest,
        });
        let resting_border = self.colors.border.unwrap_or(outline);
        let active_border = self.colors.active_border.unwrap_or(primary);
        let err_border = self.colors.error_border.unwrap_or(error_color);
        let digit_color = self.colors.text.unwrap_or(on_surface);
        let caret_color = self.colors.caret.unwrap_or(primary);
        let disabled_bg = self
            .colors
            .disabled_container
            .unwrap_or(on_surface.opacity(DISABLED_FILLED_CONTAINER_OPACITY));
        let disabled_border = self
            .colors
            .disabled_border
            .unwrap_or(on_surface.opacity(DISABLED_CONTAINER_OPACITY));
        let disabled_text = self
            .colors
            .disabled_text
            .unwrap_or(on_surface.opacity(DISABLED_CONTENT_OPACITY));

        let on_change_cb: Option<OtpCallback> = self.on_change.map(|cb| {
            let bound =
                ThemeScope::bind_arg(move |value, window, cx| cb(value, window, cx), window, cx);
            Rc::new(bound) as OtpCallback
        });
        let on_complete_cb: Option<OtpCallback> = self.on_complete.map(|cb| {
            let bound =
                ThemeScope::bind_arg(move |value, window, cx| cb(value, window, cx), window, cx);
            Rc::new(bound) as OtpCallback
        });
        let state_for_key = self.state.clone();
        let state_for_a11y = self.state.clone();
        let on_change_a11y = on_change_cb.clone();
        let on_complete_a11y = on_complete_cb.clone();

        let mut slot_elements =
            Vec::with_capacity(length + usize::from(self.separator_after.is_some()));
        for index in 0..length {
            if self.separator_after == Some(index) && index < length {
                slot_elements.push(
                    div()
                        .w(px(12.))
                        .h(px(2.))
                        .rounded_full()
                        .bg(if disabled {
                            disabled_border
                        } else {
                            on_surface_variant
                        })
                        .into_any_element(),
                );
            }

            let digit = chars.get(index).copied();
            let is_active = focused && index == active_slot;
            let bg = if disabled {
                disabled_bg
            } else if digit.is_some() {
                filled_bg
            } else {
                resting_bg
            };
            let border = if disabled {
                disabled_border
            } else if error_active {
                err_border
            } else if is_active {
                active_border
            } else {
                resting_border
            };
            let border_width = if is_active || error_active {
                px(2.)
            } else {
                px(1.)
            };
            let show_caret = is_active && digit.is_none() && cursor_visible;
            let slot_state = self.state.clone();

            let slot = div()
                .id((self.id.clone(), format!("slot-{index}")))
                .test_support()
                .w(slot_w)
                .h(slot_h)
                .rounded(radius)
                .bg(bg)
                .border(border_width)
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .when(!disabled, |this| {
                    this.cursor_text()
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            slot_state.update(cx, |state, cx| {
                                state.set_active_slot(index, cx);
                                state.focus(window, cx);
                            });
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                })
                .when_some(digit, |this, ch| {
                    let display = if masked {
                        SharedString::new_static("•")
                    } else {
                        ch.to_string().into()
                    };
                    this.child(
                        Text::new(display)
                            .role(TypeRole::HeadlineSmall)
                            .color_override(if disabled { disabled_text } else { digit_color }),
                    )
                })
                .when(show_caret, |this| {
                    this.child(div().w(px(2.)).h(px(22.)).rounded_full().bg(caret_color))
                });

            slot_elements.push(slot.into_any_element());
        }

        let display_value: SharedString = if masked {
            "•".repeat(chars.len()).into()
        } else {
            value
        };

        let caption = if error_active {
            self.error.or(self.supporting)
        } else {
            self.supporting
        };

        let input_row = div()
            .id((self.id.clone(), "input"))
            .test_support()
            .role(if masked {
                Role::PasswordInput
            } else {
                Role::TextInput
            })
            .aria_label(self.label.clone())
            .aria_value(display_value)
            .when_some(caption.clone(), |el, desc| el.aria_description(desc))
            .a11y_synthetic_children(move |tree| {
                let node = tree.parent_node();
                if disabled {
                    node.set_disabled();
                }
                if error_active {
                    node.set_invalid(accesskit::Invalid::True);
                }
                if required {
                    node.set_required();
                }
            })
            .when(!disabled, |this| {
                this.track_focus(&focus_handle)
                    .tab_stop(true)
                    .on_key_down(move |event, window, cx| {
                        let handled = state_for_key.update(cx, |state, cx| {
                            state.handle_key_down(event, alphanumeric, window, cx)
                        });
                        if let Some((next_value, complete)) = handled {
                            if let Some(cb) = on_change_cb.as_ref() {
                                cb(next_value.clone(), window, cx);
                            }
                            if complete && let Some(cb) = on_complete_cb.as_ref() {
                                cb(next_value, window, cx);
                            }
                        }
                    })
                    .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                        if let Some(accesskit::ActionData::Value(value)) = data {
                            let handled = state_for_a11y.update(cx, |state, cx| {
                                state.apply_a11y_set_value(value.as_ref(), alphanumeric, window, cx)
                            });
                            if let Some((next_value, complete)) = handled {
                                if let Some(cb) = on_change_a11y.as_ref() {
                                    cb(next_value.clone(), window, cx);
                                }
                                if complete && let Some(cb) = on_complete_a11y.as_ref() {
                                    cb(next_value, window, cx);
                                }
                            }
                        }
                    })
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(self.gap)
            .children(slot_elements);

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .gap_1p5()
            .when(rtl, Styled::items_end)
            .when(self.show_label, |this| {
                this.child(
                    Text::new(self.label.clone())
                        .role(TypeRole::LabelLarge)
                        .color_override(if disabled {
                            disabled_text
                        } else if error_active {
                            err_border
                        } else {
                            on_surface_variant
                        }),
                )
            })
            .child(input_row)
            .when_some(caption, |this, text| {
                this.child(
                    div()
                        .id((self.id.clone(), "supporting"))
                        .test_support()
                        .role(if error_active {
                            Role::Alert
                        } else {
                            Role::Status
                        })
                        .aria_label(text.clone())
                        .child(Text::new(text).role(TypeRole::BodySmall).color_override(
                            if disabled {
                                disabled_text
                            } else if error_active {
                                err_border
                            } else {
                                on_surface_variant
                            },
                        )),
                )
            })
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

fn sanitize_code(input: &str, max_len: usize, alphanumeric: bool) -> String {
    input
        .chars()
        .filter_map(|c| to_code_char(c, alphanumeric))
        .take(max_len)
        .collect()
}

#[cfg(test)]
fn sanitize_digits(input: &str, max_len: usize) -> String {
    sanitize_code(input, max_len, false)
}

fn replace_at(current: &str, slot: usize, digit: char, length: usize) -> (String, usize) {
    let mut chars: Vec<char> = current.chars().take(length).collect();
    if slot < chars.len() {
        chars[slot] = digit;
    } else if chars.len() < length {
        chars.push(digit);
    }
    let next_slot = (slot + 1).min(length - 1);
    (chars.into_iter().collect(), next_slot)
}

fn delete_at(current: &str, slot: usize, length: usize) -> Option<(String, usize)> {
    let mut chars: Vec<char> = current.chars().take(length).collect();
    if slot >= chars.len() {
        return None;
    }
    chars.remove(slot);
    let next_slot = slot.min(chars.len()).min(length - 1);
    Some((chars.into_iter().collect(), next_slot))
}

fn apply_paste(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_and_paste_handle_ascii_fullwidth_and_noise() {
        assert_eq!(sanitize_digits("12-34 ５６78", 6), "123456");
        assert_eq!(
            apply_paste("12", 1, "98", 4, false),
            Some(("198".to_owned(), 3))
        );
        assert_eq!(
            apply_paste("1234", 2, "654321", 4, false),
            Some(("6543".to_owned(), 3))
        );
        assert_eq!(apply_paste("12", 0, "abc", 4, false), None);

        // Alphanumeric mode normalizes ASCII & fullwidth letters to uppercase.
        assert_eq!(sanitize_code("ab-12 ｃＤ!34", 6, true), "AB12CD");
        assert_eq!(
            apply_paste("A1", 1, "b9", 4, true),
            Some(("AB9".to_owned(), 3))
        );
        assert_eq!(
            apply_paste("A1B2", 0, "xy-9z", 4, true),
            Some(("XY9Z".to_owned(), 3))
        );
    }

    #[test]
    fn slot_replace_and_delete_preserve_cursor_bounds() {
        assert_eq!(replace_at("1234", 1, '9', 4), ("1934".to_owned(), 2));
        assert_eq!(replace_at("1234", 3, '0', 4), ("1230".to_owned(), 3));
        assert_eq!(delete_at("1234", 1, 4), Some(("134".to_owned(), 1)));
        assert_eq!(delete_at("1", 0, 4), Some((String::new(), 0)));
        assert_eq!(delete_at("12", 2, 4), None);
    }

    #[cfg(feature = "test-support")]
    #[gpui::test]
    fn otp_input_exposes_a11y_role_value_and_handles_keyboard_paste_and_masked_modes(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::cell::RefCell;

        use gpui::{ClipboardItem, WindowOptions, size};
        use gpui_material_foundation::{MaterialRoot, test::TestWindowExt as _};
        use gpui_material_theme::{Appearance, MaterialTheme};

        struct Fixture {
            plain: Entity<OtpInputState>,
            masked: Entity<OtpInputState>,
            disabled: Entity<OtpInputState>,
            changes: Rc<RefCell<Vec<String>>>,
            completed: Rc<RefCell<Vec<String>>>,
        }

        impl Render for Fixture {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let completed = self.completed.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_4()
                    .size_full()
                    .child(
                        OtpInput::new("otp-plain", "Verification code", &self.plain)
                            .on_change(move |value, _, _| {
                                changes.borrow_mut().push(value.to_string());
                            })
                            .on_complete(move |value, _, _| {
                                completed.borrow_mut().push(value.to_string());
                            }),
                    )
                    .child(OtpInput::new("otp-pin", "Security PIN", &self.masked).masked(true))
                    .child(
                        OtpInput::new("otp-disabled", "Locked code", &self.disabled).disabled(true),
                    )
            }
        }

        use gpui_material_foundation::test::TestAppContextExt as _;

        let changes = Rc::new(RefCell::new(Vec::new()));
        let completed = Rc::new(RefCell::new(Vec::new()));
        let changes_init = changes.clone();
        let completed_init = completed.clone();
        cx.update(|cx| {
            MaterialRoot::init(MaterialTheme::baseline(Appearance::Light), cx);
            cx.set_reduce_motion(true);
        });
        let (handle, view) =
            cx.open_material_window(WindowOptions::default(), move |window, cx| {
                let plain = cx.new(|cx| OtpInputState::new(4, window, cx));
                let masked =
                    cx.new(|cx| OtpInputState::new(4, window, cx).default_value("42", window, cx));
                let disabled = cx
                    .new(|cx| OtpInputState::new(4, window, cx).default_value("9081", window, cx));
                cx.new(|cx| {
                    cx.observe(&plain, |_, _, cx| cx.notify()).detach();
                    cx.observe(&masked, |_, _, cx| cx.notify()).detach();
                    cx.observe(&disabled, |_, _, cx| cx.notify()).detach();
                    Fixture {
                        plain,
                        masked,
                        disabled,
                        changes: changes_init,
                        completed: completed_init,
                    }
                })
            });
        cx.simulate_window_resize(handle.into(), size(px(640.), px(480.)));

        let part = |parent: &'static str, suffix: &'static str| -> ElementId {
            (ElementId::from(parent), suffix).into()
        };

        cx.update_window(handle.into(), |_, window, cx| {
            window.activate_window();
            window.render_frame(cx);

            let plain_input = window.find(part("otp-plain", "input"));
            assert_eq!(plain_input.role(), Some(Role::TextInput));
            assert_eq!(plain_input.label(), Some("Verification code"));
            assert_eq!(plain_input.value(), Some(""));
            assert_eq!(plain_input.focused(), Some(false));

            let pin_input = window.find(part("otp-pin", "input"));
            assert_eq!(pin_input.role(), Some(Role::PasswordInput));
            assert_eq!(pin_input.label(), Some("Security PIN"));
            assert_eq!(pin_input.value(), Some("••"));

            let disabled_input = window.find(part("otp-disabled", "input"));
            assert_eq!(disabled_input.role(), Some(Role::TextInput));
            assert_eq!(disabled_input.label(), Some("Locked code"));
            assert_eq!(disabled_input.value(), Some("9081"));
            assert_eq!(disabled_input.focused(), None);

            // Focus by clicking slot 0, type digits, navigate, replace, delete, and paste.
            window.click(part("otp-plain", "slot-0"), cx);
            assert_eq!(
                window.find(part("otp-plain", "input")).focused(),
                Some(true)
            );

            for key in ["1", "2", "3"] {
                window.press(key, cx);
            }
            assert_eq!(window.find(part("otp-plain", "input")).value(), Some("123"));

            window.press("left", cx);
            window.press("9", cx);
            assert_eq!(window.find(part("otp-plain", "input")).value(), Some("129"));

            window.press("home", cx);
            window.press("delete", cx);
            assert_eq!(window.find(part("otp-plain", "input")).value(), Some("29"));

            cx.write_to_clipboard(ClipboardItem::new_string("76-54".to_owned()));
            window.press(
                if cfg!(target_os = "macos") {
                    "cmd-v"
                } else {
                    "ctrl-v"
                },
                cx,
            );
            assert_eq!(view.read(cx).plain.read(cx).value(cx).as_ref(), "7654");
            assert_eq!(
                window.find(part("otp-plain", "input")).value(),
                Some("7654")
            );

            // Disabled OTP does not accept click focus or typing.
            window.blur(cx);
            window.click(part("otp-disabled", "slot-0"), cx);
            assert!(window.focused(cx).is_none());
            window.press("0", cx);
            assert_eq!(view.read(cx).disabled.read(cx).value(cx).as_ref(), "9081");
        })
        .unwrap();

        assert!(changes.borrow().iter().any(|v| v == "7654"));
        assert_eq!(completed.borrow().as_slice(), &["7654"]);
    }
}
