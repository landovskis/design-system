//! Draws a component to HTML on the host, for the brand crates' tests.

use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;

/// A component drawn to HTML.
pub fn html(view: impl FnOnce() -> AnyView) -> String {
    let owner = Owner::new();
    owner.set();
    view().to_html()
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
