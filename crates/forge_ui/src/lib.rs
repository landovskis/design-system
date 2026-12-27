//! The common components of the Forge design system (`DESIGN.md`, section 7): the class names are the contract, and a
//! brand restyles them with tokens. The crate holds no wording: every word is a prop or a child of the caller's.
//!
//! The stylesheet is [`CSS`] (`styles/forge.css`); a brand crate adds its own on top.

mod choices;
mod components;
mod copy;
mod details;
mod menu;
mod radio;
mod records;
mod tabs;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod toolbar;

pub use {
    choices::*, components::*, copy::*, details::*, menu::*, radio::*, records::*, tabs::*,
    toolbar::*,
};

/// `styles/forge.css`: the Forge tokens, every brand's overrides and the common components.
pub const CSS: &str = include_str!("../../../styles/forge.css");

/// `styles/fonts/forge.css`: the `@font-face` rules of this brand's typefaces (Latin subset, French included). Load it
/// before the stylesheet, and serve [`FONT_FILES`] beside it, since its `url()`s are relative.
pub const FONTS_CSS: &str = include_str!("../../../styles/fonts/forge.css");

/// The font files [`FONTS_CSS`] names: each file name with its woff2 bytes (SIL OFL 1.1, `styles/fonts/licenses/`).
pub const FONT_FILES: &[(&str, &[u8])] = &[
    (
        "space-grotesk.woff2",
        include_bytes!("../../../styles/fonts/space-grotesk.woff2"),
    ),
    (
        "jetbrains-mono.woff2",
        include_bytes!("../../../styles/fonts/jetbrains-mono.woff2"),
    ),
];
