# GPUI Material

[English](README.md) | 中文

<div align="center">
  <img src="./website/public/logo.svg" width="112" height="112" alt="GPUI Material 标志" />
  <p><strong>面向 GPUI 原生 Rust 桌面应用的 Material 3 Expressive 组件库、主题系统与自适应布局。</strong></p>
  <p>
    <a href="https://crates.io/crates/gpui-material"><img src="https://img.shields.io/crates/v/gpui-material?style=flat-square&color=6750A4" alt="crates.io" /></a>
    <a href="https://docs.rs/gpui-material"><img src="https://img.shields.io/docsrs/gpui-material?style=flat-square&color=625B71" alt="docs.rs" /></a>
    <a href="https://github.com/wangdiandao/gpui-material/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wangdiandao/gpui-material/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
    <a href="https://github.com/wangdiandao/gpui-material/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/gpui-material?style=flat-square&color=7D5260" alt="许可证：Apache-2.0" /></a>
    <img src="https://img.shields.io/badge/rustc-1.100%2B-orange?style=flat-square" alt="MSRV 1.100+" />
  </p>

[**文档网站**](https://wangdiandao.github.io/gpui-material/zh-CN/) · [**在线交互预览（WASM）**](https://wangdiandao.github.io/gpui-material/zh-CN/component/) · [**快速开始**](docs/integration.zh.md) · [**实战手册**](docs/cookbook.zh.md) · [**API 文档**](https://docs.rs/gpui-material)

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./docs/assets/gallery-overview-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="./docs/assets/gallery-overview-light.png" />
    <img src="./docs/assets/gallery-overview-light.png" alt="GPUI Material Gallery 概览" width="100%" />
  </picture>
</p>

## 核心特性

- **60+ 原生 Material 3 Expressive 组件。** 基于 GPUI 与 GPUI Base 构建，涵盖操作按钮、选择控件、支持原生输入法的文本字段、浮层、导航、可排序数据表、虚拟化层级树、命令面板、颜色选择器和富文本视图。
- **完整的 Material 3 主题体系。** 内置 18 套主题预设与浅色/深色外观，支持从任意种子色动态生成配色方案（`dynamic-color`），以及 15 级排版角色、35 种 Expressive 多边形和弹簧动效。
- **自适应桌面布局。** 提供断点感知的 `Scaffold`、`NavigationBar` / `NavigationRail`、`ListDetail`、`SupportingPane`、可嵌套的 `SplitPane`，以及跨平台自绘标题栏 `TitleBar`（`window-chrome`）。
- **按需编译，精简可控。** 默认提供核心组件集合，也支持关闭默认特性进行精简构建，按 Cargo feature 单独启用可选组件族。
- **贴合桌面应用开发体验。** 支持原生 IME、键盘遍历、焦点恢复、RTL 镜像、减弱动态效果、4,304 个 Material Symbols 图标（`gpui-material-design-symbols`）以及无头 UI 测试工具（`test-support`）。

## 界面预览

<table>
  <tr>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-data-views-dark.png" alt="深色模式下的 DataTable 实时演练场与生成的 Rust 代码" />
      <br />
      <sub><b>数据视图与实时演练场</b> — 可排序数据表、虚拟化层级树与虚拟列表，支持复制 Rust 代码</sub>
    </td>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-color-picker-light.png" alt="带有 2D HSV 色盘、色板与 HSLA 滑块的 ColorPicker 组件" />
      <br />
      <sub><b>丰富的桌面输入控件</b> — 2D 颜色选择器、日期/时间选择器、验证码与步进输入、IME 文本字段</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-color-dark.png" alt="Material 3 主题预设以及语义强调色与状态色角色" />
      <br />
      <sub><b>主题与语义色板</b> — 18 套内置预设、浅色/深色方案、种子色动态配色与协调状态色</sub>
    </td>
    <td width="50%" align="center">
      <img src="./docs/assets/gallery-adaptive-light.png" alt="带有导航轨道和 FAB 的自适应多窗格 ListDetail 布局" />
      <br />
      <sub><b>自适应多窗格布局</b> — 响应式导航轨道、列表详情、辅助窗格与可拖拽分栏</sub>
    </td>
  </tr>
</table>

## 快速开始

需要 **Rust 1.100.0+**（2024 Edition）。请锁定精确的 `gpui` 版本，确保应用与 `gpui-material` 共享同一套 `App`、`Window` 和 `Entity`：

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", default-features = false, features = ["font-kit", "x11", "wayland", "runtime_shaders"] }
gpui-material = "0.7.1"
```

先调用 `gpui_material::init` 安装 Material 主题和组件快捷键，再通过 `MaterialRoot::open_window` 打开窗口：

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

进一步了解 Material Symbols、自定义窗口标题栏和无头 UI 测试，请阅读[快速开始与集成指南](docs/integration.zh.md)；表单、动态主题、浮层和自适应导航的常见写法见[实战手册](docs/cookbook.zh.md)。

## 体验 Gallery

无需安装即可在浏览器中打开[在线 WebAssembly 组件预览](https://wangdiandao.github.io/gpui-material/zh-CN/component/)，也可以克隆仓库运行原生桌面 Gallery，体验主题切换、交互演练场、可复制的 Rust 代码和窗口自适应缩放：

```sh
git clone https://github.com/wangdiandao/gpui-material.git
cd gpui-material
cargo gallery
```

可通过参数直达指定页面或模式，例如 `cargo gallery --dark`、`cargo gallery data-views` 或 `cargo gallery --window-chrome`。

Windows 11 x64（MSVC）是主要支持环境；macOS ARM64 和 Linux x64 纳入 CI 构建与自动化测试。各平台构建条件见[平台支持](docs/integration.zh.md#platform-support)与[开发指南](docs/development.zh.md)。

## 组件与特性

默认 `full` 特性会直接从 `gpui_material` 导出核心组件：

- **操作与选择。** 按钮、切换按钮、图标按钮、悬浮操作按钮、复选框、单选组、开关、芯片和滑块。
- **内容与反馈。** 卡片、表面容器、35 种 Expressive 形状、列表、设置项瓦片、头像、徽标、分隔线、骨架屏、滚动条、进度与加载指示器、横幅和 Snackbar。
- **输入与浮层。** 填充、描边、多行和安全文本字段，下拉选择、菜单、弹出层、提示、对话框以及底部/侧边 Sheet。
- **导航与布局。** 顶部/底部应用栏、标签页、步骤条、面包屑、导航栏/导航轨道/导航抽屉、Scaffold、自适应列表详情 / 辅助窗格 / Feed 以及分栏视图。

按需在 `gpui-material` 上启用可选 Cargo 特性（也可关闭默认特性进行[精简构建](docs/cookbook.zh.md#feature-flags-and-slim-builds)）：

| 特性 | 提供能力 |
| --- | --- |
| `expressive-groups` | 按钮组和分割按钮 |
| `toolbars` | FAB 菜单、悬浮工具栏和停靠工具栏 |
| `search` | 搜索栏和搜索视图 |
| `date-time` | 日期、日期范围和时间选择器 |
| `carousel` | 六种轮播布局与滚动视差 |
| `data-views` | 可排序数据表、虚拟化层级树和虚拟列表 |
| `disclosure` | 可展开/收起容器、手风琴与桌面分页栏 |
| `command-palette` | `Ctrl+K` / `Cmd+K` 风格模态命令面板 |
| `specialized-inputs` | 标签组合框、数值步进输入、验证码输入和颜色选择器 |
| `rich-text` | 可选 Material 文本和 Markdown/HTML 富文本视图 |
| `window-chrome` | 跨平台自绘标题栏、窗口控制按钮和桌面菜单栏 |
| `dynamic-color` | 从种子色生成配色方案 |
| `serde` | 主题数据序列化 |
| `test-support` | 无头 UI 测试辅助工具（`dev-dependencies`） |

如需使用完整的 Material Symbols 图标集（覆盖桌面与 WASM 的 4,304 个图标），可添加配套 crate `gpui-material-design-symbols = "0.7.0"`（见[配置说明](docs/integration.zh.md#material-symbols)）。完整的控件与变体列表见[组件文档](docs/component.zh.md)。

## 项目文档

- [文档网站](https://wangdiandao.github.io/gpui-material/zh-CN/) — 使用指南、主题参考与在线 WASM 预览
- [快速开始与集成](docs/integration.zh.md) — 依赖锁定、最小应用、Material Symbols 与 UI 测试
- [实战手册](docs/cookbook.zh.md) — 状态管理、表单、动态主题、自适应布局与精简构建
- [组件文档](docs/component.zh.md) — 核心与可选控件、变体及特性开关
- [主题系统](docs/theme/theme.zh.md) — 色彩、排版、形状、动效、密度与 Token
- [架构与依赖](docs/architecture.zh.md) — Crate 分层、状态所有权与依赖策略
- [文档索引](docs/index.zh.md) · [贡献指南](CONTRIBUTING.zh.md) · [变更日志](CHANGELOG.md)

## 许可证

项目原创代码和文档采用 [Apache-2.0](LICENSE)。随包资源和依赖的许可见[第三方声明](THIRD_PARTY_NOTICES.zh.md)。
