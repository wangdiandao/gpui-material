# 架构与依赖

[English](architecture.md) | 中文

GPUI Material 提供 Material 的 Token、主题、视觉状态、布局和组合。GPUI Base 提供可复用的行为、焦点、输入、滚动、状态和基础设施。准确版本见[设计依据](design-sources.zh.md#gpui-and-base)。

<a id="crate-dependency-direction"></a>

## Crate 依赖方向

箭头从调用方指向依赖。下表说明各层的依赖与职责。

| Crate | 依赖与责任 |
| --- | --- |
| `gpui-material-theme` | 纯 Rust。维护 Token、语义色、排版、形状描述、动效参数、布局策略和默认文案（`MaterialStrings`）。公开纯值类型。 |
| `gpui-material-foundation` | → theme、gpui-base、同源 GPUI。提供 MaterialRoot、主题投影、绘制、状态层、ripple、几何与动效适配。 |
| `gpui-material-components` | → foundation，必要时 → theme。提供轻量核心展示原语及按组划分的核心组件特性（`actions`、`selection`、`inputs`、`surfaces`、`feedback`、`navigation`；`default = ["full"]`）。 |
| `gpui-material-extras` | → components（仅启用各组件族所需的组件分组）、foundation 和所需的 theme API。按组件族启用，独立声明额外依赖。 |
| `gpui-material-design-symbols` | 提供完整 Material Symbols 目录的配套库，从可变字形轮廓生成 SVG。应用将结果传给 `Icon::svg_data`。[集成方法](integration.zh.md#material-symbols) |
| `gpui-material` | → 已交付的公开实现 crate。将 `gpui-material-components` 设为可选依赖（通过 `display` 与各核心组件分组启用，`default = ["full"]`），并用显式 `dep:` 转发 extras 与主题特性，使仅启用 `carousel` 或 `window-chrome` 时完全不编译 `gpui-material-components`。 |
| `gpui-material-gallery` | → 已交付的门面。同一个包提供 `gpui_material_story` 库和桌面可执行程序，排除在 Workspace 默认构建之外。 |
| `gpui-material-gallery-web` | → `gpui_material_story`（以 `default-features = false` 依赖 `apps/gallery`）、`gpui-pre-web` 与 `wasm-bindgen`。位于 `apps/gallery-web` 的浏览器 WASM Gallery 宿主，排除在 Workspace 默认构建之外。 |
| `xtask` | 文档与依赖检查、构建计时和 Token 离线生成。保持 GPUI 无关。 |

controls/display 可被 inputs、overlays、navigation 使用。TextField 的编辑模型向组合层提供编辑命令，ExposedDropdown 和编辑菜单由组合层衔接。navigation 使用 slot 接入搜索和工具条。实现 crate 通过底层接口共享代码，门面仅负责用户入口。生产依赖链使用 gpui-base，`gpui-component` 作为上游集成参考。

宿主可以用 `default-features = false` 依赖 `apps/gallery`，直接使用 `gpui_material_story`。打开第一个窗口前调用 `init_gallery`。在 `gpui_base::Root` 下用 `Gallery::new` 放置完整目录，或用 `Story::new_view` 放置单个组件示例。URL 可以使用 Story 标识符，并通过 `Story::find` 查找对应示例。

<a id="state-and-theme"></a>

## 状态与主题

Search 和 exposed dropdown 保留完整结果标识及滚动状态，由 GPUI 可变高度列表构建可见行和有限的预渲染行。Search 按结果 ID 保留焦点句柄；dropdown 将焦点留在 Base 编辑器，并保留活动选项 ID。内容、宽度、字体、已安装字体快照、rem 大小及下拉动画缩放变化时，相应测量缓存失效。键盘跳向尚未测量的行时使用逻辑行锚点，无需先布局全部前置行。轻量 `List` 继续适用于小集合；仅向它传入可见切片不能实现完整数据模型的键盘导航。

Dropdown 在 Base Input 和 Popup 之上保留处理 IME 的窄键盘适配层。固定版本的 Base Select/Combobox 根节点会增加自己的语义和焦点所有者，且无法在输入法组合期间否决动作处理，直接包装现有可编辑 TextField 会改变契约。按钮和选择控件共享一个呈现事件适配器；Base 仍负责激活与受控值，Material 保留涟漪时间和形状过渡。

- 调用者拥有业务值和稳定标识。Base 持有交互所需的状态、输入、选择和焦点。Material 持有主题、状态呈现策略及新增组合状态。受控组件通过同一路径请求变更，文档注明回调的执行次序及同步重入边界。
- 组件按语义公开 variant、size、disabled、selected、on_change 等必要契约，开放与组成部分对应的 slot。共享接口以具体类型为主，第三方颜色/形状类型留在适配层。
- `MaterialTheme` 是项目的主题源，`MaterialStrings` 是纯值的默认控件标签与无障碍文案表（通过 `set_material_strings` / `material_strings` 存入 App `Global`，并可通过 `ThemeScope::strings` / `current_material_strings` 按子树覆盖）。固定版本的 Base `Theme` 通过 App `Global` 读取，包含 appearance、语义 Token、滚动条、分割调整、plot 与光标闪烁默认值。`project_base_theme` / `current_base_theme` 提供统一的 Material→Base 投影（色彩、排版、M3 圆角、阴影、M3 状态层滚动条样式、在减少动态效果下归零的 `MotionScheme` 滚动条动效和分隔手柄），同时服务于应用级 Base 全局投影与窗口/子树作用域内的局部 Base 样式。Material 在元素布局时解析窗口和子树主题与文案表，提供包装 `gpui_base::Scrollbar` 的可交互 `Scrollbar`（内置 `is_bounds_visible` / 减少动态效果 0 fps 保护与 RTL 镜像）并与只读 `DisplayScrollbar` 并列，为多行 `TextField` 编辑器及自带滚动的组件接入局部 Material 滚动条，并将当前作用域传递到浮层内容和绑定回调，而不篡改 Base 全局主题。显式的组件级标签设置器始终优先于 `MaterialStrings`。
- foundation 将 Base 交互状态映射为 Material 呈现。禁用会压制 hover 和 active 样式。
- Token 用受控数据文件作唯一数值源。xtask 生成 Rust 表和索引并提交生成物，日常构建使用仓库内数据。Foundation 统一封装 `polymorpher` 以提供全部 35 种 Expressive Material 形状、通用变形、几何裁剪、外部遮罩与形状感知命中检测，使各组件共享同一套形状管线而无需直接依赖 `polymorpher`。

Foundation 为各组件族共享排版、涟漪反馈和桌面阴影投影。按压涟漪与悬停、焦点、拖动状态层分离；减少动效时使用静态按压提示。单行文字用同一份含字距的字形布局测量和绘制。换行文字将断行交给 GPUI，应用 Material 字体族、字重、字号和行高；固定版本的原生换行接口不开放自定义字距。GPUI 的双层阴影投影属于桌面适配，并非逐像素复刻 Android 的平台阴影渲染器。

<a id="dependency-policy"></a>

## 依赖规则

按[设计依据](design-sources.zh.md#gpui-and-base)锁定 Base 与 GPUI。提议变更依赖时，在 Issue 或 PR 记录用途、启用的 feature、解析后的依赖图、维护情况、许可和替换边界。

| 依赖或候选 | 用途与约束 | 封装与替换边界 |
| --- | --- | --- |
| `gpui-base =0.13.0` / `gpui-pre =0.3.16` / `gpui-pre-platform =0.3.16` | 固定 crates.io 来源，沿用上游平台的 `font-kit`、`x11`、`wayland`、`runtime_shaders` 配对；`test-support` 供测试，`inspector` 可选。Apache-2.0。 | Base 公共接口通过 foundation 封装，确保解析出单一的 GPUI 核心与平台包身份。 |
| [`material-color-utils 0.1.3`][mcu-rust] | HCT、色板和动态语义色。关闭默认 feature，避免 `image`、`serde`、`rayon`；直接依赖 `bon`、`indexmap`、`papaya`、`thiserror`。包内 LICENSE 为 Apache-2.0。 | 库类型由 `theme` 内部适配。 |
| [`polymorpher 0.1.4`][polymorpher] | 圆角多边形和 morph，保留默认空 feature，只使用基础几何；直接依赖 `euclid`。Apache-2.0。 | GPUI 路径转换与几何适配集中在 foundation。 |
| [Material Symbols][symbols] | 使用固定版本的必要资源，应用可替换图标。Apache-2.0。 | 逐项登记分发资产和许可证。 |
| `jiff 1.0` 与 [Base Calendar][calendar] | `date-time` 特性在 extras 中启用直接 `jiff` 依赖并关闭默认特性，不拉入 `chrono` 或 `web-time`。MIT 或 Unlicense。 | Base 管理日历及日期范围的草稿状态；`jiff::civil::{Date, Time, Weekday}` 提供边界检查的日历运算与日期时间类型；应用通过格式化和解析接口控制本地化显示与输入。 |
| [`rust-i18n 4.2.4`][i18n] | 可选应用适配，MIT。项目默认使用可覆盖文案和格式化器，该候选会引入宏与支持库。 | 翻译库类型由应用适配封装。 |

轻量值类型（`MotionStatus`、`ReduceMotionPreference`、`CheckboxState`、`TooltipPositioner` 与 `CubicBezier` 预设）由 Material crate 自行定义并在内部适配 `gpui-base`，避免下游依赖上游值类型身份。公开的第三方重导出受 `cargo xtask check` 强制校验，仅允许下列显式边界：

| 刻意保留的公开边界 | 所在位置 | 原因 |
| --- | --- | --- |
| `gpui_base::input::{InputState, TextareaState, InputEvent, MaskPattern}` | `components::input`（`TextFieldState`、`TextAreaState`、`TextFieldEvent`、`TextFieldMaskPattern`） | Base 持有的文本编辑状态实体、事件与结构化掩码模式。 |
| `gpui_base::slider::{SliderState, SliderEvent, SliderScale, SliderValue}` | `components::slider` 与 `foundation::range` | Base 持有的滑块状态实体、事件、刻度与数值。 |
| `gpui_base::ScrollbarHandle` | `components::display_scrollbar` | GPUI 与 Base 滚动容器实现的滚动句柄 trait。 |
| `gpui_base::Root` 与 `gpui_base::Theme` | `foundation::MaterialRoot::open_window`、`foundation::current_base_theme`、`foundation::project_base_theme` | Base 窗口浮层根节点，以及供独立 Base 控件使用的局部主题投影。 |
| `gpui_base::TestSupportExt` 与 `gpui_base::test_support::{ElementSnapshot, TextSnapshot}` | `foundation::test`（`test-support` 特性） | 按需启用的无头 UI 测试观测 trait 与不可变无障碍快照。 |
| `web_time::Instant` | `foundation::Instant`（不在 `gpui_material` 根路径重导出） | 与 `gpui::BackgroundExecutor::now()` 一致的桌面/WASM 单调时间戳类型。 |
| `jiff::civil::{Date, Time, Weekday}` | `extras::date_time`（`date-time` 特性） | 日期与时间选择器使用的民用日历与时间值类型。 |

`material-color-utils`、`polymorpher`、`windows` 与 `raw-window-handle` 始终完全私有地封装在所属 crate 内部。

extras 按实际需要定义 `expressive-groups`、`search`、`date-time`、`carousel` 等组件族。主题支持静态数据，`dynamic-color` 与 `serde` 按需启用，图片提色优先留在工具层。组件所需键盘、语义和动效属于完整行为。

CI 和日常开发用包级命令隔离主题、组件及 Gallery，优先使用具体内部类型及按需的类型擦除。

<a id="desktop-adapter-boundaries"></a>

## 桌面适配边界

| 机制 | 适配与边界 |
| --- | --- |
| 激活与拖动 | Base 管理按钮激活与焦点，组合层保留 roving 焦点策略。Windows 捕获丢失、禁用和 Esc 汇入取消路径。固定版本的 Windows GPUI 缺少捕获丢失事件，Foundation 因此在拖动期间于 UI 线程检查 Win32 捕获所有权。 |
| 文本和语义 | Base 持有编辑状态、剪贴板、固定圆点（`•`）掩码、提交前 `validate`/`pattern` 过滤、结构化 `MaskPattern` 格式化以及输入处理器（Base 0.11.0 已包含 `longbridge/gpui-kit#4059`，对掩码态 `text_for_range` 输入法查询做脱敏）。Material 暴露 `TextFieldObfuscationMode`（`Hidden`/`Visible`）并重导出 `TextFieldMaskPattern`，不另建独立的仅显示偏移映射层。GPUI 持有原生桥接、字形回退和布局。同一 shaped line 用于度量及绘制。Base 0.10.0+ 的 Slider 处理 Windows UI Automation RangeValue 的 SetValue 动作。Material 为每个自定义滑块提供独立的原生范围节点，将动作交给 Base SliderState 中对应的滑块。 |
| 绘制与动效 | foundation 复用 GPUI 的填充网格，为凸、凹多边形统一提供精确的路径/矩形/圆盘裁剪、EvenOdd 外部背景遮罩与形状感知命中检测。非矩形多边形表面以三层半透明填充近似同形阴影。foundation 统一提供键值化弹簧/补间通道（`animate` / `animate_with_status`）、实体可重定向过渡（`RetargetTransition`）、连续循环时钟（`LoopClock`）与边界可见性判定（`is_bounds_visible`）：动画中断保留弹簧速度，反向补间按进度比例缩短时长，减少动效立即落位，屏外/被裁剪/非活动/隐藏组件自动暂停且不请求空转帧。 |
| 浮层与滚动 | Base Popover 和 Dialog 持有放置、遮罩和焦点范围。组合层映射逻辑对齐，管理开关、回焦与拖动取消。独占内层滚动可通过 GPUI 命中遮蔽实现。值标签订阅 Base SliderState。 |
| 主题和日期 | 应用色彩过渡遵循目标 Slow Effects 动效规格，通过帧回调投影到 Base 全局主题且不干扰带局部覆盖的窗口。窗口和子树主题为 Material 及其 Base 控件提供完整的局部样式（包括多行编辑器滚动条与延迟退出浮层），独立 Base 控件也可使用 `current_base_theme`。日期边界和禁用行为复用 Base Calendar。 |
| 跨平台窗口标题栏 | extras 中的可选 `window-chrome` 适配负责跨平台标题栏布局、主题排版、矢量控制图标、macOS 交通灯留白、Linux CSD/SSD 控件路由与无障碍控件。GPUI 与宿主窗口系统负责原生命中测试、窗口移动、缩放、贴靠布局及交通灯绘制。窗口选项与关闭策略由应用管理。 |

`Icon::new(IconName::Favorite)` 通过 GPUI 绘制内嵌的官方 Material Symbols SVG；`.filled(true)` 选择官方填充版本。具名图标继承控件图标槽的文字尺寸和前景色，使尺寸变体、禁用颜色和颜色动画保持一致。图标槽外使用 `.size(px(24.))` 明确尺寸，`.color(ColorRole::Primary)` 可显式覆盖颜色。图标默认仅作装饰，只有设置 `.label(id, name)` 才暴露独立图像语义；纯图标按钮仍由按钮提供无障碍名称。方向图标通过 `.mirror_in_rtl(true)` 显式启用 RTL 镜像，并可与 `.rotate(...)` 组合。原有 `Icon::svg` 和 `Icon::custom` 保留 24dp/OnSurfaceVariant 默认值。内嵌图标不需要应用注册资源，也不依赖字体。[资源清单](../crates/components/assets/material-symbols/manifest.toml) 固定未经修改的上游文件和哈希，并随附[许可证](../crates/components/assets/material-symbols/LICENSE)。内置组件图标不使用字符占位或自绘静态路径，选择控件的动态几何仍由所属组件负责。

[mcu-rust]: https://github.com/RuurdBijlsma/material-color-utilities-rs/tree/d39ff59a1fca34bdc60e124de2f9f7541fff3c39
[polymorpher]: https://github.com/Aiving/polymorpher/tree/aaeb6f69b0ced6cc7079713994832b5d7ee3ff50
[symbols]: design-sources.zh.md#source-code-and-algorithm-references
[calendar]: https://github.com/longbridge/gpui-kit/blob/f697c3133d55c64fa8a5b67926147fb3dadd276d/crates/base/src/calendar.rs
[i18n]: https://github.com/longbridge/rust-i18n/tree/5f3ea5ba03395f2f2908e3587e01788cfdfd3555
