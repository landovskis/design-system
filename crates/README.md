# Leptos crates

Leptos 0.8 components of the design system, one crate per layer. They hold no wording: every word is a prop or a child of the caller's. They draw plain class names; load the stylesheet that goes with them (each crate exports it as a `const`, and the files are in `styles/`).

| Crate | Holds | Stylesheet |
|-------|-------|------------|
| `forge_ui` | The Forge common components of `DESIGN.md` section 7: `SiteHeader`/`Brand`/`BrandMark`/`SiteNav`/`NavLink`/`LangSwitch`, `Button`, `Card`, `Tags`/`Tag`, `Eyebrow`, `Lede`, `Window`, `Prose`, `Loader` | `forge_ui::CSS` (`styles/forge.css`) |
| `cityloom_ui` | `ClButton`, `ClCard`, `Pill`, `Tabs`/`Tab`, `ClField`; re-exports `forge_ui` | `BRAND_CSS` (`styles/brands/cityloom.css`), `EDITOR_CSS` (`styles/brands/cityloom-editor.css`, for the editor pages) |
| `shovelsup_ui` | `PermitCard`, `DecisionCard`, `StatusIndicator`, `CategoryChips`/`CategoryChip`, `SortToggles`/`SortToggle`, `ProjectTypeBadge`; re-exports `forge_ui` | `BRAND_CSS` (`styles/brands/shovelsup.css`) |
| `kiln_ui` | `KilnCard`/`Cards`, `Chip`, `Notice`, `Facts`, `Stack`/`Row`, `IssueLink`, `Field`, `Tap`, `Report`; re-exports `forge_ui` | `BRAND_CSS` (`styles/brands/kiln.css`) |

Each crate also exports its typefaces: `forge_ui::FONTS_CSS` and `FONT_FILES`, and a brand's `BRAND_FONTS_CSS` and `BRAND_FONT_FILES` (`styles/fonts/`). Load the fonts stylesheet first and serve its woff2 files beside it (its `url()`s are relative); without them every role falls back to a system stack.

Set the brand and theme on the root element (`data-brand="kiln" data-theme="dark"`), as the Storybook toolbar does. Load `forge_ui::CSS` and the brand's `BRAND_CSS`.

`cargo test --workspace` draws each component to HTML on the host and checks the markup and that its stylesheet holds the classes it uses.

The site header is one component for every brand: `forge_ui::SiteHeader` and its parts. A brand styles it through the header tokens it sets in its stylesheet (`DESIGN.md`, section 7), never with header rules of its own.
