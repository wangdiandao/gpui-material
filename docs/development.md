# Development

English | [中文](development.zh.md)

<a id="贡献流程与分支命名"></a>

## Contribution workflow and branch naming

- Follow [CONTRIBUTING.md](../CONTRIBUTING.md) for issues, proposals, and PR review.
- Branch from `main` using `<type>/<short-topic>` (`feat/`, `fix/`, `docs/`, `test/`, `refactor/`, `ci/`, `chore/`, `release/`) and link the issue.

<a id="workspace-与组件开发"></a>

## Workspace and component development

- Libraries live in `crates/`; desktop and WASM galleries live in `apps/gallery/` and `apps/gallery-web/`; tooling lives in `xtask/`.
- Default workspace members: `gpui-material-theme` (`crates/theme`) and `xtask` ([Architecture](architecture.md)).

<a id="编码规范"></a>

## Coding conventions

- Update paired bilingual docs (`foo.md`, `foo.zh.md`) alongside code and refresh fingerprints with `cargo xtask docs --write <english-path>`.
- Keep `theme` pure Rust and `foundation` for GPUI/Base adapters; apps and Base own business and input state.
- Split modules by responsibility, keep internal visibility narrow (`pub(super)` / `pub(crate)`), and place `#[cfg(test)]` suites in submodules.

<a id="测试规范"></a>

## Testing conventions

Use the lowest effective test layer:

| Layer | Location | Scope |
| --- | --- | --- |
| Unit tests | `#[test]` in `crates/` | Pure logic: tokens, math, geometry, parsers, state transitions. |
| Facade UI tests | `crates/material/tests/integration/` | Public facade contracts, `gpui_material::test`, `ThemeScope`, end-to-end flows. |
| Gallery UI tests | `apps/gallery/src/` | Presentation, quad/clip geometry, motion, Gallery shell. |
| Offscreen rendering | `apps/gallery/tests/rendering.rs` (`--test rendering`) | GPU rasterization (DirectX/WARP, Metal, WGPU/lavapipe): SVGs, shapes, contrast, RTL. |
| Manual desktop | `cargo gallery` | Native IME, system clipboard, Narrator/VoiceOver, native window chrome. |

- Prefer focused scenario tests over per-setter tests; group integration tests into one `tests/integration/main.rs` binary per crate.
- Drive UI tests with `gpui_material::test` (`TestWindowExt`, `TestQueryExt`, `TestAppContextExt::open_material_window`, `wait_for`). Place `.test_support()` before `.track_focus(&handle)`.
- Cover keyboard/pointer input, focus restoration, disabled/error states, Esc cancellation, RTL, and reduced motion.

<a id="上游贡献"></a>

## Upstream contributions

Reproduce upstream defects minimally, follow upstream rules, and link upstream issues/PRs in a local tracking issue noting workaround removal conditions.

<a id="开发环境"></a>

## Development environment

Toolchain pinned in [rust-toolchain.toml](../rust-toolchain.toml) (`1.100.0`, `clippy`, `rustfmt`; MSRV **1.100.0** in [Cargo.toml](../Cargo.toml)).

| Platform | Prerequisites |
| --- | --- |
| Windows 11 x64 | Visual Studio Build Tools (C++ desktop), MSVC x64, Windows SDK. |
| macOS ARM64 | Xcode Command Line Tools. |
| Ubuntu 24.04 x64 | System packages in [ci.yml](../.github/workflows/ci.yml) (`Install Linux platform dependencies`). |

Run Gallery via the [.cargo/config.toml](../.cargo/config.toml) alias:

```powershell
cargo gallery
cargo gallery text-field
```

From a worktree, point `CARGO_TARGET_DIR` to the main checkout's `target` directory to reuse incremental builds.

<a id="本地检查"></a>

## Local checks

Stage Markdown additions, renames, or removals before running `xtask`:

```powershell
git diff --check origin/main
cargo xtask check
```

`cargo xtask check` validates Markdown links/anchors, bilingual pairs, generated tokens ([Token data](theme/theme.md#token-data)), `catalog.mjs` Rust snippets, public API boundaries, and 3-platform dependency graphs.

For Rust changes:

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
$env:RUSTDOCFLAGS = '-D warnings'; cargo doc --locked --workspace --no-deps --all-features
cargo test --locked --workspace --all-features
```

Targeted checks:

```powershell
cargo test --locked -p gpui-material --features test-support --test integration
cargo test --locked -p gpui-material-gallery --features test-support
cargo test --locked -p gpui-material-gallery --features desktop,test-support --test rendering
cargo check --locked -p gpui-material --no-default-features
cargo check --locked -p gpui-material --no-default-features --features display
```

<a id="性能与构建工具"></a>

## Performance and build tools

```powershell
cargo run --locked --release -p gpui-material-gallery -- button
cargo run --locked --release -p gpui-material-gallery --features frame-profile -- button --frame-profile
cargo test --locked --release -p gpui-material-foundation --lib ripple_clip_benchmark -- --ignored --nocapture
cargo test --locked --release -p gpui-material-gallery --features test-support --lib perf_bench -- --ignored --nocapture --test-threads=1
cargo xtask timings target/timings/gallery-timings
cargo xtask baseline capture target/baselines/base.json --perf
cargo xtask baseline compare target/baselines/base.json target/baselines/head.json --threshold 10
```

Do not commit generated baseline JSON files or timing reports.

<a id="文档网站"></a>

## Documentation website

Built with Astro and Pagefind in [website/](../website/) (Node.js 24):

```sh
npm --prefix website ci
npm --prefix website run dev
npm --prefix website run build
npm --prefix website run preview
```

Build local WebAssembly Gallery previews (pass `-- --release` for `wasm-release`):

```sh
rustup toolchain install nightly-2026-10-31 --profile minimal --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm --prefix website run build:wasm
```

Edit guides in `docs/` and component entries in `website/component/catalog.mjs`.

<a id="持续集成与合并"></a>

## CI and merging

[Engineering CI](../.github/workflows/ci.yml) selects jobs by change scope:

| Job | Scope |
| --- | --- |
| `Change scope` | Classifies changes and runs `git diff --check`. |
| `Repository checks` | `xtask` (`docs`, `tokens`, `snippets`, `api-boundary`, `graph`), `rustfmt`, default/Gallery/slim-feature matrix, release script tests. |
| `Website` | On PRs, checks `design-symbols` WASM, builds WASM Gallery + Astro + Pagefind, and checks links (pushes deploy via Pages). |
| `Windows MSVC`, `macOS ARM64`, `Linux x64` | Clippy, workspace/Gallery tests, offscreen `--test rendering`, native Gallery build (`Linux x64` also checks Rustdoc and doc tests). |
| `CI required` | Merge gate ([review rules](../CONTRIBUTING.md#pr-review-and-merge), [releases](release.md#prepare-and-publish)). |
