//! Shop Recipes as a SolidCraft plugin (CamCraftLabs#1297): pick a thing, type a few sizes, get
//! its parts as a design whose sizes stay parameters, and one page that says how to make it.
//!
//! The frame knows no recipe. A recipe is a folder of `things/` with a [`thing::Thing`]: its form,
//! and a function that turns the form's values into a [`thing::Plan`]: the SolidCraft commands that
//! draw it, what to check on the drawn bodies, and the [`thing::Recipe`] that the page and the
//! panel show. How to write one: docs/shop-recipes-plugin.md.
//!
//! Everything but the host calls is plain Rust, tested natively; `component` (built for wasm32
//! only) is the glue to SolidCraft's WIT contract (the machinability plugin's wit/).
//! Provenance: our own code; the SolidCraft plugin API is SolidCraft's `docs/plugins.md` and
//! `crates/craft-plugin/wit/plugin.wit` (Apache-2.0), commands as of v0.67.0.

pub mod check;
pub mod length;
pub mod manifest;
pub mod page;
pub mod panel;
pub mod svg;
pub mod text;
pub mod thing;
pub mod things;

#[cfg(target_arch = "wasm32")]
mod component;
