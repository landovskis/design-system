// CityLoom palette, from styles/brands/cityloom.css and cityloom-editor.css. The story locks the Brand toolbar to cityloom;
// Theme still switches light and dark.
export default { title: 'CityLoom/Palette', globals: { brand: 'cityloom' } };

const sw = (names) => names.map((n) => `<span class="cl-swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');
const names = (prefix, list) => list.map((n) => `${prefix}${n}`);

export const Surfaces = { render: () => sw(['land', 'panel', 'ink', 'ink-2', 'ink-3', 'rule', 'fill', 'field-line']) };
export const Meaning = {
  render: () => sw(['accent', 'accent-wash', 'warn', 'warn-wash', 'warn-line', 'ok', 'ok-wash', 'danger', 'danger-ink', 'map-ok', 'map-changed', 'map-bad', 'map-conflict']),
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
