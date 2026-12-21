# Cookbook

English | [中文](cookbook.zh.md)

Recipes for desktop apps with `gpui-material`. See [Quick start](integration.md) for setup and [Components](component.md) for the full catalog.

<a id="应用初始化与状态所有权"></a>

## State ownership

- **Business values** (`bool`, `CheckboxState`, selected IDs) live in your view or model.
- **Control entities** (`TextFieldState`, `SliderState`, `DialogState`, `SnackbarHost`, etc.) are created once with `cx.new(...)` and passed by reference on `render`.
- Use stable IDs (`"volume"`, `("row", id)`) so focus and animations survive reorders.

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

<a id="表单与校验"></a>

## Forms and validation

- Show errors with `TextField::error(msg)` and helper copy with `.supporting_text(msg)`.
- Disable or lock fields via `TextField::disabled(bool)` / `.read_only(bool)` (or `TextFieldState::set_disabled` / `set_readonly`); other controls take `.disabled(bool)`.
- Use `Button::loading(true)` during submit to show an inline loader and prevent double submits.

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

<a id="主题深色模式动态配色与局部覆盖"></a>

## Theming and local overrides

<a id="切换浅色深色与动态主题"></a>

### Dynamic color and presets

Call `set_material_theme(theme, cx)` to animate global theme changes. Enable `dynamic-color` for seed palettes and bundled `ThemePreset`s.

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

<a id="跟随系统外观与减弱动态效果"></a>

### System appearance and reduced motion

Sync OS appearance with `system_appearance(cx)` + `observe_system_appearance(...)` (or `observe_window_system_appearance` per window). Refresh or override reduced motion with `sync_system_reduce_motion` / `set_reduce_motion_preference`.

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

<a id="语义色调"></a>

### Semantic tones

Use `SemanticTone` (`Default`, `Danger`, `Success`, `Warning`, `Info`) on buttons, chips, banners, and snackbars.

```rust
use gpui_material::{Button, SemanticTone};

let delete = Button::filled("delete", "Delete").tone(SemanticTone::Danger);
```

<a id="窗口与子树局部覆盖"></a>

### Per-window and subtree overrides

Override one window with `set_window_material_theme(Some(theme), window, cx)`, or a subtree (theme, RTL, density, strings) with `ThemeScope`:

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

Wrap deferred overlays spawned from a scoped trigger with `ThemeScope::inherit(child, window, cx)`.

<a id="布局自适应导航与浮层"></a>

## Adaptive layouts and overlays

<a id="scaffold-与自适应导航"></a>

### Scaffold and adaptive navigation

Combine `Scaffold`, `NavigationItems`, and `AdaptiveNavigation` to switch between `NavigationBar` and `NavigationRail` by width. Wrap scrollable panes in `foundation::isolated_scroll`.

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

<a id="对话框面板菜单与消息条"></a>

### Dialogs, sheets, and menus

- Retain an `Entity<DialogState>` per modal and call `state.open(window, cx)` / `state.close(window, cx)`.
- Attach menus via `Menu::new(id, trigger, items)` or `MaterialElementExt::context_menu(id, items)`.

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

<a id="焦点键盘导航交互观测与无障碍"></a>

## Focus, interaction, and localization

- **Focus handles** — Attach `.track_focus(&handle)` on interactive controls to restore focus after removal or dismissal.
- **Interaction state** — Retain `Entity<InteractionSource>`, attach `.interaction_source(&src)`, and read `.state(window_id, &id)` or subscribe to `InteractionUpdate`.
- **RTL** — Set `Direction::Rtl` on `MaterialTheme` or `ThemeScope`; opt directional icons in with `Icon::mirror_in_rtl(true)`.
- **Default strings** — Localize built-in labels globally via `set_material_strings` or per subtree via `ThemeScope::strings` (explicit component setters always win):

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

<a id="构建自定义-material-控件"></a>

## Custom Material controls

Compose `Surface::clickable` / `selectable` / `toggleable` with `current_material_theme(window, cx)` and `foundation::color(...)` to inherit scopes, ripples, focus rings, and Expressive polygon shapes:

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

<a id="feature-开关与精简构建"></a>

## Feature flags and slim builds

Disable default features (`full`) to compile only what your app uses:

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

| Feature | Category | Enables |
| --- | --- | --- |
| `full` (default) | Core bundle | All core groups below |
| `display` | Core | `Text`, `Icon`, `Badge`, `Divider`, `Avatar`, `EmptyView`, `Skeleton`, `Scrollbar`, `DisplayScrollbar`, `MaterialShapeView` |
| `actions` | Core | `Button`, `ToggleButton`, `IconButton`, `IconToggleButton`, `Fab`, `ExtendedFab` |
| `selection` | Core | `Checkbox`, `Radio`, `RadioGroup`, `Switch`, `Chip`, `ChipGroup`, `Slider` |
| `inputs` | Core | `TextField`, `TextFieldState`, `TextAreaState`, `ExposedDropdown` |
| `surfaces` | Core | `Card`, `List`, `ListItem`, `ListSection`, `SplitPane`, `VerticalDragHandle`, `DropTarget`, `SwipeToDismiss` |
| `settings-tiles` | Core | `SwitchTile`, `CheckboxTile`, `RadioTile`, `SliderTile`, `ChoiceTile` |
| `feedback` | Core | `Banner`, `Dialog`, `Sheet`, `Menu`, `Popover`, `Snackbar`, `Tooltip`, `Label`, `PullToRefresh`, progress & loaders |
| `navigation` | Core | `AppBar`, `BottomAppBar`, `Tabs`, `NavigationBar`, `NavigationRail`, `NavigationDrawer`, `Scaffold`, `AdaptiveNavigation`, `ListDetail`, `SupportingPane`, `Feed`, `Breadcrumbs`, `Stepper` |
| `window-chrome` | Optional | `window_chrome::{TitleBar, CaptionButtons}`, `MenuBar` |
| `search` | Optional | `SearchBar`, `SearchView` |
| `expressive-groups` | Optional | `ButtonGroup`, `SplitButton` |
| `toolbars` | Optional | `Toolbar`, `FabMenu` |
| `date-time` | Optional | `date_time::{DatePicker, TimePicker, ScrollField}` |
| `carousel` | Optional | `Carousel`, `CarouselParallax` |
| `data-views` | Optional | `data_views::{DataTable, Tree, VirtualList}` |
| `disclosure` | Optional | `Collapsible`, `Accordion`, `Pagination` |
| `command-palette` | Optional | `CommandPalette` |
| `specialized-inputs` | Optional | `Combobox`, `NumberInput`, `OtpInput`, `ColorPicker` |
| `rich-text` | Optional | `SelectableText`, `RichText` |
| `dynamic-color` | Theme | `from_seed`, `from_seed_with`, `ThemePreset`, `harmonize_color`, `custom_color` |
| `serde` | Theme | `Serialize` / `Deserialize` for theme types |
| `gpui-fast` | Runtime | Switch `gpui` / `gpui-base` runtime to `gpui-fast =0.1.24` |
| `test-support` | Testing | `gpui_material::test` headless UI helpers |

[Quick start](integration.md) · [Components](component.md) · [Theme system](theme/theme.md) · [Architecture](architecture.md)
