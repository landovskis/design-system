export default { title: 'Forge/Components' };

export const SkipLink = {
  render: () => `<a class="skip-link" href="#main">Skip to content</a><p>Press Tab to reveal the skip link.</p>`,
};

export const SiteHeader = {
  render: () => `
<header class="site-header">
  <a class="brand" href="#"><span class="brand__mark">&gt;_</span> Forge</a>
  <nav class="site-nav" aria-label="Main">
    <a href="#">Apps</a><a href="#">About</a><a href="#">Contact</a>
    <a class="lang-switch" href="#" lang="fr" hreflang="fr">Français</a>
  </nav>
</header>`,
};

export const Buttons = {
  render: () => `
<p style="display:flex;gap:1rem;flex-wrap:wrap">
  <a class="btn btn--primary" href="#">Primary</a>
  <a class="btn btn--secondary" href="#">Secondary</a>
  <button class="btn btn--danger" type="button">Delete</button>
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
