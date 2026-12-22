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
export const Fields = {
  render: () => `<p><input class="cl-field" value="3.5 m" aria-label="Width"></p>`,
};
