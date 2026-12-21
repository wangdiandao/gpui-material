//! Single-binary integration tests for the `gpui-material` public facade.
//!
//! Keeping facade integration suites as modules of one test target avoids
//! linking duplicate copies of GPUI and all component crates per file.

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;

#[cfg(feature = "expressive-groups")]
mod button_group;
#[cfg(feature = "full")]
mod facade_contracts;
mod harness;
#[cfg(feature = "full")]
mod modal_insets;
#[cfg(feature = "full")]
mod scrollbar;
#[cfg(feature = "full")]
mod shadow_clipping;
#[cfg(feature = "full")]
mod strings;
mod system_sync;
#[cfg(feature = "full")]
mod transparent_shadows_and_sliding;
#[cfg(feature = "full")]
mod ui;
#[cfg(feature = "full")]
mod width_modes_and_indicators;
