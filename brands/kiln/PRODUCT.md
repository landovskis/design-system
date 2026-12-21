---
name: Kiln
description: Who Kiln is for, what it does and how it should sound. Read with brands/kiln/DESIGN.md before designing or writing a Kiln surface.
---

> **Product brief, first draft.** Drafted from `brands/kiln/DESIGN.md`, `styles/brands/kiln.css` and the stories, not from the app or from Alex. Lines marked *(guess)* are inferences to confirm or correct; everything else is stated in the design files.

# Product: Kiln

## In one line

The console of the software factory: what work is in flight, where each piece is in the pipeline, and what needs a person.

## Who it is for

- **Alex today, as the operator of the factory.** Sign-in is a single token field and the views read like a personal bench.
- **Alex's coworkers later, under a different brand.** Alex confirmed that coworkers will eventually use Kiln with another brand on it. So this brief describes the product, and the green-on-dark look in `DESIGN.md` is this brand's skin, not the only one. Keep product decisions (what is shown, how states are worded, what needs a person) brand-neutral, and keep brand literals in the token block so a second brand can replace them.
- **Someone checking in, not watching all day** *(guess)*. The freshness line ("Updated 2 minutes ago"), the Now page and the Waiting list suggest short visits to see what changed and what is blocked.
- **Technical.** Issue keys, pull request numbers, CI, gates and runs are shown as they are, without translation.

## What it does

- **Now.** The work in flight as live cards: issue key, state, pull request, rounds used (for example "1 of 3") and a chip for the latest result.
- **Pipeline.** Each piece of work moves through phases (Intake, Build, Merge, Deploy); the current phase is marked, past and future ones are quiet.
- **Runs.** A loop run's end is a chip linked to the run with its time: finished (plain), waiting on a gate (warning pair) or stopped (stop pair).
- **Pull requests and checks**, and a **report** of each pass in mono ("pass 14: 2 merged, 1 waiting").
- **Notices** when a source is degraded, such as Linear being rate limited.
- **Sources.** Today it reads Linear and GitHub. Alex confirmed it will eventually read GitLab and Jira too, so screens and copy should name things generically (issue, pull or merge request, check, source) and show which source a fact came from, rather than assume Linear or GitHub.
- The issues it tracks are for the other Forge apps (keys like `CLM-` for CityLoom) *(guess)*.

## Why it exists *(guess)*

Autonomous agents do most of the work; a person still needs to know, quickly and calmly, what is moving, what is stuck and where to step in. Kiln is that one place, instead of jumping between the issue tracker, the code host and CI.

## Personality and tone

**A calm ops console.** Three words: *calm, exact, terse*.

- State facts, not feelings. "Deploy run: failed at label deploy-failed: 502", not "Oops, something went wrong".
- Say the state in words every time; colour and chips only support it.
- Green marks what is current or actionable, never success. A finished run is a plain chip; the accent never means pass or fail.
- Times are exact (UTC with date) and in mono.
- **Bilingual.** Alex confirmed Kiln will eventually ship in English and French (fr-CA), as Forge requires. Write every new string in both, and keep source names, issue keys and log text ("deploy-failed: 502") as they come.
- No alarm theatre: a stop is shown clearly but without red banners or sirens.

## Anti-references

- A noisy CI dashboard wall of red and green.
- A project-management board with avatars, emoji and drag-and-drop.
- Monitoring tools that page you for everything *(guess)*.

## Design principles

1. **Product first, brand second.** Every rule in this brief should still hold when Kiln wears the coworkers' brand.
2. **Dense but calm.** Lots of facts per screen, one accent, hairlines, no shadows.
3. **What needs a person comes first.**
4. **Truth over freshness.** When a source is stale, say so and show the last answer.
5. **Words carry the state.** Colour is never the only signal.

## Open questions for Alex

- What will the coworkers' brand be called, and does it live in this repo as `brands/<name>/` with its own `DESIGN.md` and `PRODUCT.md`, or as a second theme of Kiln?
- Will coworkers share one factory with you or run their own, and does sign-in need to become per-person?
- Is it read-only, or does it act (approve, retry, hand back)? The Tap control and token form suggest some actions.
- When GitLab is the source, should the UI say "merge request" there and "pull request" for GitHub, or one neutral word everywhere?
