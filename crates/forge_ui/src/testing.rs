//! Draws a component to HTML on the host, for the brand crates' tests.

use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;

/// A component drawn to HTML.
pub fn html(view: impl FnOnce() -> AnyView) -> String {
    let owner = Owner::new();
    owner.set();
    view().to_html()
}

/// Whether one element of `html` carries every class of `classes`. A component built on Leptodon carries Leptodon's
/// classes too, in no order to rely on.
pub fn has_class(html: &str, classes: &str) -> bool {
    html.split(r#"class=""#).skip(1).any(|rest| {
        let found: Vec<&str> = rest.split('"').next().unwrap_or("").split_whitespace().collect();
        classes.split_whitespace().all(|class| found.contains(&class))
    })
}

/// The WCAG 2 contrast ratio of two `#rrggbb` colours, scaled by `scale` first for the one on the left (as a
/// `brightness()` hover filter does), from 1 to 21.
pub fn contrast_scaled(fill: &str, scale: f64, other: &str) -> f64 {
    fn luminance(hex: &str, scale: f64) -> f64 {
        let hex = hex.trim_start_matches('#');
        assert_eq!(hex.len(), 6, "#{hex} is not #rrggbb");
        let channel = |i: usize| {
            let c = (f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) * scale)
                .round()
                .min(255.0)
                / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
    }
    let (a, b) = (luminance(fill, scale), luminance(other, 1.0));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The WCAG 2 contrast ratio of two `#rrggbb` colours, from 1 to 21.
pub fn contrast(a: &str, b: &str) -> f64 {
    contrast_scaled(a, 1.0, b)
}

/// A destructive control's colours in one theme: the `danger` fill, the `danger-ink` text on it, and the grounds the
/// control sits on.
pub struct Danger<'a> {
    pub theme: &'a str,
    pub fill: &'a str,
    pub ink: &'a str,
    pub grounds: &'a [&'a str],
}

/// Checks a theme's destructive control: text on the fill reaches 4.5:1 (WCAG 1.4.3), also under a `brightness`
/// hover filter of `hover`, and the fill reaches 3:1 on every ground (WCAG 1.4.11).
pub fn assert_danger_meets_aa(d: &Danger, hover: f64) {
    for scale in [1.0, hover] {
        let ratio = contrast_scaled(d.fill, scale, d.ink);
        assert!(
            ratio >= 4.5,
            "{}: danger-ink on danger at x{scale} is {ratio:.2}:1",
            d.theme
        );
    }
    for ground in d.grounds {
        let ratio = contrast(d.fill, ground);
        assert!(
            ratio >= 3.0,
            "{}: danger on {ground} is {ratio:.2}:1",
            d.theme
        );
    }
}

/// The least contrast the accent needs on `surface` to show up: 3:1, as WCAG 1.4.11 asks of a control's boundary or
/// state (a chosen card's border, the focus ring, a primary button's edge).
pub const ACCENT_ON_SURFACE: f64 = 3.0;

/// The least contrast the `accent-2` fill needs on `surface-2` to show up: the same 3:1 as [`ACCENT_ON_SURFACE`]
/// (Alex chose it on 2026-12-21), since a secondary button and an unchosen card's border are drawn in it.
pub const ACCENT_2_ON_SURFACE_2: f64 = 3.0;

/// `#rrggbb` drawn at `share` (0 to 1) over the opaque `#rrggbb` `ground`, as `color-mix(in srgb, <fill> <share>,
/// transparent)` paints there.
pub fn over(fill: &str, share: f64, ground: &str) -> String {
    let channel = |hex: &str, i: usize| {
        let hex = hex.trim_start_matches('#');
        assert_eq!(hex.len(), 6, "#{hex} is not #rrggbb");
        f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
    };
    let mixed: String = [0, 2, 4]
        .iter()
        .map(|&i| {
            let c = channel(fill, i) * share + channel(ground, i) * (1.0 - share);
            format!("{:02x}", c.round() as u8)
        })
        .collect();
    format!("#{mixed}")
}

/// One theme's accent colours and the surfaces they sit on: `accent`, the share of it that `accent-2` mixes with
/// transparent, and `surface` and `surface-2`.
pub struct Accents<'a> {
    pub theme: &'a str,
    pub accent: &'a str,
    pub accent_2_share: f64,
    pub surface: &'a str,
    pub surface_2: &'a str,
}

/// What falls short in a theme: the accent under [`ACCENT_ON_SURFACE`] on `surface`, and `accent-2`, as painted over
/// `surface-2`, under [`ACCENT_2_ON_SURFACE_2`] there. Empty when both show up.
pub fn accent_shortfalls(a: &Accents) -> Vec<String> {
    let mut short = Vec::new();
    let ratio = contrast(a.accent, a.surface);
    if ratio < ACCENT_ON_SURFACE {
        short.push(format!(
            "{}: accent {} on surface {} is {ratio:.2}:1, under {ACCENT_ON_SURFACE}:1",
            a.theme, a.accent, a.surface
        ));
    }
    let fill = over(a.accent, a.accent_2_share, a.surface_2);
    let ratio = contrast(&fill, a.surface_2);
    if ratio < ACCENT_2_ON_SURFACE_2 {
        short.push(format!(
            "{}: accent-2 ({fill}) on surface-2 {} is {ratio:.2}:1, under {ACCENT_2_ON_SURFACE_2}:1",
            a.theme, a.surface_2
        ));
    }
    short
}

/// Checks every theme with [`accent_shortfalls`] and names all that fall short at once.
pub fn assert_accents_show(themes: &[Accents]) {
    let short: Vec<String> = themes.iter().flat_map(accent_shortfalls).collect();
    assert!(short.is_empty(), "\n{}", short.join("\n"));
}

/// The typography tokens of `styles/forge.css`: the family of each role, then the size scale, weights, line heights,
/// tracking and the label's case. Every brand sets all of them, so its type never falls back to Forge's.
pub const TYPOGRAPHY_TOKENS: &[&str] = &[
    "--font-display",
    "--font-label",
    "--text-display",
    "--text-title",
    "--text-lede",
    "--text-body",
    "--text-control",
    "--text-label",
    "--text-small",
    "--weight-display",
    "--weight-title",
    "--weight-control",
    "--weight-label",
    "--leading-display",
    "--leading-body",
    "--tracking-display",
    "--tracking-title",
    "--tracking-label",
    "--case-label",
];

/// Checks that a stylesheet sets every typography token, and keeps its `@font-face` rules out: those live in
/// `styles/fonts/<brand>.css`, so an app can serve the files beside them.
pub fn assert_sets_typography(css: &str) {
    for token in TYPOGRAPHY_TOKENS {
        assert!(css.contains(&format!("{token}:")), "{token} is not set");
    }
    assert!(
        !css.contains("@font-face"),
        "@font-face belongs in styles/fonts/"
    );
}

/// Checks a fonts stylesheet: every `url()` it names is among `files` and every file is named, each file is woff2,
/// and the brand's stylesheet uses every family it declares, always with a fallback after it.
pub fn assert_fonts_resolve(fonts_css: &str, files: &[(&str, &[u8])], brand_css: &str) {
    let urls: Vec<&str> = fonts_css
        .split("url('./")
        .skip(1)
        .map(|rest| rest.split('\'').next().unwrap())
        .collect();
    for (name, bytes) in files {
        assert!(
            urls.contains(name),
            "{name} is not named in the fonts stylesheet"
        );
        assert_eq!(&bytes[..4], b"wOF2", "{name} is not woff2");
    }
    for url in &urls {
        assert!(
            files.iter().any(|(name, _)| name == url),
            "{url} is not served"
        );
    }
    for family in fonts_css
        .split("font-family: '")
        .skip(1)
        .map(|rest| rest.split('\'').next().unwrap())
    {
        let used = [format!("'{family}', "), format!("\"{family}\", ")];
        assert!(
            used.iter().any(|u| brand_css.contains(u.as_str())),
            "{family} is declared but the brand never uses it with a fallback"
        );
    }
}

/// One theme's loader: the opaque colours its art is painted with, the accent and share of any `accent-2` part, and the
/// grounds it may sit on (`bg`, `surface`, `surface-2`).
pub struct Loader<'a> {
    pub theme: &'a str,
    pub fills: &'a [&'a str],
    pub accent_2: Option<(&'a str, f64)>,
    pub grounds: &'a [&'a str],
}

/// Checks that every colour of the loader's art reaches 3:1 on every ground (WCAG 1.4.11).
pub fn assert_loader_shows(themes: &[Loader]) {
    let mut short = Vec::new();
    for l in themes {
        for ground in l.grounds {
            let mixed = l
                .accent_2
                .map(|(accent, share)| over(accent, share, ground));
            for fill in l.fills.iter().copied().chain(mixed.as_deref()) {
                let ratio = contrast(fill, ground);
                if ratio < 3.0 {
                    short.push(format!("{}: {fill} on {ground} is {ratio:.2}:1", l.theme));
                }
            }
        }
    }
    assert!(short.is_empty(), "\n{}", short.join("\n"));
}

/// Checks that a brand's stylesheet sets the shape, fill and motion of all four loader layers, so none is left with
/// Forge's drawing, and that every animation it names, all prefixed `<brand>-loader-`, has its keyframes there.
pub fn assert_loader_is_whole(css: &str, brand: &str) {
    for i in 1..=4 {
        for part in ["shape", "fill"] {
            assert!(
                css.contains(&format!("--loader-{part}-{i}: ")),
                "{part} {i}"
            );
        }
        let token = format!("  --loader-motion-{i}: ");
        let motion = css
            .lines()
            .find_map(|l| l.strip_prefix(token.as_str()))
            .unwrap_or_else(|| panic!("motion {i}"));
        let name = motion.trim_end_matches(';').split(' ').next().unwrap();
        if name != "none" {
            assert!(name.starts_with(&format!("{brand}-loader-")), "{name}");
            assert!(css.contains(&format!("@keyframes {name} {{")), "{name}");
        }
    }
}

/// One theme's form fields, notices and confirm question: the `grounds` they sit on (`bg`, `surface`), the colours of a
/// field's hint, edge and error, the `danger` fill of a confirm's button, and each notice's text and background, in the
/// order info, warning, error. A confirm is drawn in the warning notice's colours.
pub struct Feedback<'a> {
    pub theme: &'a str,
    pub grounds: &'a [&'a str],
    pub hint: &'a str,
    pub field_line: &'a str,
    pub field_error: &'a str,
    pub danger: &'a str,
    pub notices: &'a [(&'a str, &'a str); 3],
}

/// Checks a theme's [`Feedback`]: text reaches 4.5:1 (WCAG 1.4.3); a field's edge, and the danger button in a confirm,
/// reach 3:1 (WCAG 1.4.11). It names all that fall short at once.
pub fn assert_feedback_shows(f: &Feedback) {
    let mut pairs = vec![("danger in a confirm", f.danger, f.notices[1].1, 3.0)];
    for ground in f.grounds {
        pairs.extend([
            ("hint", f.hint, *ground, 4.5),
            ("field error", f.field_error, *ground, 4.5),
            ("field edge", f.field_line, *ground, 3.0),
            ("invalid field edge", f.field_error, *ground, 3.0),
        ]);
    }
    for (name, (text, bg)) in ["info", "warning", "error"].into_iter().zip(f.notices) {
        pairs.push((name, *text, *bg, 4.5));
    }
    let short: Vec<String> = pairs
        .into_iter()
        .filter_map(|(name, fg, bg, least)| {
            let ratio = contrast(fg, bg);
            (ratio < least).then(|| {
                format!(
                    "{}: {name} {fg} on {bg} is {ratio:.2}:1, under {least}:1",
                    f.theme
                )
            })
        })
        .collect();
    assert!(short.is_empty(), "\n{}", short.join("\n"));
}
