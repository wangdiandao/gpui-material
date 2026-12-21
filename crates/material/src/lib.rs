//! Material 3 Expressive controls and theme for GPUI applications.
//!
//! Call [`init`] with the initial [`MaterialTheme`] before opening windows.
//! Compose controls with GPUI elements and keep controlled selection and
//! command outcomes in the application. Sliders use a retained `SliderState` entity.
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

#[cfg(any(feature = "feedback", feature = "inputs"))]
pub use gpui_material_components::MenuSurfaceStyle;
#[cfg(feature = "navigation")]
pub use gpui_material_components::{
    AdaptiveNavigation, AdaptiveNavigationInfo, AdaptiveNavigationState, AdaptiveNavigationType,
    AdaptiveNavigationVisibility, AdaptivePane, AdaptivePaneLayout, AdaptivePaneState, AppBar,
    AppBarAlignment, AppBarColors, AppBarColumn, AppBarItem, AppBarMenuState, AppBarRow,
    AppBarScrollBehavior, AppBarScrollState, AppBarVariant, BottomAppBar, BottomAppBarColors,
    BreadcrumbItem, Breadcrumbs, BreadcrumbsColors, BreadcrumbsWidth, Feed, ListDetail,
    ListDetailPane, NavigationBar, NavigationBarArrangement, NavigationBarColors,
    NavigationBarLayout, NavigationDrawer, NavigationDrawerColors, NavigationDrawerEntry,
    NavigationDrawerMode, NavigationDrawerSection, NavigationItem, NavigationItemColors,
    NavigationItemIconPosition, NavigationItems, NavigationRail, NavigationRailArrangement,
    NavigationRailColors, NavigationRailShapes, NavigationRailState, PaneAdaptStrategy,
    PaneBackBehavior, PaneDestination, PaneExpansionAnchor, PaneLayoutDirective, PaneLayoutValue,
    PaneOverlayAlignment, PanePlacement, PaneRole, PaneSeparator, RailModalOptions, RailMode,
    Scaffold, ScaffoldContentLayout, ScaffoldFabPosition, StepItem, StepStatus, Stepper,
    StepperColors, StepperOrientation, SupportingPane, TabIndicatorLayout, TabIndicatorStyle,
    TabIndicatorWidth, TabVariant, Tabs, TabsColors, TabsWidth,
};
#[cfg(feature = "display")]
pub use gpui_material_components::{
    Avatar, AvatarColors, AvatarGroup, AvatarShape, AvatarSize, Badge, ControlSize,
    DisplayScrollbar, DisplayScrollbarFade, DisplayScrollbarStyle, Divider, EmptyView, Icon,
    IconName, MaterialElementExt, MaterialShapeView, Scrollbar, ScrollbarAxis, ScrollbarColors,
    ScrollbarHandle, ScrollbarMode, ScrollbarPlacement, ScrollbarStyle, SemanticTone, Skeleton,
    SkeletonColors, Text,
};
#[cfg(feature = "feedback")]
pub use gpui_material_components::{
    Banner, BannerColors, BottomSheetState, BottomSheetThresholds, BottomSheetValue,
    CircularProgress, Dialog, DialogAction, DialogCloseReason, DialogColors, DialogProperties,
    DialogState, DialogVariant, Label, LinearProgress, LoadingIndicator, LoadingIndicatorShape,
    LoadingIndicatorShapes, Menu, MenuColor, MenuItem, MenuItemStyle, Popover, PopoverAction,
    PopoverState, ProgressCap, ProgressShape, ProgressStop, ProgressStroke, PullToRefresh,
    PullToRefreshProgress, PullToRefreshState, Sheet, SheetClose, SheetColors, SheetEdge,
    SheetMode, SheetPlacement, Snackbar, SnackbarColors, SnackbarHost, SnackbarId, SnackbarParts,
    SnackbarResult, Tooltip, TooltipCaret, TooltipColors, TooltipPlacement, TooltipPositioner,
    TooltipState,
};
#[cfg(feature = "actions")]
pub use gpui_material_components::{
    Button, ButtonColors, ButtonLoadingStyle, ButtonShape, ButtonVariant, ExtendedFab, Fab,
    FabAlignment, FabColor, FabSize, FabVisibilityAnimation, FloatingAction, IconButton,
    IconButtonVariant, IconButtonWidth, IconToggleButton, ToggleButton, ToggleButtonVariant,
};
#[cfg(feature = "surfaces")]
pub use gpui_material_components::{
    Card, CardColors, CardVariant, DropTarget, DropTargetColors, List, ListItem, ListItemAlignment,
    ListItemColors, ListItemShapes, ListItemStateColors, ListSection, ListSectionItem, ListVariant,
    SplitAxis, SplitPane, SplitPaneState, SwipeToDismiss, SwipeToDismissState, SwipeToDismissValue,
};
#[cfg(feature = "selection")]
pub use gpui_material_components::{
    Checkbox, CheckboxColors, CheckboxState, CheckboxStateColors, Chip, ChipColors, ChipGroup,
    ChipGroupItem, ChipGroupSelection, ChipGroupWidth, ChipStateColors, ChipVariant, Radio,
    RadioColors, RadioGroup, RangeThumb, Slider, SliderColors, SliderEvent, SliderKind,
    SliderMarker, SliderState, SliderThumbStyle, SliderTrackStyle, SliderValue, Switch,
    SwitchColors, SwitchStateColors,
};
#[cfg(feature = "settings-tiles")]
pub use gpui_material_components::{
    CheckboxTile, ChoiceOption, ChoiceTile, RadioTile, SliderTile, SwitchTile,
};
#[cfg(any(feature = "actions", feature = "selection", feature = "surfaces"))]
pub use gpui_material_components::{ControlBorder, ControlElevations, ControlShapes};
#[cfg(any(feature = "surfaces", feature = "navigation"))]
pub use gpui_material_components::{
    DragHandleColors, DragHandleShapes, DragHandleSizes, VerticalDragHandle,
};
#[cfg(feature = "inputs")]
pub use gpui_material_components::{
    DropdownAnchor, DropdownOption, ExposedDropdown, ExposedDropdownState, TextAreaState,
    TextField, TextFieldColorOverrides, TextFieldColors, TextFieldEvent, TextFieldLabelAlignment,
    TextFieldLabelPosition, TextFieldLayout, TextFieldMaskPattern, TextFieldObfuscationMode,
    TextFieldState, TextFieldVariant,
};
#[cfg(any(feature = "expressive-groups", feature = "toolbars"))]
pub use gpui_material_extras::ContentArrangement;
#[cfg(feature = "data-views")]
pub use gpui_material_extras::data_views;
#[cfg(feature = "date-time")]
pub use gpui_material_extras::date_time;
#[cfg(feature = "window-chrome")]
pub use gpui_material_extras::window_chrome;
#[cfg(feature = "disclosure")]
pub use gpui_material_extras::{
    Accordion, AccordionColors, AccordionItem, AccordionMode, AccordionVariant, Collapsible,
    CollapsibleColors, Pagination, PaginationColors,
};
#[cfg(feature = "expressive-groups")]
pub use gpui_material_extras::{
    ButtonGroup, ButtonGroupConnectedShapes, ButtonGroupIndicatorStyle, ButtonGroupItem,
    ButtonGroupRole, ButtonGroupSelection, ButtonGroupVariant, ButtonGroupVerticalAlignment,
    ButtonGroupWidth, ButtonSegmentStyle, SplitButton,
};
#[cfg(feature = "carousel")]
pub use gpui_material_extras::{
    Carousel, CarouselAlignment, CarouselFling, CarouselFlingContext, CarouselItem,
    CarouselParallax, CarouselState, CarouselVariant,
};
#[cfg(feature = "specialized-inputs")]
pub use gpui_material_extras::{
    ColorPicker, ColorPickerColors, ColorPickerEvent, ColorPickerLabels, ColorPickerPreset,
    ColorPickerState, Combobox, ComboboxEvent, ComboboxOption, ComboboxState, NumberInput,
    NumberInputEvent, NumberInputState, NumberInputStepper, NumberStepAction, OtpInput,
    OtpInputColors, OtpInputEvent, OtpInputState, OtpInputVariant, argb_to_hsla, format_hex_argb,
    hsla_to_argb, parse_hex_argb,
};
#[cfg(feature = "command-palette")]
pub use gpui_material_extras::{
    CommandGroup, CommandItem, CommandPalette, CommandPaletteColors, CommandPaletteEvent,
    CommandPaletteState,
};
#[cfg(feature = "toolbars")]
pub use gpui_material_extras::{
    FabMenu, FabMenuAlignment, FabMenuItem, FabMenuItemColors, FabMenuTriggerAppearance,
    FabMenuTriggerStyle, Toolbar, ToolbarAction, ToolbarColor, ToolbarColors, ToolbarExitDirection,
    ToolbarFabPosition, ToolbarFling, ToolbarOrientation, ToolbarPlacement, ToolbarScrollBehavior,
    ToolbarScrollState,
};
#[cfg(feature = "window-chrome")]
pub use gpui_material_extras::{MenuBar, MenuBarMenu, MenuBarState};
#[cfg(feature = "rich-text")]
pub use gpui_material_extras::{
    RichText, RichTextSelectionFormat, RichTextState, RichTextStyle, RichTextTaskToggle,
    SelectableText, SelectableTextGroup,
};
#[cfg(feature = "search")]
pub use gpui_material_extras::{
    SearchBar, SearchEvent, SearchMotion, SearchOutcome, SearchPopupOptions, SearchRequest,
    SearchResult, SearchScrim, SearchScrollState, SearchState, SearchStyle, SearchValue,
    SearchView, SearchViewVariant, SearchWindowOptions,
};
pub use gpui_material_foundation as foundation;
#[cfg(feature = "test-support")]
pub use gpui_material_foundation::test;
pub use gpui_material_foundation::{
    ContrastPreference, InteractionSource, InteractionState, InteractionUpdate, MaterialRoot,
    PolygonMorph, ReduceMotionPreference, Scrim, Shape, ShapeFit, ShapeMorph, ShapeMorphSequence,
    ShapePolygon, Surface, SurfaceBorder, SurfaceFeedback, ThemeScope, appearance_from_window,
    contrast_preference, current_contrast, current_material_strings, current_material_theme,
    material_strings, material_theme, observe_system_appearance, observe_window_system_appearance,
    set_contrast_preference, set_material_strings, set_material_theme,
    set_reduce_motion_preference, set_window_material_theme, sync_system_contrast,
    sync_system_reduce_motion, system_appearance, system_contrast, window_material_theme,
};
pub use gpui_material_theme as theme;
pub use gpui_material_theme::{
    AppearanceMode, LogicalEdges, MaterialShape, MaterialStrings, MaterialTheme,
};

/// Installs the application [`MaterialTheme`], initializes [`MaterialRoot`], and
/// registers component keybindings when component features are enabled.
///
/// Call once per application before opening windows.
pub fn init(theme: MaterialTheme, cx: &mut gpui::App) {
    MaterialRoot::init(theme, cx);
    #[cfg(feature = "display")]
    gpui_material_components::init_components(cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_exports_init_window_theme_and_logical_edges() {
        type BuildEmptyView =
            fn(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<gpui::EmptyView>;
        let _init: fn(MaterialTheme, &mut gpui::App) = init;
        let _open_window: fn(
            gpui::WindowOptions,
            &mut gpui::App,
            BuildEmptyView,
        ) -> gpui::Task<gpui::Result<gpui::AnyWindowHandle>> =
            MaterialRoot::open_window::<gpui::EmptyView>;
        let _get_window_theme: for<'a, 'b> fn(
            &'b gpui::Window,
            &'a gpui::App,
        ) -> &'a MaterialTheme = window_material_theme;
        let _set_window_theme: fn(Option<MaterialTheme>, &mut gpui::Window, &mut gpui::App) =
            set_window_material_theme;
        let _map_appearance: fn(gpui::WindowAppearance) -> theme::Appearance =
            appearance_from_window;
        let _system_appearance: fn(&gpui::App) -> theme::Appearance = system_appearance;
        let _sync_reduce_motion: fn(&mut gpui::App) = sync_system_reduce_motion;
        let _set_reduce_motion: fn(ReduceMotionPreference, &mut gpui::App) =
            set_reduce_motion_preference;
        let _system_contrast: fn() -> theme::ContrastLevel = system_contrast;
        let _contrast_pref: fn(&gpui::App) -> ContrastPreference = contrast_preference;
        let _current_contrast: fn(&gpui::App) -> theme::ContrastLevel = current_contrast;
        let _set_contrast: fn(ContrastPreference, &mut gpui::App) = set_contrast_preference;
        let _sync_contrast: fn(&mut gpui::App) -> theme::ContrastLevel = sync_system_contrast;
        let _get_strings: fn(&gpui::App) -> &MaterialStrings = material_strings;
        let _set_strings: fn(MaterialStrings, &mut gpui::App) = set_material_strings;
        assert_eq!(MaterialStrings::default().dismiss.as_ref(), "Dismiss");
        assert_eq!(
            AppearanceMode::System.resolve(theme::Appearance::Dark),
            theme::Appearance::Dark
        );
        let edges = LogicalEdges::symmetric(16.0, 8.0);
        assert_eq!(edges.start, 16.0);
        assert_eq!(edges.top, 8.0);
    }
}
