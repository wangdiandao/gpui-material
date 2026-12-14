# Components

English | [中文](component.zh.md)

Core components are exported from `gpui_material` (default `full` feature). Full builder signatures live on [docs.rs](https://docs.rs/gpui-material/latest/gpui_material/); run `cargo gallery` for interactive examples. Design follows the [pinned Material 3 specification](design-sources.md#material-specification) ([snapshot index](material-snapshot.md)).

<a id="操作与选择"></a>

## Actions and selection

| Component | Highlights | Spec |
| --- | --- | --- |
| `Button`, `ToggleButton` | Filled, Tonal, Elevated, Outlined, Text; XS–XL, round/square, `SemanticTone`, `.loading(bool)`. | [Buttons](https://m3.material.io/components/buttons/overview) |
| `IconButton`, `IconToggleButton` | Standard, Filled, Tonal, Outlined; selectable widths, sizes, `SemanticTone`, `.loading(bool)`. | [Icon buttons](https://m3.material.io/components/icon-buttons/overview) |
| `Fab`, `ExtendedFab`, `FloatingAction` | Small, Medium, Large; controlled `.visible(bool)`, `.expanded(bool)`, and corner anchor. | [FAB](https://m3.material.io/components/floating-action-button/overview) |
| `Checkbox` | Unchecked, checked, indeterminate, error, and disabled states. | [Checkbox](https://m3.material.io/components/checkbox/overview) |
| `Radio`, `RadioGroup` | Exclusive selection with single roving Tab stop and RTL arrow navigation. | [Radio](https://m3.material.io/components/radio-button/specs) |
| `Switch` | Controlled on/off toggle with optional thumb icons or custom thumb content. | [Switch](https://m3.material.io/components/switch/overview) |
| `Chip`, `ChipGroup` | Assist, Filter, Input, Suggestion; outlined/elevated/tonal, removable, wrapping or scrollable groups. | [Chips](https://m3.material.io/components/chips/overview) |
| `Slider` | Single, centered, and range; horizontal/vertical, ticks, stops, and value indicator. | [Sliders](https://m3.material.io/components/sliders/specs) |

<a id="内容与反馈"></a>

## Content and feedback

| Component | Highlights | Spec |
| --- | --- | --- |
| `Text`, `Icon` | 15 `TypeRole` shorthands, truncation, monospace; embedded Material Symbols with RTL mirroring. | [Typography](https://m3.material.io/styles/typography/overview) |
| `Surface`, `MaterialShapeView` | Passive or interactive themed surfaces; all 35 Expressive `MaterialShape` polygons. | [Shape](https://m3.material.io/styles/shape/overview-principles) |
| `Card` | Elevated, Filled, Outlined; static or actionable. | [Cards](https://m3.material.io/components/cards/specs) |
| `List`, `ListItem`, `ListSection` | Standard/segmented lists and sections with leading/trailing slots. | [Lists](https://m3.material.io/components/lists/overview) |
| `SwitchTile`, `CheckboxTile`, `RadioTile`, `SliderTile`, `ChoiceTile` | Ready-made settings rows for toggles, sliders, and anchored menus. | [Lists](https://m3.material.io/components/lists/overview) |
| `DropTarget`, `SwipeToDismiss` | OS file / typed in-app drag-and-drop; horizontal swipe dismissal. | [Gestures](https://m3.material.io/foundations/interaction/gestures) |
| `Divider`, `Badge`, `Avatar`, `AvatarGroup` | Horizontal/vertical dividers, dot/count badges, avatars, and `+N` avatar stacks. | [Badges](https://m3.material.io/components/badges/overview) |
| `EmptyView`, `Skeleton` | Empty-state layouts and pulse loading placeholders (0 fps offscreen). | [Progress](https://m3.material.io/components/progress-indicators/overview) |
| `Scrollbar`, `DisplayScrollbar` | Interactive Material scrollbar (`gpui-base`) and read-only indicator. | [Compose](https://developer.android.com/reference/kotlin/androidx/compose/material3/nonInteractiveScrollbar.composable) |
| `LinearProgress`, `CircularProgress`, `LoadingIndicator`, `PullToRefresh` | Straight and wavy progress, morphing Expressive loader, and pull-to-refresh. | [Progress](https://m3.material.io/components/progress-indicators/overview) |
| `Banner`, `Snackbar`, `SnackbarHost` | Inline semantic callout banners and queued snackbar notifications. | [Snackbars](https://m3.material.io/components/snackbar/specs) |

<a id="输入与浮层"></a>

## Input and overlays

| Component | Highlights | Spec |
| --- | --- | --- |
| `TextField` | Filled/Outlined, single/multiline, secure password toggle, clearable, validation, IME. | [Text fields](https://m3.material.io/components/text-fields/overview) |
| `ExposedDropdown` | Editable filtering or select-only dropdown with virtualized options. | [Menus](https://m3.material.io/components/menus/overview) |
| `Menu`, `Popover` | Anchored/context menus (sections, shortcuts, submenus) and non-modal popovers. | [Menus](https://m3.material.io/components/menus/overview) |
| `Tooltip`, `Label`, `Scrim` | Plain/rich transient or persistent tooltips, control-anchored labels, and backdrops. | [Tooltips](https://m3.material.io/components/tooltips/overview) |
| `Dialog` | Alert, basic, adaptive full-screen, unstructured modal, and native dialog windows. | [Dialogs](https://m3.material.io/components/dialogs/overview) |
| `Sheet` | Standard and modal bottom sheets (peek/expanded) and start/end side sheets. | [Sheets](https://m3.material.io/components/bottom-sheets/overview) |

<a id="导航与自适应布局"></a>

## Navigation and layout

| Component | Highlights | Spec |
| --- | --- | --- |
| `AppBar`, `BottomAppBar` | Small, Centered, MediumFlexible, LargeFlexible, TwoRows top bars; 80 dp bottom app bar. | [App bars](https://m3.material.io/components/app-bars/overview) |
| `Tabs`, `Stepper`, `Breadcrumbs` | Primary/Secondary sliding tabs, linear/non-linear steppers, collapsing path breadcrumbs. | [Tabs](https://m3.material.io/components/tabs/overview) |
| `NavigationBar`, `NavigationRail`, `NavigationDrawer` | Short nav bar, collapsed/expanded/modal rail, and standard/modal drawers. | [Navigation](https://m3.material.io/components/navigation-rail/overview) |
| `Scaffold`, `AdaptiveNavigation` | Automatic slot insets and breakpoint switching between bar and rail. | [Scaffold](https://m3.material.io/foundations/layout/scaffold/overview) |
| `AdaptivePaneLayout`, `ListDetail`, `SupportingPane`, `Feed` | Canonical responsive multi-pane layouts with resize handles and history. | [Canonical](https://m3.material.io/foundations/layout/canonical-examples/overview) |
| `SplitPane`, `VerticalDragHandle` | Nestable horizontal/vertical split panes with keyboard resize and RTL support. | [Layout](https://m3.material.io/foundations/layout/understanding-layout/parts-of-layout) |

<a id="可选组件"></a>

## Optional components

Disable default features on `gpui-material` to pick individual core groups (`display`, `actions`, `selection`, `inputs`, `surfaces`, `settings-tiles`, `feedback`, `navigation`), or add optional families below:

| Feature | Components | Highlights | Spec |
| --- | --- | --- | --- |
| `window-chrome` | `TitleBar`, `CaptionButtons`, `MenuBar` | Cross-platform custom title bar and desktop menu bar (`gpui_material::window_chrome`). | [Windows](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) |
| `search` | `SearchBar`, `SearchView` | Inline, docked, full-screen, and contained search with virtualized results. | [Search](https://m3.material.io/components/search/overview) |
| `expressive-groups` | `ButtonGroup`, `SplitButton` | Standard/connected groups with overflow & sliding indicator; split action buttons. | [Button groups](https://m3.material.io/components/button-groups/overview) |
| `toolbars` | `Toolbar`, `FabMenu` | Floating/docked toolbars with scroll collapse; expandable FAB menus. | [Toolbars](https://m3.material.io/components/toolbars/overview) |
| `date-time` | `DatePicker`, `TimePicker`, `TimePickerDialog`, `TimeScroll`, `ScrollField` | Docked/modal/range date pickers; dial/input/scroll time pickers (`gpui_material::date_time`). | [Date pickers](https://m3.material.io/components/date-pickers/overview) |
| `carousel` | `Carousel`, `CarouselParallax` | Six M3 carousel layouts and standalone scroll parallax. | [Carousel](https://m3.material.io/components/carousel/overview) |
| `data-views` | `DataTable`, `Tree`, `VirtualList` | Sortable/resizable virtualized tables, trees, and lists (`gpui_material::data_views`). | [Lists](https://m3.material.io/components/lists/overview) |
| `disclosure` | `Collapsible`, `Accordion`, `Pagination` | Expandable sections, standard/segmented accordions, and page bars. | [Lists](https://m3.material.io/components/lists/overview) |
| `command-palette` | `CommandPalette` | `Ctrl+K` / `Cmd+K` modal command palette with grouped filtering and shortcuts. | [Dialogs](https://m3.material.io/components/dialogs/overview) |
| `specialized-inputs` | `Combobox`, `NumberInput`, `OtpInput`, `ColorPicker` | Tag combobox, numeric stepper, OTP slots, and 2D HSV/hex color picker. | [Text fields](https://m3.material.io/components/text-fields/overview) |
| `rich-text` | `SelectableText`, `RichText` | Drag-selectable text (with `SelectableTextGroup`) and themed Markdown/HTML viewer. | [Typography](https://m3.material.io/styles/typography/overview) |

<a id="跨平台窗口标题栏"></a>

### Window chrome

Enable `window-chrome` to render custom title bars and menu bars across Windows, macOS, and Linux (`gpui_material::window_chrome`).

```rust
use gpui::WindowOptions;
use gpui_material::window_chrome::{MenuBar, TitleBar, title_bar_window_options};

let options = title_bar_window_options(WindowOptions::default());
// Mount at the top of your root view:
let bar = TitleBar::new("title-bar")
    .leading(MenuBar::new("app-menu"))
    .title("GPUI Material");
```

- **Windows** — Vector minimize/maximize/close buttons wired to GPUI `WindowControlArea` (including Snap Layouts) and `Window::on_window_should_close`.
- **macOS** — Reserves a 78 px physical-left inset for native traffic lights (collapsed in fullscreen) and uses native drag/double-click hooks.
- **Linux** — Respects client vs. server decorations (`Window::window_decorations`), renders CSD caption buttons, and supports `Window::start_window_move()`.
- **MenuBar** — Mount in `TitleBar::leading(...)` or standalone (`gpui_material::MenuBar`); supports hover-scrubbing, roving arrow navigation, RTL mirroring, and `Role::MenuBar`.
