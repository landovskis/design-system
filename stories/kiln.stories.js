// Kiln brand: pick Brand > kiln. Colours are in Kiln/Palette. Styles are styles/brands/kiln.css, extracted from kiln-gui's theme.css.
import { kilnHeader } from './site-header.js';
export default { title: 'Kiln/Brand' };

// The shared site header, in this brand's styling (Forge/Site header shows every brand side by side).
export const SiteHeader = { globals: { brand: 'kiln' }, parameters: { layout: 'fullscreen' }, render: kilnHeader };

export const HeaderAndNotice = {
  render: () => `
<header class="site-header"><a class="brand" href="#">Kiln</a>
  <nav class="site-nav" aria-label="Main"><a href="#" aria-current="page">Now</a><a href="#">Pull requests</a><a href="#">Report</a></nav></header>
<main><h1>Now</h1><p class="freshness">Updated 2 minutes ago</p><p class="notice notice--warning" role="status">Linear is rate limited; showing the last answer.</p></main>`,
};

export const CardsAndFacts = {
  render: () => `
<ul class="cards">
  <li class="card"><h3>CLM-106</h3><dl class="fact-list"><div class="fact-list__item"><dt>State</dt><dd>In review</dd></div><div class="fact-list__item"><dt>PR</dt><dd>#412</dd></div></dl><span class="chip">green</span></li>
  <li class="card card--chosen" aria-current="true"><h3>CLM-112</h3><dl class="fact-list"><div class="fact-list__item"><dt>Rounds</dt><dd>1 of 3</dd></div></dl><span class="chip">building</span></li>
</ul>`,
};

export const RowsAndLinks = {
  render: () => `
<ul class="stack"><li class="row"><a class="issue-link" href="#"><span class="key mono">CLM-106</span><span class="title">Share links for a project</span></a><span class="chip">merged</span></li>
<li class="row"><span class="detail">Second step of the pass</span></li></ul>`,
};

export const TableFormReport = {
  render: () => `
<div class="data-table" role="region" tabindex="0" aria-labelledby="k-caption"><table><caption id="k-caption" class="visually-hidden">Issues</caption><thead><tr><th scope="col">Issue</th><th scope="col">Detail</th></tr></thead><tbody><tr><td class="mono">CLM-106</td><td class="detail">Waiting on review</td></tr></tbody></table></div>
<form class="token-form"><div class="form-field"><label class="form-field__label" for="t">Token</label><input class="form-field__control" id="t" type="password"></div><button class="btn btn--outline" type="button">Save</button></form>
<pre class="report">pass 14: 2 merged, 1 waiting</pre>`,
};

export const RunsAndPhases = {
  render: () => `
<ol class="row phases" aria-label="Phases"><li class="chip phase past">Intake</li><li class="chip phase here" aria-current="step"><strong>Build</strong></li><li class="chip phase ahead muted">Merge</li><li class="chip phase ahead muted">Deploy</li></ol>
<ul class="stack">
  <li class="detail"><span class="run-line"><a class="status-tag status-tag--good run-link" href="#">Deploy run: finished</a> <span class="mono muted">2024-02-29 13:52 UTC</span></span></li>
  <li class="detail"><span class="run-line"><a class="status-tag status-tag--warning run-link" href="#">Deploy run: blocked at wait for the deploy: deployed still running (CI pending)</a> <span class="mono muted">2024-02-29 13:50 UTC</span></span></li>
  <li class="detail"><span class="run-line"><a class="status-tag status-tag--stopped run-link" href="#">Deploy run: failed at label deploy-failed: 502</a> <span class="mono muted">2024-02-29 13:41 UTC</span></span></li>
</ul>`,
};
