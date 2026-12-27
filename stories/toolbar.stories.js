// The shared toolbar. One markup for every brand: pick a brand in the toolbar. Narrow the view to see the words go.
export default { title: 'Forge/Toolbar' };

const icon = (d) =>
  `<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d="${d}"/></svg>`;

const button = (d, words, extra = '') =>
  `<button type="button" class="btn btn--outline" ${extra}>${icon(d)}<span class="toolbar__label">${words}</span></button>`;

export const Row = {
  render: () => `
<div class="toolbar" role="toolbar" aria-label="History tools">
  ${button('M5.5 3 2.5 6l3 3M2.5 6H10a3.5 3.5 0 0 1 0 7H6', 'Undo')}
  ${button('M10.5 3l3 3-3 3M13.5 6H6a3.5 3.5 0 0 0 0 7h4', 'Redo', 'disabled')}
  ${button('M2.5 8a5.5 5.5 0 1 0 1.8-4.1M2.5 2.5v3h3', 'Start over')}
</div>`,
};

export const Vertical = {
  render: () => `
<div class="toolbar toolbar--vertical" role="toolbar" aria-label="Map view" aria-orientation="vertical">
  ${button('M3.5 8h9M8 3.5v9', 'Zoom in')}
  ${button('M3.5 8h9', 'Zoom out')}
  ${button('M2.5 6V2.5H6M10 2.5h3.5V6M13.5 10v3.5H10M6 13.5H2.5V10', 'Whole city')}
</div>`,
};
