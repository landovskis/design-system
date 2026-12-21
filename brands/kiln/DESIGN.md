---
name: Kiln
description: Calm operations console for the software factory. Dark by default with light following the system, near-black surfaces, one green accent for what is current or actionable, mono for reports and keys, system sans for reading, 8px corners, hairlines and no shadows.
colors:
  bg: "#0b0e13"
  surface: "#121821"
  surface-2: "#1a222d"
  text: "#e8ebf0"
  muted: "#9ba6b5"
  line: "#28303c"
  accent: "#8ccf4d"
  accent-ink: "#0b0e13"
  focus: "#8ccf4d"
  kiln-warn-bg: "#2b2210"
  kiln-warn-text: "#f0c869"
  light-bg: "#f6f7f9"
  light-surface: "#ffffff"
  light-surface-2: "#eef1f5"
  light-text: "#12161d"
  light-muted: "#556070"
  light-line: "#d3d9e1"
  light-accent: "#3d7a1c"
  light-accent-ink: "#ffffff"
  light-focus: "#3d7a1c"
  light-kiln-warn-bg: "#fff3d6"
  light-kiln-warn-text: "#7a4e00"
  kiln-stop-bg: "#2e1517"
  kiln-stop-text: "#ff9b9b"
  light-kiln-stop-bg: "#fde8e8"
  light-kiln-stop-text: "#9b1c1c"
  danger: "#ff9b9b"
  danger-ink: "#0b0e13"
  light-danger: "#9b1c1c"
  light-danger-ink: "#ffffff"
typography:
  sans:
    fontFamily: "'IBM Plex Sans', system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif"
    fontWeight: 400
    lineHeight: 1.5
  mono:
    fontFamily: "'IBM Plex Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace"
    fontWeight: 400
rounded:
  base: "8px"
spacing:
  space-1: "4px"
  space-2: "8px"
  space-3: "16px"
  space-4: "24px"
  hair: "1px"
  measure: "72rem"
  touch: "44px"
components:
  bar:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
  nav-link:
    textColor: "{colors.muted}"
    rounded: "{rounded.base}"
    height: "44px"
  nav-link-current:
    textColor: "{colors.text}"
  card:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.base}"
  notice:
    backgroundColor: "{colors.kiln-warn-bg}"
    textColor: "{colors.kiln-warn-text}"
    rounded: "{rounded.base}"
  chip:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.base}"
  chip-wait:
    backgroundColor: "{colors.kiln-warn-bg}"
    textColor: "{colors.kiln-warn-text}"
    rounded: "{rounded.base}"
  chip-stop:
    backgroundColor: "{colors.kiln-stop-bg}"
    textColor: "{colors.kiln-stop-text}"
    rounded: "{rounded.base}"
  phase-here:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accent-ink}"
    rounded: "{rounded.base}"
  tap:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.base}"
    height: "44px"
---

> **Brand layer.** This file extends the shared Landovskis Forge system in `../../DESIGN.md`. It overrides the full colour set, adds `surface-2` (dark, with a light set) and the accent (green instead of orange), and keeps `rounded.base` at 8px (0.5rem). Web tokens map as: `--bg`, `--surface`, `--text`, `--muted`, `--line`, `--accent`, `--accent-ink` are the Forge names; Kiln's `--target` is Forge's `--touch`, `--font-mono` and `--font-sans` are `--mono` and `--sans`, and `--warn-bg`, `--warn-text`, `--stop-bg` and `--stop-text` are Kiln-only (`kiln-` prefix here). Source: `crates/kiln-gui/src/shared/theme.css` in `landovskis/kiln`, whose `tokens:start`/`tokens:end` block is the only place a colour or size literal is written.

# Design System: Kiln

## 1. Overview

Kiln is the factory's console: it lists the work in flight, the pull requests, their checks and the report of each pass. The page is a dense, calm bench. A single green accent marks the current page, the actionable control and the border of the chosen card; other cards have the lighter `accent-2` edge. Everything else is surface, hairline and text.

## 2. Colors

| Token | Dark | Light | Role |
|-------|------|-------|------|
| **bg** | `#0b0e13` | `#f6f7f9` | Page background; chip fill |
| **surface** | `#121821` | `#ffffff` | Bar, cards, rows, fields, report |
| **surface-2** | `#1a222d` | `#eef1f5` | Raised or nested step: table heads, tags, window chrome (added by the design system; not in Kiln's `theme.css`) |
| **text** | `#e8ebf0` | `#12161d` | Primary text |
| **muted** | `#9ba6b5` | `#556070` | Secondary text, nav links, freshness, table heads |
| **line** | `#28303c` | `#d3d9e1` | Every border and divider; 1px |
| **accent** | `#8ccf4d` | `#3d7a1c` | Current nav item underline, chosen card border, tap buttons |
| **accent-ink** | `#0b0e13` | `#ffffff` | Text on an accent fill |
| **focus** | `#8ccf4d` | `#3d7a1c` | Focus ring (equals accent) |
| **kiln-warn-bg** | `#2b2210` | `#fff3d6` | Warning and notice fill |
| **kiln-warn-text** | `#f0c869` | `#7a4e00` | Warning and notice text |
| **kiln-stop-bg** | `#2e1517` | `#fde8e8` | Fill of a run that stopped (failed, refused, handed back) |
| **kiln-stop-text** | `#ff9b9b` | `#9b1c1c` | Text of a run that stopped (8.4:1 dark, 6.9:1 light) |
| **danger** | `#ff9b9b` | `#9b1c1c` | Kiln's error colour: the fill of a destructive button (`.btn--danger`); the stop pair's red |
| **danger-ink** | `#0b0e13` | `#ffffff` | Text on a `danger` fill (9.6:1 dark, 8.2:1 light) |

Rules:
- Dark is the default; the light set applies under `prefers-color-scheme: light`. In Forge terms this is the same as `data-theme`: Kiln follows the system unless a user choice overrides it.
- One accent. The warning pair and the stop pair are the only other colours: the warning pair for notices and runs that wait, the stop pair for runs that stopped; never decoration, and never the only sign of a state (the words say it too).
- A destructive action (delete, discard, cancel a run) uses the Forge danger button: `danger` fill, never the accent. `danger` is the stop pair's red, so Kiln keeps one red. It is not in Kiln's `theme.css` yet; the design system adds it. A re-brand sets `danger` and `danger-ink` with the rest of its colour set.
- `surface-2` is not in Kiln's `theme.css`; the design system adds it as one step above `surface` (dark) or below it (light) so shared Forge components (tag, window bar) work. Kiln itself does not use it yet.

## 3. Typography

- **Sans** (IBM Plex Sans, then the system stack, 1.5 line height): body and controls.
- **Mono** (IBM Plex Mono, then system monospace): the `.mono` class, the report block, issue keys, freshness line.
- Both self-hosted from `styles/fonts/kiln.css` (proposed 2026-12-21, when Alex chose a distinct typeface per brand; the Kiln app keeps system fonts until it loads that file).
- Chips and meta text are 0.875rem; fields are 1rem.
- Typography tokens (`styles/brands/kiln.css`): display and title in the sans, labels in mono caps at 0.875rem, body and controls 1rem at weight 400. Display, title and lede sizes are guesses (Kiln has no headline yet). A re-brand for coworkers swaps `--font-sans`, `--font-mono` and `styles/fonts/kiln.css`, nothing else; Plex carries full French accents for fr-CA.

## 4. Layout

- Spacing steps are 4, 8, 16 and 24px (`space-1` to `space-4`); borders are 1px (`hair`).
- Measure `72rem`, the same as the Forge wrap.
- The header wraps: brand left, nav after it, 16px gap, bottom hairline.
- Every interactive element is at least 44px high (`target`, Forge `touch`).

## 5. Elevation and shape

Flat, as in Forge. No shadows. Depth is a hairline `line` border and the step from `bg` to `surface`. One radius, 8px, for bar links, cards, rows, chips, fields, taps, the table wrap and the report. A card's border is `accent-2`, and `accent` when chosen, as in Forge.

## 6. Components

Class names are Kiln's own today; each maps to a Forge common component where one exists.

- **Header**: the shared Forge site header (`.site-header`, `.brand`, `.site-nav`, `aria-current="page"`; Leptos `SiteHeader`). Kiln sets the header tokens in `kiln.css`: surface, edge to edge, bottom hairline, brand then nav with a 16px gap; links muted sans, 44px, 0 16px padding, 8px radius; the current page in text colour, bold, with a 2px accent underline. Kiln's old `.bar`, `.nav` and `.nav-link` classes are gone. A re-brand changes these tokens, not the markup.
- **Card** (`.card`): surface, 1px `accent-2` border, 8px radius, 16px padding; `.card--chosen` takes the full accent border. Forge: `.card`, `.card--chosen`.
- **Loader**: the shared Forge loader (`.loader`; Leptos `Loader`), drawn by the loader tokens in `kiln.css`: a pot firing in an arched kiln, 3.2s a cycle, `muted` kiln, the heat climbing from `accent-2` to `accent`. A design guess. Kiln ships in both languages: "Loading…" and "Chargement…". A re-brand gets its own accent in it for free, or sets its own loader tokens.
- **Row** (`.row`): surface, 1px line, 8px radius, 8px by 16px padding; a list item.
- **Chip** (`.chip`): bg fill, 1px line, 0.875rem. Forge: `.tag`. A loop run's end adds a tone: a finished run is a plain chip (the accent never marks pass or fail), `.chip.wait` (blocked on a gate still running or not passed: the warning pair), `.chip.stop` (failed, refused, stopped or handed back: the stop pair).
- **Run line** (`.run-line`, `.run-link`): a run's end as an underlined chip link to the run, then its time in mono.
- **Phases** (`.phases` on a `.row` list of `.chip.phase` items): `.phase.past` plain, `.phase.here` accent fill with accent-ink text (also `aria-current="step"` and strong), `.phase.ahead` muted with a dashed border. `.phase-loop` is a pipeline column's loop and last run under its heading.
- **Notice**: the shared Forge notice (`.notice`; Leptos `Notice`), drawn by the notice tokens in `kiln.css`: information in `surface-2` and text, a warning (`NoticeTone::Warning`) in the warn pair, an error in the stop pair, each with a 1px line and 8px radius. `.warning` is the app's own stale-data line, in the warn pair.
- **Field** (`.field`) and **Tap** (`.tap`): surface, text, 1px line (field) or accent (tap), 44px high. Forge: `.btn--secondary` is the nearest; Tap is a candidate to align with it.
- **Report** (`.report`): surface, 1px line, mono, 16px padding.
- **Facts and limits** (`.facts`, `.limits`): definition lists, `dt` muted. **Now** (`.now`), **Waiting** (`.waiting`), **Cards** and **Columns** (`.cards`, `.columns`, `.column`, `.stack`): layout of the dashboard, spaced in `space-3`.
- **Issue link** (`.issue-link`, with `.key`, `.title`, `.detail`, `.summary`, `.note`): a row's link; the key is mono, the rest text and muted note.
- **Numbered** (`.numbered`, `.num`): an ordered list with a muted mono number.
- **Token form** (`.token-form`, `.hidden-panel`): the sign-in field and tap, hidden until needed.
- **Table wrap** (`.table-wrap`): 1px line, 8px radius, collapsed borders, muted headings.

### Stylesheet

`styles/brands/kiln.css` holds the tokens (Kiln's own names plus the Forge aliases) and every component rule of `theme.css`, nested under `data-brand='kiln'`. Dark is the default; with no `data-theme` the light set follows `prefers-color-scheme`, as in the app. Stories: `stories/kiln.stories.js`.

## 7. Accessibility

- Text 4.5:1 and UI 3:1 in both modes; the light accent `#3d7a1c` on `#ffffff` clears 4.5:1, and the dark accent `#8ccf4d` on `#0b0e13` far exceeds it.
- Focus ring: 2px solid `focus`, 2px offset, on every interactive element.
- Targets 44px or more.

## 8. Do's and Don'ts

- **Do** write a colour or size literal only in the token block; every rule uses `var(--…)`.
- **Do** keep green for what is current or actionable.
- **Don't** add shadows, a second accent or a decorative colour.
- **Don't** use the warning pair for anything but notices.

## 9. Open questions

- Kiln has no explicit theme switch, only `prefers-color-scheme`; Forge asks for `data-theme` and a remembered choice.
- Kiln's own class names (`.bar`, `.chip`) differ from Forge's contract; align when Kiln adopts `styles/forge.css`.
