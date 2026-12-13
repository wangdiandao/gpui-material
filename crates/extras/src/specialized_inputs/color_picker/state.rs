use std::rc::Rc;

use gpui::{
    App, AppContext, Context, ElementId, Empty, Entity, EventEmitter, FocusHandle, Focusable, Hsla,
    IntoElement, Render, SharedString, Subscription, Window, hsla,
};
use gpui_base::{
    ColorPickerEvent as BaseColorPickerEvent, ColorPickerState as BaseColorPickerState,
};
use gpui_material_foundation::color;
use gpui_material_theme::Argb;

use super::palette::ColorPickerPreset;

/// Converts a GPUI [`Hsla`] color into a packed Material [`Argb`] value.
pub fn hsla_to_argb(value: Hsla) -> Argb {
    gpui_material_foundation::hsla_to_argb(value)
}

/// Converts a packed Material [`Argb`] value into a GPUI [`Hsla`] color.
pub fn argb_to_hsla(argb: Argb) -> Hsla {
    color(argb)
}

/// Formats an [`Argb`] as `#RRGGBB`, or `#RRGGBBAA` when `include_alpha` is `true`
/// and the color is translucent.
pub fn format_hex_argb(argb: Argb, include_alpha: bool) -> SharedString {
    argb.format_hex_with_alpha(include_alpha).into()
}

/// Parses `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA` (with or without leading `#`)
/// into a packed [`Argb`].
pub fn parse_hex_argb(input: &str) -> Option<Argb> {
    Argb::parse_hex(input)
}

/// Converts GPUI [`Hsla`] into normalized `(hue, saturation, value/brightness, alpha)` in `0.0..=1.0`.
pub(super) fn hsla_to_hsva(value: Hsla) -> (f32, f32, f32, f32) {
    let h = value.h.rem_euclid(1.0);
    let s_l = value.s.clamp(0.0, 1.0);
    let l = value.l.clamp(0.0, 1.0);
    let a = value.a.clamp(0.0, 1.0);
    let v = (l + s_l * l.min(1.0 - l)).clamp(0.0, 1.0);
    let s_v = if v <= f32::EPSILON {
        0.0
    } else {
        (2.0 * (1.0 - l / v)).clamp(0.0, 1.0)
    };
    (h, s_v, v, a)
}

/// Converts normalized `(hue, saturation, value/brightness, alpha)` in `0.0..=1.0` into GPUI [`Hsla`].
pub(super) fn hsva_to_hsla(h: f32, s: f32, v: f32, a: f32) -> Hsla {
    let h = h.rem_euclid(1.0);
    let s_v = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let a = a.clamp(0.0, 1.0);
    let l = (v * (1.0 - s_v * 0.5)).clamp(0.0, 1.0);
    let denom = l.min(1.0 - l);
    let s_l = if denom <= f32::EPSILON {
        0.0
    } else {
        ((v - l) / denom).clamp(0.0, 1.0)
    };
    hsla(h, s_l, l, a)
}

/// Events emitted by [`ColorPickerState`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorPickerEvent {
    /// The committed color changed.
    Change(Option<Hsla>),
}

impl ColorPickerEvent {
    /// Returns the committed color as [`Hsla`].
    pub fn hsla(&self) -> Option<Hsla> {
        match *self {
            Self::Change(color) => color,
        }
    }

    /// Returns the committed color as a Material [`Argb`], ready for `MaterialTheme::from_seed`.
    pub fn argb(&self) -> Option<Argb> {
        self.hsla().map(hsla_to_argb)
    }
}

/// Per-instance color overrides for [`ColorPicker`]. Omitted fields resolve from the window theme.
#[derive(Clone, Copy, Debug, Default)]
pub struct ColorPickerColors {
    /// Panel or trigger container background color.
    pub container: Option<Hsla>,
    /// Container border color.
    pub border: Option<Hsla>,
    /// Primary label color.
    pub label: Option<Hsla>,
    /// Supporting caption color.
    pub supporting: Option<Hsla>,
    /// Selection ring color around the active preset swatch.
    pub selected_ring: Option<Hsla>,
}

/// Retained state for a Material 3 [`ColorPicker`].
///
/// Keeps swatches, the 2D HSV color area, HSLA sliders, the hex text field, transient hover
/// previews, and the popover open state synchronized. Use [`Self::argb`] to feed the committed
/// color directly into `MaterialTheme::from_seed(...)` when `dynamic-color` is enabled.
pub struct ColorPickerState {
    pub(super) base: Entity<BaseColorPickerState>,
    _subscriptions: Vec<Subscription>,
}

impl ColorPickerState {
    /// Creates an empty, closed color picker state.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let base = cx.new(|cx| BaseColorPickerState::new(window, cx));
        let subscriptions = vec![
            cx.observe(&base, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &base,
                window,
                |_, _, event: &BaseColorPickerEvent, _, cx| match *event {
                    BaseColorPickerEvent::Change(color) => {
                        cx.emit(ColorPickerEvent::Change(color));
                        cx.notify();
                    }
                },
            ),
        ];
        Self {
            base,
            _subscriptions: subscriptions,
        }
    }

    /// Sets the initial color from an [`Argb`] during state construction.
    pub fn default_argb(self, argb: Argb, window: &mut Window, cx: &mut Context<Self>) -> Self {
        self.default_color(argb_to_hsla(argb), window, cx)
    }

    /// Sets the initial color from an [`Hsla`] during state construction.
    pub fn default_color(self, value: Hsla, window: &mut Window, cx: &mut Context<Self>) -> Self {
        self.base
            .update(cx, |base, cx| base.set_value(value, window, cx));
        self
    }

    /// Returns the committed color as [`Hsla`].
    pub fn value(&self, cx: &App) -> Option<Hsla> {
        self.base.read(cx).value()
    }

    /// Returns the committed color as a Material [`Argb`].
    pub fn argb(&self, cx: &App) -> Option<Argb> {
        self.value(cx).map(hsla_to_argb)
    }

    /// Returns the transient hovered or typed preview color as [`Hsla`].
    pub fn preview(&self, cx: &App) -> Option<Hsla> {
        self.base.read(cx).preview()
    }

    /// Returns the transient preview color as [`Argb`].
    pub fn preview_argb(&self, cx: &App) -> Option<Argb> {
        self.preview(cx).map(hsla_to_argb)
    }

    /// Returns the preview color, falling back to the committed color.
    pub fn displayed_color(&self, cx: &App) -> Option<Hsla> {
        self.base.read(cx).displayed_color()
    }

    /// Returns the displayed color as [`Argb`].
    pub fn displayed_argb(&self, cx: &App) -> Option<Argb> {
        self.displayed_color(cx).map(hsla_to_argb)
    }

    /// Returns the formatted hex string (`#RRGGBB` or `#RRGGBBAA`) of the displayed color,
    /// or an empty string if no color is set.
    pub fn hex(&self, cx: &App) -> SharedString {
        self.displayed_argb(cx)
            .map(|argb| format_hex_argb(argb, true))
            .unwrap_or_default()
    }

    /// Replaces the committed color without emitting [`ColorPickerEvent::Change`].
    pub fn set_color(&mut self, value: Hsla, window: &mut Window, cx: &mut Context<Self>) {
        self.base
            .update(cx, |base, cx| base.set_value(value, window, cx));
        cx.notify();
    }

    /// Replaces the committed color from an [`Argb`] without emitting [`ColorPickerEvent::Change`].
    pub fn set_argb(&mut self, argb: Argb, window: &mut Window, cx: &mut Context<Self>) {
        self.set_color(argb_to_hsla(argb), window, cx);
    }

    /// Commits a color, closes the popover if open, and emits [`ColorPickerEvent::Change`].
    pub fn select_color(&mut self, value: Hsla, window: &mut Window, cx: &mut Context<Self>) {
        self.base
            .update(cx, |base, cx| base.select_color(value, window, cx));
        cx.notify();
    }

    /// Commits an [`Argb`] color, closes the popover if open, and emits [`ColorPickerEvent::Change`].
    pub fn select_argb(&mut self, argb: Argb, window: &mut Window, cx: &mut Context<Self>) {
        self.select_color(argb_to_hsla(argb), window, cx);
    }

    /// Clears the committed color without emitting [`ColorPickerEvent::Change`].
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.base
            .update(cx, |base, cx| base.clear_value(window, cx));
        cx.notify();
    }

    /// Returns whether the popover panel is currently open.
    pub fn is_open(&self, cx: &App) -> bool {
        self.base.read(cx).is_open()
    }

    /// Sets whether the popover panel is open.
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.base.update(cx, |base, cx| base.set_open(open, cx));
        cx.notify();
    }

    /// Toggles the popover panel open state.
    pub fn toggle_open(&mut self, cx: &mut Context<Self>) {
        self.base.update(cx, |base, cx| base.toggle_open(cx));
        cx.notify();
    }

    /// Focuses the picker trigger.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_handle(cx).focus(window, cx);
    }
}

impl Focusable for ColorPickerState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.base.read(cx).focus_handle(cx)
    }
}

impl EventEmitter<ColorPickerEvent> for ColorPickerState {}

impl Render for ColorPickerState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

pub(super) type ColorChangeCallback = Rc<dyn Fn(Option<Hsla>, &mut Window, &mut App)>;
pub(super) type ArgbChangeCallback = Rc<dyn Fn(Option<Argb>, &mut Window, &mut App)>;
pub(super) type ClearCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Per-instance label overrides for [`ColorPicker`]. Omitted fields fall back to
/// [`gpui_material_theme::MaterialStrings`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColorPickerLabels {
    /// Placeholder hex readout when no color is selected (defaults to `MaterialStrings::no_color`).
    pub no_color: Option<SharedString>,
    /// Trigger prompt shown when no color is selected (defaults to `MaterialStrings::select_color`).
    pub select_color: Option<SharedString>,
    /// Accessible label for the preset swatch group (defaults to `MaterialStrings::color_presets`).
    pub color_presets: Option<SharedString>,
    /// Label for the hue slider (defaults to `MaterialStrings::hue`).
    pub hue: Option<SharedString>,
    /// Label for the saturation slider (defaults to `MaterialStrings::saturation`).
    pub saturation: Option<SharedString>,
    /// Label for the lightness slider (defaults to `MaterialStrings::lightness`).
    pub lightness: Option<SharedString>,
    /// Label for the alpha slider (defaults to `MaterialStrings::alpha`).
    pub alpha: Option<SharedString>,
    /// Label for the hex text field (defaults to `MaterialStrings::hex`).
    pub hex: Option<SharedString>,
}

/// Material 3 color picker with an interactive 2D HSV color area canvas, swatch presets,
/// HSLA sliders, live hex preview/editor, optional clear button, and seamless [`Argb`] / [`Hsla`]
/// conversion.
#[derive(gpui::IntoElement)]
pub struct ColorPicker {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) state: Entity<ColorPickerState>,
    pub(super) inline: bool,
    pub(super) presets: Vec<ColorPickerPreset>,
    pub(super) show_presets: bool,
    pub(super) show_color_area: bool,
    pub(super) show_sliders: bool,
    pub(super) show_alpha: bool,
    pub(super) show_hex_input: bool,
    pub(super) clearable: bool,
    pub(super) disabled: bool,
    pub(super) supporting: Option<SharedString>,
    pub(super) colors: ColorPickerColors,
    pub(super) labels: ColorPickerLabels,
    pub(super) on_change: Option<ColorChangeCallback>,
    pub(super) on_argb_change: Option<ArgbChangeCallback>,
    pub(super) on_clear: Option<ClearCallback>,
}

impl ColorPicker {
    /// Creates a Material 3 color picker trigger that opens a dismissible popover panel.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<ColorPickerState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            inline: false,
            presets: ColorPickerPreset::default_presets(),
            show_presets: true,
            show_color_area: true,
            show_sliders: true,
            show_alpha: false,
            show_hex_input: true,
            clearable: false,
            disabled: false,
            supporting: None,
            colors: ColorPickerColors::default(),
            labels: ColorPickerLabels::default(),
            on_change: None,
            on_argb_change: None,
            on_clear: None,
        }
    }

    /// Creates an always-visible inline Material 3 color picker panel.
    pub fn inline(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<ColorPickerState>,
    ) -> Self {
        let mut picker = Self::new(id, label, state);
        picker.inline = true;
        picker
    }

    /// Replaces the preset swatch palette with custom named presets.
    pub fn presets(mut self, presets: impl IntoIterator<Item = ColorPickerPreset>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    /// Replaces the preset swatch palette with [`Argb`] colors labeled by their hex code.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = Argb>) -> Self {
        self.presets = swatches
            .into_iter()
            .map(|argb| ColorPickerPreset::new(format_hex_argb(argb, true), argb))
            .collect();
        self
    }

    /// Controls whether preset swatches are shown (defaults to `true`).
    pub fn show_presets(mut self, show: bool) -> Self {
        self.show_presets = show;
        self
    }

    /// Controls whether the interactive 2D Saturation × Brightness color area canvas is shown
    /// above the channel sliders (defaults to `true`).
    pub fn show_color_area(mut self, show: bool) -> Self {
        self.show_color_area = show;
        self
    }

    /// Controls whether Hue, Saturation, and Lightness sliders are shown (defaults to `true`).
    pub fn show_sliders(mut self, show: bool) -> Self {
        self.show_sliders = show;
        self
    }

    /// Controls whether the Alpha channel slider is shown (defaults to `false`).
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    /// Controls whether the editable `#RRGGBB` hex input field is shown (defaults to `true`).
    pub fn show_hex_input(mut self, show: bool) -> Self {
        self.show_hex_input = show;
        self
    }

    /// Controls whether a clear/reset button is displayed inside the picker header
    /// (defaults to `false`).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Disables all picker interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Displays supporting text beneath the trigger or panel.
    pub fn supporting_text(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// Supplies per-instance color overrides.
    pub fn colors(mut self, colors: ColorPickerColors) -> Self {
        self.colors = colors;
        self
    }

    /// Overrides built-in UI and accessibility labels for this color picker instance.
    pub fn labels(mut self, labels: ColorPickerLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Invoked when a swatch, 2D color area, or clear action updates the color as [`Hsla`].
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<Hsla>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Invoked when a swatch, 2D color area, or clear action updates the color as [`Argb`].
    pub fn on_argb_change(
        mut self,
        handler: impl Fn(Option<Argb>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_argb_change = Some(Rc::new(handler));
        self
    }

    /// Invoked when the panel's clear/reset button clears the selected color.
    ///
    /// Automatically enables [`Self::clearable`].
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.clearable = true;
        self.on_clear = Some(Rc::new(handler));
        self
    }
}
