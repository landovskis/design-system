//! A button that puts text on the clipboard.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::ButtonKind;

/// How long the outcome stays beside the button.
const SHOWN: Duration = Duration::from_secs(4);

/// Puts `text` on the clipboard; whether the browser took it. A page not served over HTTPS (or from localhost) has no
/// clipboard, and calling it there would throw.
async fn copy(text: &str) -> bool {
    let window = window();
    if !window.is_secure_context() {
        return false;
    }
    let taken = window.navigator().clipboard().write_text(text);
    wasm_bindgen_futures::JsFuture::from(taken).await.is_ok()
}

/// A button that copies `text`, as it is when pressed, and says beside it for a few seconds that it did (`copied`) or could
/// not (`failed`, which should say what to do instead, such as selecting the text). The words are also read out.
///
/// Where a page has several, `name` tells them apart to a screen reader ("Copy link to Main Street"); it starts with the
/// visible `label`.
#[component]
pub fn CopyButton(
    #[prop(into)] text: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(into)] copied: Signal<String>,
    #[prop(into)] failed: Signal<String>,
    #[prop(optional, into)] name: Option<Signal<String>>,
    #[prop(default = ButtonKind::Secondary)] kind: ButtonKind,
) -> impl IntoView {
    let outcome = RwSignal::new(None::<bool>);
    // Which press the outcome is of: an earlier press's timer leaves a later one's words alone.
    let press = StoredValue::new(0_u32);
    let on_click = move |_| {
        let text = text.get_untracked();
        press.update_value(|n| *n += 1);
        let this = press.get_value();
        // Emptied first, so that the same words are read out again.
        outcome.set(None);
        spawn_local(async move {
            let took = copy(&text).await;
            // The button may be gone, or pressed again, by the time the browser answers.
            if press.try_get_value() != Some(this) {
                return;
            }
            let _ = outcome.try_set(Some(took));
            set_timeout(
                move || {
                    if press.try_get_value() == Some(this) {
                        let _ = outcome.try_set(None);
                    }
                },
                SHOWN,
            );
        });
    };
    view! {
        <span class="copy-button">
            <button type="button" class=kind.class() aria-label=move || name.map(|n| n.get()) on:click=on_click>
                {move || label.get()}
            </button>
            <span class="copy-button__outcome" role="status">
                {move || outcome.get().map(|took| if took { copied.get() } else { failed.get() })}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    #[test]
    fn a_copy_button_keeps_an_empty_status_beside_it() {
        let h = html(|| {
            view! { <CopyButton text="https://x" label="Copy link" copied="Copied" failed="Select the link"/> }.into_any()
        });
        assert!(
            h.contains(">Copy link") && h.contains(r#"role="status""#),
            "{h}"
        );
        assert!(
            !h.contains("Copied") && !h.contains("Select the link"),
            "{h}"
        );
        assert!(!h.contains("aria-label") && !h.contains("https://x"), "{h}");
    }

    #[test]
    fn a_copy_button_can_be_named_apart_from_others() {
        let h = html(|| {
            view! { <CopyButton text="x" label="Copy" copied="" failed="" name="Copy link to Main Street"/> }.into_any()
        });
        assert!(
            h.contains(r#"aria-label="Copy link to Main Street""#),
            "{h}"
        );
    }
}
