# Versioning and releases

English | [中文](release.zh.md)

<a id="版本规则"></a>

## Version policy

Current release: **0.7.1**. All crates and Gallery share `[workspace.package].version`. Compatibility covers the [public facade](../crates/material/src/lib.rs) and [dependency policy](architecture.md#dependency-policy).

- **Pre-1.0** — Patch bump for fixes; minor bump for new features or breaking changes.
- **1.0+** — Standard [SemVer](https://semver.org/).
- Record breaking changes in [CHANGELOG.md](../CHANGELOG.md).

<a id="变更日志"></a>

## Changelog

Log user-visible crate and Gallery changes under `Unreleased` in [CHANGELOG.md](../CHANGELOG.md); omit website and docs edits. On release, move entries under `## X.Y.Z - YYYY-MM-DD` with a GitHub compare link ending in `...vX.Y.Z` (reused as the GitHub Release body).

<a id="准备与发布"></a>

## Prepare and publish

1. **Release PR** — Bump `[workspace.package].version`, pinned `=X.Y.Z` internal deps in `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md`.
2. **Smoke check** — Confirm `CI required` is green on `main`; verify `cargo gallery` and `cargo gallery --window-chrome` on Windows 11 x64.
3. **Dry run** — Trigger [Release](../.github/workflows/release.yml) on `main` with `version = X.Y.Z`, `publish = false` to validate manifests, changelog, and all 6 `.crate` archives against downstream consumers on MSRV (`1.100.0`).
4. **Publish** — Trigger [Release](../.github/workflows/release.yml) on `main` with `version = X.Y.Z`, `publish = true`. After `release` environment approval, OIDC publishes in order (`gpui-material-theme` → `gpui-material-foundation` → `gpui-material-components` → `gpui-material-extras` → `gpui-material` → `gpui-material-design-symbols`) with SHA-256 checks, tags `vX.Y.Z`, and creates the GitHub Release.

<a id="发布工作流配置"></a>

### Release workflow setup

Uses GitHub Actions OIDC (`rust-lang/crates-io-auth-action`) with the protected `release` environment (required reviewers, restricted to `main`) and crates.io Trusted Publishing for `wangdiandao/gpui-material` / `release.yml` on all 6 crates.
