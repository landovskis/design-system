//! What a list of things is made of: a row for each, and the tag that says how it stands.

use leptos::children::ViewFnOnce;
use leptodon::badge::Badge;
use leptos::prelude::*;

/// What a [`StatusTag`] or a tab's count says at a glance. The words always say it too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusTone {
    /// Nothing to notice: a kind, a language, a plain state.
    #[default]
    Neutral,
    /// Stands out without being good or bad: new, in force, chosen.
    Accent,
    /// Works, passed, approved.
    Good,
    /// Waits for someone, or needs a look.
    Warning,
    /// Failed, refused, stopped.
    Stopped,
}

impl StatusTone {
    pub(crate) fn class(self) -> &'static str {
        match self {
            Self::Neutral => "status-tag",
            Self::Accent => "status-tag status-tag--accent",
            Self::Good => "status-tag status-tag--good",
            Self::Warning => "status-tag status-tag--warning",
            Self::Stopped => "status-tag status-tag--stopped",
        }
    }
}

/// A word or two on how something stands. The colour only repeats what the words say.
#[component]
pub fn StatusTag(
    #[prop(optional, into)] tone: Signal<StatusTone>,
    children: Children,
) -> impl IntoView {
    let class = MaybeProp::derive(move || Some(tone.get().class().to_string()));
    view! { <Badge class=class>{children()}</Badge> }
}

/// A list of [`Record`]s. Name it with `attr:aria-label` or `attr:aria-labelledby` where no heading does.
#[component]
pub fn RecordList(children: Children) -> impl IntoView {
    // Safari drops the list role from a list drawn without markers.
    view! { <ul class="record-list" role="list">{children()}</ul> }
}

/// One thing of a [`RecordList`]: its `title`, a link when `href` is given, after an optional `code` (an issue's key, a
/// reference number); a line of `detail` under it; an `aside` (a [`StatusTag`], a date); and its `actions`. The children
/// take the full width under them, such as the question asked before it is deleted. On a narrow screen the aside and the
/// actions go under the title.
#[component]
pub fn Record(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] code: Option<Signal<String>>,
    #[prop(optional, into)] detail: Option<ViewFnOnce>,
    #[prop(optional, into)] aside: Option<ViewFnOnce>,
    #[prop(optional, into)] actions: Option<ViewFnOnce>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let name = view! {
        {code.map(|code| view! { <span class="record__code">{move || code.get()}</span> " " })}
        <span>{move || title.get()}</span>
    };
    let name = match href {
        Some(href) => view! { <a class="record__title" href=href>{name}</a> }.into_any(),
        None => view! { <span class="record__title">{name}</span> }.into_any(),
    };
    view! {
        <li class="record">
            <div class="record__main">
                {name}
                {detail.map(|detail| view! { <div class="record__detail">{detail.run()}</div> })}
            </div>
            {aside.map(|aside| view! { <div class="record__aside">{aside.run()}</div> })}
            {actions.map(|actions| view! { <div class="record__actions">{actions.run()}</div> })}
            {children.map(|children| view! { <div class="record__more">{children()}</div> })}
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    #[test]
    fn a_status_tag_carries_its_tone_and_its_words() {
        let h = html(|| {
            view! { <StatusTag>"EN"</StatusTag><StatusTag tone=StatusTone::Stopped>"Failed"</StatusTag> }.into_any()
        });
        assert!(
            crate::testing::has_class(&h, "status-tag")
                && crate::testing::has_class(&h, "status-tag status-tag--stopped")
                && h.contains(">EN<")
                && h.contains(">Failed<"),
            "{h}"
        );
    }

    #[test]
    fn a_record_is_a_list_item_with_only_the_parts_it_is_given() {
        let h =
            html(|| view! { <RecordList><Record title="Main Street"/></RecordList> }.into_any());
        assert!(
            h.starts_with(r#"<ul role="list" class="record-list"><li class="record">"#),
            "{h}"
        );
        assert!(
            h.contains(r#"<span class="record__title">"#) && h.contains("Main Street"),
            "{h}"
        );
        for part in ["<a", "code", "detail", "aside", "actions", "more"] {
            assert!(!h.contains(part), "{part}: {h}");
        }
    }

    #[test]
    fn a_record_s_parts_come_in_reading_order() {
        let h = html(|| {
            view! {
                <Record
                    title="Share links"
                    href="/i/106"
                    code="CLM-106"
                    detail=|| "Changed yesterday"
                    aside=|| view! { <StatusTag>"Open"</StatusTag> }
                    actions=|| "Rename"
                >
                    "Delete it?"
                </Record>
            }
            .into_any()
        });
        let at = |part: &str| h.find(part).unwrap_or_else(|| panic!("{part}: {h}"));
        let order = [
            at(r#"href="/i/106""#),
            at("CLM-106"),
            at("Share links"),
            at("Changed yesterday"),
            at("Open"),
            at("Rename"),
            at("Delete it?"),
        ];
        assert!(order.is_sorted(), "{h}");
    }
}
