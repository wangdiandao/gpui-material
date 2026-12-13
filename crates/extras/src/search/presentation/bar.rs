use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    AccessibleAction, Anchor, AnyElement, App, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, Role,
    ScrollHandle, SharedString, Size, StatefulInteractiveElement, Styled, Window, canvas, deferred,
    div, point, prelude::FluentBuilder, px, transparent_black,
};
use gpui_base::{Dialog, FocusTrapElement, Popup, Positioner, TestSupportExt};
use gpui_material_components::{Icon, IconName, Text, TextField, TextFieldState};
use gpui_material_foundation::{
    FOCUS_RING_WIDTH, FocusRingPlacement, Scrim, Shape, Surface, ThemeScope, ZLayer, color,
    control_feedback::{activate_feedback, feedback_overlay, feedback_target, ripple_state},
    current_material_theme_rc, is_activation_key, logical_anchor, suppress_ancestor_tooltips,
};
use gpui_material_theme::{
    ColorRole, CornerShape, DISABLED_CONTENT_OPACITY, Direction, LogicalEdges, TypeRole,
};

use super::{
    SearchMotion, SearchScrim, SearchStyle, SearchView, SearchViewVariant, length, valid_dimension,
    view::dismiss_search,
};
use crate::search::{SearchScrollState, SearchState, SearchValue};

type InlineInputBuilder = Box<dyn FnOnce(TextField) -> AnyElement>;

struct InlineSearchBar {
    label: SharedString,
    input: Entity<TextFieldState>,
    placeholder: Option<SharedString>,
    focused_width: Option<Pixels>,
    style: SearchStyle,
    clear_button: bool,
    clear_label: Option<SharedString>,
    disabled: bool,
    configure_input: Option<InlineInputBuilder>,
}

#[allow(clippy::large_enum_variant)]
enum SearchBarMode {
    Overlay(SearchView),
    Inline(InlineSearchBar),
}

/// A Material search entry that can occupy the existing AppBar search slot,
/// either as a collapsed trigger opening a [`SearchView`] overlay ([`SearchBar::new`])
/// or as a direct inline pill text input ([`SearchBar::inline`]).
#[derive(IntoElement)]
pub struct SearchBar {
    id: ElementId,
    mode: SearchBarMode,
    collapsed_width: Option<Pixels>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    trigger_content: Option<AnyElement>,
    track_focus: Option<FocusHandle>,
    scroll: Option<Entity<SearchScrollState>>,
    linked_scroll: Option<ScrollHandle>,
}

impl SearchBar {
    /// Creates a search bar trigger paired with an expandable [`SearchView`] backed by `state`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<SearchState>,
    ) -> Self {
        let id = id.into();
        Self {
            mode: SearchBarMode::Overlay(SearchView::new(
                (id.clone(), "search-view"),
                label,
                state,
            )),
            id,
            collapsed_width: None,
            leading: None,
            trailing: None,
            trigger_content: None,
            track_focus: None,
            scroll: None,
            linked_scroll: None,
        }
    }

    /// Creates a direct inline pill search bar backed by a caller-owned [`TextFieldState`].
    ///
    /// Unlike [`SearchBar::new`], inline mode renders an editable Material 3 pill input directly
    /// in place without opening a [`SearchView`] overlay, while still supporting [`Self::leading`],
    /// [`Self::trailing`], [`Self::widths`], [`Self::style`], [`Self::track_focus`], and scroll
    /// behavior.
    pub fn inline(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        input: &Entity<TextFieldState>,
    ) -> Self {
        Self {
            id: id.into(),
            mode: SearchBarMode::Inline(InlineSearchBar {
                label: label.into(),
                input: input.clone(),
                placeholder: None,
                focused_width: None,
                style: SearchStyle::default(),
                clear_button: false,
                clear_label: None,
                disabled: false,
                configure_input: None,
            }),
            collapsed_width: None,
            leading: None,
            trailing: None,
            trigger_content: None,
            track_focus: None,
            scroll: None,
            linked_scroll: None,
        }
    }

    /// Sets the expanded search view's presentation variant (`Docked`, `FullScreen`, or `FullScreenContained`).
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn variant(mut self, variant: SearchViewVariant) -> Self {
        if let SearchBarMode::Overlay(view) = &mut self.mode {
            view.variant = variant;
        }
        self
    }

    /// Sets localized accessibility and status labels for closing, loading, empty results, and idle prompt.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn labels(
        mut self,
        close: impl Into<SharedString>,
        loading: impl Into<SharedString>,
        empty: impl Into<SharedString>,
        prompt: impl Into<SharedString>,
    ) -> Self {
        if let SearchBarMode::Overlay(view) = self.mode {
            self.mode = SearchBarMode::Overlay(view.labels(
                close.into(),
                loading.into(),
                empty.into(),
                prompt.into(),
            ));
        }
        self
    }

    /// Applies explicit widths to the bar when unfocused (`collapsed`) and focused (`focused`).
    ///
    /// In [`SearchBar::inline`] mode, omitting widths fills available container width cleanly.
    pub fn widths(mut self, collapsed: Pixels, focused: Pixels) -> Self {
        self.collapsed_width = valid_dimension(collapsed);
        let focused = valid_dimension(focused);
        match &mut self.mode {
            SearchBarMode::Overlay(view) => view.focused_width = focused,
            SearchBarMode::Inline(inline) => inline.focused_width = focused,
        }
        self
    }

    /// Places a leading slot element at the logical start of the search bar.
    ///
    /// In [`SearchBar::inline`] mode, omitting this slot renders a default decorative
    /// [`IconName::Search`] icon inside the pill.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Places a trailing slot element at the logical end of the search bar.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Replaces the visible content inside the trigger button while retaining its accessible label.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn trigger_content(mut self, element: impl IntoElement) -> Self {
        self.trigger_content = Some(element.into_any_element());
        self
    }

    /// Applies visual style overrides to the search bar and any expanded search view.
    pub fn style(mut self, style: SearchStyle) -> Self {
        match &mut self.mode {
            SearchBarMode::Overlay(view) => view.style = style,
            SearchBarMode::Inline(inline) => inline.style = style,
        }
        self
    }

    /// Configures expand and collapse animation durations.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn motion(mut self, motion: SearchMotion) -> Self {
        if let SearchBarMode::Overlay(view) = &mut self.mode {
            view.motion = motion;
        }
        self
    }

    /// Customizes the inner [`SearchView`] directly via a builder closure.
    ///
    /// Applies to [`SearchBar::new`]; ignored in [`SearchBar::inline`] mode.
    pub fn expanded_view(mut self, configure: impl FnOnce(SearchView) -> SearchView) -> Self {
        if let SearchBarMode::Overlay(view) = self.mode {
            self.mode = SearchBarMode::Overlay(configure(view));
        }
        self
    }

    /// Sets the placeholder text displayed in [`SearchBar::inline`] mode when the editor is empty.
    ///
    /// When omitted, inline mode falls back to the [`TextFieldState`]'s placeholder or the
    /// constructor `label`. Ignored in [`SearchBar::new`] mode.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.placeholder = Some(text.into());
        }
        self
    }

    /// Shows a Material clear icon button inside a [`SearchBar::inline`] pill whenever the editor
    /// is editable and non-empty. Ignored in [`SearchBar::new`] mode.
    pub fn clear_button(mut self, show: bool) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.clear_button = show;
        }
        self
    }

    /// Overrides the accessible label for the clear button in [`SearchBar::inline`] mode
    /// (defaults to [`gpui_material_theme::MaterialStrings::clear`], `"Clear"`). Ignored in
    /// [`SearchBar::new`] mode.
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.clear_label = Some(label.into());
        }
        self
    }

    /// Disables editing and pointer/keyboard interaction in [`SearchBar::inline`] mode.
    ///
    /// Ignored in [`SearchBar::new`] mode.
    pub fn disabled(mut self, disabled: bool) -> Self {
        if let SearchBarMode::Inline(inline) = &mut self.mode {
            inline.disabled = disabled;
        }
        self
    }

    /// Customizes the inner [`TextField`] directly. Keep the provided field in the returned element.
    pub fn input<E: IntoElement + 'static>(
        mut self,
        build: impl FnOnce(TextField) -> E + 'static,
    ) -> Self {
        match self.mode {
            SearchBarMode::Overlay(view) => {
                self.mode = SearchBarMode::Overlay(view.input(build));
            }
            SearchBarMode::Inline(mut inline) => {
                inline.configure_input =
                    Some(Box::new(move |field| build(field).into_any_element()));
                self.mode = SearchBarMode::Inline(inline);
            }
        }
        self
    }

    /// Connects a [`SearchScrollState`] to hide and reveal the search bar on scroll.
    pub fn scroll_behavior(mut self, state: &Entity<SearchScrollState>) -> Self {
        self.scroll = Some(state.clone());
        self
    }

    /// Links a GPUI [`ScrollHandle`] whose vertical offset drives [`Self::scroll_behavior`].
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.linked_scroll = Some(handle.clone());
        self
    }

    /// Attaches a caller-owned focus handle to the search bar.
    ///
    /// In [`SearchBar::new`] mode this binds the trigger button; in [`SearchBar::inline`] mode
    /// it tracks focus on the inline container and delegates direct focus to the underlying editor.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.track_focus = Some(focus.clone());
        self
    }
}

impl RenderOnce for SearchBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.mode {
            SearchBarMode::Overlay(view) => render_overlay_bar(
                self.id,
                view,
                self.collapsed_width,
                self.leading,
                self.trailing,
                self.trigger_content,
                self.track_focus,
                self.scroll,
                self.linked_scroll,
                window,
                cx,
            ),
            SearchBarMode::Inline(inline) => render_inline_bar(
                self.id,
                inline,
                self.collapsed_width,
                self.leading,
                self.trailing,
                self.track_focus,
                self.scroll,
                self.linked_scroll,
                window,
                cx,
            ),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_overlay_bar(
    id: ElementId,
    mut view: SearchView,
    collapsed_width: Option<Pixels>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    trigger_content: Option<AnyElement>,
    track_focus: Option<FocusHandle>,
    scroll: Option<Entity<SearchScrollState>>,
    linked_scroll: Option<ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = view.state.clone();
    if state.read(cx).is_animating()
        && state.update(cx, |model, cx| model.sample_animation(window, cx))
        && window.is_visible()
    {
        window.request_animation_frame();
    }
    view.sampled_in_bar = true;
    let model = state.read(cx);
    let focus = track_focus.unwrap_or_else(|| model.trigger.clone());
    let scope = model.scope.clone();
    let visible = model.presented();
    let focused = focus.is_focused(window);
    let progress = model.progress();
    let is_placeholder = model.query.is_empty();
    let label = if is_placeholder {
        view.label.clone()
    } else {
        model.query.clone()
    };
    let theme = current_material_theme_rc(window, cx);
    let direction = theme.layout.direction;
    let default_height = px(theme.layout.density.interactive_size(56.));
    let viewport = window.viewport_size();
    let size_limit = (viewport.width - px(16.)).max(px(1.));
    let width = match (collapsed_width, view.focused_width) {
        (Some(rest), Some(active)) if visible => Some(rest + (active - rest) * progress),
        (_, Some(active)) if focused => Some(active),
        (rest, _) => rest,
    };
    let trigger_id: ElementId = (id.clone(), "search-trigger").into();
    let trigger_group_label = label.clone();
    let pill_shape = view
        .style
        .trigger_shapes
        .and_then(|shapes| shapes.resting)
        .or(view.style.shape)
        .unwrap_or(CornerShape::Full);
    let container_override = view
        .style
        .trigger_colors
        .and_then(|colors| colors.container)
        .or(view.style.container);
    let text_color = view
        .style
        .trigger_colors
        .and_then(|colors| colors.content)
        .or(view.style.content)
        .unwrap_or_else(|| {
            color(theme.colors.color(if is_placeholder {
                ColorRole::OnSurfaceVariant
            } else {
                ColorRole::OnSurface
            }))
        });
    let slot_color = view
        .style
        .trigger_colors
        .and_then(|colors| colors.content)
        .or(view.style.content)
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurfaceVariant)));
    let state_layer_ink = view
        .style
        .trigger_colors
        .and_then(|colors| colors.content)
        .or(view.style.content)
        .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurface)));
    let focus_ring_color = color(theme.colors.color(ColorRole::Secondary));

    let feedback = ripple_state(&trigger_id, true, window, cx);
    let interaction = feedback.borrow().interaction(true, &focus, window);

    let open = state.clone();
    let trigger_focus = focus.clone();
    let motion = view.motion;
    type TriggerAction = Rc<dyn Fn(&mut Window, &mut App)>;
    let activate_trigger: TriggerAction = Rc::new(ThemeScope::bind_action(
        move |window, cx| {
            trigger_focus.focus(window, cx);
            open.update(cx, |state, cx| {
                state.animate_to(SearchValue::Expanded, motion.expand, window, cx)
            });
        },
        window,
        cx,
    ));
    let on_click_activate = activate_trigger.clone();
    let on_key_activate = activate_trigger.clone();
    let on_a11y_activate = activate_trigger;
    let click_feedback = feedback.clone();
    let key_focus = focus.clone();

    let leading_slot = match leading {
        Some(element) => div()
            .id((id.clone(), "leading"))
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .text_color(slot_color)
            .child(element),
        None => div()
            .id((id.clone(), "leading"))
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .text_color(slot_color)
            .child(Icon::new(IconName::Search).size(px(24.))),
    };

    let center_content = match trigger_content {
        Some(custom) => div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .when(direction == Direction::Rtl, Styled::justify_end)
            .child(custom)
            .into_any_element(),
        None => div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .when(direction == Direction::Rtl, Styled::text_right)
            .child(
                Text::new(label.clone())
                    .role(TypeRole::BodyLarge)
                    .color_override(text_color)
                    .truncate_to_container(),
            )
            .into_any_element(),
    };

    let pill = Surface::new(ColorRole::SurfaceContainerHigh)
        .shape(pill_shape)
        .when_some(container_override, Surface::container_color)
        .when_some(view.style.tonal_elevation, Surface::tonal_elevation)
        .when_some(view.style.shadow_elevation, Surface::shadow_elevation)
        .relative()
        .w_full()
        .min_w_0()
        .min_h(default_height)
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(16.))
        .when(direction == Direction::Rtl, Styled::flex_row_reverse)
        .child(leading_slot)
        .child(center_content)
        .children(trailing.map(|element| {
            div()
                .id((id.clone(), "trailing"))
                .test_support()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .text_color(slot_color)
                .child(element)
        }))
        .child(feedback_overlay(
            feedback.clone(),
            pill_shape,
            direction,
            interaction,
            state_layer_ink,
            focus_ring_color,
        ));

    let trigger_button = feedback_target(
        div()
            .id(trigger_id)
            .test_support()
            .role(Role::Button)
            .when(!label.trim().is_empty(), |el| el.aria_label(label))
            .track_focus(&focus)
            .tab_stop(true)
            .cursor_pointer()
            .w_full()
            .min_w_0()
            .on_click(move |event, window, cx| {
                if click_feedback.borrow().blocks_activation(event) {
                    return;
                }
                activate_feedback(event, &click_feedback, window, cx);
                on_click_activate(window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if is_activation_key(event) && key_focus.is_focused(window) {
                    cx.stop_propagation();
                    window.prevent_default();
                    on_key_activate(window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                on_a11y_activate(window, cx);
            })
            .child(pill),
        feedback,
        true,
        Some(focus.clone()),
    );

    let a11y_state = state.clone();
    let a11y_focus = focus.clone();
    let expand_action = if visible {
        AccessibleAction::Collapse
    } else {
        AccessibleAction::Expand
    };
    let on_expand_action = ThemeScope::bind_action(
        move |window, cx| {
            if visible {
                dismiss_search(&a11y_state, motion.collapse, window, cx);
            } else {
                a11y_focus.focus(window, cx);
                a11y_state.update(cx, |state, cx| {
                    state.animate_to(SearchValue::Expanded, motion.expand, window, cx)
                });
            }
        },
        window,
        cx,
    );
    let trigger_group_id = ElementId::from((id.clone(), "search-trigger-group"));
    let trigger = div()
        .id(trigger_group_id)
        .test_support()
        .role(Role::Group)
        .accessibility_id(format!("{id}-trigger"))
        .when(!trigger_group_label.trim().is_empty(), |el| {
            el.aria_label(trigger_group_label)
        })
        .aria_expanded(visible)
        .min_w_0()
        .when_else(
            width.is_some(),
            |group| group.w(width.unwrap().min(size_limit)),
            Styled::w_full,
        )
        .on_a11y_action(expand_action, move |_, window, cx| {
            on_expand_action(window, cx);
        })
        .child(trigger_button);

    if !visible {
        return match scroll {
            Some(scroll) => scroll_trigger(
                id,
                trigger,
                scroll,
                linked_scroll,
                default_height,
                focused,
                window,
                cx,
            ),
            None => trigger.into_any_element(),
        };
    }
    suppress_ancestor_tooltips(window, cx);
    if let Some(scroll) = scroll {
        scroll.update(cx, |scroll, _| {
            scroll.measure(
                linked_scroll.as_ref().map(|handle| -handle.offset().y),
                default_height,
                true,
            );
        });
    }

    match view.variant {
        SearchViewVariant::Docked => render_docked_overlay(
            id, trigger, view, state, scope, direction, viewport, progress, window, cx,
        ),
        SearchViewVariant::FullScreen | SearchViewVariant::FullScreenContained => {
            render_fullscreen_overlay(id, trigger, view, state, scope, progress, window, cx)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_inline_bar(
    id: ElementId,
    inline: InlineSearchBar,
    collapsed_width: Option<Pixels>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    track_focus: Option<FocusHandle>,
    scroll: Option<Entity<SearchScrollState>>,
    linked_scroll: Option<ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = current_material_theme_rc(window, cx);
    let direction = theme.layout.direction;
    let pill_height = px(theme.layout.density.interactive_size(56.));
    let viewport = window.viewport_size();
    let size_limit = (viewport.width - px(16.)).max(px(1.));

    let (editor_focus, state_disabled, state_placeholder) = {
        let state = inline.input.read(cx);
        let presentation = state.presentation();
        (
            state.focus_handle(cx),
            presentation.is_disabled(),
            presentation.placeholder().clone(),
        )
    };
    let disabled = inline.disabled || state_disabled;
    let container_focus = track_focus.filter(|focus| *focus != editor_focus);
    if let Some(focus) = &container_focus
        && !disabled
        && focus.is_focused(window)
        && !editor_focus.is_focused(window)
    {
        let target = editor_focus.clone();
        window.defer(cx, move |window, cx| {
            target.focus(window, cx);
        });
    }

    let editor_focused = !disabled && editor_focus.is_focused(window);
    let bar_focused = editor_focused
        || (!disabled
            && container_focus
                .as_ref()
                .is_some_and(|focus| focus.contains_focused(window, cx)));

    let width = match (collapsed_width, inline.focused_width) {
        (_, Some(active)) if editor_focused => Some(active),
        (rest, _) => rest,
    };

    let pill_shape = inline.style.shape.unwrap_or(CornerShape::Full);
    let slot_color = if disabled {
        color(theme.colors.color(ColorRole::OnSurface)).opacity(DISABLED_CONTENT_OPACITY)
    } else {
        inline
            .style
            .content
            .unwrap_or_else(|| color(theme.colors.color(ColorRole::OnSurfaceVariant)))
    };

    let mut field_colors = inline.style.input_colors.unwrap_or_default();
    if field_colors.unfocused.container.is_none() {
        field_colors.unfocused.container = Some(transparent_black());
    }
    if field_colors.focused.container.is_none() {
        field_colors.focused.container = Some(transparent_black());
    }
    if field_colors.disabled.container.is_none() {
        field_colors.disabled.container = Some(transparent_black());
    }
    if field_colors.invalid.container.is_none() {
        field_colors.invalid.container = Some(transparent_black());
    }
    if let Some(content) = inline.style.content {
        if field_colors.unfocused.text.is_none() {
            field_colors.unfocused.text = Some(content);
        }
        if field_colors.focused.text.is_none() {
            field_colors.focused.text = Some(content);
        }
    }

    let placeholder_hint = inline
        .placeholder
        .or_else(|| state_placeholder.is_empty().then(|| inline.label.clone()))
        .filter(|hint| !hint.is_empty());

    let bar_label = inline.label.clone();
    let mut field = TextField::filled((id.clone(), "inline-input"), inline.label, &inline.input)
        .show_label(false)
        .clearable(inline.clear_button)
        .when_some(inline.clear_label, TextField::clear_label)
        .disabled(inline.disabled)
        .min_height(px(0.))
        .content_padding(LogicalEdges::symmetric(0., 4.))
        .indicator_width(px(0.), px(0.))
        .colors(field_colors);

    if let Some(hint) = placeholder_hint {
        let hint_view = div()
            .w_full()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(hint.clone());
        field = field.placeholder_content(hint, hint_view);
    }

    let field = match inline.configure_input {
        Some(builder) => builder(field),
        None => field.into_any_element(),
    };

    let leading_slot = match leading {
        Some(element) => div()
            .id((id.clone(), "leading"))
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .text_color(slot_color)
            .child(element),
        None => div()
            .id((id.clone(), "leading"))
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .text_color(slot_color)
            .when(!disabled, |slot| {
                let focus = editor_focus.clone();
                slot.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    focus.focus(window, cx);
                })
            })
            .child(Icon::new(IconName::Search).size(px(24.))),
    };

    let focus_ring = editor_focused.then(|| {
        let keyboard_focus = window.last_input_was_keyboard();
        let ring_color = if keyboard_focus {
            color(theme.colors.color(ColorRole::Secondary))
        } else {
            inline
                .style
                .input_colors
                .and_then(|colors| colors.focused.indicator)
                .unwrap_or_else(|| color(theme.colors.color(ColorRole::Primary)))
        };
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let Some(shape) = Shape::rounded(bounds, pill_shape, direction) else {
                    return;
                };
                if keyboard_focus {
                    if let Some(path) =
                        shape.focus_ring_path(FOCUS_RING_WIDTH, FocusRingPlacement::Outer)
                    {
                        window.paint_path(path, ring_color);
                    }
                } else if let Some(path) = shape.stroke_path_outset(px(2.), px(-1.)) {
                    window.paint_path(path, ring_color);
                }
            },
        )
        .absolute()
        .inset_0()
    });

    let pill = Surface::new(ColorRole::SurfaceContainerHigh)
        .shape(pill_shape)
        .when_some(inline.style.container, Surface::container_color)
        .when_some(inline.style.content, Surface::content_color)
        .when_some(inline.style.tonal_elevation, Surface::tonal_elevation)
        .when_some(inline.style.shadow_elevation, Surface::shadow_elevation)
        .relative()
        .w_full()
        .min_w_0()
        .min_h(pill_height)
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .when(direction == Direction::Rtl, Styled::flex_row_reverse)
        .child(leading_slot)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .min_h(pill_height)
                .flex()
                .items_center()
                .when(!disabled, |slot| {
                    let focus = editor_focus.clone();
                    slot.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if !window.default_prevented() && !focus.is_focused(window) {
                            focus.focus(window, cx);
                        }
                    })
                })
                .child(field),
        )
        .children(trailing.map(|element| {
            div()
                .id((id.clone(), "trailing"))
                .test_support()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .text_color(slot_color)
                .child(element)
        }))
        .children(focus_ring);

    let bar = div()
        .id((id.clone(), "inline-bar"))
        .test_support()
        .role(Role::Search)
        .when(!bar_label.trim().is_empty(), |bar| {
            bar.aria_label(bar_label)
        })
        .min_w_0()
        .when_else(
            width.is_some(),
            |bar| bar.w(width.unwrap().min(size_limit)),
            Styled::w_full,
        )
        .when(!disabled, |bar| {
            bar.when_some(container_focus, |bar, focus| {
                bar.track_focus(&focus).tab_stop(false)
            })
        })
        .child(pill);

    match scroll {
        Some(scroll) => scroll_trigger(
            id,
            bar,
            scroll,
            linked_scroll,
            pill_height,
            bar_focused,
            window,
            cx,
        ),
        None => bar.into_any_element(),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_docked_overlay(
    id: ElementId,
    trigger: impl IntoElement,
    view: SearchView,
    state: Entity<SearchState>,
    scope: FocusHandle,
    direction: Direction,
    viewport: Size<Pixels>,
    progress: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let label = view.label.clone();
    let close_label = view.resolved_close_label(window, cx);
    let motion = view.motion;
    let options = view.popup;
    let outside = state.clone();
    let trap = options.trap_focus || options.scrim.is_some();
    let mount = div()
        .id((id.clone(), "docked-search"))
        .role(Role::Dialog)
        .aria_label(label)
        .when(trap, |dock| {
            dock.a11y_synthetic_children(|builder| builder.parent_node().set_modal())
        })
        .track_focus(&scope)
        .occlude()
        .when(
            options.dismiss_on_outside && options.scrim.is_none(),
            |dock| {
                dock.on_mouse_down_out(move |_, window, cx| {
                    dismiss_search(&outside, motion.collapse, window, cx);
                })
            },
        )
        .child(view);
    let content = if trap {
        mount
            .focus_trap((id.clone(), "docked-search-trap"), &scope)
            .into_any_element()
    } else {
        mount.into_any_element()
    };
    let popup = Popup::new(id.clone(), trigger)
        .anchor(logical_anchor(options.logical_anchor, direction))
        .offset(length(options.offset))
        .content(ThemeScope::inherit(content, window, cx));
    div()
        .relative()
        .children(options.scrim.map(|style| {
            let backdrop = backdrop(
                id,
                style,
                close_label,
                progress,
                options.dismiss_on_outside,
                state,
                motion.collapse,
            );
            deferred(
                Positioner::corner(Anchor::TopLeft, point(px(0.), px(0.)))
                    .margin(px(0.))
                    .occlude()
                    .child(
                        div()
                            .relative()
                            .w(viewport.width)
                            .h(viewport.height)
                            .child(ThemeScope::inherit(backdrop, window, cx)),
                    ),
            )
            .with_priority(ZLayer::SEARCH_SCRIM.priority())
        }))
        .child(popup)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_fullscreen_overlay(
    id: ElementId,
    trigger: impl IntoElement,
    view: SearchView,
    state: Entity<SearchState>,
    scope: FocusHandle,
    progress: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let label = view.label.clone();
    let close_label = view.resolved_close_label(window, cx);
    let motion = view.motion;
    let options = view.window;
    let insets = options.insets;
    let exposed = [insets.left, insets.right, insets.top, insets.bottom]
        .into_iter()
        .any(|inset| length(inset) > px(0.));
    let backdrop = backdrop(
        id,
        options.scrim,
        close_label,
        progress,
        options.dismiss_on_outside && exposed,
        state.clone(),
        motion.collapse,
    );
    div()
        .child(trigger)
        .child(
            Dialog::new(cx)
                .accessibility_label(label)
                .focus_handle(scope)
                .close_on_backdrop_press(false)
                .backdrop(ThemeScope::inherit(backdrop, window, cx))
                .on_ok(|_, _, _| false)
                .on_cancel(move |_, window, cx| {
                    if options.dismiss_on_escape {
                        dismiss_search(&state, motion.collapse, window, cx);
                    }
                    false
                })
                .popup(ThemeScope::inherit(view, window, cx)),
        )
        .into_any_element()
}

fn backdrop(
    id: ElementId,
    style: SearchScrim,
    label: SharedString,
    progress: f32,
    dismissible: bool,
    state: Entity<SearchState>,
    duration: Duration,
) -> impl IntoElement {
    let opacity = if style.opacity.is_nan() {
        0.32
    } else {
        style.opacity.clamp(0., 1.)
    };
    Scrim::new((id, "search-scrim"))
        .opacity(opacity * progress)
        .when_some(style.color, Scrim::color)
        .when(dismissible, |scrim| {
            scrim
                .accessibility_label(label)
                .on_click(move |window, cx| {
                    dismiss_search(&state, duration, window, cx);
                })
        })
}

#[allow(clippy::too_many_arguments)]
fn scroll_trigger(
    id: ElementId,
    trigger: impl IntoElement,
    state: Entity<SearchScrollState>,
    linked: Option<ScrollHandle>,
    default_height: Pixels,
    held_open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let size = window
        .use_keyed_state((id.clone(), "search-scroll-height"), cx, |_, _| {
            Rc::new(Cell::new(default_height))
        })
        .read(cx)
        .clone();
    let linked_offset = linked.as_ref().map(|handle| -handle.offset().y);
    let distance = state.update(cx, |state, _| {
        state.measure(linked_offset, size.get(), held_open)
    });
    let visible_height = (size.get() - distance).max(px(0.));
    let shell = div()
        .id((id, "search-scroll"))
        .test_support()
        .relative()
        .h(visible_height)
        .child(
            div().relative().top(-distance).child(trigger).child(
                canvas(
                    move |bounds, window, _| {
                        if size.replace(bounds.size.height) != bounds.size.height
                            || linked
                                .as_ref()
                                .is_some_and(|handle| Some(-handle.offset().y) != linked_offset)
                        {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            ),
        );
    if distance > px(0.) {
        gpui_material_foundation::EdgeClip::new(shell)
            .edges(true, false, visible_height <= px(0.5), false)
            .into_any_element()
    } else {
        shell.into_any_element()
    }
}
