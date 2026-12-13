mod render;
mod state;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::{App, ElementId, Entity, Hsla, IntoElement, Pixels, SharedString, Window, px};

pub use state::{OtpInputEvent, OtpInputState};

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

pub(super) type OtpCallback = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Material 3 segmented one-time-password / verification code input.
///
/// Numeric slots always remain in left-to-right order per Material 3 and Unicode BiDi
/// guidance, even inside right-to-left windows, while the label and supporting/error
/// caption follow the window's logical direction.
#[derive(IntoElement)]
pub struct OtpInput {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) state: Entity<OtpInputState>,
    pub(super) variant: OtpInputVariant,
    pub(super) masked_override: Option<bool>,
    pub(super) alphanumeric_override: Option<bool>,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) required: bool,
    pub(super) error: Option<SharedString>,
    pub(super) supporting: Option<SharedString>,
    pub(super) show_label: bool,
    pub(super) separator_after: Option<usize>,
    pub(super) slot_size: Option<(Pixels, Pixels)>,
    pub(super) gap: Pixels,
    pub(super) colors: OtpInputColors,
    pub(super) on_change: Option<OtpCallback>,
    pub(super) on_complete: Option<OtpCallback>,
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
