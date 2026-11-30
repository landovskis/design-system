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
  accent: "#ff8a3d"
  accent-ink: "#0b0e13"
typography:
  mono:
    fontFamily: "'JetBrains Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace"
    fontWeight: 400
  mono-bold:
    fontFamily: "'JetBrains Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace"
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
  footer:
    fontFamily: "'JetBrains Mono', ui-monospace, monospace"
    fontSize: "0.85rem"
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
    backgroundColor: "transparent"
    textColor: "{colors.text}"
    rounded: "{rounded.base}"
    height: "44px"
  tag:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.muted}"
    rounded: "{rounded.base}"
---

# Design System: Landovskis Forge

## 1. Overview

**Creative north star: "The Workshop at Night."** A calm dark bench with one warm glowing ember. Content sits on near-black surfaces separated by hairlines; the single orange accent marks what is interactive or important. Type is a mono voice for labels, navigation and metadata, and plain system sans for reading.

This file is the **shared layer**. It defines the tokens and the common components every Forge app reuses. An app's own look lives in `brands/<app>/` and may override only what this document marks as brandable.

## 2. Layering: shared vs brand

| Layer | Owns | Lives in |
|-------|------|----------|
| Forge core | Token names, spacing, radius scale, type roles, common components, accessibility floor | `DESIGN.md` (this file) |
| App brand | Accent hue, surfaces if the app is light, display type treatment, app-only components, product-specific colour (maps, charts) | `brands/<app>/DESIGN.md` |

Rules:
- A brand file **extends** this one. It lists only the tokens it overrides plus app-only tokens; everything else is inherited.
- **Brandable tokens:** `accent`, `accent-ink`, `bg`, `surface`, `surface-2`, `line`, `text`, `muted` (as a full set, light or dark), `rounded.base`, and the display face.
- **Not brandable:** token names, the 44px touch target, contrast floors, the wrap and gutter, focus visibility, EN/FR parity, reduced-motion behaviour.
- App-only tokens use an app prefix (for example `cl-` for CityLoom) so they never collide with core names.
- A component used by two or more apps moves up into this file.

## 3. Colors

All values are the Forge brand. Apps override via their brand file.

- **bg** `#0b0e13`: page background.
- **surface** `#11161d`: cards, header, footer panels.
- **surface-2** `#171d26`: raised or nested surfaces, tags, window chrome.
- **line** `#263040`: every border and divider; 1px.
- **text** `#e6eaf0`: primary text.
- **muted** `#9aa5b5`: secondary text, meta, footer.
- **accent** `#ff8a3d`: links, primary buttons, brand mark, inline code. **accent-ink** `#0b0e13` is text on an accent fill.

Rules:
- One accent per app. Never add a second accent hue.
- Status colours (ok, warn, danger) are not in core. An app that needs them defines them in its brand file with a wash and a text pair, checked for 4.5:1 contrast.
- Contrast is checked in CI (`just check`). Do not add a colour pair that fails it.

Light variant: core ships dark only. An app that needs light defines a complete light set under the same names and may keep Forge dark as its alternate.

## 4. Typography

- **Mono** (JetBrains Mono 400 and 700, self-hosted woff2, `font-display: swap`): brand mark, navigation, eyebrows, tags, footer, code.
- **Sans** (system stack): headings and body. No web font for sans.
- **Lede:** muted, `clamp(1.1rem, 2.4vw, 1.35rem)`, max 56ch.
- **Body paragraphs:** max 68ch.
- **Eyebrow:** small mono caps-style label above a heading, in muted or accent.
- Inline `code` is mono at 0.92em and uses the accent colour.

An app brand may set its own display face for headlines; body and controls stay on the core roles.

## 5. Layout

- **Wrap:** `min(100% - 2 * gutter, 72rem)`, centred. Gutter is `clamp(1rem, 4vw, 2rem)`.
- **Sections:** `clamp(2.5rem, 7vw, 4.5rem)` vertical padding, separated by a 1px `line` top border.
- **Rhythm:** use rem steps of 0.25, 0.5, 0.75, 1, 1.5, 2, 3.
- **Header:** 1px bottom border; brand mark left, mono nav right, wraps on narrow screens.
- **Footer:** 1px top border, muted mono text, 5rem top margin.
- **Reflow:** content must work at 320 CSS px without horizontal scroll.

## 6. Elevation and shape

- Flat. No box shadows. Depth is a hairline `line` border plus a step from `surface` to `surface-2`.
- One radius, `0.5rem`, for cards, buttons, tags, windows and inputs. Only a pill (`999px`) may differ, and only for status chips an app defines.

## 7. Common components

Reusable across all apps. Class names are the contract; a brand restyles through tokens, not by renaming.

- **Skip link** (`.skip-link`): first focusable element, appears on focus.
- **Site header** (`.site-header`, `.brand`, `.brand__mark`, `.site-nav`, `.lang-switch`): nav links are mono 0.9rem, min height 44px. The language switch is muted and always present (EN and FR).
- **Site footer** (`.site-footer`): muted mono, link list, 44px link targets.
- **Link list** (`.link-list`): wrapping row, 1.5rem column gap, 44px targets.
- **Button** (`.btn`): 44px minimum height, `0.5rem` radius.
  - Primary: accent fill, `accent-ink` text.
  - Secondary: transparent, `line` border, `text` colour; hover raises border to accent.
- **Card** (`.card`): `surface`, 1px `line`, 0.5rem radius, 1rem to 1.5rem padding.
- **Tag** (`.tag`, `.tags`): mono, small, `surface-2`, muted text, 1px line.
- **Window** (`.window`): a framed screenshot with a `surface-2` bar; images keep an `alt` and their intrinsic ratio.
- **Eyebrow** and **Lede**: see Typography.
- **Prose** (`.prose`, `.prose-body`): reading column, 3rem vertical padding, `h2` top margin 2rem.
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

## 10. Brands

| App | Brand file | Character |
|-----|------------|-----------|
| Landovskis Forge site | this file | Dark, mono, orange |
| CityLoom | `brands/cityloom/DESIGN.md` | Light, map-first, blue; also has a dark theme |
| ShovelsUp | `brands/shovelsup/DESIGN.md` | Light warm paper, civic records, orange `#E84E0F`; iOS, Android, web |

To add an app, create `brands/<app>/DESIGN.md` (overrides and app-only tokens) and `brands/<app>/PRODUCT.md` (audience, purpose, tone).
