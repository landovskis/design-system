// The shared site header's markup for stories: one header for every brand, styled by the brand's header tokens.
export const header = ({ brand, links, lang = true }) => `
<header class="site-header">
  <a class="brand" href="#">${brand}</a>
  <nav class="site-nav" aria-label="Main">
    ${links.map((l, i) => `<a href="#"${i === 0 ? ' aria-current="page"' : ''}>${l}</a>`).join('')}
    ${lang ? '<a class="lang-switch" href="#" lang="fr" hreflang="fr">Français</a>' : ''}
  </nav>
</header>
<main style="padding:1rem"><h1>${links[0]}</h1><p>The first link is the current page (aria-current="page").</p></main>`;

// Each brand's own header, used by the brand's stories and by Forge/Site header.
export const forgeHeader = () => header({ brand: '<span class="brand__mark" aria-hidden="true">&gt;_</span> Forge', links: ['Apps', 'About', 'Contact'] });
export const cityloomHeader = () =>
  `<div style="background:var(--land);min-height:100vh;padding:1px 0">${header({ brand: 'CityLoom', links: ['Projects', 'About'] })}</div>`;
export const shovelsupHeader = () => header({ brand: 'ShovelsUp', links: ['Permits', 'Map', 'About'] });
export const kilnHeader = () => header({ brand: 'Kiln', links: ['Now', 'Pull requests', 'Report'], lang: false });
