// ShovelsUp palette. The light set is ShovelsUp's own (styles/brands/shovelsup.css); the dark set is a proposal in forge.css.
// The story locks the Brand toolbar to shovelsup; Theme still switches light and dark.
export default { title: 'ShovelsUp/Palette', globals: { brand: 'shovelsup' } };

const sw = (names) => names.map((n) => `<span class="swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');

export const BrandColours = {
  render: () => sw(['color-bg', 'color-surface', 'color-map', 'color-line', 'color-text', 'color-text-muted', 'color-primary', 'color-success']),
};
export const ForgeTokens = { render: () => sw(['bg', 'surface', 'surface-2', 'line', 'text', 'muted', 'accent', 'accent-ink', 'accent-2']) };
export const Destructive = { render: () => sw(['danger', 'danger-ink']) };
