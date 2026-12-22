// CityLoom brand: pick Brand > cityloom in the toolbar. Its tokens restyle the shared components: styles/brands/cityloom.css. Colours are in CityLoom/Palette.
import { cityloomHeader } from './site-header.js';
export default { title: 'CityLoom/Brand' };

// The shared site header, in this brand's styling (Forge/Site header shows every brand side by side).
export const SiteHeader = { globals: { brand: 'cityloom' }, parameters: { layout: 'fullscreen' }, render: cityloomHeader };

export const Cards = {
  render: () => `<div style="background:var(--land);padding:2rem;display:flex;gap:1rem;flex-wrap:wrap">
<div class="card">Not chosen: accent-2 edge</div><div class="card card--chosen" aria-current="true">Chosen: the blue edge</div></div>`,
};
