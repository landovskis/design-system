// Kiln palette, from styles/brands/kiln.css. The story locks the Brand toolbar to kiln; Theme still switches light and dark.
export default { title: 'Kiln/Palette', globals: { brand: 'kiln' } };

const sw = (names) => names.map((n) => `<span class="swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');

export const Surfaces = { render: () => sw(['bg', 'surface', 'surface-2', 'text', 'muted', 'line']) };
export const Accent = { render: () => sw(['accent', 'accent-ink', 'focus']) };
export const Meaning = { render: () => sw(['warn-bg', 'warn-text', 'stop-bg', 'stop-text']) };
export const Destructive = { render: () => sw(['danger', 'danger-ink']) };
