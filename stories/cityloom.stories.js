// CityLoom brand: pick Brand > cityloom in the toolbar. Tokens and components come from styles/brands/cityloom.css. Colours are in CityLoom/Palette.
import { cityloomHeader } from './site-header.js';
export default { title: 'CityLoom/Brand' };

// The shared site header, in this brand's styling (Forge/Site header shows every brand side by side).
export const SiteHeader = { globals: { brand: 'cityloom' }, parameters: { layout: 'fullscreen' }, render: cityloomHeader };

export const Shadows = {
  render: () => `<div style="background:var(--land);padding:2rem;display:flex;gap:2rem">
<div class="cl-card cl-card--float">Float: over a map</div><div class="cl-card">Soft: on the page</div></div>`,
};
export const Cards = {
  render: () => `<div style="background:var(--land);padding:2rem;display:flex;gap:1rem;flex-wrap:wrap">
<div class="cl-card">Not chosen: accent-2 edge</div><div class="cl-card cl-card--chosen" aria-current="true">Chosen: the blue edge</div></div>`,
};
export const Buttons = {
  render: () => `<p style="display:flex;gap:.75rem;flex-wrap:wrap"><button class="cl-btn">Default</button>
<button class="cl-btn cl-btn--quiet">Quiet</button><button class="cl-btn cl-btn--quiet" aria-expanded="true">Quiet, open</button>
<button class="cl-btn cl-btn--add">Add a piece</button><button class="cl-btn cl-btn--danger">Start over</button><button class="cl-btn" disabled>Disabled</button></p>`,
};
export const PillsTabsFields = {
  render: () => `<p><span class="cl-pill">Normal</span> <span class="cl-pill cl-pill--warn">Needs attention</span> <span class="cl-pill cl-pill--ok">Passes</span></p>
<div class="cl-tabs" role="tablist"><button class="cl-tab" role="tab" aria-selected="true">Streets</button><button class="cl-tab" role="tab" aria-selected="false">Checks</button><button class="cl-tab" role="tab" aria-selected="false">Changes</button></div>
<p><input class="cl-field" value="3.5 m" aria-label="Width"></p>`,
};
