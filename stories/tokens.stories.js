export default { title: 'Forge/Tokens' };

const sw = (names) => names.map((n) => `<span class="swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');

export const Colors = {
  render: () => `<div>${sw(['bg', 'surface', 'surface-2', 'line', 'text', 'muted', 'accent', 'accent-ink', 'accent-2'])}</div>
<h3>Palette</h3>
<div>${sw(['orange', 'blue', 'red', 'green'])}</div>
<div>${sw(['orange-wash', 'blue-wash', 'red-wash', 'green-wash'])}</div>
<h3>Destructive</h3>
<div>${sw(['danger', 'danger-ink'])}</div>
<p class="lede">Use the Brand toolbar to switch between Forge, CityLoom, ShovelsUp and Kiln.</p>`,
};

export const Typography = {
  render: () => `
<p style="font-family:var(--mono)">Mono 400: navigation, labels, code</p>
<p style="font-family:var(--mono);font-weight:700">Mono 700: brand mark</p>
<p style="font-family:var(--sans)">Sans: headings and body</p>
<p class="lede">Lede</p>`,
};
