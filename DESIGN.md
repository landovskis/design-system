---
name: Landovskis Forge
description: The shared design system for every Landovskis Forge app and the portfolio site. Dark by default, one warm accent, mono for labels and system sans for reading, small 8px corners, hairline borders, no shadows. Common components live here; each app layers its own brand on top.
colors:
  bg: "#0b0e13"
  surface: "#11161d"
  surface-2: "#171d26"
  line: "#263040"
  text: "#e6eaf0"
  muted: "#9aa5b5"
  accent: "#cd7f32"
  accent-ink: "#0b0e13"
  accent-2: "color-mix(in srgb, {colors.accent} 65%, transparent)"
  orange: "#ff8a3d"
  blue: "#5aa2ff"
  red: "#ff5d5d"
  green: "#4cc38a"
  danger: "#ff5d5d"
  danger-ink: "#0b0e13"
  blue-wash: "rgb(90 162 255 / 0.14)"
  red-wash: "rgb(255 93 93 / 0.14)"
  green-wash: "rgb(76 195 138 / 0.14)"
  orange-wash: "rgb(255 138 61 / 0.14)"
typography:
  mono:
    fontFamily: "'JetBrains Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace"
    fontWeight: 400
  mono-bold:
    fontFamily: "'JetBrains Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace"
    fontWeight: 700
  display:
    fontFamily: "'Space Grotesk', system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontWeight: 700
  sans:
    fontFamily: "system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontWeight: 400
  lede:
    fontFamily: "system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "clamp(1.1rem, 2.4vw, 1.35rem)"
  nav:
    fontFamily: "'JetBrains Mono', ui-monospace, monospace"
    fontSize: "0.9rem"
rounded:
  base: "0.5rem"
spacing:
  wrap: "72rem"
  gutter: "clamp(1rem, 4vw, 2rem)"
  touch: "44px"
components:
  card:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.base}"
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accent-ink}"
    rounded: "{rounded.base}"
    height: "44px"
  button-secondary:
    backgroundColor: "{colors.accent-2}"
    textColor: "{colors.text}"
    rounded: "{rounded.base}"
    height: "44px"
  button-danger:
    backgroundColor: "{colors.danger}"
    textColor: "{colors.danger-ink}"
    rounded: "{rounded.base}"
    height: "44px"
  tag:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.muted}"
    rounded: "{rounded.base}"
---

# Design System: Landovskis Forge

## 1. Overview

**Creative north star: "The Workshop at Night."** A calm dark bench with one warm bronze glint. Content sits on near-black surfaces separated by hairlines; the single bronze accent marks what is interactive or important. Type is a mono voice (JetBrains Mono) for labels, navigation and metadata, Space Grotesk for headlines, and plain system sans for reading.

This file is the **shared layer**. It defines the tokens and the common components every Forge app reuses. An app's own look lives in `brands/<app>/` and may override only what this document marks as brandable.

## 2. Layering: shared vs brand

| Layer | Owns | Lives in |
|-------|------|----------|
| Forge core | Token names, spacing, radius scale, type roles, common components, accessibility floor | `DESIGN.md` (this file) |
| App brand | Accent hue, surfaces if the app is light, display type treatment, app-only components, product-specific colour (maps, charts) | `brands/<app>/DESIGN.md` |

Rules:
- A brand file **extends** this one. It lists only the tokens it overrides plus app-only tokens; everything else is inherited.
- **Brandable tokens:** `accent`, `accent-ink`, `bg`, `surface`, `surface-2`, `line`, `text`, `muted` (as a full set, light or dark), `danger` and `danger-ink` (light and dark), `rounded.base`, and the typography tokens (section 4).
- **Not brandable:** token names, the 44px touch target, contrast floors, the wrap and gutter, focus visibility, EN/FR parity, reduced-motion behaviour.
- App-only tokens use an app prefix (for example `cl-` for CityLoom) so they never collide with core names.
- A component used by two or more apps moves up into this file.

## 3. Colors

All values are the Forge brand. Apps override via their brand file.

- **bg** `#0b0e13`: page background.
- **surface** `#11161d`: cards and header panels.
- **surface-2** `#171d26`: raised or nested surfaces, tags, window chrome.
- **line** `#263040`: every border and divider except a card's edge (`accent-2`, or `accent` when chosen); 1px.
- **text** `#e6eaf0`: primary text.
- **muted** `#9aa5b5`: secondary text, meta.
- **accent** `#cd7f32` (bronze): links, primary buttons, brand mark, inline code, the 1px border of a chosen card. **accent-ink** `#0b0e13` is text on an accent fill. **accent-2** is the accent mixed at `accent-2-share` (65%, 72% in light) over whatever is behind it: the lighter accent fill used by secondary buttons, and the 1px border of a card that is not chosen. The share is the least that keeps accent-2 at 3:1 on `surface-2` (WCAG 1.4.11); each brand sets its own, and a test in each brand crate checks it. It is derived from `accent`, so a brand that overrides `accent` gets a matching `accent-2` without listing it.

Rules:
- One accent per app. Never add a second accent hue.
- Palette colours (below) are semantic, not accents. They carry meaning only: info, danger, success, warning. Never use them as decoration or to replace the accent.

### Palette

Four hues, tuned to the same brightness as the accent so they sit evenly on `bg` and `surface`. Each has a text colour and a `-wash` fill (14% alpha) for badges and callouts.

| Token | Value | Meaning | Wash |
|-------|-------|---------|------|
| **orange** | `#ff8a3d` | Warning | `orange-wash` |
| **blue** | `#5aa2ff` | Info, selected | `blue-wash` |
| **red** | `#ff5d5d` | Danger, error | `red-wash` |
| **green** | `#4cc38a` | Success, passes | `green-wash` |

`orange` is the warning hue and is not the accent: the core accent is bronze, and a brand that changes `accent` keeps `orange` as the warning hue too. Each hue must reach 4.5:1 on `bg` and `surface`; check any change.
Contrast is checked in CI (`just check`). Do not add a colour pair that fails it.

### Destructive actions

A control that destroys or discards (delete, remove, discard changes, start over) is coloured with the brand's error colour, `danger`, and **never the accent**, so it reads as danger in every app. `danger-ink` is text on a `danger` fill.

- In core, `danger` is the same hue as `red`. A brand may set its own error colour, in both modes, but a destructive control always takes it from `danger`.
- `danger-ink` on `danger` reaches 4.5:1, also in the hover state; `danger` reaches 3:1 on `bg` and `surface` (WCAG 1.4.11); if a brand shows `danger` as text at rest, it reaches 4.5:1 there too. Each brand crate's tests measure its pairs (`cargo test`).
- The accent never marks a destructive action, and `danger` never decorates or marks a plain primary action.
- The words still say what will be lost; colour is never the only sign.

### Light and dark modes

Every app supports both modes. Dark is the default and the Forge signature; light is a full set under the same token names, so components never change.

| Token | Dark | Light |
|-------|------|-------|
| **bg** | `#0b0e13` | `#f6f7f9` |
| **surface** | `#11161d` | `#ffffff` |
| **surface-2** | `#171d26` | `#eef1f5` |
| **line** | `#263040` | `#d5dbe4` |
| **text** | `#e6eaf0` | `#11161d` |
| **muted** | `#9aa5b5` | `#4f5b6b` |
| **accent** | `#cd7f32` | `#8c5a2b` |
| **orange** | `#ff8a3d` | `#c2410c` |
| **accent-ink** | `#0b0e13` | `#ffffff` |
| **blue** | `#5aa2ff` | `#1d5fd0` |
| **red** | `#ff5d5d` | `#c0272d` |
| **danger** | `#ff5d5d` | `#c0272d` |
| **danger-ink** | `#0b0e13` | `#ffffff` |
| **green** | `#4cc38a` | `#17784a` |

Light washes use 12% alpha (dark uses 14%). Light accent and palette hues are darkened so they keep 4.5:1 on white.

Rules:
- Follow `prefers-color-scheme` by default; a user choice (system, light, dark) overrides it and is remembered.
- Apply the mode with `data-theme="light|dark"` on the root element and set `color-scheme` to match. Code reads tokens only, never branches on the mode.
- Each brand file must define both modes. A brand that is light by origin (CityLoom, ShovelsUp) supplies a dark set, and a dark-first brand supplies a light set.
- Both modes meet the accessibility floor on their own.

## 4. Typography

- **Mono** (JetBrains Mono, variable, self-hosted woff2 from `styles/fonts/forge.css`, `font-display: swap`): brand mark, navigation, eyebrows, tags, code.
- **Display** (Space Grotesk, variable, self-hosted the same way): headlines and titles. Proposed 2026-12-21 when each brand got its own faces.
- **Sans** (system stack): body and controls. No web font for sans.
- **Lede:** muted, `clamp(1.1rem, 2.4vw, 1.35rem)`, max 56ch.
- **Body paragraphs:** max 68ch.
- **Eyebrow:** small mono caps-style label above a heading, in muted or accent.
- Inline `code` is mono at 0.92em and uses the accent colour.

An app brand may set its own display face for headlines; body and controls stay on the core roles.

**Typography tokens.** Every brand sets its own type through these tokens in its stylesheet, and the shared components read only them (Storybook: `<Brand>/Typography`). Families by role: `--sans` (body, controls), `--mono` (code), `--font-display` (headlines), `--font-label` (eyebrows, tags, small keys; the header's `--brand-font` and `--nav-font` default to it). Scale: `--text-display`, `--text-title`, `--text-lede`, `--text-body`, `--text-control`, `--text-label`, `--text-small`. Weights: `--weight-display`, `--weight-title`, `--weight-control`, `--weight-label`. Line heights `--leading-display`, `--leading-body`; tracking `--tracking-display`, `--tracking-title`, `--tracking-label`; and `--case-label`. Utility classes `.display` and `.title` draw the two headline roles. Each brand's typefaces are self-hosted (Latin subset, SIL OFL 1.1) in `styles/fonts/`: `<brand>.css` holds the `@font-face` rules, loaded before the brand stylesheet, with the woff2 files beside it. Every face must carry French accents (Kiln goes bilingual) and is always followed by a system fallback. Tests in each crate check that the brand sets every token, that its fonts file names only files the crate serves, and that the brand uses each face with a fallback.

| Brand | Display | Body and controls | Labels | Code |
|---|---|---|---|---|
| Forge | Space Grotesk | system sans | JetBrains Mono | JetBrains Mono |
| CityLoom | Overpass | Overpass | Overpass | Overpass Mono |
| ShovelsUp | Archivo | Public Sans | Public Sans | system mono |
| Kiln | IBM Plex Sans | IBM Plex Sans | IBM Plex Mono | IBM Plex Mono |

## 5. Layout

- **Wrap:** `min(100% - 2 * gutter, 72rem)`, centred. Gutter is `clamp(1rem, 4vw, 2rem)`.
- **Sections:** `clamp(2.5rem, 7vw, 4.5rem)` vertical padding, separated by a 1px `line` top border.
- **Rhythm:** use rem steps of 0.25, 0.5, 0.75, 1, 1.5, 2, 3.
- **Header:** inset 0.5rem from the viewport edges, 1px `line` border all round, `0.5rem` radius; brand mark left, mono nav right, wraps on narrow screens. Other brands change this only through the header tokens (section 7).
- **Reflow:** content must work at 320 CSS px without horizontal scroll.

## 6. Elevation and shape

- Flat. No box shadows. Depth is a hairline border (`line`, or the accent pair round a card) plus a step from `surface` to `surface-2`.
- One radius, `0.5rem`, for the site header, cards, buttons, tags, windows and inputs. Only a pill (`999px`) may differ, and only for status chips an app defines.

## 7. Common components

Reusable across all apps. Class names are the contract; a brand restyles through tokens, not by renaming.

- **Site header** (`.site-header`, `.brand`, `.brand__mark`, `.site-nav`, `.lang-switch`; Leptos `SiteHeader`, `Brand`, `BrandMark`, `SiteNav`, `NavLink`, `LangSwitch`): one markup for every brand, `header.site-header > a.brand + nav.site-nav[aria-label] > a`, with `aria-current="page"` on the current page's link. Nav links are at least 44px high. The language switch is muted and last. A brand never renames these classes or adds its own header rules; it sets the header tokens on its `:root[data-brand]` block:
  - Bar: `--header-bg`, `--header-line`, `--header-line-width` (one or four widths), `--header-radius`, `--header-inset` (margin; 0 runs edge to edge), `--header-pad`, `--header-height`, `--header-shadow`, `--header-justify`, `--header-gap`.
  - Brand: `--brand-font`, `--brand-color`.
  - Nav: `--nav-font`, `--nav-size`, `--nav-weight`, `--nav-gap`, `--nav-link-pad`, `--nav-link-radius`, `--nav-link`, `--nav-link-hover`, `--nav-link-hover-bg`, `--nav-current`, `--nav-current-bg`, `--nav-current-weight`, `--nav-current-edge` (a 2px underline).
  - Forge's values: a rounded `surface` bar inset 0.5rem with a 1px `line` border, mono 0.9rem nav in `text`, accent on hover, the current page in the accent and bold. CityLoom: a 64px white Float bar 16px in, no border, label-type links, the current page in the accent wash. ShovelsUp: Forge's bar in the UI sans with an accent underline on the current page (a first guess). Kiln: edge to edge with a bottom hairline, brand then nav, muted sans links, the current page in `text`, bold, with an accent underline.
  - Landmarks: the page has a `header` (this), a named `nav` (this) and one `main` after it, so assistive tech can move between them.
- **Link list** (`.link-list`): wrapping row, 1.5rem column gap, 44px targets.
- **Button** (`.btn`; Leptos `Button` with a `ButtonKind`): 44px minimum height, `0.5rem` radius. `submit` sends its form.
  - Primary: accent fill, `accent-ink` text.
  - Secondary: `accent-2` fill (a lighter fill of the accent), `text` colour; hover brightens it (`brightness(1.1)`). `accent-2` is see-through, so the fill is painted over `bg`, which keeps its text at 4.5:1 on any ground; a rim of `accent-2` once more keeps its edge at 3:1.
  - Outline (`.btn--outline`): `surface`, a 1px edge at 3:1; for an action that is not the main one.
  - Quiet (`.btn--quiet`): no fill and no edge until it is pointed at or open (`aria-expanded` or `aria-pressed`); for a bar, or many actions side by side.
  - Icon (`.btn--icon` beside a kind; Leptos `IconButton`): a 44px square with only an icon, always named by `aria-label`.
  - Tokens: `--btn-line`, `--btn-quiet`, `--btn-open`, `--btn-open-bg`.
- **Card** (`.card`): `surface`, 1px `accent-2` border, 0.5rem radius, 1rem to 1.5rem padding. A chosen card (`.card--chosen`) takes the full `accent` border. Both come from the brand's own accent, so they follow any brand and theme. The `accent-2` edge reaches 3:1 on `surface-2` (and so on `surface`) in every brand and theme; it sits closer to the chosen `accent` edge than it used to (about 1.6 to 2.5:1 apart), which is one more reason the chosen state is also told in text or ARIA. Contrast of the chosen edge: the accent reaches 3:1 against `surface` and `bg` in every brand and theme. The chosen state must also be told in text or ARIA (`aria-current`, `aria-selected`), never by the border alone. Token: `--card-shadow` (none; Soft in CityLoom).
- **Tag** (`.tag`, `.tags`): mono, small, `surface-2`, muted text, 1px line.
- **Status tag** (`.status-tag`, `--accent`, `--good`, `--warning`, `--stopped`; Leptos `StatusTag` with a `StatusTone`): how a thing stands, in a word or two. The words always say it; the colour only repeats them. Long ones wrap. Tokens: `--tag-radius`, `--tag-bg`, `-line` and `-text`, and the same three for each of `--tag-accent`, `--tag-good`, `--tag-warning` and `--tag-stopped`. Kiln leaves Good plain, since it never marks a pass.
- **List row** (`.record-list`, `.record`, `.record__main`, `__title`, `__code`, `__detail`, `__aside`, `__actions`, `__more`; Leptos `RecordList`, `Record`): one thing in a list. Its title (a link when it has a page), a line of detail, a status tag or date, then its actions; `__more` is the full width under them, such as the confirm question. The tag and actions wrap under the title on a narrow screen. Tokens: `--record-gap`, `-pad`, `-bg`, `-edge` (border widths) and `-radius`; CityLoom's rows sit on hairlines, the others in boxes.
- **Window** (`.window`): a framed screenshot with a `surface-2` bar; images keep an `alt` and their intrinsic ratio.
- **Danger button** (`.btn--danger`, `ButtonKind::Danger`): a `.btn` for a destructive action: `danger` fill, `danger-ink` text, hover `brightness(1.1)`. Never the accent (see Destructive actions).
- **Eyebrow** and **Lede**: see Typography.
- **Prose** (`.prose`, `.prose-body`): reading column, 3rem vertical padding, `h2` top margin 2rem.
- **Loader** (`.loader`, `.loader__art`, `.loader__label`; Leptos `Loader`): one markup for every brand, `div.loader[role=status] > span.loader__art[aria-hidden] > 4 spans`, then `span.loader__label`. The label is always written under the art ("Loading…", "Chargement…"), so the state never rests on motion or colour. Each brand has its own animation:
  - Forge: a hammer striking a hot bronze bar on an anvil. CityLoom: a route finding its way through city blocks. Kiln: a pot firing in a kiln. ShovelsUp: a shovel lifting earth onto a heap. All four are design guesses to confirm.
  - A brand never adds loader rules. It sets, on its `:root[data-brand]` block, `--loader-shape-1` to `-4` (SVG masks on a 64 by 64 grid), `--loader-fill-1` to `-4` (colour tokens only), `--loader-motion-1` to `-4` (an animation, or `none`), and where needed `--loader-origin-1` to `-4`, `--loader-size` (4rem) and `--loader-font`; its keyframes are named `<brand>-loader-*`. It sets all four layers.
  - The shapes as drawn are the still picture: under `prefers-reduced-motion` nothing moves and the art must still read. Every colour of the art reaches 3:1 on `bg`, `surface` and `surface-2`; a test in each brand crate checks it. A part may fade only as it comes and goes.
- **Form field** (`.form-field`, `.form-field__label`, `.form-field__control`, `.form-field__hint`, `.form-field__error`; Leptos `FormField` round a `TextInput` or `Select`): `div.form-field > label + input|select + p hint + p error`. The label is always visible, in the brand's label type. The control names its hint, and its error while there is one, in `aria-describedby`, and takes `aria-invalid="true"` with the error. The error's paragraph stays on the page while empty, with `aria-live="polite"`, so it is read out when it fills. An invalid control's edge doubles as well as changing colour. Tokens: `--field-height` (44px), `--field-bg`, `--field-line` (`muted`, as `line` is too faint for a control's edge), `--field-radius`, `--field-error` (`danger`; amber in CityLoom).
- **Search field** (`.search-field`, `.search-field__icon`, `.search-field__input`; Leptos `SearchField` round a `SearchInput`): one box round an icon, the input and, where it helps, a button. It goes in a `form[role=search]`. The input is named by a visible label (in a form field) or by `aria-label`; the placeholder never names it. The box takes the focus ring. An app places its own suggestions under it. It uses the field tokens, and `--search-radius`.
- **Radio choices** (`.radio-group`, `.radio-group--compact`, `.radio-group__option`, `__words`, `__label`, `__help`, `__tick`, `__note`; Leptos `RadioGroup` with a `RadioOption` for each): one of a few choices that need a line of help, or that wait for a form or a confirmation; for a word or two in force at once, use the switch. `div[role=radiogroup] > button[role=radio][aria-checked]`. The group is one tab stop; the arrow keys, Home and End move the focus and choose, and pass over an option with `aria-disabled`, whose note says why. The chosen one has a tick and a 2px edge as well as its colour. Compact is a plain list for a panel with many groups. Tokens: `--radio-radius`, `--radio-line`, `--radio-chosen`, `--radio-chosen-bg`.
- **Notice** (`.notice`, `.notice--warning`, `.notice--error`, `.notice__body`, `.notice__actions`; Leptos `Notice` with a `NoticeTone`): a message set apart from the page, with optional buttons beside it. Information and warnings are `role="status"`; an error is `role="alert"`. The words say what kind it is, never the colour alone. Tokens: `--notice-radius`, and `-bg`, `-line` and `-text` for each of `--notice-info`, `--notice-warning` and `--notice-error`.
- **Empty state** (`.empty-state`, `.empty-state__heading`, `.empty-state__actions`; Leptos `EmptyState`): why there is nothing to show, in muted text, with an optional heading and optional ways on. One sentence is enough for a short list.
- **Confirm question** (`.confirm`, `.confirm__actions`; Leptos `Confirm`, `ConfirmActions`): a question asked in place before something is deleted or replaced, in the warning notice's colours. `div.confirm[role=group][aria-labelledby]`, the question, what will be lost, then the answers: the safe one first, the destructive one a danger button. Escape answers no. The page moves the focus to the safe answer when the question opens, and back to the button that asked when it closes. A page without Leptos adds the Escape key and the focus in its own script.
- **Tabs** (`.tab-list`, `.tab-list--vertical`, `.tab-list__tab`, `.tab-panel`; Leptos `TabList` with `TabItem`s, and a `TabPanel` for each): `div.tab-list[role=tablist][aria-label] > button.tab-list__tab[role=tab]`, and `div.tab-panel[role=tabpanel]` named by its tab. The list is one tab stop; the arrow keys (up and down when vertical), Home and End move the focus and choose at once. Panels stay on the page, hidden. A tab may carry a count (`.tab-list__count` on a status tag; `TabItem::with_count`), with words for a screen reader beside it. Views that are pages with their own addresses are links that look the same: `nav.tab-list[aria-label] > a.tab-list__tab[aria-current=page]` (Leptos `TabLinks`, `TabLink`). Tokens: `--tabs-bg`, `-line`, `-pad`, `-gap`, `-radius`; `--tab-radius`, `--tab-color`, and `--tab-current` with its `-bg`, `-edge` and `-shadow`. Forge's are a hairline with an accent underline on the chosen tab.
- **Switch** (`.choice-switch`, `.choice-switch__choice`; Leptos `ChoiceSwitch` with `Choice`s, or `ChoiceLinks` with `ChoiceLink`s): one of a few choices, all in sight, in force at once. `div.choice-switch[role=group][aria-label] > button[aria-pressed]`, or links with `aria-current="true"` when each is an address. Joined for two or three short words; `.choice-switch--pills` sets them apart and wraps, for more. The chosen one has an edge or a shadow as well as its colour. Tokens: `--switch-bg`, `-radius`, `-pad`, `-choice-radius`, `-color`, and `--switch-chosen` with its `-bg` and `-edge`.
- **Fact list** (`.fact-list`, `.fact-list__item`; Leptos `FactList`, `FactItem`): labels and values side by side: `dl.fact-list > div > dt + dd`, the labels muted. In a card the labels get more of the line.
- **Fold** (`.fold`, `.fold__summary`, `.fold__label`, `.fold__aside`, `.fold__warning`, `.fold__body`; Leptos `Fold`): a part folded away under its name, a native `<details>`. The aside says what is set inside and the warning, a status tag, what is wrong there, so a closed one hides no problem. The label can be a heading.
- **Event list** (`.event-list`, `.event-list__item`, `.event-list__date`; Leptos `EventList`, `EventItem`): what happened, in order, along a line: `ol > li > time[datetime] + div`.
- **Toolbar** (`.toolbar`, `.toolbar--vertical`, `.toolbar__label`; Leptos `Toolbar`): the actions on what the page shows, such as undo and redo, or zoom. `div.toolbar[role=toolbar][aria-label] > .btn`, each an icon (`aria-hidden`), then its words in `span.toolbar__label`; a button with no visible words has an `aria-label`. In a row it wraps, and under 900px the words of a button with an icon are for a screen reader only. Vertical (`aria-orientation="vertical"`) joins the buttons into one stack parted by hairlines, with icons only. It is not one tab stop: Tab moves through it. A toolbar with nothing to act on is not shown. It does not place itself: the page does. Tokens: `--toolbar-bg`, `-line`, `-radius`, `-pad`, `-shadow`. CityLoom's is a Float card with a Soft shadow and no edge.
- **Data table** (`.data-table`, `.data-table__num`; Leptos `DataTable`): `div.data-table[role=region][tabindex=0][aria-labelledby] > table > caption`. The box scrolls sideways, never the page, and takes the focus so that the keyboard can scroll it. The caption names both, and may be visually hidden where a heading already says it. Every heading has a `scope`; numbers are right-aligned and tabular.
- **Menu** (`.menu-button`, `.menu-button__panel`, `.menu-button__item`; Leptos `MenuButton`, `MenuItem`): a button with `aria-expanded` and `aria-controls`, and the panel under it, which holds choices, a form's controls or a few words. It is not the ARIA `menu` role: Tab moves through it. It closes on Escape (the focus goes back to the button), on a press outside, when the focus leaves, and when an item is chosen. `.menu-button__panel--end` lines it up with the button's far edge. A page written as plain HTML puts `data-menu` on `div.menu-button`, and calls `forge_ui::bind_menus()` once. Tokens: `--menu-bg`, `--menu-line`, `--menu-radius`, `--menu-shadow`.
- **Copy button** (`.copy-button`, `.copy-button__outcome`; Leptos `CopyButton`): a button that copies text, and a `role="status"` beside it that says for a few seconds that it did, or could not. The button's own words never change. The clipboard needs HTTPS, so the words for a failure say what to do instead.
- **Visually hidden** (`.visually-hidden`): screen-reader-only text.
- **Reveal** (`.reveal`): 0.6s rise-in on load, only when the user has not asked for reduced motion.

## 8. Accessibility floor

- Text contrast 4.5:1, UI boundaries 3:1, in every theme an app ships.
- Touch and click targets 44px or more.
- A visible focus ring on every interactive element, using the accent.
- Motion is off under `prefers-reduced-motion`.
- Every user-facing string exists in English and French (fr-CA) from the start. French uses a non-breaking space before `: ; ! ?` and inside `« »`.

## 9. Do's and Don'ts

### Do:
- **Do** use the token names, never raw hex, in app code.
- **Do** keep one accent and let surfaces and hairlines carry structure.
- **Do** put mono on labels and metadata, sans on reading text.
- **Do** promote a component into this file when a second app needs it.
- **Do** self-host fonts and keep pages usable without JavaScript.

### Don't:
- **Don't** add shadows, gradients or glass blur.
- **Don't** add a second accent or a decorative colour.
- **Don't** rename or fork a common component inside an app; restyle it with tokens.
- **Don't** hard-code strings in one language.
- **Don't** let a brand lower the accessibility floor.
- **Don't** colour a destructive button with the accent; it takes the brand's `danger`.

## 10. Brands

| App | Brand file | Character |
|-----|------------|-----------|
| Landovskis Forge site | this file | Dark by default, light supported; mono, bronze |
| CityLoom | `brands/cityloom/DESIGN.md` | Light by default, dark supported; map-first, blue |
| ShovelsUp | `brands/shovelsup/DESIGN.md` | Light warm paper by default, dark supported (proposed); civic records, burnt orange `#AF4B04`; iOS, Android, web |
| Kiln | `brands/kiln/DESIGN.md` | Dark by default, light follows the system; calm ops console, green `#8ccf4d` |

To add an app, create `brands/<app>/DESIGN.md` (overrides and app-only tokens) and `brands/<app>/PRODUCT.md` (audience, purpose, tone).
