# Theme system

English | [中文](theme.zh.md)

`gpui-material-theme` is a pure-Rust crate providing `MaterialTheme` (colors, typography, motion, layout/density), shapes, and `MaterialStrings`.

| Area | APIs & defaults |
| --- | --- |
| Color | `ColorScheme::baseline(Appearance)` (`Light`/`Dark`), `ContrastLevel`, `ColorRole::on_role`, `set_color` / `with_color`, `Argb`, `surface_at_elevation`, `Info` / `Success` / `Warning` pairs. |
| Dynamic color | `dynamic-color`: `MaterialTheme::from_seed`, `from_seed_with` (`DynamicVariant`, `SpecVersion`), 18 `ThemePreset`s, `harmonize_color`, `custom_color`. |
| Typography | 15 `TypeRole`s (baseline + emphasized), `Typography::with_text_scale` (0.5–2.0, default 1.0), `FontFamilies` (Roboto + platform sans/CJK fallbacks). |
| Shape | `CornerShape` (RTL-aware logical corners), all 35 Expressive `MaterialShape` polygons. |
| Motion | `MotionScheme::Standard` (default) / `Expressive`; Spatial & Effects springs (`Fast`, `Default`, `Slow`); reduced motion settles immediately. |
| Layout & density | Breakpoints `600`, `840`, `1200`, `1600` dp; density `Compact` (−4), `Standard` (0), `Comfortable` (+4); min interactive target `48` dp; RTL-aware `LogicalEdges`. |
| Strings | `MaterialStrings` default UI/a11y labels (`set_material_strings`, `ThemeScope::strings`). |
| Serialization | `serde`: `Serialize` / `Deserialize` on theme values. |

Configure via `MaterialTheme` builders (`colors`, `typography`, `motion`, `layout`, `density`, `direction`). Apply via `gpui-material-foundation`: global (`set_material_theme`), per-window (`set_window_material_theme`), or subtree (`ThemeScope`); sync OS contrast via `ContrastPreference` / `sync_system_contrast`.

<a id="token-数据"></a>

## Token data

[tokens/material.json](../../tokens/material.json) is the numeric source for Reference, System, and Component tokens ([generated index](token-index.md)).

```powershell
cargo xtask tokens
cargo xtask tokens --check
cargo xtask docs --write docs/theme/token-index.md
```

<a id="来源与桌面裁决"></a>

## Sources and desktop decisions

- Static colors, typography, corners, elevation, motion: pinned Compose Material 3 (`1.5.0-rc01`).
- `MaterialShape`: Compose `MaterialShapes.kt` & AndroidX `graphics-shapes` (`1.1.0`).
- Breakpoints follow Material 3; 48 dp target follows Compose; density offsets, font fallbacks, and instant reduced motion are desktop conventions.

Pinned versions & checksums: [Design sources](../design-sources.md).
