# 开发指南

[English](development.md) | 中文

<a id="contribution-workflow-and-branch-naming"></a>

## 贡献流程与分支命名

- Issue、提案与 PR 评审见[参与贡献](../CONTRIBUTING.zh.md)。
- 基于 `main` 拉取 `<类型>/<简短主题>` 分支（`feat/`、`fix/`、`docs/`、`test/`、`refactor/`、`ci/`、`chore/`、`release/`）并关联对应 Issue。

<a id="workspace-and-component-development"></a>

## Workspace 与组件开发

- 生产库位于 `crates/`，桌面端与 WASM Gallery 位于 `apps/gallery/` 与 `apps/gallery-web/`，工程工具位于 `xtask/`。
- 默认工作区成员：`gpui-material-theme`（`crates/theme`）与 `xtask`（见[架构与依赖](architecture.zh.md)）。

<a id="coding-conventions"></a>

## 编码规范

- 修改代码时同步更新双语文档（`foo.md`、`foo.zh.md`），并运行 `cargo xtask docs --write <英文路径>` 刷新校验记录。
- `theme` 保持纯 Rust，`foundation` 负责 GPUI/Base 适配；业务值与输入状态归属应用或 Base。
- 按职责拆分模块，收窄内部可见性（`pub(super)` / `pub(crate)`），将 `#[cfg(test)]` 测试放在子模块。

<a id="testing-conventions"></a>

## 测试规范

优先选用最低有效测试层：

| 层级 | 位置 | 范围 |
| --- | --- | --- |
| 单元测试 | `crates/` 内 `#[test]` | 纯逻辑：Token、数学、几何、解析与状态迁移。 |
| 门面集成测试 | `crates/material/tests/integration/` | 公开门面契约、`gpui_material::test`、`ThemeScope` 与端到端流程。 |
| Gallery 无头测试 | `apps/gallery/src/` | 呈现效果、几何裁剪、动效与 Gallery 外壳。 |
| 离屏像素测试 | `apps/gallery/tests/rendering.rs`（`--test rendering`） | GPU 光栅化（DirectX/WARP、Metal、WGPU/lavapipe）：SVG、形状、对比度与 RTL。 |
| 原生桌面验证 | `cargo gallery` | 原生 IME、系统剪贴板、讲述人/旁白与原生窗口边框。 |

- 优先编写聚焦的场景测试，避免零散的逐 setter 测试；每个 crate 将集成测试汇聚到单一 `tests/integration/main.rs`。
- 使用 `gpui_material::test`（`TestWindowExt`、`TestQueryExt`、`TestAppContextExt::open_material_window`、`wait_for`），且将 `.test_support()` 置于 `.track_focus(&handle)` 之前。
- 覆盖键盘/指针输入、焦点恢复、禁用/错误态、Esc 取消、RTL 与减弱动效。

<a id="upstream-contributions"></a>

## 上游贡献

用最小复现确认上游缺陷，遵循上游规范，并在本地跟踪 Issue 中关联上游链接与临时适配移除条件。

<a id="development-environment"></a>

## 开发环境

工具链由 [rust-toolchain.toml](../rust-toolchain.toml) 锁定（`1.100.0`、`clippy`、`rustfmt`；MSRV **1.100.0**，见 [Cargo.toml](../Cargo.toml)）。

| 平台 | 依赖条件 |
| --- | --- |
| Windows 11 x64 | Visual Studio Build Tools（C++ 桌面开发）、MSVC x64、Windows SDK。 |
| macOS ARM64 | Xcode 命令行工具。 |
| Ubuntu 24.04 x64 | 见 [ci.yml](../.github/workflows/ci.yml) 中的 `Install Linux platform dependencies`。 |

通过 [.cargo/config.toml](../.cargo/config.toml) 别名运行 Gallery：

```powershell
cargo gallery
cargo gallery text-field
```

在 worktree 中构建时，将 `CARGO_TARGET_DIR` 指向主检出的 `target` 目录以复用增量缓存。

<a id="local-checks"></a>

## 本地检查

新增、重命名或删除 Markdown 文件后先暂存，再运行 `xtask`：

```powershell
git diff --check origin/main
cargo xtask check
```

`cargo xtask check` 校验 Markdown 链接与锚点、双语一致性、生成 Token（[Token 数据](theme/theme.zh.md#token-data)）、`catalog.mjs` Rust 片段、公开 API 边界及三平台依赖图。

涉及 Rust 改动时补充执行：

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
$env:RUSTDOCFLAGS = '-D warnings'; cargo doc --locked --workspace --no-deps --all-features
cargo test --locked --workspace --all-features
```

常用定向检查：

```powershell
cargo test --locked -p gpui-material --features test-support --test integration
cargo test --locked -p gpui-material-gallery --features test-support
cargo test --locked -p gpui-material-gallery --features desktop,test-support --test rendering
cargo check --locked -p gpui-material --no-default-features
cargo check --locked -p gpui-material --no-default-features --features display
```

<a id="performance-and-build-tools"></a>

## 性能与构建工具

```powershell
cargo run --locked --release -p gpui-material-gallery -- button
cargo run --locked --release -p gpui-material-gallery --features frame-profile -- button --frame-profile
cargo test --locked --release -p gpui-material-foundation --lib ripple_clip_benchmark -- --ignored --nocapture
cargo test --locked --release -p gpui-material-gallery --features test-support --lib perf_bench -- --ignored --nocapture --test-threads=1
cargo xtask timings target/timings/gallery-timings
cargo xtask baseline capture target/baselines/base.json --perf
cargo xtask baseline compare target/baselines/base.json target/baselines/head.json --threshold 10
```

生成的基线 JSON 与计时报告不提交入库。

<a id="documentation-website"></a>

## 文档网站

网站位于 [website/](../website/)，基于 Astro 与 Pagefind（Node.js 24）：

```sh
npm --prefix website ci
npm --prefix website run dev
npm --prefix website run build
npm --prefix website run preview
```

本地构建 WebAssembly 交互预览（传入 `-- --release` 使用 `wasm-release`）：

```sh
rustup toolchain install nightly-2026-10-31 --profile minimal --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm --prefix website run build:wasm
```

指南文档位于 `docs/`，组件示例与元数据位于 `website/component/catalog.mjs`。

<a id="ci-and-merging"></a>

## 持续集成与合并

[Engineering CI](../.github/workflows/ci.yml) 按改动范围选择作业：

| 作业 | 检查范围 |
| --- | --- |
| `Change scope` | 划分改动范围并执行 `git diff --check`。 |
| `Repository checks` | `xtask`（`docs`、`tokens`、`snippets`、`api-boundary`、`graph`）、`rustfmt`、默认/Gallery/精简特性矩阵与发布脚本测试。 |
| `Website` | PR 上检查 `design-symbols` WASM、构建 WASM Gallery + Astro + Pagefind 并校验链接（push 由 Pages 工作流部署）。 |
| `Windows MSVC`、`macOS ARM64`、`Linux x64` | Clippy、工作区与 Gallery 测试、离屏 `--test rendering` 与原生 Gallery 构建（`Linux x64` 另跑 Rustdoc 与文档测试）。 |
| `CI required` | 合并门禁（见[评审与合并规则](../CONTRIBUTING.zh.md#pr-评审与合并)、[发版流程](release.zh.md#prepare-and-publish)）。 |
