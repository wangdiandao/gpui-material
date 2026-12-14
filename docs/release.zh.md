# 版本与发布

[English](release.md) | 中文

<a id="version-policy"></a>

## 版本规则

当前版本：**0.7.0**。所有库与 Gallery 共享 `[workspace.package].version`。兼容范围以[公开门面](../crates/material/src/lib.rs)与[依赖规则](architecture.zh.md#dependency-policy)为准。

- **1.0 之前** — 修复升修订号（patch）；新特性或破坏性变更升次版本号（minor）。
- **1.0 及之后** — 遵循 [SemVer](https://semver.org/)。
- 破坏性变更记入 [CHANGELOG.md](../CHANGELOG.md)。

<a id="changelog"></a>

## 变更日志

在 [CHANGELOG.md](../CHANGELOG.md) 的 `Unreleased` 下记录 crate 与 Gallery 的面向用户变更；网站与文档改动不写入日志。发版时移入 `## X.Y.Z - YYYY-MM-DD` 标题并附 `...vX.Y.Z` 结尾的 GitHub 对比链接（同时作为 GitHub Release 正文）。

<a id="prepare-and-publish"></a>

## 准备与发布

1. **发版 PR** — 更新 `Cargo.toml` 中的 `[workspace.package].version` 与 `=X.Y.Z` 内部依赖版本、`Cargo.lock` 与 `CHANGELOG.md`。
2. **冒烟验证** — 确认 `main` 上 `CI required` 全绿，并在 Windows 11 x64 验证 `cargo gallery` 与 `cargo gallery --window-chrome`。
3. **演练** — 在 `main` 手动触发 [发布工作流](../.github/workflows/release.yml)（`version = X.Y.Z`、`publish = false`），校验清单、变更日志及全部 6 个 `.crate` 包在 MSRV（`1.100.0`）下的下游编译。
4. **发布** — 在 `main` 以 `version = X.Y.Z`、`publish = true` 触发[发布工作流](../.github/workflows/release.yml)；`release` 环境审批后通过 OIDC 按序发布（`gpui-material-theme` → `gpui-material-foundation` → `gpui-material-components` → `gpui-material-extras` → `gpui-material` → `gpui-material-design-symbols`）并校验 SHA-256，打 `vX.Y.Z` 标签并创建 GitHub Release。

<a id="release-workflow-setup"></a>

### 发布工作流配置

使用 GitHub Actions OIDC（`rust-lang/crates-io-auth-action`）配合受保护的 `release` 环境（限 `main`、需审批），并在 crates.io 为全部 6 个 crate 绑定 `wangdiandao/gpui-material` / `release.yml` 信任发布。
