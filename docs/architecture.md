# Architecture and dependencies

English | [中文](architecture.zh.md)

GPUI Material provides Material tokens, themes, visual states, layout, and composition. GPUI Base provides reusable behavior, focus, input, scrolling, state, and infrastructure. [Design sources](design-sources.md#gpui-and-base)

<a id="crate-依赖方向"></a>

## Crate dependency direction

Arrows point from caller to dependency. The table describes each layer's dependency and responsibility.

| Crate | Dependencies and responsibilities |
| --- | --- |
| `gpui-material-theme` | Pure Rust. Owns tokens, semantic colors, typography, shape descriptions, motion parameters, layout policy, and default copy (`MaterialStrings`). Exposes pure value types. |
| `gpui-material-foundation` | → theme, gpui-base, and GPUI from the same source. Provides MaterialRoot, theme projection, drawing, state layers, ripple, geometry, and motion adapters. |
| `gpui-material-components` | → foundation and theme as needed. Owns core display primitives and feature-grouped component sets (`actions`, `selection`, `inputs`, `surfaces`, `feedback`, `navigation`; `default = ["full"]`). |
| `gpui-material-extras` | → components (enabling only the groups each family uses), foundation, and relevant theme APIs. Enable by family and declare additional dependencies separately. |
| `gpui-material-design-symbols` | Companion crate for the full Material Symbols catalog. Builds SVG data from variable glyph outlines. Applications pass the result to `Icon::svg_data`. [Integration](integration.md#material-symbols) |
| `gpui-material` | → shipped public implementation crates. Makes `gpui-material-components` optional (`display` plus component groups; `default = ["full"]`) and forwards optional extras/theme features with explicit `dep:` syntax so `carousel` and `window-chrome` compile without `gpui-material-components`. |
| `gpui-material-gallery` | → the shipped facade. The package provides the `gpui_material_story` library and a desktop executable outside the default workspace build. |
| `gpui-material-gallery-web` | → `gpui_material_story` (`apps/gallery` with `default-features = false`), `gpui-pre-web`, and `wasm-bindgen`. Browser WASM gallery host in `apps/gallery-web`, outside the default workspace build. |
| `xtask` | Documentation and dependency checks, build timings, and offline token generation. Independent of GPUI. |

Inputs, overlays, and navigation may use controls/display. The TextField editing model exposes editing commands to the composition layer, which integrates ExposedDropdown and the editing menu. Navigation provides slots for search and toolbars. Implementation crates share lower-level interfaces. The facade provides the user entry point. Production depends on gpui-base and uses `gpui-component` as an upstream integration reference.

A host can depend on `apps/gallery` with `default-features = false` to use `gpui_material_story` without the desktop launcher. Call `init_gallery` before opening the first window. Mount `Gallery::new` for the full catalog or `Story::new_view` for a single component example under a `gpui_base::Root`. The Story identifier can be used in a URL and resolved with `Story::find`.

<a id="状态与主题"></a>

## State and theme

Search and exposed dropdowns retain complete result identities and scroll state while GPUI's variable-height list constructs visible rows and bounded overscan. Search preserves focus handles by result ID; dropdowns keep focus in the Base editor and retain the active option ID. Measurement is invalidated for changed content, width, typography, the installed-font snapshot, rem size, and dropdown animation scale. A logical row anchor reveals an unmeasured keyboard target without laying out its entire prefix. The lightweight `List` remains suitable for small collections; passing it a visible slice alone does not implement full-model keyboard navigation.

The dropdown keeps a narrow IME-aware keyboard adapter over Base Input and Popup. The pinned Base Select/Combobox root adds its own semantic/focus owner and cannot veto action handling during composition, so wrapping the existing editable TextField would change its contract. Button and selection feedback share one presentation event adapter; Base still owns activation and controlled values, while Material retains ripple timing and shape transitions.

- Callers own business values and stable identifiers. Base owns interaction state, input, selection, and focus. Material owns the theme, state presentation policy, and additional composition state. Controlled components request changes through a common path. Document callback order and synchronous reentrancy boundaries.
- Expose semantic contracts such as variant, size, disabled, selected, and on_change, along with slots for component parts. Prefer concrete types for shared interfaces. Keep third-party color and shape types inside adapters.
- `MaterialTheme` is the project theme source, and `MaterialStrings` is the pure-value default label and accessibility copy table (stored as an app `Global` via `set_material_strings` / `material_strings` and optionally overridden per subtree via `ThemeScope::strings` / `current_material_strings`). The pinned Base `Theme` is an app `Global` with appearance, semantic tokens, and defaults for scrollbars, split resizing, plots, and caret blinking. `project_base_theme` / `current_base_theme` provide a single canonical Material-to-Base projection (colors, typography, M3 corner radii, shadows, M3 state-layer scrollbar styles, `MotionScheme` scrollbar motion collapsing to zero-duration under reduced motion, and resize handles) used for both the application Base global and local Base styling inside window or subtree scopes. Material resolves window and subtree themes and string tables during element layout, exposes interactive `Scrollbar` (wrapping `gpui_base::Scrollbar` with `is_bounds_visible` / reduced-motion 0 fps guards and RTL placement) alongside read-only `DisplayScrollbar`, attaches local Material scrollbars to multiline `TextField` editors and self-scrolling components, and carries the active scope into floating content and bound actions without mutating the Base global. Explicit per-component label setters always take precedence over `MaterialStrings`.
- Foundation maps Base interaction state to Material presentation. Disabled suppresses hover and active styles.
- A managed data file is the sole numeric source for tokens. xtask generates the Rust tables and index, which are checked in for ordinary builds. Foundation owns `polymorpher` adapters for all 35 Expressive Material shapes, general morphing, geometric clipping, exterior masking, and shape-aware hit testing so components share one shape pipeline without depending on `polymorpher` directly.

Foundation shares typography, ripple feedback, and the desktop shadow projection across component families. Press ripples are separate from hover, focus, and drag state layers; reduced motion uses a static press indication. Single-line text shares tracked glyph measurement and drawing. Wrapping text delegates line breaking to GPUI with Material font families, weight, size, and line height; the pinned native wrapping API does not expose custom letter spacing. GPUI's two-layer shadow projection is a desktop adaptation, not a pixel-identical reproduction of Android's platform shadow renderer.

<a id="依赖规则"></a>

## Dependency policy

Pin Base and GPUI as listed in [design sources](design-sources.md#gpui-and-base). For dependency proposals, record the purpose, enabled features, resolved graph, maintenance, licensing, and replacement boundaries in the issue or PR.

| Dependency or candidate | Purpose and constraints | Replacement boundary |
| --- | --- | --- |
| `gpui-base =0.13.0` / `gpui-pre =0.3.16` / `gpui-pre-platform =0.3.16` | Pin crates.io sources and retain the upstream pairing of `font-kit`, `x11`, `wayland`, and `runtime_shaders`. `test-support` is for tests; `inspector` is optional. Apache-2.0. | Foundation wraps public Base APIs; keep a single resolved GPUI core and platform package identity. |
| [`material-color-utils 0.1.3`][mcu-rust] | HCT, tonal palettes, and dynamic semantic colors. Disable default features to avoid `image`, `serde`, and `rayon`. Direct dependencies are `bon`, `indexmap`, `papaya`, and `thiserror`. Bundled license is Apache-2.0. | Adapt library types inside `theme`. |
| [`polymorpher 0.1.4`][polymorpher] | Rounded polygons and morphing. Retain the empty default feature set and use basic geometry. Directly depends on `euclid`. Apache-2.0. | Foundation owns GPUI path conversion and geometry adaptation. |
| [Material Symbols][symbols] | Pin the necessary assets and let applications replace icons. Apache-2.0. | Record distributed assets and licenses individually. |
| `jiff 1.0` and [Base Calendar][calendar] | The `date-time` feature enables a direct `jiff` dependency in extras with default features disabled, without pulling in `chrono` or `web-time`. MIT or Unlicense. | Base owns calendar and range draft transitions; `jiff::civil::{Date, Time, Weekday}` supplies checked calendar arithmetic and typed civil dates/times; application formatters and parsers control locale presentation. |
| [`rust-i18n 4.2.4`][i18n] | Optional application adapter, MIT. The project uses overridable text and formatters by default; this candidate introduces a macro and support crate. | Keep translation library types inside the application adapter. |

Lightweight value types (`MotionStatus`, `ReduceMotionPreference`, `CheckboxState`, `TooltipPositioner`, and `CubicBezier` presets) are owned by Material crates with internal `gpui-base` adapters so downstream callers do not depend on upstream value type identities. Public third-party re-exports are restricted to an explicit allowlist enforced by `cargo xtask check`:

| Intentional public boundary | Location | Rationale |
| --- | --- | --- |
| `gpui_base::input::{InputState, TextareaState, InputEvent, MaskPattern}` | `components::input` (`TextFieldState`, `TextAreaState`, `TextFieldEvent`, `TextFieldMaskPattern`) | Retained Base text-editing state entities, events, and structured mask patterns. |
| `gpui_base::slider::{SliderState, SliderEvent, SliderScale, SliderValue}` | `components::slider` and `foundation::range` | Retained Base slider state entity, events, scale, and value. |
| `gpui_base::ScrollbarHandle` | `components::display_scrollbar` | Scroll-handle trait implemented by GPUI and Base scroll containers. |
| `gpui_base::Root` and `gpui_base::Theme` | `foundation::MaterialRoot::open_window`, `foundation::current_base_theme`, `foundation::project_base_theme` | Base window overlay root and local Base theme projection for standalone Base widgets. |
| `gpui_base::TestSupportExt` and `gpui_base::test_support::{ElementSnapshot, TextSnapshot}` | `foundation::test` (`test-support` feature) | Opt-in headless UI test observation trait and immutable accessibility snapshots. |
| `web_time::Instant` | `foundation::Instant` (not re-exported at `gpui_material` root) | WASM-compatible monotonic timestamp matching `gpui::BackgroundExecutor::now()`. |
| `jiff::civil::{Date, Time, Weekday}` | `extras::date_time` (`date-time` feature) | Checked civil calendar and time values for date/time pickers. |

`material-color-utils`, `polymorpher`, `windows`, and `raw-window-handle` stay strictly private inside their owning crates.

Extras define families such as `expressive-groups`, `search`, `date-time`, and `carousel` as needed. Theme supports static data with `dynamic-color` and `serde` on demand. Keep image-based color extraction in tooling where possible. Required keyboard, semantics, and motion are part of complete component behavior.

Use package-level commands in CI and development to isolate theme, components, and Gallery. Prefer concrete internal types with type erasure where needed.

<a id="桌面适配边界"></a>

## Desktop adapter boundaries

| Mechanism | Adapter and boundary |
| --- | --- |
| Activation and drag | Base manages button activation and focus. Composition owns roving focus. Windows capture loss, disabling, and Esc feed the cancellation path. The pinned Windows GPUI lacks capture-loss events, so Foundation checks Win32 capture ownership on the UI thread during a drag. |
| Text and semantics | Base owns editing state, clipboard, fixed-bullet (`•`) masking, pre-commit `validate`/`pattern` filtering, structured `MaskPattern` formatting, and input handlers (Base 0.11.0 includes `longbridge/gpui-kit#4059`, redacting masked `text_for_range` IME queries). Material exposes `TextFieldObfuscationMode` (`Hidden`/`Visible`) and re-exports `TextFieldMaskPattern` rather than maintaining a separate display-only offset-mapping layer. GPUI owns the native bridge, glyph fallback, and layout. Use the same shaped line for measurement and drawing. Base 0.10.0+ handles Windows UI Automation RangeValue SetValue on its Slider. Material exposes one native range node per custom thumb and routes each action to the matching Base SliderState thumb. |
| Drawing and motion | Foundation reuses GPUI fill meshes for exact geometric path/rect/disc clipping, EvenOdd exterior backdrop masking, and shape-aware hit testing across convex and concave polygons. Non-rectangular polygon surfaces approximate shape-matched shadows with three translucent fills. Foundation unifies keyed spring/tween channels (`animate` / `animate_with_status`), entity-owned retargetable transitions (`RetargetTransition`), continuous loop clocks (`LoopClock`), and bounds visibility checks (`is_bounds_visible`) so mid-flight interruptions preserve spring velocity or shorten tween reversals proportionally, reduced motion settles immediately, and off-screen, clipped, inactive, or hidden components pause without scheduling idle frames. |
| Overlays and scrolling | Base Popover and Dialog own placement, scrim, and focus scope. Composition maps logical alignment and manages open state, focus restoration, and drag cancellation. GPUI hit occlusion can isolate inner scrolling. Value labels subscribe to Base SliderState. |
| Theme and dates | Application color transitions follow the target Slow Effects motion spec and project into the Base global on frame callbacks without disturbing overridden windows. Window and subtree themes supply complete local presentation (including multiline editor scrollbars and deferred exit overlays) to Material and its Base-backed controls, with `current_base_theme` available for standalone Base widgets. Reuse Base Calendar for date boundaries and disabled dates. |
| Window chrome | The optional `window-chrome` adapter in extras owns cross-platform title bar layout, theme typography, vector caption icons, macOS traffic-light insets, Linux CSD/SSD control routing, and accessible controls. GPUI and the host window system own native hit testing, move, resize, Snap Layouts, and traffic lights. The application retains its window options and close policy. |

`Icon::new(IconName::Favorite)` renders embedded official Material Symbols SVGs through GPUI; `.filled(true)` selects the official filled variant. Named icons inherit their control slot's text size and foreground so size variants, disabled ink and animated colors remain consistent. Outside a slot, set `.size(px(24.))`; `.color(ColorRole::Primary)` is an explicit override. Icons are decorative unless `.label(id, name)` is set; icon-only buttons retain their own accessible labels. `.mirror_in_rtl(true)` is opt-in for directional symbols, and `.rotate(...)` composes with it. Existing `Icon::svg` and `Icon::custom` remain available with their original 24dp/OnSurfaceVariant defaults. Embedded icons need no application asset registration or font. The [asset manifest](../crates/components/assets/material-symbols/manifest.toml) pins unchanged upstream files and hashes; the [license](../crates/components/assets/material-symbols/LICENSE) ships with them. Glyph placeholders and bespoke static icon paths are not used for built-in component icons; animated selection geometry stays in its owning component.

[mcu-rust]: https://github.com/RuurdBijlsma/material-color-utilities-rs/tree/d39ff59a1fca34bdc60e124de2f9f7541fff3c39
[polymorpher]: https://github.com/Aiving/polymorpher/tree/aaeb6f69b0ced6cc7079713994832b5d7ee3ff50
[symbols]: design-sources.md#source-code-and-algorithm-references
[calendar]: https://github.com/longbridge/gpui-kit/blob/f697c3133d55c64fa8a5b67926147fb3dadd276d/crates/base/src/calendar.rs
[i18n]: https://github.com/longbridge/rust-i18n/tree/5f3ea5ba03395f2f2908e3587e01788cfdfd3555
