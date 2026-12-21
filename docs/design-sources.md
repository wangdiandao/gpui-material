# Design sources

English | [中文](design-sources.zh.md)

Last synced **2026-11-13**. Propose updates via [contribution process](../CONTRIBUTING.md#design-specification).

<a id="采用顺序"></a>

## Source precedence

1. [Material 3](https://m3.material.io/) Expressive — component scope, names, variants, semantics.
2. Pinned Compose Material 3 — tokens, states, defaults, layout.
3. Material Color Utilities & AndroidX `graphics-shapes` — color and geometry algorithms.
4. Pinned GPUI & `gpui-base` — desktop events, drawing, platform boundaries.
5. Material Components Android — supplementary desktop references (Side Sheet, Docked Toolbar).

<a id="material-规范"></a>

## Material specification

Site snapshot pinned to **`2026-10-13_06-10-19`** ([JSON & SHA-256 index](material-snapshot.md)).

| Area | Official reference |
| --- | --- |
| Tokens | [Design tokens](https://m3.material.io/foundations/design-tokens/overview) |
| Color | [Color roles](https://m3.material.io/styles/color/roles) · [Dynamic color](https://m3.material.io/styles/color/dynamic) |
| Typography | [Typography](https://m3.material.io/styles/typography/overview) |
| Shape | [Shape](https://m3.material.io/styles/shape/overview-principles) · [Shape morph](https://m3.material.io/styles/shape/shape-morph) |
| Motion | [Motion specs](https://m3.material.io/styles/motion/overview/specs) |
| Elevation | [Elevation](https://m3.material.io/styles/elevation/overview) |
| Interaction | [States](https://m3.material.io/foundations/interaction/states/overview) · [Inputs](https://m3.material.io/foundations/interaction/inputs) |
| Layout | [Breakpoints](https://m3.material.io/foundations/layout/breakpoints/overview) · [RTL](https://m3.material.io/foundations/layout/bidirectionality-rtl) |
| Accessibility | [Assistive technology](https://m3.material.io/foundations/overview/assistive-technology) |

<a id="源码与算法参考"></a>

## Source code and algorithm references

| Source | Pinned version / commit | Checksum / reference |
| --- | --- | --- |
| Compose Material 3 common | `1.5.0-rc01` | [Maven][compose] · `38e0515354240bf1e15b6e8891bc02608973f08dc0b8da8cd87a51dfe9ab1031` |
| Compose Material 3 Android | `1.5.0-rc01` | [Maven][android] · `0e9c5b37e75203b44b4987b3ccc0db41637303103ca21739691d7533cbe7cbb1` |
| Adaptive Navigation Suite | `1.5.0-rc01` | [Maven][nav-suite] · `fdbc86bff0c7f9f4ca8fdf9097515297af39200f65a82129d269f4a4fe11de64` |
| Adaptive Layout | `1.3.0` | [Maven][adaptive] · `bd87db4bdbf51d7df02872b0c7e95ae82a3b7c61b7f2e021c407d30a899c22ca` |
| Adaptive Navigation | `1.3.0` | [Maven][adaptive-nav] · `c64c0ddec14fed5daae373c535c8e81e1f0ef1922aa258b624828448de18346d` |
| AndroidX `graphics-shapes` | `1.1.0` (`cb163bee`) | [Maven][shapes] · `50586aa6c7b3a542a51b2abaf659f7a6c33d8c5d637d8f1a57aaf518dcb74f3d` · [Tests][shapes-tests] |
| Material Color Utilities | [`194144d7`][mcu] | `typescript/` & `dart/test/` vectors |
| Material Components Android | [`66b0eeb5`][mdc] | `docs/components/` & Java sources |
| Material Symbols | [`10ecc147`][symbols] | `symbols/` (checksums in asset manifests) |

Upstream-mirrored suites: [shape/tests.rs](../crates/foundation/src/shape/tests.rs) and [color_reference.rs](../crates/theme/tests/color_reference.rs).

<a id="gpui-与-base"></a>

## GPUI and Base

Pinned to [GPUI Kit v1.1.0][kit-release] ([`69b14e8f`][kit]), [`zed-industries/gpui` v0.3.0][gpui-repo] ([`531fd5df`][gpui-rev]), and optional [GPUI Fast v0.1.24][fast-release] ([`b1e7ad51`][fast-rev]):

| Cargo package | Version | crates.io SHA-256 |
| --- | --- | --- |
| `gpui-base` | `=1.1.0` | `3de2f30a2c48143ede7656e7aab45684e39734f2f9eb087f4df2c71ac520c594` |
| `gpui` | `=0.3.0` | `92c8921628e3982138048a3f759d156040a440ca299c99977a8472e4c311035c` |
| `gpui_platform` | `=0.3.0` | `7efcdfacb024cdf0e542353fb81900d74208ccf616cae844d9e7442a106d42d1` |
| `gpui_platform_web` | `=0.3.0` | `2d7d976cfb355527f06b3b5733649b0f0403dbf4187b8fb4c28bd2ce835cf5fa` |
| `gpui-fast` (`gpui-fast` feature) | `=0.1.24` | `f7124dfc2d1ac20f672de5723b8bbe9d13e25e7c099854c80f9e8f9a86324c69` |
| `gpui-fast-platform` (`gpui-fast` feature) | `=0.1.24` | `6a53b139b48bb16be453ca55c592533226a985eaa88fcfed084dc37da3be7e63` |
| `gpui-fast-web` (`gpui-fast` feature) | `=0.1.24` | `a553913edb933c7d371ff63894e5785b844b90d2280e5d27737241962bf482d2` |

[compose]: https://dl.google.com/dl/android/maven2/androidx/compose/material3/material3/1.5.0-rc01/material3-1.5.0-rc01-sources.jar
[android]: https://dl.google.com/dl/android/maven2/androidx/compose/material3/material3-android/1.5.0-rc01/material3-android-1.5.0-rc01-sources.jar
[nav-suite]: https://dl.google.com/dl/android/maven2/androidx/compose/material3/material3-adaptive-navigation-suite/1.5.0-rc01/material3-adaptive-navigation-suite-1.5.0-rc01-sources.jar
[adaptive]: https://dl.google.com/dl/android/maven2/androidx/compose/material3/adaptive/adaptive-layout/1.3.0/adaptive-layout-1.3.0-sources.jar
[adaptive-nav]: https://dl.google.com/dl/android/maven2/androidx/compose/material3/adaptive/adaptive-navigation/1.3.0/adaptive-navigation-1.3.0-sources.jar
[shapes]: https://dl.google.com/dl/android/maven2/androidx/graphics/graphics-shapes/1.1.0/graphics-shapes-1.1.0-sources.jar
[shapes-tests]: https://android.googlesource.com/platform/frameworks/support/+/cb163bee53214245ad7a23367396a21b7f85ae82/graphics/graphics-shapes/src/commonTest/kotlin/androidx/graphics/shapes/
[mcu]: https://github.com/material-foundation/material-color-utilities/tree/194144d75ed7d34f06264a625e086db81a7ab9aa
[mdc]: https://github.com/material-components/material-components-android/tree/66b0eeb53afeb6025ffbbd37734b08e5bce197ed/docs/components
[symbols]: https://github.com/google/material-design-icons/tree/10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7/symbols
[kit-release]: https://github.com/longbridge/gpui-kit/releases/tag/v1.1.0
[kit]: https://github.com/longbridge/gpui-kit/tree/69b14e8f8481e4e675b179c38dfff33e29b304f5
[gpui-repo]: https://github.com/zed-industries/gpui/tree/v0.3.0
[gpui-rev]: https://github.com/zed-industries/gpui/commit/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9
[fast-release]: https://github.com/longbridge/gpui-fast/releases/tag/v0.1.24
[fast-rev]: https://github.com/longbridge/gpui-fast/commit/b1e7ad51e41173c6a7919c71bf0c7179395629e1
