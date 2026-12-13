use std::sync::{Arc, LazyLock};

/// Pure-value table of built-in default labels and accessibility copy.
///
/// Uses shared [`Arc<str>`] storage (matching [`crate::FontFamilies`]) so cloning
/// and scoping strings across subtrees does not allocate on the heap.
///
/// All fields default to the library's English labels so existing applications
/// behave unchanged until they install custom strings via
/// `set_material_strings` or `ThemeScope::strings`. Explicit per-component label
/// setters always take precedence over `MaterialStrings`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialStrings {
    /// Generic dismiss label (defaults to `"Dismiss"`, e.g. `Banner`).
    pub dismiss: Arc<str>,
    /// Accessible label for dismissing a notification message (defaults to `"Dismiss message"`, e.g. `Snackbar`).
    pub dismiss_message: Arc<str>,
    /// Accessible label for clicking a modal backdrop scrim (defaults to `"Dismiss overlay"`, e.g. `Scrim`).
    pub dismiss_overlay: Arc<str>,
    /// Generic close label (defaults to `"Close"`, e.g. `Sheet`, `CaptionButtons`).
    pub close: Arc<str>,
    /// Accessible label for closing floating action menus (defaults to `"Close actions"`, e.g. `FabMenu`).
    pub close_actions: Arc<str>,
    /// Accessible label for closing search views (defaults to `"Close search"`, e.g. `SearchView`).
    pub close_search: Arc<str>,
    /// Generic cancellation label (defaults to `"Cancel"`, e.g. `Dialog`).
    pub cancel: Arc<str>,
    /// Generic confirmation label (defaults to `"OK"`, e.g. `DatePickerDialog`, `TimePickerDialog`).
    pub confirm: Arc<str>,
    /// Accessible label for clearing a text input (defaults to `"Clear"`, e.g. `TextField`).
    pub clear: Arc<str>,
    /// Accessible label for revealing masked password text (defaults to `"Show password"`, e.g. `TextField`).
    pub show_password: Arc<str>,
    /// Accessible label for hiding revealed password text (defaults to `"Hide password"`, e.g. `TextField`).
    pub hide_password: Arc<str>,
    /// Accessible label for opening dropdown options (defaults to `"Open options"`, e.g. `ExposedDropdown`).
    pub open_options: Arc<str>,
    /// Accessible label for closing dropdown options (defaults to `"Close options"`, e.g. `ExposedDropdown`).
    pub close_options: Arc<str>,
    /// Empty-state message when a filterable dropdown has no matches (defaults to `"No matching options"`, e.g. `ExposedDropdown`).
    pub no_matching_options: Arc<str>,
    /// Accessible label for overflow menu triggers (defaults to `"More actions"`, e.g. `AppBarRow`, `AppBarColumn`, `ButtonGroup`, `Toolbar`).
    pub more_actions: Arc<str>,
    /// Accessible label for app bar action strips (defaults to `"App bar actions"`, e.g. `AppBarRow`, `AppBarColumn`).
    pub app_bar_actions: Arc<str>,
    /// Accessible label for bottom app bar landmarks (defaults to `"Bottom app bar"`, e.g. `BottomAppBar`).
    pub bottom_app_bar: Arc<str>,
    /// Accessible label for breadcrumb navigation landmarks (defaults to `"Breadcrumb"`, e.g. `Breadcrumbs`).
    pub breadcrumb: Arc<str>,
    /// Accessible label for collapsed breadcrumb overflow triggers (defaults to `"More breadcrumbs"`, e.g. `Breadcrumbs`).
    pub more_breadcrumbs: Arc<str>,
    /// Default navigation landmark and modal sheet title (defaults to `"Navigation"`, e.g. `NavigationRail`).
    pub navigation: Arc<str>,
    /// Accessible label for stepper containers (defaults to `"Steps"`, e.g. `Stepper`).
    pub steps: Arc<str>,
    /// Label for refresh actions and loading indicators (defaults to `"Refresh"`, e.g. `PullToRefresh`).
    pub refresh: Arc<str>,
    /// Accessible label for bottom sheet resize drag handles (defaults to `"Resize bottom sheet"`, e.g. `Sheet`).
    pub resize_bottom_sheet: Arc<str>,
    /// Label for expanding a collapsible bottom sheet (defaults to `"Expand"`, e.g. `Sheet`).
    pub expand: Arc<str>,
    /// Label for collapsing an expanded bottom sheet (defaults to `"Collapse"`, e.g. `Sheet`).
    pub collapse: Arc<str>,
    /// Default accessible label for drop targets (defaults to `"Drop target"`, e.g. `DropTarget`).
    pub drop_target: Arc<str>,
    /// Default prompt heading for drop targets (defaults to `"Drop files here"`, e.g. `DropTarget`).
    pub drop_files_here: Arc<str>,
    /// Default loading status label for search views (defaults to `"Searching"`, e.g. `SearchView`).
    pub searching: Arc<str>,
    /// Default empty-result label for search views (defaults to `"No results"`, e.g. `SearchView`).
    pub no_results: Arc<str>,
    /// Default idle prompt for search views (defaults to `"Enter a search term"`, e.g. `SearchView`).
    pub search_prompt: Arc<str>,
    /// Accessible label for window minimize caption buttons (defaults to `"Minimize"`, e.g. `CaptionButtons`).
    pub minimize: Arc<str>,
    /// Accessible label for window maximize caption buttons (defaults to `"Maximize"`, e.g. `CaptionButtons`).
    pub maximize: Arc<str>,
    /// Accessible label for window restore caption buttons (defaults to `"Restore"`, e.g. `CaptionButtons`).
    pub restore: Arc<str>,
    /// Accessibility suffix appended to a dropdown's label for its options listbox (defaults to `"options"`, e.g. `ExposedDropdown`).
    pub options: Arc<str>,
    /// Accessibility suffix marking the current page in navigation controls (defaults to `"current page"`, e.g. `Breadcrumbs`, `Pagination`).
    pub current_page: Arc<str>,
    /// Accessibility status suffix for an upcoming step (defaults to `"upcoming"`, e.g. `Stepper`).
    pub step_upcoming: Arc<str>,
    /// Accessibility status suffix for the active step (defaults to `"current"`, e.g. `Stepper`).
    pub step_current: Arc<str>,
    /// Accessibility status suffix for a completed step (defaults to `"completed"`, e.g. `Stepper`).
    pub step_completed: Arc<str>,
    /// Accessibility status suffix for a step in an error state (defaults to `"error"`, e.g. `Stepper`).
    pub step_error: Arc<str>,
    /// Accessibility status suffix for a disabled step (defaults to `"disabled"`, e.g. `Stepper`).
    pub step_disabled: Arc<str>,
    /// Default `Role::Navigation` landmark label for pagination bars (defaults to `"Pagination"`, e.g. `Pagination`).
    pub pagination: Arc<str>,
    /// Default accessible label for previous-page buttons (defaults to `"Previous page"`, e.g. `Pagination`).
    pub previous_page: Arc<str>,
    /// Default accessible label for next-page buttons (defaults to `"Next page"`, e.g. `Pagination`).
    pub next_page: Arc<str>,
    /// Prefix used for page button accessible names (defaults to `"Page"`, e.g. `Pagination`).
    pub page: Arc<str>,
    /// Default accessible label for decrement stepper buttons (defaults to `"Decrease"`, e.g. `NumberInput`).
    pub decrease: Arc<str>,
    /// Default accessible label for increment stepper buttons (defaults to `"Increase"`, e.g. `NumberInput`).
    pub increase: Arc<str>,
    /// Placeholder hex readout when no color is selected (defaults to `"No color"`, e.g. `ColorPicker`).
    pub no_color: Arc<str>,
    /// Default trigger prompt when no color is selected (defaults to `"Select color"`, e.g. `ColorPicker`).
    pub select_color: Arc<str>,
    /// Accessible label for color preset swatch groups (defaults to `"Color presets"`, e.g. `ColorPicker`).
    pub color_presets: Arc<str>,
    /// Label for the hue channel slider (defaults to `"Hue"`, e.g. `ColorPicker`).
    pub hue: Arc<str>,
    /// Label for the saturation channel slider (defaults to `"Saturation"`, e.g. `ColorPicker`).
    pub saturation: Arc<str>,
    /// Label for the lightness channel slider (defaults to `"Lightness"`, e.g. `ColorPicker`).
    pub lightness: Arc<str>,
    /// Label for the alpha channel slider (defaults to `"Alpha"`, e.g. `ColorPicker`).
    pub alpha: Arc<str>,
    /// Label for the hexadecimal color text field (defaults to `"Hex"`, e.g. `ColorPicker`).
    pub hex: Arc<str>,
    /// Button label for paging to earlier years in a calendar (defaults to `"Earlier years"`, e.g. `DatePicker`).
    pub earlier_years: Arc<str>,
    /// Button label for returning from the year list to the month grid (defaults to `"Show month"`, e.g. `DatePicker`).
    pub show_month: Arc<str>,
    /// Button label for paging to later years in a calendar (defaults to `"Later years"`, e.g. `DatePicker`).
    pub later_years: Arc<str>,
    /// Accessible label for navigating to the previous month (defaults to `"Previous month"`, e.g. `DatePicker`).
    pub previous_month: Arc<str>,
    /// Accessible label for navigating to the next month (defaults to `"Next month"`, e.g. `DatePicker`).
    pub next_month: Arc<str>,
    /// Prefix for the month/year toggle button accessible name (defaults to `"Choose year"`, e.g. `DatePicker`).
    pub choose_year: Arc<str>,
    /// Accessible description for today's date cell (defaults to `"Today"`, e.g. `DatePicker`).
    pub today: Arc<str>,
    /// Button label to switch from date text input to calendar mode (defaults to `"Show calendar"`, e.g. `DatePicker`).
    pub show_calendar: Arc<str>,
    /// Button label to switch from calendar mode to date text input (defaults to `"Enter date"`, e.g. `DatePicker`).
    pub enter_date: Arc<str>,
    /// Accessible label for the docked date picker's trailing calendar button (defaults to `"Open calendar"`, e.g. `DatePicker`).
    pub open_calendar: Arc<str>,
    /// Label for the start-date input field in range mode (defaults to `"Start date"`, e.g. `DatePicker`).
    pub start_date: Arc<str>,
    /// Label for the end-date input field in range mode (defaults to `"End date"`, e.g. `DatePicker`).
    pub end_date: Arc<str>,
    /// Label for the single-date input field (defaults to `"Date"`, e.g. `DatePicker`).
    pub date: Arc<str>,
    /// Validation message shown when confirming an empty date selection (defaults to `"Select a date before confirming"`, e.g. `DatePicker`).
    pub select_date_before_confirming: Arc<str>,
    /// Validation message shown when typed date text cannot be parsed (defaults to `"Enter a valid date"`, e.g. `DatePicker`).
    pub invalid_date: Arc<str>,
    /// Validation message shown when a chosen date is outside bounds or disabled (defaults to `"Choose an available date"`, e.g. `DatePicker`).
    pub disabled_date: Arc<str>,
    /// Validation message shown when a range end date precedes the start date (defaults to `"End date must be on or after start date"`, e.g. `DatePicker`).
    pub invalid_date_range: Arc<str>,
    /// Empty selection headline for single-date pickers (defaults to `"No date selected"`, e.g. `DatePicker`).
    pub no_date_selected: Arc<str>,
    /// Empty selection headline for date-range pickers (defaults to `"No date range selected"`, e.g. `DatePicker`).
    pub no_date_range_selected: Arc<str>,
    /// Button label to switch a time picker to clock dial mode (defaults to `"Show clock"`, e.g. `TimePickerDialog`).
    pub show_clock: Arc<str>,
    /// Button label to switch a time picker to text input mode (defaults to `"Enter time"`, e.g. `TimePickerDialog`).
    pub enter_time: Arc<str>,
    /// Button label to switch a time picker to scroll-wheel mode (defaults to `"Show scroll wheels"`, e.g. `TimePickerDialog`).
    pub show_scroll_wheels: Arc<str>,
    /// Default accessible label for command palette dialogs (defaults to `"Command palette"`, e.g. `CommandPalette`).
    pub command_palette: Arc<str>,
    /// Ante meridiem period label for 12-hour time pickers (defaults to `"AM"`, e.g. `TimePicker`).
    pub am: Arc<str>,
    /// Post meridiem period label for 12-hour time pickers (defaults to `"PM"`, e.g. `TimePicker`).
    pub pm: Arc<str>,
    /// Label for the hour input field in time pickers (defaults to `"Hour"`, e.g. `TimePicker`).
    pub hour: Arc<str>,
    /// Label for the minute input field in time pickers (defaults to `"Minute"`, e.g. `TimePicker`).
    pub minute: Arc<str>,
    /// Separator displayed between hour and minute fields (defaults to `":"`, e.g. `TimePicker`).
    pub time_separator: Arc<str>,
    /// Validation message shown when typed time text cannot be parsed (defaults to `"Enter a valid time"`, e.g. `TimePicker`).
    pub invalid_time: Arc<str>,
    /// Accessible status label for ascending column sort order (defaults to `"Sorted ascending"`, e.g. `DataTable`).
    pub sort_ascending: Arc<str>,
    /// Accessible status label for descending column sort order (defaults to `"Sorted descending"`, e.g. `DataTable`).
    pub sort_descending: Arc<str>,
}

impl MaterialStrings {
    /// Sets [`Self::dismiss`].
    pub fn dismiss(mut self, value: impl Into<Arc<str>>) -> Self {
        self.dismiss = value.into();
        self
    }

    /// Sets [`Self::dismiss_message`].
    pub fn dismiss_message(mut self, value: impl Into<Arc<str>>) -> Self {
        self.dismiss_message = value.into();
        self
    }

    /// Sets [`Self::dismiss_overlay`].
    pub fn dismiss_overlay(mut self, value: impl Into<Arc<str>>) -> Self {
        self.dismiss_overlay = value.into();
        self
    }

    /// Sets [`Self::close`].
    pub fn close(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close = value.into();
        self
    }

    /// Sets [`Self::close_actions`].
    pub fn close_actions(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close_actions = value.into();
        self
    }

    /// Sets [`Self::close_search`].
    pub fn close_search(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close_search = value.into();
        self
    }

    /// Sets [`Self::cancel`].
    pub fn cancel(mut self, value: impl Into<Arc<str>>) -> Self {
        self.cancel = value.into();
        self
    }

    /// Sets [`Self::confirm`].
    pub fn confirm(mut self, value: impl Into<Arc<str>>) -> Self {
        self.confirm = value.into();
        self
    }

    /// Sets [`Self::clear`].
    pub fn clear(mut self, value: impl Into<Arc<str>>) -> Self {
        self.clear = value.into();
        self
    }

    /// Sets [`Self::show_password`].
    pub fn show_password(mut self, value: impl Into<Arc<str>>) -> Self {
        self.show_password = value.into();
        self
    }

    /// Sets [`Self::hide_password`].
    pub fn hide_password(mut self, value: impl Into<Arc<str>>) -> Self {
        self.hide_password = value.into();
        self
    }

    /// Sets [`Self::open_options`].
    pub fn open_options(mut self, value: impl Into<Arc<str>>) -> Self {
        self.open_options = value.into();
        self
    }

    /// Sets [`Self::close_options`].
    pub fn close_options(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close_options = value.into();
        self
    }

    /// Sets [`Self::no_matching_options`].
    pub fn no_matching_options(mut self, value: impl Into<Arc<str>>) -> Self {
        self.no_matching_options = value.into();
        self
    }

    /// Sets [`Self::more_actions`].
    pub fn more_actions(mut self, value: impl Into<Arc<str>>) -> Self {
        self.more_actions = value.into();
        self
    }

    /// Sets [`Self::app_bar_actions`].
    pub fn app_bar_actions(mut self, value: impl Into<Arc<str>>) -> Self {
        self.app_bar_actions = value.into();
        self
    }

    /// Sets [`Self::bottom_app_bar`].
    pub fn bottom_app_bar(mut self, value: impl Into<Arc<str>>) -> Self {
        self.bottom_app_bar = value.into();
        self
    }

    /// Sets [`Self::breadcrumb`].
    pub fn breadcrumb(mut self, value: impl Into<Arc<str>>) -> Self {
        self.breadcrumb = value.into();
        self
    }

    /// Sets [`Self::more_breadcrumbs`].
    pub fn more_breadcrumbs(mut self, value: impl Into<Arc<str>>) -> Self {
        self.more_breadcrumbs = value.into();
        self
    }

    /// Sets [`Self::navigation`].
    pub fn navigation(mut self, value: impl Into<Arc<str>>) -> Self {
        self.navigation = value.into();
        self
    }

    /// Sets [`Self::steps`].
    pub fn steps(mut self, value: impl Into<Arc<str>>) -> Self {
        self.steps = value.into();
        self
    }

    /// Sets [`Self::refresh`].
    pub fn refresh(mut self, value: impl Into<Arc<str>>) -> Self {
        self.refresh = value.into();
        self
    }

    /// Sets [`Self::resize_bottom_sheet`].
    pub fn resize_bottom_sheet(mut self, value: impl Into<Arc<str>>) -> Self {
        self.resize_bottom_sheet = value.into();
        self
    }

    /// Sets [`Self::expand`].
    pub fn expand(mut self, value: impl Into<Arc<str>>) -> Self {
        self.expand = value.into();
        self
    }

    /// Sets [`Self::collapse`].
    pub fn collapse(mut self, value: impl Into<Arc<str>>) -> Self {
        self.collapse = value.into();
        self
    }

    /// Sets [`Self::drop_target`].
    pub fn drop_target(mut self, value: impl Into<Arc<str>>) -> Self {
        self.drop_target = value.into();
        self
    }

    /// Sets [`Self::drop_files_here`].
    pub fn drop_files_here(mut self, value: impl Into<Arc<str>>) -> Self {
        self.drop_files_here = value.into();
        self
    }

    /// Sets [`Self::searching`].
    pub fn searching(mut self, value: impl Into<Arc<str>>) -> Self {
        self.searching = value.into();
        self
    }

    /// Sets [`Self::no_results`].
    pub fn no_results(mut self, value: impl Into<Arc<str>>) -> Self {
        self.no_results = value.into();
        self
    }

    /// Sets [`Self::search_prompt`].
    pub fn search_prompt(mut self, value: impl Into<Arc<str>>) -> Self {
        self.search_prompt = value.into();
        self
    }

    /// Sets [`Self::minimize`].
    pub fn minimize(mut self, value: impl Into<Arc<str>>) -> Self {
        self.minimize = value.into();
        self
    }

    /// Sets [`Self::maximize`].
    pub fn maximize(mut self, value: impl Into<Arc<str>>) -> Self {
        self.maximize = value.into();
        self
    }

    /// Sets [`Self::restore`].
    pub fn restore(mut self, value: impl Into<Arc<str>>) -> Self {
        self.restore = value.into();
        self
    }

    /// Sets [`Self::options`].
    pub fn options(mut self, value: impl Into<Arc<str>>) -> Self {
        self.options = value.into();
        self
    }

    /// Sets [`Self::current_page`].
    pub fn current_page(mut self, value: impl Into<Arc<str>>) -> Self {
        self.current_page = value.into();
        self
    }

    /// Sets [`Self::step_upcoming`].
    pub fn step_upcoming(mut self, value: impl Into<Arc<str>>) -> Self {
        self.step_upcoming = value.into();
        self
    }

    /// Sets [`Self::step_current`].
    pub fn step_current(mut self, value: impl Into<Arc<str>>) -> Self {
        self.step_current = value.into();
        self
    }

    /// Sets [`Self::step_completed`].
    pub fn step_completed(mut self, value: impl Into<Arc<str>>) -> Self {
        self.step_completed = value.into();
        self
    }

    /// Sets [`Self::step_error`].
    pub fn step_error(mut self, value: impl Into<Arc<str>>) -> Self {
        self.step_error = value.into();
        self
    }

    /// Sets [`Self::step_disabled`].
    pub fn step_disabled(mut self, value: impl Into<Arc<str>>) -> Self {
        self.step_disabled = value.into();
        self
    }

    /// Sets [`Self::pagination`].
    pub fn pagination(mut self, value: impl Into<Arc<str>>) -> Self {
        self.pagination = value.into();
        self
    }

    /// Sets [`Self::previous_page`].
    pub fn previous_page(mut self, value: impl Into<Arc<str>>) -> Self {
        self.previous_page = value.into();
        self
    }

    /// Sets [`Self::next_page`].
    pub fn next_page(mut self, value: impl Into<Arc<str>>) -> Self {
        self.next_page = value.into();
        self
    }

    /// Sets [`Self::page`].
    pub fn page(mut self, value: impl Into<Arc<str>>) -> Self {
        self.page = value.into();
        self
    }

    /// Sets [`Self::decrease`].
    pub fn decrease(mut self, value: impl Into<Arc<str>>) -> Self {
        self.decrease = value.into();
        self
    }

    /// Sets [`Self::increase`].
    pub fn increase(mut self, value: impl Into<Arc<str>>) -> Self {
        self.increase = value.into();
        self
    }

    /// Sets [`Self::no_color`].
    pub fn no_color(mut self, value: impl Into<Arc<str>>) -> Self {
        self.no_color = value.into();
        self
    }

    /// Sets [`Self::select_color`].
    pub fn select_color(mut self, value: impl Into<Arc<str>>) -> Self {
        self.select_color = value.into();
        self
    }

    /// Sets [`Self::color_presets`].
    pub fn color_presets(mut self, value: impl Into<Arc<str>>) -> Self {
        self.color_presets = value.into();
        self
    }

    /// Sets [`Self::hue`].
    pub fn hue(mut self, value: impl Into<Arc<str>>) -> Self {
        self.hue = value.into();
        self
    }

    /// Sets [`Self::saturation`].
    pub fn saturation(mut self, value: impl Into<Arc<str>>) -> Self {
        self.saturation = value.into();
        self
    }

    /// Sets [`Self::lightness`].
    pub fn lightness(mut self, value: impl Into<Arc<str>>) -> Self {
        self.lightness = value.into();
        self
    }

    /// Sets [`Self::alpha`].
    pub fn alpha(mut self, value: impl Into<Arc<str>>) -> Self {
        self.alpha = value.into();
        self
    }

    /// Sets [`Self::hex`].
    pub fn hex(mut self, value: impl Into<Arc<str>>) -> Self {
        self.hex = value.into();
        self
    }

    /// Sets [`Self::earlier_years`].
    pub fn earlier_years(mut self, value: impl Into<Arc<str>>) -> Self {
        self.earlier_years = value.into();
        self
    }

    /// Sets [`Self::show_month`].
    pub fn show_month(mut self, value: impl Into<Arc<str>>) -> Self {
        self.show_month = value.into();
        self
    }

    /// Sets [`Self::later_years`].
    pub fn later_years(mut self, value: impl Into<Arc<str>>) -> Self {
        self.later_years = value.into();
        self
    }

    /// Sets [`Self::previous_month`].
    pub fn previous_month(mut self, value: impl Into<Arc<str>>) -> Self {
        self.previous_month = value.into();
        self
    }

    /// Sets [`Self::next_month`].
    pub fn next_month(mut self, value: impl Into<Arc<str>>) -> Self {
        self.next_month = value.into();
        self
    }

    /// Sets [`Self::choose_year`].
    pub fn choose_year(mut self, value: impl Into<Arc<str>>) -> Self {
        self.choose_year = value.into();
        self
    }

    /// Sets [`Self::today`].
    pub fn today(mut self, value: impl Into<Arc<str>>) -> Self {
        self.today = value.into();
        self
    }

    /// Sets [`Self::show_calendar`].
    pub fn show_calendar(mut self, value: impl Into<Arc<str>>) -> Self {
        self.show_calendar = value.into();
        self
    }

    /// Sets [`Self::enter_date`].
    pub fn enter_date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.enter_date = value.into();
        self
    }

    /// Sets [`Self::open_calendar`].
    pub fn open_calendar(mut self, value: impl Into<Arc<str>>) -> Self {
        self.open_calendar = value.into();
        self
    }

    /// Sets [`Self::start_date`].
    pub fn start_date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.start_date = value.into();
        self
    }

    /// Sets [`Self::end_date`].
    pub fn end_date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.end_date = value.into();
        self
    }

    /// Sets [`Self::date`].
    pub fn date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.date = value.into();
        self
    }

    /// Sets [`Self::select_date_before_confirming`].
    pub fn select_date_before_confirming(mut self, value: impl Into<Arc<str>>) -> Self {
        self.select_date_before_confirming = value.into();
        self
    }

    /// Sets [`Self::invalid_date`].
    pub fn invalid_date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.invalid_date = value.into();
        self
    }

    /// Sets [`Self::disabled_date`].
    pub fn disabled_date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.disabled_date = value.into();
        self
    }

    /// Sets [`Self::invalid_date_range`].
    pub fn invalid_date_range(mut self, value: impl Into<Arc<str>>) -> Self {
        self.invalid_date_range = value.into();
        self
    }

    /// Sets [`Self::no_date_selected`].
    pub fn no_date_selected(mut self, value: impl Into<Arc<str>>) -> Self {
        self.no_date_selected = value.into();
        self
    }

    /// Sets [`Self::no_date_range_selected`].
    pub fn no_date_range_selected(mut self, value: impl Into<Arc<str>>) -> Self {
        self.no_date_range_selected = value.into();
        self
    }

    /// Sets [`Self::show_clock`].
    pub fn show_clock(mut self, value: impl Into<Arc<str>>) -> Self {
        self.show_clock = value.into();
        self
    }

    /// Sets [`Self::enter_time`].
    pub fn enter_time(mut self, value: impl Into<Arc<str>>) -> Self {
        self.enter_time = value.into();
        self
    }

    /// Sets [`Self::show_scroll_wheels`].
    pub fn show_scroll_wheels(mut self, value: impl Into<Arc<str>>) -> Self {
        self.show_scroll_wheels = value.into();
        self
    }

    /// Sets [`Self::command_palette`].
    pub fn command_palette(mut self, value: impl Into<Arc<str>>) -> Self {
        self.command_palette = value.into();
        self
    }

    /// Sets [`Self::am`].
    pub fn am(mut self, value: impl Into<Arc<str>>) -> Self {
        self.am = value.into();
        self
    }

    /// Sets [`Self::pm`].
    pub fn pm(mut self, value: impl Into<Arc<str>>) -> Self {
        self.pm = value.into();
        self
    }

    /// Sets [`Self::hour`].
    pub fn hour(mut self, value: impl Into<Arc<str>>) -> Self {
        self.hour = value.into();
        self
    }

    /// Sets [`Self::minute`].
    pub fn minute(mut self, value: impl Into<Arc<str>>) -> Self {
        self.minute = value.into();
        self
    }

    /// Sets [`Self::time_separator`].
    pub fn time_separator(mut self, value: impl Into<Arc<str>>) -> Self {
        self.time_separator = value.into();
        self
    }

    /// Sets [`Self::invalid_time`].
    pub fn invalid_time(mut self, value: impl Into<Arc<str>>) -> Self {
        self.invalid_time = value.into();
        self
    }

    /// Sets [`Self::sort_ascending`].
    pub fn sort_ascending(mut self, value: impl Into<Arc<str>>) -> Self {
        self.sort_ascending = value.into();
        self
    }

    /// Sets [`Self::sort_descending`].
    pub fn sort_descending(mut self, value: impl Into<Arc<str>>) -> Self {
        self.sort_descending = value.into();
        self
    }
}

impl Default for MaterialStrings {
    fn default() -> Self {
        static DEFAULT: LazyLock<MaterialStrings> = LazyLock::new(|| MaterialStrings {
            dismiss: Arc::from("Dismiss"),
            dismiss_message: Arc::from("Dismiss message"),
            dismiss_overlay: Arc::from("Dismiss overlay"),
            close: Arc::from("Close"),
            close_actions: Arc::from("Close actions"),
            close_search: Arc::from("Close search"),
            cancel: Arc::from("Cancel"),
            confirm: Arc::from("OK"),
            clear: Arc::from("Clear"),
            show_password: Arc::from("Show password"),
            hide_password: Arc::from("Hide password"),
            open_options: Arc::from("Open options"),
            close_options: Arc::from("Close options"),
            no_matching_options: Arc::from("No matching options"),
            more_actions: Arc::from("More actions"),
            app_bar_actions: Arc::from("App bar actions"),
            bottom_app_bar: Arc::from("Bottom app bar"),
            breadcrumb: Arc::from("Breadcrumb"),
            more_breadcrumbs: Arc::from("More breadcrumbs"),
            navigation: Arc::from("Navigation"),
            steps: Arc::from("Steps"),
            refresh: Arc::from("Refresh"),
            resize_bottom_sheet: Arc::from("Resize bottom sheet"),
            expand: Arc::from("Expand"),
            collapse: Arc::from("Collapse"),
            drop_target: Arc::from("Drop target"),
            drop_files_here: Arc::from("Drop files here"),
            searching: Arc::from("Searching"),
            no_results: Arc::from("No results"),
            search_prompt: Arc::from("Enter a search term"),
            minimize: Arc::from("Minimize"),
            maximize: Arc::from("Maximize"),
            restore: Arc::from("Restore"),
            options: Arc::from("options"),
            current_page: Arc::from("current page"),
            step_upcoming: Arc::from("upcoming"),
            step_current: Arc::from("current"),
            step_completed: Arc::from("completed"),
            step_error: Arc::from("error"),
            step_disabled: Arc::from("disabled"),
            pagination: Arc::from("Pagination"),
            previous_page: Arc::from("Previous page"),
            next_page: Arc::from("Next page"),
            page: Arc::from("Page"),
            decrease: Arc::from("Decrease"),
            increase: Arc::from("Increase"),
            no_color: Arc::from("No color"),
            select_color: Arc::from("Select color"),
            color_presets: Arc::from("Color presets"),
            hue: Arc::from("Hue"),
            saturation: Arc::from("Saturation"),
            lightness: Arc::from("Lightness"),
            alpha: Arc::from("Alpha"),
            hex: Arc::from("Hex"),
            earlier_years: Arc::from("Earlier years"),
            show_month: Arc::from("Show month"),
            later_years: Arc::from("Later years"),
            previous_month: Arc::from("Previous month"),
            next_month: Arc::from("Next month"),
            choose_year: Arc::from("Choose year"),
            today: Arc::from("Today"),
            show_calendar: Arc::from("Show calendar"),
            enter_date: Arc::from("Enter date"),
            open_calendar: Arc::from("Open calendar"),
            start_date: Arc::from("Start date"),
            end_date: Arc::from("End date"),
            date: Arc::from("Date"),
            select_date_before_confirming: Arc::from("Select a date before confirming"),
            invalid_date: Arc::from("Enter a valid date"),
            disabled_date: Arc::from("Choose an available date"),
            invalid_date_range: Arc::from("End date must be on or after start date"),
            no_date_selected: Arc::from("No date selected"),
            no_date_range_selected: Arc::from("No date range selected"),
            show_clock: Arc::from("Show clock"),
            enter_time: Arc::from("Enter time"),
            show_scroll_wheels: Arc::from("Show scroll wheels"),
            command_palette: Arc::from("Command palette"),
            am: Arc::from("AM"),
            pm: Arc::from("PM"),
            hour: Arc::from("Hour"),
            minute: Arc::from("Minute"),
            time_separator: Arc::from(":"),
            invalid_time: Arc::from("Enter a valid time"),
            sort_ascending: Arc::from("Sorted ascending"),
            sort_descending: Arc::from("Sorted descending"),
        });
        DEFAULT.clone()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for MaterialStrings {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(serde::Serialize)]
        #[serde(rename = "MaterialStrings")]
        struct SerializedMaterialStrings<'a> {
            dismiss: &'a str,
            dismiss_message: &'a str,
            dismiss_overlay: &'a str,
            close: &'a str,
            close_actions: &'a str,
            close_search: &'a str,
            cancel: &'a str,
            confirm: &'a str,
            clear: &'a str,
            show_password: &'a str,
            hide_password: &'a str,
            open_options: &'a str,
            close_options: &'a str,
            no_matching_options: &'a str,
            more_actions: &'a str,
            app_bar_actions: &'a str,
            bottom_app_bar: &'a str,
            breadcrumb: &'a str,
            more_breadcrumbs: &'a str,
            navigation: &'a str,
            steps: &'a str,
            refresh: &'a str,
            resize_bottom_sheet: &'a str,
            expand: &'a str,
            collapse: &'a str,
            drop_target: &'a str,
            drop_files_here: &'a str,
            searching: &'a str,
            no_results: &'a str,
            search_prompt: &'a str,
            minimize: &'a str,
            maximize: &'a str,
            restore: &'a str,
            options: &'a str,
            current_page: &'a str,
            step_upcoming: &'a str,
            step_current: &'a str,
            step_completed: &'a str,
            step_error: &'a str,
            step_disabled: &'a str,
            pagination: &'a str,
            previous_page: &'a str,
            next_page: &'a str,
            page: &'a str,
            decrease: &'a str,
            increase: &'a str,
            no_color: &'a str,
            select_color: &'a str,
            color_presets: &'a str,
            hue: &'a str,
            saturation: &'a str,
            lightness: &'a str,
            alpha: &'a str,
            hex: &'a str,
            earlier_years: &'a str,
            show_month: &'a str,
            later_years: &'a str,
            previous_month: &'a str,
            next_month: &'a str,
            choose_year: &'a str,
            today: &'a str,
            show_calendar: &'a str,
            enter_date: &'a str,
            open_calendar: &'a str,
            start_date: &'a str,
            end_date: &'a str,
            date: &'a str,
            select_date_before_confirming: &'a str,
            invalid_date: &'a str,
            disabled_date: &'a str,
            invalid_date_range: &'a str,
            no_date_selected: &'a str,
            no_date_range_selected: &'a str,
            show_clock: &'a str,
            enter_time: &'a str,
            show_scroll_wheels: &'a str,
            command_palette: &'a str,
            am: &'a str,
            pm: &'a str,
            hour: &'a str,
            minute: &'a str,
            time_separator: &'a str,
            invalid_time: &'a str,
            sort_ascending: &'a str,
            sort_descending: &'a str,
        }

        SerializedMaterialStrings {
            dismiss: self.dismiss.as_ref(),
            dismiss_message: self.dismiss_message.as_ref(),
            dismiss_overlay: self.dismiss_overlay.as_ref(),
            close: self.close.as_ref(),
            close_actions: self.close_actions.as_ref(),
            close_search: self.close_search.as_ref(),
            cancel: self.cancel.as_ref(),
            confirm: self.confirm.as_ref(),
            clear: self.clear.as_ref(),
            show_password: self.show_password.as_ref(),
            hide_password: self.hide_password.as_ref(),
            open_options: self.open_options.as_ref(),
            close_options: self.close_options.as_ref(),
            no_matching_options: self.no_matching_options.as_ref(),
            more_actions: self.more_actions.as_ref(),
            app_bar_actions: self.app_bar_actions.as_ref(),
            bottom_app_bar: self.bottom_app_bar.as_ref(),
            breadcrumb: self.breadcrumb.as_ref(),
            more_breadcrumbs: self.more_breadcrumbs.as_ref(),
            navigation: self.navigation.as_ref(),
            steps: self.steps.as_ref(),
            refresh: self.refresh.as_ref(),
            resize_bottom_sheet: self.resize_bottom_sheet.as_ref(),
            expand: self.expand.as_ref(),
            collapse: self.collapse.as_ref(),
            drop_target: self.drop_target.as_ref(),
            drop_files_here: self.drop_files_here.as_ref(),
            searching: self.searching.as_ref(),
            no_results: self.no_results.as_ref(),
            search_prompt: self.search_prompt.as_ref(),
            minimize: self.minimize.as_ref(),
            maximize: self.maximize.as_ref(),
            restore: self.restore.as_ref(),
            options: self.options.as_ref(),
            current_page: self.current_page.as_ref(),
            step_upcoming: self.step_upcoming.as_ref(),
            step_current: self.step_current.as_ref(),
            step_completed: self.step_completed.as_ref(),
            step_error: self.step_error.as_ref(),
            step_disabled: self.step_disabled.as_ref(),
            pagination: self.pagination.as_ref(),
            previous_page: self.previous_page.as_ref(),
            next_page: self.next_page.as_ref(),
            page: self.page.as_ref(),
            decrease: self.decrease.as_ref(),
            increase: self.increase.as_ref(),
            no_color: self.no_color.as_ref(),
            select_color: self.select_color.as_ref(),
            color_presets: self.color_presets.as_ref(),
            hue: self.hue.as_ref(),
            saturation: self.saturation.as_ref(),
            lightness: self.lightness.as_ref(),
            alpha: self.alpha.as_ref(),
            hex: self.hex.as_ref(),
            earlier_years: self.earlier_years.as_ref(),
            show_month: self.show_month.as_ref(),
            later_years: self.later_years.as_ref(),
            previous_month: self.previous_month.as_ref(),
            next_month: self.next_month.as_ref(),
            choose_year: self.choose_year.as_ref(),
            today: self.today.as_ref(),
            show_calendar: self.show_calendar.as_ref(),
            enter_date: self.enter_date.as_ref(),
            open_calendar: self.open_calendar.as_ref(),
            start_date: self.start_date.as_ref(),
            end_date: self.end_date.as_ref(),
            date: self.date.as_ref(),
            select_date_before_confirming: self.select_date_before_confirming.as_ref(),
            invalid_date: self.invalid_date.as_ref(),
            disabled_date: self.disabled_date.as_ref(),
            invalid_date_range: self.invalid_date_range.as_ref(),
            no_date_selected: self.no_date_selected.as_ref(),
            no_date_range_selected: self.no_date_range_selected.as_ref(),
            show_clock: self.show_clock.as_ref(),
            enter_time: self.enter_time.as_ref(),
            show_scroll_wheels: self.show_scroll_wheels.as_ref(),
            command_palette: self.command_palette.as_ref(),
            am: self.am.as_ref(),
            pm: self.pm.as_ref(),
            hour: self.hour.as_ref(),
            minute: self.minute.as_ref(),
            time_separator: self.time_separator.as_ref(),
            invalid_time: self.invalid_time.as_ref(),
            sort_ascending: self.sort_ascending.as_ref(),
            sort_descending: self.sort_descending.as_ref(),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for MaterialStrings {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Default, serde::Deserialize)]
        #[serde(rename = "MaterialStrings", default)]
        struct SerializedMaterialStrings {
            dismiss: Option<String>,
            dismiss_message: Option<String>,
            dismiss_overlay: Option<String>,
            close: Option<String>,
            close_actions: Option<String>,
            close_search: Option<String>,
            cancel: Option<String>,
            confirm: Option<String>,
            clear: Option<String>,
            show_password: Option<String>,
            hide_password: Option<String>,
            open_options: Option<String>,
            close_options: Option<String>,
            no_matching_options: Option<String>,
            more_actions: Option<String>,
            app_bar_actions: Option<String>,
            bottom_app_bar: Option<String>,
            breadcrumb: Option<String>,
            more_breadcrumbs: Option<String>,
            navigation: Option<String>,
            steps: Option<String>,
            refresh: Option<String>,
            resize_bottom_sheet: Option<String>,
            expand: Option<String>,
            collapse: Option<String>,
            drop_target: Option<String>,
            drop_files_here: Option<String>,
            searching: Option<String>,
            no_results: Option<String>,
            search_prompt: Option<String>,
            minimize: Option<String>,
            maximize: Option<String>,
            restore: Option<String>,
            options: Option<String>,
            current_page: Option<String>,
            step_upcoming: Option<String>,
            step_current: Option<String>,
            step_completed: Option<String>,
            step_error: Option<String>,
            step_disabled: Option<String>,
            pagination: Option<String>,
            previous_page: Option<String>,
            next_page: Option<String>,
            page: Option<String>,
            decrease: Option<String>,
            increase: Option<String>,
            no_color: Option<String>,
            select_color: Option<String>,
            color_presets: Option<String>,
            hue: Option<String>,
            saturation: Option<String>,
            lightness: Option<String>,
            alpha: Option<String>,
            hex: Option<String>,
            earlier_years: Option<String>,
            show_month: Option<String>,
            later_years: Option<String>,
            previous_month: Option<String>,
            next_month: Option<String>,
            choose_year: Option<String>,
            today: Option<String>,
            show_calendar: Option<String>,
            enter_date: Option<String>,
            open_calendar: Option<String>,
            start_date: Option<String>,
            end_date: Option<String>,
            date: Option<String>,
            select_date_before_confirming: Option<String>,
            invalid_date: Option<String>,
            disabled_date: Option<String>,
            invalid_date_range: Option<String>,
            no_date_selected: Option<String>,
            no_date_range_selected: Option<String>,
            show_clock: Option<String>,
            enter_time: Option<String>,
            show_scroll_wheels: Option<String>,
            command_palette: Option<String>,
            am: Option<String>,
            pm: Option<String>,
            hour: Option<String>,
            minute: Option<String>,
            time_separator: Option<String>,
            invalid_time: Option<String>,
            sort_ascending: Option<String>,
            sort_descending: Option<String>,
        }

        let raw = SerializedMaterialStrings::deserialize(deserializer)?;
        let defaults = Self::default();
        Ok(Self {
            dismiss: raw.dismiss.map(Into::into).unwrap_or(defaults.dismiss),
            dismiss_message: raw
                .dismiss_message
                .map(Into::into)
                .unwrap_or(defaults.dismiss_message),
            dismiss_overlay: raw
                .dismiss_overlay
                .map(Into::into)
                .unwrap_or(defaults.dismiss_overlay),
            close: raw.close.map(Into::into).unwrap_or(defaults.close),
            close_actions: raw
                .close_actions
                .map(Into::into)
                .unwrap_or(defaults.close_actions),
            close_search: raw
                .close_search
                .map(Into::into)
                .unwrap_or(defaults.close_search),
            cancel: raw.cancel.map(Into::into).unwrap_or(defaults.cancel),
            confirm: raw.confirm.map(Into::into).unwrap_or(defaults.confirm),
            clear: raw.clear.map(Into::into).unwrap_or(defaults.clear),
            show_password: raw
                .show_password
                .map(Into::into)
                .unwrap_or(defaults.show_password),
            hide_password: raw
                .hide_password
                .map(Into::into)
                .unwrap_or(defaults.hide_password),
            open_options: raw
                .open_options
                .map(Into::into)
                .unwrap_or(defaults.open_options),
            close_options: raw
                .close_options
                .map(Into::into)
                .unwrap_or(defaults.close_options),
            no_matching_options: raw
                .no_matching_options
                .map(Into::into)
                .unwrap_or(defaults.no_matching_options),
            more_actions: raw
                .more_actions
                .map(Into::into)
                .unwrap_or(defaults.more_actions),
            app_bar_actions: raw
                .app_bar_actions
                .map(Into::into)
                .unwrap_or(defaults.app_bar_actions),
            bottom_app_bar: raw
                .bottom_app_bar
                .map(Into::into)
                .unwrap_or(defaults.bottom_app_bar),
            breadcrumb: raw
                .breadcrumb
                .map(Into::into)
                .unwrap_or(defaults.breadcrumb),
            more_breadcrumbs: raw
                .more_breadcrumbs
                .map(Into::into)
                .unwrap_or(defaults.more_breadcrumbs),
            navigation: raw
                .navigation
                .map(Into::into)
                .unwrap_or(defaults.navigation),
            steps: raw.steps.map(Into::into).unwrap_or(defaults.steps),
            refresh: raw.refresh.map(Into::into).unwrap_or(defaults.refresh),
            resize_bottom_sheet: raw
                .resize_bottom_sheet
                .map(Into::into)
                .unwrap_or(defaults.resize_bottom_sheet),
            expand: raw.expand.map(Into::into).unwrap_or(defaults.expand),
            collapse: raw.collapse.map(Into::into).unwrap_or(defaults.collapse),
            drop_target: raw
                .drop_target
                .map(Into::into)
                .unwrap_or(defaults.drop_target),
            drop_files_here: raw
                .drop_files_here
                .map(Into::into)
                .unwrap_or(defaults.drop_files_here),
            searching: raw.searching.map(Into::into).unwrap_or(defaults.searching),
            no_results: raw
                .no_results
                .map(Into::into)
                .unwrap_or(defaults.no_results),
            search_prompt: raw
                .search_prompt
                .map(Into::into)
                .unwrap_or(defaults.search_prompt),
            minimize: raw.minimize.map(Into::into).unwrap_or(defaults.minimize),
            maximize: raw.maximize.map(Into::into).unwrap_or(defaults.maximize),
            restore: raw.restore.map(Into::into).unwrap_or(defaults.restore),
            options: raw.options.map(Into::into).unwrap_or(defaults.options),
            current_page: raw
                .current_page
                .map(Into::into)
                .unwrap_or(defaults.current_page),
            step_upcoming: raw
                .step_upcoming
                .map(Into::into)
                .unwrap_or(defaults.step_upcoming),
            step_current: raw
                .step_current
                .map(Into::into)
                .unwrap_or(defaults.step_current),
            step_completed: raw
                .step_completed
                .map(Into::into)
                .unwrap_or(defaults.step_completed),
            step_error: raw
                .step_error
                .map(Into::into)
                .unwrap_or(defaults.step_error),
            step_disabled: raw
                .step_disabled
                .map(Into::into)
                .unwrap_or(defaults.step_disabled),
            pagination: raw
                .pagination
                .map(Into::into)
                .unwrap_or(defaults.pagination),
            previous_page: raw
                .previous_page
                .map(Into::into)
                .unwrap_or(defaults.previous_page),
            next_page: raw.next_page.map(Into::into).unwrap_or(defaults.next_page),
            page: raw.page.map(Into::into).unwrap_or(defaults.page),
            decrease: raw.decrease.map(Into::into).unwrap_or(defaults.decrease),
            increase: raw.increase.map(Into::into).unwrap_or(defaults.increase),
            no_color: raw.no_color.map(Into::into).unwrap_or(defaults.no_color),
            select_color: raw
                .select_color
                .map(Into::into)
                .unwrap_or(defaults.select_color),
            color_presets: raw
                .color_presets
                .map(Into::into)
                .unwrap_or(defaults.color_presets),
            hue: raw.hue.map(Into::into).unwrap_or(defaults.hue),
            saturation: raw
                .saturation
                .map(Into::into)
                .unwrap_or(defaults.saturation),
            lightness: raw.lightness.map(Into::into).unwrap_or(defaults.lightness),
            alpha: raw.alpha.map(Into::into).unwrap_or(defaults.alpha),
            hex: raw.hex.map(Into::into).unwrap_or(defaults.hex),
            earlier_years: raw
                .earlier_years
                .map(Into::into)
                .unwrap_or(defaults.earlier_years),
            show_month: raw
                .show_month
                .map(Into::into)
                .unwrap_or(defaults.show_month),
            later_years: raw
                .later_years
                .map(Into::into)
                .unwrap_or(defaults.later_years),
            previous_month: raw
                .previous_month
                .map(Into::into)
                .unwrap_or(defaults.previous_month),
            next_month: raw
                .next_month
                .map(Into::into)
                .unwrap_or(defaults.next_month),
            choose_year: raw
                .choose_year
                .map(Into::into)
                .unwrap_or(defaults.choose_year),
            today: raw.today.map(Into::into).unwrap_or(defaults.today),
            show_calendar: raw
                .show_calendar
                .map(Into::into)
                .unwrap_or(defaults.show_calendar),
            enter_date: raw
                .enter_date
                .map(Into::into)
                .unwrap_or(defaults.enter_date),
            open_calendar: raw
                .open_calendar
                .map(Into::into)
                .unwrap_or(defaults.open_calendar),
            start_date: raw
                .start_date
                .map(Into::into)
                .unwrap_or(defaults.start_date),
            end_date: raw.end_date.map(Into::into).unwrap_or(defaults.end_date),
            date: raw.date.map(Into::into).unwrap_or(defaults.date),
            select_date_before_confirming: raw
                .select_date_before_confirming
                .map(Into::into)
                .unwrap_or(defaults.select_date_before_confirming),
            invalid_date: raw
                .invalid_date
                .map(Into::into)
                .unwrap_or(defaults.invalid_date),
            disabled_date: raw
                .disabled_date
                .map(Into::into)
                .unwrap_or(defaults.disabled_date),
            invalid_date_range: raw
                .invalid_date_range
                .map(Into::into)
                .unwrap_or(defaults.invalid_date_range),
            no_date_selected: raw
                .no_date_selected
                .map(Into::into)
                .unwrap_or(defaults.no_date_selected),
            no_date_range_selected: raw
                .no_date_range_selected
                .map(Into::into)
                .unwrap_or(defaults.no_date_range_selected),
            show_clock: raw
                .show_clock
                .map(Into::into)
                .unwrap_or(defaults.show_clock),
            enter_time: raw
                .enter_time
                .map(Into::into)
                .unwrap_or(defaults.enter_time),
            show_scroll_wheels: raw
                .show_scroll_wheels
                .map(Into::into)
                .unwrap_or(defaults.show_scroll_wheels),
            command_palette: raw
                .command_palette
                .map(Into::into)
                .unwrap_or(defaults.command_palette),
            am: raw.am.map(Into::into).unwrap_or(defaults.am),
            pm: raw.pm.map(Into::into).unwrap_or(defaults.pm),
            hour: raw.hour.map(Into::into).unwrap_or(defaults.hour),
            minute: raw.minute.map(Into::into).unwrap_or(defaults.minute),
            time_separator: raw
                .time_separator
                .map(Into::into)
                .unwrap_or(defaults.time_separator),
            invalid_time: raw
                .invalid_time
                .map(Into::into)
                .unwrap_or(defaults.invalid_time),
            sort_ascending: raw
                .sort_ascending
                .map(Into::into)
                .unwrap_or(defaults.sort_ascending),
            sort_descending: raw
                .sort_descending
                .map(Into::into)
                .unwrap_or(defaults.sort_descending),
        })
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use super::MaterialStrings;

    #[test]
    fn serde_roundtrip_and_partial_json_defaults() {
        let custom = MaterialStrings::default()
            .options("选项")
            .current_page("当前页")
            .step_upcoming("待进行")
            .step_current("进行中")
            .step_completed("已完成")
            .step_error("错误")
            .step_disabled("已禁用")
            .pagination("分页导航")
            .previous_page("上一页")
            .next_page("下一页")
            .page("第")
            .decrease("减少")
            .increase("增加")
            .no_color("无颜色")
            .select_color("选择颜色")
            .color_presets("预设颜色")
            .hue("色相")
            .saturation("饱和度")
            .lightness("明度")
            .alpha("透明度")
            .hex("十六进制")
            .earlier_years("更早年份")
            .show_month("返回月份")
            .later_years("更晚年份")
            .previous_month("上个月")
            .next_month("下个月")
            .choose_year("选择年份")
            .today("今天")
            .show_calendar("显示日历")
            .enter_date("输入日期")
            .open_calendar("打开日历")
            .start_date("开始日期")
            .end_date("结束日期")
            .date("日期")
            .select_date_before_confirming("确认前请先选择日期")
            .invalid_date("请输入有效日期")
            .disabled_date("请选择可用日期")
            .invalid_date_range("结束日期不能早于开始日期")
            .no_date_selected("未选择日期")
            .no_date_range_selected("未选择日期范围")
            .show_clock("显示表盘")
            .enter_time("输入时间")
            .show_scroll_wheels("显示滚轮")
            .command_palette("命令面板")
            .am("上午")
            .pm("下午")
            .hour("时")
            .minute("分")
            .time_separator("：")
            .invalid_time("请输入有效时间")
            .sort_ascending("升序排列")
            .sort_descending("降序排列");

        let json = serde_json::to_string(&custom).expect("serialize MaterialStrings");
        let restored: MaterialStrings =
            serde_json::from_str(&json).expect("deserialize MaterialStrings");
        assert_eq!(restored, custom);

        // Legacy partial payloads missing newly added fields fall back to English defaults.
        let partial: MaterialStrings =
            serde_json::from_str(r#"{"confirm":"确定","hue":"色相"}"#).expect("partial");
        assert_eq!(partial.confirm.as_ref(), "确定");
        assert_eq!(partial.hue.as_ref(), "色相");
        assert_eq!(partial.no_color.as_ref(), "No color");
        assert_eq!(partial.pagination.as_ref(), "Pagination");
        assert_eq!(partial.today.as_ref(), "Today");
        assert_eq!(partial.show_clock.as_ref(), "Show clock");
        assert_eq!(partial.decrease.as_ref(), "Decrease");
        assert_eq!(partial.current_page.as_ref(), "current page");
        assert_eq!(partial.step_completed.as_ref(), "completed");
        assert_eq!(partial.options.as_ref(), "options");
        assert_eq!(partial.command_palette.as_ref(), "Command palette");
        assert_eq!(partial.am.as_ref(), "AM");
        assert_eq!(partial.pm.as_ref(), "PM");
        assert_eq!(partial.hour.as_ref(), "Hour");
        assert_eq!(partial.minute.as_ref(), "Minute");
        assert_eq!(partial.time_separator.as_ref(), ":");
        assert_eq!(partial.invalid_time.as_ref(), "Enter a valid time");
        assert_eq!(partial.sort_ascending.as_ref(), "Sorted ascending");
        assert_eq!(partial.sort_descending.as_ref(), "Sorted descending");
    }
}
