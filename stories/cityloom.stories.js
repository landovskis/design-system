// CityLoom brand: pick Brand > cityloom in the toolbar. Tokens and components come from styles/brands/cityloom.css.
export default { title: 'CityLoom/Brand' };

const sw = (names) => names.map((n) => `<span class="cl-swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');
const names = (prefix, list) => list.map((n) => `${prefix}${n}`);

export const Surfaces = { render: () => sw(['land', 'panel', 'ink', 'ink-2', 'ink-3', 'rule', 'fill', 'field-line']) };
export const Meaning = {
  render: () => sw(['accent', 'accent-wash', 'warn', 'warn-wash', 'warn-line', 'ok', 'ok-wash', 'danger', 'map-ok', 'map-changed', 'map-bad', 'map-conflict']),
};
export const DrawingTints = {
  render: () => sw(['casing', 'road', ...names('k-', ['sidewalk', 'planting', 'bike', 'travel', 'bus', 'parking', 'median', 'loading', 'shoulder', 'bikerack', 'bikeshare', 'pole', 'busshelter', 'busstation', 'bench', 'terrace', 'buffer', 'streetlamp']), 'sky', 's-tree', 's-car', 's-bus', 's-van', 's-coat-0', 's-coat-1']),
};
export const Materials = {
  render: () => sw(['asphalt', 'concrete', 'permeable', 'brick', 'grass', 'planted', 'gravel', 'trees', 'rain_garden'].flatMap((m) => [`mat-${m}`, `mat-${m}-alt`, `mat-${m}-line`])),
};
export const PlanAndZones = {
  render: () => sw(['ph-road', 'ph-lit', 'ph-muted', 'zone-fill', 'zone-ink', 'zone-edge', 'zone-sel', 'iso-curb', 'iso-paint-white', 'iso-paint-yellow', 'iso-paint-edge', 'iso-sign-panel', 'iso-sign-ink', 'iso-sel', 'iso-sel-casing', 'iso-green-edge', 'plan-pick-edge', 'plan-pick-casing', 'plan-mark', 'plan-mark-casing', 'dark-hatch']),
};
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
<button class="cl-btn cl-btn--add">Add a piece</button><button class="cl-btn" disabled>Disabled</button></p>`,
};
export const PillsTabsFields = {
  render: () => `<p><span class="cl-pill">Normal</span> <span class="cl-pill cl-pill--warn">Needs attention</span> <span class="cl-pill cl-pill--ok">Passes</span></p>
<div class="cl-tabs" role="tablist"><button class="cl-tab" role="tab" aria-selected="true">Streets</button><button class="cl-tab" role="tab" aria-selected="false">Checks</button><button class="cl-tab" role="tab" aria-selected="false">Changes</button></div>
<p><input class="cl-field" value="3.5 m" aria-label="Width"></p>`,
};
