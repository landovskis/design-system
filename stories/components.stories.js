import { forgeHeader } from './site-header.js';
export default { title: 'Forge/Components' };

const close = '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true" focusable="false"><path d="M3 3l10 10M13 3 3 13"></path></svg>';

// The shared site header, in this brand's styling (Forge/Site header shows every brand side by side).
export const SiteHeader = { globals: { brand: 'forge' }, parameters: { layout: 'fullscreen' }, render: forgeHeader };

export const Buttons = {
  render: () => `
<p style="display:flex;gap:1rem;flex-wrap:wrap">
  <a class="btn btn--primary" href="#">Primary</a>
  <a class="btn btn--secondary" href="#">Secondary</a>
  <button class="btn btn--outline" type="button">Outline</button>
  <button class="btn btn--quiet" type="button">Quiet</button>
  <button class="btn btn--danger" type="button">Delete</button>
</p>
<p style="display:flex;gap:1rem;flex-wrap:wrap">
  <button class="btn btn--quiet" type="button" aria-expanded="true">Quiet, open</button>
  <button class="btn btn--outline" type="button" disabled>Disabled</button>
  <button class="btn btn--quiet btn--icon" type="button" aria-label="Close" title="Close">${close}</button>
  <button class="btn btn--outline btn--icon" type="button" aria-label="Close" title="Close">${close}</button>
</p>`,
};

export const Card = {
  render: () => `
<div style="display:flex;gap:1rem;flex-wrap:wrap">
<article class="card">
  <h3>Card title</h3>
  <p>Surface, 1px accent-2 border, brand radius. Restyle with tokens only.</p>
  <a class="btn btn--secondary" href="#">Open</a>
</article>
<article class="card card--chosen" aria-current="true">
  <h3>Chosen card</h3>
  <p>.card--chosen: the full accent border. Say "chosen" with ARIA too.</p>
  <a class="btn btn--secondary" href="#">Open</a>
</article>
</div>`,
};

export const Tags = {
  render: () => `<ul class="tags"><li class="tag">rust</li><li class="tag">maps</li><li class="tag">fr-CA</li></ul>`,
};

export const Window = {
  render: () => `
<figure class="window" style="margin:0">
  <div class="window__bar" aria-hidden="true"><span></span><span></span><span></span></div>
  <div class="window__body" role="img" aria-label="Screenshot placeholder"></div>
</figure>`,
};

export const EyebrowAndLede = {
  render: () => `<p class="eyebrow">Eyebrow</p><h1>Headline</h1><p class="lede">A muted lede capped at 56 characters of measure for comfortable reading.</p>`,
};

export const Prose = {
  render: () => `
<div class="prose">
  <h1>Reading column</h1>
  <p>Body paragraphs cap at 68ch. Inline <code>code</code> uses the accent.</p>
  <h2>Section</h2>
  <p>Headings and body use the system sans stack.</p>
</div>`,
};
