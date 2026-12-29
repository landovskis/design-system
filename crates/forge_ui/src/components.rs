use leptodon::button::{Button as BaseButton, ButtonAppearance, ButtonType};
use leptodon::paragraph::Paragraph;
use leptos::children::ViewFnOnce;
use leptos::context::Provider;
use leptos::prelude::*;

/// How a [`Button`] looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// Accent fill, `accent-ink` text.
    #[default]
    Primary,
    /// `accent-2` fill (a lighter fill of the accent), `text` colour.
    Secondary,
    /// `surface`, an edge that shows; for an action that is not the page's main one.
    Outline,
    /// No fill and no edge until it is pointed at or open: for a bar, or many actions side by side.
    Quiet,
    /// For an action that destroys or discards (delete, remove, start over): the brand's error colour (`danger`
    /// fill, `danger-ink` text), never the accent.
    Danger,
}

impl ButtonKind {
    pub(crate) fn class(self) -> &'static str {
        match self {
            Self::Primary => "btn btn--primary",
            Self::Secondary => "btn btn--secondary",
            Self::Outline => "btn btn--outline",
            Self::Quiet => "btn btn--quiet",
            Self::Danger => "btn btn--danger",
        }
    }

    /// The nearest Leptodon look. Only an app that builds Leptodon's Tailwind classes sees it; the `.btn` rules of
    /// `forge.css` are unlayered, so they win over it.
    fn appearance(self) -> ButtonAppearance {
        match self {
            Self::Primary => ButtonAppearance::Primary,
            Self::Secondary | Self::Outline => ButtonAppearance::Secondary,
            Self::Quiet => ButtonAppearance::Transparent,
            Self::Danger => ButtonAppearance::Danger,
        }
    }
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

/// A button, or a link that looks like one when `href` is given. 44px high, brand radius. `submit` makes it send the form
/// it is in; `disabled` is for a button, never a link.
#[component]
pub fn Button(
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional)] submit: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    match href {
        Some(href) => view! { <a class=kind.class() href=href>{children()}</a> }.into_any(),
        None => view! {
            <BaseButton
                class=kind.class()
                appearance=kind.appearance()
                button_type=if submit { ButtonType::Submit } else { ButtonType::Button }
                default_spacing=false
                attr:disabled=move || disabled.get()
            >
                {children()}
            </BaseButton>
        }
        .into_any(),
    }
}

/// A square button that is only an icon (the child, an svg with `aria-hidden="true"`): close, more, undo. `label` is its
/// name, and its tooltip.
#[component]
pub fn IconButton(
    #[prop(into)] label: Signal<String>,
    #[prop(default = ButtonKind::Quiet)] kind: ButtonKind,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <BaseButton
            class=MaybeProp::from(format!("{} btn--icon", kind.class()))
            appearance=kind.appearance()
            default_spacing=false
            attr:aria-label=move || label.get()
            attr:title=move || label.get()
            attr:disabled=move || disabled.get()
        >
            {children()}
        </BaseButton>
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
    view! { <Paragraph class="eyebrow" default_spacing=false>{children()}</Paragraph> }
}

/// The muted paragraph under a heading, capped at 56ch.
#[component]
pub fn Lede(children: Children) -> impl IntoView {
    view! { <Paragraph class="lede" default_spacing=false>{children()}</Paragraph> }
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

/// Says that something is loading: the brand's own animation over a written `label` (the caller's words, e.g. "Loading…",
/// "Chargement…"). The markup is the same in every brand; each draws its animation with the `--loader-*` tokens and
/// keyframes of its stylesheet. Under `prefers-reduced-motion` the drawing stands still and the label still tells.
///
/// It is a `role="status"` region, so a change of `label` while it is shown is read out politely. Set `aria-busy="true"`
/// on the part of the page being loaded.
#[component]
pub fn Loader(#[prop(into)] label: Signal<String>) -> impl IntoView {
    view! {
        <div class="loader" role="status">
            <span class="loader__art" aria-hidden="true"><span></span><span></span><span></span><span></span></span>
            <span class="loader__label">{move || label.get()}</span>
        </div>
    }
}

/// What a [`FormField`] tells the control inside it.
#[derive(Clone)]
struct FieldContext {
    id: String,
    described_by: Signal<Option<String>>,
    invalid: Signal<bool>,
}

/// One question of a form: a visible label, the control ([`TextInput`] or [`Select`], the child), an optional `hint`
/// and the `error` while there is one. `id` becomes the control's id; the label, the hint (`<id>-hint`) and the error
/// (`<id>-error`) are tied to the control by it, so it must be unique on the page.
///
/// While `error` says something the control is marked invalid. The error's place is always on the page, as a polite live
/// region, so an error that appears after a failed submit is read out.
#[component]
pub fn FormField(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] hint: Option<Signal<String>>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    children: ChildrenFn,
) -> impl IntoView {
    let (hint_id, error_id) = (format!("{id}-hint"), format!("{id}-error"));
    let invalid = Signal::derive(move || error.with(|e| e.as_ref().is_some_and(|e| !e.is_empty())));
    let described_by = {
        let (hint_id, error_id) = (hint.map(|_| hint_id.clone()), error_id.clone());
        Signal::derive(move || {
            let error_id = invalid.get().then(|| error_id.clone());
            let ids: Vec<String> = hint_id.iter().cloned().chain(error_id).collect();
            (!ids.is_empty()).then(|| ids.join(" "))
        })
    };
    let context = FieldContext {
        id: id.clone(),
        described_by,
        invalid,
    };
    view! {
        <div class="form-field">
            <label class="form-field__label" for=id>{move || label.get()}</label>
            <Provider value=context>{children()}</Provider>
            {hint.map(|hint| view! { <p class="form-field__hint" id=hint_id>{move || hint.get()}</p> })}
            <p class="form-field__error" id=error_id aria-live="polite">{move || error.get()}</p>
        </div>
    }
}

/// A one-line input, in a [`FormField`]. `kind` is its `type` (`text` unless given). Everything else goes on the input
/// itself: `attr:name`, `attr:autocomplete`, `prop:value`, `on:input`. A `node_ref` goes after a `{..}`:
/// `<TextInput {..} node_ref=field/>`.
#[component]
pub fn TextInput(#[prop(default = "text".into(), into)] kind: String) -> impl IntoView {
    let field = use_context::<FieldContext>();
    let id = field.as_ref().map(|f| f.id.clone());
    let described_by = field.as_ref().map(|f| f.described_by);
    let invalid = field.as_ref().map(|f| f.invalid);
    view! {
        <input
            class="form-field__control"
            type=kind
            id=id
            aria-describedby=move || described_by.and_then(|d| d.get())
            aria-invalid=move || invalid.is_some_and(|i| i.get()).then_some("true")
        />
    }
}

/// A search box: an icon, the [`SearchInput`], and what follows it, such as a [`Button`] or your own list of
/// suggestions. It is the box alone; put it in a `<form role="search">`, and in a [`FormField`] for a visible label.
#[component]
pub fn SearchField(children: Children) -> impl IntoView {
    view! {
        <div class="search-field">
            <svg class="search-field__icon" viewBox="0 0 20 20" width="20" height="20" aria-hidden="true" focusable="false">
                <circle cx="8.5" cy="8.5" r="5.5"></circle>
                <path d="m12.8 12.8 4 4"></path>
            </svg>
            {children()}
        </div>
    }
}

/// The input of a [`SearchField`]. In a [`FormField`] the field's label names it; anywhere else give it a `label`, which
/// is its accessible name. As with [`TextInput`], attributes and listeners (`attr:name`, `attr:placeholder`,
/// `prop:value`, `on:input`) go on the input itself.
#[component]
pub fn SearchInput(#[prop(optional, into)] label: Option<Signal<String>>) -> impl IntoView {
    let field = use_context::<FieldContext>();
    let id = field.as_ref().map(|f| f.id.clone());
    let described_by = field.as_ref().map(|f| f.described_by);
    let invalid = field.as_ref().map(|f| f.invalid);
    view! {
        <input
            class="search-field__input"
            type="search"
            id=id
            aria-label=move || label.map(|l| l.get())
            aria-describedby=move || described_by.and_then(|d| d.get())
            aria-invalid=move || invalid.is_some_and(|i| i.get()).then_some("true")
        />
    }
}

/// A native select, in a [`FormField`]; its children are the `<option>`s. As with [`TextInput`], attributes and
/// listeners (`attr:name`, `prop:value`, `on:change`) go on the select itself.
#[component]
pub fn Select(children: Children) -> impl IntoView {
    let field = use_context::<FieldContext>();
    let id = field.as_ref().map(|f| f.id.clone());
    let described_by = field.as_ref().map(|f| f.described_by);
    let invalid = field.as_ref().map(|f| f.invalid);
    view! {
        <select
            class="form-field__control"
            id=id
            aria-describedby=move || described_by.and_then(|d| d.get())
            aria-invalid=move || invalid.is_some_and(|i| i.get()).then_some("true")
        >
            {children()}
        </select>
    }
}

/// What a [`Notice`] is about. The words must say it too: colour is never the only sign.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeTone {
    /// Something to know.
    #[default]
    Info,
    /// Something needs attention, or what is shown may be out of date.
    Warning,
    /// Something failed. It interrupts a screen reader (`role="alert"`); the others wait their turn.
    Error,
}

/// A message set apart from the page. `actions` are its buttons, such as Dismiss or Try again; they sit beside the
/// message, or under it when there is no room.
#[component]
pub fn Notice(
    #[prop(optional)] tone: NoticeTone,
    #[prop(optional, into)] actions: Option<ViewFnOnce>,
    children: Children,
) -> impl IntoView {
    let (class, role) = match tone {
        NoticeTone::Info => ("notice", "status"),
        NoticeTone::Warning => ("notice notice--warning", "status"),
        NoticeTone::Error => ("notice notice--error", "alert"),
    };
    view! {
        <div class=class role=role>
            <div class="notice__body">{children()}</div>
            {actions.map(|actions| view! { <div class="notice__actions">{actions.run()}</div> })}
        </div>
    }
}

/// What a list or a page says when it has nothing to show: the reason (the children, one or more paragraphs or a list of
/// suggestions), under an optional `heading`, over optional `actions` (links or buttons to go on with).
#[component]
pub fn EmptyState(
    #[prop(optional, into)] heading: Option<Signal<String>>,
    #[prop(optional, into)] actions: Option<ViewFnOnce>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="empty-state">
            {heading.map(|heading| view! { <p class="empty-state__heading">{move || heading.get()}</p> })}
            {children()}
            {actions.map(|actions| view! { <div class="empty-state__actions">{actions.run()}</div> })}
        </div>
    }
}

/// A question asked in place before something is done, such as a deletion: a group named by the element `labelled_by`
/// (the question, among the children) and described by `described_by`. Escape answers no (`on_escape`) and goes no
/// further. Put the buttons in a [`ConfirmActions`], the safe answer first.
///
/// The caller moves the focus: to the safe answer when the question opens, and back to the button that asked when it
/// closes.
#[component]
pub fn Confirm(
    #[prop(into)] labelled_by: String,
    #[prop(optional, into)] described_by: Option<String>,
    #[prop(optional, into)] id: Option<String>,
    on_escape: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            role="group"
            class="confirm"
            id=id
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=move |e| {
                if e.key() == "Escape" {
                    // Escape only answers the question; it does nothing to what the question is asked in.
                    e.stop_propagation();
                    on_escape.run(());
                }
            }
        >
            {children()}
        </div>
    }
}

/// The row of answers of a [`Confirm`].
#[component]
pub fn ConfirmActions(children: Children) -> impl IntoView {
    view! { <div class="confirm__actions">{children()}</div> }
}

/// A table that scrolls sideways in its own box when it is wider than the page. `caption` names it, and its box, which
/// takes the focus so that the arrow keys scroll it; `caption_hidden` keeps the caption for screen readers only, where a
/// heading beside the table already says it. `id` is the caption's id, unique on the page.
///
/// The children are the `<thead>` and `<tbody>`. Give each heading a `scope`, and the class `data-table__num` to cells
/// that hold numbers.
#[component]
pub fn DataTable(
    #[prop(into)] id: String,
    #[prop(into)] caption: Signal<String>,
    #[prop(optional)] caption_hidden: bool,
    children: Children,
) -> impl IntoView {
    let named_by = id.clone();
    view! {
        <div class="data-table" role="region" tabindex="0" aria-labelledby=named_by>
            <table>
                <caption id=id class=caption_hidden.then_some("visually-hidden")>{move || caption.get()}</caption>
                {children()}
            </table>
        </div>
    }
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
    fn a_search_input_is_named_by_its_own_label_or_by_the_field_s() {
        let alone = html(|| {
            view! { <SearchField><SearchInput label="Search places"/></SearchField> }.into_any()
        });
        assert!(
            alone.contains(r#"type="search""#) && alone.contains(r#"aria-label="Search places""#),
            "{alone}"
        );
        assert!(!alone.contains(" id="), "{alone}");
        let labelled = html(|| {
            view! { <FormField id="q" label="Address"><SearchField><SearchInput/></SearchField></FormField> }.into_any()
        });
        assert!(
            labelled.contains(r#"for="q""#) && labelled.contains(r#"id="q""#),
            "{labelled}"
        );
        assert!(!labelled.contains("aria-label="), "{labelled}");
    }

    #[test]
    fn a_button_is_a_link_when_it_has_an_href_and_a_button_otherwise() {
        let link = html(|| view! { <Button href="/x">"Go"</Button> }.into_any());
        assert!(
            link.starts_with("<a ")
                && link.contains(r#"href="/x""#)
                && crate::testing::has_class(&link, "btn btn--primary"),
            "{link}"
        );
        let button = html(|| view! { <Button kind=ButtonKind::Secondary>"Go"</Button> }.into_any());
        assert!(
            button.starts_with("<button ")
                && button.contains(r#"type="button""#)
                && crate::testing::has_class(&button, "btn btn--secondary"),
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
    fn a_loader_is_a_status_with_a_written_label_and_hidden_art() {
        let h = html(|| view! { <Loader label="Chargement…"/> }.into_any());
        assert!(
            h.starts_with("<div ") && h.contains(r#"role="status""#),
            "{h}"
        );
        assert!(
            h.contains(r#"<span class="loader__art" aria-hidden="true"><span></span><span></span><span></span><span></span></span>"#),
            "{h}"
        );
        assert!(h.contains(r#"class="loader__label">Chargement…"#), "{h}");
    }

    #[test]
    fn the_loader_moves_only_when_motion_is_welcome() {
        let rules: Vec<&str> = crate::CSS
            .lines()
            .filter(|l| l.contains(".loader") && l.contains("animation"))
            .collect();
        assert_eq!(rules.len(), 1, "{rules:?}");
        assert!(crate::CSS.contains(&format!(
            "@media (prefers-reduced-motion: no-preference) {{\n{}",
            rules[0]
        )));
    }

    #[test]
    fn the_loader_is_drawn_and_shows_in_every_theme() {
        use crate::testing::{Loader, assert_loader_is_whole, assert_loader_shows};
        assert_loader_is_whole(crate::CSS, "forge");
        // The accent-2 fills are the bar as it cools.
        assert_loader_shows(&[
            Loader {
                theme: "forge dark",
                fills: &["#9aa5b5", "#e6eaf0", "#cd7f32"],
                accent_2: Some(("#cd7f32", 0.65)),
                grounds: &["#0b0e13", "#11161d", "#171d26"],
            },
            Loader {
                theme: "forge light",
                fills: &["#4f5b6b", "#11161d", "#8c5a2b"],
                accent_2: Some(("#8c5a2b", 0.72)),
                grounds: &["#f6f7f9", "#ffffff", "#eef1f5"],
            },
        ]);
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
        assert!(crate::testing::has_class(&h, "btn btn--danger"), "{h}");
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
    fn a_form_field_ties_its_label_hint_and_error_to_the_input() {
        let h = html(|| {
            view! {
                <FormField id="name" label="Name" hint="Shown to everyone" error=Some("Give a name".to_string())>
                    <TextInput attr:name="project" on:input=|_| {}/>
                </FormField>
            }
            .into_any()
        });
        for part in [
            r#"<label for="name" class="form-field__label">Name</label>"#,
            r#"id="name""#,
            r#"name="project""#,
            r#"type="text""#,
            r#"aria-describedby="name-hint name-error""#,
            r#"aria-invalid="true""#,
            r#"<p id="name-hint" class="form-field__hint">Shown to everyone</p>"#,
        ] {
            assert!(h.contains(part), "{part}: {h}");
        }
        assert!(
            h.contains(r#"id="name-error""#) && h.contains(">Give a name"),
            "{h}"
        );
    }

    #[test]
    fn a_form_field_without_an_error_is_valid_but_keeps_the_errors_place() {
        for error in [None, Some(String::new())] {
            let h = html(|| {
                view! { <FormField id="when" label="When" error=error><Select><option>"Any time"</option></Select></FormField> }
                    .into_any()
            });
            assert!(
                h.contains("<select") && h.contains("<option>Any time</option>"),
                "{h}"
            );
            assert!(
                !h.contains("aria-invalid") && !h.contains("aria-describedby"),
                "{h}"
            );
            assert!(
                h.contains(r#"id="when-error""#) && h.contains(r#"aria-live="polite""#),
                "{h}"
            );
        }
    }

    #[test]
    fn a_control_does_not_take_the_id_of_the_field_before_it() {
        let h = html(|| {
            view! { <div><FormField id="a" label="A"><TextInput/></FormField><TextInput kind="search"/></div> }.into_any()
        });
        assert_eq!(h.matches(r#"id="a""#).count(), 1, "{h}");
        assert!(h.contains(r#"type="search""#), "{h}");
    }

    #[test]
    fn a_notice_is_a_status_and_an_error_is_an_alert() {
        for (tone, class, role) in [
            (NoticeTone::Info, "notice", "status"),
            (NoticeTone::Warning, "notice notice--warning", "status"),
            (NoticeTone::Error, "notice notice--error", "alert"),
        ] {
            let h = html(move || view! { <Notice tone=tone>"Words"</Notice> }.into_any());
            assert!(
                h.contains(&format!(r#"class="{class}""#))
                    && h.contains(&format!(r#"role="{role}""#)),
                "{h}"
            );
            assert!(!h.contains("notice__actions"), "{h}");
        }
        let h = html(|| {
            view! { <Notice actions=|| view! { <Button>"Try again"</Button> }>"Words"</Notice> }
                .into_any()
        });
        assert!(h.contains(r#"<div class="notice__actions"><button"#), "{h}");
    }

    #[test]
    fn an_empty_state_shows_its_heading_and_actions_only_when_given() {
        let h = html(|| view! { <EmptyState><p>"No projects yet."</p></EmptyState> }.into_any());
        assert!(
            h.contains("<p>No projects yet.</p>") && !h.contains("empty-state__"),
            "{h}"
        );
        let h = html(|| {
            view! {
                <EmptyState heading="No matches" actions=|| view! { <Button href="/projects">"Clear filters"</Button> }>
                    <p>"Try fewer filters."</p>
                </EmptyState>
            }
            .into_any()
        });
        let at = |part: &str| h.find(part).unwrap_or_else(|| panic!("{part}: {h}"));
        assert!(
            at("No matches") < at("Try fewer") && at("Try fewer") < at("empty-state__actions"),
            "{h}"
        );
    }

    #[test]
    fn a_confirm_is_a_group_named_by_its_question() {
        let h = html(|| {
            view! {
                <Confirm labelled_by="q" described_by="w" id="c" on_escape=Callback::new(|_| {})>
                    <p id="q">"Delete it?"</p>
                    <ConfirmActions><Button kind=ButtonKind::Danger>"Delete"</Button></ConfirmActions>
                </Confirm>
            }
            .into_any()
        });
        for part in [
            r#"role="group""#,
            r#"aria-labelledby="q""#,
            r#"aria-describedby="w""#,
            r#"id="c""#,
            r#"<div class="confirm__actions"><button"#,
        ] {
            assert!(h.contains(part), "{part}: {h}");
        }
    }

    #[test]
    fn a_button_can_submit_or_be_disabled_and_is_neither_unless_told() {
        let plain = html(|| view! { <Button kind=ButtonKind::Outline>"Save"</Button> }.into_any());
        assert!(
            crate::testing::has_class(&plain, "btn btn--outline") && plain.contains(r#"type="button""#),
            "{plain}"
        );
        assert!(!plain.contains(" disabled"), "{plain}");
        let send = html(|| view! { <Button submit=true disabled=true>"Save"</Button> }.into_any());
        assert!(
            send.contains(r#"type="submit""#) && send.contains(" disabled"),
            "{send}"
        );
    }

    #[test]
    fn an_icon_button_is_named() {
        let h = html(|| {
            view! { <IconButton label="Close"><svg aria-hidden="true"></svg></IconButton> }
                .into_any()
        });
        assert!(
            crate::testing::has_class(&h, "btn btn--quiet btn--icon")
                && h.contains(r#"aria-label="Close""#),
            "{h}"
        );
    }

    /// A tag's words are in `text` on 14% of its tone over `surface`; its edge is the tone. (Kiln and CityLoom set their own.)
    #[test]
    fn status_tags_are_readable_and_their_edge_shows() {
        use crate::testing::{contrast, over};
        for (theme, text, surface, tones) in [
            (
                "forge dark",
                "#e6eaf0",
                "#11161d",
                ["#cd7f32", "#4cc38a", "#ff8a3d", "#ff5d5d"],
            ),
            (
                "forge light",
                "#11161d",
                "#ffffff",
                ["#8c5a2b", "#17784a", "#c2410c", "#c0272d"],
            ),
            (
                "shovelsup dark",
                "#f1ede4",
                "#1d1914",
                ["#ff6a2b", "#4cc38a", "#ff8a3d", "#ff5d5d"],
            ),
            (
                "shovelsup light",
                "#1b1f22",
                "#ffffff",
                ["#af4b04", "#276a4d", "#c2410c", "#c0272d"],
            ),
        ] {
            for tone in tones {
                let ratio = contrast(text, &over(tone, 0.14, surface));
                assert!(ratio >= 4.5, "{theme}: {tone} {ratio:.2}:1");
                let edge = contrast(tone, surface);
                assert!(edge >= 3.0, "{theme}: edge {tone} {edge:.2}:1");
            }
        }
    }

    #[test]
    fn a_data_table_scrolls_in_a_named_box_the_keyboard_reaches() {
        let table = |hidden: bool| {
            html(move || {
                view! {
                    <DataTable id="t" caption="Attempts" caption_hidden=hidden>
                        <tbody><tr><td>"1"</td></tr></tbody>
                    </DataTable>
                }
                .into_any()
            })
        };
        let h = table(false);
        for part in [
            r#"role="region""#,
            r#"tabindex="0""#,
            r#"aria-labelledby="t""#,
            r#"<caption id="t""#,
            ">Attempts</caption>",
        ] {
            assert!(h.contains(part), "{part}: {h}");
        }
        assert!(
            !h.contains("visually-hidden") && table(true).contains(r#"class="visually-hidden""#)
        );
    }

    /// `accent-2` is see-through, so the secondary button is painted over `bg` first; without that its text fell under
    /// 4.5:1 on notices, and on `surface-2` in the dark themes and ShovelsUp light. Its rim, `accent-2` once more over the
    /// fill, keeps its edge at 3:1.
    #[test]
    fn a_secondary_button_is_readable_and_shows_wherever_it_sits() {
        use crate::testing::{contrast, over};
        assert!(crate::CSS.contains(
            ".btn--secondary { background: linear-gradient(var(--accent-2), var(--accent-2)), var(--bg); color: var(--text); border-color: var(--accent-2); }"
        ));
        for (theme, text, accent, share, bg, surface_2) in [
            (
                "forge dark",
                "#e6eaf0",
                "#cd7f32",
                0.65,
                "#0b0e13",
                "#171d26",
            ),
            (
                "forge light",
                "#11161d",
                "#8c5a2b",
                0.72,
                "#f6f7f9",
                "#eef1f5",
            ),
            (
                "shovelsup dark",
                "#f1ede4",
                "#ff6a2b",
                0.64,
                "#14110e",
                "#27221b",
            ),
            (
                "shovelsup light",
                "#1b1f22",
                "#af4b04",
                0.75,
                "#f4f1ea",
                "#ebe7dd",
            ),
            (
                "kiln dark",
                "#e8ebf0",
                "#8ccf4d",
                0.48,
                "#0b0e13",
                "#1a222d",
            ),
            (
                "kiln light",
                "#12161d",
                "#3d7a1c",
                0.76,
                "#f6f7f9",
                "#eef1f5",
            ),
            (
                "cityloom dark",
                "#e8edf2",
                "#8ab4ff",
                0.54,
                "#0f1317",
                "#252d35",
            ),
            (
                "cityloom light",
                "#111827",
                "#1f5ee0",
                0.71,
                "#e2e7ec",
                "#f1f3f5",
            ),
        ] {
            let css = match theme.split(' ').next() {
                Some("kiln") => include_str!("../../../styles/brands/kiln.css"),
                Some("cityloom") => include_str!("../../../styles/brands/cityloom.css"),
                _ => crate::CSS,
            };
            // CityLoom writes its share into accent-2 itself; its own crate checks that line.
            let share_line = format!("--accent-2-share: {}%;", (share * 100.0_f64).round());
            assert!(
                theme.starts_with("cityloom") || css.contains(&share_line),
                "{theme}: {share_line}"
            );
            for colour in [text, accent, bg, surface_2] {
                assert!(css.contains(colour), "{theme}: {colour}");
            }
            let fill = over(accent, share, bg);
            let ratio = contrast(text, &fill);
            assert!(ratio >= 4.5, "{theme}: {ratio:.2}:1");
            let edge = contrast(&over(accent, share, &fill), surface_2);
            assert!(edge >= 3.0, "{theme}: edge {edge:.2}:1");
        }
    }

    #[test]
    fn fields_and_notices_are_readable_in_every_theme() {
        use crate::testing::{Feedback, assert_feedback_shows, over};
        for (token, value) in [
            ("field-line", "var(--muted)"),
            ("field-error", "var(--danger)"),
            (
                "notice-info-bg",
                "color-mix(in srgb, var(--blue) 14%, var(--surface))",
            ),
            (
                "notice-warning-bg",
                "color-mix(in srgb, var(--orange) 14%, var(--surface))",
            ),
            (
                "notice-error-bg",
                "color-mix(in srgb, var(--danger) 14%, var(--surface))",
            ),
        ] {
            assert!(
                crate::CSS.contains(&format!("--{token}: {value};")),
                "{token}"
            );
        }
        // theme, bg, surface, text, muted, danger, blue, orange
        for [theme, bg, surface, text, muted, danger, blue, orange] in [
            [
                "forge dark",
                "#0b0e13",
                "#11161d",
                "#e6eaf0",
                "#9aa5b5",
                "#ff5d5d",
                "#5aa2ff",
                "#ff8a3d",
            ],
            [
                "forge light",
                "#f6f7f9",
                "#ffffff",
                "#11161d",
                "#4f5b6b",
                "#c0272d",
                "#1d5fd0",
                "#c2410c",
            ],
            [
                "shovelsup dark",
                "#14110e",
                "#1d1914",
                "#f1ede4",
                "#a7a196",
                "#ff5d5d",
                "#5aa2ff",
                "#ff8a3d",
            ],
            [
                "shovelsup light",
                "#f4f1ea",
                "#ffffff",
                "#1b1f22",
                "#676b6e",
                "#c0272d",
                "#1d5fd0",
                "#c2410c",
            ],
        ] {
            let washes = [blue, orange, danger].map(|hue| over(hue, 0.14, surface));
            assert_feedback_shows(&Feedback {
                theme,
                grounds: &[bg, surface],
                hint: muted,
                field_line: muted,
                field_error: danger,
                danger,
                notices: &washes.each_ref().map(|wash| (text, wash.as_str())),
            });
        }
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
            ".site-header",
            ".brand",
            ".brand__mark",
            ".site-nav",
            ".lang-switch",
            ".loader",
            ".loader__art",
            ".form-field__label",
            ".form-field__control",
            ".form-field__hint",
            ".form-field__error",
            ".notice__body",
            ".notice__actions",
            ".notice--warning",
            ".notice--error",
            ".empty-state__heading",
            ".empty-state__actions",
            ".confirm",
            ".confirm__actions",
            ".data-table",
            ".data-table__num",
            ".tab-list",
            ".tab-list--vertical",
            ".tab-list__tab",
            ".tab-list__count",
            ".btn--outline",
            ".btn--quiet",
            ".btn--icon",
            ".choice-switch",
            ".choice-switch--pills",
            ".choice-switch__choice",
            ".fact-list",
            ".fact-list__item",
            ".fold",
            ".fold__summary",
            ".fold__arrow",
            ".fold__label",
            ".fold__aside",
            ".fold__body",
            ".event-list",
            ".event-list__item",
            ".event-list__date",
            ".status-tag",
            ".status-tag--accent",
            ".status-tag--good",
            ".status-tag--warning",
            ".status-tag--stopped",
            ".record-list",
            ".record",
            ".record__title",
            ".record__code",
            ".record__detail",
            ".record__aside",
            ".record__actions",
            ".record__more",
            ".menu-button",
            ".menu-button__panel",
            ".menu-button__panel--end",
            ".menu-button__item",
            ".copy-button",
            ".copy-button__outcome",
        ] {
            assert!(crate::CSS.contains(class), "{class}");
        }
    }

    #[test]
    fn the_stylesheet_sets_its_own_typography() {
        crate::testing::assert_sets_typography(crate::CSS);
    }

    #[test]
    fn the_fonts_stylesheet_serves_its_files_and_the_brand_uses_its_faces() {
        crate::testing::assert_fonts_resolve(crate::FONTS_CSS, crate::FONT_FILES, crate::CSS);
    }
}
