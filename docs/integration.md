# Quick start

English | [中文](integration.zh.md)

Requires Rust **1.100.0+** (Edition 2024).

<a id="安装"></a>

## Install

Pin exact `gpui` versions so your app and `gpui-material` share `App`, `Window`, and `Entity`.

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-material = "0.7.1"
```

- Using `gpui-base` directly? Pin `gpui-base = "=1.1.0"`.
- Using GPUI Fast? Enable `features = ["gpui-fast"]` on `gpui-material` and pin `gpui = { package = "gpui-fast", version = "=0.1.24" }` and `gpui_platform = { package = "gpui-fast-platform", version = "=0.1.24", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }`.
- Run `cargo tree -d` after upgrades to confirm no duplicate GPUI packages.
- For slim builds, disable default features and pick groups ([Feature flags](cookbook.md#feature-flags-and-slim-builds)).

<a id="最小示例"></a>

## Minimal app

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

- `gpui_material::init` installs the theme, initializes `gpui-base`, and binds component shortcuts.
- `MaterialRoot::open_window` mounts the overlay and focus root.
- Keep business values and state entities (`TextFieldState`, `SliderState`, etc.) in your view.

## Material Symbols

Built-in `Icon::new(IconName::Favorite)` (25 bundled glyphs) needs no setup. For all 4,304 symbols, add `gpui-material-design-symbols = "0.7.1"`.

**Desktop** — enable `embed-assets` (or single-style `embed-outlined` / `embed-rounded` / `embed-sharp`):

```rust
use gpui_material::Icon;
use gpui_material_design_symbols::{Symbol, SymbolAxes, SymbolFont, SymbolStyle, Weight};

let font = SymbolFont::embedded(SymbolStyle::Rounded);
let axes = SymbolAxes::default().filled(true).weight(Weight::BOLD);
let icon = Icon::svg_data(font.svg_data(Symbol::Favorite, axes).expect("glyph"));
```

**Browser (WASM)** — serve `.ttf` files from [crates/design-symbols/assets/](../crates/design-symbols/assets/) and load on demand:

```rust
use gpui_material_design_symbols::{Symbol, SymbolAxes, SymbolFont};

let font = SymbolFont::fetch("/fonts/material-symbols-rounded.ttf").await?;
let svg = font.svg_data(Symbol::Favorite, SymbolAxes::default())?;
```

Retain `SymbolFont` (256-glyph LRU cache) or returned `Arc<[u8]>` bytes when reusing glyphs. Regenerate assets with `python xtask/material-symbols.py <source-dir>` ([manifest](../crates/design-symbols/assets/manifest.toml)).

<a id="平台支持"></a>

## Platform support

| Platform | Status |
| --- | --- |
| Windows 11 x64 (MSVC, DirectX) | Primary target — native input, IME, UI Automation, Narrator. |
| macOS 15 ARM64 | Built and tested in CI; native polish ongoing. |
| Ubuntu 24.04 x64 | Built and tested in CI; native polish ongoing. |

Enable `window-chrome` for a [custom title bar](component.md#window-chrome) via `window_chrome::title_bar_window_options` and `window_chrome::TitleBar`.

<a id="ui-测试"></a>

## UI testing

Add `test-support` in `[dev-dependencies]` for zero-overhead headless UI tests:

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

Use `cx.wait_for(...)` for async UI state and `Window::render_to_image` for offscreen GPU checks ([rendering test](../apps/gallery/tests/rendering.rs), [end-to-end test](../crates/material/tests/integration/ui.rs), [testing guide](development.md#testing-conventions)).

[Cookbook](cookbook.md) · [Components](component.md) · [Theme system](theme/theme.md)
