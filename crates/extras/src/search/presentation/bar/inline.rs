use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, Role, ScrollHandle, StatefulInteractiveElement, Styled,
    Window, canvas, div, prelude::FluentBuilder, px, transparent_black,
};
use gpui_base::TestSupportExt;
use gpui_material_components::{Icon, IconName, TextField};
use gpui_material_foundation::{
    FOCUS_RING_WIDTH, FocusRingPlacement, Shape, Surface, color, current_material_theme_rc,
};
use gpui_material_theme::{
    ColorRole, CornerShape, DISABLED_CONTENT_OPACITY, Direction, LogicalEdges,
};

use super::{InlineSearchBar, scroll_trigger};
use crate::search::SearchScrollState;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_inline_bar(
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
