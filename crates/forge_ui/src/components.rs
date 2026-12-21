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

/// The site header, the same markup in every brand: a `<header>` landmark holding a [`Brand`] and a [`SiteNav`]. Each
/// brand styles it through the `--header-*`, `--brand-*` and `--nav-*` tokens of `forge.css`; set `data-brand` on the
/// root and load the brand's stylesheet. Put the page's content in a `<main>` after it, so the page has header, nav and
/// main landmarks to move between.
#[component]
pub fn SiteHeader(children: Children) -> impl IntoView {
    view! { <header class="site-header">{children()}</header> }
}

/// The brand at the start of a [`SiteHeader`]: a link home holding the caller's wordmark, logo or [`BrandMark`].
#[component]
pub fn Brand(#[prop(into)] href: String, children: Children) -> impl IntoView {
    view! { <a class="brand" href=href>{children()}</a> }
}

/// A decorative glyph in a [`Brand`] (Forge's `>_`), in the accent and hidden from a screen reader.
#[component]
pub fn BrandMark(children: Children) -> impl IntoView {
    view! { <span class="brand__mark" aria-hidden="true">{children()}</span> }
}

/// The site's main navigation, in a [`SiteHeader`]: a `<nav>` landmark named by `label` (the caller's word, e.g.
/// "Main"), holding [`NavLink`]s and an optional [`LangSwitch`].
#[component]
pub fn SiteNav(#[prop(into)] label: String, children: Children) -> impl IntoView {
    view! { <nav class="site-nav" aria-label=label>{children()}</nav> }
}

/// One link of a [`SiteNav`]. The link to the page being shown is `current`: it carries `aria-current="page"`, which
/// is what the brands style, so the current page is told to a screen reader too, never by colour alone.
#[component]
pub fn NavLink(
    #[prop(into)] href: String,
    #[prop(optional)] current: bool,
    children: Children,
) -> impl IntoView {
    view! { <a href=href aria-current=current.then_some("page")>{children()}</a> }
}

/// The link to the same page in the other language, last in a [`SiteNav`]; muted. `lang` is that language's tag
/// (`fr`, `en`) and names both the link's own language and the page it goes to.
#[component]
pub fn LangSwitch(
    #[prop(into)] href: String,
    #[prop(into)] lang: String,
    children: Children,
) -> impl IntoView {
    view! { <a class="lang-switch" href=href lang=lang.clone() hreflang=lang>{children()}</a> }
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
    fn a_site_header_is_a_header_landmark_with_a_named_nav() {
        let h = html(|| {
            view! {
                <SiteHeader>
                    <Brand href="/"><BrandMark>">_"</BrandMark>" Forge"</Brand>
                    <SiteNav label="Main">
                        <NavLink href="/apps" current=true>"Apps"</NavLink>
                        <NavLink href="/about">"About"</NavLink>
                        <LangSwitch href="/fr/" lang="fr">"Français"</LangSwitch>
                    </SiteNav>
                </SiteHeader>
            }
            .into_any()
        });
        assert!(
            h.starts_with(r#"<header class="site-header">"#) && h.ends_with("</nav></header>"),
            "{h}"
        );
        assert!(h.contains(r#"<a href="/" class="brand">"#), "{h}");
        assert!(
            h.contains(r#"<span aria-hidden="true" class="brand__mark">"#),
            "{h}"
        );
        assert!(
            h.contains(r#"<nav aria-label="Main" class="site-nav">"#),
            "{h}"
        );
        assert!(
            h.contains(r#"<a href="/apps" aria-current="page">Apps</a>"#),
            "{h}"
        );
        assert!(h.contains(r#"<a href="/about">About</a>"#), "{h}");
        assert!(
            h.contains(
                r#"<a href="/fr/" lang="fr" hreflang="fr" class="lang-switch">Français</a>"#
            ),
            "{h}"
        );
    }

    #[test]
    fn the_site_header_is_styled_only_through_tokens() {
        // Every brand restyles the header by setting tokens, so the shared rules hold no colour or size of their own
        // beyond the 44px target and the 2px current underline.
        for line in crate::CSS.lines().filter(|l| {
            [".site-header", ".brand", ".site-nav"]
                .iter()
                .any(|c| l.starts_with(c))
        }) {
            assert!(!line.contains('#'), "{line}");
        }
        for token in [
            "--header-bg:",
            "--header-inset:",
            "--nav-link:",
            "--nav-current:",
            "--nav-current-edge:",
        ] {
            assert!(crate::CSS.contains(token), "{token}");
        }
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
        for needle in
            ["--accent-2: color-mix(in srgb, var(--accent) var(--accent-2-share), transparent);"]
        {
            assert!(crate::CSS.contains(needle), "{needle}");
        }
        let themes = [
            Accents {
                theme: "forge dark",
                accent: "#cd7f32",
                accent_2_share: 0.65,
                surface: "#11161d",
                surface_2: "#171d26",
            },
            Accents {
                theme: "forge light",
                accent: "#8c5a2b",
                accent_2_share: 0.72,
                surface: "#ffffff",
                surface_2: "#eef1f5",
            },
            Accents {
                theme: "shovelsup dark",
                accent: "#ff6a2b",
                accent_2_share: 0.64,
                surface: "#1d1914",
                surface_2: "#27221b",
            },
            Accents {
                theme: "shovelsup light",
                accent: "#af4b04",
                accent_2_share: 0.75,
                surface: "#ffffff",
                surface_2: "#ebe7dd",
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
            ".site-header",
            ".brand",
            ".brand__mark",
            ".site-nav",
            ".lang-switch",
        ] {
            assert!(crate::CSS.contains(class), "{class}");
        }
    }
}
