# Architecture and dependencies

English | [中文](architecture.zh.md)

GPUI Material owns Material tokens, themes, visual states, and composition; GPUI Base owns reusable behavior, focus, input, and scrolling ([pinned versions](design-sources.md#gpui-and-base)).

<a id="crate-依赖方向"></a>

## Crate dependency direction

| Crate | Depends on | Responsibility |
| --- | --- | --- |
| `gpui-material-theme` | Pure Rust | Tokens, colors, typography, shapes, motion, layout, `MaterialStrings`. |
| `gpui-material-foundation` | `theme`, `gpui-base`, `gpui` | `MaterialRoot`, theme projection, ripples, state layers, clipping, motion. |
| `gpui-material-components` | `foundation`, `theme` | Core display primitives and feature-grouped components (`default = ["full"]`). |
| `gpui-material-extras` | Optional `components`, `foundation`, `theme` | Feature-gated component families (`default = []`). |
| `gpui-material-design-symbols` | Pure Rust / WASM | Full Material Symbols catalog generating SVG for `Icon::svg_data` ([usage](integration.md#material-symbols)). |
| `gpui-material` | `theme`, `foundation`, optional `components`/`extras` | Downstream facade (`components` & `extras` gated via `dep:`). |
| `gpui-material-gallery` | `gpui-material` | `gpui_material_story` library and desktop showcase app. |
| `gpui-material-gallery-web` | `gpui_material_story`, `gpui_platform_web` | Browser WASM gallery host. |
| `xtask` | Standalone | Docs, token, snippet, API-boundary, graph, timing, and baseline checks. |

<a id="状态与主题"></a>

## State and theme

- **Ownership** — Apps own business values & stable IDs; `gpui-base` owns input, focus & interaction; Material owns themes, visuals & composition.
- **Theme resolution** — `MaterialTheme`: `ThemeScope` → window override → app global (`MaterialStrings`: setter → `ThemeScope::strings` → app global). `project_base_theme` / `current_base_theme` project into `gpui-base` without mutating `gpui_base::Theme::global`.
- **Tokens & shapes** — `tokens/material.json` is the single numeric source (`cargo xtask tokens`). Foundation wraps `polymorpher` for 35 Expressive polygons, clipping & hit testing.
- **Virtualization** — `SearchView` and `ExposedDropdown` virtualize rows by stable ID, preserving focus handles & scroll anchors.

<a id="依赖规则"></a>

## Dependency policy

Pin GPUI and Base per [Design sources](design-sources.md#gpui-and-base). New dependencies require purpose, features, license, and boundary.

| Dependency | Purpose & license | Boundary |
| --- | --- | --- |
| `gpui-base =1.1.0`, `gpui =0.3.0`, `gpui_platform =0.3.0`, `gpui_platform_web =0.3.0` (optional `gpui-fast`: `gpui-fast =0.1.24`, `gpui-fast-platform =0.1.24`, `gpui-fast-web =0.1.24`) | Runtime & behavior (Apache-2.0). | Single active GPUI identity; wrapped in `foundation`. |
| [`material-color-utils 0.1.3`][mcu-rust] | HCT & dynamic color (`default-features = false`, Apache-2.0). | Private in `theme`. |
| [`polymorpher 0.1.4`][polymorpher] | Polygons & morphing (`default-features = false`, Apache-2.0). | Private in `foundation`. |
| [Material Symbols][symbols] | Pinned SVGs & variable fonts (Apache-2.0). | Per-crate manifests & notices. |
| `jiff 1.0` & [Base Calendar][calendar] | `date-time` civil dates/times (`default-features = false`, MIT/Unlicense). | Re-exported under `gpui_material::date_time`. |

Allowed third-party public API (7 `pub use` entries enforced by `cargo xtask api-boundary`, plus `gpui_base::Theme` return types scoped to `foundation`):

| Public boundary | Location |
| --- | --- |
| `gpui_base::input::{InputState, TextareaState, InputEvent, MaskPattern}` | `components::input` (`TextField*`, `TextAreaState`) |
| `gpui_base::slider::{SliderState, SliderEvent, SliderValue}` | `components::slider`, `foundation::range` |
| `gpui_base::ScrollbarHandle` | `components::display_scrollbar` |
| `gpui_base::TestSupportExt`, `gpui_base::test_support::{ElementSnapshot, TextSnapshot}` | `foundation::test` (`test-support`) |
| `web_time::Instant` | `foundation::Instant` (not at facade root) |
| `jiff::civil::{Date, Time, Weekday}` | `extras::date_time` (`date-time`) |
| `gpui_base::Theme` (signatures) | `foundation::{current_base_theme, project_base_theme}` (not at facade root) |

Private only: `material-color-utils`, `polymorpher`, `windows`, `raw-window-handle`.

<a id="桌面适配边界"></a>

## Desktop adapter boundaries

| Area | Boundary |
| --- | --- |
| Activation & drag | Base owns activation/focus; composition owns roving focus; Foundation checks Win32 capture (`DragCapture`). |
| Text & IME | Base owns editing, clipboard, `•` masking, validation & IME redaction; Material exposes `TextFieldObfuscationMode` and `TextFieldMaskPattern`. |
| Drawing & motion | Geometric clipping, EvenOdd backdrop masking, shape hit testing, keyed springs/tweens, 0 fps pause offscreen or under reduced motion. |
| Overlays & scroll | Base `Popover`/`Dialog` own placement, scrim & focus scope; Material maps RTL anchors and isolates nested scroll panes. |
| Window chrome | Optional `window-chrome` owns title bar layout, vector buttons, macOS traffic-light insets & Linux CSD/SSD routing; GPUI/OS own move/resize/Snap Layouts. |
| Icons | `Icon::new(IconName::...)` renders embedded Material Symbols SVGs inheriting size/color ([manifest](../crates/components/assets/material-symbols/manifest.toml), [license](../crates/components/assets/material-symbols/LICENSE)). |

[mcu-rust]: https://github.com/RuurdBijlsma/material-color-utilities-rs/tree/d39ff59a1fca34bdc60e124de2f9f7541fff3c39
[polymorpher]: https://github.com/Aiving/polymorpher/tree/aaeb6f69b0ced6cc7079713994832b5d7ee3ff50
[symbols]: design-sources.md#source-code-and-algorithm-references
[calendar]: https://github.com/longbridge/gpui-kit/blob/f697c3133d55c64fa8a5b67926147fb3dadd276d/crates/base/src/calendar.rs
