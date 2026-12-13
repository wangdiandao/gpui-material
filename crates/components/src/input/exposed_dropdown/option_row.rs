use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, Entity, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::TestSupportExt;
use gpui_material_foundation::{OverlayMotion, ThemeScope, text_style};
use gpui_material_theme::{DISABLED_CONTENT_OPACITY, StateLayer, TypeRole, TypographyEmphasis};

use super::{
    DropdownOption, OptionContent, Select, interaction::choose, state::ExposedDropdownState,
};

pub(super) struct OptionRowContext {
    pub(super) state: Entity<ExposedDropdownState>,
    pub(super) on_select: Option<Select>,
    pub(super) option_content: Option<OptionContent>,
    pub(super) open: bool,
    pub(super) rtl: bool,
    pub(super) has_leading_icon: bool,
    pub(super) motion: OverlayMotion,
    pub(super) parent: gpui::EntityId,
    pub(super) ink: Hsla,
    pub(super) muted_ink: Hsla,
    pub(super) selected_bg: Hsla,
    pub(super) selected_ink: Hsla,
    pub(super) min_height: Pixels,
    pub(super) horizontal_padding: Pixels,
}

pub(super) fn render_option_row(
    choice: DropdownOption,
    index: usize,
    total: usize,
    current: bool,
    ctx: &OptionRowContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let disabled = choice.disabled;
    let current = current && !disabled;
    let ink = ctx.ink;
    let muted_ink = ctx.muted_ink;
    let selected = ctx.selected_bg;
    let selected_ink = ctx.selected_ink;
    let icon_size = ctx.motion.px(24.);
    let row_gap = ctx.motion.px(12.);
    let content = if let Some(content) = ctx.option_content.as_ref() {
        content(&choice, current, window, cx)
    } else {
        let leading = choice
            .take_icon()
            .map(|icon| icon.size(icon_size).inherit_color().into_any_element());
        let supporting_color = if disabled {
            ink.opacity(DISABLED_CONTENT_OPACITY)
        } else if current {
            selected_ink
        } else {
            muted_ink
        };
        let icon_color = if disabled {
            ink.opacity(DISABLED_CONTENT_OPACITY)
        } else if current {
            selected_ink
        } else {
            muted_ink
        };
        let body = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().truncate().child(choice.label.clone()))
            .children(choice.supporting.as_ref().map(|supporting| {
                text_style(
                    div().truncate().text_color(supporting_color),
                    TypeRole::BodySmall.style(TypographyEmphasis::Baseline),
                    ctx.motion.safe_scale(),
                    window,
                    cx,
                )
                .child(supporting.clone())
            }));
        if ctx.has_leading_icon || leading.is_some() {
            div()
                .w_full()
                .min_w_0()
                .flex()
                .items_center()
                .gap(row_gap)
                .when(ctx.rtl, Styled::flex_row_reverse)
                .child(
                    div()
                        .min_w(icon_size)
                        .min_h(icon_size)
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(icon_color)
                        .children(leading),
                )
                .child(body)
                .into_any_element()
        } else if choice.supporting.is_some() {
            body.into_any_element()
        } else {
            choice.label.clone().into_any_element()
        }
    };
    let hover_opacity = StateLayer::Hover.opacity();
    div()
        .id(choice.id.clone())
        .test_support()
        .when(ctx.open, |row| {
            row.role(Role::ListBoxOption)
                .aria_label(choice.label.clone())
                .aria_selected(current)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(total)
                .when(disabled, |row| {
                    row.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                })
        })
        .when(disabled, |row| {
            row.text_color(ink.opacity(DISABLED_CONTENT_OPACITY))
        })
        .when(current, |row| row.bg(selected).text_color(selected_ink))
        .when(ctx.open && current, |row| row.aria_active_descendant())
        .when(ctx.open && !disabled, |row| {
            row.hover(move |style| {
                style.bg(if current {
                    selected.blend(selected_ink.opacity(hover_opacity))
                } else {
                    ink.opacity(hover_opacity)
                })
            })
        })
        .min_h(ctx.min_height)
        .w_full()
        .px(ctx.horizontal_padding)
        .when(choice.supporting.is_some(), |row| {
            row.py(px(6. * ctx.motion.safe_scale()))
        })
        .flex()
        .items_center()
        .child(content)
        .when(ctx.open && !disabled, |row| {
            let state = ctx.state.clone();
            let callback = ctx.on_select.clone();
            let parent = ctx.parent;
            let select_row = Rc::new(ThemeScope::bind_action(
                move |window: &mut Window, cx: &mut App| {
                    choose(&state, &choice, &callback, window, cx);
                    cx.notify(parent);
                },
                window,
                cx,
            ));
            let accessible_select = select_row.clone();
            row.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                accessible_select(window, cx);
            })
            .on_click(move |_, window, cx| {
                select_row(window, cx);
            })
        })
        .into_any_element()
}
