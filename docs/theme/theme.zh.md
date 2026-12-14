# 主题系统

[English](theme.md) | 中文

`gpui-material-theme` 是独立于 GPUI 的纯 Rust crate，提供 `MaterialTheme`（颜色、排版、动效、布局/密度）、形状与 `MaterialStrings`。

| 模块 | API 与默认值 |
| --- | --- |
| 颜色 | `ColorScheme::baseline(Appearance)`（`Light`/`Dark`）、`ContrastLevel`、`ColorRole::on_role`、`set_color` / `with_color`、`Argb`、`surface_at_elevation`、`Info` / `Success` / `Warning` 状态色对。 |
| 动态配色 | `dynamic-color`：`MaterialTheme::from_seed`、`from_seed_with`（`DynamicVariant`、`SpecVersion`）、18 套 `ThemePreset`、`harmonize_color`、`custom_color`。 |
| 排版 | 15 级 `TypeRole`（常规 + 强调）、`Typography::with_text_scale`（0.5–2.0，默认 1.0）、`FontFamilies`（Roboto 及系统无衬线/CJK 回退）。 |
| 形状 | `CornerShape`（支持 RTL 的逻辑圆角）、全部 35 种 Expressive `MaterialShape` 多边形。 |
| 动效 | `MotionScheme::Standard`（默认）/ `Expressive`；空间与效果弹簧（`Fast` / `Default` / `Slow`）；减弱动效下立即落位。 |
| 布局与密度 | 断点 `600`、`840`、`1200`、`1600` dp；密度 `Compact`（−4）、`Standard`（0）、`Comfortable`（+4）；最小交互尺寸 `48` dp；支持 RTL 的 `LogicalEdges`。 |
| 默认文案 | `MaterialStrings` 内置 UI/无障碍文案（`set_material_strings`、`ThemeScope::strings`）。 |
| 序列化 | `serde`：为主题类型提供 `Serialize` / `Deserialize`。 |

通过 `MaterialTheme` 链式配置（`colors`、`typography`、`motion`、`layout`、`density`、`direction`）；在 `gpui-material-foundation` 中全局生效（`set_material_theme`）、按窗口覆盖（`set_window_material_theme`）或覆盖子树（`ThemeScope`），并用 `ContrastPreference` / `sync_system_contrast` 同步系统对比度。

<a id="token-data"></a>

## Token 数据

[tokens/material.json](../../tokens/material.json) 是 Reference、System 与 Component Token 的唯一数值源（[生成索引](token-index.zh.md)）。

```powershell
cargo xtask tokens
cargo xtask tokens --check
cargo xtask docs --write docs/theme/token-index.md
```

<a id="sources-and-desktop-decisions"></a>

## 来源与桌面裁决

- 静态颜色、排版、圆角、海拔与动效：锁定的 Compose Material 3（`1.5.0-rc01`）。
- `MaterialShape`：Compose `MaterialShapes.kt` 与 AndroidX `graphics-shapes`（`1.1.0`）。
- 断点遵循 Material 3；48 dp 最小目标取自 Compose；密度步进、字体回退与减弱动效立即落位为桌面端约定。

锁定版本与校验和见[设计依据](../design-sources.zh.md)。
