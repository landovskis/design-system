//! One choice of a few, all in sight: a joined switch (metres or feet, light or dark) or a row of pills (categories).

use leptos::prelude::*;

/// One of the choices of a [`ChoiceSwitch`]: the value `on_select` is told, and its words.
#[derive(Clone)]
pub struct Choice {
    pub value: String,
    pub label: Signal<String>,
    /// The language of the words when it is not the page's, as in a language switch.
    pub lang: Option<&'static str>,
}

impl Choice {
    pub fn new(value: impl Into<String>, label: impl Into<Signal<String>>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            lang: None,
        }
    }

    pub fn in_lang(mut self, lang: &'static str) -> Self {
        self.lang = Some(lang);
        self
    }
}

fn class(pills: bool) -> &'static str {
    if pills {
        "choice-switch choice-switch--pills"
    } else {
        "choice-switch"
    }
}

/// A group of buttons named by `label`, one of them pressed: `selected` is its value, and a click asks for another with
/// `on_select`. What is chosen takes effect at once, so it is not for a form that is sent later. Joined, for two or three
/// short words; with `pills`, apart and wrapping, for more.
#[component]
pub fn ChoiceSwitch(
    #[prop(into)] label: Signal<String>,
    choices: Vec<Choice>,
    #[prop(into)] selected: Signal<String>,
    #[prop(into)] on_select: Callback<String>,
    #[prop(optional)] pills: bool,
) -> impl IntoView {
    let choices = choices
        .into_iter()
        .map(|Choice { value, label, lang }| {
            let this = value.clone();
            view! {
                <button
                    type="button"
                    class="choice-switch__choice"
                    lang=lang
                    aria-pressed=move || selected.with(|s| *s == this).to_string()
                    on:click=move |_| on_select.run(value.clone())
                >
                    {move || label.get()}
                </button>
            }
        })
        .collect_view();
    view! { <div class=class(pills) role="group" aria-label=move || label.get()>{choices}</div> }
}

/// The same switch, or pills, made of links, for choices that are addresses (a sort order, a category): a group named by
/// `label`, holding [`ChoiceLink`]s.
#[component]
pub fn ChoiceLinks(
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] pills: bool,
    children: Children,
) -> impl IntoView {
    view! { <div class=class(pills) role="group" aria-label=move || label.get()>{children()}</div> }
}

/// One link of [`ChoiceLinks`]; `current` is the one in force.
#[component]
pub fn ChoiceLink(
    #[prop(into)] href: String,
    #[prop(optional, into)] current: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <a class="choice-switch__choice" href=href aria-current=move || current.get().then_some("true")>
            {children()}
        </a>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    #[test]
    fn a_switch_is_a_named_group_with_one_button_pressed() {
        let h = html(|| {
            let choices = vec![
                Choice::new("en", "English".to_string()),
                Choice::new("fr", "Français".to_string()).in_lang("fr"),
            ];
            view! { <ChoiceSwitch label="Language" choices=choices selected="fr" on_select=|_| {}/> }.into_any()
        });
        assert!(
            h.contains(r#"class="choice-switch""#)
                && h.contains(r#"role="group""#)
                && h.contains(r#"aria-label="Language""#),
            "{h}"
        );
        let (en, fr) = h.split_once("</button>").expect("two buttons");
        assert!(
            en.contains(r#"aria-pressed="false""#) && !en.contains("lang="),
            "{en}"
        );
        assert!(
            fr.contains(r#"aria-pressed="true""#) && fr.contains(r#"lang="fr""#),
            "{fr}"
        );
    }

    #[test]
    fn choice_links_say_which_is_in_force_and_can_be_pills() {
        let h = html(|| {
            view! {
                <ChoiceLinks label="Category" pills=true>
                    <ChoiceLink href="?c=" current=true>"All"</ChoiceLink>
                    <ChoiceLink href="?c=a">"Housing"</ChoiceLink>
                </ChoiceLinks>
            }
            .into_any()
        });
        assert!(
            h.contains(r#"class="choice-switch choice-switch--pills""#),
            "{h}"
        );
        assert_eq!(h.matches(r#"aria-current="true""#).count(), 1, "{h}");
    }
}
