use leptos::prelude::*;

/// How a [`Button`] looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// Accent fill, `accent-ink` text.
    #[default]
    Primary,
    /// Transparent, `line` border; the border turns accent on hover.
    Secondary,
    /// For an action that destroys or discards (delete, remove, start over): the brand's error colour (`danger`
    /// fill, `danger-ink` text), never the accent.
    Danger,
}

impl ButtonKind {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "btn btn--primary",
            Self::Secondary => "btn btn--secondary",
            Self::Danger => "btn btn--danger",
        }
    }
}

/// The first focusable element of a page; it shows on focus and jumps to `target` (an id, with its `#`).
#[component]
pub fn SkipLink(#[prop(into)] target: String, children: Children) -> impl IntoView {
    view! { <a class="skip-link" href=target>{children()}</a> }
}

/// A button, or a link that looks like one when `href` is given. 44px high, brand radius.
#[component]
pub fn Button(
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional, into)] href: Option<String>,
    children: Children,
) -> impl IntoView {
    match href {
        Some(href) => view! { <a class=kind.class() href=href>{children()}</a> }.into_any(),
        None => view! { <button class=kind.class() type="button">{children()}</button> }.into_any(),
    }
}

/// A card: `surface`, a 1px `accent-2` border (the full `accent` when `chosen`), the brand radius.
#[component]
pub fn Card(#[prop(optional)] chosen: bool, children: Children) -> impl IntoView {
    view! { <article class=if chosen { "card card--chosen" } else { "card" }>{children()}</article> }
}

/// A row of tags.
#[component]
pub fn Tags(children: Children) -> impl IntoView {
    view! { <ul class="tags">{children()}</ul> }
}

/// One mono tag, in a [`Tags`].
#[component]
pub fn Tag(children: Children) -> impl IntoView {
    view! { <li class="tag">{children()}</li> }
}

/// The small mono label above a heading.
#[component]
pub fn Eyebrow(children: Children) -> impl IntoView {
    view! { <p class="eyebrow">{children()}</p> }
}

/// The muted paragraph under a heading, capped at 56ch.
#[component]
pub fn Lede(children: Children) -> impl IntoView {
    view! { <p class="lede">{children()}</p> }
}

/// A framed picture with a window bar. The caller gives the picture an `alt` of its own.
#[component]
pub fn Window(children: Children) -> impl IntoView {
    view! {
        <figure class="window" style="margin:0">
            <div class="window__bar" aria-hidden="true"><span></span><span></span><span></span></div>
            {children()}
        </figure>
    }
}

/// A reading column: 68ch, with the vertical padding of the Forge prose.
#[component]
pub fn Prose(children: Children) -> impl IntoView {
    view! { <div class="prose">{children()}</div> }
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptos::tachys::view::RenderHtml;

    fn html(view: impl FnOnce() -> AnyView) -> String {
        let owner = Owner::new();
        owner.set();
        view().to_html()
    }

    #[test]
    fn a_button_is_a_link_when_it_has_an_href_and_a_button_otherwise() {
        let link = html(|| view! { <Button href="/x">"Go"</Button> }.into_any());
        assert!(
            link.starts_with("<a ")
                && link.contains(r#"href="/x""#)
                && link.contains(r#"class="btn btn--primary""#),
            "{link}"
        );
        let button = html(|| view! { <Button kind=ButtonKind::Secondary>"Go"</Button> }.into_any());
        assert!(
            button.starts_with("<button ")
                && button.contains(r#"type="button""#)
                && button.contains(r#"class="btn btn--secondary""#),
            "{button}"
        );
    }

    #[test]
    fn tags_are_a_list_of_tag_items() {
        let h = html(|| view! { <Tags><Tag>"rust"</Tag></Tags> }.into_any());
        assert!(
            h.contains(r#"<ul class="tags"><li class="tag">rust</li></ul>"#),
            "{h}"
        );
    }

    #[test]
    fn a_skip_link_points_at_its_target() {
        let h = html(|| view! { <SkipLink target="#main">"Skip"</SkipLink> }.into_any());
        assert!(
            h.contains(r##"href="#main""##) && h.contains(r#"class="skip-link""#),
            "{h}"
        );
    }

    #[test]
    fn a_window_hides_its_bar_from_a_screen_reader() {
        let h = html(|| view! { <Window><p>"Body"</p></Window> }.into_any());
        assert!(
            h.contains(r#"class="window__bar" aria-hidden="true""#),
            "{h}"
        );
        assert!(h.ends_with("<p>Body</p></figure>"), "{h}");
    }

    #[test]
    fn a_chosen_card_takes_the_chosen_class() {
        let h = html(|| view! { <Card chosen=true>"x"</Card> }.into_any());
        assert!(h.contains(r#"class="card card--chosen""#), "{h}");
        let h = html(|| view! { <Card>"x"</Card> }.into_any());
        assert!(h.contains(r#"class="card""#), "{h}");
    }

    #[test]
    fn a_danger_button_uses_the_danger_class() {
        let h = html(|| view! { <Button kind=ButtonKind::Danger>"Delete"</Button> }.into_any());
        assert!(h.contains(r#"class="btn btn--danger""#), "{h}");
    }

    #[test]
    fn the_danger_button_never_uses_the_accent() {
        let rules: Vec<&str> = crate::CSS
            .lines()
            .filter(|l| l.starts_with(".btn--danger"))
            .collect();
        assert!(!rules.is_empty());
        for rule in rules {
            assert!(!rule.contains("accent"), "{rule}");
        }
    }

    #[test]
    fn the_danger_colours_meet_aa_in_every_theme() {
        use crate::testing::{Danger, assert_danger_meets_aa};
        for d in [
            Danger {
                theme: "forge dark",
                fill: "#ff5d5d",
                ink: "#0b0e13",
                grounds: &["#0b0e13", "#11161d"],
            },
            Danger {
                theme: "forge light",
                fill: "#c0272d",
                ink: "#ffffff",
                grounds: &["#f6f7f9", "#ffffff"],
            },
            Danger {
                theme: "shovelsup dark",
                fill: "#ff5d5d",
                ink: "#14110e",
                grounds: &["#14110e", "#1d1914"],
            },
            Danger {
                theme: "shovelsup light",
                fill: "#c0272d",
                ink: "#ffffff",
                grounds: &["#f4f1ea", "#ffffff"],
            },
        ] {
            assert!(
                crate::CSS.contains(&format!("--danger: {};", d.fill)),
                "{}",
                d.theme
            );
            assert!(
                crate::CSS.contains(&format!("--danger-ink: {};", d.ink)),
                "{}",
                d.theme
            );
            assert_danger_meets_aa(&d, 1.1);
        }
    }

    #[test]
    fn the_accent_shows_on_surface_and_accent_2_on_surface_2_in_every_theme() {
        use crate::testing::{Accents, assert_accents_show};
        for needle in [
            "--accent-2: color-mix(in srgb, var(--accent) 14%, transparent);",
            "--accent-2: color-mix(in srgb, var(--accent) 12%, transparent);",
        ] {
            assert!(crate::CSS.contains(needle), "{needle}");
        }
        // ShovelsUp takes Forge's accent-2: 14% in dark, 12% in light (with data-theme="light").
        let themes = [
            Accents {
                theme: "forge dark",
                accent: "#ff8a3d",
                accent_2_share: 0.14,
                surface: "#11161d",
                surface_2: "#171d26",
            },
            Accents {
                theme: "forge light",
                accent: "#c2410c",
                accent_2_share: 0.12,
                surface: "#ffffff",
                surface_2: "#eef1f5",
            },
            Accents {
                theme: "shovelsup dark",
                accent: "#ff6a2b",
                accent_2_share: 0.14,
                surface: "#1d1914",
                surface_2: "#27221b",
            },
            Accents {
                theme: "shovelsup light",
                accent: "#f97316",
                accent_2_share: 0.12,
                surface: "#ffffff",
                surface_2: "#ebe7dd",
            },
        ];
        for a in &themes {
            for (token, value) in [
                ("accent", a.accent),
                ("surface", a.surface),
                ("surface-2", a.surface_2),
            ] {
                assert!(
                    crate::CSS.contains(&format!("--{token}: {value};")),
                    "{}: --{token}",
                    a.theme
                );
            }
        }
        assert_accents_show(&themes);
    }

    #[test]
    fn the_stylesheet_holds_the_components_classes() {
        for class in [
            ".btn--primary",
            ".btn--danger",
            ".card",
            ".card--chosen",
            ".tag",
            ".window__bar",
            ".eyebrow",
            ".lede",
            ".prose",
            ".skip-link",
        ] {
            assert!(crate::CSS.contains(class), "{class}");
        }
    }
}
