//! Kiln's components: the console's cards, rows, chips, notices and facts of `styles/brands/kiln.css`
//! (`brands/kiln/DESIGN.md`). It re-exports `forge_ui`. No wording lives here: every word is the caller's.

use leptos::prelude::*;

pub use forge_ui::*;

/// `styles/brands/kiln.css`: Kiln's tokens (dark by default, light by `prefers-color-scheme` or `data-theme`) and its rules.
pub const BRAND_CSS: &str = include_str!("../../../styles/brands/kiln.css");

/// `styles/fonts/kiln.css`: the `@font-face` rules of this brand's typefaces (Latin subset, French included). Load it
/// before the stylesheet, and serve [`BRAND_FONT_FILES`] beside it, since its `url()`s are relative.
pub const BRAND_FONTS_CSS: &str = include_str!("../../../styles/fonts/kiln.css");

/// The font files [`BRAND_FONTS_CSS`] names: each file name with its woff2 bytes (SIL OFL 1.1, `styles/fonts/licenses/`).
pub const BRAND_FONT_FILES: &[(&str, &[u8])] = &[
    (
        "ibm-plex-sans.woff2",
        include_bytes!("../../../styles/fonts/ibm-plex-sans.woff2"),
    ),
    (
        "ibm-plex-mono-400.woff2",
        include_bytes!("../../../styles/fonts/ibm-plex-mono-400.woff2"),
    ),
    (
        "ibm-plex-mono-700.woff2",
        include_bytes!("../../../styles/fonts/ibm-plex-mono-700.woff2"),
    ),
];

/// An item: `surface`, an `accent-2` border; a `chosen` item takes the full accent.
#[component]
pub fn KilnCard(#[prop(optional)] chosen: bool, children: Children) -> impl IntoView {
    view! { <li class=if chosen { "card card--chosen" } else { "card" }>{children()}</li> }
}

/// A grid of [`KilnCard`]s.
#[component]
pub fn Cards(children: Children) -> impl IntoView {
    view! { <ul class="cards">{children()}</ul> }
}

/// A small outlined label, such as a state.
#[component]
pub fn Chip(children: Children) -> impl IntoView {
    view! { <span class="chip">{children()}</span> }
}

/// One label and value of [`Facts`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

/// A definition list of facts, two columns.
#[component]
pub fn Facts(facts: Vec<Fact>) -> impl IntoView {
    view! {
        <dl class="facts">
            {facts.into_iter().map(|f| view! { <dt>{f.label}</dt><dd>{f.value}</dd> }).collect_view()}
        </dl>
    }
}

/// A list of rows.
#[component]
pub fn Stack(children: Children) -> impl IntoView {
    view! { <ul class="stack">{children()}</ul> }
}

/// A row: `surface`, a 1px `line`, wrapping.
#[component]
pub fn Row(children: Children) -> impl IntoView {
    view! { <li class="row">{children()}</li> }
}

/// A link to an issue: its key never breaks, its title wraps.
#[component]
pub fn IssueLink(
    #[prop(into)] href: String,
    #[prop(into)] key: String,
    title: Signal<String>,
) -> impl IntoView {
    view! {
        <a class="issue-link" href=href>
            <span class="key mono">{key}</span>
            <span class="title">{move || title.get()}</span>
        </a>
    }
}

/// A field, 44px high. `label` is its accessible name.
#[component]
pub fn Field(label: Signal<String>, #[prop(optional, into)] kind: Option<String>) -> impl IntoView {
    view! { <input class="field" type=kind.unwrap_or_else(|| "text".into()) aria-label=move || label.get() /> }
}

/// A button on the accent border, 44px.
#[component]
pub fn Tap(children: Children) -> impl IntoView {
    view! { <button class="tap" type="button">{children()}</button> }
}

/// The text of a pass: mono, wrapped.
#[component]
pub fn Report(children: Children) -> impl IntoView {
    view! { <pre class="report">{children()}</pre> }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forge_ui::testing::html;

    #[test]
    fn facts_are_a_definition_list_in_order() {
        let h = html(|| {
            view! { <Facts facts=vec![Fact { label: "State".into(), value: "In review".into() }]/> }
                .into_any()
        });
        assert!(
            h.starts_with(r#"<dl class="facts"><dt>State</dt><dd>In review</dd>"#),
            "{h}"
        );
    }

    #[test]
    fn an_issue_link_keeps_its_key_apart_from_its_title() {
        let h = html(|| {
            view! { <IssueLink href="/i/106" key="CLM-106" title="Share links".into()/> }.into_any()
        });
        assert!(
            h.contains(r#"<span class="key mono">CLM-106</span>"#)
                && h.contains(r#"<span class="title">Share links</span>"#),
            "{h}"
        );
        assert!(h.contains(r#"href="/i/106""#), "{h}");
    }

    #[test]
    fn the_notice_is_the_shared_one_in_kilns_pairs() {
        use forge_ui::testing::{Feedback, assert_feedback_shows};
        assert!(!BRAND_CSS.contains(".notice"));
        for token in [
            "--notice-info-bg: var(--surface-2);",
            "--notice-warning-bg: var(--warn-bg);",
            "--notice-warning-text: var(--warn-text);",
            "--notice-error-bg: var(--stop-bg);",
            "--notice-error-text: var(--stop-text);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
        assert_feedback_shows(&Feedback {
            theme: "kiln dark",
            grounds: &["#0b0e13", "#121821"],
            hint: "#9ba6b5",
            field_line: "#9ba6b5",
            field_error: "#ff9b9b",
            danger: "#ff9b9b",
            notices: &[
                ("#e8ebf0", "#1a222d"),
                ("#f0c869", "#2b2210"),
                ("#ff9b9b", "#2e1517"),
            ],
        });
        assert_feedback_shows(&Feedback {
            theme: "kiln light",
            grounds: &["#f6f7f9", "#ffffff"],
            hint: "#556070",
            field_line: "#556070",
            field_error: "#9b1c1c",
            danger: "#9b1c1c",
            notices: &[
                ("#12161d", "#eef1f5"),
                ("#7a4e00", "#fff3d6"),
                ("#9b1c1c", "#fde8e8"),
            ],
        });
    }

    #[test]
    fn a_field_is_named_and_defaults_to_text() {
        let h = html(|| view! { <Field label="Token".into()/> }.into_any());
        assert!(
            h.contains(r#"type="text""#) && h.contains(r#"aria-label="Token""#),
            "{h}"
        );
        let p = html(|| view! { <Field label="Token".into() kind="password"/> }.into_any());
        assert!(p.contains(r#"type="password""#), "{p}");
    }

    #[test]
    fn a_card_is_a_list_item_of_cards() {
        let h = html(|| view! { <Cards><KilnCard>"x"</KilnCard></Cards> }.into_any());
        assert!(
            h.contains(r#"<ul class="cards"><li class="card">x</li></ul>"#),
            "{h}"
        );
        let c = html(|| view! { <KilnCard chosen=true>"x"</KilnCard> }.into_any());
        assert!(c.contains(r#"class="card card--chosen""#), "{c}");
    }

    #[test]
    fn the_danger_colours_meet_aa_in_both_themes() {
        use forge_ui::testing::{Danger, assert_danger_meets_aa};
        for d in [
            Danger {
                theme: "dark",
                fill: "#ff9b9b",
                ink: "#0b0e13",
                grounds: &["#0b0e13", "#121821"],
            },
            Danger {
                theme: "light",
                fill: "#9b1c1c",
                ink: "#ffffff",
                grounds: &["#f6f7f9", "#ffffff"],
            },
        ] {
            assert!(
                BRAND_CSS.contains(&format!("--danger: {};", d.fill)),
                "{}",
                d.theme
            );
            assert!(
                BRAND_CSS.contains(&format!("--danger-ink: {};", d.ink)),
                "{}",
                d.theme
            );
            assert_danger_meets_aa(&d, 1.1);
        }
    }

    #[test]
    fn the_accent_shows_on_surface_and_accent_2_on_surface_2_in_both_themes() {
        use forge_ui::testing::{Accents, assert_accents_show};
        let themes = [
            Accents {
                theme: "kiln dark",
                accent: "#8ccf4d",
                accent_2_share: 0.48,
                surface: "#121821",
                surface_2: "#1a222d",
            },
            Accents {
                theme: "kiln light",
                accent: "#3d7a1c",
                accent_2_share: 0.76,
                surface: "#ffffff",
                surface_2: "#eef1f5",
            },
        ];
        for a in &themes {
            let share = format!("{}%", (a.accent_2_share * 100.0).round());
            for (token, value) in [
                ("accent-2-share", share.as_str()),
                ("accent", a.accent),
                ("surface", a.surface),
                ("surface-2", a.surface_2),
            ] {
                assert!(
                    BRAND_CSS.contains(&format!("--{token}: {value};")),
                    "{}: --{token}",
                    a.theme
                );
            }
        }
        assert_accents_show(&themes);
    }

    #[test]
    fn the_stylesheet_holds_the_tokens_and_components() {
        for needle in [
            "--accent: #8ccf4d",
            "--surface-2:",
            ".cards",
            ".card--chosen",
            ".issue-link",
            ".warning",
            ".tap",
            ".chip.wait",
            ".chip.stop",
            "--stop-text: #9b1c1c",
            ".phase.here",
            ".run-line",
        ] {
            assert!(BRAND_CSS.contains(needle), "{needle}");
        }
    }

    #[test]
    fn the_header_is_the_shared_site_header_restyled_by_tokens() {
        // Kiln's own bar classes are gone: the app uses Forge's .site-header and .site-nav.
        for gone in [".bar {", ".nav {", ".nav-link", ".brand {"] {
            assert!(!BRAND_CSS.contains(gone), "{gone}");
        }
        for token in [
            "--header-line-width: 0 0 var(--hair);",
            "--header-inset: 0;",
            "--header-justify: flex-start;",
            "--nav-link: var(--muted);",
            "--nav-current: var(--text);",
            "--nav-current-edge: var(--accent);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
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
        assert_loader_is_whole(BRAND_CSS, "kiln");
        assert!(!BRAND_CSS.contains(".loader"));
        assert_loader_shows(&[
            Loader {
                theme: "kiln dark",
                fills: &["#9ba6b5", "#8ccf4d"],
                accent_2: Some(("#8ccf4d", 0.48)),
                grounds: &["#0b0e13", "#121821", "#1a222d"],
            },
            Loader {
                theme: "kiln light",
                fills: &["#556070", "#3d7a1c"],
                accent_2: Some(("#3d7a1c", 0.76)),
                grounds: &["#f6f7f9", "#ffffff", "#eef1f5"],
            },
        ]);
    }
}
