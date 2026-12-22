//! A button that opens a small panel under it: settings, help, share, an account.

use leptos::children::ViewFnOnce;
use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, EventTarget, HtmlElement, Node};

use crate::ButtonKind;

/// The menu a [`MenuItem`] is in.
#[derive(Clone, Copy)]
struct MenuContext {
    open: RwSignal<bool>,
    button: NodeRef<html::Button>,
}

impl MenuContext {
    /// Closes the panel and puts the focus back on the button, since what had it is now hidden.
    fn close(self) {
        self.open.set(false);
        if let Some(button) = self.button.get_untracked() {
            let _ = button.focus();
        }
    }
}

/// A button named by `label` (after an optional `icon`) and the panel it opens, which holds anything: [`MenuItem`]s, a
/// form's controls, a few words. `id` is the button's id, unique on the page.
///
/// It closes on Escape, which puts the focus back on the button, on a press outside it, when the focus leaves it, and when
/// a [`MenuItem`] is chosen. It is a button and a group, not the ARIA `menu` role, which is only for lists of commands and
/// would hide a form's controls: Tab moves through what is in it. `open` lets the caller open or close it too.
/// `align_end` lines the panel up with the button's far edge, for a button at the end of a bar.
#[component]
pub fn MenuButton(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] icon: Option<ViewFnOnce>,
    #[prop(default = ButtonKind::Secondary)] kind: ButtonKind,
    #[prop(default = RwSignal::new(false))] open: RwSignal<bool>,
    #[prop(optional)] align_end: bool,
    children: Children,
) -> impl IntoView {
    let root = NodeRef::<html::Div>::new();
    let menu = MenuContext {
        open,
        button: NodeRef::new(),
    };
    let panel_id = format!("{id}-panel");
    let named_by = id.clone();
    let holds = move |target: Option<EventTarget>| {
        let node = target.and_then(|t| t.dyn_into::<Node>().ok());
        root.get_untracked()
            .is_some_and(|root| root.contains(node.as_ref()))
    };
    #[cfg(target_arch = "wasm32")]
    {
        let press = window_event_listener(ev::pointerdown, move |e| {
            if open.get_untracked() && !holds(e.target()) {
                open.set(false);
            }
        });
        on_cleanup(move || press.remove());
    }
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && open.get_untracked() {
            // Escape closes only this, not what the menu is in.
            e.stop_propagation();
            menu.close();
        }
    };
    let on_leave = move |e: ev::FocusEvent| {
        // With nothing named the focus went nowhere on the page (another window, a press on plain text).
        let to = e.related_target();
        if to.is_some() && !holds(to) {
            open.set(false);
        }
    };
    view! {
        <div class="menu-button" node_ref=root on:keydown=on_key on:focusout=on_leave>
            <button
                type="button"
                class=kind.class()
                id=id
                node_ref=menu.button
                aria-expanded=move || open.get().to_string()
                aria-controls=panel_id.clone()
                on:click=move |_| open.update(|open| *open = !*open)
            >
                {icon.map(|icon| icon.run())}
                <span>{move || label.get()}</span>
                <svg class="menu-button__arrow" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false">
                    <path d="M2.5 4.5 6 8l3.5-3.5"></path>
                </svg>
            </button>
            <div
                class=if align_end { "menu-button__panel menu-button__panel--end" } else { "menu-button__panel" }
                id=panel_id
                role="group"
                aria-labelledby=named_by
                // A press on plain text in the panel keeps the focus in it, so Escape still closes it.
                tabindex="-1"
                hidden=move || !open.get()
            >
                <Provider value=menu>{children()}</Provider>
            </div>
        </div>
    }
}

/// Makes the menus written as plain HTML on a page work, as [`MenuButton`] does by itself, for as long as the page is open.
/// Call it once, in the browser. A menu drawn later works too.
///
/// It takes the markup of [`MenuButton`] with `data-menu` on its root:
/// `div.menu-button[data-menu] > button[aria-expanded=false][aria-controls=x] + div#x.menu-button__panel[hidden][tabindex=-1]`.
pub fn bind_menus() {
    let open_menus = || {
        let found = document().query_selector_all(".menu-button[data-menu]");
        found
            .into_iter()
            .flat_map(|all| (0..all.length()).filter_map(move |i| all.item(i)))
            .filter_map(|menu| menu.dyn_into::<Element>().ok())
            .filter(|menu| {
                parts(menu).is_some_and(|(button, _)| {
                    button.get_attribute("aria-expanded").as_deref() == Some("true")
                })
            })
    };
    let close_unless_in = move |target: Option<EventTarget>| {
        let node = target.and_then(|t| t.dyn_into::<Node>().ok());
        for menu in open_menus().filter(|menu| !menu.contains(node.as_ref())) {
            show(&menu, false);
        }
    };
    let close_and_focus = |menu: &Element| {
        show(menu, false);
        if let Some((button, _)) = parts(menu) {
            let _ = button.focus();
        }
    };
    // Each stays for the life of the page.
    let _ = window_event_listener(ev::click, move |e| {
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let Some(menu) = target.closest(".menu-button[data-menu]").ok().flatten() else {
            return;
        };
        let Some((button, _)) = parts(&menu) else {
            return;
        };
        if button.contains(Some(&target)) {
            show(
                &menu,
                button.get_attribute("aria-expanded").as_deref() != Some("true"),
            );
        } else if target
            .closest(".menu-button__item")
            .ok()
            .flatten()
            .is_some()
        {
            close_and_focus(&menu);
        }
    });
    let _ = window_event_listener(ev::pointerdown, move |e| close_unless_in(e.target()));
    let _ = window_event_listener(ev::focusin, move |e| close_unless_in(e.target()));
    let _ = window_event_listener(ev::keydown, move |e| {
        if e.key() == "Escape"
            && let Some(menu) = open_menus().next()
        {
            // Escape closes only this, not what else the page closes with it.
            e.stop_immediate_propagation();
            close_and_focus(&menu);
        }
    });
}

/// The button and the panel of a menu written as plain HTML.
fn parts(menu: &Element) -> Option<(HtmlElement, HtmlElement)> {
    let button = menu
        .query_selector("button[aria-controls]")
        .ok()??
        .dyn_into::<HtmlElement>()
        .ok()?;
    let panel = document()
        .get_element_by_id(&button.get_attribute("aria-controls")?)?
        .dyn_into()
        .ok()?;
    Some((button, panel))
}

fn show(menu: &Element, open: bool) {
    if let Some((button, panel)) = parts(menu) {
        panel.set_hidden(!open);
        let _ = button.set_attribute("aria-expanded", if open { "true" } else { "false" });
    }
}

/// A full-width choice in a [`MenuButton`]'s panel: a link when `href` is given, else a button (give it `on:click`).
/// Choosing it closes the panel.
#[component]
pub fn MenuItem(#[prop(optional, into)] href: Option<String>, children: Children) -> impl IntoView {
    let menu = use_context::<MenuContext>();
    let close = move |_| {
        if let Some(menu) = menu {
            menu.close();
        }
    };
    match href {
        Some(href) => {
            view! { <a class="menu-button__item" href=href on:click=close>{children()}</a> }
                .into_any()
        }
        None => view! { <button type="button" class="menu-button__item" on:click=close>{children()}</button> }.into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    fn menu(open: bool) -> String {
        html(move || {
            view! {
                <MenuButton id="share" label="Share" open=RwSignal::new(open)>
                    <MenuItem href="/print">"Print"</MenuItem>
                    <MenuItem>"Export"</MenuItem>
                </MenuButton>
            }
            .into_any()
        })
    }

    #[test]
    fn a_menu_button_says_whether_its_panel_is_open() {
        let closed = menu(false);
        for part in [
            r#"id="share""#,
            r#"aria-expanded="false""#,
            r#"aria-controls="share-panel""#,
            r#"id="share-panel""#,
            r#"role="group""#,
            r#"aria-labelledby="share""#,
            r#"class="btn btn--secondary""#,
            "hidden",
        ] {
            assert!(closed.contains(part), "{part}: {closed}");
        }
        let open = menu(true);
        assert!(
            open.contains(r#"aria-expanded="true""#) && !open.contains(" hidden"),
            "{open}"
        );
    }

    #[test]
    fn a_menu_item_is_a_link_or_a_button() {
        let h = menu(true);
        assert!(
            h.contains(r#"href="/print""#)
                && h.matches(r#"class="menu-button__item""#).count() == 2,
            "{h}"
        );
        assert_eq!(h.matches("<button").count(), 2, "{h}");
        assert!(!h.contains(r#"role="menu"#), "{h}");
    }
}
