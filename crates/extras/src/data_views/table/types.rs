use std::{collections::HashSet, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, Pixels, Point, SharedString,
    StyleRefinement, Styled, UniformListScrollHandle, Window, px,
};
use gpui_material_theme::{CornerShape, Density, LogicalEdges};

use super::colors::DataTableColors;

pub(super) const DEFAULT_HEADER_HEIGHT: f32 = 48.0;
pub(super) const DEFAULT_ROW_HEIGHT: f32 = 52.0;
pub(super) const MIN_ROW_HEIGHT: f32 = 36.0;
pub(super) const DEFAULT_MIN_COLUMN_WIDTH: f32 = 48.0;
pub(super) const HARD_MIN_COLUMN_WIDTH: f32 = 24.0;
pub(super) const CHECKBOX_COLUMN_WIDTH: f32 = 48.0;
pub(super) const DEFAULT_CELL_PADDING: LogicalEdges = LogicalEdges::symmetric(16.0, 10.0);

pub(super) type SortHandler = Rc<dyn Fn(&SharedString, SortDirection, &mut Window, &mut App)>;
pub(super) type RowSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(super) type RowActivateHandler = Rc<dyn Fn(&mut Window, &mut App)>;
pub(super) type RowDoubleClickHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(super) type RowContextMenuHandler =
    Rc<dyn Fn(&SharedString, Point<Pixels>, &mut Window, &mut App)>;
pub(super) type ColumnResizeHandler = Rc<dyn Fn(&SharedString, Pixels, &mut Window, &mut App)>;
pub(super) type SelectionChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Horizontal alignment of a [`DataTable`] column or cell in logical reading order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnAlignment {
    /// Aligns content to the logical start edge (left in LTR, right in RTL).
    #[default]
    Start,
    /// Centers content horizontally.
    Center,
    /// Aligns content to the logical end edge (right in LTR, left in RTL).
    End,
}

/// Active sort order of a sortable [`DataTableColumn`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// Ascending order (for example, A to Z or lowest to highest).
    Ascending,
    /// Descending order (for example, Z to A or highest to lowest).
    Descending,
}

impl SortDirection {
    /// Returns the opposite sort direction.
    pub const fn toggled(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }

    /// Computes the next sort direction when activating a column header.
    pub const fn next_from(current: Option<Self>) -> Self {
        match current {
            None | Some(Self::Descending) => Self::Ascending,
            Some(Self::Ascending) => Self::Descending,
        }
    }
}

/// Column schema for [`DataTable`].
#[derive(Clone, Debug, PartialEq)]
pub struct DataTableColumn {
    pub(super) id: SharedString,
    pub(super) label: SharedString,
    pub(super) alignment: ColumnAlignment,
    pub(super) width: Option<Pixels>,
    pub(super) min_width: Option<Pixels>,
    pub(super) max_width: Option<Pixels>,
    pub(super) weight: f32,
    pub(super) sortable: bool,
    pub(super) sort_direction: Option<SortDirection>,
    pub(super) resizable: bool,
    pub(super) disabled: bool,
}

impl DataTableColumn {
    /// Creates a column with a stable semantic `id` and visible header `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            alignment: ColumnAlignment::Start,
            width: None,
            min_width: None,
            max_width: None,
            weight: 1.0,
            sortable: false,
            sort_direction: None,
            resizable: true,
            disabled: false,
        }
    }

    /// Sets logical horizontal alignment for this column's header and cells.
    pub fn alignment(mut self, alignment: ColumnAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Sets a fixed logical width for this column. Non-finite or non-positive values are ignored.
    pub fn width(mut self, width: Pixels) -> Self {
        if f32::from(width).is_finite() && width > px(0.) {
            self.width = Some(width);
        }
        self
    }

    /// Sets a minimum logical width for this column. Non-finite or negative values are ignored.
    pub fn min_width(mut self, width: Pixels) -> Self {
        if f32::from(width).is_finite() && width >= px(0.) {
            self.min_width = Some(width);
        }
        self
    }

    /// Sets a maximum logical width for interactive column resizing. Non-finite or non-positive
    /// values are ignored.
    pub fn max_width(mut self, width: Pixels) -> Self {
        if f32::from(width).is_finite() && width > px(0.) {
            self.max_width = Some(width);
        }
        self
    }

    /// Sets the relative flex weight when no fixed width is specified (defaults to `1.0`).
    pub fn weight(mut self, weight: f32) -> Self {
        if weight.is_finite() && weight > 0.0 {
            self.weight = weight;
        }
        self
    }

    /// Marks this column header as sortable.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Sets the current controlled [`SortDirection`] indicator for this column.
    ///
    /// Passing `Some(_)` also marks the column sortable.
    pub fn sort_direction(mut self, direction: Option<SortDirection>) -> Self {
        if direction.is_some() {
            self.sortable = true;
        }
        self.sort_direction = direction;
        self
    }

    /// Controls whether this column participates in interactive resizing when
    /// [`DataTable::resizable_columns`] is enabled (defaults to `true`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Disables header sorting and resizing interaction for this column when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the column identifier.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Returns the column header label.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    #[cfg(test)]
    pub(super) fn width_px(&self) -> Option<Pixels> {
        self.width
    }

    #[cfg(test)]
    pub(super) fn min_width_px(&self) -> Option<Pixels> {
        self.min_width
    }

    #[cfg(test)]
    pub(super) fn max_width_px(&self) -> Option<Pixels> {
        self.max_width
    }

    #[cfg(test)]
    pub(super) fn weight_value(&self) -> f32 {
        self.weight
    }

    #[cfg(test)]
    pub(super) fn is_sortable(&self) -> bool {
        self.sortable
    }

    #[cfg(test)]
    pub(super) fn current_sort_direction(&self) -> Option<SortDirection> {
        self.sort_direction
    }
}

pub(super) enum CellContent {
    Text(SharedString),
    Custom(AnyElement),
}

/// Content for a single cell inside a [`DataTableRow`].
pub struct DataTableCell {
    pub(super) content: CellContent,
    pub(super) alignment: Option<ColumnAlignment>,
    pub(super) muted: bool,
}

impl DataTableCell {
    /// Creates a plain-text table cell rendered with Material `BodyMedium` typography.
    pub fn text(value: impl Into<SharedString>) -> Self {
        Self {
            content: CellContent::Text(value.into()),
            alignment: None,
            muted: false,
        }
    }

    /// Creates a table cell containing an arbitrary GPUI element.
    pub fn custom(element: impl IntoElement) -> Self {
        Self {
            content: CellContent::Custom(element.into_any_element()),
            alignment: None,
            muted: false,
        }
    }

    /// Overrides the column's horizontal alignment for this cell.
    pub fn alignment(mut self, alignment: ColumnAlignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Renders text cells with muted `OnSurfaceVariant` emphasis when enabled and unselected.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }
}

impl From<&'static str> for DataTableCell {
    fn from(value: &'static str) -> Self {
        Self::text(value)
    }
}

impl From<String> for DataTableCell {
    fn from(value: String) -> Self {
        Self::text(value)
    }
}

impl From<SharedString> for DataTableCell {
    fn from(value: SharedString) -> Self {
        Self::text(value)
    }
}

/// One data row inside a [`DataTable`].
pub struct DataTableRow {
    pub(super) id: SharedString,
    pub(super) cells: Vec<DataTableCell>,
    pub(super) selected: bool,
    pub(super) disabled: bool,
    pub(super) accessible_label: Option<SharedString>,
    pub(super) on_activate: Option<RowActivateHandler>,
    pub(super) focus: Option<FocusHandle>,
}

impl DataTableRow {
    /// Creates a row with a stable `id` and cell values corresponding to the table columns.
    pub fn new(
        id: impl Into<SharedString>,
        cells: impl IntoIterator<Item = impl Into<DataTableCell>>,
    ) -> Self {
        Self {
            id: id.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            selected: false,
            disabled: false,
            accessible_label: None,
            on_activate: None,
            focus: None,
        }
    }

    /// Marks the row as selected using `SecondaryContainer` / `OnSecondaryContainer` styling.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Disables row selection, focus, and activation when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an explicit accessible name for the row.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Registers a row-specific activation callback invoked on pointer click or `Enter`/`Space`.
    pub fn on_activate(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }

    /// Attaches a caller-owned [`FocusHandle`] to this row when interactive.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

/// Material 3 Expressive data table built over `gpui-base`'s semantic [`gpui_base::Table`]
/// primitives.
///
/// The application owns row data, selection, sorting, and column-width state. Column headers and
/// interactive rows follow `theme.layout.density`, mirror cleanly in RTL, and provide Material
/// state layers, bounded press ripples (static fallback under reduced motion), keyboard navigation,
/// optional sticky-header virtualized scrolling, interactive column resizing, and Material checkbox
/// multi-selection with an aggregate indeterminate header control.
#[derive(gpui::IntoElement)]
pub struct DataTable {
    pub(super) id: ElementId,
    pub(super) columns: Vec<DataTableColumn>,
    pub(super) rows: Vec<DataTableRow>,
    pub(super) caption: Option<SharedString>,
    pub(super) accessible_label: Option<SharedString>,
    pub(super) total_row_count: Option<usize>,
    pub(super) total_column_count: Option<usize>,
    pub(super) cell_padding: LogicalEdges,
    pub(super) header_height: Option<Pixels>,
    pub(super) row_height: Option<Pixels>,
    pub(super) body_height: Option<Pixels>,
    pub(super) max_body_height: Option<Pixels>,
    pub(super) scroll_handle: Option<UniformListScrollHandle>,
    pub(super) show_scrollbar: bool,
    pub(super) resizable_columns: bool,
    pub(super) multi_select: bool,
    pub(super) selected_rows: HashSet<SharedString>,
    pub(super) shape: Option<CornerShape>,
    pub(super) colors: DataTableColors,
    pub(super) show_row_dividers: bool,
    pub(super) striped: bool,
    pub(super) empty_state: Option<AnyElement>,
    pub(super) on_sort: Option<SortHandler>,
    pub(super) on_row_select: Option<RowSelectHandler>,
    pub(super) on_row_double_click: Option<RowDoubleClickHandler>,
    pub(super) on_row_context_menu: Option<RowContextMenuHandler>,
    pub(super) on_column_resize: Option<ColumnResizeHandler>,
    pub(super) on_selection_change: Option<SelectionChangeHandler>,
    pub(super) style: StyleRefinement,
}

impl DataTable {
    /// Creates an empty Material 3 data table with the given stable element ID.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            caption: None,
            accessible_label: None,
            total_row_count: None,
            total_column_count: None,
            cell_padding: DEFAULT_CELL_PADDING,
            header_height: None,
            row_height: None,
            body_height: None,
            max_body_height: None,
            scroll_handle: None,
            show_scrollbar: true,
            resizable_columns: false,
            multi_select: false,
            selected_rows: HashSet::new(),
            shape: None,
            colors: DataTableColors::default(),
            show_row_dividers: true,
            striped: false,
            empty_state: None,
            on_sort: None,
            on_row_select: None,
            on_row_double_click: None,
            on_row_context_menu: None,
            on_column_resize: None,
            on_selection_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Appends a single column definition.
    pub fn column(mut self, column: DataTableColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Appends multiple column definitions.
    pub fn columns(mut self, columns: impl IntoIterator<Item = DataTableColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Appends a single data row.
    pub fn row(mut self, row: DataTableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Appends multiple data rows.
    pub fn rows(mut self, rows: impl IntoIterator<Item = DataTableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Adds a descriptive caption strip at the top of the table.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets the accessible name announced for the `Role::Table` root.
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    /// Overrides the total ARIA row count (useful when rendering a paginated or virtual slice).
    pub fn total_row_count(mut self, count: usize) -> Self {
        self.total_row_count = Some(count);
        self
    }

    /// Overrides the total ARIA column count.
    pub fn total_column_count(mut self, count: usize) -> Self {
        self.total_column_count = Some(count);
        self
    }

    /// Sets direction-aware cell padding in logical units (defaults to 16 dp horizontal, 10 dp vertical).
    pub fn cell_padding(mut self, padding: LogicalEdges) -> Self {
        self.cell_padding = padding.sanitize();
        self
    }

    /// Overrides the density-aware header row minimum height. Non-finite or non-positive values are ignored.
    pub fn header_height(mut self, height: Pixels) -> Self {
        if f32::from(height).is_finite() && height > px(0.) {
            self.header_height = Some(height);
        }
        self
    }

    /// Overrides the density-aware body row height. Non-finite or non-positive values are ignored.
    ///
    /// When [`Self::body_height`] or [`Self::max_body_height`] is set, each virtualized row uses
    /// this exact logical height.
    pub fn row_height(mut self, height: Pixels) -> Self {
        if f32::from(height).is_finite() && height > px(0.) {
            self.row_height = Some(height);
        }
        self
    }

    /// Fixes the body viewport height and enables sticky-header virtualized scrolling.
    /// Non-finite or non-positive values are ignored.
    pub fn body_height(mut self, height: Pixels) -> Self {
        if f32::from(height).is_finite() && height > px(0.) {
            self.body_height = Some(height);
        }
        self
    }

    /// Bounds the maximum body viewport height and enables sticky-header virtualized scrolling
    /// while shrinking to fit shorter row sets. Non-finite or non-positive values are ignored.
    pub fn max_body_height(mut self, height: Pixels) -> Self {
        if f32::from(height).is_finite() && height > px(0.) {
            self.max_body_height = Some(height);
        }
        self
    }

    /// Binds a caller-retained [`UniformListScrollHandle`] for programmatic scrolling when
    /// [`Self::body_height`] or [`Self::max_body_height`] is active.
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Controls whether an interactive vertical Material scrollbar is overlaid on bounded bodies
    /// (defaults to `true`).
    pub fn show_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    /// Enables interactive column edge dragging on column headers (defaults to `false`).
    pub fn resizable_columns(mut self, resizable: bool) -> Self {
        self.resizable_columns = resizable;
        self
    }

    /// Enables a leading Material checkbox selection column with an automatic
    /// [`gpui_material_components::Checkbox::aggregate`] indeterminate select-all header
    /// (defaults to `false`).
    pub fn multi_select(mut self, enabled: bool) -> Self {
        self.multi_select = enabled;
        self
    }

    /// Sets the controlled set of selected row IDs (used with [`Self::multi_select`] and row
    /// selection styling).
    pub fn selected_rows(
        mut self,
        row_ids: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected_rows = row_ids.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the container corner shape (defaults to `CornerRole::Medium`).
    pub fn shape(mut self, shape: CornerShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Applies per-instance color overrides.
    pub fn colors(mut self, colors: DataTableColors) -> Self {
        self.colors = colors;
        self
    }

    /// Controls whether 1 dp dividers are drawn between body rows (defaults to `true`).
    pub fn show_row_dividers(mut self, show: bool) -> Self {
        self.show_row_dividers = show;
        self
    }

    /// Enables subtle alternating row container fills (defaults to `false`).
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Sets an element rendered inside the table body when [`Self::rows`] is empty.
    pub fn empty_state(mut self, element: impl IntoElement) -> Self {
        self.empty_state = Some(element.into_any_element());
        self
    }

    /// Invoked when an enabled sortable column header is clicked or activated with `Enter`/`Space`.
    ///
    /// Receives the column ID and the requested next [`SortDirection`].
    pub fn on_sort(
        mut self,
        handler: impl Fn(&SharedString, SortDirection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// Invoked when an enabled body row is clicked or activated with `Enter`/`Space`.
    pub fn on_row_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_select = Some(Rc::new(handler));
        self
    }

    /// Ergonomic alias for [`Self::on_row_select`].
    pub fn on_select(
        self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_select(handler)
    }

    /// Invoked when an enabled body row is double-clicked with the primary pointer button.
    pub fn on_row_double_click(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_double_click = Some(Rc::new(handler));
        self
    }

    /// Invoked when an enabled body row receives a secondary (context menu) pointer press,
    /// receiving the row ID and window-space pointer position.
    pub fn on_row_context_menu(
        mut self,
        handler: impl Fn(&SharedString, Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_context_menu = Some(Rc::new(handler));
        self
    }

    /// Invoked continuously while dragging a column header's trailing resize edge, receiving the
    /// column ID and clamped logical width.
    pub fn on_column_resize(
        mut self,
        handler: impl Fn(&SharedString, Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_resize = Some(Rc::new(handler));
        self
    }

    /// Invoked when a row checkbox or the select-all header checkbox changes multi-selection,
    /// receiving the updated ordered list of selected row IDs.
    pub fn on_selection_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for DataTable {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

pub(crate) fn table_header_height(density: Density, override_height: Option<Pixels>) -> Pixels {
    override_height.unwrap_or_else(|| {
        px(density
            .visual_size(DEFAULT_HEADER_HEIGHT)
            .max(MIN_ROW_HEIGHT))
    })
}

pub(crate) fn table_row_height(density: Density, override_height: Option<Pixels>) -> Pixels {
    override_height
        .unwrap_or_else(|| px(density.visual_size(DEFAULT_ROW_HEIGHT).max(MIN_ROW_HEIGHT)))
}

pub(super) fn clamp_column_width(
    width: Pixels,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
) -> Pixels {
    let min = min_width
        .unwrap_or(px(DEFAULT_MIN_COLUMN_WIDTH))
        .max(px(HARD_MIN_COLUMN_WIDTH));
    let raw = f32::from(width);
    if !raw.is_finite() {
        return min;
    }
    let clamped = width.max(min);
    match max_width {
        Some(max) if max >= min => clamped.min(max),
        _ => clamped,
    }
}

pub(super) fn compute_body_viewport_height(
    row_count: usize,
    row_height: Pixels,
    body_height: Option<Pixels>,
    max_body_height: Option<Pixels>,
) -> Option<Pixels> {
    if body_height.is_none() && max_body_height.is_none() {
        return None;
    }
    match (body_height, max_body_height) {
        (Some(fixed), Some(max_h)) => Some(fixed.min(max_h)),
        (Some(fixed), None) => Some(fixed),
        (None, Some(max_h)) => {
            let content = row_height * (row_count as f32);
            Some(content.min(max_h))
        }
        (None, None) => None,
    }
}

pub(super) fn next_multi_selection_for_toggle(
    rows: &[(SharedString, bool, bool)],
    target_id: &str,
    checked: bool,
) -> Vec<SharedString> {
    rows.iter()
        .filter_map(|(id, selected, disabled)| {
            let next = if !*disabled && id.as_ref() == target_id {
                checked
            } else {
                *selected
            };
            next.then(|| id.clone())
        })
        .collect()
}

pub(super) fn next_multi_selection_for_select_all(
    rows: &[(SharedString, bool, bool)],
    select_all: bool,
) -> Vec<SharedString> {
    rows.iter()
        .filter_map(|(id, selected, disabled)| {
            let next = if *disabled { *selected } else { select_all };
            next.then(|| id.clone())
        })
        .collect()
}
