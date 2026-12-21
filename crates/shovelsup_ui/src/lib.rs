//! ShovelsUp's components: the civic-record cards, status indicators, chips and toggles of
//! `styles/brands/shovelsup.css` (`brands/shovelsup/DESIGN.md`). It re-exports `forge_ui`. No wording lives here.
//! The landing page places `.permit-card` and `.decision-card` absolutely in its hero; elsewhere reset `position`.

use leptos::prelude::*;

pub use forge_ui::*;

/// `styles/brands/shovelsup.css`: ShovelsUp's tokens and its reusable component rules.
pub const BRAND_CSS: &str = include_str!("../../../styles/brands/shovelsup.css");

/// `styles/fonts/shovelsup.css`: the `@font-face` rules of this brand's typefaces (Latin subset, French included). Load it
/// before the stylesheet, and serve [`BRAND_FONT_FILES`] beside it, since its `url()`s are relative.
pub const BRAND_FONTS_CSS: &str = include_str!("../../../styles/fonts/shovelsup.css");

/// The font files [`BRAND_FONTS_CSS`] names: each file name with its woff2 bytes (SIL OFL 1.1, `styles/fonts/licenses/`).
pub const BRAND_FONT_FILES: &[(&str, &[u8])] = &[
    (
        "public-sans.woff2",
        include_bytes!("../../../styles/fonts/public-sans.woff2"),
    ),
    (
        "archivo.woff2",
        include_bytes!("../../../styles/fonts/archivo.woff2"),
    ),
];

/// A council decision's status. Written as text by the caller; the dot and colour only support it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Approved,
    Proposed,
    Deferred,
    Referred,
    Rejected,
}

impl Status {
    /// The modifier class, as in `results_fragment.html`.
    pub fn class(self) -> &'static str {
        match self {
            Self::Approved => "status-indicator status-indicator--approved",
            Self::Proposed => "status-indicator status-indicator--proposed",
            Self::Deferred => "status-indicator status-indicator--deferred",
            Self::Referred => "status-indicator status-indicator--referred",
            Self::Rejected => "status-indicator status-indicator--rejected",
        }
    }
}

/// A status written as text, with a colour cue.
#[component]
pub fn StatusIndicator(status: Status, children: Children) -> impl IntoView {
    view! { <span class=status.class()>{children()}</span> }
}

/// One labelled fact of a [`PermitCard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

/// How far a permit is along its timeline: `done` steps filled, one `active`, the rest empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub steps: usize,
}

/// The Record card: topline (category and status), number, title, facts and an optional timeline.
#[component]
pub fn PermitCard(
    category: Signal<String>,
    status: Signal<String>,
    number: Signal<String>,
    title: Signal<String>,
    #[prop(optional)] facts: Vec<Fact>,
    #[prop(optional)] progress: Option<Progress>,
) -> impl IntoView {
    let facts = (!facts.is_empty()).then(|| {
        view! {
            <div class="permit-meta">
                {facts.into_iter().map(|f| view! { <div><span>{f.label}</span><strong>{f.value}</strong></div> }).collect_view()}
            </div>
        }
    });
    let timeline = progress.map(|p| {
        let steps = (0..p.steps)
            .map(|i| {
                let class = if i < p.done {
                    "done"
                } else if i == p.done {
                    "active"
                } else {
                    ""
                };
                view! { <span class=class></span> }
            })
            .collect_view();
        view! { <div class="permit-timeline" aria-hidden="true">{steps}</div> }
    });
    view! {
        <article class="permit-card">
            <div class="permit-card-topline">
                <span>{move || category.get()}</span>
                <span class="status-dot">{move || status.get()}</span>
            </div>
            <p class="permit-number">{move || number.get()}</p>
            <h2>{move || title.get()}</h2>
            {facts}
            {timeline}
        </article>
    }
}

/// The Decision card: a council decision as a compact callout, with its mark.
#[component]
pub fn DecisionCard(label: Signal<String>, value: Signal<String>) -> impl IntoView {
    view! {
        <div class="decision-card">
            <span class="decision-icon" aria-hidden="true">"✓"</span>
            <p><span>{move || label.get()}</span><strong>{move || value.get()}</strong></p>
        </div>
    }
}

/// A row of category chips.
#[component]
pub fn CategoryChips(label: Signal<String>, children: Children) -> impl IntoView {
    view! { <div class="category-chip-row" role="group" aria-label=move || label.get()>{children()}</div> }
}

/// A category chip, a link; `selected` is also `aria-current`.
#[component]
pub fn CategoryChip(
    #[prop(into)] href: String,
    #[prop(optional)] selected: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <a
            href=href
            class=if selected { "category-chip category-chip-selected" } else { "category-chip" }
            aria-current=selected.then_some("true")
        >
            {children()}
        </a>
    }
}

/// A row of sort toggles.
#[component]
pub fn SortToggles(label: Signal<String>, children: Children) -> impl IntoView {
    view! { <div class="sort-toggle-row" role="group" aria-label=move || label.get()>{children()}</div> }
}

/// One sort toggle, a link.
#[component]
pub fn SortToggle(
    #[prop(into)] href: String,
    #[prop(optional)] selected: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <a
            href=href
            class=if selected { "sort-toggle sort-toggle-selected" } else { "sort-toggle" }
            aria-current=selected.then_some("true")
        >
            {children()}
        </a>
    }
}

/// The badge of a project's type.
#[component]
pub fn ProjectTypeBadge(children: Children) -> impl IntoView {
    view! { <span class="project-type-badge">{children()}</span> }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forge_ui::testing::html;

    #[test]
    fn a_status_takes_its_modifier_class() {
        for (s, m) in [
            (Status::Approved, "approved"),
            (Status::Deferred, "deferred"),
            (Status::Rejected, "rejected"),
        ] {
            let h = html(move || {
                view! { <StatusIndicator status=s>"text"</StatusIndicator> }.into_any()
            });
            assert!(h.contains(&format!("status-indicator--{m}")), "{h}");
        }
    }

    #[test]
    fn a_permit_card_has_its_regions_in_order() {
        let h = html(|| {
            view! {
                <PermitCard
                    category="Building permit".into()
                    status="Approved".into()
                    number="3003456789".into()
                    title="1234 Rue Sherbrooke O.".into()
                    facts=vec![Fact { label: "Borough".into(), value: "Ville-Marie".into() }]
                    progress=Progress { done: 2, steps: 4 }
                />
            }
            .into_any()
        });
        let at = |s: &str| h.find(s).unwrap_or_else(|| panic!("{s} in {h}"));
        assert!(
            at("permit-card-topline") < at("permit-number")
                && at("permit-number") < at("<h2")
                && at("<h2") < at("permit-meta")
                && at("permit-meta") < at("permit-timeline"),
            "{h}"
        );
    }

    #[test]
    fn the_timeline_fills_done_steps_then_one_active() {
        let h = html(|| {
            view! { <PermitCard category="c".into() status="s".into() number="n".into() title="t".into() progress=Progress { done: 2, steps: 4 }/> }.into_any()
        });
        assert_eq!(h.matches(r#"class="done""#).count(), 2, "{h}");
        assert_eq!(h.matches(r#"class="active""#).count(), 1, "{h}");
    }

    #[test]
    fn a_card_without_facts_or_progress_leaves_those_regions_out() {
        let h = html(|| {
            view! { <PermitCard category="c".into() status="s".into() number="n".into() title="t".into()/> }.into_any()
        });
        assert!(
            !h.contains("permit-meta") && !h.contains("permit-timeline"),
            "{h}"
        );
    }

    #[test]
    fn a_decision_card_hides_its_mark_from_a_screen_reader() {
        let h = html(|| {
            view! { <DecisionCard label="Decision".into() value="Approved".into()/> }.into_any()
        });
        assert!(
            h.contains(r#"class="decision-icon" aria-hidden="true""#)
                && h.contains("<strong>Approved</strong>"),
            "{h}"
        );
    }

    #[test]
    fn the_selected_chip_and_toggle_are_current() {
        let chip = html(|| {
            view! { <CategoryChip href="/a" selected=true>"All"</CategoryChip> }.into_any()
        });
        assert!(
            chip.contains("category-chip-selected") && chip.contains(r#"aria-current="true""#),
            "{chip}"
        );
        let other = html(|| view! { <SortToggle href="/b">"Date"</SortToggle> }.into_any());
        assert!(
            !other.contains("aria-current") && !other.contains("selected"),
            "{other}"
        );
    }

    #[test]
    fn the_stylesheet_holds_the_components_classes() {
        for c in [
            ".permit-card",
            ".decision-card",
            ".status-indicator--approved",
            ".category-chip",
            ".sort-toggle",
            ".project-type-badge",
        ] {
            assert!(BRAND_CSS.contains(c), "{c}");
        }
    }

    #[test]
    fn the_header_is_the_shared_site_header_restyled_by_tokens() {
        for token in [
            "--nav-font: var(--font-sans);",
            "--nav-current-edge: var(--accent);",
        ] {
            assert!(BRAND_CSS.contains(token), "{token}");
        }
    }

    #[test]
    fn the_stylesheet_sets_its_own_typography() {
        forge_ui::testing::assert_sets_typography(BRAND_CSS);
    }

    #[test]
    fn the_fonts_stylesheet_serves_its_files_and_the_brand_uses_its_faces() {
        forge_ui::testing::assert_fonts_resolve(BRAND_FONTS_CSS, BRAND_FONT_FILES, BRAND_CSS);
    }

    #[test]
    fn the_loader_is_the_shared_one_drawn_by_tokens_and_shows_in_both_themes() {
        use forge_ui::testing::{Loader, assert_loader_is_whole, assert_loader_shows};
        assert_loader_is_whole(BRAND_CSS, "shovelsup");
        assert!(!BRAND_CSS.contains(".loader"));
        assert_loader_shows(&[
            Loader {
                theme: "shovelsup dark",
                fills: &["#a7a196", "#f1ede4", "#ff6a2b"],
                accent_2: None,
                grounds: &["#14110e", "#1d1914", "#27221b"],
            },
            Loader {
                theme: "shovelsup light",
                fills: &["#676b6e", "#1b1f22", "#af4b04"],
                accent_2: None,
                grounds: &["#f4f1ea", "#ffffff", "#ebe7dd"],
            },
        ]);
    }
}
