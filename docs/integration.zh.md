# 快速开始

[English](integration.md) | 中文

需要 Rust **1.100.0+**（Edition 2024）。

<a id="install"></a>

## 安装

锁定一致的 `gpui` 版本，确保应用与 `gpui-material` 共用 `App`、`Window` 和 `Entity`。

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-material = "0.7.1"
```

- 直接使用 `gpui-base` 时，同步锁定 `gpui-base = "=1.1.0"`。
- 使用 GPUI Fast 时，在 `gpui-material` 上启用 `features = ["gpui-fast"]`，并将依赖锁定为 `gpui = { package = "gpui-fast", version = "=0.1.24" }` 与 `gpui_platform = { package = "gpui-fast-platform", version = "=0.1.24", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }`。
- 升级后运行 `cargo tree -d` 确认无重复 GPUI 包。
- 精简编译可关闭默认 feature 并按需勾选分组（见[按需裁剪](cookbook.zh.md#feature-开关与精简构建)）。

<a id="minimal-app"></a>

## 最小示例

```rust
use gpui::{AppContext, Context, IntoElement, QuitMode, Render, Window, WindowOptions};
use gpui_material::{Button, MaterialRoot, MaterialTheme};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Button::new("save", "Save").on_activate(|_, _| println!("Saved"))
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_material::init(MaterialTheme::default(), cx);
            MaterialRoot::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Demo))
                .detach_and_log_err(cx);
        });
}
```

- `gpui_material::init` 安装主题、初始化 `gpui-base` 并注册组件快捷键。
- `MaterialRoot::open_window` 挂载浮层与焦点根节点。
- 业务数据与状态实体（如 `TextFieldState`、`SliderState`）由应用视图持有。

## Material Symbols

内置 `Icon::new(IconName::Favorite)`（25 个内嵌图标）开箱即用。需要全部 4,304 个图标时，添加 `gpui-material-design-symbols = "0.7.1"`。

**桌面端** — 启用 `embed-assets`（或按需启用 `embed-outlined` / `embed-rounded` / `embed-sharp`）：

```rust
use gpui_material::Icon;
use gpui_material_design_symbols::{Symbol, SymbolAxes, SymbolFont, SymbolStyle, Weight};

let font = SymbolFont::embedded(SymbolStyle::Rounded);
let axes = SymbolAxes::default().filled(true).weight(Weight::BOLD);
let icon = Icon::svg_data(font.svg_data(Symbol::Favorite, axes).expect("glyph"));
```

**浏览器（WASM）** — 托管 [crates/design-symbols/assets/](../crates/design-symbols/assets/) 中的 `.ttf` 并按需加载：

```rust
use gpui_material_design_symbols::{Symbol, SymbolAxes, SymbolFont};

let font = SymbolFont::fetch("/fonts/material-symbols-rounded.ttf").await?;
let svg = font.svg_data(Symbol::Favorite, SymbolAxes::default())?;
```

复用图标时保留 `SymbolFont`（内置 256 项 LRU 缓存）或返回的 `Arc<[u8]>` 字节。重新生成资源请运行 `python xtask/material-symbols.py <source-dir>`（[资源清单](../crates/design-symbols/assets/manifest.toml)）。

<a id="platform-support"></a>

## 平台支持

| 平台 | 状态 |
| --- | --- |
| Windows 11 x64（MSVC、DirectX） | 主要支持平台 — 原生输入、IME、UIA 与讲述人。 |
| macOS 15 ARM64 | CI 构建与测试通过，原生桌面适配持续完善。 |
| Ubuntu 24.04 x64 | CI 构建与测试通过，原生桌面适配持续完善。 |

启用 `window-chrome` 可通过 `window_chrome::title_bar_window_options` 和 `window_chrome::TitleBar` 使用[自绘标题栏](component.zh.md#window-chrome)。

<a id="ui-testing"></a>

## UI 测试

仅在 `[dev-dependencies]` 启用 `test-support`，发布构建零开销：

```toml
[dev-dependencies]
gpui = { version = "=0.3.0", features = ["test-support"] }
gpui-material = { version = "0.7.1", features = ["test-support"] }
```

```rust
use gpui::{AppContext, TestAppContext, WindowOptions};
use gpui_material::{
    MaterialTheme,
    test::{TestAppContextExt as _, TestWindowExt as _},
};

#[gpui::test]
fn saves_form(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_material::init(MaterialTheme::default(), cx);
        cx.set_reduce_motion(true);
    });
    let (handle, _) = cx.open_material_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| MyForm::new(window, cx))
    });

    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
        window.click("name", cx);
        window.input("Ada", cx);
        window.click("save", cx);
        assert_eq!(window.find("status").label(), Some("Saved: Ada"));
    })
    .unwrap();
}
```

异步状态使用 `cx.wait_for(...)`，离屏 GPU 像素测试使用 `Window::render_to_image`（见[渲染测试](../apps/gallery/tests/rendering.rs)、[端到端示例](../crates/material/tests/integration/ui.rs)、[测试规范](development.zh.md#testing-conventions)）。

[实战手册](cookbook.zh.md) · [组件概览](component.zh.md) · [主题系统](theme/theme.zh.md)
