---
name: CityLoom
description: Who CityLoom is for, what it does and how it should sound. Read with brands/cityloom/DESIGN.md before designing or writing a CityLoom surface.
---

> **Product brief, first draft.** Drafted from `brands/cityloom/DESIGN.md`, `styles/brands/cityloom.css` and the stories, not from the app or from Alex. Lines marked *(guess)* are inferences to confirm or correct; everything else is stated in the design files.

# Product: CityLoom

## In one line

A map tool for residents to look at their city's streets and junctions, redraw them, and see straight away whether the new design works.

## Who it is for

- **Residents, not experts.** The design file says it plainly: the product is for non-experts, so the interface is legible and does not announce itself. Assume no traffic-engineering vocabulary and no training.
- **People who already know a map app.** The north star is "The Familiar Map": it should behave like the map tool a resident already uses.
- **Groups looking at one screen** *(guess)*. Type is sized to read "on a phone and on a projector", which suggests public meetings, workshops or a council presentation as well as solo use at home.
- **People in Quebec** *(guess)*. EN and fr-CA from the start is a Forge rule for every app, so it is weak evidence on its own; confirm which cities CityLoom covers.

## What it does

- **Map.** The whole city fills the screen, with junctions marked and a status chip saying whether the city "works".
- **Street editor.** Redraw a street's cross-section piece by piece (sidewalk, planting, bike lane, transit lane, parking and more) with widths, undo and start over.
- **Intersection editor.** Build a junction plan by adding streets or starting from a template.
- **Checks.** Every change is checked. What passes is green; what does not fit is amber, with a cloud on the drawing and a count of failing checks the person can open and act on.
- **Notes.** A side panel with streets, widths, checks, changes, transit and measures.
- **Projects.** A home page listing the person's projects; the About page draws the last project's city behind it. Sharing a project by link is in progress *(guess, from the Kiln story issue "Share links for a project")*.

## Why it exists *(guess)*

To let a resident who cares about their street make a concrete, checked proposal instead of a vague complaint, and to put it in front of neighbours or officials in a form that is easy to read. It sits alongside Streetmix (which the design file names) and adds the city map, junctions and checks.

## Personality and tone

**Plain, helpful, quietly competent.** Three words: *familiar, legible, honest*.

- Talk like a good map app, not like a planning report. "This street is 1.2 m too wide for its lot" beats "Cross-section exceeds right-of-way".
- Name things the way residents do: *street*, *intersection*, *bike lane*, *sidewalk*, *piece*. The UI already says "Add a piece", "Start over", "Needs attention", "Passes".
- Amber copy is always actionable: say what does not fit and what would fix it.
- Green copy only states a pass. No celebration, no confetti.
- Never scold. The person is volunteering their time.

## Anti-references

- A three-column admin dashboard or GIS desktop tool.
- The retired drafting-sheet look: bond paper, condensed type, hatch, hard shadows. It read as "for engineers".
- Gamified city builders *(guess)*: CityLoom proposes real streets, so it should not feel like a game.

## Design principles

1. **The drawing is the page.** The city or plan is always the biggest thing and is never covered by a card.
2. **Colour means something.** Blue is chosen or actionable, amber is trouble, green is a pass. Labels come first; colour is a second code.
3. **Familiar before clever.** If a map app already solved it, do it that way.
4. **Every state is designed in both themes and both languages.**

## Open questions for Alex

- Which cities or boroughs does CityLoom cover, and is it tied to Montreal like ShovelsUp?
- Who sees a finished proposal: other residents, a borough, a council? Does the projector use case come from real meetings?
- Is there an account and sharing model, and is a project public, private or both?
- Is the audience only residents, or also advocacy groups and city staff?
