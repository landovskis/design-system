// Kiln brand: pick Brand > kiln. Styles are styles/brands/kiln.css, extracted from kiln-gui's theme.css.
export default { title: 'Kiln/Brand' };

const sw = (names) => names.map((n) => `<span class="swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');

export const Tokens = { render: () => sw(['bg', 'surface', 'surface-2', 'text', 'muted', 'line', 'accent', 'accent-ink', 'focus', 'warn-bg', 'warn-text', 'stop-bg', 'stop-text']) };

export const BarAndNav = {
  render: () => `
<header class="bar"><a class="brand" href="#">Kiln</a>
  <nav class="nav" aria-label="Main"><a class="nav-link" href="#" aria-current="page">Now</a><a class="nav-link" href="#">Pull requests</a><a class="nav-link" href="#">Report</a></nav></header>
<main><h1>Now</h1><p class="freshness">Updated 2 minutes ago</p><p class="notice">Linear is rate limited; showing the last answer.</p></main>`,
};

export const CardsAndFacts = {
  render: () => `
<ul class="cards">
  <li class="card"><h3>CLM-106</h3><dl class="facts"><dt>State</dt><dd>In review</dd><dt>PR</dt><dd>#412</dd></dl><span class="chip">green</span></li>
  <li class="card card--chosen" aria-current="true"><h3>CLM-112</h3><dl class="limits"><dt>Rounds</dt><dd>1 of 3</dd></dl><span class="chip">building</span></li>
</ul>`,
};

export const RowsAndLinks = {
  render: () => `
<ul class="stack"><li class="row"><a class="issue-link" href="#"><span class="key mono">CLM-106</span><span class="title">Share links for a project</span></a><span class="chip">merged</span></li>
<li class="row"><div class="numbered"><span class="num">2.</span><ul class="stack"><li class="detail">Second step of the pass</li></ul></div></li></ul>`,
};

export const TableFormReport = {
  render: () => `
<div class="table-wrap"><table><thead><tr><th>Issue</th><th>Detail</th></tr></thead><tbody><tr><td class="mono">CLM-106</td><td class="detail">Waiting on review</td></tr></tbody></table></div>
<form class="token-form"><label for="t">Token</label><input class="field" id="t" type="password"><button class="tap" type="button">Save</button></form>
<pre class="report">pass 14: 2 merged, 1 waiting</pre>`,
};

export const RunsAndPhases = {
  render: () => `
<ol class="row phases" aria-label="Phases"><li class="chip phase past">Intake</li><li class="chip phase here" aria-current="step"><strong>Build</strong></li><li class="chip phase ahead muted">Merge</li><li class="chip phase ahead muted">Deploy</li></ol>
<ul class="stack">
  <li class="detail"><span class="run-line"><a class="chip done run-link" href="#">Deploy run: finished</a> <span class="mono muted">2024-02-29 13:52 UTC</span></span></li>
  <li class="detail"><span class="run-line"><a class="chip wait run-link" href="#">Deploy run: blocked at wait for the deploy: deployed still running (CI pending)</a> <span class="mono muted">2024-02-29 13:50 UTC</span></span></li>
  <li class="detail"><span class="run-line"><a class="chip stop run-link" href="#">Deploy run: failed at label deploy-failed: 502</a> <span class="mono muted">2024-02-29 13:41 UTC</span></span></li>
</ul>`,
};
