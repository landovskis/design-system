// Kiln brand: pick Brand > kiln. Styles are styles/brands/kiln.css, extracted from kiln-gui's theme.css.
export default { title: 'Kiln/Brand' };

const sw = (names) => names.map((n) => `<span class="swatch"><i style="background:var(--${n})"></i>${n}</span>`).join('');

export const Tokens = { render: () => sw(['bg', 'surface', 'surface-2', 'text', 'muted', 'line', 'accent', 'accent-ink', 'focus', 'warn-bg', 'warn-text']) };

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
  <li class="card"><h3>CLM-112</h3><dl class="limits"><dt>Rounds</dt><dd>1 of 3</dd></dl><span class="chip">building</span></li>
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
