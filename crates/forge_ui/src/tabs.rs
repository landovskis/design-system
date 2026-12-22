//! Tabs: a list of tabs and the panels they show, and links that look the same but go to pages.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use crate::StatusTone;

/// A number after a tab's words: how many there are of what its panel lists.
#[derive(Clone)]
pub struct TabCount {
    /// Shown in the tab; empty shows nothing.
    pub value: Signal<String>,
    /// What a screen reader says for it ("3 checks failing").
    pub name: Signal<String>,
    pub tone: Signal<StatusTone>,
}

/// One tab of a [`TabList`]: its element id, unique on the page, its words, and an optional count after them.
#[derive(Clone)]
pub struct TabItem {
    pub id: String,
    pub label: Signal<String>,
    pub count: Option<TabCount>,
}

impl TabItem {
    pub fn new(id: impl Into<String>, label: impl Into<Signal<String>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            count: None,
        }
    }

    /// The tab with a count after its words. `name` is what a screen reader says for it, so it says of what.
    pub fn with_count(
        mut self,
        value: impl Into<Signal<String>>,
        name: impl Into<Signal<String>>,
        tone: impl Into<Signal<StatusTone>>,
    ) -> Self {
        self.count = Some(TabCount {
            value: value.into(),
            name: name.into(),
            tone: tone.into(),
        });
        self
    }
}

/// The tab a key moves to from tab `at` of `count`: the arrows along the list, wrapping at the ends, Home and End. `None`
/// for a key that is not the tabs'.
fn tab_move(key: &str, vertical: bool, at: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let (back, on) = if vertical {
        ("ArrowUp", "ArrowDown")
    } else {
        ("ArrowLeft", "ArrowRight")
    };
    match key {
        k if k == back => Some((at + count - 1) % count),
        k if k == on => Some((at + 1) % count),
        "Home" => Some(0),
        "End" => Some(count - 1),
        _ => None,
    }
}

fn count_view(TabCount { value, name, tone }: TabCount) -> impl IntoView {
    move || {
        (!value.with(|v| v.is_empty())).then(|| {
            view! {
                <span class=format!("tab-list__count {}", tone.get().class()) aria-hidden="true">{value.get()}</span>
                " "
                <span class="visually-hidden">{name.get()}</span>
            }
        })
    }
}

/// A list of tabs named by `label`, each with a [`TabPanel`] elsewhere on the page. `selected` is the id of the chosen
/// tab; a click or a key asks for another with `on_select`.
///
/// The list is one tab stop. The arrow keys (up and down when `vertical`), Home and End move the focus and choose at once,
/// so a panel should already be there to show, not fetched.
#[component]
pub fn TabList(
    #[prop(into)] label: Signal<String>,
    tabs: Vec<TabItem>,
    #[prop(into)] selected: Signal<String>,
    #[prop(into)] on_select: Callback<String>,
    #[prop(optional)] vertical: bool,
) -> impl IntoView {
    let ids: Vec<String> = tabs.iter().map(|tab| tab.id.clone()).collect();
    let at = {
        let ids = ids.clone();
        // With nothing chosen the first tab still takes the focus.
        Memo::new(move |_| selected.with(|s| ids.iter().position(|id| id == s)))
    };
    let on_key = move |e: KeyboardEvent| {
        if e.ctrl_key() || e.meta_key() || e.alt_key() || e.shift_key() {
            return;
        }
        let from = at.get_untracked().unwrap_or(0);
        let Some(to) = tab_move(&e.key(), vertical, from, ids.len()) else {
            return;
        };
        e.prevent_default();
        on_select.run(ids[to].clone());
        if let Some(tab) = document()
            .get_element_by_id(&ids[to])
            .and_then(|tab| tab.dyn_into::<leptos::web_sys::HtmlElement>().ok())
        {
            let _ = tab.focus();
        }
    };
    let tabs = tabs
        .into_iter()
        .enumerate()
        .map(|(n, TabItem { id, label, count })| {
            let panel = format!("{id}-panel");
            let target = id.clone();
            view! {
                <button
                    type="button"
                    role="tab"
                    class="tab-list__tab"
                    id=id
                    aria-controls=panel
                    aria-selected=move || (at.get() == Some(n)).to_string()
                    tabindex=move || if at.get().unwrap_or(0) == n { "0" } else { "-1" }
                    on:click=move |_| on_select.run(target.clone())
                >
                    <span>{move || label.get()}</span>
                    {count.map(count_view)}
                </button>
            }
        })
        .collect_view();
    view! {
        <div
            class=if vertical { "tab-list tab-list--vertical" } else { "tab-list" }
            role="tablist"
            aria-label=move || label.get()
            aria-orientation=vertical.then_some("vertical")
            on:keydown=on_key
        >
            {tabs}
        </div>
    }
}

/// What the tab with the id `tab` shows. It stays on the page, hidden, while another tab is chosen, so what is typed in it
/// is kept.
#[component]
pub fn TabPanel(
    #[prop(into)] tab: String,
    #[prop(into)] selected: Signal<String>,
    children: Children,
) -> impl IntoView {
    let id = format!("{tab}-panel");
    let labelled_by = tab.clone();
    view! {
        <div
            class="tab-panel"
            role="tabpanel"
            id=id
            aria-labelledby=labelled_by
            tabindex="0"
            hidden=move || selected.with(|s| *s != tab)
        >
            {children()}
        </div>
    }
}

/// Links that look like tabs, for views that are pages with addresses of their own: a `<nav>` named by `label`, holding
/// [`TabLink`]s. They are links to a screen reader and to the keyboard, not tabs.
#[component]
pub fn TabLinks(#[prop(into)] label: Signal<String>, children: Children) -> impl IntoView {
    view! { <nav class="tab-list" aria-label=move || label.get()>{children()}</nav> }
}

/// One link of [`TabLinks`]; `current` is the page being shown.
#[component]
pub fn TabLink(
    #[prop(into)] href: String,
    #[prop(optional, into)] current: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <a class="tab-list__tab" href=href aria-current=move || current.get().then_some("page")>
            {children()}
        </a>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    fn list(selected: &'static str) -> String {
        html(move || {
            let tabs = vec![TabItem::new("a", "Streets"), TabItem::new("b", "Checks")];
            view! { <TabList label="Notes" tabs=tabs selected=selected.to_string() on_select=|_| {}/> }.into_any()
        })
    }

    #[test]
    fn the_keys_move_along_the_list_and_wrap() {
        for (key, vertical, at, to) in [
            ("ArrowRight", false, 0, Some(1)),
            ("ArrowRight", false, 2, Some(0)),
            ("ArrowLeft", false, 0, Some(2)),
            ("ArrowDown", false, 0, None),
            ("ArrowDown", true, 2, Some(0)),
            ("ArrowUp", true, 0, Some(2)),
            ("ArrowRight", true, 0, None),
            ("Home", false, 2, Some(0)),
            ("End", true, 0, Some(2)),
            ("a", false, 0, None),
        ] {
            assert_eq!(tab_move(key, vertical, at, 3), to, "{key} from {at}");
        }
        assert_eq!(tab_move("Home", false, 0, 0), None);
    }

    #[test]
    fn only_the_chosen_tab_is_selected_and_in_the_tab_order() {
        let h = list("b");
        assert!(
            h.contains(r#"role="tablist""#) && h.contains(r#"aria-label="Notes""#),
            "{h}"
        );
        let (a, b) = h
            .split_once("</button>")
            .unwrap_or_else(|| panic!("two tabs: {h}"));
        for part in [
            r#"id="a""#,
            r#"aria-controls="a-panel""#,
            r#"aria-selected="false""#,
            r#"tabindex="-1""#,
        ] {
            assert!(a.contains(part), "{part}: {a}");
        }
        for part in [r#"id="b""#, r#"aria-selected="true""#, r#"tabindex="0""#] {
            assert!(b.contains(part), "{part}: {b}");
        }
        assert!(!h.contains("aria-orientation"), "{h}");
    }

    #[test]
    fn with_nothing_chosen_the_first_tab_still_takes_the_focus() {
        let h = list("");
        assert_eq!(h.matches(r#"aria-selected="false""#).count(), 2, "{h}");
        assert_eq!(h.matches(r#"tabindex="0""#).count(), 1, "{h}");
        assert!(h.find(r#"tabindex="0""#) < h.find("</button>"), "{h}");
    }

    #[test]
    fn a_tab_s_count_is_said_in_words_and_absent_while_empty() {
        let with = |value: &'static str| {
            html(move || {
                let tabs = vec![TabItem::new("a", "Checks").with_count(
                    value.to_string(),
                    "3 failing".to_string(),
                    StatusTone::Warning,
                )];
                view! { <TabList label="Notes" tabs=tabs selected="a" on_select=|_| {}/> }
                    .into_any()
            })
        };
        let h = with("3");
        assert!(
            h.contains(r#"class="tab-list__count status-tag status-tag--warning""#)
                && h.contains(r#"<span class="visually-hidden">3 failing</span>"#),
            "{h}"
        );
        let none = with("");
        assert!(
            !none.contains("count") && !none.contains("failing"),
            "{none}"
        );
    }

    #[test]
    fn a_panel_is_named_by_its_tab_and_hidden_until_chosen() {
        let panel = |selected: &'static str| {
            html(move || {
                view! { <TabPanel tab="a" selected=selected.to_string()>"Body"</TabPanel> }
                    .into_any()
            })
        };
        let shown = panel("a");
        for part in [
            r#"role="tabpanel""#,
            r#"id="a-panel""#,
            r#"aria-labelledby="a""#,
            "Body",
        ] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
        assert!(!shown.contains("hidden"), "{shown}");
        assert!(panel("b").contains("hidden"), "{}", panel("b"));
    }

    #[test]
    fn tab_links_are_a_named_nav_and_not_tabs() {
        let h = html(|| {
            view! { <TabLinks label="Status"><TabLink href="?s=open" current=true>"Open"</TabLink><TabLink href="?s=done">"Done"</TabLink></TabLinks> }
                .into_any()
        });
        assert!(
            h.starts_with("<nav") && h.contains(r#"aria-label="Status""#),
            "{h}"
        );
        assert_eq!(h.matches(r#"aria-current="page""#).count(), 1, "{h}");
        assert!(!h.contains("role="), "{h}");
    }
}
