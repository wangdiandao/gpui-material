//! Material 3 Expressive data-view components (`DataTable`, `Tree`, and `VirtualList`).
//!
//! Enable the optional `data-views` feature on `gpui-material` or `gpui-material-extras`
//! to use these components without pulling in heavier component groups.

mod table;
mod tree;
mod virtual_list;

pub use table::{
    ColumnAlignment, DataTable, DataTableCell, DataTableColors, DataTableColumn, DataTableRow,
    SortDirection,
};
pub use tree::{Tree, TreeColors, TreeEvent, TreeNode, TreeRowInfo, TreeState};
pub use virtual_list::{
    VirtualList, VirtualListColors, VirtualListScrollHandle, VirtualListVariant,
};

pub(crate) fn interactive_scrollbar(
    id: impl Into<gpui::ElementId>,
    axis: impl Into<gpui_material_components::ScrollbarAxis>,
    handle: &(impl gpui_material_components::ScrollbarHandle + Clone),
    style: Option<gpui_material_components::DisplayScrollbarStyle>,
    fade: Option<gpui_material_components::DisplayScrollbarFade>,
) -> gpui_material_components::Scrollbar {
    let mut scrollbar = gpui_material_components::Scrollbar::new(id, axis, handle);
    if let Some(style) = style {
        let mut colors = gpui_material_components::ScrollbarColors::default();
        if let Some(thumb) = style.thumb_color {
            colors.thumb = Some(thumb);
        }
        if let Some(track) = style.track_color {
            colors.track = Some(track);
        }
        scrollbar = scrollbar
            .colors(colors)
            .style(gpui_material_components::ScrollbarStyle {
                track_width: (style.thickness + gpui::px(8.)).max(gpui::px(12.)),
                thumb_width: style.thickness,
                thumb_active_width: style.thickness.max(gpui::px(8.)),
                thumb_inset: style.cross_axis_track_inset,
                thumb_min_length: style.thumb_min_length,
                ..gpui_material_components::ScrollbarStyle::default()
            });
    }
    if let Some(fade) = fade {
        scrollbar = scrollbar.mode(if fade.enabled {
            gpui_material_components::ScrollbarMode::Scrolling
        } else {
            gpui_material_components::ScrollbarMode::Always
        });
    }
    scrollbar
}
