// ShovelsUp brand: pick Brand > shovelsup. Markup follows apps/web/templates; styles are styles/brands/shovelsup.css.
// The landing page positions the permit and decision cards absolutely inside its hero; the story sets them static.
import { shovelsupHeader } from './site-header.js';
export default { title: 'ShovelsUp/Brand' };

// The shared site header, in this brand's styling (Forge/Site header shows every brand side by side).
export const SiteHeader = { globals: { brand: 'shovelsup' }, parameters: { layout: 'fullscreen' }, render: shovelsupHeader };

export const PermitAndDecision = {
  render: () => `
<article class="permit-card" style="position:static;max-width:500px;margin-bottom:1.5rem">
  <div class="permit-card-topline"><span>Building permit</span><span class="status-dot">Approved</span></div>
  <p class="permit-number">3003456789</p>
  <h2>1234 Rue Sherbrooke O.</h2>
  <div class="permit-meta"><div><span>Borough</span><strong>Ville-Marie</strong></div><div><span>Updated</span><strong>2026-11-02</strong></div></div>
  <div class="permit-timeline" aria-hidden="true"><span class="done"></span><span class="done"></span><span class="active"></span><span></span></div>
</article>
<div class="decision-card" style="position:static;max-width:300px"><span class="decision-icon" aria-hidden="true">✓</span><p><span>Decision</span><strong>Approved</strong></p></div>`,
};
