//! CityLoom's components: the floating white cards and the fields of `styles/brands/cityloom.css`
//! (`brands/cityloom/DESIGN.md`). It re-exports `forge_ui`. No wording lives here: every word is the caller's.
//! Colour comes from the tokens, so the same markup follows `data-theme`.

use leptos::prelude::*;

pub use forge_ui::*;

/// `styles/brands/cityloom.css`: CityLoom's tokens (light and dark), the Forge aliases and the `cl-` components.
pub const BRAND_CSS: &str = include_str!("../../../styles/brands/cityloom.css");

/// `styles/fonts/cityloom.css`: the `@font-face` rules of this brand's typefaces (Latin subset, French included). Load it
/// before the stylesheet, and serve [`BRAND_FONT_FILES`] beside it, since its `url()`s are relative.
pub const BRAND_FONTS_CSS: &str = include_str!("../../../styles/fonts/cityloom.css");

/// The font files [`BRAND_FONTS_CSS`] names: each file name with its woff2 bytes (SIL OFL 1.1, `styles/fonts/licenses/`).
pub const BRAND_FONT_FILES: &[(&str, &[u8])] = &[
    (
        "overpass.woff2",
        include_bytes!("../../../styles/fonts/overpass.woff2"),
    ),
    (
        "overpass-mono.woff2",
        include_bytes!("../../../styles/fonts/overpass-mono.woff2"),
    ),
];

/// `styles/brands/cityloom-editor.css`: the editors' own tokens (sky and sketch colours, plan, zone and isometric colours,
/// the editors' panel widths). Load it after [`BRAND_CSS`], on the street and junction pages only.
pub const EDITOR_CSS: &str = include_str!("../../../styles/brands/cityloom-editor.css");

/// A white card with a 1px `accent-2` border (the full accent when `chosen`) and a soft shadow, or the floating
/// shadow over a map.
#[component]
pub fn ClCard(
    #[prop(optional)] float: bool,
    #[prop(optional)] chosen: bool,
    children: Children,
) -> impl IntoView {
    let mut class = String::from("cl-card");
    if float {
        class.push_str(" cl-card--float");
    }
    if chosen {
        class.push_str(" cl-card--chosen");
    }
    view! { <div class=class>{children()}</div> }
}

/// A text field. `label` is its accessible name; `invalid` is for a value that does not fit.
#[component]
pub fn ClField(
    label: Signal<String>,
    #[prop(optional, into)] value: Signal<String>,
    #[prop(optional, into)] invalid: Signal<bool>,
) -> impl IntoView {
    view! {
        <input
            class="cl-field"
            aria-label=move || label.get()
            aria-invalid=move || invalid.get().then_some("true")
            prop:value=move || value.get()
        />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forge_ui::testing::html;

    #[test]
    fn a_floating_card_has_the_float_class() {
        let h = html(|| view! { <ClCard float=true>"x"</ClCard> }.into_any());
        assert!(h.contains(r#"class="cl-card cl-card--float""#), "{h}");
    }

    #[test]
    fn a_chosen_card_has_the_chosen_class() {
        let h = html(|| view! { <ClCard chosen=true>"x"</ClCard> }.into_any());
        assert!(h.contains(r#"class="cl-card cl-card--chosen""#), "{h}");
    }

    /// A tag's words are in its tone here, and so are an open quiet button's; the dark washes are see-through.
    #[test]
    fn the_status_tags_are_readable_on_the_page_and_on_a_panel() {
        use forge_ui::testing::{contrast, over};
        for (name, text, wash) in [
            ("accent", "#1f5ee0", "#e8effd"),
            ("good", "#166534", "#dcfce7"),
            ("warning", "#92400e", "#fef3c7"),
        ] {
            let ratio = contrast(text, wash);
            assert!(ratio >= 4.5, "light {name}: {ratio:.2}:1");
        }
        // Stopped is the shared error notice's: 14% of danger over the panel.
        for (danger, panel) in [("#b8231a", "#ffffff"), ("#ff8073", "#1b2127")] {
            let ratio = contrast(danger, &over(danger, 0.14, panel));
            assert!(ratio >= 4.5, "stopped {danger}: {ratio:.2}:1");
        }
        for ground in ["#0f1317", "#1b2127", "#252d35"] {
            for (name, text, wash, share) in [
                ("accent", "#8ab4ff", "#8ab4ff", 0.16),
                ("good", "#86efac", "#22c55e", 0.16),
                ("warning", "#fcd34d", "#f59e0b", 0.18),
            ] {
                let ratio = contrast(text, &over(wash, share, ground));
                assert!(ratio >= 4.5, "dark {name} on {ground}: {ratio:.2}:1");
            }
        }
        for token in [
            "--accent-wash: light-dark(#e8effd, rgb(138 180 255 / 0.16));",
            "--ok-wash: light-dark(#dcfce7, rgb(34 197 94 / 0.16));",
            "--warn-wash: light-dark(#fef3c7, rgb(245 158 11 / 0.18));",
            "--tag-accent-text: var(--accent);",
            "--tag-good-text: var(--ok);",
            "--tag-warning-text: var(--warn);",
            "--btn-open-bg: var(--accent-wash);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
    }

    #[test]
    fn the_tabs_and_menu_are_the_shared_ones_restyled_by_tokens() {
        assert!(!BRAND_CSS.contains(".cl-tab"));
        for token in [
            "--tabs-bg: var(--fill);",
            "--tab-current-bg: var(--panel);",
            "--menu-shadow: var(--shadow);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
    }

    #[test]
    fn a_field_is_named_and_flags_an_invalid_value() {
        let h = html(|| view! { <ClField label="Width".into() invalid=true/> }.into_any());
        assert!(
            h.contains(r#"aria-label="Width""#) && h.contains(r#"aria-invalid="true""#),
            "{h}"
        );
    }

    #[test]
    fn the_danger_colours_meet_aa_in_both_themes() {
        use forge_ui::testing::{Danger, assert_danger_meets_aa, contrast};
        assert!(BRAND_CSS.contains("--danger: light-dark(#b8231a, #ff8073);"));
        assert!(BRAND_CSS.contains("--danger-ink: light-dark(#ffffff, #1b2127);"));
        // Land and panel; the danger text sits on the panel at rest, so it must reach 4.5:1 there too.
        for (d, panel) in [
            (
                Danger {
                    theme: "light",
                    fill: "#b8231a",
                    ink: "#ffffff",
                    grounds: &["#e2e7ec", "#ffffff"],
                },
                "#ffffff",
            ),
            (
                Danger {
                    theme: "dark",
                    fill: "#ff8073",
                    ink: "#1b2127",
                    grounds: &["#0f1317", "#1b2127"],
                },
                "#1b2127",
            ),
        ] {
            assert_danger_meets_aa(&d, 1.0);
            assert!(contrast(d.fill, panel) >= 4.5, "{}", d.theme);
        }
    }

    #[test]
    fn the_accent_shows_on_surface_and_accent_2_on_surface_2_in_both_themes() {
        use forge_ui::testing::{Accents, assert_accents_show};
        // surface is the panel and surface-2 the fill; accent-2 is the accent at 71% in light and 54% in dark.
        for needle in [
            "--accent: light-dark(#1f5ee0, #8ab4ff);",
            "--accent-2: light-dark(rgb(31 94 224 / 0.71), rgb(138 180 255 / 0.54));",
            "--panel: light-dark(#ffffff, #1b2127);",
            "--fill: light-dark(#f1f3f5, #252d35);",
            "--surface: var(--panel);",
            "--surface-2: var(--fill);",
        ] {
            assert!(BRAND_CSS.contains(needle), "{needle}");
        }
        assert_accents_show(&[
            Accents {
                theme: "cityloom dark",
                accent: "#8ab4ff",
                accent_2_share: 0.54,
                surface: "#1b2127",
                surface_2: "#252d35",
            },
            Accents {
                theme: "cityloom light",
                accent: "#1f5ee0",
                accent_2_share: 0.71,
                surface: "#ffffff",
                surface_2: "#f1f3f5",
            },
        ]);
    }

    #[test]
    fn the_stylesheet_holds_the_tokens_and_components() {
        for needle in [
            "--land:",
            "--panel:",
            "--danger:",
            ".cl-field",
            ".cl-card",
            ".cl-card--chosen",
        ] {
            assert!(BRAND_CSS.contains(needle), "{needle}");
        }
        for needle in ["--iso-sel:", "--zone-fill:", "--sky:", "--panel-w: 300px"] {
            assert!(EDITOR_CSS.contains(needle), "{needle}");
            assert!(
                !BRAND_CSS.contains(needle),
                "{needle} belongs to the editors only"
            );
        }
    }

    #[test]
    fn the_header_is_the_shared_site_header_restyled_by_tokens() {
        for token in [
            "--header-height: var(--bar-h);",
            "--header-shadow: var(--shadow);",
            "--header-line-width: 0;",
            "--nav-current-bg: var(--accent-wash);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
    }

    #[test]
    fn fields_and_notices_are_readable_in_both_themes() {
        use forge_ui::testing::{Feedback, assert_feedback_shows, over};
        for token in [
            "--field-error: var(--warn);",
            "--notice-warning-bg: var(--warn-wash);",
            "--field-line: light-dark(#7f8a96, #6b7783);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
        // The dark washes are see-through; they are measured over the panel.
        let panel = "#1b2127";
        let (info, warning) = (over("#8ab4ff", 0.16, panel), over("#f59e0b", 0.18, panel));
        let error = over("#ff8073", 0.14, panel);
        assert_feedback_shows(&Feedback {
            theme: "cityloom dark",
            grounds: &["#0f1317", panel],
            hint: "#9aa6b2",
            field_line: "#6b7783",
            field_error: "#fcd34d",
            danger: "#ff8073",
            notices: &[
                ("#e8edf2", &info),
                ("#e8edf2", &warning),
                ("#e8edf2", &error),
            ],
        });
        let error = over("#b8231a", 0.14, "#ffffff");
        // The field's edge is measured against the field's own fill, the panel.
        assert_feedback_shows(&Feedback {
            theme: "cityloom light",
            grounds: &["#ffffff"],
            hint: "#536070",
            field_line: "#7f8a96",
            field_error: "#92400e",
            danger: "#b8231a",
            notices: &[
                ("#111827", "#e8effd"),
                ("#111827", "#fef3c7"),
                ("#111827", &error),
            ],
        });
    }

    #[test]
    fn the_stylesheet_sets_its_own_typography() {
        forge_ui::testing::assert_sets_typography(BRAND_CSS);
    }

    #[test]
    fn the_fonts_stylesheet_serves_its_files_and_the_brand_uses_its_faces() {
        forge_ui::testing::assert_fonts_resolve(BRAND_FONTS_CSS, BRAND_FONT_FILES, BRAND_CSS);
    }

    #[test]
    fn the_loader_is_the_shared_one_drawn_by_tokens_and_shows_in_both_themes() {
        use forge_ui::testing::{Loader, assert_loader_is_whole, assert_loader_shows};
        assert_loader_is_whole(BRAND_CSS, "cityloom");
        assert!(!BRAND_CSS.contains(".loader"));
        assert_loader_shows(&[
            Loader {
                theme: "cityloom dark",
                fills: &["#9aa6b2", "#8ab4ff"],
                accent_2: None,
                grounds: &["#0f1317", "#1b2127", "#252d35"],
            },
            Loader {
                theme: "cityloom light",
                fills: &["#536070", "#1f5ee0"],
                accent_2: None,
                grounds: &["#e2e7ec", "#ffffff", "#f1f3f5"],
            },
        ]);
    }
}
