# GPUI Material

English | [中文](README.zh.md)

<div align="center">
  <img src="./website/public/logo.svg" width="112" height="112" alt="GPUI Material logo" />
  <p><strong>Material 3 Expressive components, themes, and adaptive layouts for native Rust desktop apps built with GPUI.</strong></p>
  <p>
    <a href="https://crates.io/crates/gpui-material"><img src="https://img.shields.io/crates/v/gpui-material?style=flat-square&color=6750A4" alt="crates.io" /></a>
    <a href="https://docs.rs/gpui-material"><img src="https://img.shields.io/docsrs/gpui-material?style=flat-square&color=625B71" alt="docs.rs" /></a>
    <a href="https://github.com/wangdiandao/gpui-material/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wangdiandao/gpui-material/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
    <a href="https://github.com/wangdiandao/gpui-material/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/gpui-material?style=flat-square&color=7D5260" alt="License: Apache-2.0" /></a>
    <img src="https://img.shields.io/badge/rustc-1.100%2B-orange?style=flat-square" alt="MSRV 1.100+" />
  </p>

[**Documentation**](https://wangdiandao.github.io/gpui-material/) · [**Live Previews (WASM)**](https://wangdiandao.github.io/gpui-material/component/) · [**Quick Start**](docs/integration.md) · [**Cookbook**](docs/cookbook.md) · [**API Reference**](https://docs.rs/gpui-material)

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./docs/assets/gallery-overview-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="./docs/assets/gallery-overview-light.png" />
    <img src="./docs/assets/gallery-overview-light.png" alt="GPUI Material Gallery overview" width="100%" />
  </picture>
</p>

## Highlights

- **60+ native Material 3 Expressive components.** Buttons, selection controls, IME-ready text fields, overlays, navigation, sortable data tables, virtualized trees, command palettes, color pickers, and rich text views built on GPUI and GPUI Base.
- **Complete Material 3 theming.** 18 bundled color presets, light and dark appearance, dynamic color schemes generated from any seed color (`dynamic-color`), 15 type roles, 35 Expressive polygon shapes, and spring motion.
- **Adaptive desktop layouts.** Breakpoint-driven `Scaffold`, `NavigationBar` / `NavigationRail`, `ListDetail`, `SupportingPane`, nestable `SplitPane`, and optional cross-platform custom `TitleBar` (`window-chrome`).
- **Pay only for what you use.** Ship with default core components or disable defaults for slim builds and enable optional families individually via Cargo features.
- **Desktop-ready ergonomics.** Native IME, keyboard traversal, focus restoration, RTL mirroring, reduced motion, 4,304 Material Symbols (`gpui-material-design-symbols`), and headless UI testing (`test-support`).

## Gallery showcase

<table>
  <tr>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-data-views-dark.png" alt="DataTable live playground and generated Rust code in dark mode" />
      <br />
      <sub><b>Data Views &amp; Playgrounds</b> — Sortable tables, virtualized trees &amp; lists with copyable Rust snippets</sub>
    </td>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-color-picker-light.png" alt="ColorPicker with 2D HSV canvas, swatches, and HSLA sliders" />
      <br />
      <sub><b>Rich Desktop Inputs</b> — 2D color picker, date/time pickers, OTP &amp; numeric steppers, and IME text fields</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-color-dark.png" alt="Material 3 theme presets and semantic accent and status color roles" />
      <br />
      <sub><b>Themes &amp; Color Roles</b> — 18 presets, light/dark schemes, dynamic seed colors &amp; harmonized status roles</sub>
    </td>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-adaptive-light.png" alt="Adaptive multi-pane ListDetail layout with navigation rail and FAB" />
      <br />
      <sub><b>Adaptive Layouts</b> — Responsive navigation rails, List-Detail, Supporting Pane &amp; resizable split panes</sub>
    </td>
  </tr>
</table>

## Quick start

Requires **Rust 1.100.0+** (Edition 2024). Pin exact `gpui` versions so your application and `gpui-material` share `App`, `Window`, and `Entity`:

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-material = "0.7.0"
```

Call `gpui_material::init` once to install the Material theme and component keybindings, then open your window through `MaterialRoot::open_window`:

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

Next steps: read the [Quick start & integration guide](docs/integration.md) for Material Symbols, custom window chrome, and headless UI testing, or browse the [Cookbook](docs/cookbook.md) for forms, dynamic theming, overlays, and adaptive navigation recipes.

## Try the Gallery

Explore components immediately in your browser with the [interactive WebAssembly previews](https://wangdiandao.github.io/gpui-material/component/), or run the native desktop Gallery locally to test theme presets, interactive playgrounds, copyable Rust code, and live window resizing:

```sh
git clone https://github.com/wangdiandao/gpui-material.git
cd gpui-material
cargo gallery
```

Pass a page name or flag to jump straight in — for example `cargo gallery --dark`, `cargo gallery data-views`, or `cargo gallery --window-chrome`.

Windows 11 x64 (MSVC) is the primary supported environment; macOS ARM64 and Linux x64 receive CI builds and automated tests. See [Platform support](docs/integration.md#platform-support) and the [Development guide](docs/development.md) for platform prerequisites.

## Components and features

Core components are exported directly from `gpui_material` under the default `full` feature:

- **Actions and selection.** Buttons, toggle buttons, icon buttons, floating actions, checkboxes, radio groups, switches, chips, and sliders.
- **Content and feedback.** Cards, surfaces, 35 Expressive shapes, lists, settings tiles, avatars, badges, dividers, skeletons, scrollbars, progress and loading indicators, banners, and snackbars.
- **Input and overlays.** Filled, outlined, multiline, and secure text fields, exposed dropdowns, menus, popovers, tooltips, dialogs, and bottom/side sheets.
- **Navigation and layout.** Top and bottom app bars, tabs, steppers, breadcrumbs, navigation bars, rails, and drawers, scaffolds, adaptive list-detail / supporting panes / feeds, and split panes.

Enable optional Cargo features on `gpui-material` as needed (or disable defaults for [slim builds](docs/cookbook.md#feature-flags-and-slim-builds)):

| Feature | Adds |
| --- | --- |
| `expressive-groups` | Button groups and split buttons |
| `toolbars` | FAB menus, floating toolbars, and docked toolbars |
| `search` | Search bars and search views |
| `date-time` | Date, date range, and time pickers |
| `carousel` | Six carousel layouts and scroll parallax |
| `data-views` | Sortable data tables, virtualized trees, and virtualized lists |
| `disclosure` | Collapsible containers, accordions, and desktop pagination |
| `command-palette` | `Ctrl+K` / `Cmd+K`-style modal command palette |
| `specialized-inputs` | Tag comboboxes, numeric steppers, OTP inputs, and color pickers |
| `rich-text` | Selectable Material text and Markdown/HTML rich-text views |
| `window-chrome` | Cross-platform custom title bar, caption buttons, and desktop menu bar |
| `dynamic-color` | Color schemes generated from a seed color |
| `serde` | Serialization for theme data |
| `test-support` | Headless UI test helpers (`dev-dependencies`) |

Need the full Material Symbols icon set (4,304 glyphs for desktop and WASM)? Add the companion crate `gpui-material-design-symbols = "0.7.0"` ([setup guide](docs/integration.md#material-symbols)). See the [Component guide](docs/component.md) for the complete control and variant matrix.

## Documentation

- [Documentation website](https://wangdiandao.github.io/gpui-material/) — Guides, theme reference, and live WASM previews
- [Quick start & integration](docs/integration.md) — Dependency pinning, minimal app, Material Symbols, and UI testing
- [Cookbook](docs/cookbook.md) — Practical recipes for state, forms, theming, adaptive layouts, and slim builds
- [Component guide](docs/component.md) — Core and optional controls, variants, and feature flags
- [Theme system](docs/theme/theme.md) — Colors, typography, shapes, motion, density, and tokens
- [Architecture](docs/architecture.md) — Crate layers, state ownership, and dependency policy
- [Documentation index](docs/index.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

## License

Original project code and documentation are licensed under [Apache-2.0](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for bundled assets and dependency notices.
