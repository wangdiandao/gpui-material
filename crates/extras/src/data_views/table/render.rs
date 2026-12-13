use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    f32::consts::PI,
    rc::Rc,
};

use gpui::{
    AccessibleAction, AnyElement, App, Axis, ClickEvent, CursorStyle, ElementId, Entity,
    FocusHandle, HitboxBehavior, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
    ScrollStrategy, SharedString, StatefulInteractiveElement, Styled, Subscription,
    UniformListScrollHandle, WeakEntity, Window, accesskit, canvas, div, prelude::FluentBuilder,
    px, radians, uniform_list,
};
use gpui_base::{
    StyledExt as _, Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow,
    TestSupportExt as _,
};
use gpui_material_components::{Checkbox, CheckboxState, Icon, IconName, Text};
use gpui_material_foundation::{
    DragCapture, FocusRingPlacement, InteractionState, ThemeScope, apply_corner_shape,
    control_feedback::{
        activate_feedback, feedback_overlay, feedback_target, keyed_focus, ripple_state,
    },
    current_material_strings, current_material_theme_rc, is_activation_key, move_roving_focus,
    resolve_edges,
};
use gpui_material_theme::{CornerRole, Direction, TypeRole};

use super::{
    colors::ResolvedTableColors,
    types::{
        CHECKBOX_COLUMN_WIDTH, CellContent, ColumnAlignment, ColumnResizeHandler, DataTable,
        DataTableColumn, DataTableRow, RowActivateHandler, RowContextMenuHandler,
        RowDoubleClickHandler, RowSelectHandler, SelectionChangeHandler, SortDirection,
        clamp_column_width, compute_body_viewport_height, next_multi_selection_for_select_all,
        next_multi_selection_for_toggle, table_header_height, table_row_height,
    },
};
use crate::data_views::interactive_scrollbar;

struct ActiveColumnResize {
    column_id: SharedString,
    prop_width: Option<Pixels>,
    start_x: Pixels,
    start_width: Pixels,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
    rtl: bool,
    _capture: DragCapture,
    _escape: Subscription,
}

#[derive(Default)]
struct ColumnResizeState {
    widths: HashMap<SharedString, (Option<Pixels>, Pixels)>,
    measured: Rc<RefCell<HashMap<SharedString, Pixels>>>,
    hovered: Option<SharedString>,
    active: Option<ActiveColumnResize>,
}

impl ColumnResizeState {
    fn effective_width(&self, column: &DataTableColumn) -> Option<Pixels> {
        if let Some(active) = &self.active
            && active.column_id == column.id
            && let Some((_, width)) = self.widths.get(&column.id)
        {
            return Some(*width);
        }
        if let Some((prop_width, resized_width)) = self.widths.get(&column.id)
            && *prop_width == column.width
        {
            return Some(*resized_width);
        }
        column.width
    }

    fn cancel_active(
        &mut self,
        restore: bool,
        window: &mut Window,
    ) -> Option<(SharedString, Pixels)> {
        let active = self.active.take()?;
        window.release_pointer();
        if restore {
            self.widths.insert(
                active.column_id.clone(),
                (active.prop_width, active.start_width),
            );
            Some((active.column_id, active.start_width))
        } else {
            None
        }
    }
}

fn watch_resize_escape(
    owner: WeakEntity<ColumnResizeState>,
    on_resize: Option<ColumnResizeHandler>,
    window: &Window,
    cx: &mut App,
) -> Subscription {
    let window_id = window.window_handle().window_id();
    cx.intercept_keystrokes(move |event, window, cx| {
        if event.keystroke.key == "escape"
            && !event.keystroke.modifiers.modified()
            && window.window_handle().window_id() == window_id
        {
            let restored = owner
                .update(cx, |state, _| state.cancel_active(true, window))
                .ok()
                .flatten();
            if let Some((col_id, width)) = restored {
                if let Some(handler) = &on_resize {
                    handler(&col_id, width, window, cx);
                }
                window.refresh();
                cx.stop_propagation();
            }
        }
    })
}

fn apply_column_sizing<E: Styled>(
    el: E,
    column: &DataTableColumn,
    effective_width: Option<Pixels>,
) -> E {
    let el = if let Some(width) = effective_width {
        el.w(width).flex_none()
    } else {
        el.flex_1().min_w_0()
    };
    let el = match column.min_width {
        Some(min_width) => el.min_w(min_width),
        None => el,
    };
    if effective_width.is_none() && (column.weight - 1.0).abs() > f32::EPSILON {
        let mut el = el;
        el.style().flex_grow = Some(column.weight);
        el
    } else {
        el
    }
}

fn apply_cell_alignment<E: Styled>(el: E, alignment: ColumnAlignment) -> E {
    // Because row containers use `flex_row_reverse` in RTL, `justify_start` aligns to the
    // logical start edge (left in LTR, right in RTL) and `justify_end` to the logical end.
    match alignment {
        ColumnAlignment::Start => el.justify_start(),
        ColumnAlignment::Center => el.justify_center(),
        ColumnAlignment::End => el.justify_end(),
    }
}

fn row_default_label(row: &DataTableRow) -> SharedString {
    if let Some(label) = &row.accessible_label {
        return label.clone();
    }
    let text_parts: Vec<&str> = row
        .cells
        .iter()
        .filter_map(|cell| match &cell.content {
            CellContent::Text(text) if !text.is_empty() => Some(text.as_ref()),
            _ => None,
        })
        .collect();
    if text_parts.is_empty() {
        row.id.clone()
    } else {
        text_parts.join(", ").into()
    }
}

#[derive(Clone)]
struct RowRenderContext {
    table_id: ElementId,
    columns: Rc<Vec<(DataTableColumn, Option<Pixels>)>>,
    direction: Direction,
    rtl: bool,
    colors: ResolvedTableColors,
    padding: gpui::Edges<Pixels>,
    row_height: Pixels,
    fixed_row_height: bool,
    row_count: usize,
    striped: bool,
    show_row_dividers: bool,
    multi_select: bool,
    selection_snapshot: Rc<Vec<(SharedString, bool, bool)>>,
    row_focus: Rc<Vec<FocusHandle>>,
    row_enabled: Rc<Vec<bool>>,
    row_tab_stop: Option<usize>,
    on_row_select: Option<RowSelectHandler>,
    on_row_double_click: Option<RowDoubleClickHandler>,
    on_row_context_menu: Option<RowContextMenuHandler>,
    on_selection_change: Option<SelectionChangeHandler>,
}

fn render_data_row(
    row_ix: usize,
    row: DataTableRow,
    ctx: &RowRenderContext,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let row_id_str = row.id.clone();
    let row_elem_id = ElementId::from((ctx.table_id.clone(), format!("row-{}", row.id)));
    let row_label = row_default_label(&row);
    let is_selected = ctx
        .selection_snapshot
        .get(row_ix)
        .map_or(row.selected, |(_, selected, _)| *selected);
    let is_disabled = row.disabled;
    let interactive = ctx.row_enabled.get(row_ix).copied().unwrap_or(false);
    let focus = ctx.row_focus[row_ix].clone();
    let is_tab_stop = Some(row_ix) == ctx.row_tab_stop;

    let row_feedback = ripple_state(&row_elem_id, interactive, window, cx);
    let row_interaction = if interactive {
        row_feedback.borrow().interaction(true, &focus, window)
    } else {
        let mut state = InteractionState::default();
        state.disabled = is_disabled;
        state
    };

    let row_bg = if is_selected {
        ctx.colors.selected_row_container
    } else if ctx.striped && row_ix % 2 == 1 {
        ctx.colors.striped_row_container
    } else {
        ctx.colors.row_container
    };
    let row_fg = if is_disabled {
        ctx.colors.disabled_content
    } else if is_selected {
        ctx.colors.selected_row_content
    } else {
        ctx.colors.row_content
    };

    let row_activate = row.on_activate;
    let trigger_row = interactive.then(|| {
        let on_select = ctx.on_row_select.clone();
        let row_id = row_id_str.clone();
        let action: RowActivateHandler = Rc::new(ThemeScope::bind_action(
            move |window, cx| {
                if let Some(on_select) = &on_select {
                    on_select(&row_id, window, cx);
                }
                if let Some(activate) = &row_activate {
                    activate(window, cx);
                }
            },
            window,
            cx,
        ));
        action
    });

    let trigger_double_click = (!is_disabled)
        .then(|| {
            ctx.on_row_double_click.clone().map(|handler| {
                let row_id = row_id_str.clone();
                let action: RowActivateHandler = Rc::new(ThemeScope::bind_action(
                    move |window, cx| handler(&row_id, window, cx),
                    window,
                    cx,
                ));
                action
            })
        })
        .flatten();

    let col_offset = usize::from(ctx.multi_select);
    let mut cell_elements = Vec::with_capacity(ctx.columns.len() + col_offset);

    if ctx.multi_select {
        let select_cell_id = ElementId::from((row_elem_id.clone(), "cell-select"));
        let cb_id = ElementId::from((row_elem_id.clone(), "select"));
        let cb_label: SharedString = format!("Select {row_label}").into();
        let snapshot = ctx.selection_snapshot.clone();
        let target_id = row_id_str.clone();
        let on_sel = ctx.on_selection_change.clone();
        let checkbox = Checkbox::new(cb_id, cb_label, CheckboxState::from(is_selected))
            .show_label(false)
            .disabled(is_disabled || on_sel.is_none())
            .when_some(on_sel, |cb, handler| {
                cb.on_change(move |next_state, window, cx| {
                    let next = next_multi_selection_for_toggle(
                        &snapshot,
                        target_id.as_ref(),
                        next_state.is_checked(),
                    );
                    handler(&next, window, cx);
                })
            });

        let select_cell = TableCell::new(select_cell_id, 1)
            .w(px(CHECKBOX_COLUMN_WIDTH))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .when(ctx.fixed_row_height, |el| el.h(ctx.row_height))
            .when(!ctx.fixed_row_height, |el| el.min_h(ctx.row_height))
            .child(checkbox);
        cell_elements.push(select_cell);
    }

    let mut cells_iter = row.cells.into_iter();
    for (col_ix, (column, effective_width)) in ctx.columns.iter().enumerate() {
        let cell_id = ElementId::from((row_elem_id.clone(), format!("cell-{}", column.id)));
        let cell = cells_iter.next();
        let alignment = cell
            .as_ref()
            .and_then(|c| c.alignment)
            .unwrap_or(column.alignment);
        let cell_content = match cell {
            Some(cell) => match cell.content {
                CellContent::Text(text) => {
                    let text_color = if is_disabled {
                        ctx.colors.disabled_content
                    } else if is_selected {
                        ctx.colors.selected_row_content
                    } else if cell.muted {
                        ctx.colors.muted_content
                    } else {
                        ctx.colors.row_content
                    };
                    Text::new(text)
                        .role(TypeRole::BodyMedium)
                        .color_override(text_color)
                        .max_lines(1)
                        .into_any_element()
                }
                CellContent::Custom(el) => el,
            },
            None => div().into_any_element(),
        };

        let cell_el = TableCell::new(cell_id, col_ix + 1 + col_offset)
            .flex()
            .when(ctx.rtl, Styled::flex_row_reverse)
            .items_center()
            .when(ctx.fixed_row_height, |el| el.h(ctx.row_height))
            .when(!ctx.fixed_row_height, |el| el.min_h(ctx.row_height))
            .pt(ctx.padding.top)
            .pb(ctx.padding.bottom)
            .pl(ctx.padding.left)
            .pr(ctx.padding.right)
            .overflow_hidden()
            .child(cell_content);
        let cell_el = apply_column_sizing(cell_el, column, *effective_width);
        let cell_el = apply_cell_alignment(cell_el, alignment);
        cell_elements.push(cell_el);
    }

    let is_last = row_ix + 1 == ctx.row_count;
    let row_el = TableRow::new(row_elem_id, row_ix + 2)
        .relative()
        .w_full()
        .when(ctx.fixed_row_height, |el| el.h(ctx.row_height))
        .flex()
        .when(ctx.rtl, Styled::flex_row_reverse)
        .items_stretch()
        .bg(row_bg)
        .text_color(row_fg)
        .aria_label(row_label)
        .aria_selected(is_selected)
        .when(ctx.show_row_dividers && !is_last, |el| {
            el.border_b_1().border_color(ctx.colors.divider)
        })
        .when(interactive, |el| el.cursor(CursorStyle::PointingHand));

    let row_el = if !is_disabled && let Some(context_handler) = ctx.on_row_context_menu.clone() {
        let row_id = row_id_str.clone();
        row_el.on_mouse_down(
            MouseButton::Right,
            move |event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                context_handler(&row_id, event.position, window, cx);
            },
        )
    } else {
        row_el
    };

    let row_el = if let Some(trigger) = trigger_row {
        let click_feedback = row_feedback.clone();
        let click_focus = focus.clone();
        let click_trigger = trigger.clone();
        let dbl_trigger = trigger_double_click;
        let key_trigger = trigger.clone();
        let a11y_trigger = trigger;
        let row_el = feedback_target(
            row_el
                .track_focus(&focus)
                .tab_stop(is_tab_stop)
                .on_click(move |event: &ClickEvent, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_))
                        || click_feedback.borrow().blocks_activation(event)
                    {
                        return;
                    }
                    click_focus.focus(window, cx);
                    activate_feedback(event, &click_feedback, window, cx);
                    cx.stop_propagation();
                    click_trigger(window, cx);
                    if event.click_count() >= 2
                        && let Some(on_dbl) = &dbl_trigger
                    {
                        on_dbl(window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_activation_key(event) {
                        cx.stop_propagation();
                        window.prevent_default();
                        key_trigger(window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    a11y_trigger(window, cx);
                }),
            row_feedback.clone(),
            true,
            Some(focus),
        );
        row_el.child(
            feedback_overlay(
                row_feedback,
                CornerRole::None.shape(),
                ctx.direction,
                row_interaction,
                row_fg,
                ctx.colors.focus_ring,
            )
            .focus_ring_placement(FocusRingPlacement::Inset),
        )
    } else {
        row_el
    };

    row_el.children(cell_elements).into_any_element()
}

impl RenderOnce for DataTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_element_namespace((self.id.clone(), "material-data-table"), |window| {
            let theme = current_material_theme_rc(window, cx);
            let strings = current_material_strings(window, cx);
            let direction = theme.layout.direction;
            let rtl = direction == Direction::Rtl;
            let density = theme.layout.density;
            let colors = self.colors.resolve(&theme.colors);
            let padding = resolve_edges(self.cell_padding, direction);
            let header_height = table_header_height(density, self.header_height);
            let row_height = table_row_height(density, self.row_height);
            let shape = self.shape.unwrap_or_else(|| CornerRole::Medium.shape());
            let sort_ascending_label =
                SharedString::from(strings.sort_ascending.as_ref().to_owned());
            let sort_descending_label =
                SharedString::from(strings.sort_descending.as_ref().to_owned());

            let col_offset = usize::from(self.multi_select);
            let total_rows = self
                .total_row_count
                .unwrap_or_else(|| self.rows.len() + usize::from(!self.columns.is_empty()));
            let total_columns = self
                .total_column_count
                .unwrap_or(self.columns.len() + col_offset);

            let on_sort = self.on_sort;
            let on_row_select = self.on_row_select;
            let on_row_double_click = self.on_row_double_click;
            let on_row_context_menu: Option<RowContextMenuHandler> =
                self.on_row_context_menu.map(|handler| {
                    Rc::new(ThemeScope::bind_arg(
                        move |(row_id, pos): (SharedString, gpui::Point<Pixels>), window, cx| {
                            handler(&row_id, pos, window, cx)
                        },
                        window,
                        cx,
                    ))
                    .into_row_context_menu()
                });
            let on_column_resize: Option<ColumnResizeHandler> =
                self.on_column_resize.map(|handler| {
                    let bound = ThemeScope::bind_arg(
                        move |(col_id, width): (SharedString, Pixels), window, cx| {
                            handler(&col_id, width, window, cx)
                        },
                        window,
                        cx,
                    );
                    Rc::new(
                        move |col_id: &SharedString,
                              width: Pixels,
                              window: &mut Window,
                              cx: &mut App| {
                            bound((col_id.clone(), width), window, cx)
                        },
                    ) as ColumnResizeHandler
                });
            let on_selection_change: Option<SelectionChangeHandler> =
                self.on_selection_change.map(|handler| {
                    let bound = ThemeScope::bind_arg(
                        move |ids: Vec<SharedString>, window, cx| handler(&ids, window, cx),
                        window,
                        cx,
                    );
                    Rc::new(
                        move |ids: &[SharedString], window: &mut Window, cx: &mut App| {
                            bound(ids.to_vec(), window, cx)
                        },
                    ) as SelectionChangeHandler
                });

            let resize_state: Entity<ColumnResizeState> =
                window.use_keyed_state((self.id.clone(), "column-resize-state"), cx, |_, _| {
                    ColumnResizeState::default()
                });

            let effective_columns: Rc<Vec<(DataTableColumn, Option<Pixels>)>> = {
                let state = resize_state.read(cx);
                Rc::new(
                    self.columns
                        .iter()
                        .map(|col| (col.clone(), state.effective_width(col)))
                        .collect(),
                )
            };
            let measured_widths = resize_state.read(cx).measured.clone();

            // Snapshot row selection states (merging `row.selected` and `selected_rows`).
            let selection_snapshot: Rc<Vec<(SharedString, bool, bool)>> = Rc::new(
                self.rows
                    .iter()
                    .map(|row| {
                        let selected = row.selected || self.selected_rows.contains(&row.id);
                        (row.id.clone(), selected, row.disabled)
                    })
                    .collect(),
            );

            // Prepare roving focus handles for interactive body rows.
            let row_focus: Rc<Vec<FocusHandle>> = Rc::new(
                self.rows
                    .iter()
                    .map(|row| {
                        keyed_focus(
                            (ElementId::from(row.id.clone()), "table-row"),
                            row.focus.clone(),
                            window,
                            cx,
                        )
                    })
                    .collect(),
            );
            let row_enabled: Rc<Vec<bool>> = Rc::new(
                self.rows
                    .iter()
                    .map(|row| {
                        !row.disabled
                            && (on_row_select.is_some()
                                || row.on_activate.is_some()
                                || on_row_double_click.is_some())
                    })
                    .collect(),
            );
            let row_tab_stop = row_focus
                .iter()
                .enumerate()
                .position(|(ix, handle)| row_enabled[ix] && handle.is_focused(window))
                .or_else(|| {
                    selection_snapshot
                        .iter()
                        .enumerate()
                        .position(|(ix, (_, selected, _))| row_enabled[ix] && *selected)
                })
                .or_else(|| row_enabled.iter().position(|enabled| *enabled));

            let mut header_cells = Vec::with_capacity(self.columns.len() + col_offset);

            if self.multi_select {
                let enabled_states: Vec<CheckboxState> = selection_snapshot
                    .iter()
                    .filter(|(_, _, disabled)| !*disabled)
                    .map(|(_, selected, _)| CheckboxState::from(*selected))
                    .collect();
                let has_enabled = !enabled_states.is_empty();
                let aggregate_state = Checkbox::aggregate(enabled_states);
                let snapshot = selection_snapshot.clone();
                let on_sel = on_selection_change.clone();

                let select_all_cb = Checkbox::new(
                    (self.id.clone(), "select-all"),
                    "Select all rows",
                    aggregate_state,
                )
                .show_label(false)
                .disabled(!has_enabled || on_sel.is_none())
                .when_some(on_sel, |cb, handler| {
                    cb.on_change(move |next_state, window, cx| {
                        let next =
                            next_multi_selection_for_select_all(&snapshot, next_state.is_checked());
                        handler(&next, window, cx);
                    })
                });

                header_cells.push(
                    TableHead::new((self.id.clone(), "col-select"), 1)
                        .w(px(CHECKBOX_COLUMN_WIDTH))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_h(header_height)
                        .child(select_all_cb),
                );
            }

            let active_resize_col = resize_state
                .read(cx)
                .active
                .as_ref()
                .map(|a| a.column_id.clone());
            let hovered_resize_col = resize_state.read(cx).hovered.clone();

            for (col_ix, (column, effective_width)) in effective_columns.iter().enumerate() {
                let head_id = ElementId::from((self.id.clone(), format!("col-{}", column.id)));
                let interactive = column.sortable && !column.disabled && on_sort.is_some();
                let head_focus = interactive.then(|| {
                    keyed_focus(
                        (ElementId::from(column.id.clone()), "table-head"),
                        None,
                        window,
                        cx,
                    )
                });
                let head_feedback = ripple_state(&head_id, interactive, window, cx);
                let head_interaction = head_focus.as_ref().map_or_else(
                    || {
                        let mut state = InteractionState::default();
                        state.disabled = column.disabled;
                        state
                    },
                    |focus| head_feedback.borrow().interaction(true, focus, window),
                );
                let head_text_color = if column.disabled {
                    colors.disabled_content
                } else {
                    colors.header_content
                };

                let next_dir = SortDirection::next_from(column.sort_direction);
                let col_id = column.id.clone();
                let trigger_sort = on_sort.clone().filter(|_| interactive).map(|handler| {
                    let action: RowActivateHandler = Rc::new(ThemeScope::bind_action(
                        move |window, cx| handler(&col_id, next_dir, window, cx),
                        window,
                        cx,
                    ));
                    action
                });

                let sort_icon = column.sort_direction.map(|dir| {
                    let mut icon = Icon::new(IconName::ArrowDropDown)
                        .size(px(18.))
                        .color_override(if column.disabled {
                            colors.disabled_content
                        } else {
                            colors.sort_indicator
                        });
                    if dir == SortDirection::Ascending {
                        icon = icon.rotate(radians(PI));
                    }
                    icon
                });

                let sort_description = column.sort_direction.map(|dir| match dir {
                    SortDirection::Ascending => sort_ascending_label.clone(),
                    SortDirection::Descending => sort_descending_label.clone(),
                });

                let label_text = Text::new(column.label.clone())
                    .role(TypeRole::LabelLarge)
                    .emphasized(column.sort_direction.is_some())
                    .color_override(head_text_color)
                    .max_lines(1);

                let head = TableHead::new(head_id, col_ix + 1 + col_offset)
                    .relative()
                    .flex()
                    .when(rtl, Styled::flex_row_reverse)
                    .items_center()
                    .gap_1()
                    .min_h(header_height)
                    .pt(padding.top)
                    .pb(padding.bottom)
                    .pl(padding.left)
                    .pr(padding.right)
                    .overflow_hidden()
                    .aria_label(column.label.clone())
                    .when_some(sort_description, |el, desc| el.aria_description(desc))
                    .when_some(column.sort_direction, |el, dir| {
                        let a11y_dir = match dir {
                            SortDirection::Ascending => accesskit::SortDirection::Ascending,
                            SortDirection::Descending => accesskit::SortDirection::Descending,
                        };
                        el.a11y_synthetic_children(move |tree| {
                            tree.parent_node().set_sort_direction(a11y_dir);
                        })
                    })
                    .when(interactive, |el| el.cursor(CursorStyle::PointingHand));
                let head = apply_column_sizing(head, column, *effective_width);
                let head = apply_cell_alignment(head, column.alignment);

                let head = if let (Some(focus), Some(trigger)) = (head_focus, trigger_sort) {
                    let click_feedback = head_feedback.clone();
                    let click_focus = focus.clone();
                    let click_trigger = trigger.clone();
                    let key_trigger = trigger.clone();
                    let a11y_trigger = trigger;
                    let head = feedback_target(
                        head.track_focus(&focus)
                            .tab_stop(true)
                            .on_click(move |event: &ClickEvent, window, cx| {
                                if matches!(event, ClickEvent::Keyboard(_))
                                    || click_feedback.borrow().blocks_activation(event)
                                {
                                    return;
                                }
                                click_focus.focus(window, cx);
                                activate_feedback(event, &click_feedback, window, cx);
                                cx.stop_propagation();
                                click_trigger(window, cx);
                            })
                            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                if is_activation_key(event) {
                                    cx.stop_propagation();
                                    window.prevent_default();
                                    key_trigger(window, cx);
                                }
                            })
                            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                                a11y_trigger(window, cx);
                            }),
                        head_feedback.clone(),
                        true,
                        Some(focus),
                    );
                    head.child(
                        feedback_overlay(
                            head_feedback,
                            CornerRole::None.shape(),
                            direction,
                            head_interaction,
                            head_text_color,
                            colors.focus_ring,
                        )
                        .focus_ring_placement(FocusRingPlacement::Inset),
                    )
                } else {
                    head
                };

                // Record measured header width and attach trailing resize handle when enabled.
                let can_resize = self.resizable_columns && column.resizable && !column.disabled;
                let measure_overlay = can_resize.then(|| {
                    let measured = measured_widths.clone();
                    let col_id = column.id.clone();
                    canvas(
                        move |bounds, _, _| {
                            measured
                                .borrow_mut()
                                .insert(col_id.clone(), bounds.size.width);
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full()
                });

                let resize_handle = can_resize.then(|| {
                    let col_id = column.id.clone();
                    let is_active = active_resize_col.as_ref() == Some(&col_id);
                    let is_hovered = hovered_resize_col.as_ref() == Some(&col_id);
                    let bar_color = if is_active || is_hovered {
                        colors.resize_indicator
                    } else {
                        colors.divider
                    };
                    let state_down = resize_state.clone();
                    let state_move = resize_state.clone();
                    let state_up = resize_state.clone();
                    let resize_cb_down = on_column_resize.clone();
                    let resize_cb_move = on_column_resize.clone();
                    let col_prop_width = column.width;
                    let col_min_width = column.min_width;
                    let col_max_width = column.max_width;
                    let col_effective_width = *effective_width;
                    let handle_col_id = col_id.clone();

                    let pointer_canvas = canvas(
                        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                        move |_, hitbox, window, _| {
                            let state_down = state_down.clone();
                            let down_hitbox = hitbox.clone();
                            let down_col_id = handle_col_id.clone();
                            let down_cb = resize_cb_down.clone();
                            window.on_mouse_event(
                                move |event: &MouseDownEvent, phase, window, cx| {
                                    if !phase.bubble()
                                        || event.button != MouseButton::Left
                                        || !down_hitbox.is_hovered(window)
                                        || window.captured_hitbox().is_some()
                                    {
                                        return;
                                    }
                                    window.capture_pointer(down_hitbox.id);
                                    let weak = state_down.downgrade();
                                    let escape = watch_resize_escape(
                                        weak.clone(),
                                        down_cb.clone(),
                                        window,
                                        cx,
                                    );
                                    let capture = DragCapture::watch_pointer(
                                        window,
                                        cx,
                                        move |window, cx| {
                                            let _ = weak.update(cx, |state, _| {
                                                state.cancel_active(false, window);
                                                window.refresh();
                                            });
                                        },
                                    );
                                    state_down.update(cx, |state, _| {
                                        let start_width = col_effective_width
                                            .or_else(|| {
                                                state.measured.borrow().get(&down_col_id).copied()
                                            })
                                            .unwrap_or_else(|| {
                                                clamp_column_width(
                                                    px(120.),
                                                    col_min_width,
                                                    col_max_width,
                                                )
                                            });
                                        state.active = Some(ActiveColumnResize {
                                            column_id: down_col_id.clone(),
                                            prop_width: col_prop_width,
                                            start_x: event.position.x,
                                            start_width,
                                            min_width: col_min_width,
                                            max_width: col_max_width,
                                            rtl,
                                            _capture: capture,
                                            _escape: escape,
                                        });
                                        window.refresh();
                                    });
                                    cx.stop_propagation();
                                },
                            );

                            let state_move = state_move.clone();
                            let move_hitbox = hitbox.clone();
                            let move_col_id = handle_col_id.clone();
                            let move_cb = resize_cb_move.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    let is_active_this = state_move
                                        .read(cx)
                                        .active
                                        .as_ref()
                                        .is_some_and(|a| a.column_id == move_col_id);
                                    if is_active_this {
                                        if !phase.capture() {
                                            return;
                                        }
                                        if event.pressed_button != Some(MouseButton::Left) {
                                            state_move.update(cx, |state, _| {
                                                state.cancel_active(false, window);
                                                window.refresh();
                                            });
                                            return;
                                        }
                                        let next_width = state_move.update(cx, |state, _| {
                                            let active = state.active.as_ref()?;
                                            let delta = if active.rtl {
                                                active.start_x - event.position.x
                                            } else {
                                                event.position.x - active.start_x
                                            };
                                            let next = clamp_column_width(
                                                active.start_width + delta,
                                                active.min_width,
                                                active.max_width,
                                            );
                                            state.widths.insert(
                                                active.column_id.clone(),
                                                (active.prop_width, next),
                                            );
                                            Some(next)
                                        });
                                        if let Some(width) = next_width {
                                            if let Some(handler) = &move_cb {
                                                handler(&move_col_id, width, window, cx);
                                            }
                                            window.refresh();
                                        }
                                        cx.stop_propagation();
                                    } else if phase.bubble() {
                                        let hovered =
                                            move_hitbox.is_hovered_at(event.position, window);
                                        let was_hovered = state_move.read(cx).hovered.as_ref()
                                            == Some(&move_col_id);
                                        if hovered != was_hovered {
                                            state_move.update(cx, |state, _| {
                                                if hovered {
                                                    state.hovered = Some(move_col_id.clone());
                                                } else if state.hovered.as_ref()
                                                    == Some(&move_col_id)
                                                {
                                                    state.hovered = None;
                                                }
                                            });
                                            window.refresh();
                                        }
                                    }
                                },
                            );

                            let state_up = state_up.clone();
                            let up_col_id = handle_col_id.clone();
                            window.on_mouse_event(
                                move |event: &MouseUpEvent, phase, window, cx| {
                                    if !phase.capture() || event.button != MouseButton::Left {
                                        return;
                                    }
                                    let is_active_this = state_up
                                        .read(cx)
                                        .active
                                        .as_ref()
                                        .is_some_and(|a| a.column_id == up_col_id);
                                    if is_active_this {
                                        state_up.update(cx, |state, _| {
                                            state.cancel_active(false, window);
                                            window.refresh();
                                        });
                                        cx.stop_propagation();
                                    }
                                },
                            );
                        },
                    )
                    .size_full();

                    div()
                        .id((self.id.clone(), format!("resize-{}", column.id)))
                        .test_support()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .when(rtl, Styled::left_0)
                        .when(!rtl, Styled::right_0)
                        .w(px(10.))
                        .cursor(CursorStyle::ResizeLeftRight)
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .w(if is_active { px(2.) } else { px(1.) })
                                .h(px(20.))
                                .rounded_full()
                                .bg(bar_color),
                        )
                        .child(div().absolute().size_full().child(pointer_canvas))
                });

                header_cells.push(
                    head.children(measure_overlay)
                        .child(label_text)
                        .children(sort_icon)
                        .children(resize_handle),
                );
            }

            let row_count = self.rows.len();
            let viewport_height = compute_body_viewport_height(
                row_count,
                row_height,
                self.body_height,
                self.max_body_height,
            );
            let is_virtualized = viewport_height.is_some() && row_count > 0;

            let row_ctx = RowRenderContext {
                table_id: self.id.clone(),
                columns: effective_columns,
                direction,
                rtl,
                colors,
                padding,
                row_height,
                fixed_row_height: is_virtualized,
                row_count,
                striped: self.striped,
                show_row_dividers: self.show_row_dividers,
                multi_select: self.multi_select,
                selection_snapshot,
                row_focus: row_focus.clone(),
                row_enabled: row_enabled.clone(),
                row_tab_stop,
                on_row_select,
                on_row_double_click,
                on_row_context_menu,
                on_selection_change,
            };

            let caption_el = self.caption.map(|caption| {
                TableCaption::new((self.id.clone(), "caption"))
                    .w_full()
                    .flex()
                    .when(rtl, Styled::flex_row_reverse)
                    .items_center()
                    .pt(padding.top)
                    .pb(padding.bottom)
                    .pl(padding.left)
                    .pr(padding.right)
                    .border_b_1()
                    .border_color(colors.divider)
                    .child(
                        Text::new(caption)
                            .role(TypeRole::LabelMedium)
                            .color_override(colors.caption)
                            .wrap(),
                    )
            });

            let header_el = (!self.columns.is_empty()).then(|| {
                TableHeader::new((self.id.clone(), "header"))
                    .w_full()
                    .flex_none()
                    .bg(colors.header_container)
                    .border_b_1()
                    .border_color(colors.divider)
                    .child(
                        TableRow::new((self.id.clone(), "header-row"), 1)
                            .w_full()
                            .flex()
                            .when(rtl, Styled::flex_row_reverse)
                            .items_stretch()
                            .children(header_cells),
                    )
            });

            let body_el = if let Some(viewport_h) = viewport_height
                && row_count > 0
            {
                let scroll_handle = self.scroll_handle.unwrap_or_else(|| {
                    window
                        .use_keyed_state((self.id.clone(), "scroll-handle"), cx, |_, _| {
                            UniformListScrollHandle::new()
                        })
                        .read(cx)
                        .clone()
                });
                let rows_slot: Rc<RefCell<Vec<Option<DataTableRow>>>> =
                    Rc::new(RefCell::new(self.rows.into_iter().map(Some).collect()));
                let render_ctx = row_ctx.clone();
                let measure_calls = Cell::new(0u8);
                let list = uniform_list(
                    (self.id.clone(), "virtual-body"),
                    row_count,
                    move |range, window, cx| {
                        // `uniform_list` invokes this callback twice with `0..1` to measure
                        // uniform item height (once in `request_layout` and once in `prepaint`)
                        // before rendering the visible slice. Return a lightweight height stub on
                        // those two measurement passes so row 0 is never consumed prematurely.
                        let call = measure_calls.get();
                        if call < 2 && range == (0..1) {
                            measure_calls.set(call + 1);
                            return vec![
                                div().w_full().h(render_ctx.row_height).into_any_element(),
                            ];
                        }
                        let mut slots = rows_slot.borrow_mut();
                        range
                            .map(|ix| {
                                if let Some(row) = slots.get_mut(ix).and_then(Option::take) {
                                    render_data_row(ix, row, &render_ctx, window, cx)
                                } else {
                                    div().w_full().h(render_ctx.row_height).into_any_element()
                                }
                            })
                            .collect()
                    },
                )
                .track_scroll(&scroll_handle)
                .size_full();

                let nav_focus = row_focus;
                let nav_enabled = row_enabled;
                let nav_scroll = scroll_handle.clone();

                TableBody::new((self.id.clone(), "body"))
                    .relative()
                    .w_full()
                    .h(viewport_h)
                    .overflow_hidden()
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        if !nav_focus.iter().any(|handle| handle.is_focused(window)) {
                            return;
                        }
                        let items: Vec<_> = nav_focus
                            .iter()
                            .zip(nav_enabled.iter())
                            .map(|(handle, enabled)| (handle, *enabled))
                            .collect();
                        if let Some(target_ix) = move_roving_focus(
                            &items,
                            &event.keystroke.key,
                            Axis::Vertical,
                            direction,
                            window,
                            cx,
                        ) {
                            nav_scroll.scroll_to_item(target_ix, ScrollStrategy::Nearest);
                            cx.stop_propagation();
                            window.refresh();
                        }
                    })
                    .child(list)
                    .when(self.show_scrollbar, |body| {
                        body.child(interactive_scrollbar(
                            (self.id.clone(), "scrollbar"),
                            Axis::Vertical,
                            &scroll_handle,
                            None,
                            None,
                        ))
                    })
            } else {
                let mut body_rows = Vec::with_capacity(row_count);
                for (row_ix, row) in self.rows.into_iter().enumerate() {
                    body_rows.push(render_data_row(row_ix, row, &row_ctx, window, cx));
                }

                let empty_el = body_rows
                    .is_empty()
                    .then_some(self.empty_state)
                    .flatten()
                    .map(|empty| {
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .pt(padding.top)
                            .pb(padding.bottom)
                            .pl(padding.left)
                            .pr(padding.right)
                            .child(empty)
                    });

                let nav_focus = row_focus;
                let nav_enabled = row_enabled;

                TableBody::new((self.id.clone(), "body"))
                    .w_full()
                    .when_some(self.body_height, |el, h| el.h(h))
                    .flex()
                    .flex_col()
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        if !nav_focus.iter().any(|handle| handle.is_focused(window)) {
                            return;
                        }
                        let items: Vec<_> = nav_focus
                            .iter()
                            .zip(nav_enabled.iter())
                            .map(|(handle, enabled)| (handle, *enabled))
                            .collect();
                        if move_roving_focus(
                            &items,
                            &event.keystroke.key,
                            Axis::Vertical,
                            direction,
                            window,
                            cx,
                        )
                        .is_some()
                        {
                            cx.stop_propagation();
                            window.refresh();
                        }
                    })
                    .children(body_rows)
                    .children(empty_el)
            };

            apply_corner_shape(
                Table::new(self.id)
                    .row_count(total_rows)
                    .column_count(total_columns)
                    .when_some(self.accessible_label, |table, label| {
                        table.accessibility_label(label)
                    })
                    .w_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .bg(colors.container)
                    .border_1()
                    .border_color(colors.border),
                shape,
                direction,
            )
            .children(caption_el)
            .children(header_el)
            .child(body_el)
            .refine_style(&self.style)
        })
    }
}

trait ContextMenuAdapter {
    fn into_row_context_menu(self) -> RowContextMenuHandler;
}

impl<F> ContextMenuAdapter for Rc<F>
where
    F: Fn((SharedString, gpui::Point<Pixels>), &mut Window, &mut App) + 'static,
{
    fn into_row_context_menu(self) -> RowContextMenuHandler {
        Rc::new(
            move |row_id: &SharedString,
                  pos: gpui::Point<Pixels>,
                  window: &mut Window,
                  cx: &mut App| { (self)((row_id.clone(), pos), window, cx) },
        )
    }
}
