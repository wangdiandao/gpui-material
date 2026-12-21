# 架构与依赖

[English](architecture.md) | 中文

GPUI Material 负责 Material Token、主题、视觉状态与组合；GPUI Base 负责可复用交互、焦点、输入与滚动（锁定版本见[设计依据](design-sources.zh.md#gpui-and-base)）。

<a id="crate-dependency-direction"></a>

## Crate 依赖方向

| Crate | 依赖 | 职责 |
| --- | --- | --- |
| `gpui-material-theme` | 纯 Rust | Token、颜色、排版、形状、动效、布局与 `MaterialStrings`。 |
| `gpui-material-foundation` | `theme`、`gpui-base`、`gpui` | `MaterialRoot`、主题投影、涟漪、状态层、裁剪与动效。 |
| `gpui-material-components` | `foundation`、`theme` | 核心展示原语及按 feature 分组的核心组件（`default = ["full"]`）。 |
| `gpui-material-extras` | 可选 `components`、`foundation`、`theme` | 按 Cargo feature 启用的可选组件族（`default = []`）。 |
| `gpui-material-design-symbols` | 纯 Rust / WASM | 完整 Material Symbols 目录，生成 SVG 供 `Icon::svg_data` 使用（[用法](integration.zh.md#material-symbols)）。 |
| `gpui-material` | `theme`、`foundation`、可选 `components`/`extras` | 下游门面（`components` 与 `extras` 由 `dep:` 门控）。 |
| `gpui-material-gallery` | `gpui-material` | `gpui_material_story` 示例库与桌面展示应用。 |
| `gpui-material-gallery-web` | `gpui_material_story`、`gpui_platform_web` | 浏览器 WASM 展示宿主。 |
| `xtask` | 独立工具 | 文档、Token、代码片段、API 边界、依赖图、构建计时与基线检查。 |

<a id="state-and-theme"></a>

## 状态与主题

- **状态归属** — 应用持有业务值与稳定 ID；`gpui-base` 持有输入、焦点与交互；Material 持有主题、视觉与组合状态。
- **主题解析** — `MaterialTheme`：`ThemeScope` → 窗口覆盖 → 应用全局（`MaterialStrings`：组件设置 → `ThemeScope::strings` → 应用全局）。`project_base_theme` / `current_base_theme` 投影到 Base 而不污染 `gpui_base::Theme::global`。
- **Token 与形状** — `tokens/material.json` 为唯一数值源（`cargo xtask tokens`）。Foundation 封装 `polymorpher`，提供 35 种 Expressive 多边形、裁剪与命中测试。
- **虚拟化** — `SearchView` 与 `ExposedDropdown` 按稳定 ID 虚拟化渲染行，保持焦点句柄与滚动锚点。

<a id="dependency-policy"></a>

## 依赖规则

按[设计依据](design-sources.zh.md#gpui-and-base)锁定 GPUI 与 Base。新增依赖须说明用途、feature、许可与边界。

| 依赖 | 用途与许可 | 边界 |
| --- | --- | --- |
| `gpui-base =1.1.0`、`gpui =0.3.0`、`gpui_platform =0.3.0`、`gpui_platform_web =0.3.0`（可选 `gpui-fast`：`gpui-fast =0.1.24`、`gpui-fast-platform =0.1.24`、`gpui-fast-web =0.1.24`） | 运行时与交互原语（Apache-2.0）。 | 单一活动 GPUI 包身份，在 `foundation` 内适配。 |
| [`material-color-utils 0.1.3`][mcu-rust] | HCT 与动态配色（`default-features = false`，Apache-2.0）。 | 私有于 `theme`。 |
| [`polymorpher 0.1.4`][polymorpher] | 多边形与形变（`default-features = false`，Apache-2.0）。 | 私有于 `foundation`。 |
| [Material Symbols][symbols] | 锁定图标 SVG 与可变字体（Apache-2.0）。 | 按 crate 维护清单与许可。 |
| `jiff 1.0` 与 [Base Calendar][calendar] | `date-time` 日期时间（`default-features = false`，MIT/Unlicense）。 | 在 `gpui_material::date_time` 下重导出。 |

公开 API 允许的第三方边界（7 条 `pub use` 白名单由 `cargo xtask api-boundary` 校验，另含仅限于 `foundation` 的 `gpui_base::Theme` 返回类型）：

| 公开边界 | 位置 |
| --- | --- |
| `gpui_base::input::{InputState, TextareaState, InputEvent, MaskPattern}` | `components::input`（`TextField*`、`TextAreaState`） |
| `gpui_base::slider::{SliderState, SliderEvent, SliderValue}` | `components::slider`、`foundation::range` |
| `gpui_base::ScrollbarHandle` | `components::display_scrollbar` |
| `gpui_base::TestSupportExt`、`gpui_base::test_support::{ElementSnapshot, TextSnapshot}` | `foundation::test`（`test-support`） |
| `web_time::Instant` | `foundation::Instant`（不在门面根重导出） |
| `jiff::civil::{Date, Time, Weekday}` | `extras::date_time`（`date-time`） |
| `gpui_base::Theme`（仅签名） | `foundation::{current_base_theme, project_base_theme}`（不在门面根重导出） |

严格私有：`material-color-utils`、`polymorpher`、`windows`、`raw-window-handle`。

<a id="desktop-adapter-boundaries"></a>

## 桌面适配边界

| 机制 | 适配与边界 |
| --- | --- |
| 激活与拖拽 | Base 负责激活与焦点；组合层负责漫游焦点；Foundation 检查 Win32 捕获（`DragCapture`）。 |
| 文本与 IME | Base 负责编辑、剪贴板、`•` 遮罩、校验与 IME 脱敏；Material 暴露 `TextFieldObfuscationMode` 与 `TextFieldMaskPattern`。 |
| 绘制与动效 | 几何裁剪、EvenOdd 外部遮罩、形状命中测试、带键弹簧/补间，离屏或减弱动效下 0 fps 暂停。 |
| 浮层与滚动 | Base `Popover`/`Dialog` 负责定位、遮罩与焦点范围；Material 映射 RTL 锚点并隔离嵌套滚动。 |
| 窗口标题栏 | 可选 `window-chrome` 负责标题栏布局、矢量按钮、macOS 交通灯留白与 Linux CSD/SSD 路由；GPUI/系统负责移动、缩放与贴靠布局。 |
| 图标 | `Icon::new(IconName::...)` 渲染内嵌 Material Symbols SVG 并继承字号/前景色（[清单](../crates/components/assets/material-symbols/manifest.toml)、[许可](../crates/components/assets/material-symbols/LICENSE)）。 |

[mcu-rust]: https://github.com/RuurdBijlsma/material-color-utilities-rs/tree/d39ff59a1fca34bdc60e124de2f9f7541fff3c39
[polymorpher]: https://github.com/Aiving/polymorpher/tree/aaeb6f69b0ced6cc7079713994832b5d7ee3ff50
[symbols]: design-sources.zh.md#source-code-and-algorithm-references
[calendar]: https://github.com/longbridge/gpui-kit/blob/f697c3133d55c64fa8a5b67926147fb3dadd276d/crates/base/src/calendar.rs
