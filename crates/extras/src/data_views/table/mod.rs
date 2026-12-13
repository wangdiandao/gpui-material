mod colors;
mod render;
mod types;

pub use colors::DataTableColors;
pub use types::{
    ColumnAlignment, DataTable, DataTableCell, DataTableColumn, DataTableRow, SortDirection,
};

#[cfg(test)]
mod tests {
    use gpui::{SharedString, px};
    use gpui_material_components::{Checkbox, CheckboxState};
    use gpui_material_theme::Density;

    use super::{
        DataTableColumn, SortDirection,
        types::{
            clamp_column_width, compute_body_viewport_height, next_multi_selection_for_select_all,
            next_multi_selection_for_toggle, table_header_height, table_row_height,
        },
    };

    #[test]
    fn sort_direction_cycles_and_toggles() {
        assert_eq!(SortDirection::next_from(None), SortDirection::Ascending);
        assert_eq!(
            SortDirection::next_from(Some(SortDirection::Ascending)),
            SortDirection::Descending
        );
        assert_eq!(
            SortDirection::next_from(Some(SortDirection::Descending)),
            SortDirection::Ascending
        );
        assert_eq!(
            SortDirection::Ascending.toggled(),
            SortDirection::Descending
        );
        assert_eq!(
            SortDirection::Descending.toggled(),
            SortDirection::Ascending
        );
    }

    #[test]
    fn density_scales_table_heights_and_respects_overrides() {
        let compact = table_row_height(Density::Compact, None);
        let standard = table_row_height(Density::Standard, None);
        let comfortable = table_row_height(Density::Comfortable, None);
        assert!(compact < standard);
        assert!(standard < comfortable);
        assert_eq!(table_row_height(Density::Compact, Some(px(64.))), px(64.));
        assert_eq!(
            table_header_height(Density::Standard, Some(px(40.))),
            px(40.)
        );
    }

    #[test]
    fn column_sanitizes_invalid_dimensions_and_sort_direction_implies_sortable() {
        let col = DataTableColumn::new("name", "Name")
            .width(px(-10.))
            .min_width(px(f32::NAN))
            .max_width(px(0.))
            .weight(-2.0)
            .sort_direction(Some(SortDirection::Ascending));
        assert_eq!(col.width_px(), None);
        assert_eq!(col.min_width_px(), None);
        assert_eq!(col.max_width_px(), None);
        assert_eq!(col.weight_value(), 1.0);
        assert!(col.is_sortable());
        assert_eq!(col.current_sort_direction(), Some(SortDirection::Ascending));
    }

    #[test]
    fn column_resize_clamping_respects_min_max_and_defaults() {
        // Default minimum width (48px) applies when min_width is None.
        assert_eq!(clamp_column_width(px(20.), None, None), px(48.));
        assert_eq!(clamp_column_width(px(140.), None, None), px(140.));

        // Explicit min_width and max_width clamp both ends.
        assert_eq!(
            clamp_column_width(px(50.), Some(px(80.)), Some(px(240.))),
            px(80.)
        );
        assert_eq!(
            clamp_column_width(px(320.), Some(px(80.)), Some(px(240.))),
            px(240.)
        );
        // Non-finite input falls back to the minimum bound.
        assert_eq!(
            clamp_column_width(px(f32::NAN), Some(px(90.)), Some(px(240.))),
            px(90.)
        );
    }

    #[test]
    fn bounded_body_viewport_height_computes_sticky_scroll_bounds() {
        // Unbounded table returns None.
        assert_eq!(compute_body_viewport_height(10, px(48.), None, None), None);
        // Fixed body_height uses exact height unless capped by max_body_height.
        assert_eq!(
            compute_body_viewport_height(10, px(48.), Some(px(200.)), None),
            Some(px(200.))
        );
        assert_eq!(
            compute_body_viewport_height(10, px(48.), Some(px(260.)), Some(px(180.))),
            Some(px(180.))
        );
        // max_body_height shrinks to content height when rows fit, caps when overflowing.
        assert_eq!(
            compute_body_viewport_height(2, px(48.), None, Some(px(200.))),
            Some(px(96.))
        );
        assert_eq!(
            compute_body_viewport_height(20, px(48.), None, Some(px(200.))),
            Some(px(200.))
        );
    }

    #[test]
    fn multi_select_helpers_and_aggregate_header_state() {
        let rows: Vec<(SharedString, bool, bool)> = vec![
            ("r1".into(), true, false),
            ("r2".into(), false, true), // disabled
            ("r3".into(), false, false),
        ];

        // Partial selection of enabled rows aggregates to Indeterminate.
        let agg = Checkbox::aggregate(
            rows.iter()
                .filter(|(_, _, disabled)| !disabled)
                .map(|(_, selected, _)| CheckboxState::from(*selected)),
        );
        assert_eq!(agg, CheckboxState::Indeterminate);

        // Selecting all selects enabled rows only, skipping disabled rows.
        let all = next_multi_selection_for_select_all(&rows, true);
        assert_eq!(
            all,
            vec![SharedString::from("r1"), SharedString::from("r3")]
        );

        // Deselecting all clears enabled rows.
        let none = next_multi_selection_for_select_all(&rows, false);
        assert!(none.is_empty());

        // Toggling r3 on keeps r1 and adds r3.
        let both = next_multi_selection_for_toggle(&rows, "r3", true);
        assert_eq!(
            both,
            vec![SharedString::from("r1"), SharedString::from("r3")]
        );

        // Toggling r1 off leaves empty selection.
        let cleared = next_multi_selection_for_toggle(&rows, "r1", false);
        assert!(cleared.is_empty());
    }
}
