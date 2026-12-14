# 组件概览

[English](component.md) | 中文

核心组件默认通过 `full` feature 从 `gpui_material` 导出。完整构建器签名见 [docs.rs](https://docs.rs/gpui-material/latest/gpui_material/)，运行 `cargo gallery` 可体验全部交互示例。组件设计遵循[锁定的 Material 3 规范](design-sources.zh.md#material-specification)（[站点快照索引](material-snapshot.zh.md)）。

<a id="actions-and-selection"></a>

## 操作与选择

| 组件 | 核心能力 | 规范 |
| --- | --- | --- |
| `Button`, `ToggleButton` | Filled、Tonal、Elevated、Outlined、Text；XS–XL、圆/方形态、`SemanticTone`、`.loading(bool)`。 | [Buttons](https://m3.material.io/components/buttons/overview) |
| `IconButton`, `IconToggleButton` | Standard、Filled、Tonal、Outlined；多尺寸与宽度、`SemanticTone`、`.loading(bool)`。 | [Icon buttons](https://m3.material.io/components/icon-buttons/overview) |
| `Fab`, `ExtendedFab`, `FloatingAction` | Small、Medium、Large；受控 `.visible(bool)`、`.expanded(bool)` 与视口角锚定。 | [FAB](https://m3.material.io/components/floating-action-button/overview) |
| `Checkbox` | 未选中、选中、半选、错误与禁用状态。 | [Checkbox](https://m3.material.io/components/checkbox/overview) |
| `Radio`, `RadioGroup` | 单选组，单一 Tab 停靠点与 RTL 方向键导航。 | [Radio](https://m3.material.io/components/radio-button/specs) |
| `Switch` | 受控开关，支持滑块图标或自定义滑块内容。 | [Switch](https://m3.material.io/components/switch/overview) |
| `Chip`, `ChipGroup` | Assist、Filter、Input、Suggestion；描边/浮起/色调样式、可移除、换行或滚动分组。 | [Chips](https://m3.material.io/components/chips/overview) |
| `Slider` | 单值、居中与区间滑块；横/纵向、刻度、端点标记与数值气泡。 | [Sliders](https://m3.material.io/components/sliders/specs) |

<a id="content-and-feedback"></a>

## 内容与反馈

| 组件 | 核心能力 | 规范 |
| --- | --- | --- |
| `Text`, `Icon` | 15 级 `TypeRole` 快捷方法、省略截断与等宽；内嵌 Material Symbols 及 RTL 镜像。 | [Typography](https://m3.material.io/styles/typography/overview) |
| `Surface`, `MaterialShapeView` | 静态或可交互主题表面；全部 35 种 Expressive `MaterialShape` 多边形。 | [Shape](https://m3.material.io/styles/shape/overview-principles) |
| `Card` | Elevated、Filled、Outlined；静态与可操作卡片。 | [Cards](https://m3.material.io/components/cards/specs) |
| `List`, `ListItem`, `ListSection` | 标准/分段列表与分组标题，支持前后插槽。 | [Lists](https://m3.material.io/components/lists/overview) |
| `SwitchTile`, `CheckboxTile`, `RadioTile`, `SliderTile`, `ChoiceTile` | 开箱即用的设置页行控件（开关、复选、单选、滑块与选项菜单）。 | [Lists](https://m3.material.io/components/lists/overview) |
| `DropTarget`, `SwipeToDismiss` | 系统文件与应用内类型化拖放；横向滑动移除。 | [Gestures](https://m3.material.io/foundations/interaction/gestures) |
| `Divider`, `Badge`, `Avatar`, `AvatarGroup` | 横/纵分割线、圆点/计数徽标、头像及 `+N` 叠放头像组。 | [Badges](https://m3.material.io/components/badges/overview) |
| `EmptyView`, `Skeleton` | 空状态布局与脉冲骨架屏（离屏 0 fps）。 | [Progress](https://m3.material.io/components/progress-indicators/overview) |
| `Scrollbar`, `DisplayScrollbar` | 可交互 Material 滚动条（`gpui-base`）与只读进度指示条。 | [Compose](https://developer.android.com/reference/kotlin/androidx/compose/material3/nonInteractiveScrollbar.composable) |
| `LinearProgress`, `CircularProgress`, `LoadingIndicator`, `PullToRefresh` | 直线与波浪进度条、Expressive 变形加载器与下拉刷新。 | [Progress](https://m3.material.io/components/progress-indicators/overview) |
| `Banner`, `Snackbar`, `SnackbarHost` | 页面内语义横幅与队列式消息条通知。 | [Snackbars](https://m3.material.io/components/snackbar/specs) |

<a id="input-and-overlays"></a>

## 输入与浮层

| 组件 | 核心能力 | 规范 |
| --- | --- | --- |
| `TextField` | Filled/Outlined、单行/多行、密码显隐、一键清空、校验与 IME 输入法。 | [Text fields](https://m3.material.io/components/text-fields/overview) |
| `ExposedDropdown` | 可输入筛选或纯选择下拉框，选项列表虚拟化。 | [Menus](https://m3.material.io/components/menus/overview) |
| `Menu`, `Popover` | 锚点/右键上下文菜单（分组、快捷键、子菜单）与非模态弹出浮层。 | [Menus](https://m3.material.io/components/menus/overview) |
| `Tooltip`, `Label`, `Scrim` | 普通/富文本瞬态与持久提示、控件锚定标签与背景遮罩。 | [Tooltips](https://m3.material.io/components/tooltips/overview) |
| `Dialog` | 警告框、标准框、自适应全屏框、自由结构模态与原生对话框窗口。 | [Dialogs](https://m3.material.io/components/dialogs/overview) |
| `Sheet` | 标准与模态底部面板（半展/全展）及起止侧边栏。 | [Sheets](https://m3.material.io/components/bottom-sheets/overview) |

<a id="navigation-and-layout"></a>

## 导航与自适应布局

| 组件 | 核心能力 | 规范 |
| --- | --- | --- |
| `AppBar`, `BottomAppBar` | Small、Centered、MediumFlexible、LargeFlexible 与 TwoRows 顶部栏；80 dp 底部应用栏。 | [App bars](https://m3.material.io/components/app-bars/overview) |
| `Tabs`, `Stepper`, `Breadcrumbs` | 主/次滑动指示标签页、线性/非线性步骤条、自动折叠面包屑。 | [Tabs](https://m3.material.io/components/tabs/overview) |
| `NavigationBar`, `NavigationRail`, `NavigationDrawer` | 短导航栏、收起/展开/模态侧边栏、标准与模态导航抽屉。 | [Navigation](https://m3.material.io/components/navigation-rail/overview) |
| `Scaffold`, `AdaptiveNavigation` | 自动扣减槽位安全边距，按窗口宽度在导航栏与侧边栏间切换。 | [Scaffold](https://m3.material.io/foundations/layout/scaffold/overview) |
| `AdaptivePaneLayout`, `ListDetail`, `SupportingPane`, `Feed` | 典型响应式多窗格布局，支持拖拽调宽与返回历史。 | [Canonical](https://m3.material.io/foundations/layout/canonical-examples/overview) |
| `SplitPane`, `VerticalDragHandle` | 可嵌套横/纵向分屏面板，支持键盘调宽与 RTL 镜像。 | [Layout](https://m3.material.io/foundations/layout/understanding-layout/parts-of-layout) |

<a id="optional-components"></a>

## 可选组件

关闭 `gpui-material` 默认 feature 可按需组合核心分组（`display`、`actions`、`selection`、`inputs`、`surfaces`、`settings-tiles`、`feedback`、`navigation`），或按需启用以下可选组件系列：

| Feature | 组件 | 核心能力 | 规范 |
| --- | --- | --- | --- |
| `window-chrome` | `TitleBar`, `CaptionButtons`, `MenuBar` | 跨平台自绘标题栏与桌面菜单栏（`gpui_material::window_chrome`）。 | [Windows](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) |
| `search` | `SearchBar`, `SearchView` | 行内、停靠、全屏与内嵌搜索，虚拟化结果列表。 | [Search](https://m3.material.io/components/search/overview) |
| `expressive-groups` | `ButtonGroup`, `SplitButton` | 标准/连体按钮组（溢出菜单与滑动指示器）与拆分按钮。 | [Button groups](https://m3.material.io/components/button-groups/overview) |
| `toolbars` | `Toolbar`, `FabMenu` | 浮动/停靠工具栏（随滚动收起）与展开式 FAB 菜单。 | [Toolbars](https://m3.material.io/components/toolbars/overview) |
| `date-time` | `DatePicker`, `TimePicker`, `TimePickerDialog`, `TimeScroll`, `ScrollField` | 停靠/模态/区间日期选择；表盘/输入/滚轮时间选择（`gpui_material::date_time`）。 | [Date pickers](https://m3.material.io/components/date-pickers/overview) |
| `carousel` | `Carousel`, `CarouselParallax` | 6 种 M3 轮播布局与独立滚动视差。 | [Carousel](https://m3.material.io/components/carousel/overview) |
| `data-views` | `DataTable`, `Tree`, `VirtualList` | 可排序/调宽虚拟化数据表、层级树与虚拟列表（`gpui_material::data_views`）。 | [Lists](https://m3.material.io/components/lists/overview) |
| `disclosure` | `Collapsible`, `Accordion`, `Pagination` | 折叠面板、标准/分段手风琴与分页条。 | [Lists](https://m3.material.io/components/lists/overview) |
| `command-palette` | `CommandPalette` | `Ctrl+K` / `Cmd+K` 模态命令面板，分组筛选与快捷键提示。 | [Dialogs](https://m3.material.io/components/dialogs/overview) |
| `specialized-inputs` | `Combobox`, `NumberInput`, `OtpInput`, `ColorPicker` | 标签多选框、数字步进器、验证码框与 2D HSV/Hex 取色器。 | [Text fields](https://m3.material.io/components/text-fields/overview) |
| `rich-text` | `SelectableText`, `RichText` | 可拖选文本（含 `SelectableTextGroup`）与支持主题的 Markdown/HTML 富文本视图。 | [Typography](https://m3.material.io/styles/typography/overview) |

<a id="window-chrome"></a>

### 跨平台窗口标题栏

启用 `window-chrome` 可在 Windows、macOS 和 Linux 上使用自绘标题栏与菜单栏（`gpui_material::window_chrome`）。

```rust
use gpui::WindowOptions;
use gpui_material::window_chrome::{MenuBar, TitleBar, title_bar_window_options};

let options = title_bar_window_options(WindowOptions::default());
// Mount at the top of your root view:
let bar = TitleBar::new("title-bar")
    .leading(MenuBar::new("app-menu"))
    .title("GPUI Material");
```

- **Windows** — 矢量最小化/最大化/关闭按钮，对接 GPUI `WindowControlArea`（含贴靠布局）与 `Window::on_window_should_close`。
- **macOS** — 非全屏时在物理左侧预留 78 px 交通灯留白，复用 GPUI 原生拖动与双击缩放钩子。
- **Linux** — 尊重客户端/服务端装饰（`Window::window_decorations`），CSD 下渲染矢量控制按钮并调用 `Window::start_window_move()`。
- **MenuBar** — 可嵌入 `TitleBar::leading(...)` 或独立挂载（`gpui_material::MenuBar`）；支持展开悬停切换、方向键漫游、RTL 镜像与 `Role::MenuBar`。
