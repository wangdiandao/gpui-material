use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::TestSupportExt as _;
use gpui_material_components::{
    Button, ButtonVariant, Dialog, DialogAction, DialogCloseReason, DialogColors, DialogProperties,
    Text,
};
use gpui_material_foundation::{
    ThemeScope, color, current_material_strings, current_material_theme,
};
use gpui_material_theme::{ColorRole, CornerShape, LogicalEdges, TypeRole, non_negative_f32};
use jiff::civil::Time;

use super::{
    controls::{TimePickerPanel, is_horizontal_layout},
    state::TimePickerState,
    types::{
        TimeFormat, TimePickerLayout, TimePickerLocale, TimePickerSegment, TimePickerStyle,
        TimePickerVariant,
    },
};
use crate::date_time::Confirm;

type ActionSlot = Box<dyn FnOnce(DialogAction) -> AnyElement>;
pub(super) type ModeSlot = Box<dyn FnOnce(TimePickerModeAction) -> AnyElement>;
type DismissRequest = Rc<dyn Fn(DialogCloseReason, &mut Window, &mut App) -> bool>;
type OnClosed = Rc<dyn Fn(DialogCloseReason, &mut Window, &mut App)>;

/// A request to switch between the current input and picker modes.
#[derive(Clone)]
pub struct TimePickerModeAction {
    state: WeakEntity<TimePickerState>,
    revision: u64,
    target: TimePickerVariant,
    displayed: TimePickerVariant,
    dialog: bool,
}

impl TimePickerModeAction {
    /// Returns the [`TimePickerVariant`] that activating this action will switch to.
    pub fn target(&self) -> TimePickerVariant {
        self.target
    }

    /// Changes mode and moves focus to the active segment of the new editor.
    pub fn activate(&self, window: &mut Window, cx: &mut App) {
        let _ = self.state.update(cx, |state, cx| {
            if state.mode_revision == self.revision && (!self.dialog || state.is_open(cx)) {
                state.set_mode(self.target, window, cx);
                if state.mode == self.target && self.target == TimePickerVariant::Input {
                    state.picker_mode = self.displayed;
                }
                state.focus_editor(window, cx);
            }
        });
    }
}

pub(super) fn mode_action(
    state: &Entity<TimePickerState>,
    model: &TimePickerState,
    displayed: TimePickerVariant,
    dialog: bool,
) -> TimePickerModeAction {
    TimePickerModeAction {
        state: state.downgrade(),
        revision: model.mode_revision,
        target: if displayed == TimePickerVariant::Input {
            model.picker_mode
        } else {
            TimePickerVariant::Input
        },
        displayed,
        dialog,
    }
}

/// A Material dialog for an application-owned time picker trigger.
pub type TimePickerDialog = TimeDialog<false>;
/// A Material time dialog with vibrant colors and an optional visible title.
pub type VibrantTimePickerDialog = TimeDialog<true>;

/// Shared dialog composition used by both Material time picker presets.
#[derive(IntoElement)]
pub struct TimeDialog<const VIBRANT: bool> {
    id: ElementId,
    name: SharedString,
    state: Entity<TimePickerState>,
    layout: TimePickerLayout,
    style: TimePickerStyle,
    shape: Option<CornerShape>,
    colors: DialogColors,
    body: Option<AnyElement>,
    title: Option<AnyElement>,
    toggle: Option<ModeSlot>,
    confirm_label: Option<SharedString>,
    confirm: Option<ActionSlot>,
    dismiss: Option<ActionSlot>,
    show_toggle: bool,
    show_dismiss: bool,
    properties: DialogProperties,
    viewport_insets: LogicalEdges,
    on_confirm: Option<Confirm<Time>>,
    on_dismiss_request: Option<DismissRequest>,
    on_closed: Option<OnClosed>,
}

impl<const VIBRANT: bool> TimeDialog<VIBRANT> {
    /// Creates a time picker dialog with an element `id`, accessible `name`, and caller-owned `state`.
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        state: &Entity<TimePickerState>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            state: state.clone(),
            layout: TimePickerLayout::Auto,
            style: TimePickerStyle::default(),
            shape: None,
            colors: DialogColors::default(),
            body: None,
            title: None,
            toggle: None,
            confirm_label: None,
            confirm: None,
            dismiss: None,
            show_toggle: true,
            show_dismiss: true,
            properties: DialogProperties::default(),
            viewport_insets: LogicalEdges::all(0.),
            on_confirm: None,
            on_dismiss_request: None,
            on_closed: None,
        }
    }

    /// Sets the dial layout orientation. Defaults to [`TimePickerLayout::Auto`].
    pub fn layout(mut self, layout: TimePickerLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Overrides the panel's appearance and color tokens.
    pub fn style(mut self, style: TimePickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the surrounding Material dialog container and action colors.
    pub fn colors(mut self, colors: DialogColors) -> Self {
        self.colors = colors;
        self
    }

    /// Overrides the dialog container's corner shape.
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Replaces the default [`TimePickerPanel`] body with a custom element.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    /// Sets custom visible title content while keeping `name` as the accessible dialog title.
    pub fn title_content(mut self, content: impl IntoElement) -> Self {
        self.title = Some(content.into_any_element());
        self
    }

    /// Customizes the button used to toggle between input and picker modes.
    pub fn mode_toggle_content<E: IntoElement>(
        mut self,
        content: impl FnOnce(TimePickerModeAction) -> E + 'static,
    ) -> Self {
        self.toggle = Some(Box::new(move |action| content(action).into_any_element()));
        self
    }

    /// Overrides the label of the default confirm button (defaults to
    /// [`gpui_material_theme::MaterialStrings::confirm`], `"OK"`).
    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }

    /// Customizes the dialog's confirm action button.
    pub fn confirm_content<E: IntoElement>(
        mut self,
        content: impl FnOnce(DialogAction) -> E + 'static,
    ) -> Self {
        self.confirm = Some(Box::new(move |action| content(action).into_any_element()));
        self
    }

    /// Customizes the dialog's dismiss action button.
    pub fn dismiss_content<E: IntoElement>(
        mut self,
        content: impl FnOnce(DialogAction) -> E + 'static,
    ) -> Self {
        self.dismiss = Some(Box::new(move |action| content(action).into_any_element()));
        self
    }

    /// Shows or hides the mode-toggle button in the dialog footer.
    pub fn show_mode_toggle(mut self, show: bool) -> Self {
        self.show_toggle = show;
        self
    }

    /// Shows or hides the dismiss action button in the dialog footer.
    pub fn show_dismiss(mut self, show: bool) -> Self {
        self.show_dismiss = show;
        self
    }

    /// Configures escape and outside-click dismissal behavior for the dialog.
    pub fn properties(mut self, properties: DialogProperties) -> Self {
        self.properties = properties;
        self
    }

    /// Restricts the modal scrim, focus-trapped host, and dialog placement to the
    /// viewport region inset by `insets`.
    pub fn viewport_insets(mut self, insets: LogicalEdges) -> Self {
        self.viewport_insets = insets.sanitize();
        self
    }

    /// Sets the top viewport inset while preserving any other edges configured via
    /// [`Self::viewport_insets`].
    pub fn scrim_top_inset(mut self, inset: Pixels) -> Self {
        self.viewport_insets.top = non_negative_f32(f32::from(inset));
        self
    }

    /// Registers a callback invoked with the confirmed [`Time`] when accepted.
    pub fn on_confirm(mut self, confirm: impl Fn(Time, &mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(confirm));
        self
    }

    /// Registers a gate callback called before dismissing; return `false` to keep the dialog open.
    pub fn on_dismiss_request(
        mut self,
        request: impl Fn(DialogCloseReason, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_dismiss_request = Some(Rc::new(request));
        self
    }

    /// Registers a callback invoked after the dialog closes, with the [`DialogCloseReason`].
    pub fn on_closed(
        mut self,
        callback: impl Fn(DialogCloseReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_closed = Some(Rc::new(callback));
        self
    }
}

impl<const VIBRANT: bool> RenderOnce for TimeDialog<VIBRANT> {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = current_material_strings(window, cx);
        let confirm_label = self
            .confirm_label
            .unwrap_or_else(|| SharedString::from(strings.confirm.clone()));
        let show_clock_label = SharedString::from(strings.show_clock.clone());
        let enter_time_label = SharedString::from(strings.enter_time.clone());
        let show_scroll_label = SharedString::from(strings.show_scroll_wheels.clone());
        let model = self.state.read(cx);
        let toggle = self.show_toggle.then(|| {
            let action = mode_action(&self.state, model, model.mode, true);
            if let Some(custom) = self.toggle {
                custom(action)
            } else {
                Button::new(
                    (self.id.clone(), "display-mode"),
                    match action.target() {
                        TimePickerVariant::Dial => show_clock_label,
                        TimePickerVariant::Input => enter_time_label,
                        TimePickerVariant::Scroll => show_scroll_label,
                    },
                )
                .variant(ButtonVariant::Text)
                .on_activate(move |window, cx| action.activate(window, cx))
                .into_any_element()
            }
        });
        let body = self.body.unwrap_or_else(|| {
            TimePickerPanel::new(self.id.clone(), &self.state)
                .layout(self.layout)
                .style(self.style)
                .vibrant(VIBRANT)
                .into_any_element()
        });
        if VIBRANT {
            let theme = current_material_theme(window, cx);
            self.colors
                .container
                .get_or_insert_with(|| color(theme.colors.color(ColorRole::SurfaceContainer)));
        }
        let horizontal = is_horizontal_layout(model.mode, self.layout, window.viewport_size());
        let state = self.state.clone();
        let dismiss_state = self.state.clone();
        let close_state = self.state;
        let confirm = self.on_confirm;
        let closed = self.on_closed;
        let dismiss_request = self.on_dismiss_request;
        let title_override = self.title.or_else(|| {
            (!VIBRANT).then(|| {
                let title_text = Text::new(self.name.clone())
                    .role(TypeRole::LabelMedium)
                    .when_some(self.colors.title, Text::color_override)
                    .when(self.colors.title.is_none(), |text| {
                        text.color(ColorRole::OnSurfaceVariant)
                    });
                title_text.into_any_element()
            })
        });
        let mut dialog = Dialog::new(self.id, &model.dialog, self.name)
            .when(!horizontal, |dialog| dialog.width(px(328.)))
            .show_title(!VIBRANT || title_override.is_some())
            .colors(self.colors)
            .properties(self.properties)
            .viewport_insets(self.viewport_insets)
            .show_cancel(self.show_dismiss)
            .body(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .child(body)
                    .children(toggle),
            )
            .confirm(confirm_label, move |window, cx| {
                state.update(cx, |state, cx| {
                    if state.has_composition(window, cx) {
                        return false;
                    }
                    if state.mode != TimePickerVariant::Input {
                        return true;
                    }
                    if let Some(segment) = state.invalid_segment(cx) {
                        state.input_attempted = true;
                        state.set_segment(segment, cx);
                        state.focus_editor(window, cx);
                        cx.notify();
                        return false;
                    }
                    state.reconcile_input(cx);
                    true
                })
            })
            .on_dismiss_request(move |reason, window, cx| {
                if reason == DialogCloseReason::Escape
                    && dismiss_state.update(cx, |state, cx| state.finish_composition(window, cx))
                {
                    return false;
                }
                dismiss_request
                    .as_ref()
                    .is_none_or(|request| request(reason, window, cx))
            })
            .on_closed(move |reason, window, cx| {
                window.release_pointer();
                let value = close_state.update(cx, |state, cx| {
                    state.dial_dragging = false;
                    state.dial_drag_capture = None;
                    state.discard_composition(window, cx);
                    state.sync_wheels(cx);
                    state.value()
                });
                if reason == DialogCloseReason::Confirm
                    && let Some(confirm) = &confirm
                {
                    confirm(value, window, cx);
                }
                if let Some(closed) = &closed {
                    closed(reason, window, cx);
                }
            });
        if let Some(shape) = self.shape {
            dialog = dialog.shape(shape);
        }
        if let Some(title) = title_override {
            dialog = dialog.title_content(title);
        }
        if let Some(content) = self.confirm {
            dialog = dialog.confirm_content(content);
        }
        if self.show_dismiss
            && let Some(content) = self.dismiss
        {
            dialog = dialog.dismiss_content(content);
        }
        dialog
    }
}

#[derive(Clone)]
struct TimeOptions {
    value: Time,
    format: TimeFormat,
    variant: TimePickerVariant,
    layout: TimePickerLayout,
    locale: Option<TimePickerLocale>,
}

/// A button that edits a committed time in a Material dialog.
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    label: SharedString,
    state: Entity<TimePickerState>,
    options: TimeOptions,
    confirm_label: Option<SharedString>,
    confirm: Option<Confirm<Time>>,
    style: TimePickerStyle,
    colors: DialogColors,
    show_mode_toggle: bool,
    properties: DialogProperties,
    viewport_insets: LogicalEdges,
    on_dismiss_request: Option<DismissRequest>,
    on_closed: Option<OnClosed>,
    disabled: bool,
}

impl TimePicker {
    /// Creates a triggered time picker bound to `state` with the caller-owned committed `value`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<TimePickerState>,
        value: Time,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            options: TimeOptions {
                value,
                format: TimeFormat::default(),
                variant: TimePickerVariant::default(),
                layout: TimePickerLayout::default(),
                locale: None,
            },
            confirm_label: None,
            confirm: None,
            style: TimePickerStyle::default(),
            colors: DialogColors::default(),
            show_mode_toggle: true,
            properties: DialogProperties::default(),
            viewport_insets: LogicalEdges::all(0.),
            on_dismiss_request: None,
            on_closed: None,
            disabled: false,
        }
    }

    /// Sets the 12-hour or 24-hour clock format used when the trigger opens the dialog.
    pub fn format(mut self, format: TimeFormat) -> Self {
        self.options.format = format;
        self
    }

    /// Sets the initial editor mode (`Dial`, `Input`, or `Scroll`) applied on open.
    pub fn variant(mut self, variant: TimePickerVariant) -> Self {
        self.options.variant = variant;
        self
    }

    /// Sets the dial layout orientation.
    pub fn layout(mut self, layout: TimePickerLayout) -> Self {
        self.options.layout = layout;
        self
    }

    /// Sets the locale formatting, parsing, and labels applied on open.
    pub fn locale(mut self, locale: TimePickerLocale) -> Self {
        self.options.locale = Some(locale);
        self
    }

    /// Overrides the panel's appearance and color tokens.
    pub fn style(mut self, style: TimePickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the dialog container and action colors.
    pub fn colors(mut self, colors: DialogColors) -> Self {
        self.colors = colors;
        self
    }

    /// Shows or hides the mode-toggle button in the dialog footer.
    pub fn show_mode_toggle(mut self, show: bool) -> Self {
        self.show_mode_toggle = show;
        self
    }

    /// Configures escape and outside-click dismissal behavior for the dialog.
    pub fn properties(mut self, properties: DialogProperties) -> Self {
        self.properties = properties;
        self
    }

    /// Restricts the modal scrim, focus-trapped host, and dialog placement to the
    /// viewport region inset by `insets`.
    pub fn viewport_insets(mut self, insets: LogicalEdges) -> Self {
        self.viewport_insets = insets.sanitize();
        self
    }

    /// Sets the top viewport inset while preserving any other edges configured via
    /// [`Self::viewport_insets`].
    pub fn scrim_top_inset(mut self, inset: Pixels) -> Self {
        self.viewport_insets.top = non_negative_f32(f32::from(inset));
        self
    }

    /// Registers a gate callback called before dismissing; return `false` to keep the dialog open.
    pub fn on_dismiss_request(
        mut self,
        request: impl Fn(DialogCloseReason, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_dismiss_request = Some(Rc::new(request));
        self
    }

    /// Registers a callback invoked after the dialog closes, with the [`DialogCloseReason`].
    pub fn on_closed(
        mut self,
        callback: impl Fn(DialogCloseReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_closed = Some(Rc::new(callback));
        self
    }

    /// Disables the built-in trigger button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the label of the default confirm button in the opened dialog (defaults to
    /// [`gpui_material_theme::MaterialStrings::confirm`], `"OK"`).
    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }

    /// Registers a callback invoked with the confirmed [`Time`] when accepted.
    pub fn on_confirm(mut self, callback: impl Fn(Time, &mut Window, &mut App) + 'static) -> Self {
        self.confirm = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = self.state.read(cx);
        let open = model.is_open(cx);
        let state = self.state.clone();
        let a11y_state = self.state.clone();
        let options = self.options;
        let layout = options.layout;
        type PickerOpenAction = Rc<dyn Fn(&mut Window, &mut App)>;
        let open_picker: PickerOpenAction = Rc::new(ThemeScope::bind_action(
            move |window, cx| {
                state.update(cx, |state, cx| {
                    if !state.is_open(cx) {
                        state.trigger.focus(window, cx);
                        state.set_segment(TimePickerSegment::Hour, cx);
                        state.picker_mode = TimePickerVariant::Dial;
                        state.set_mode(options.variant, window, cx);
                        state.set_format(options.format, window, cx);
                        if let Some(locale) = &options.locale {
                            state.set_locale(locale.clone(), window, cx);
                        }
                        state.open(options.value, window, cx);
                    }
                });
            },
            window,
            cx,
        ));
        let button_open = open_picker.clone();
        let a11y_dismiss_request = self.on_dismiss_request.clone();
        let a11y_closed = self.on_closed.clone();
        let expand_action = if open {
            AccessibleAction::Collapse
        } else {
            AccessibleAction::Expand
        };
        let on_expand = ThemeScope::bind_action(
            move |window, cx| {
                if open {
                    if a11y_state.read(cx).is_open(cx) {
                        let allowed = a11y_dismiss_request
                            .as_ref()
                            .is_none_or(|request| request(DialogCloseReason::Cancel, window, cx));
                        if allowed {
                            a11y_state.update(cx, |state, cx| state.close(window, cx));
                            if let Some(closed) = &a11y_closed {
                                closed(DialogCloseReason::Cancel, window, cx);
                            }
                        }
                    }
                } else {
                    open_picker(window, cx);
                }
            },
            window,
            cx,
        );
        let trigger_group_id = ElementId::from((self.id.clone(), "trigger-group"));
        let trigger = div()
            .id(trigger_group_id)
            .test_support()
            .role(Role::Group)
            .accessibility_id(format!("{}-trigger", self.id))
            .when(!self.label.trim().is_empty(), |g| {
                g.aria_label(self.label.clone())
            })
            .aria_expanded(open)
            .when(!self.disabled, |g| {
                g.on_a11y_action(expand_action, move |_, window, cx| {
                    on_expand(window, cx);
                })
            })
            .child(
                Button::new((self.id.clone(), "open"), self.label.clone())
                    .variant(ButtonVariant::Outlined)
                    .disabled(self.disabled)
                    .track_focus(&model.trigger)
                    .on_activate(move |window, cx| button_open(window, cx)),
            );
        let mut dialog = TimePickerDialog::new(self.id, self.label, &self.state)
            .layout(layout)
            .style(self.style)
            .colors(self.colors)
            .show_mode_toggle(self.show_mode_toggle)
            .properties(self.properties)
            .viewport_insets(self.viewport_insets);
        if let Some(label) = self.confirm_label {
            dialog = dialog.confirm_label(label);
        }
        dialog.on_confirm = self.confirm;
        dialog.on_dismiss_request = self.on_dismiss_request;
        dialog.on_closed = self.on_closed;
        div().child(trigger).child(dialog)
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use gpui::{AppContext as _, px};
    use gpui_material_foundation::MaterialRoot;
    use gpui_material_theme::{LogicalEdges, MaterialTheme};
    use jiff::civil::Time;

    use super::*;

    #[gpui::test]
    fn time_picker_and_dialogs_sanitize_viewport_insets_and_scrim_top_inset(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| MaterialRoot::init(MaterialTheme::default(), cx));
        let (_, cx) = cx.add_window_view(|window, cx| {
            let state = cx.new(|cx| TimePickerState::new(window, cx));
            let picker = TimePicker::new("tp", "Time", &state, Time::constant(8, 15, 0, 0))
                .viewport_insets(LogicalEdges::new(10., -4., 6., f32::NAN))
                .scrim_top_inset(px(38.));
            assert_eq!(picker.viewport_insets, LogicalEdges::new(38., 0., 6., 0.));

            let dialog = TimePickerDialog::new("tpd", "Time", &state)
                .viewport_insets(LogicalEdges::new(8., 12., 16., 20.))
                .scrim_top_inset(px(40.));
            assert_eq!(
                dialog.viewport_insets,
                LogicalEdges::new(40., 12., 16., 20.)
            );

            let vibrant = VibrantTimePickerDialog::new("vtpd", "Time", &state)
                .viewport_insets(LogicalEdges::new(8., 12., 16., 20.))
                .scrim_top_inset(px(-10.));
            assert_eq!(
                vibrant.viewport_insets,
                LogicalEdges::new(0., 12., 16., 20.)
            );

            gpui_base::Root::new(cx.new(|_| EmptyView), window, cx)
        });
        let _ = cx;
    }

    struct EmptyView;
    impl gpui::Render for EmptyView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
        }
    }
}
