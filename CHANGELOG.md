# Changelog

See [versioning and releases](docs/release.md) for the release process.

## Unreleased

## 0.7.1 - 2026-12-21

Changes since [v0.7.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.7.0).

### Dependencies and runtime

- Upgrade `gpui-base` from `=1.0.0` to `=1.1.0` (tracking [GPUI Kit v1.1.0](https://github.com/longbridge/gpui-kit/releases/tag/v1.1.0)) while keeping the official `gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, and `gpui_platform_web = "=0.3.0"` crates as the default runtime. Downstream apps that import `gpui-base` directly must match `=1.1.0`.
- Add an optional `gpui-fast` Cargo feature across `gpui-material-foundation`, `gpui-material-components`, `gpui-material-extras`, `gpui-material`, and the Gallery crates targeting `gpui-fast = "=0.1.24"`, `gpui-fast-platform = "=0.1.24"`, and `gpui-fast-web = "=0.1.24"`.

### Components and extras

- Clamp sliding active indicator spans to their track/strip boundaries in `ButtonGroup`, `Pagination`, and `Tabs` so underdamped spring overshoot (such as `MotionScheme::Expressive`) no longer hard-clips rounded indicator caps against rectangular container masks, bleeds past unified track corners, or overlaps adjacent navigation arrows and overflow triggers (while preserving scrollable `Tabs` scroll-offset translation).

### Gallery

- Paint Overview theme-preset swatch discs with a single GPUI fill-and-border `quad` instead of separate background and border quads so light outer rings no longer exhibit dark anti-aliasing fringe artifacts.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.7.0...v0.7.1`](https://github.com/wangdiandao/gpui-material/compare/v0.7.0...v0.7.1)

## 0.7.0 - 2026-12-15

Changes since [v0.6.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.6.0).

### Breaking API and migration

- **Breaking (GPUI & Base pins)**: Upgrade `gpui-base` from `0.13.0` to `1.0.0` (GPUI Kit v1.0.0) and migrate the GPUI runtime from the `gpui-pre` `0.3.16` snapshots to the official standalone `gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, and `gpui_platform_web = "=0.3.0"` crates.
  - Migration: replace `gpui = { package = "gpui-pre", version = "=0.3.16" }` and `gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", ... }` in downstream `Cargo.toml` files with `gpui = "=0.3.0"` and `gpui_platform = { version = "=0.3.0", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }`, and align direct `gpui-base` imports with `=1.0.0`.
- **Breaking (`gpui-material`, `gpui-material-components`)**: Remove the deprecated `SliderScale` re-export from `gpui-material-components` and the `gpui-material` facade root.
  - Migration: use `gpui_base::ValueMapping` with `SliderState::mapping` instead.
- **Breaking (`gpui-material`, `gpui-material-foundation`)**: Tighten the `gpui-base` public API boundary:
  - `MaterialRoot::open_window` now returns `gpui::Task<gpui::Result<gpui::AnyWindowHandle>>` and `TestAppContextExt::open_material_window` now returns `(gpui::AnyWindowHandle, gpui::Entity<V>)` instead of `gpui::WindowHandle<gpui_base::Root>`, aligning with `Dialog::open_window` and `TestAppContextExt::wait_for` and removing `gpui_base::Root` from public signatures.
  - Remove `current_base_theme` and `project_base_theme` from the `gpui_material` facade root; both remain available under `gpui_material::foundation` for callers explicitly integrating with `gpui-base`.
  - Migration: pass handles returned by `MaterialRoot::open_window` / `open_material_window` as `gpui::AnyWindowHandle` (dropping redundant `.into()` calls, or calling `.downcast::<gpui_base::Root>()` if typed access is required), and import `current_base_theme` / `project_base_theme` from `gpui_material::foundation`.

### Foundation, components, and extras

- Fix drop shadows darkening the interior of transparent-container surfaces across `gpui-material-foundation`, `gpui-material-components`, and `gpui-material-extras`:
  - Guard drop-shadow painting in `paint_container_surface`, `Surface` (rounded and polygon), `Shape::paint_shadow`, `elevation_shadow_pair`, `MaterialShapeView`, rich `Tooltip`, `Snackbar`, `MenuSurfaceStyle`, `Toolbar` strips and actions, `FabMenu` triggers and item pills, `Combobox` menus, and `ButtonGroup` unified tracks so transparent or non-visible containers emit no drop shadows.
  - Suppress unset active/hover/focus/press/drag elevation defaults on transparent `ButtonGroup` segments and overflow triggers (preserving explicit caller overrides) and on outlined unselected `Chip` / `SplitChip` controls when dragged, avoiding both shadow ghosting and wasted elevation animation frames.
- Improve sliding-indicator motion and state-layer polish in `gpui-material-extras` (`ButtonGroup`, `Pagination`):
  - Smoothly crossfade `ButtonGroup` segment foreground ink (labels, icons, checkmarks, hover state layers, and ripples) and `Pagination` page-pill foreground / `inactive_container` fills during sliding transitions (respecting `reduce_motion()`, `MotionSpec::Instant`, disabled states, semantic tones, and caller color overrides), and hide the enabled sliding capsule behind disabled selected `ButtonGroup` segments.
  - Align active `ButtonGroup` segment feedback geometry (state layer, ripple, focus ring) with `ButtonGroupIndicatorStyle::{shape, inset}` and suppress stationary segment hover state layers while the indicator capsule is in flight.

### Gallery

- Switch Gallery's main story pane, left component catalog sidebar, `List` story files viewport, and `gpui-material-gallery-web` embedded story container to interactive `Scrollbar` overlays so scrollbars can be dragged and clicked to jump.
- Size Gallery's top and compact-drawer section `Tabs` with `TabsWidth::FitContent` instead of hardcoded equal-share widths so the `Components` label no longer truncates with an ellipsis.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.6.0...v0.7.0`](https://github.com/wangdiandao/gpui-material/compare/v0.6.0...v0.7.0)

## 0.6.0 - 2026-12-13

Changes since [v0.5.3](https://github.com/wangdiandao/gpui-material/releases/tag/v0.5.3).

### Breaking API and migration

- **Breaking (`gpui-material`)**: Replace wildcard `pub use gpui_material_components::*` in `gpui-material` with explicit feature-gated re-exports excluding internal `button_composition` and `init_components`, and synchronize implied component feature flags across all `gpui-material` feature slices (including `search`, `toolbars`, `date-time`, and `full`).
  - Migration: call `gpui_material::init(theme, cx)` once at startup instead of `MaterialRoot::init` + `gpui_material::init_components`.

### Theme, foundation, and design symbols

- Align M3/M3E typography tracking tokens and light `On*Container` baseline roles (Tone 30) in `gpui-material-theme`, default `ThemePreset::Expressive` to `SpecVersion::Spec2025`, add `ContrastLevel` (`Standard`, `Medium`, `High`) with `ColorScheme::baseline_with_contrast`, widen `Typography::with_text_scale` clamping to `0.5–2.0`, export semantic opacity constants (`DISABLED_CONTENT_OPACITY`, `DISABLED_CONTAINER_OPACITY`, `DISABLED_FILLED_CONTAINER_OPACITY`, `SELECTION_HIGHLIGHT_OPACITY`) and Material easing constants, and extend `MaterialStrings` with `command_palette`, time-picker defaults (`am`, `pm`, `hour`, `minute`, `time_separator`, `invalid_time`), and table sort-state descriptions (`sort_ascending`, `sort_descending`).
- Promote shared overlay (`ZLayer`, `overlay_presence`), interaction (`feedback_overlay`, `keyed_focus`, `is_activation_key`, `is_dismiss_key`), shape/color (`apply_corner_shape`, `apply_scaled_corner_shape`, `mix_color`, `hsla_to_argb`, dimension sanitizers), and `ThemeScope` (`current_material_theme_rc`, `Surface` callback binding) primitives in `gpui-material-foundation`, animate `Surface` hover/focus state-layer opacity, and use `DISABLED_CONTENT_OPACITY` in projected scrollbar themes.
- Add OS high-contrast detection and preference sync in `gpui-material-foundation` (re-exported at `gpui_material` root): `ContrastPreference::{System, Standard, Medium, High}`, `system_contrast()` (querying `SPI_GETHIGHCONTRAST` on Windows with `ContrastLevel::Standard` fallback elsewhere), `contrast_preference`, `current_contrast`, `set_contrast_preference`, and `sync_system_contrast`.
- Switch `SymbolFont`'s SVG cache in `gpui-material-design-symbols` from FIFO to LRU and release the cache mutex while parsing TrueType glyph outlines.

### Foundation, components, and extras

- Fix drop shadows being clipped into square corner artifacts by outer `overflow_*` containers across `gpui-material-foundation`, `gpui-material-components`, and `gpui-material-extras`:
  - Move `Menu` (both open and exiting states) and docked `DatePicker` surface backgrounds, corner radii, borders, and drop shadows outside their `overflow_y_scroll()` viewports.
  - Remove redundant outer `overflow_hidden()` on `BottomAppBar` so its top `Elevation::Level2` shadow renders unobstructed, and add vertical/edge breathing insets on horizontally scrollable elevated `ChipGroup` rows.
  - Add `EdgeClip` and `PaintLayers` in `gpui-material-foundation` so `SearchBar` scroll-collapse triggers, sliding floating `Toolbar` strips, `SheetMode::Standard` presence transitions, and active `SwipeToDismiss` rows clip only along the hidden slide edge(s) without cutting shadows on open sides, and polygon `Surface` / animated `MaterialShapeView` shadows and borders paint outside `clip_backdrop` `overflow_hidden()` masks.

### Components and extras

- Add Material `Popover` (`Popover`, `PopoverState`, `PopoverAction` in `gpui-material-components` under `feedback`, re-exported at `gpui_material` root) wrapping `gpui_base::Popover` with `MenuSurfaceStyle` / `SurfaceContainer`, `CornerRole::Medium`, `Elevation::Level2`, `ZLayer::MENU_BASE`, RTL `logical_anchor`, `ThemeScope::inherit`, ancestor tooltip suppression, Escape/outside dismissal, and AccessKit expand/collapse semantics, plus desktop `MenuBar` (`MenuBar`, `MenuBarMenu`, `MenuBarState` in `gpui-material-extras` under `window-chrome`, re-exported from `gpui_material::window_chrome` and `gpui_material` root) with `TitleBar::leading` integration, hover-scrubbing, RTL-aware roving keyboard navigation, Material state layers and inset focus rings, and `Role::MenuBar` / `Role::MenuItem` UIA accessibility.
- Add composable, arbitrarily nestable `SplitPane` (`SplitPaneState`, `SplitAxis::{Horizontal, Vertical}`) in `gpui-material-components` (`surfaces`, re-exported at `gpui_material` root) supporting controlled ratios or retained entity state, `.min_first`/`.min_second` clamping, `DragCapture` pointer/touch resizing with M3 drag handle visuals, `Arrow`/`Home`/`End` keyboard resizing, `Enter` and double-click reset to `default_ratio`, RTL horizontal mirroring, and `Role::Splitter` + `aria_value` AccessKit semantics.
- Add multi-select `Combobox` / tag input (`ComboboxState`, `ComboboxOption`, `ComboboxEvent`) in `gpui-material-extras` (`specialized-inputs`, re-exported at `gpui_material` root) combining Material Filled / Outlined text-field chrome, inline removable `Chip::input` tokens, live case-insensitive query filtering, optional `.allow_custom_tags(bool)`, `.max_selected(usize)`, `.clearable(bool)`, anchored M3 menu (`ZLayer::MENU_BASE`, `ThemeScope::inherit`, interactive `Scrollbar`, `suppress_ancestor_tooltips`) with checkbox indicators, full keyboard UX (`Backspace` last-tag removal, `ArrowDown`/`ArrowUp`/`Enter`/`Escape`), and `Role::EditableComboBox` AccessKit semantics.
- Add content-fitted width modes (`BreadcrumbsWidth`, `TabsWidth`, `ChipGroupWidth`, each defaulting to `Fill` with `FitContent` opt-in via `.width(...)`) and flex-shrink `.min_w_0()` guards across `Breadcrumbs`, `Tabs`, `ChipGroup`, `Stepper`, and `NumberInput`; enable spring-animated sliding active indicators by default on `Tabs` (underline) and `Pagination` (active page capsule), respecting reduced motion, disabled opacity, and LTR/RTL direction flips.
- Add `ButtonGroupWidth` (`Fill` default, `FitContent`) with `ButtonGroup::width(...)` and an optional continuous sliding active capsule indicator (`ButtonGroup::sliding_indicator(bool)`, `ButtonGroup::indicator_style(ButtonGroupIndicatorStyle)`) in `gpui-material-extras` (`expressive-groups`, re-exported at `gpui_material` root), supporting content-fitted sizing inside centered or `flex_1()`-flanked rows with overflow clamping, unified resting tracks for connected opaque variants, RTL mirroring, and reduced-motion snapping.
- Fix `CommandPalette` in `gpui-material-extras` (`command-palette`) showing two adjacent `×` buttons when text is entered: disable the embedded `TextField`'s internal clear icon and render a distinct localized text clear action separated by a vertical hairline divider from the modal close icon button, while preserving search-input focus and RTL mirroring; add `CommandPalette::clearable(bool)` (default `true`) and `CommandPalette::clear_label(label)` (defaulting to `MaterialStrings::clear`).
- Add `Menu::accessible_label(label)` and `Menu::accessibility_id(id)` in `gpui-material-components` (`overlay`) so menu trigger containers (`Role::Group`) expose caller-specified accessible names (automatically forwarded for submenus, app bar/breadcrumb overflow menus, and `ChoiceTile`) and unique default `<id>-trigger` accessibility IDs (ignoring blank overrides), and wire `AccessibleAction::Expand` / `AccessibleAction::Collapse` on both standard and `.context()` menu trigger containers for Windows UIA `ExpandCollapsePattern` support.
- Fix Windows UIA `ExpandCollapsePattern`, scoped `accessibility_id` (`AutomationId`), and localization gaps in `gpui-material-components`: wire `AccessibleAction::Expand`/`Collapse` on `ListItem::menu_trigger` / expandable rows, expandable `BottomHandle`, `Sheet` expand buttons, and persistent `Tooltip` triggers; scope `ListItem` disclosure focus handles per item; render the localized handle label in `BottomHandle` when `show_handle(false)`; and add scoped `accessibility_id`s and blank-label guards across `Sheet`, `Dialog`, `Card`, `AdaptivePane`, and `AppBarItem::custom` (adding `.accessible_label(...)` to `AdaptivePane` and `AppBarItem`).
- Improve Windows UIA `ExpandCollapsePattern`, `TreeItem`, and named container accessibility in `gpui-material-extras`: wire `AccessibleAction::Expand` / `AccessibleAction::Collapse` and stable `accessibility_id`s on `DatePicker`, `TimePicker`, `Collapsible`, `Accordion`, `ColorPicker` (also removing its nested `Button`-in-`Button` duplication), `Tree` branch disclosure buttons (`Role::Button` with `<tree_id>-<node_id>-toggle` accessibility IDs, localized expand/collapse labels, `Click`, and `Expand`/`Collapse` alongside `gpui-base`'s `Role::TreeItem`), and overlay `SearchBar` triggers; add non-blank accessible names and `accessibility_id`s to `Collapsible` content regions, `Accordion` groups/panels, `SearchView` results lists, `CommandPalette` listboxes, `SplitButton` groups, and composed overflow/trailing menus in `SplitButton`, `ButtonGroup`, and `Toolbar`.
- Complete component localization via `MaterialStrings` and per-instance label overrides across `gpui-material-theme`, `gpui-material-components`, and `gpui-material-extras`: extend `MaterialStrings` (with backward-compatible English defaults and serde defaults) and wire `ColorPicker` (adding `ColorPickerLabels` and `ColorPicker::labels(...)`), `DatePicker` (adding `DatePicker::confirm_label(...)`), `TimePicker` / `TimePickerDialog` (adding `.confirm_label(...)`), `Pagination` (adding `Pagination::page_label(...)`), `Breadcrumbs`, `Stepper`, `ExposedDropdown` (adding `ExposedDropdown::empty_label(...)`), `Sheet` (adding `.expand_label(...)` / `.collapse_label(...)`), `NumberInput`, and `SearchBar::inline` (adding `SearchBar::clear_label(...)`).
- Align core M3/M3E specs, accessibility, and ergonomic APIs in `gpui-material-components`:
  - Add `FabColor::Surface` (`SurfaceContainerHigh` / `Primary`) and `FabColor::counterpart`, `NavigationItem::selected_icon(...)`, `TextField::{placeholder, read_only}`, `DropdownOption::{disabled, icon, supporting}`, `MenuItem::radio(bool)`, and `viewport_insets` / `scrim_top_inset` on modal `NavigationDrawer` and `RailModalOptions`.
  - Fix `ListItem` disabled+selected contrast, 16 dp slot gap, 8 dp 1–2 line vertical padding, and leading/trailing tints; wire live `InteractionFeedback` painting on `DropTarget`; default determinate wavy `LinearProgress`/`CircularProgress` to continuous M3E wave flow (opt out via `.animate_determinate_wave(false)`); promote `Snackbar` with `SemanticTone::Danger` to `Role::Alert` + `Live::Assertive`; and respect `reduce_motion` and theme motion in modal `NavigationDrawer`.
  - Align `Button` (`ExtraSmall` 12 dp padding), `IconButton`/`IconToggleButton` (spatial corner morphing and `FilledTonal` toggle colors), `Chip` (selected `Input` icon tint and split-chip pill bounds), `Card` (disabled `Elevated` blend), `Checkbox` (disabled checked outline), `Switch` (animated press thumb and state colors), `Slider` (pill value indicator and centered midpoint stop dot), `Tabs` (Primary content-width indicator and Secondary 48 dp inline layout), `NavigationRail` (collapsed header/FAB centering and keyline alignment), `Dialog` (280–560 dp width), `Sheet` (40% bottom drag handle opacity and 256 dp minimum side-sheet width), `Menu` (24 dp icons, 12 dp gap, omitted empty leading gutter, and hover-to-open submenus), `TextField` (M3 adornment/prefix/multiline metrics and Filled hover/disabled indicator), and `ExposedDropdown` (48 dp trigger).
- Upgrade desktop extras and align M3/M3E specs in `gpui-material-extras`:
  - Add `DataTable::empty_state(...)`, keyboard `Enter`/`Space` header sorting and row activation, and sort-state accessibility metadata; upgrade `DataTable` (modularized into `data_views/table.rs` + `data_views/table/{types,colors,render}.rs`) with bounded sticky-header `uniform_list` virtualized scrolling (`.body_height`, `.max_body_height`, `.track_scroll`, `.show_scrollbar`), interactive `DragCapture`-backed column resizing (`.resizable_columns`, `.on_column_resize`, `DataTableColumn::{min_width, max_width, resizable}`), built-in Material `Checkbox` multi-selection with `Checkbox::aggregate` indeterminate select-all header (`.multi_select`, `.selected_rows`, `.on_selection_change`), and `.on_row_double_click` / `.on_row_context_menu` hooks; upgrade `Tree` and `VirtualList` to interactive `Scrollbar` overlays; add `Pagination::show_first_last(bool)` with roving `tab_stop`; add `OtpInput::alphanumeric(bool)` with `aria_description`, `AccessibleAction::SetValue`, and `required`; add `ButtonGroup::show_selected_checkmark(bool)`; and expose `viewport_insets` / `scrim_top_inset` on `CommandPalette`, `DatePicker`, and `TimePicker` / `TimePickerDialog` / `VibrantTimePickerDialog`.
  - Modularize `ColorPicker` into `specialized_inputs/color_picker.rs` + `specialized_inputs/color_picker/{state,palette,render}.rs` and add an interactive 2D Saturation × Brightness (HSV) color area canvas (`.show_color_area(bool)` default `true`) with smooth gradient rendering, high-contrast cursor ring, `DragCapture::watch_pointer` continuous drag, Escape cancel, `Arrow` / `Shift+Arrow` 2D keyboard stepping, and AccessKit `Role::Slider` semantics, plus optional `.clearable(bool)` / `.on_clear(...)` reset action.
  - Fix `ColorPicker` popup `ThemeScope::inherit` and preset swatch `Role::RadioGroup` roving focus/RTL, RTL borders/insets in `RichText` blockquotes and `CommandPalette` headers, `Toolbar` RTL overflow-menu double-mirroring and `OutlineVariant` borders, `FabMenu` `Elevation::Level3` item pills (delegating to `FabColor::roles`), `SearchBar`/`SearchView` M3 `SurfaceContainerHigh` pill trigger, borderless header with Back/Clear controls, default divider, and unified modal focus trap, `DatePicker` `HeadlineLarge` header and 360 dp modal width, and `TimePicker` orientation-aware AM/PM seam layout and `Role::ListBox` dial with `DragCapture`.

### Gallery

- Replace per-frame `MaterialTheme::clone()` in Gallery navigation chrome with `ThemeScope::density(Density::Compact)`, add an RAII `TraceGuard` and atomic re-entrancy guard in `frame_profile::capture`, expand catalog search to match descriptions and component keywords/aliases, showcase `MaterialShapeView`, `AppBarColumn`, `FabColor::Surface`, `Popover`, `MenuBar`, `SplitPane`, `Combobox`, upgraded `DataTable`, `ColorPicker` 2D HSV canvas, and a Gallery High Contrast chrome toggle, and export `set_reduce_motion(bool)` and `set_contrast(bool)` from `gpui-material-gallery-web`.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.5.3...v0.6.0`](https://github.com/wangdiandao/gpui-material/compare/v0.5.3...v0.6.0)

## 0.5.3 - 2026-12-11

Changes since [v0.5.2](https://github.com/wangdiandao/gpui-material/releases/tag/v0.5.2).

### Components and extras

- Fix `ButtonGroup` overflow calculation and resize handling in `gpui-material-extras` (`expressive-groups`): snap item, gap, and overflow trigger widths in device-pixel space matching GPUI's pre-layout rounding so fractional DPI (125% / 150% / 175%) does not falsely collapse shrink-wrapped or tight groups, and replace unconditional `viewport_grew` cache invalidation with bounded shrink-wrap probing so fixed-width and flex containers do not flash or oscillate while dragging the window wider.
- Fix single-line `Text` in `gpui-material-components` (`display`) spuriously ellipsizing under fractional DPI scaling by sizing natural widths to whole device pixels and adding a sub-device-pixel overflow tolerance in layout fit checks.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.5.2...v0.5.3`](https://github.com/wangdiandao/gpui-material/compare/v0.5.2...v0.5.3)

## 0.5.2 - 2026-12-08

Changes since [v0.5.1](https://github.com/wangdiandao/gpui-material/releases/tag/v0.5.1).

### Theme, foundation, and components

- Project Material 3 corner radii (`CornerRole::Full` pill thumb rounding and full `RadiusTokens` scale), M3 state-layer scrollbar colors (`OnSurfaceVariant` thumb expansion from 4 dp to 8 dp and `OnSurface` `StateLayer::Hover`/`StateLayer::Pressed` track washes), and `MotionScheme` (`Standard` / `Expressive`) `ScrollbarMotion` timing in `project_base_theme` / `current_base_theme` (collapsing to zero-duration under reduced motion and staying in sync with `set_reduce_motion_preference` / `sync_system_reduce_motion`).
- Add interactive Material 3 `Scrollbar` (with `ScrollbarAxis`, `ScrollbarMode`, `ScrollbarPlacement`, `ScrollbarColors`, and `ScrollbarStyle`) wrapping `gpui_base::Scrollbar` in `gpui-material-components` (`display`, re-exported at `gpui_material` root) alongside read-only `DisplayScrollbar`, with RTL `Logical` placement mirroring, `ThemeScope` local styling, and 0 fps protection when hidden (`!window.is_visible()`), clipped off-screen, non-overflowing, or under reduced motion.
- Attach default interactive vertical `Scrollbar` overlays to self-scrolling Material components (`Menu`, `Dialog`, `Sheet` side/bottom sheets, `NavigationDrawer`, `ExposedDropdown`, `Feed`, owned-viewport `PullToRefresh`, `CommandPalette`, `SearchView`, and `FabMenu`).

### Dependencies and API migration

- Upgrade `gpui-base` to `=0.13.0` and paired `gpui-pre` / `gpui-pre-platform` / `gpui-pre-web` snapshots to `=0.3.16` (tracking [GPUI Kit v0.13.0](https://github.com/longbridge/gpui-kit/releases/tag/v0.13.0)), and optimize `gpui-pre-d3d11` under `[profile.dev.package]`. Downstream apps that import GPUI or Base directly must match the new pins.
- **Breaking (`gpui-material-foundation`, `gpui-material-components`, `gpui-material`)**: Follow `gpui-pre 0.3.16`'s asynchronous `App::open_window`: `MaterialRoot::open_window` now returns `gpui::Task<gpui::Result<WindowHandle<Root>>>` and `Dialog::open_window` now returns `gpui::Task<gpui::Result<Option<AnyWindowHandle>>>`, both requiring `'static` builders. `.await` the returned task or call `.detach_and_log_err(cx)` (dropping an unfinished task cancels the window).
- Add `TestAppContextExt::open_material_window` in `gpui_material::test` (`test-support`) to open a headless Material window synchronously on `TestAppContext` and return `(WindowHandle<Root>, Entity<V>)`.
- Adapt single-line tracked typography shaping in `gpui-material-foundation` to `gpui-pre 0.3.16`'s `ShapedGlyphs` container.

### Distribution

- Declare standard SPDX `license = "Apache-2.0"` (via `license.workspace = true`) instead of `license-file` across all six publishable crates (`gpui-material-theme`, `gpui-material-foundation`, `gpui-material-components`, `gpui-material-extras`, `gpui-material`, and `gpui-material-design-symbols`) while bundling `LICENSE` in each crate directory, resolving `cargo deny` `no-license-field` warnings in downstream projects.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.5.1...v0.5.2`](https://github.com/wangdiandao/gpui-material/compare/v0.5.1...v0.5.2)

## 0.5.1 - 2026-12-08

Changes since [v0.5.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.5.0).

### Components and extras

- Fix `TitleBar::center(element)` in `gpui-material-extras` (`window-chrome`) to use a true symmetric `1fr auto 1fr` wing layout (keeping the centered slot aligned to the title bar's horizontal midpoint regardless of asymmetric leading, trailing, macOS traffic-light inset, or Windows/Linux caption button widths while preserving drag regions, RTL mirroring, and narrow-width non-overlap).
- Animate the default `SplitButton` dropdown chevron smoothly between `0` and `π` radians using the active `MotionScheme` spatial spring (snapping immediately under reduced motion), and add `SplitButton::menu_anchor(Anchor)` and `SplitButton::height(Pixels)` in `gpui-material-extras` (`expressive-groups`).
- Fix static `Text` accessibility export in `gpui-material-components` (`display`) when no explicit `.id(...)` is supplied by assigning caller-derived, per-frame-unique `ElementId`s in `AccessibleTextElement` for both single-line and `.wrap()` text (while omitting blank text), and populate `aria_value` alongside `aria_label` with blank-string guards across `Role::Label` nodes (`Badge`, `Breadcrumbs`, `Dialog` descriptions, `MenuItem` headings, explicit-ID `Text`, `EmptyView`, `AppBar` titles/subtitles, `ExposedDropdown` empty state, and rich `Tooltip` titles/shortcuts).
- Fix focusable and container accessibility roles in `gpui-material-components` (`feedback`, `navigation`): host modal `Sheet` focus trapping and key handling directly on the `Role::Dialog` panel, preserve `Role::Group` on exiting standard sheets so `set_hidden()` runs, expose expandable `BottomHandle` as `Role::Button` with its handle label, and mark `AppBarRow`/`AppBarColumn` custom item wrappers with `Role::Group`.
- Fix accessibility and Windows UIA semantics in `gpui-material-extras`: populate `aria_value` and guard blank text on `SelectableText` and `TitleBar`, move `OtpInput` focus and keyboard handling onto `Role::PasswordInput`/`Role::TextInput` with accessible value/state, add `Role::Region` to `Tree` and `Role::Search` with a label to inline `SearchBar`, and omit empty `aria_description` on non-today `DatePicker` cells.

### Gallery

- Fix accessibility and Windows UIA coverage in `gpui-material-gallery`: add semantic roles and labels to focusable shell/adaptive panes and the vibrant share menu trigger, disambiguate duplicate `"Disabled"` section IDs, and wrap standalone raw static text across shell, overview, playgrounds, and stories in `Text` (or `Role::Label` with `aria_value`).

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.5.0...v0.5.1`](https://github.com/wangdiandao/gpui-material/compare/v0.5.0...v0.5.1)

## 0.5.0 - 2026-12-08

Changes since [v0.4.3](https://github.com/wangdiandao/gpui-material/releases/tag/v0.4.3).

### Components and extras

- Add `TitleBar::center(element)` (flanked by symmetric `flex_1()` drag regions) and `TitleBar::show_title(bool)` in `gpui-material-extras` (`window-chrome`) so desktop title bars can host centered navigation chrome and omit title text without passing an empty string.
- Add `.viewport_insets(LogicalEdges)` and `.scrim_top_inset(Pixels)` on `Sheet` and `Dialog` in `gpui-material-components` (`feedback`) so modal scrims, focus-trapped hosts, and exit animations respect client-side window chrome insets (with RTL mirroring), while ensuring modal sheets consistently expose `Role::Dialog` and modal semantics.
- Fix `ButtonGroup` width cache invalidation when item preferred widths, spacing, or viewport width change (preventing permanent overflow in auto-width containers after switching to longer labels), add `.test_support()` to the group container row, and add `ButtonGroupRole` (`Group`, `RadioGroup`, `TabList`) with `Role::RadioButton`/`Role::Tab` single-selection semantics for Windows UIA `SelectionItemPattern` support.
- Fix `Banner` title and message `Role::Label` slots to populate `aria_value` alongside `aria_label` and omit blank text nodes so Windows UIA does not expose empty unnamed `statictext` children.
- Add `MenuSurfaceStyle::expressive()` in `gpui-material-components` (`CornerRole::Large` 16 dp corners, `ColorRole::SurfaceContainerHigh`, `Elevation::Level3` shadow) and add `SplitButton::menu_appearance(MenuSurfaceStyle)` and `SplitButton::menu_color(MenuColor)` in `gpui-material-extras` (`expressive-groups`).
- Add `LoadingIndicator::size(Pixels)` and `LoadingIndicator::active_size(Pixels)` for custom/compact indicator sizing, and add `ButtonLoadingStyle` (`Auto`, `Circular`, `Expressive`) with `.loading_style(...)` on `Button`, `ToggleButton`, `IconButton`, and `IconToggleButton` (automatically switching to the M3 Expressive 7-shape morphing loader under `MotionScheme::Expressive`).
- Fix `Chip::tonal(true)` in `gpui-material-components` (`selection`) to apply across all four chip variants (`Assist`, `Filter`, `Input`, `Suggestion`) with a resting tonal surface container fill and `0 px` border width when unselected and non-elevated, while preserving explicit `.colors(...)` and `.border(...)` overrides.
- Add `Text::truncate_to_container()`, `Text::monospace(bool)`, and `Text::font_family(name)` in `gpui-material-components` (`display`), backed by shared `monospace_font_family` and `*_with_family` typography helpers in `gpui-material-foundation` (reused by `RichText`).
- Add `SearchBar::inline(id, label, &TextFieldState)` in `gpui-material-extras` (`search`) for direct inline pill text entry (with `.placeholder`, `.clear_button`, `.disabled`, `.input`, leading/trailing slots, `SearchStyle`, RTL, and scroll support) without opening a `SearchView` overlay.
- Add `ToolbarAction::show_label(bool)`, `ToolbarAction::variant(ButtonVariant)`, and `ToolbarAction::tone(SemanticTone)` in `gpui-material-extras` (`toolbars`) for labeled pill toolbar actions, Material 3 button emphasis, and semantic palette propagation to inline and overflow items.
- Add `.full_width(bool)`, `.height(Pixels)`, and `.trailing_content(element)` on `Button` and `ToggleButton` in `gpui-material-components` (`actions`) for full-width morphing toggles, custom heights, and unconstrained split start/end layouts (with RTL mirroring and loading footprint preservation).
- Add `Surface::shape_rotation(radians)` in `gpui-material-foundation` and declarative `MaterialShapeView` in `gpui-material-components` (`display`) supporting all 35 `MaterialShape` / `ShapePolygon` contours with fill, stroke, elevation, static or animated breathing/continuous rotation (`LoopClock`, honoring reduced motion and viewport visibility), and centered children.
- Fix determinate `LinearProgress` and `CircularProgress` (`ProgressShape::Wavy`) in `gpui-material-components` (`feedback`) to stay static at rest (0 fps) by default instead of scheduling continuous 60 fps animation frames, and add `.animate_determinate_wave(bool)` to explicitly enable or suppress determinate wavy phase scrolling.
- Add `Sheet::open(bool)` in `gpui-material-components` (`feedback`) to animate enter and exit presence for `SheetMode::Standard` sheets (both `SheetPlacement::Docked` and `SheetPlacement::Detached`, across `Start`, `End`, and immediate `Bottom` edges) with Spatial motion, RTL edge mirroring, reduced-motion support, exiting interaction/close guards, and automatic unmount/focus handoff once settled.
- Fix transient `Tooltip` in `gpui-material-components` (`feedback`) to automatically dismiss and suppress itself without overlap whenever a descendant Material menu or popover (`Menu`, `SplitButton`, `ExposedDropdown`, docked `DatePicker`, `SearchBar`, `ColorPicker`, or `FabMenu`) is open, backed by `suppress_ancestor_tooltips(window, cx)` and `TooltipSuppressionScope` in `gpui-material-foundation`.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.4.3...v0.5.0`](https://github.com/wangdiandao/gpui-material/compare/v0.4.3...v0.5.0)

## 0.4.3 - 2026-12-01

Changes since [v0.4.2](https://github.com/wangdiandao/gpui-material/releases/tag/v0.4.2).

### Dependencies and toolchain

- Upgrade `gpui-base` to `=0.12.0` and paired `gpui-pre` / `gpui-pre-platform` / `gpui-pre-web` snapshots to `=0.3.15` (tracking [GPUI Kit v0.12.0](https://github.com/longbridge/gpui-kit/releases/tag/v0.12.0)). Downstream apps that import GPUI or Base directly must match the new pins.
- Bump the workspace toolchain and MSRV to Rust `1.100.0` (required by `gpui-pre-macros 0.3.15`'s use of `str::trim_prefix`), and remove the obsolete `rustybuzz` `[profile.dev.package]` override after `usvg`/`resvg` 0.49 switched to `harfrust`.
- Preserve the `SliderScale` re-export in `gpui-material-components` (`gpui-material`) with `#[allow(deprecated)]` while upstream `gpui-base 0.12.0` deprecates `SliderScale` in favor of `ValueMapping` with `SliderState::mapping`.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.4.2...v0.4.3`](https://github.com/wangdiandao/gpui-material/compare/v0.4.2...v0.4.3)

## 0.4.2 - 2026-11-29

Changes since [v0.4.1](https://github.com/wangdiandao/gpui-material/releases/tag/v0.4.1).

### Breaking API and migration

- **Breaking (`gpui-material-foundation`, `gpui-material-components`, `gpui-material`)**: Replace leaked `gpui-base` lightweight value re-exports and motion signatures with Material-owned types:
  - `foundation::MotionStatus` is now a Material-owned enum (`Idle | Running | Finished`, with `is_running()` and `is_settled()`) instead of `gpui_base::motion::MotionStatus`; `foundation::animate` and `foundation::animate_with_status` now accept `impl Into<gpui::ElementId>` instead of `gpui_base::motion::TransitionId`; `foundation::RetargetTransition::animate_to` now accepts `gpui_material_theme::CubicBezier` instead of `gpui_base::motion::Easing`.
  - `ReduceMotionPreference` and `set_reduce_motion_preference` are now Material-owned wrappers in `gpui-material-foundation` (re-exported from `gpui-material`) instead of re-exports from `gpui-base`.
  - `CheckboxState` (`Unchecked | Checked | Indeterminate`, with `is_checked()`, `is_indeterminate()`, `next()`, and `From<bool>`) is now Material-owned instead of `gpui_base::CheckboxState`.
  - `TooltipPositioner` is now a Material-owned value type (`side`, `corner`, `position`, `placement(TooltipPlacement)`, `offset(Pixels)`) instead of re-exporting the `gpui_base::Positioner` element.
  - Migration: import `CheckboxState`, `TooltipPositioner`, `ReduceMotionPreference`, and `foundation::MotionStatus` from `gpui_material` rather than `gpui_base`; pass `TooltipPlacement` to `TooltipPositioner::placement(...)` and `theme::CubicBezier` (such as `CubicBezier::EASE_OUT`) to `RetargetTransition::animate_to(...)`.

### Theme, foundation, and facade

- Add `AppearanceMode` (`Light`, `Dark`, `System`) with `AppearanceMode::resolve` (and `serde` support when `feature = "serde"` is enabled) in `gpui-material-theme`, plus standard easing constants (`LINEAR`, `EASE`, `EASE_IN`, `EASE_OUT`, `EASE_IN_OUT`) on `CubicBezier`.
- Add system appearance and reduced-motion sync helpers in `gpui-material-foundation` (re-exported from `gpui-material`): `appearance_from_window`, `system_appearance`, `observe_system_appearance`, `observe_window_system_appearance`, `MaterialRoot::sync_system_appearance`, `MaterialRoot::sync_window_system_appearance`, `sync_system_reduce_motion`, and Material-owned `ReduceMotionPreference` / `set_reduce_motion_preference`.
- Add pure-value `MaterialStrings` (with `Arc<str>` fields, fluent builders, English defaults, and optional `serde` support) in `gpui-material-theme`, plus `material_strings`, `set_material_strings`, `current_material_strings`, and `ThemeScope::strings` in `gpui-material-foundation` (re-exported from `gpui-material`), and wire built-in default labels across `Scrim`, components, and extras to fall back to `current_material_strings` while preserving explicit per-component setter precedence.
- Add an automated public third-party API boundary check in `xtask` (`cargo xtask check`) enforcing the documented allowlist of intentional Base/third-party re-exports across `crates/*/src/**/*.rs`.

### Components and extras

- Add the opt-in `data-views` feature in `gpui-material-extras` and forward it cleanly from `gpui-material` (`gpui_material::data_views`, activating only the lightweight `display` core), adding Material 3 Expressive `DataTable` (typed columns, sort indicators, row selection, density-aware heights, roving keyboard focus, state layers, and RTL mirroring), `Tree` (Material-owned `TreeNode` / `TreeState` / `TreeEvent` over virtualized `gpui-base` trees with RTL-mirrored disclosure chevrons, WAI-ARIA keyboard navigation, selection pills, and `DisplayScrollbar`), and `VirtualList` (variable-size virtualized lists paired with Material-owned `VirtualListScrollHandle`, `DisplayScrollbar`, surface variants, and keyboard scrolling), along with a Gallery story and headless UI test suite.
- Add opt-in `disclosure` feature (`gpui-material-extras` and `gpui-material`) providing Material 3 `Collapsible` (with `CollapsibleColors`), `Accordion` / `AccordionItem` (`AccordionMode::{Single, SingleRequired, Multiple}`, `AccordionVariant::{Standard, Segmented}`, `AccordionColors`, roving keyboard focus), and `Pagination` (with `PaginationColors`, boundary-disabled RTL-mirrored previous/next icon buttons, active `PrimaryContainer` page pills, and ellipsis truncation), built on `gpui-base` with density, RTL, and reduced-motion support.
- Add opt-in `command-palette` feature (`gpui-material-extras` and `gpui-material`) providing desktop `Ctrl+K` / `Cmd+K`-style modal `CommandPalette`, `CommandPaletteState`, `CommandPaletteEvent`, `CommandPaletteColors`, `CommandItem`, and `CommandGroup` built on Material `Dialog` and `TextField` with grouped filtering, shortcut hint badges, keyboard navigation (`Up`/`Down`/`Home`/`End`/`Enter`/`Escape`), focus capture/restoration, `MaterialStrings` defaults, RTL, and reduced-motion support.
- Add opt-in `specialized-inputs` (`NumberInput`, `OtpInput`, `ColorPicker` with Material-owned states and `Argb`/`Hsla` conversions for `dynamic-color`) and slim `rich-text` (`SelectableText`, `RichText` with Material typography scale, code surfaces, links, blockquotes, and `ThemeScope` support) features in `gpui-material-extras`, forwarded cleanly from `gpui-material` with explicit `dep:` feature plumbing.
- Add interactive `Accordion`, `Collapsible`, `Pagination`, `CommandPalette`, `NumberInput`, `OtpInput`, `ColorPicker`, `SelectableText`, and `RichText` stories and playgrounds to the Gallery.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.4.1...v0.4.2`](https://github.com/wangdiandao/gpui-material/compare/v0.4.1...v0.4.2)

## 0.4.1 - 2026-11-26

Changes since [v0.4.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.4.0).

### Theme, foundation, and facade

- Add opt-in `test-support` feature forwarding across `gpui-material-foundation`, `gpui-material-components`, `gpui-material-extras`, and `gpui-material`, and expose `gpui_material::test` (`TestWindowExt`, `ScopedWindow`, `ClickOptions`, `TestQueryExt`, `TestEventExt`, `TestInput`, `TestAppContextExt`, `ElementSnapshot`, `TestSupportExt`, and `painted_quads`) for headless UI integration testing built solely on public GPUI and `gpui-base` APIs.

### Components

- Paint pill-clipped animated Material 3 state layers and bounded press ripples via `InteractionFeedback::paint_with_opacity` across `NavigationDrawer`, `NavigationRail`, `NavigationBar`, and `Tabs` destinations without requiring an explicit `interaction_source`.
- Animate active pill indicator horizontal expansion, indicator opacity, and icon/label color interpolation across `NavigationDrawer`, `NavigationRail`, and `NavigationBar` (and smooth icon/label color transitions on `Tabs`), honoring reduced motion.
- Add `NavigationDrawer::open(bool)` for smooth Standard-mode docked width collapse/expand transitions and `NavigationRail::footer(...)` for bottom-anchored rail content across collapsed, expanded, and modal presentations.
- Fix `Snackbar` overlay hit-testing and click-through by occluding active snackbar surfaces (`.occlude()`) and stopping click event propagation on snackbar action and dismiss buttons (`cx.stop_propagation()`).

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.4.0...v0.4.1`](https://github.com/wangdiandao/gpui-material/compare/v0.4.0...v0.4.1)

## 0.4.0 - 2026-11-25

Changes since [v0.3.3](https://github.com/wangdiandao/gpui-material/releases/tag/v0.3.3).

### Breaking API and migration

- **Breaking (`gpui-material-theme`)**: Rename `MaterialTheme` fluent builders from `with_colors`, `with_typography`, `with_motion`, `with_layout`, `with_density`, and `with_direction` to bare names `colors`, `typography`, `motion`, `layout`, `density`, and `direction`.
  - Migration: `MaterialTheme::dark().with_density(Density::Compact).with_direction(Direction::Rtl)` → `MaterialTheme::dark().density(Density::Compact).direction(Direction::Rtl)`.
- **Breaking (`gpui-material-theme`)**: Change `FontFamilies` fields (`brand`, `plain`, `brand_fallbacks`, `plain_fallbacks`) from `String` / `Vec<String>` to `Arc<str>` / `Arc<[Arc<str>]>` so `MaterialTheme::clone()` avoids per-clone heap allocations while keeping `serde` compatibility.
  - Migration: construct with `Arc::from("Roboto")` / `FontFamilies::new("Roboto", "Roboto")` or `FontFamilies::with_fallbacks(...)` accepting `impl Into<Arc<str>>`.
- **Breaking (`gpui-material-foundation`)**: Rename `Surface::with_theme` to `Surface::theme`.
  - Migration: `Surface::new(...).with_theme(theme)` → `Surface::new(...).theme(theme)`.
- **Breaking (`gpui-material-components`, `gpui-material-extras`, `gpui-material`)**: Unify per-control style primitives (`ButtonShapes` → `ControlShapes`, `ButtonBorder` → `ControlBorder`, `ButtonElevations` and `ChipElevations` → `ControlElevations` with `dragged: Option<Elevation>`, `ButtonPadding` and physical `TextField::content_padding(Edges<Pixels>)` → `gpui_material_theme::LogicalEdges`).
  - Migration: replace `ButtonShapes` with `ControlShapes`, `ButtonBorder` with `ControlBorder`, `ButtonElevations`/`ChipElevations` with `ControlElevations`, and `ButtonPadding`/`Edges<Pixels>` on `content_padding` with `LogicalEdges`.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Remove the legacy `ButtonTone` type alias; use `SemanticTone` directly.
  - Migration: `ButtonTone::Danger` → `SemanticTone::Danger`.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Rename `EmptyState` to `EmptyView` so `*State` strictly denotes retained GPUI state entities.
  - Migration: `EmptyState::new(...)` → `EmptyView::new(...)`.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Change `Avatar::fallback` to accept a repeatable element factory (`impl Fn() -> E + 'static`) instead of a one-shot `IntoElement`, preventing blank fallbacks on re-render.
  - Migration: `.fallback(icon)` → `.fallback(move || icon())`.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Replace per-component edge inset structs (`ScaffoldInsets`, `ListItemPadding`, `AppBarPadding`, `BottomAppBarPadding`, `NavigationRailPadding`, `PaneMargins`, `SheetMargins`) and physical `Edges<Pixels>` on `Card::content_padding`, `MenuSurfaceStyle.padding`, and `MenuItemStyle.padding` with `gpui_material_theme::LogicalEdges`; replace `CardBorder` with `ControlBorder` and `CardElevations`/`ListItemElevations` with `ControlElevations`.
  - Migration: replace the removed structs and `Edges<Pixels>` padding values with `LogicalEdges`, `ControlBorder`, and `ControlElevations`.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Add explicit `settings-tiles = ["surfaces", "selection", "feedback"]` feature (included in `full`) for `SwitchTile`, `CheckboxTile`, `RadioTile`, `SliderTile`, `ChoiceTile`, and `ChoiceOption`, replacing implicit cross-feature intersection exports.
  - Migration: enable `settings-tiles` (or `full`) when importing settings tile components without default features.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Unify overlay close callbacks to `on_closed` (`Dialog::on_close`, `Sheet::on_close`, `NavigationRail::on_modal_close` → `on_closed`), rename `Menu::on_dismiss` to `Menu::on_dismiss_request`, and align `NavigationRail` modal/headline builders with `NavigationDrawer` (`NavigationRail::modal` → `modal_state`, plus `.modal_properties(...)` and `.headline(...)`).
  - Migration: rename `.on_close(...)` / `.on_modal_close(...)` → `.on_closed(...)`, `Menu::on_dismiss(...)` → `Menu::on_dismiss_request(...)`, and `NavigationRail::modal(...)` → `NavigationRail::modal_state(...)`.
- **Breaking (`gpui-material-components`, `gpui-material`)**: Unify `Card::on_activate(cb)` to a single-argument callback (set accessible name via `.accessible_label(...)`), rename `ListItem::supporting_text` to `ListItem::supporting`, split `ListItem::track_focus(&focus, tab_stop)` into `.track_focus(&focus)` + `.tab_stop(bool)`, and change `BreadcrumbItem::icon` to accept a repeatable element factory (`impl Fn() -> E + 'static`).
  - Migration: `card.on_activate("Open", cb)` → `card.accessible_label("Open").on_activate(cb)`; `item.supporting_text("...")` → `item.supporting("...")`; `item.track_focus(&f, tab)` → `item.track_focus(&f).tab_stop(tab)`; `BreadcrumbItem::new(...).icon(icon)` → `.icon(move || icon())`.
- **Breaking (`gpui-material`)**: Make `gpui-material-components` an optional dependency behind the new `display` feature (implied by `actions`, `selection`, `inputs`, `surfaces`, `settings-tiles`, `feedback`, `navigation`, `full`, and extras families that depend on components), and use explicit `dep:` syntax for optional extras dependencies so `gpui-material-extras` and `gpui-material-components` are never leaked as public features. Applications enabling only `window-chrome` or `carousel` with `default-features = false` no longer compile `gpui-material-components` or its embedded SVGs.
  - Migration: add `features = ["display"]` if you previously depended on `gpui-material` with `default-features = false` and no component-group features while importing `Text`, `Icon`, `Avatar`, etc.
- **Breaking (`gpui-material-extras`, `gpui-material`)**: Migrate `date_time` public APIs (`DateSelection`, `DatePickerState`, `TimePickerState`, date bounds, and formatting/parsing hooks) from `chrono::{NaiveDate, NaiveTime, Weekday}` to `jiff::civil::{Date, Time, Weekday}` (re-exported from `gpui_material::date_time`), removing `chrono` and unused `web-time` from `crates/extras`.
  - Migration: replace `chrono::NaiveDate` / `NaiveTime` / `Weekday` with `gpui_material::date_time::{Date, Time, Weekday}` (i.e. `jiff::civil::{Date, Time, Weekday}`).
- **Breaking (`gpui-material-extras`, `gpui-material`)**: Unify remaining extras style and callback APIs: replace `CarouselPadding` and `ToolbarPadding` with `LogicalEdges`, `CarouselBorder` with `SurfaceBorder`, `ToolbarElevations` with `ControlElevations`, `ButtonGroupItemStyle` and `SplitButtonSegmentStyle` with `ButtonSegmentStyle`, and `ButtonGroupAlignment` and `ToolbarArrangement` with `ContentArrangement`; rename `ButtonGroupItem::appearance` to `.variant(...)`, and rename `DatePicker::on_close`, `TimePicker::on_close`, `TimePickerDialog::on_close`, and `VibrantTimePickerDialog::on_close` to `.on_closed(...)`.
  - Migration: update the removed type names to `LogicalEdges`, `SurfaceBorder`, `ControlElevations`, `ButtonSegmentStyle`, and `ContentArrangement`; rename `.appearance(...)` → `.variant(...)` on `ButtonGroupItem` and `.on_close(...)` → `.on_closed(...)` on date/time pickers.

### Theme, foundation, and design-symbols

- Add shared style value primitives `LogicalEdges` (with `non_negative_f32` sanitization and directional resolution) and `ColorSpec` (`Role(ColorRole) | Custom(Argb)`) in `gpui-material-theme`, and decouple `dynamic_color` custom/status color resolution from internal `material-color-utils` cache mutation.
- Cache all 35 normalized `MaterialShape` polygons, memoize polygon `Surface` geometry across frames, upgrade `Shape` stroke caching to multi-width `RefCell` storage (hitting 1px borders and 3px focus rings simultaneously), cache polygon shadow and exterior mask paths, use O(n) centroid triangulation for rounded rectangles, and add a full-coverage inscribed-rect fast path in `clipped_ripple`.
- Implement Material 3 Expressive 2dp outer-offset focus rings (`FOCUS_RING_OUTER_OFFSET = px(2.)`, `FOCUS_RING_WIDTH = px(3.)`) with configurable `FocusRingPlacement::Outer | Inset`.
- Cache projected Base themes in `MaterialRoot` and `ThemeScope` for zero-clone `current_base_theme` lookups, fix `set_material_theme` / `set_window_material_theme` skipping `refresh_installed_fonts` on equal themes, avoid repeated system font enumeration before `MaterialRoot::init`, and invalidate `TRACKED_LAYOUT_CACHE` on font cache revision changes.
- Guard non-finite animation targets in `motion`, expose reusable `OverlayMotion` and `ScaledOverlay`, prevent `FeedbackState` `RefMut` reentrancy panics in `control_feedback`, and reverse horizontal arrow keys under `Direction::Rtl` in `range_semantics`.
- Add `#![forbid(unsafe_code)]`, fine-grained `embed-outlined` / `embed-rounded` / `embed-sharp` features, single-lock poison-tolerant SVG caching, and compact 2-decimal coordinate formatting in `gpui-material-design-symbols`.

### Components

- Expose `Button::on_accessible_activate` and `IconButton::on_accessible_activate` to register only `AccessibleAction::Click` without attaching `on_click`, preventing mouse-down/click conflicts when used as triggers for `Menu::composed` or `gpui_base::Popover`.
- Add component-level `.disabled(bool)` to `TextField` and `ExposedDropdown`, single-thumb convenience builders (`single_thumb`, `single_thumb_style`, `single_interaction_source`, `single_track_focus`) to `Slider`, and density-aware visual sizing for `Checkbox`, `Radio`, `Switch`, and `Slider` while preserving 48 dp interactive targets.
- Fix Windows UIA and interaction defects across display, actions, selection, slider, and input controls:
  - Expose readable text names in Windows UIA for `Text`, stop assigning a hardcoded `"material-text"` ID when omitted, validate finite positive `font_scale`, eliminate `.expect("single-line text")` panics, and key ellipsis caching by style and tint.
  - Fix `Slider` `RefCell` reentrancy in `on_drag_move`, expose full track bounds on the `Role::Slider` UIA node, roll back drag values on `Escape`, guard arrow keys against modifiers, defer `ValueLabel` painting, guard zero-size bounds against `NaN`, and allow overriding vertical slider height.
  - Fix `TextField` dual scrollbar ID collisions under `ScrollbarAxis::Both`, IME `marked_text_range` placeholder overlap, unconditional outside-click `window.blur`, dynamic resting label clearance for multiple trailing controls, and suppressed `aria-invalid` when disabled (also on `Checkbox`).
  - Fix `ExposedDropdown` per-frame list remeasurement during open/close animations, unscoped internal element IDs, readonly cursor masking `secondary_trigger`, and add `Home`/`End`/`Tab` keyboard handling.
  - Fix disabled `Switch` colors on elevated surfaces (using translucent `OnSurface` instead of pre-blending with `ColorRole::Surface`), add keyboard activation feedback and click `stop_propagation` on `Checkbox`/`Radio`/`Switch`, preserve child `Radio::on_select` inside `RadioGroup`, keep focus rings visible on loading `Action` controls, switch `ChipGroup` to `Role::Group` with modifier guards, and support rotation/RTL mirroring plus finite size checks on `Icon::custom`.
  - Remove `button/spinner.rs` paint-phase `state.update` antipattern, eliminate double `layout_as_root` on `ExtendedFab`, remove duplicate `components/src/motion.rs` in favor of `foundation::OverlayMotion` / `ScaledOverlay`, and split oversized component modules into focused submodules.
- Wire `theme.layout.density` into `ListItem`, `MenuItem`, `Tabs`, `NavigationBar`, `NavigationRail`, `NavigationDrawer`, `AppBar`, and `BottomAppBar` while preserving minimum interactive hit targets, unify modal overlay layering (`ZLayer`) and shared `ModalHost` / `navigation/overflow_strip`, remove remaining `mod.rs` files, and split oversized surface, overlay, feedback, and navigation modules.
- Fix Windows UIA, focus, and concurrency defects across surfaces, overlays, feedback, and navigation:
  - Merge `ListItem` outer unnamed `Role::Option` and inner named `Role::Button` into a unified named accessible node exposing `selected`, expand long-press/context-menu hit area across leading/content/trailing slots without clobbering caller `aria_description`, and add `Home`/`End` navigation to `List`.
  - Remove duplicate outer `group` `aria_label` on `Tooltip`, fix `suppress_focus` lock after hover+Escape, and preserve custom rich content during exit animation.
  - Scope `SnackbarHost` measured width state by `cx.entity_id()` to prevent multi-instance infinite frame loops, notify on enqueue, and only capture `return_focus` when focus actually enters the snackbar.
  - Scope internal element IDs and `use_keyed_state` keys by parent `self.id` across navigation components (`items`, `rail`, `adaptive_navigation`, `adaptive`, `scaffold`, `multi_pane`, `app_bar/actions`, `drawer`, `stepper`) and share focus state keys across adaptive drawer transitions.
  - Fix `Dialog` dismissal when unfocused or closing inactive native windows, read `Dialog`/`Sheet` exit durations from `theme.motion`, preserve trigger on `Menu::composed().disabled(true)` with sibling submenu mutual exclusion and reduced `PresentedMenu` cloning, defer `cx.notify()` out of `render()` in `BottomSheetState::configure`/`BottomAppBar`/`NavigationRail`, guard non-finite scroll offsets and `Sheet::extent`, clamp `Progress` minimum wavelength and gate offscreen transitions, fix `PullToRefresh` `>= 1.0` threshold and offscreen RAF gating, cache `Skeleton` polygon paths, add `Live` semantics to `Banner` and indeterminate `Progress`, lazily allocate focus/ripple on static `Card`/`DropTarget` and block `Card` click while dragged, add RTL `logical_anchor` on `ChoiceTile`, `intercept_keystrokes` Escape on `VerticalDragHandle`, `!modifiers.modified()` keyboard guards, `Drawer` `scroll_to_item`, `MultiPane` `saturating_duration_since` and 3-pane boundary clamp, `Breadcrumbs` `ContentMask`, and valid `Stepper` ARIA roles.

### Extras and facade

- Add single-step `gpui_material::init(theme, cx)` (installing `MaterialRoot` and conditionally registering component keybindings), re-export `window_material_theme` and `set_window_material_theme` at the facade root, and add `#![forbid(unsafe_code)]` to `gpui-material`.
- Tighten `xtask` dependency-graph verification to forbid implicit `gpui-material-extras` / `gpui-material-components` feature leakage, assert `gpui-material` with only `carousel` or `window-chrome` does not pull in `gpui-material-components`, and assert `date-time` depends on `jiff` without `chrono` or `web-time`.
- Remove remaining `mod.rs` files (`carousel.rs`, `window_chrome.rs`), replace wildcard re-exports in `gpui-material-extras` with explicit exports, split oversized extras modules into focused submodules, and wire `theme.layout.density` into `SearchBar`, `Toolbar`, `ButtonGroup`, and `SplitButton`.
- Fix P0/P1 defects across extras:
  - `date_time`: keep numeric `HH:MM` time inputs left-to-right under RTL per M3 & Unicode BiDi, add continuous clock-dial pointer drag with minute transition on release, accept both ASCII `" - "` and en-dash `" – "` in docked range input, sync calendar cursor month in `set_draft`, guard docked Escape against active IME composition, add `!modifiers.modified()` and zero-count `wrap()` guards, and avoid per-frame `state.update` from inline `DatePickerLocale`.
  - `carousel`: prevent `NaN` division-by-zero corruption in `geometry.rs` and guard non-finite scroll inputs in `CarouselState`, fix right-edge parallax clipping on wide items, and reuse a single bump timer instead of spawning per wheel event.
  - `window_chrome`: fix Win32 `GetWindowTextLengthW`/`GetWindowTextW` signed-to-`usize` safety, propagate `PostMessageW` failure so `remove_window`/`zoom_window` fallbacks run, cache window titles to avoid per-frame Win32 FFI allocations, keep macOS traffic-light padding on the physical left under RTL, auto-hide client title bars under Linux `Decorations::Server`, and attach `.track_focus(...)` to caption buttons.
  - `toolbar`, `groups`, `search`: eliminate double `layout_as_root` on expanding toolbar slots, add M3 Level 3 default elevation to floating `Toolbar`, use `logical_anchor` for RTL toolbar overflow menus, scope internal element IDs by `self.id`, add accessible label support to `SplitButton` outer `Role::Group`, and fix `search/scroll.rs` initial non-zero offset hide and duplicate same-frame sampling.

### Gallery

- Raise the default Gallery window size to `1280×820` so component playgrounds open in side-by-side preview/configuration layout, compute the stacked breakpoint from actual available content width (accounting for sidebar state), and stretch the stacked preview column to full width.
- Move the light/dark theme toggle permanently to the top bar and remove the floating bottom-right theme toggle `Fab` that obscured component controls; mount `DisplayScrollbar::vertical` on the Gallery scroll container.
- Eliminate Windows UIA duplicate-name collisions across playground scenario chips, choice controls, switches, and `Overview` buttons; expose tab selection semantics (`Role::TabList` / `Role::Tab` / `selected`) for top-bar sections and `Live preview | Specs` tabs; make the top-bar brand button, `Overview` shape buttons, 44–48 px theme swatches, and all component cards keyboard-focusable and activatable with uniform 2-column card widths.
- Render playground `Rust code` with a monospace font stack and horizontal scrolling, fix `#playground-event-status` contrast inside local light/dark `ThemeScope` previews, unify `--window-chrome` (`ChromePreview`) surfaces with `ColorRole::SurfaceContainer` and compact `Block close` sizing, and register embedded `IBM Plex Sans` with `DisplayScrollbar` in `gpui-material-gallery-web`.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.3.3...v0.4.0`](https://github.com/wangdiandao/gpui-material/compare/v0.3.3...v0.4.0)

## 0.3.3 - 2026-11-24

Changes since [v0.3.2](https://github.com/wangdiandao/gpui-material/releases/tag/v0.3.2).

### Dependencies and API migration

- Upgrade `gpui-base` to `=0.11.0` and paired `gpui-pre` / `gpui-pre-platform` / `gpui-pre-web` snapshots to `=0.3.14`, enabling upstream IME surrounding-text redaction for masked text fields (`longbridge/gpui-kit#4059`). Downstream apps that import GPUI or Base directly must match the new pins.
- Adapt `gpui_material::foundation::Shape` to GPUI `0.3.14`'s opaque curve-based `gpui::Path`: `clip_rect`, `clip_disc`, and `clip_convex_polygon` now return `Option<Path>`, `clip_path`/`paint_clipped` are replaced by `clip_shape`/`paint_clipped_shape` accepting `&Shape`, and `Shape::fill_bounds` is added.

### Components

- Avoid animating weighted `ButtonGroup` member widths from the viewport width on initial mount before the container width is measured.

### Gallery

- Display the project SVG logo in the Gallery top bar instead of the placeholder letter badge, and optimize rendering/geometry crates in `[profile.dev.package]` for smoother development builds.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.3.2...v0.3.3`](https://github.com/wangdiandao/gpui-material/compare/v0.3.2...v0.3.3)

## 0.3.2 - 2026-11-23

Changes since [v0.3.1](https://github.com/wangdiandao/gpui-material/releases/tag/v0.3.1).

### Components

- Prevent `ButtonGroupVariant::Connected` from borrowing neighbor width on press, and shrink horizontal button padding (down to 4 dp per side) before ellipsizing labels when a fixed-width button is compressed below its preferred width.
- Blur focused `TextField` editors on outside clicks (including supporting text and non-focusable areas) and when disabled, keep focus without transient blur when pressing the built-in clear button, and blur focused `ExposedDropdown` editors on outside dismissal.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.3.1...v0.3.2`](https://github.com/wangdiandao/gpui-material/compare/v0.3.1...v0.3.2)

## 0.3.1 - 2026-11-23

Changes since [v0.3.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.3.0).

### Theme and foundation

- Expose Material 3 custom colors and harmonization behind `dynamic-color` (`CustomColorGroup`, `harmonize_color`, `ColorScheme::custom_color`, and `ColorScheme::custom_color_with_contrast`).
- Add ergonomic M3 helpers: `Argb::{from_rgba, with_alpha, alpha, red, green, blue}`, `ColorRole::on_role`, `ColorScheme::with_color`, `MaterialTheme::{with_colors, with_typography, with_motion, with_layout, with_density, with_direction}`, `CornerShape::{uniform, top, bottom, start, end}`, and `ThemeScope::density`.
- Support `Home`/`End` in `move_roving_focus` (unifying keyboard navigation across `NavigationDrawer`, `Stepper`, `List`, `Menu`, `RadioGroup`, `ButtonGroup`, `Toolbar`, and `FabMenu`) and `Home`/`End`/`PageUp`/`PageDown` in `range_semantics` for `Slider`.

### Components

- Add `TextField::show_label(bool)`, density-aware default minimum height with `TextField::min_height(Pixels)`, and `TextField::indicator_width(unfocused, focused)`.
- Add variant shorthand constructors (`filled`, `tonal`, `elevated`, `outlined` on `ToggleButton`; `standard`, `filled`, `tonal`, `outlined` on `IconToggleButton`) and controlled `.loading(bool)` busy state to `ToggleButton` and `IconToggleButton`.
- Add `.show_label(bool)` and `.label_content(...)` to `Checkbox`, `Radio`, and `Switch`, and preserve caller-supplied `Radio::track_focus(&FocusHandle)` handles inside `RadioGroup`.
- Add `Slider::track_focus(RangeThumb, &FocusHandle)` for caller-owned thumb focus handles.
- Support `Backspace`/`Delete` keyboard removal on focused removable `Chip` actions, and add group-level `.tonal(bool)`, `.elevated(bool)`, and `.disabled(bool)` defaults to `ChipGroup`.
- Add `Feed::accessible_label` with `Role::List` semantics and promote `Feed` to `Verified` (62/62 documented components verified in CI), alongside standalone `SupportingPane::new` narrow toggle coverage.
- Fix `NavigationDrawer` font scaling (`NavigationItems::font_scale`), RTL section header/headline alignment, `.divider_before(...)` across `.entries`/`.section`/`.push_section`, and icon tint inheritance (`.inherit_color()`).
- Add `List::{accessible_label, item}`, `ListItem::tone(SemanticTone)`, desktop secondary click (`MouseButton::Right`) and `contextmenu` key triggering for `ListItem::on_long_press`, caller `.track_focus` preservation in `List` and `ListSection`, `.track_focus` / `.interaction_source` across `SwitchTile`, `CheckboxTile`, `RadioTile`, `SliderTile`, and `ChoiceTile`, `ChoiceTile` accessible value description, and `.trailing(...)` on `CheckboxTile` and `RadioTile`.
- Add `Badge::{visible, offset}` and scaled-font `min_h` fix, `Card::{content_padding, gap, accessible_label}` with rounded child clipping, `Text::{align, max_lines, color_override}`, public `Icon::{inherit_color, color_override}`, and `DropTarget::{track_focus, interaction_source}` with disabled `Role::Button` preservation, `ThemeScope` action binding, and dynamic corner radii.

### Extras

- Add `SemanticTone` support to `ButtonGroup`, `ButtonGroupItem`, and `SplitButton`; fix `Toolbar` and `CaptionButtons` focus ring tokens to `ColorRole::Secondary`; add `ToolbarAction::with_icon` and overflow menu icons; add `SearchView` `Home`/`End` and input-`Down` navigation plus `SearchState::trigger_focus` and `SearchBar::track_focus`; add `TimePicker` dialog options, `DatePicker`/`TimePicker::disabled`, and `DatePickerState`/`TimePickerState::trigger_focus`; add `CaptionButtonLabels` localization for `CaptionButtons` and `TitleBar`.

### Overlays and menus

- Enhance `Menu::context()` and `MaterialElementExt::context_menu(...)` to open at the secondary-click cursor position (viewport-clamped, repositioning on subsequent right-clicks), avoid hijacking trigger `Enter`/`Space` actions, and support `Shift+F10` and `ContextMenu` keyboard triggers; add lazy builders `Menu::new_with` and `MaterialElementExt::context_menu_with`, plus `Menu::disabled(bool)`.
- Add `Sheet::show_header(bool)` and apply `Sheet::max_width(Pixels)` to side sheets as well as bottom sheets (keeping the 400 dp side-sheet default).
- Add `Dialog::confirm_disabled(bool)`, `Dialog::confirm_loading(bool)`, `DialogState::focus_handle()`, and `DialogState::scroll_handle()`.
- Add `Snackbar::dismiss_label(...)`, `SnackbarHost::pending_len()`, `SnackbarHost::clear_queue(cx)`, and pause timed snackbar auto-dismiss while hovered or focused.
- Add `Tooltip::show_delay(Duration)` and `Tooltip::hide_delay(Duration)` overrides.

### Gallery

- Reorganize the Gallery around top-level `Components`, `Styles`, and `Examples` sections with a grouped Material 3 sidebar catalog, an interactive Overview landing page (hero shapes, live theme preset swatches, interactive controls, and grouped component cards), dedicated `Color` (with click-to-copy hex swatches), `Typography`, `Shape` (with interactive 35-shape inspector), and `Motion` style reference pages, and a status bar displaying the active theme and package version while keeping existing `Story` IDs compatible.
- Redesign all 50 component pages around a `Live preview | Specs` layout with a local `ThemeScope` preview canvas, declarative `Configuration` card (scenarios, controls, and reset), live Rust `Code` snippet card with copy action, and lazy-loaded full `Specs` views, plus a live breakpoint badge on the `Adaptive layout` example page.

### Performance

- Guard no-op state updates against redundant `cx.notify()` and `window.refresh()` calls across Foundation theme updates (`set_material_theme`, `set_window_material_theme`), Components (`PullToRefreshState`, `SwipeToDismissState`, `BottomSheetState`, `Tooltip`, `ExposedDropdownState`, `AppBarScrollState`), and Extras (`SearchScrollState`, `ToolbarScrollState`, `ScrollFieldState`, `DatePickerState`, `TimePickerState`).
- Virtualize the Gallery component catalog with `gpui::list`, cache filtered catalog indices on search input changes, and skip no-op navigation and window-move notifications, cutting Gallery shell frame overhead by 58%–75% in the Release `perf_bench` suite.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.3.0...v0.3.1`](https://github.com/wangdiandao/gpui-material/compare/v0.3.0...v0.3.1)

## 0.3.0 - 2026-11-22

Changes since [v0.2.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.2.0).

### API and migration

- **Breaking**: Rename the optional `windows-chrome` Cargo feature and `gpui_material::windows_chrome` module to `window-chrome` and `gpui_material::window_chrome` across `gpui-material-extras`, `gpui-material`, and `gpui-material-gallery`, and remove the Windows-only compilation gate.
- **Breaking**: `IconName` adds `IconName::Visibility` and `IconName::VisibilityOff`. Update exhaustive `IconName` matches to cover the new variants, or add a fallback arm.

### Window chrome and cross-platform defaults

- Add cross-platform `window_chrome` support covering Windows native hit testing and Snap Layouts, macOS native traffic-light centering (`title_bar_window_options_with_height`) and leading inset spacing, and Linux `Decorations::Client` / `Decorations::Server` + `WindowControls` integration.
- Expand `TitleBar` and `CaptionButtons` with customizable `.height(...)`, `.title(...)`, `.title_role(...)`, `.title_font(...)`, `.title_font_family(...)`, `.title_font_size(...)`, `.leading(...)`, `.trailing(...)`, `.traffic_light_padding(...)`, `.colors(TitleBarColors)`, `.caption_colors(CaptionButtonColors)`, `.caption_button_width(...)`, `.show_caption_buttons(...)`, `.on_close(...)`, and `.platform(ChromePlatform)`, replacing hardcoded `"Segoe UI"` and `"Segoe Fluent Icons"` with Material theme typography and vector caption icons.
- Update `FontFamilies::default()` in `gpui-material-theme` with cross-platform Latin and CJK fallbacks (`SF Pro Text`, `Segoe UI`, `Noto Sans`, `PingFang SC`, `Microsoft YaHei UI`, `Noto Sans CJK SC`) and enable `cargo gallery --window-chrome` on all desktop targets.

### Components

- Add `ButtonTone` (`Default`, `Danger`, `Success`, `Warning`, `Info`) semantic shortcuts to `Button`, `ToggleButton`, `IconButton`, and `IconToggleButton` while preserving per-instance `ButtonColors` and `ButtonBorder` precedence.
- Promote `SemanticTone` to core (retaining `pub type ButtonTone = SemanticTone;`) and propagate `.tone(SemanticTone)` across `Badge`, `Chip`, `Dialog` (`.confirm_tone`), `MenuItem` (plus `.destructive()`), `Snackbar`, `LinearProgress`, and `CircularProgress`; add `Badge::{standalone_label, standalone_count, color_role}`, `Dialog::{alert, on_confirm}`, `MenuItem::{shortcut, divider}`, `SnackbarHost::{push_message, replace}`, `Tooltip::shortcut`, variant/typography shorthands on `Button`, `IconButton`, `Card`, `Chip`, `TextField`, and `Text` (including `.muted()`), and the fluent postfix `MaterialElementExt` trait (`.badge_dot()`, `.badge_label(...)`, `.badge_count(...)`, and with `feedback`: `.tooltip(...)`, `.context_menu(...)`).
- Add `.track_focus(&FocusHandle)` to `Chip`, `Checkbox`, `Radio`, `Switch`, and `Card`, preserve `ThemeScope` in toggle and selection/list/card action callbacks, match disabled label opacity and single-line truncation across `Checkbox`, `Radio`, and `Switch`, clip split `Chip` primary and removal action feedback along the interior seam, and keep overlapping range `Slider` thumb selection responsive after zero-delta drag moves.
- Add core `Avatar` display component (`initials`, `icon`, `image` with `.fallback`, `custom`, `AvatarSize`, `AvatarShape`, `AvatarColors`) and overlapping `AvatarGroup` stack with uniform sizing, surface-matched cutout rings, `+N` overflow truncation, RTL mirroring, and summary accessibility labels.
- Add core presentational `EmptyState` layout shell with an optional decorative icon container (`MaterialShape` polygon or `CornerShape` backdrop) or custom `.visual`, title, supporting copy/content, centered RTL-aware primary/secondary action slots, and configurable `.max_width` / `.title_role`.
- Add four M3E convenience components without new feature-group dependency edges: in-flow `Banner` (`feedback`, with `SemanticTone`, actions, dismiss, and `Role::Status`/`Role::Alert`), controlled `ChipGroup` (`selection`, with `Single`/`SingleRequired`/`Multiple` selection, `.single_select`, wrapping/scrollable layout, and roving focus), core `Skeleton` (`rect`/`text_line`/`circle`/`shape` placeholders on `LoopClock` + `is_bounds_visible` with zero offscreen/reduced-motion frames), and width-responsive `Breadcrumbs` (`navigation`, collapsing middle segments into an anchored Material `Menu`).
- Add `ButtonGroup::connected`, `.single_select`, and `.single_optional_select` ergonomics shortcuts to `gpui-material-extras` (`expressive-groups`).
- Add `DropTarget` (`surfaces` feature) for external OS file drops (`ExternalPaths`) and typed in-app GPUI drag payloads with validation feedback and optional click/keyboard activation.
- Add `Stepper` (`navigation` feature) with horizontal and vertical orientations, `StepStatus`, `.active_step`, `.non_linear`, RTL mirroring, and roving keyboard navigation.
- Add standalone `NavigationDrawer` (`navigation` feature) with Standard and Modal (side-sheet) modes, sections, headers, dividers, 56 dp pill indicators, and roving vertical navigation.
- Add `BottomAppBar` (`navigation` feature) with 80 dp Material styling, action and trailing FAB slots, `Scaffold::bottom_bar` compatibility, and `AppBarScrollBehavior` / `AppBarScrollState` hide-on-scroll support.
- Add settings convenience tiles `SwitchTile`, `CheckboxTile`, `RadioTile`, `SliderTile` (`surfaces` + `selection`), `ChoiceTile` / `ChoiceOption` (`surfaces` + `feedback`), and `ListSection` / `ListSectionItem` (`surfaces`) with optional `LabelMedium` section headings, true M3E Segmented grouped corner geometry (`16/4`, 2 dp gap), and unified vertical roving focus.
- Add `Button::loading(bool)` and `IconButton::loading(bool)` (`actions` feature, no dependency on `feedback`) with busy accessibility semantics, activation suppression, resting-width preservation, and an inline Material circular spinner respecting `is_bounds_visible` and `reduced_motion`.
- Bundle official Material Symbols Outlined `IconName::Visibility` and `IconName::VisibilityOff` (both fill variants) from the pinned upstream revision.
- Fix `Sheet::expandable` drag handle creating an unlabeled keyboard tab stop, delay `Tooltip` motion sampling until its trigger anchor is measured, prevent `SnackbarHost` first-frame zero-width layout and bound exiting queue growth under reduced motion, and defer render-time transition notifications across `NavigationRail`, `AdaptiveNavigation`, and `AdaptivePaneState`.

### Inputs

- Add `TextFieldObfuscationMode` (`Hidden`, `Visible`) and `TextField::obfuscation_mode(...)` for `TextField::secure` visibility toggles, re-export `TextFieldMaskPattern` through the `inputs` feature facade, and add Gallery examples and tests covering password visibility toggling, structured mask patterns, and pre-commit validation.
- Add `TextField::clearable(bool)` (`.clear_label(...)`) and `TextField::visibility_toggle(visible, on_toggle)` (`.visibility_labels(show, hide)`) inside the `inputs` feature without adding a dependency on `actions`, automatically syncing secure obfuscation mode and preserving focus.
- Add `ExposedDropdown::with_shared_options` for `O(1)` `Rc<[DropdownOption]>` option sharing, accelerate dropdown filtering with zero-allocation ASCII case-insensitive matching and cached active indices, reserve trailing inset for `TextField` resting labels when `.trailing(...)` is present, and cache per-frame character counts.

### Performance, theme, foundation, and symbols

- Store all 61 Material color roles inline in `ColorScheme` for allocation-free `O(1)` lookups and blending, expose `ColorScheme::baseline`, `appearance`, and `color` as `const fn`, and preserve the compact `{ appearance, overrides }` `serde` format.
- Cache resolved system and custom `Font` family descriptors and letter-spaced `LineLayout` runs in `gpui-material-foundation`, cache tessellated `Shape` stroke paths and transparent `Surface` rounded feedback geometry, prune finished ripples before `Escape` cancel checks, and expose `elevation_shadow_pair` for allocation-free canvas shadow painting.
- Accelerate `clipped_ripple` with precomputed 64-gon unit-circle normals and inscribed-disk / triangle-AABB fast paths.
- Add `const fn` constructors and accessors `SymbolAxes::new`, `SymbolAxes::is_filled`, and `SymbolAxes::get_weight` in `gpui-material-design-symbols`, and cache outlined SVG bytes by `(codepoint, axes)` in `SymbolFont::svg_data` so repeated lookups and alias symbols share a single `Arc<[u8]>`.
- Snapshot `Menu` exit rows lazily, short-circuit `AdaptivePaneState` history resolution once all three pane roles are assigned, replace per-frame multi-pane geometry `Vec` allocations with stack arrays, and avoid redundant root layout passes and focus map clones in `AdaptiveNavigation`, `AppBar`, `Scaffold`, and `NavigationItems`.
- Binary-search single-line ellipsis truncation in `Text`, deduplicate `ExtendedFab` label shaping, reuse cached rounded feedback geometry and stack-allocated `elevation_shadow_pair` shadows across `Button`, `Chip`, `Card`, `ListItem`, and selection ripples, add static corner and line-count fast paths in `ListItem`, reuse active `DisplayScrollbar` fade wake timers across intermediate scroll frames, predefine `const` `Progress` easing curves, and skip redundant `SwipeToDismiss` width notifications when settled at rest.
- Optimize `gpui-material-extras` runtime hot paths: release `SearchState` result focus handles when returning to idle, replace `O(N)` search result focus scans with `O(1)` scope checks, skip redundant `SearchView` and `DatePicker` state updates when idle, cache monthly calendar day IDs and accessible labels alongside static day, two-digit, and dial-mark tables, reuse active `ScrollField` settle timers across rapid scroll events, precompute contained `Carousel` keylines once per layout and share measured layouts without extra next-frame re-renders, skip zero-radius `CarouselParallax` corner paths, preserve `ButtonGroup` focus handles and cached label widths across unchanged renders, and gate `Toolbar` footprint animation frame requests on `exit_direction.is_some()`.

### Gallery

- Lazily instantiate Gallery story views on first visit while retaining visited story state, scope `ModalExamples` entity creation to the active story (`Dialog` vs `Sheets`), exclude the desktop `Gallery` shell from `wasm32` builds, and consolidate Gallery tests into a single test binary.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.2.0...v0.3.0`](https://github.com/wangdiandao/gpui-material/compare/v0.2.0...v0.3.0)

## 0.2.0 - 2026-11-21

Changes since [v0.1.2](https://github.com/wangdiandao/gpui-material/releases/tag/v0.1.2).

### API and migration

- Update exhaustive `ColorRole` matches to cover the nine new semantic status roles (`Info`, `OnInfo`, `InfoContainer`, `Success`, `OnSuccess`, `SuccessContainer`, `Warning`, `OnWarning`, and `WarningContainer`).
- Lower the workspace minimum supported Rust version (`rust-version`) from `1.99.1` to `1.95.0` and set `default-features = false` on the workspace `gpui-material-components` dependency so Cargo versions below `1.99` can evaluate workspace inheritance.

### Dependencies

- Allow downstream applications to resolve compatible versions of internal dependencies (`polymorpher`, `material-color-utils`, and `serde_json` dev-dependency) at or above the existing minimums while keeping public GPUI/Base and workspace lockstep pins exact.

### Modular compilation

- Partition `gpui-material-components` into coarse feature groups (`actions`, `selection`, `inputs`, `surfaces`, `feedback`, and `navigation`, with `default = ["full"]` for backwards compatibility), forward them through `gpui-material`, and wire each `gpui-material-extras` family to enable only the core groups it uses.

### Performance

- Add a repeatable locked Release benchmark suite (`perf_bench` in `gpui-material-gallery`) covering `Button`, `TextField`, complex virtualized lists, navigation chrome, and animated indicators while separating GPUI engine baseline, isolated component overhead, standalone story cost, and Gallery shell overhead.

### Shapes

- Add the 35-shape Material 3 Expressive `MaterialShape` catalog in `gpui-material-theme` and reusable `ShapePolygon`, `ShapeFit`, `ShapeMorph`, and `ShapeMorphSequence` adapters in `gpui-material-foundation` (re-exported from `gpui-material`), consolidating `LoadingIndicator` onto Foundation and removing the direct `polymorpher` dependency from `gpui-material-components`.
- Add geometric shape clipping (`Shape::clip_path`, `clip_rect`, `clip_disc`, `clip_convex_polygon`, `exterior_mask`, and paint helpers), stroke/shadow painting (`fill_path`, `stroke_path`, `paint_stroke`, `paint_shadow`), and extended hit testing (`hit_test`, `intersects_bounds`).
- Extend `Surface` with `.polygon_shape(...)`, `.shape_fit(...)`, `.shape_clip_backdrop(...)`, and `.shape_hit_test(...)` for non-rectangular Material shapes, EvenOdd backdrop clipping, and shape-aware pointer hit testing.

### Theme and typography

- Add `project_base_theme` and `current_base_theme` (including Material scrollbar and resize-handle tokens), attach a local-theme-aware Material `DisplayScrollbar` renderer and complete `InputEditorStyle` diagnostics to multiline `TextField` editors, preserve window-local overrides in `ThemeScope::bind_action`, and avoid unnecessary redraws of locally overridden windows during application palette transitions.
- Unify the animation lifecycle in `gpui-material-foundation` (`animate_with_status`, `LoopClock`, `RetargetTransition`, `is_bounds_visible`) so keyed channels use a single GPUI entity, mid-flight interruptions preserve spring velocity or shorten tween reversals proportionally, reduced motion settles immediately, and off-screen, clipped, inactive, or hidden animated components pause without scheduling frames.
- Add `ColorScheme::from_seed_with` and `MaterialTheme::from_seed_with` supporting all seven `DynamicVariant` palettes (`TonalSpot`, `Vibrant`, `Expressive`, `Fidelity`, `Content`, `Monochrome`, `Neutral`) and `SpecVersion` (`Spec2021` and `Spec2025`), lightweight seed-based `ThemePreset` recipes, `ColorScheme::blend`, and extended `Info`, `Success`, and `Warning` semantic color roles (and their `On*` and `*Container` pairs).
- Add `Typography::with_text_scale` (default `1.0`, clamped `1.0..=2.0`) and `Typography::style` / `scale_style`, applied across all 15 Material type roles and Base typography projection.
- Animate application palette changes in `set_material_theme` with a retargetable Slow Effects spring that respects reduced motion, and add subtree-level `ThemeScope` and `current_material_theme` with overlay inheritance that keeps the application Base theme untouched.

### Icons

- Add the optional `gpui-material-design-symbols` companion crate with the full Outlined, Rounded, and Sharp catalog, fill and weight controls, desktop embedding, and asynchronous browser loading.

### Windows

- Add optional custom title bars with native Windows caption behavior and a Gallery demonstration.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.1.2...v0.2.0`](https://github.com/wangdiandao/gpui-material/compare/v0.1.2...v0.2.0)

## 0.1.2 - 2026-11-20

Changes since [v0.1.1](https://github.com/wangdiandao/gpui-material/releases/tag/v0.1.1).

### Dependencies

- Allow downstream applications to resolve compatible versions of `serde`, `web-time`, and `windows` at or above the existing minimums.

### Feedback

- Skip fill triangles outside the Ripple bounds before clipping.
- Refresh the owning view when control feedback changes and skip redraws on redundant release or cancel events.

### Text

- Reuse single-line ellipsis layouts for repeated text and widths.

### Gallery

- Show Material type roles and compare emphasis, font scaling, wrapping, and truncation in the Text story.
- Capture active frame timing in a single Gallery window with the optional frame profiler.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.1.1...v0.1.2`](https://github.com/wangdiandao/gpui-material/compare/v0.1.1...v0.1.2)

## 0.1.1 - 2026-11-16

Changes since [v0.1.0](https://github.com/wangdiandao/gpui-material/releases/tag/v0.1.0).

### API and dependency migration

- Match direct Base imports to 0.10.0 and retain GPUI 0.3.12.
- Add exhaustive-match arms for `AppBarVariant::TwoRows`, `DatePickerVariant::FullScreen`, `SearchViewVariant::FullScreenContained`, and `TimePickerVariant::Scroll`.
- Changed keyboard and accessibility slider adjustments now emit `Change` followed by `Release`. Update subscribers that interpreted `Release` as pointer-only.

### Components

- Use retained bottom-sheet stops, configurable drag and keyboard actions, and a measured Standard sheet slot in Scaffold.
- Compose standalone dial, text input, and wrapping time wheels or combine them with configurable standard and vibrant time picker dialogs.
- Customize adaptive navigation types, animated visibility, and the bar or rail layout while keeping destination selection and focus across width changes.
- Compose date pickers with customizable anchors, panels, dialog actions and state colors. Control the displayed month, partial range, display mode, and year availability.
- Compose Contained and Docked search with configurable editor slots, grouped virtual results, motion, appearance, and scroll behavior.
- Compose tabs with leading icons, custom content and badges, configurable indicators and dividers, and external scroll handles.
- Control Navigation Rail transitions and configure destination content, indicator padding, rail layout, and modal appearance and dismissal.
- Customize docked and detached side sheets with independent header and footer slots, typed dismissal, and per-instance appearance.
- Compose docked and floating toolbars with editable content, independently expandable slots, instance appearance, and retained scroll and settling behavior.
- Add Pull to Refresh for scrollable content with a controlled refresh request, gesture thresholds, and a replaceable Material loading indicator.
- Control FAB menu expansion and configure trigger animation, item content, palettes, and logical alignment.
- Compose adaptive layouts with up to three panes, resizable anchored separators, reflow and levitation, and retained transitions and navigation history.
- Compose dialog slots or a custom modal shell, configure instance appearance and dismissal, observe close reasons, and open optional native dialog windows.
- Center short navigation bar destinations, mix icon positions, add custom labels and badges, and customize colors and observe interactions per item.
- Customize mixed Button Group members, Connected segment shapes, weighted layout and press expansion, and controlled overflow.
- Use text-only and custom-content Extended FABs with controlled expansion, visibility motion, and per-instance appearance and interaction observation.
- Compose Standard and Segmented lists with custom row slots, checked and expandable rows, long-press actions, swipe dismissal, and per-state appearance.
- Attach Material Labels with custom content and caller-controlled persistent or shared interaction visibility.
- Compose custom clickable, selectable and checked Surfaces with inherited content colors, explicit shape and border, and configurable interaction feedback.
- Compose exposed dropdowns with custom editors, anchors and options, caller-controlled visibility, and configurable popup size, scroll state and appearance.
- Add display-only scrollbars with per-axis viewport tracking, custom geometry and colors, and configurable fading.
- Customize both Split Button segments and use a menu, independent command, or controlled toggle for the trailing segment.
- Configure carousel layout and fling behavior, read and control the retained item position, and apply standalone scroll parallax to custom content.
- Customize Snackbar content, controls, layout, and appearance, and observe action or dismissal results from the queue.
- Add customizable TwoRows app bars, logical multiline headings and logo slots, retained scroll strategies, and responsive app bar action rows and columns.
- Compose Chips with custom content and Input avatars, apply Expressive Tonal presets and per-state appearance, and observe their interactions.
- Reverse vertical sliders and customize tracks, individual handles, colors, markers, value indicators, and interaction observation.
- Customize linear and circular progress strokes, gaps, and wave motion, and resize or replace the linear stop marker.
- Customize Card shape, border, colors, and per-state elevation, and observe shared interactions.
- Customize Checkbox state colors and the mark and outline strokes, and observe interaction through a shared source.
- Customize selected, unselected, and disabled radio indicator colors and observe shared radio interactions.
- Supply measured progress, custom morph shapes, and instance colors and container corners for Loading Indicators.
- Position Scaffold FABs at the start, center, end, or over the bottom bar. Resolve content insets against measured bars and rail space.
- Set divider thickness and color for each horizontal or vertical rule. A zero thickness selects a one-device-pixel hairline.
- Compose text fields with configurable label placement, leading and trailing elements, value affixes, custom hints and supporting content, and required, invalid, and character count presentation.
- Observe Button and ToggleButton interaction changes through an optional shared interaction source.
- Customize IconButton and IconToggleButton shapes, colors, and outlines, and observe their interactions through a shared source.
- Set text-field colors, shape, content padding and input typography per instance, observe the Base editor's laid-out geometry, and share field interaction state.
- Customize Button and ToggleButton content, shapes, colors, borders, padding, and elevations per instance.
- Render standalone and anchored badges with custom content and per-instance colors.
- Select values with the standalone `date-time` scroll field, with caller-owned selection, custom rows, and accessible value descriptions.
- Compose a standalone `Scrim` with window-theme or custom color, adjustable opacity, and optional accessible dismissal.
- Customize FAB appearance and observe its interactions. Control FAB visibility with a logical scale pivot and independent scale and opacity motion.
- Add SwipeToDismiss for caller-owned content with horizontal gestures, logical direction, and accessible dismissal commands.
- Add the vertical drag handle with per-state appearance, shared interactions, and caller-controlled pane resizing.
- Show persistent rich tooltips with caller-owned visibility and customizable focus, content, placement, caret and appearance.
- Customize switch thumb content and individual state colors, and observe switch interactions through a shared source.

### Gallery

- The GPUI Material Gallery uses the project logo as its Windows application icon.

### Menus

- Add the Vibrant menu palette, styled groups and rows, custom popup content, positioning and an external scroll handle.
- Control menu visibility from application state, handle dismissal requests, and customize menu-item content while retaining keyboard navigation and accessible item names.

### Distribution

- The Gallery now ships as source. Run `cargo gallery` from a checkout.
- Use GPUI Kit's Base 0.10.0 with its paired GPUI 0.3.12 snapshot. Downstream apps that import Base directly must match the new Base pin. The Base slider handles Windows UI Automation RangeValue SetValue.

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.1.0...v0.1.1`](https://github.com/wangdiandao/gpui-material/compare/v0.1.0...v0.1.1)

## 0.1.0 - 2026-11-15

Changes since [`v0.0.4`](https://github.com/wangdiandao/gpui-material/releases/tag/v0.0.4).

### Breaking changes

- `IconName` adds `DarkMode`, `LightMode`, `LeftPanelClose`, and `LeftPanelOpen`. Handle the new variants in exhaustive matches, or add a fallback if they can share the same behavior. [#221](https://github.com/wangdiandao/gpui-material/pull/221)

### Gallery and components

- Reuse the Material Gallery catalog or a single interactive story from the source checkout in another GPUI host, including WebAssembly builds. [#238](https://github.com/wangdiandao/gpui-material/pull/238)
- Browse component previews with a searchable catalog and a dedicated compact-window layout. The Gallery app bar provides theme controls and opens the project repository. [#227](https://github.com/wangdiandao/gpui-material/pull/227)
- Keep the docked search button fully visible in a vertical toolbar and align carousel scrolling with the painted positions at the trailing edge. [#221](https://github.com/wangdiandao/gpui-material/pull/221), [#227](https://github.com/wangdiandao/gpui-material/pull/227)
- Keep exposed dropdown interactions inside their visible hit areas. Opening from the trailing control, selecting an option, and dismissing outside the menu follow their respective pointer paths. [#233](https://github.com/wangdiandao/gpui-material/pull/233)

### Search and text fields

- Virtualize large search result and dropdown option lists while preserving item identity, keyboard navigation, and focus. Refresh measured rows when fonts change. [#229](https://github.com/wangdiandao/gpui-material/pull/229)
- Apply the Material window palette to Base-backed editors in that window while preserving the app-level Base theme. [#229](https://github.com/wangdiandao/gpui-material/pull/229)
- Hide the caret in selection-only dropdowns while retaining keyboard focus. [#227](https://github.com/wangdiandao/gpui-material/pull/227)

### Motion

- Apply the target value immediately when custom spring stiffness cannot produce a valid duration. [#227](https://github.com/wangdiandao/gpui-material/pull/227)

### Integration and distribution

- Install the Material facade from crates.io with `gpui-material = "0.1.0"`. The facade continues to expose the same GPUI and Base package types.
- Document the supported facade, optional features, and migration from the `0.0.4` source checkout. Virtualized lists can track caller-owned row focus through `ListItem::track_focus`. [#215](https://github.com/wangdiandao/gpui-material/pull/215), [#229](https://github.com/wangdiandao/gpui-material/pull/229)
- Package the Windows x64 Gallery as a standalone ZIP with a SHA-256 checksum, locked runtime dependency inventory, and bundled licenses. [#216](https://github.com/wangdiandao/gpui-material/pull/216), [#217](https://github.com/wangdiandao/gpui-material/pull/217)

### Contributors

- [@wangdiandao](https://github.com/wangdiandao)

**Full Changelog** [`v0.0.4...v0.1.0`](https://github.com/wangdiandao/gpui-material/compare/v0.0.4...v0.1.0)
