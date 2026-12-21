// The markup of forge_ui's Loader, for the Loading story of each brand. A brand draws its own animation with the --loader-*
// tokens of its stylesheet, so this stays the same for all of them.
export const loader = (label, lang = 'en') => `
<div class="loader" role="status" lang="${lang}">
  <span class="loader__art" aria-hidden="true"><span></span><span></span><span></span><span></span></span>
  <span class="loader__label">${label}</span>
</div>`;
