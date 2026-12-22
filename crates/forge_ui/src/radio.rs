//! One choice of a few that need explaining, or that wait for a form or a confirmation: radio buttons. For two or three
//! words whose choice takes effect at once, see [`ChoiceSwitch`](crate::ChoiceSwitch).

use std::hash::Hash;
use std::sync::Arc;

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};

/// One option of a [`RadioGroup`], as it is drawn.
pub struct RadioOption {
    pub label: Signal<String>,
    /// The id of its button.
    pub id: Option<String>,
    /// Drawn before the words: an icon or a swatch, hidden from a screen reader by the caller.
    pub glyph: Option<AnyView>,
    /// A line under the label, inside the button.
    pub help: Option<Signal<String>>,
    /// The id and the words of a line after the button, which the button is described by: why it cannot be chosen.
    pub note: Option<(String, Signal<String>)>,
    /// Whether it can be chosen. One that cannot still takes a click's focus, so its note is read out.
    pub enabled: bool,
}

impl RadioOption {
    /// An option that is its label alone and can be chosen.
    pub fn new(label: impl Into<Signal<String>>) -> Self {
        Self {
            label: label.into(),
            id: None,
            glyph: None,
            help: None,
            note: None,
            enabled: true,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn with_glyph(mut self, glyph: impl IntoAny) -> Self {
        self.glyph = Some(glyph.into_any());
        self
    }

    pub fn with_help(mut self, help: impl Into<Signal<String>>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// `id` must be unique on the page.
    pub fn with_note(mut self, id: impl Into<String>, note: impl Into<Signal<String>>) -> Self {
        self.note = Some((id.into(), note.into()));
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Which option a key pressed on the one at `focused` moves the focus and the choice to, by the WAI-ARIA radio group
/// pattern: down and right the next, up and left the previous (both wrap), Home the first, End the last. `enabled` says
/// which can be chosen; the others are passed over.
fn radio_move(key: &str, enabled: &[bool], focused: usize) -> Option<usize> {
    let open = |&i: &usize| enabled[i];
    let count = enabled.len();
    match key {
        "ArrowDown" | "ArrowRight" => (1..=count).map(|n| (focused + n) % count).find(open),
        "ArrowUp" | "ArrowLeft" => (1..=count)
            .map(|n| (focused + count - n) % count)
            .find(open),
        "Home" => (0..count).find(open),
        "End" => (0..count).rev().find(open),
        _ => None,
    }
}

/// The option a key pressed in a group moves to, if it is a key that moves.
fn moved_to(e: &KeyboardEvent) -> Option<HtmlElement> {
    let ours =
        !(e.ctrl_key() || e.meta_key() || e.alt_key() || e.is_composing() || e.default_prevented());
    let focused = e.target()?.dyn_into::<Element>().ok()?;
    let focused = focused.closest("[role=radio]").ok()??;
    let group = focused.closest("[role=radiogroup]").ok()??;
    let all = group.query_selector_all("[role=radio]").ok()?;
    let radios: Vec<HtmlElement> = (0..all.length())
        .filter_map(|i| all.item(i)?.dyn_into().ok())
        .collect();
    let enabled: Vec<bool> = radios
        .iter()
        .map(|r| r.get_attribute("aria-disabled").as_deref() != Some("true"))
        .collect();
    let at = radios.iter().position(|r| **r == focused)?;
    let to = ours.then(|| radio_move(&e.key(), &enabled, at))??;
    radios.into_iter().nth(to)
}

fn option_view(
    option: RadioOption,
    checked: Signal<bool>,
    tab_stop: Signal<bool>,
    pick: Callback<()>,
) -> impl IntoView {
    let RadioOption {
        label,
        id,
        glyph,
        help,
        note,
        enabled,
    } = option;
    let described_by = note.as_ref().map(|(id, _)| id.clone());
    view! {
        <div class="radio-group__item">
            <button
                type="button"
                role="radio"
                class="radio-group__option"
                id=id
                aria-checked=move || checked.get().to_string()
                aria-disabled=(!enabled).then_some("true")
                aria-describedby=described_by
                tabindex=move || if tab_stop.get() { "0" } else { "-1" }
                on:click=move |_| {
                    if enabled && !checked.get_untracked() {
                        pick.run(());
                    }
                }
            >
                {glyph}
                <span class="radio-group__words">
                    <span class="radio-group__label">{move || label.get()}</span>
                    {help.map(|help| view! { " " <span class="radio-group__help">{move || help.get()}</span> })}
                </span>
                <svg class="radio-group__tick" viewBox="0 0 14 14" width="14" height="14" aria-hidden="true" focusable="false">
                    <path d="M2.5 7.5 5.5 10.5 11.5 3.5"></path>
                </svg>
            </button>
            {note.map(|(id, note)| view! { <p class="radio-group__note" id=id>{move || note.get()}</p> })}
        </div>
    }
}

/// Radio buttons, one of them chosen or none yet. `options` are values of yours; `draw` says how each looks, and a click
/// or a key asks for another with `on_select`. Name the group with `label`, or with `labelled_by`, the id of a heading.
/// `compact` draws a plain list, for a panel with many groups; otherwise each option is in a box.
///
/// The group is one tab stop: the chosen option, or the first. The arrow keys, Home and End move the focus and choose at
/// once. An option that cannot be chosen stays in sight and is passed over by the keys.
#[component]
pub fn RadioGroup<K, D>(
    #[prop(into)] options: Signal<Vec<K>>,
    #[prop(into)] selected: Signal<Option<K>>,
    draw: D,
    #[prop(into)] on_select: Callback<K>,
    #[prop(optional, into)] label: Option<Signal<String>>,
    #[prop(optional, into)] labelled_by: Option<String>,
    #[prop(optional, into)] described_by: Option<String>,
    #[prop(optional)] compact: bool,
) -> impl IntoView
where
    K: Clone + Eq + Hash + Send + Sync + 'static,
    D: Fn(K) -> RadioOption + Send + Sync + 'static,
{
    let options = Memo::new(move |_| options.get());
    // Where the chosen one is among the options; none when it is not one of them.
    let at = Memo::new(move |_| {
        let chosen = selected.get()?;
        options.with(|all| all.iter().position(|k| *k == chosen))
    });
    let draw = Arc::new(draw);
    let row = move |key: K| {
        let index = {
            let key = key.clone();
            Memo::new(move |_| options.with(|all| all.iter().position(|k| *k == key)))
        };
        let checked = Signal::derive(move || index.get().is_some() && at.get() == index.get());
        let tab_stop = Signal::derive(move || index.get() == Some(at.get().unwrap_or(0)));
        let pick = {
            let key = key.clone();
            Callback::new(move |()| on_select.run(key.clone()))
        };
        option_view(draw(key), checked, tab_stop, pick)
    };
    let on_key = move |e: KeyboardEvent| {
        if let Some(to) = moved_to(&e) {
            e.prevent_default();
            let _ = to.focus();
            to.click();
        }
    };
    view! {
        <div
            class=if compact { "radio-group radio-group--compact" } else { "radio-group" }
            role="radiogroup"
            aria-label=move || label.map(|l| l.get())
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=on_key
        >
            <For each=move || options.get() key=|k| k.clone() children=row/>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    fn group(selected: Option<&'static str>) -> String {
        html(move || {
            let draw = |k: &'static str| match k {
                "b" => RadioOption::new("Beta".to_string())
                    .with_help("The second".to_string())
                    .with_note("b-note", "Not on this street".to_string())
                    .enabled(false),
                k => RadioOption::new(k.to_string()).with_id(k),
            };
            view! {
                <RadioGroup
                    options=Signal::derive(|| vec!["a", "b", "c"])
                    selected=Signal::derive(move || selected)
                    draw=draw
                    on_select=|_| {}
                    label="Letters"
                />
            }
            .into_any()
        })
    }

    /// The start tag of each button.
    fn buttons(h: &str) -> Vec<&str> {
        h.split("<button")
            .skip(1)
            .map(|b| b.split('>').next().unwrap())
            .collect()
    }

    #[test]
    fn a_group_is_named_and_has_one_option_checked_and_one_tab_stop() {
        let h = group(Some("c"));
        assert!(
            h.contains(r#"role="radiogroup""#) && h.contains(r#"aria-label="Letters""#),
            "{h}"
        );
        let all = buttons(&h);
        assert_eq!(all.len(), 3, "{h}");
        for (n, b) in all.iter().enumerate() {
            let chosen = n == 2;
            assert!(b.contains(r#"role="radio""#), "{b}");
            assert!(b.contains(&format!(r#"aria-checked="{chosen}""#)), "{b}");
            assert_eq!(b.contains(r#"tabindex="0""#), chosen, "{b}");
        }
    }

    #[test]
    fn with_none_or_an_unknown_one_chosen_the_first_is_the_tab_stop() {
        for h in [group(None), group(Some("z"))] {
            let all = buttons(&h);
            assert!(!h.contains(r#"aria-checked="true""#), "{h}");
            assert!(all[0].contains(r#"tabindex="0""#), "{h}");
            assert_eq!(h.matches(r#"tabindex="0""#).count(), 1, "{h}");
        }
    }

    #[test]
    fn an_option_that_cannot_be_chosen_says_so_and_why() {
        let h = group(None);
        let all = buttons(&h);
        assert!(
            all[1].contains(r#"aria-disabled="true""#)
                && all[1].contains(r#"aria-describedby="b-note""#),
            "{h}"
        );
        assert_eq!(h.matches("aria-disabled").count(), 1, "{h}");
        assert!(
            h.contains(r#"id="b-note""#) && h.contains("Not on this street"),
            "{h}"
        );
        assert!(h.contains("The second"), "{h}");
    }

    #[test]
    fn the_keys_move_wrap_and_pass_over_what_cannot_be_chosen() {
        let all = [true, false, true, true];
        for (key, from, to) in [
            ("ArrowDown", 0, Some(2)),
            ("ArrowRight", 3, Some(0)),
            ("ArrowUp", 2, Some(0)),
            ("ArrowLeft", 0, Some(3)),
            ("ArrowDown", 1, Some(2)),
            ("Home", 3, Some(0)),
            ("End", 0, Some(3)),
            ("Tab", 0, None),
            ("a", 0, None),
        ] {
            assert_eq!(radio_move(key, &all, from), to, "{key} from {from}");
        }
        assert_eq!(radio_move("End", &[true, true, false], 0), Some(1));
        assert_eq!(radio_move("ArrowDown", &[false, false], 0), None);
        assert_eq!(radio_move("ArrowDown", &[true], 0), Some(0));
    }
}
