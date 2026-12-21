// Forge palette: the shared tokens every brand starts from. Brand palettes live under each brand's section.
export default { title: 'Forge/Palette', globals: { brand: 'forge' } };

const sw = (names) => names.map((n) => `<span class="swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');

export const Surfaces = { render: () => sw(['bg', 'surface', 'surface-2', 'line', 'text', 'muted']) };
export const Accent = { render: () => sw(['accent', 'accent-ink', 'accent-2']) };
export const Meaning = {
  render: () => `<div>${sw(['orange', 'blue', 'red', 'green'])}</div>
<div>${sw(['orange-wash', 'blue-wash', 'red-wash', 'green-wash'])}</div>`,
};
export const Destructive = { render: () => sw(['danger', 'danger-ink']) };
