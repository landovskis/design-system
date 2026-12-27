//! A named strip of the actions on what the page shows: undo and redo, zoom in and out.

use leptos::prelude::*;

/// A group of buttons named by `label`, in a row, or stacked and joined with `vertical`. It is not one tab stop: Tab moves
/// through it. A button that is an icon and words puts the words in a `span.toolbar__label`, which a narrow screen (and
/// a vertical toolbar) keeps for a screen reader only. A toolbar that holds nothing to act on is not shown.
#[component]
pub fn Toolbar(
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] vertical: bool,
    children: Children,
) -> impl IntoView {
    let class = if vertical {
        "toolbar toolbar--vertical"
    } else {
        "toolbar"
    };
    view! {
        <div
            class=class
            role="toolbar"
            aria-label=move || label.get()
            aria-orientation=vertical.then_some("vertical")
        >
            {children()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    #[test]
    fn a_toolbar_is_named_and_says_when_it_is_vertical() {
        let row = html(|| view! { <Toolbar label="History">"x"</Toolbar> }.into_any());
        assert!(
            row.contains(r#"class="toolbar""#)
                && row.contains(r#"role="toolbar""#)
                && row.contains(r#"aria-label="History""#)
                && !row.contains("aria-orientation"),
            "{row}"
        );
        let stack =
            html(|| view! { <Toolbar label="Map view" vertical=true>"x"</Toolbar> }.into_any());
        assert!(
            stack.contains(r#"class="toolbar toolbar--vertical""#)
                && stack.contains(r#"aria-orientation="vertical""#),
            "{stack}"
        );
        for class in [".toolbar {", ".toolbar--vertical", ".toolbar__label"] {
            assert!(crate::CSS.contains(class), "{class}");
        }
    }
}
