//! CityLoom's components: the floating white cards, the buttons, pills, tabs and fields of `styles/brands/cityloom.css`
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

/// How a [`ClButton`] looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClButtonKind {
    /// White, 1px `field-line` border.
    #[default]
    Default,
    /// Transparent; `pressed` shows the accent wash. For toggles such as Piece details and Notes.
    Quiet,
    /// The one filled blue button of a screen.
    Add,
    /// Delete or start over: `danger` text, and a `danger` fill on hover. Never the accent.
    Danger,
}

impl ClButtonKind {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "cl-btn",
            Self::Quiet => "cl-btn cl-btn--quiet",
            Self::Add => "cl-btn cl-btn--add",
            Self::Danger => "cl-btn cl-btn--danger",
        }
    }
}

/// A CityLoom button. `pressed` is for a toggle: it sets `aria-expanded`, which the quiet style shows.
#[component]
pub fn ClButton(
    #[prop(optional)] kind: ClButtonKind,
    #[prop(optional, into)] pressed: Option<Signal<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            class=kind.class()
            type="button"
            aria-expanded=move || pressed.map(|p| p.get().to_string())
            disabled=move || disabled.get()
        >
            {children()}
        </button>
    }
}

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

/// What a [`Pill`] says: blue is normal, amber needs attention, green passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Normal,
    Warn,
    Ok,
}

/// A status pill. Its word is the caller's; colour alone never says the status.
#[component]
pub fn Pill(#[prop(optional)] tone: Tone, children: Children) -> impl IntoView {
    let class = match tone {
        Tone::Normal => "cl-pill",
        Tone::Warn => "cl-pill cl-pill--warn",
        Tone::Ok => "cl-pill cl-pill--ok",
    };
    view! { <span class=class>{children()}</span> }
}

/// A well of flat segments; put [`Tab`]s in it. `label` names the group for a screen reader.
#[component]
pub fn Tabs(label: Signal<String>, children: Children) -> impl IntoView {
    view! { <div class="cl-tabs" role="tablist" aria-label=move || label.get()>{children()}</div> }
}

/// One segment of [`Tabs`].
#[component]
pub fn Tab(#[prop(into)] selected: Signal<bool>, children: Children) -> impl IntoView {
    view! {
        <button class="cl-tab" type="button" role="tab" aria-selected=move || selected.get().to_string()>
            {children()}
        </button>
    }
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
    fn a_toggle_says_whether_it_is_open() {
        let open = html(|| {
            view! { <ClButton kind=ClButtonKind::Quiet pressed=true>"Notes"</ClButton> }.into_any()
        });
        assert!(
            open.contains(r#"class="cl-btn cl-btn--quiet""#)
                && open.contains(r#"aria-expanded="true""#),
            "{open}"
        );
        let plain = html(|| view! { <ClButton>"Save"</ClButton> }.into_any());
        assert!(!plain.contains("aria-expanded"), "{plain}");
    }

    #[test]
    fn a_disabled_button_is_disabled() {
        let h = html(|| view! { <ClButton disabled=true>"Save"</ClButton> }.into_any());
        assert!(h.contains("disabled"), "{h}");
    }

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

    #[test]
    fn a_pill_takes_its_tone_from_the_prop() {
        let h = html(|| view! { <Pill tone=Tone::Warn>"2 checks"</Pill> }.into_any());
        assert!(h.contains(r#"class="cl-pill cl-pill--warn""#), "{h}");
    }

    #[test]
    fn tabs_mark_the_selected_one() {
        let h = html(|| {
            view! {
                <Tabs label="Notes".into()><Tab selected=true>"Streets"</Tab><Tab selected=false>"Checks"</Tab></Tabs>
            }
            .into_any()
        });
        assert!(h.contains(r#"aria-label="Notes""#), "{h}");
        assert_eq!(h.matches(r#"aria-selected="true""#).count(), 1, "{h}");
        assert_eq!(h.matches(r#"aria-selected="false""#).count(), 1, "{h}");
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
    fn a_danger_button_uses_the_danger_class() {
        let h = html(|| {
            view! { <ClButton kind=ClButtonKind::Danger>"Start over"</ClButton> }.into_any()
        });
        assert!(h.contains(r#"class="cl-btn cl-btn--danger""#), "{h}");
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
            ".cl-btn",
            ".cl-btn--danger",
            "--danger:",
            ".cl-pill",
            ".cl-tabs",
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
