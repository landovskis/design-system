---
name: ShovelsUp
description: Civic-record look for construction permit tracking. Warm paper background, white record cards, one orange brand colour, system type, 8px corners, hairlines over shadows.
colors:
  bg: "#F4F1EA"
  surface: "#FFFFFF"
  surface-2: "#EBE7DD"
  text: "#1B1F22"
  muted: "#676B6E"
  line: "#D7D2C8"
  accent: "#AF4B04"
  accent-ink: "#FFFFFF"
  su-map: "#E8E3D9"
  su-success: "#276A4D"
  danger: "#C0272D"
  danger-ink: "#FFFFFF"
rounded:
  base: "0.5rem"
---

> **Accent.** The design system uses burnt orange `#AF4B04` as the ShovelsUp light accent, with white text on an accent fill (5.5:1, and 4.7:1 under the 1.1 hover). It was darkened on 2026-12-21 from the Android orange `#F97316` (`OrangePrimary` in `Color.kt`), which was only 2.8:1 on white, so that the accent reaches 3:1 on `surface` and its `accent-2` mix (75%) reaches 3:1 on `surface-2`. The apps' own files (`colors.xml`, `Color.kt`, the iOS asset, `main.css`) and `logo.svg` still hold `#E84E0F` or `#F97316` until they are aligned.

> **Brand layer.** This file extends the shared Landovskis Forge system in `../../DESIGN.md`. It overrides the full colour set (light, warm paper) and keeps `rounded.base` at 0.5rem. Web tokens map as: `--color-primary` is `accent`, `--color-text` is `text`, `--color-bg` is `bg`, `--color-surface` is `surface`, `--color-text-muted` is `muted`, `--color-line` is `line`. `--color-map` and `--color-success` are ShovelsUp-only (`su-` prefix). ShovelsUp targets iOS, Android and web, so platform notes below apply on top of Forge. Its Record and Decision card variants are candidates to promote into Forge common components if a second app needs them. Source: `shovelsup/DESIGN.md`.

# Design System

ShovelsUp design language for iOS, Android, and web.

## Colors

Two brand colors, sourced from `logo.svg` and the Android theme, plus the design system's `surface-2`:

| Token | Hex | Role |
|-------|-----|------|
| Brand Primary | `#AF4B04` (the apps still use `#F97316`) | Primary actions, links, highlights |
| Foreground Primary | `#1B1F22` | Body text, headings |
| Surface 2 | `#EBE7DD` (dark, proposed: `#27221B`) | Raised or nested step: tags, window chrome. A design-system token; not in ShovelsUp's own code |
| Danger | `#C0272D`, text on it `#FFFFFF` (dark, proposed: `#FF5D5D`, text `#14110E`) | Destructive actions (delete, withdraw): the Forge `danger` button, never Brand Primary. Forge's light red, 5.2:1 on the paper; ShovelsUp's own code has no error colour yet |

### iOS

Defined as asset catalog color sets; reference via the `Color+Brand.swift` extension:

```swift
.foregroundStyle(.brandPrimary)       // #E84E0F
.foregroundStyle(.foregroundPrimary)  // #1B1F22
```

Never use hardcoded color literals (`Color.orange`, `Color(hex:)`, etc.).

### Android

Defined in `app/src/main/res/values/colors.xml`:

```xml
@color/brand_primary       <!-- #E84E0F -->
@color/foreground_primary  <!-- #1B1F22 -->
```

Reference via the Material3 theme — add to `Color.kt` and wire into `ShovelsUpTheme` before using directly in composables.

### Web

Defined as CSS custom properties in `static/css/main.css`:

```css
var(--color-primary)  /* #E84E0F */
var(--color-text)     /* #1B1F22 */
```

Never hardcode hex values in templates or component styles.

## Typography

The web uses Public Sans for the UI and Archivo for headlines, self-hosted from `styles/fonts/shovelsup.css` (proposed 2026-12-21, when Alex chose a distinct typeface per brand). iOS and Android keep their native fonts for now.

| Platform | Font |
|----------|------|
| iOS | SF Pro (SwiftUI default) |
| Android | Roboto (Material3 default) |
| Web | Public Sans (UI), Archivo (headlines), then `system-ui, -apple-system, sans-serif` |

The logo wordmark uses Helvetica Neue — this is **display only**, not used in UI.

Web typography tokens (`styles/brands/shovelsup.css`): Archivo for display and title, Public Sans for everything else, mono is the system mono. Headlines are heavy and tight (-0.045em, from the permit card's title); labels are heavy, widely tracked caps (800, 0.75rem, 0.15em, from the eyebrow). Guessed: the display size and weight (800) and control weight (700).

## Cards

Cards present one project, permit, decision, or compact group of related facts. They should feel like civic records: structured, direct, and slightly editorial rather than soft or decorative.

### Principles

- Give each card one subject and one primary action.
- Use alignment, rules, labels, and spacing to create hierarchy before adding elevation.
- Keep corners restrained. Cards are records, not floating bubbles.
- Use Brand Primary for an active state, status marker, or accent rule — never as a large card background.
- Do not nest cards. Use dividers or grouped rows inside a card instead.
- Keep metadata labels short, uppercase where space permits, and visually secondary to their values.

### Anatomy

A card may contain these regions, in order:

1. **Topline** — category on the left and status on the right.
2. **Identifier** — permit or file number in compact secondary text.
3. **Title** — address, project name, or decision.
4. **Metadata** — two to four labelled facts separated from the title by a rule.
5. **Progress or action** — optional timeline, disclosure, or single primary action.

Omit empty regions rather than leaving placeholders. The title is the only required region.

### Card variants

| Variant | Use | Treatment |
|---------|-----|-----------|
| Standard | Search results, project lists, summaries | Surface background, 1 px neutral border, 8 px corners, no shadow by default |
| Record | Featured permit or project dossier | Surface background, 6 px Brand Primary top rule, strong elevation, 8 px corners maximum |
| Decision | Compact council decision or status callout | Foreground Primary background, light text, Brand Primary circular status mark |
| Map overlay | A record positioned over a map or spatial view | Use the Record treatment; overlap the map deliberately and keep the card fully opaque |

Do not create additional variants for small visual differences. Start with Standard and promote to Record only when the item is the page's focal object.

### Spacing and shape

| Token | Compact | Regular |
|-------|---------|---------|
| Internal padding | 16 px | 24 px |
| Region gap | 12 px | 16 px |
| Metadata top margin | 16 px | 24 px |
| Corner radius | 8 px | 8 px |
| Accent rule | 4 px | 6 px |

Use Compact below 480 px or in dense lists. Use Regular for standalone and featured cards. Larger cards may use up to 40 px internal padding, but the corner radius does not increase with card size.

### Interaction

- If the whole card navigates, expose it as one semantic link and do not place competing links inside it.
- If only one action is available, keep the card static and use a clearly labelled button or link.
- Hover may lift an interactive card by no more than 2 px. Never rely on hover alone to communicate interactivity.
- Keyboard focus must be clearly visible around the complete interactive target.
- Status must always be written as text. Color, dots, and progress bars are supporting cues only.
- Motion must respect the platform's reduced-motion setting.

### Platform implementation

#### iOS

Use system background and separator colors for Standard cards. Apply `.brandPrimary` and `.foregroundPrimary` through the existing brand color extension. Preserve the spacing, restrained corner radius, and variant hierarchy above when implementing a reusable card view.

#### Android

Use Material theme surface, outline, and content colors for Standard cards. Route Brand Primary and Foreground Primary through `ShovelsUpTheme` before use. Preserve the spacing, restrained corner radius, and variant hierarchy above when implementing a reusable composable.

#### Web

Use the semantic CSS custom properties already defined in `static/css/main.css`:

```css
background: var(--color-surface);
color: var(--color-text);
border-color: var(--color-line);
```

The landing-page `.permit-card` is the reference Record card and `.decision-card` is the reference Decision card. New card styles must reuse tokens; never hardcode color literals in templates or component styles.

## Loader

The shared Forge loader (`.loader`, web), drawn by the loader tokens in `shovelsup.css`: a shovel digs, lifts and tosses earth onto a heap, 2.4s a cycle. The shovel is `text`, the ground `muted`, and only the earth being moved is orange. A design guess; iOS and Android have none yet.

## Logo

`logo.svg` in the repo root is the source of truth. Use it as-is; do not recolor or modify.

## Icons

`icon.svg` in the repo root is the square shovel-mark icon (white background, `#E84E0F` shovel, 200×200 viewBox). It is the source for all app icons and favicons. Regenerate platform assets from it with `rsvg-convert` when it changes.

### iOS

`AppIcon.png` (1024×1024) lives in `Assets.xcassets/AppIcon.appiconset/`. Regenerate:

```bash
rsvg-convert -w 1024 -h 1024 icon.svg -o apps/ios/ShovelsUp/Assets.xcassets/AppIcon.appiconset/AppIcon.png
```

### Android

`ic_launcher.png` lives in each `mipmap-*` directory. Regenerate all densities:

```bash
rsvg-convert -w 48  -h 48  icon.svg -o apps/android/app/src/main/res/mipmap-mdpi/ic_launcher.png
rsvg-convert -w 72  -h 72  icon.svg -o apps/android/app/src/main/res/mipmap-hdpi/ic_launcher.png
rsvg-convert -w 96  -h 96  icon.svg -o apps/android/app/src/main/res/mipmap-xhdpi/ic_launcher.png
rsvg-convert -w 144 -h 144 icon.svg -o apps/android/app/src/main/res/mipmap-xxhdpi/ic_launcher.png
rsvg-convert -w 192 -h 192 icon.svg -o apps/android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png
```

### Web

The SVG logo is used directly as the favicon — no rasterization needed:

```html
<link rel="icon" href="/static/logo.svg" type="image/svg+xml">
```
