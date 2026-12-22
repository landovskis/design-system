//! What is known about one thing: its facts, its history, and the parts folded away.

use leptos::prelude::*;

/// Labels and their values, side by side: a definition list holding [`FactItem`]s.
#[component]
pub fn FactList(children: Children) -> impl IntoView {
    view! { <dl class="fact-list">{children()}</dl> }
}

/// One label of a [`FactList`] and its value, the children.
#[component]
pub fn FactItem(#[prop(into)] label: Signal<String>, children: Children) -> impl IntoView {
    view! { <div class="fact-list__item"><dt>{move || label.get()}</dt><dd>{children()}</dd></div> }
}

/// A part of the page folded away under its `label`, a native `<details>`: the keyboard, find-in-page and a page without
/// scripts all work. `aside` says at the end of the line what is set inside, so that a closed one hides nothing that
/// matters. `open` is only how it starts; `on:toggle` tells when it changes.
#[component]
pub fn Fold(
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] aside: Option<Signal<String>>,
    #[prop(optional)] open: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <details class="fold" open=open>
            <summary class="fold__summary">
                <svg class="fold__arrow" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false">
                    <path d="M4.5 2.5 8 6l-3.5 3.5"></path>
                </svg>
                <span class="fold__label">{move || label.get()}</span>
                {aside.map(|aside| view! { " " <span class="fold__aside">{move || aside.get()}</span> })}
            </summary>
            <div class="fold__body">{children()}</div>
        </details>
    }
}

/// What happened, in order, along a line: an ordered list of [`EventItem`]s.
#[component]
pub fn EventList(children: Children) -> impl IntoView {
    // Safari drops the list role from a list drawn without markers.
    view! { <ol class="event-list" role="list">{children()}</ol> }
}

/// One event of an [`EventList`]: its `date` in the reader's words, `datetime` the same for machines (`2026-12-21`), and
/// what happened, the children.
#[component]
pub fn EventItem(
    #[prop(into)] date: Signal<String>,
    #[prop(optional, into)] datetime: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <li class="event-list__item">
            <time class="event-list__date" datetime=datetime>{move || date.get()}</time>
            <div>{children()}</div>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    #[test]
    fn facts_are_a_definition_list_in_order() {
        let h = html(|| {
            view! { <FactList><FactItem label="State">"In review"</FactItem><FactItem label="PR">"#412"</FactItem></FactList> }
                .into_any()
        });
        assert!(h.starts_with(r#"<dl class="fact-list">"#), "{h}");
        let at = |part: &str| h.find(part).unwrap_or_else(|| panic!("{part}: {h}"));
        let order = [
            at("<dt>State</dt>"),
            at("<dd>In review</dd>"),
            at("<dt>PR</dt>"),
            at("<dd>#412</dd>"),
        ];
        assert!(order.is_sorted(), "{h}");
    }

    #[test]
    fn a_fold_is_closed_unless_told_and_says_what_is_inside() {
        let fold = |open: bool| {
            html(move || {
                view! { <Fold label="Signals" aside="2 phases" open=open>"Body"</Fold> }.into_any()
            })
        };
        let (closed, open) = (fold(false), fold(true));
        assert!(
            closed.starts_with("<details") && !closed.contains(" open"),
            "{closed}"
        );
        assert!(open.contains(" open"), "{open}");
        let summary = closed.split("</summary>").next().unwrap();
        assert!(
            summary.contains("Signals")
                && summary.contains("2 phases")
                && !summary.contains("Body"),
            "{closed}"
        );
    }

    #[test]
    fn an_event_gives_its_date_to_people_and_machines() {
        let h = html(|| {
            view! { <EventList><EventItem date="21 December" datetime="2026-12-21">"Approved"</EventItem></EventList> }
                .into_any()
        });
        assert!(
            h.starts_with("<ol") && h.contains(r#"datetime="2026-12-21""#),
            "{h}"
        );
        assert!(
            h.contains(">21 December</time>") && h.contains("Approved"),
            "{h}"
        );
    }
}
