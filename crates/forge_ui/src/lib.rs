//! The common components of the Forge design system (`DESIGN.md`, section 7): the class names are the contract, and a
//! brand restyles them with tokens. The crate holds no wording: every word is a prop or a child of the caller's.
//!
//! The stylesheet is [`CSS`] (`styles/forge.css`); a brand crate adds its own on top.

mod components;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use components::*;

/// `styles/forge.css`: the Forge tokens, every brand's overrides and the common components.
pub const CSS: &str = include_str!("../../../styles/forge.css");
