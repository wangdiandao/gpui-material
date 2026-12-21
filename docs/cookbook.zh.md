# 实战手册

[English](cookbook.md) | 中文

使用 `gpui-material` 构建桌面应用的常见模式。安装见[快速开始](integration.zh.md)，全部组件见[组件概览](component.zh.md)。

<a id="state-ownership"></a>

## 应用初始化与状态所有权

- **业务值**（`bool`、`CheckboxState`、选中 ID）由视图或模型持有。
- **控件实体**（`TextFieldState`、`SliderState`、`DialogState`、`SnackbarHost` 等）用 `cx.new(...)` 创建一次，`render` 时按引用传入。
- 为重复控件与列表项使用稳定 ID（`"volume"`、`("row", id)`），确保焦点与动画跨重排保持。

```rust
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, div,
};
use gpui_material::{
    Button, Slider, SliderEvent, SliderState, Snackbar, SnackbarHost, Switch, TextField,
    TextFieldState,
};

struct SettingsView {
    name: Entity<TextFieldState>,
    volume: Entity<SliderState>,
    snackbar: Entity<SnackbarHost>,
    reminders: bool,
    _subs: [Subscription; 2],
}

impl SettingsView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| TextFieldState::new(window, cx).placeholder("Display name"));
        let volume = cx.new(|_| SliderState::new().min(0.).max(100.).step(5.).default_value(60.));
        let snackbar = cx.new(|_| SnackbarHost::default());
        let subs = [
            cx.observe(&name, |_, _, cx| cx.notify()),
            cx.subscribe(&volume, |_, _, e: &SliderEvent, cx| {
                if matches!(e, SliderEvent::Change(_) | SliderEvent::Release(_)) {
                    cx.notify();
                }
            }),
        ];
        Self { name, volume, snackbar, reminders: true, _subs: subs }
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.entity().downgrade();
        let save_owner = owner.clone();

        div()
            .flex().flex_col().gap_4().p_4()
            .child(TextField::new("name", "Display name", &self.name))
            .child(Switch::new("reminders", "Reminders", self.reminders).on_change(
                move |checked, _, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        this.reminders = checked;
                        cx.notify();
                    });
                },
            ))
            .child(Slider::new("volume", "Volume", &self.volume))
            .child(Button::filled("save", "Save").on_activate(move |window, cx| {
                let _ = save_owner.update(cx, |this, cx| {
                    let name = this.name.read(cx).value();
                    this.snackbar.update(cx, |host, cx| {
                        host.push(Snackbar::new(format!("Saved {name}")), window, cx);
                    });
                });
            }))
            .child(self.snackbar.clone())
    }
}
```

<a id="forms-and-validation"></a>

## 表单与校验

- 用 `TextField::error(msg)` 展示错误，用 `.supporting_text(msg)` 展示辅助说明。
- 用 `TextField::disabled(bool)` / `.read_only(bool)`（或 `TextFieldState::set_disabled` / `set_readonly`）禁用或只读；其他控件直接调用 `.disabled(bool)`。
- 提交期间设置 `Button::loading(true)`，显示内联加载器并防止重复提交。

```rust
use gpui::{Entity, IntoElement, ParentElement, Styled, div, px};
use gpui_material::{
    Button, Checkbox, CheckboxState, DropdownOption, ExposedDropdown, ExposedDropdownState,
    TextField, TextFieldState, TextFieldVariant,
};

fn render_form(
    email: &Entity<TextFieldState>,
    region: &Entity<ExposedDropdownState>,
    terms: CheckboxState,
    email_err: Option<&'static str>,
    submitting: bool,
) -> impl IntoElement {
    let mut field = TextField::outlined("email", "Work email", email)
        .supporting_text("Used for account recovery")
        .disabled(submitting);
    if let Some(err) = email_err {
        field = field.error(err);
    }

    div()
        .flex().flex_col().gap_4().max_w(px(420.))
        .child(field)
        .child(
            ExposedDropdown::new(
                "region",
                "Region",
                region,
                [
                    DropdownOption::new("us", "United States"),
                    DropdownOption::new("eu", "Europe"),
                    DropdownOption::new("ap", "Asia-Pacific"),
                ],
            )
            .editor(|f| f.variant(TextFieldVariant::Outlined)),
        )
        .child(Checkbox::new("terms", "Accept terms", terms).disabled(submitting))
        .child(Button::filled("submit", "Create account").loading(submitting))
}
```

<a id="theming-and-local-overrides"></a>

## 主题、深色模式、动态配色与局部覆盖

<a id="dynamic-color-and-presets"></a>

### 切换浅色、深色与动态主题

调用 `set_material_theme(theme, cx)` 平滑切换全局主题；启用 `dynamic-color` 可从种子色生成配色或选用内置 `ThemePreset`。

```rust
use gpui::App;
use gpui_material::{
    MaterialTheme, set_material_theme,
    theme::{Appearance, Argb, Density, DynamicVariant, MotionScheme, SpecVersion, ThemePreset},
};

fn apply_themes(appearance: Appearance, cx: &mut App) {
    let _baseline = MaterialTheme::baseline(appearance)
        .motion(MotionScheme::Expressive)
        .density(Density::Compact);

    // Requires `dynamic-color` feature:
    let _preset = ThemePreset::Ocean.theme(appearance);
    let seeded = MaterialTheme::from_seed_with(
        Argb::from_u32(0xff67_50a4),
        appearance,
        0.0,
        DynamicVariant::Expressive,
        SpecVersion::Spec2025,
    );
    set_material_theme(seeded, cx);
}
```

<a id="system-appearance-and-reduced-motion"></a>

### 跟随系统外观与减弱动态效果

用 `system_appearance(cx)` + `observe_system_appearance(...)` 跟随系统明暗（单窗口用 `observe_window_system_appearance`）；用 `sync_system_reduce_motion` / `set_reduce_motion_preference` 同步或覆盖减弱动效。

```rust
use gpui::{App, Subscription, Window};
use gpui_material::{
    AppearanceMode, MaterialTheme, ReduceMotionPreference, observe_system_appearance,
    set_reduce_motion_preference, system_appearance,
    theme::{Appearance, MotionScheme},
};

fn sync_with_os(window: &mut Window, cx: &mut App) -> Subscription {
    let build = |a: Appearance| MaterialTheme::baseline(a).motion(MotionScheme::Expressive);
    gpui_material::init(build(system_appearance(cx)), cx);
    set_reduce_motion_preference(ReduceMotionPreference::System, cx);
    observe_system_appearance(window, cx, AppearanceMode::System, build)
}
```

<a id="semantic-tones"></a>

### 语义色调

为按钮、标签、横幅和消息条设置 `SemanticTone`（`Default`、`Danger`、`Success`、`Warning`、`Info`）。

```rust
use gpui_material::{Button, SemanticTone};

let delete = Button::filled("delete", "Delete").tone(SemanticTone::Danger);
```

<a id="per-window-and-subtree-overrides"></a>

### 窗口与子树局部覆盖

用 `set_window_material_theme(Some(theme), window, cx)` 覆盖单个窗口，或用 `ThemeScope` 覆盖子树（主题、RTL、密度、文案）：

```rust
use gpui::{IntoElement, ParentElement, div};
use gpui_material::{
    Button, MaterialTheme, ThemeScope,
    theme::{Appearance, Density, Direction},
};

fn rtl_dark_panel() -> impl IntoElement {
    ThemeScope::new(div().flex().gap_2().child(Button::filled("ok", "Apply")))
        .theme(MaterialTheme::baseline(Appearance::Dark))
        .direction(Direction::Rtl)
        .density(Density::Compact)
}
```

在作用域内弹出延迟浮层时，用 `ThemeScope::inherit(child, window, cx)` 传递当前覆盖。

<a id="adaptive-layouts-and-overlays"></a>

## 布局、自适应导航与浮层

<a id="scaffold-and-adaptive-navigation"></a>

### Scaffold 与自适应导航

组合 `Scaffold`、`NavigationItems` 与 `AdaptiveNavigation` 按宽度切换 `NavigationBar` 与 `NavigationRail`；可滚动窗格用 `foundation::isolated_scroll` 隔离滚轮事件。

```rust
use gpui::{Entity, IntoElement, Pixels, ScrollHandle, SharedString, Styled};
use gpui_material::{
    AdaptiveNavigation, AdaptiveNavigationState, AdaptiveNavigationType, AppBar, Icon, IconName,
    ListDetail, NavigationItem, NavigationItems, Scaffold, foundation::isolated_scroll,
};

fn render_shell(
    width: Pixels,
    selected: SharedString,
    nav_state: &Entity<AdaptiveNavigationState>,
    list_scroll: &ScrollHandle,
    detail_scroll: &ScrollHandle,
) -> impl IntoElement {
    let items = NavigationItems::new(
        "nav",
        "Navigation",
        [
            NavigationItem::new("inbox", "Inbox").icon(Icon::new(IconName::Inbox)),
            NavigationItem::new("docs", "Docs").icon(Icon::new(IconName::Description)),
        ],
    )
    .selected(selected);

    let body = ListDetail::new(
        "split",
        width,
        isolated_scroll("list-scroll", list_scroll).flex_1().child("List"),
        isolated_scroll("detail-scroll", detail_scroll).flex_1().child("Detail"),
    );

    let scaffold = Scaffold::new("shell", body).app_bar(AppBar::new("bar", "Workspace"));
    AdaptiveNavigation::new(scaffold, items, width)
        .navigation_type(AdaptiveNavigationType::for_width(width))
        .state(nav_state)
}
```

<a id="dialogs-sheets-and-menus"></a>

### 对话框、面板、菜单与消息条

- 每个模态组件持有一个 `Entity<DialogState>`，调用 `state.open(window, cx)` / `state.close(window, cx)` 控制显隐。
- 用 `Menu::new(id, trigger, items)` 或 `MaterialElementExt::context_menu(id, items)` 挂载菜单。

```rust
use gpui::{Entity, IntoElement, ParentElement, div, px};
use gpui_material::{Button, Dialog, DialogState, Menu, MenuItem, Sheet, SheetEdge, SheetMode};

fn render_overlays(dialog: &Entity<DialogState>, sheet: &Entity<DialogState>) -> impl IntoElement {
    let d = dialog.clone();
    let s = sheet.clone();
    div()
        .flex().gap_2()
        .child(Button::outlined("open-d", "Archive…").on_activate(move |w, cx| {
            d.update(cx, |st, cx| st.open(w, cx));
        }))
        .child(Button::outlined("open-s", "Details…").on_activate(move |w, cx| {
            s.update(cx, |st, cx| st.open(w, cx));
        }))
        .child(Menu::new(
            "more",
            Button::text("more-btn", "More"),
            [MenuItem::new("dup", "Duplicate").on_activate(|_, _| {})],
        ))
        .child(
            Dialog::new("archive", dialog, "Archive project?")
                .description("Moved to read-only storage.")
                .confirm("Archive", |_, _| true),
        )
        .child(
            Sheet::new("details", sheet, "Details", "Visible to all members.")
                .edge(SheetEdge::End)
                .mode(SheetMode::Modal)
                .extent(px(360.)),
        )
}
```

<a id="focus-interaction-and-localization"></a>

## 焦点、键盘导航、交互观测与无障碍

- **焦点句柄** — 通过 `.track_focus(&handle)` 绑定应用持有的焦点，便于移除或关闭后恢复焦点。
- **交互状态** — 持有 `Entity<InteractionSource>` 并绑定 `.interaction_source(&src)`，读取 `.state(window_id, &id)` 或订阅 `InteractionUpdate`。
- **RTL 镜像** — 在 `MaterialTheme` 或 `ThemeScope` 设置 `Direction::Rtl`；方向性图标加 `Icon::mirror_in_rtl(true)`。
- **本地化默认文案** — 用 `set_material_strings` 全局设置，或用 `ThemeScope::strings` 按子树覆盖（显式组件 setter 始终优先）：

```rust
use gpui::App;
use gpui_material::{MaterialStrings, set_material_strings};

fn install_zh_strings(cx: &mut App) {
    set_material_strings(
        MaterialStrings::default()
            .dismiss("关闭")
            .close("关闭")
            .cancel("取消")
            .confirm("确定")
            .clear("清除"),
        cx,
    );
}
```

<a id="custom-material-controls"></a>

## 构建自定义 Material 控件

组合 `Surface::clickable` / `selectable` / `toggleable`、`current_material_theme(window, cx)` 与 `foundation::color(...)`，即可自动继承局部主题、涟漪、焦点环与 Expressive 多边形形状：

```rust
use gpui::{App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, px};
use gpui_material::{
    Icon, IconName, MaterialShape, Surface, SurfaceBorder, Text, current_material_theme,
    foundation::color,
    theme::{ColorRole, CornerRole, TypeRole},
};

#[derive(IntoElement)]
struct FilterTile {
    id: ElementId,
    label: SharedString,
    checked: bool,
}

impl RenderOnce for FilterTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_material_theme(window, cx);
        let role = if self.checked { ColorRole::SecondaryContainer } else { ColorRole::SurfaceContainerLow };
        let border = SurfaceBorder {
            width: px(1.),
            color: color(theme.colors.color(ColorRole::OutlineVariant)),
        };

        Surface::toggleable(self.id, self.label.clone(), role, self.checked)
            .shape(CornerRole::Medium.shape())
            .border(border)
            .px_4().py_3().flex().items_center().gap_3()
            .child(
                Surface::new(ColorRole::PrimaryContainer)
                    .polygon_shape(MaterialShape::Cookie7Sided)
                    .size(px(32.)).flex().items_center().justify_center()
                    .child(Icon::new(IconName::Check).size(px(18.))),
            )
            .child(Text::new(self.label).role(TypeRole::LabelLarge))
    }
}
```

<a id="feature-flags-and-slim-builds"></a>

## Feature 开关与精简构建

关闭默认 `full` feature，仅编译实际用到的分组与可选组件：

```toml
[dependencies]
gpui-material = { version = "0.7.1", default-features = false, features = [
    "actions",
    "inputs",
    "feedback",
    "dynamic-color",
    "window-chrome",
] }
```

| Feature | 类别 | 包含内容 |
| --- | --- | --- |
| `full`（默认） | 核心合集 | 以下全部核心分组 |
| `display` | 核心 | `Text`、`Icon`、`Badge`、`Divider`、`Avatar`、`EmptyView`、`Skeleton`、`Scrollbar`、`DisplayScrollbar`、`MaterialShapeView` |
| `actions` | 核心 | `Button`、`ToggleButton`、`IconButton`、`IconToggleButton`、`Fab`、`ExtendedFab` |
| `selection` | 核心 | `Checkbox`、`Radio`、`RadioGroup`、`Switch`、`Chip`、`ChipGroup`、`Slider` |
| `inputs` | 核心 | `TextField`、`TextFieldState`、`TextAreaState`、`ExposedDropdown` |
| `surfaces` | 核心 | `Card`、`List`、`ListItem`、`ListSection`、`SplitPane`、`VerticalDragHandle`、`DropTarget`、`SwipeToDismiss` |
| `settings-tiles` | 核心 | `SwitchTile`、`CheckboxTile`、`RadioTile`、`SliderTile`、`ChoiceTile` |
| `feedback` | 核心 | `Banner`、`Dialog`、`Sheet`、`Menu`、`Popover`、`Snackbar`、`Tooltip`、`Label`、`PullToRefresh`、进度与加载器 |
| `navigation` | 核心 | `AppBar`、`BottomAppBar`、`Tabs`、`NavigationBar`、`NavigationRail`、`NavigationDrawer`、`Scaffold`、`AdaptiveNavigation`、`ListDetail`、`SupportingPane`、`Feed`、`Breadcrumbs`、`Stepper` |
| `window-chrome` | 可选 | `window_chrome::{TitleBar, CaptionButtons}`、`MenuBar` |
| `search` | 可选 | `SearchBar`、`SearchView` |
| `expressive-groups` | 可选 | `ButtonGroup`、`SplitButton` |
| `toolbars` | 可选 | `Toolbar`、`FabMenu` |
| `date-time` | 可选 | `date_time::{DatePicker, TimePicker, ScrollField}` |
| `carousel` | 可选 | `Carousel`、`CarouselParallax` |
| `data-views` | 可选 | `data_views::{DataTable, Tree, VirtualList}` |
| `disclosure` | 可选 | `Collapsible`、`Accordion`、`Pagination` |
| `command-palette` | 可选 | `CommandPalette` |
| `specialized-inputs` | 可选 | `Combobox`、`NumberInput`、`OtpInput`、`ColorPicker` |
| `rich-text` | 可选 | `SelectableText`、`RichText` |
| `dynamic-color` | 主题 | `from_seed`、`from_seed_with`、`ThemePreset`、`harmonize_color`、`custom_color` |
| `serde` | 主题 | 主题类型的 `Serialize` / `Deserialize` |
| `gpui-fast` | 运行时 | 将 `gpui` / `gpui-base` 运行时切换至 `gpui-fast =0.1.24` |
| `test-support` | 测试 | `gpui_material::test` 无头 UI 测试辅助 |

[快速开始](integration.zh.md) · [组件概览](component.zh.md) · [主题系统](theme/theme.zh.md) · [架构与依赖](architecture.zh.md)
