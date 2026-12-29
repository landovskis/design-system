# Leptos crates

Leptos 0.8 components of the design system, one crate per layer. They hold no wording: every word is a prop or a child of the caller's. They draw plain class names; load the stylesheet that goes with them (each crate exports it as a `const`, and the files are in `styles/`).

| Crate | Holds | Stylesheet |
|-------|-------|------------|
| `forge_ui` | The Forge common components of `DESIGN.md` section 7: `SiteHeader`/`Brand`/`BrandMark`/`SiteNav`/`NavLink`/`LangSwitch`, `Button`/`IconButton`, `StatusTag`, `RecordList`/`Record`, `Card`, `Tags`/`Tag`, `Eyebrow`, `Lede`, `Window`, `Prose`, `Loader`, `FormField`/`TextInput`/`Select`, `SearchField`/`SearchInput`, `RadioGroup`/`RadioOption`, `Notice`, `EmptyState`, `Confirm`/`ConfirmActions`, `TabList`/`TabItem`/`TabPanel`, `TabLinks`/`TabLink`, `DataTable`, `MenuButton`/`MenuItem`, `CopyButton`, `ChoiceSwitch`/`Choice`, `ChoiceLinks`/`ChoiceLink`, `FactList`/`FactItem`, `Fold`, `EventList`/`EventItem`, `Toolbar` | `forge_ui::CSS` (`styles/forge.css`) |
| `cityloom_ui` | Nothing of its own; re-exports `forge_ui` | `BRAND_CSS` (`styles/brands/cityloom.css`), `EDITOR_CSS` (`styles/brands/cityloom-editor.css`, for the editor pages) |
| `shovelsup_ui` | `PermitCard`, `DecisionCard`; re-exports `forge_ui` | `BRAND_CSS` (`styles/brands/shovelsup.css`) |
| `kiln_ui` | `KilnCard`/`Cards`, `Chip`, `Stack`/`Row`, `IssueLink`, `Report`; re-exports `forge_ui` | `BRAND_CSS` (`styles/brands/kiln.css`) |

Each crate also exports its typefaces: `forge_ui::FONTS_CSS` and `FONT_FILES`, and a brand's `BRAND_FONTS_CSS` and `BRAND_FONT_FILES` (`styles/fonts/`). Load the fonts stylesheet first and serve its woff2 files beside it (its `url()`s are relative); without them every role falls back to a system stack.

Set the brand and theme on the root element (`data-brand="kiln" data-theme="dark"`), as the Storybook toolbar does. Load `forge_ui::CSS` and the brand's `BRAND_CSS`.

`cargo test --workspace` draws each component to HTML on the host and checks the markup and that its stylesheet holds the classes it uses.

The site header is one component for every brand: `forge_ui::SiteHeader` and its parts. A brand styles it through the header tokens it sets in its stylesheet (`DESIGN.md`, section 7), never with header rules of its own.

## Built on Leptodon

`Button` (without `href`), `IconButton`, `Eyebrow`, `Lede`, `StatusTag` and Kiln's `Chip` draw [Leptodon](https://leptodon.dev)'s components with our class names on them. The stylesheets here still style them; no Tailwind is needed. An app that does run Tailwind over Leptodon can keep it: our rules are unlayered, so they win wherever they set a property, but Leptodon's utilities still show where we set none (a button gets a shadow and a focus outline).

The other components are our own. Leptodon's versions do not let us keep the markup, keyboard or ARIA of `DESIGN.md` (its tabs have no tab roles or arrow keys, for one). Check that again before moving one.

An app that renders on the server turns on `ssr` on the crate it uses (`kiln_ui/ssr` in its own `ssr` feature). Leptodon does not compile with `leptos/ssr` on and `leptodon/ssr` off, and its `ssr` brings in `leptos_axum` and `axum`.

## Use a release in an app

The crates are not on a registry: GitHub Packages does not host Rust crates. Each merge to `main` is tagged and has a [GitHub release](https://github.com/landovskis/design-system/releases) with notes instead, and an app pins the tag:

```toml
[dependencies]
kiln_ui = { git = "https://github.com/landovskis/design-system", tag = "v0.2.0" }
```

To upgrade, change the tag, run `cargo check`, and commit `Cargo.toml` and `Cargo.lock` together. An app that uses more than one of the crates must give them all the same tag, or Cargo builds a separate copy of `forge_ui` for each.

### From 0.8 to 0.9

- The crates now depend on [Leptodon](#built-on-leptodon) 1.7. An app that renders on the server must turn on the `ssr` feature of the crate it uses.
- Leptodon pins `web-sys` to 0.3.104 and `wasm-cookies` to 0.2.1, and its `wasm-bindgen` feature, if on, pins 0.2.127. Run `cargo update` if Cargo cannot resolve them.
- The elements built on Leptodon carry its Tailwind classes beside ours, and `StatusTag` and `Chip` wrap their words in a `<span>`. A selector or test that matches a whole `class` attribute has to look for one class instead.

### From 0.8.0 to 0.8.1

- New: `Toolbar`, from CityLoom's editor tool strip and map tools. To move to it, replace `.tools` and `.map-tools` with `.toolbar` (and `.toolbar--vertical`), and `.lbl` in them with `.toolbar__label`. Where a toolbar sits, and the order of its buttons, stay the app's rules.

### From 0.7 to 0.8

- New: `SearchField` with a `SearchInput`, and `RadioGroup` with `RadioOption`s. `Fold` takes a `heading` level, a `label_id` and a `warning`.
- Long codes in a list row and long status tags now wrap, and a card's facts give their labels more room. Drop any rule of yours that did it.
- CityLoom's `ClCard` and `ClField` (`.cl-card`, `.cl-field`, `.cl-swatch`) are gone: use `Card`, and `FormField` with a `TextInput`.
- ShovelsUp's `StatusIndicator`, `Status` and `ProjectTypeBadge` are gone: use `StatusTag`. So are the classes that shared components replaced: `.category-chip`, `.sort-toggle`, `.status-indicator`, `.project-type-badge`, `.result-lang-badge`, `.search-result`, `.search-pagination-prev` and `-next`, and `.search-empty-heading`, `-body`, `-actions` and `-action`.

### From 0.6 to 0.7

- Kiln's `Field` and `Tap` are gone: use the shared `FormField` with a `TextInput`, and `Button`.
- So are the Kiln classes that shared components replaced: `.facts` and `.limits` (`.fact-list`), `.now` and `.waiting` (`.record-list`), `.chip.wait` and `.chip.stop` (`.status-tag--warning`, `.status-tag--stopped`), `.field` (`.form-field`), `.tap` (`.btn`), `.warning` (`.notice--warning`), `.table-wrap` (`.data-table`), and `.numbered`, `.num` and `.summary`, which nothing used.

### From 0.5 to 0.6

- Kiln's `Facts` and `Fact` are gone: use the shared `FactList` and `FactItem`. ShovelsUp's `CategoryChips`, `CategoryChip`, `SortToggles` and `SortToggle` are gone: use `ChoiceLinks` (with `pills` for the categories) and `ChoiceLink`.
- Their old classes (`.facts` until 0.7, `.category-chip` and `.sort-toggle` until 0.8) are still in the brands' stylesheets for the apps' own markup, until the apps move to `.fact-list` and `.choice-switch`.

### From 0.4 to 0.5

- CityLoom's own `ClButton` and `Pill` (`.cl-btn`, `.cl-pill`) are gone: use the shared `Button` (`Outline` for the default, `Quiet`, `Primary` for Add, `Danger`) and `StatusTag`.
- The secondary button is painted over `bg` everywhere, with a rim of its own colour. Drop any rule of yours that did it.
- A tab's words are in a `<span>`, and `TabItem` has a `count`; make one with `TabItem::new`.

### From 0.3 to 0.4

CityLoom's own `Tabs` and `Tab` (`.cl-tabs`, `.cl-tab`) are gone: use the shared `TabList` with a `TabPanel` for each tab, which adds the keyboard, or `TabLinks` for pages. Nothing else needs a change.

### From 0.2 to 0.3

Kiln's `Notice` is now the shared one. It was always a warning; the shared one is information unless told otherwise, so write `<Notice tone=NoticeTone::Warning>`, and `class="notice notice--warning"` in markup written by hand. It is a `<div>` now, not a `<p>`.

## Raise the version in each pull request

All crates share the one version in the root `Cargo.toml` (`[workspace.package]`). Every pull request raises it, and CI fails one that does not:

1. Set the new version. Before 1.0, raise the minor number (`0.2.0` to `0.3.0`) when an app has to change something to upgrade, such as a renamed prop, class or token. Otherwise raise the patch number (`0.2.0` to `0.2.1`).
2. Run `cargo update --workspace` to write it to `Cargo.lock`, and commit both files.

When the pull request merges and the tests pass on `main`, CI tags the merge commit `v<version>` and creates the release. If another pull request took the same version first, merge `main` and raise the version again: a version that is already tagged is not released twice.
