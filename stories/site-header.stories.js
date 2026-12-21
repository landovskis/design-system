// One site header for every brand: the same markup (forge_ui's SiteHeader, Brand, SiteNav, NavLink, LangSwitch), styled
// per brand by the --header-*, --brand-* and --nav-* tokens of styles/forge.css, which each brand sets in its own file.
// Each story locks the Brand toolbar; Theme still switches light and dark.
export default { title: 'Forge/Site header', parameters: { layout: 'fullscreen' } };

const header = ({ brand, links, lang = true }) => `
<header class="site-header">
  <a class="brand" href="#">${brand}</a>
  <nav class="site-nav" aria-label="Main">
    ${links.map((l, i) => `<a href="#"${i === 0 ? ' aria-current="page"' : ''}>${l}</a>`).join('')}
    ${lang ? '<a class="lang-switch" href="#" lang="fr" hreflang="fr">Français</a>' : ''}
  </nav>
</header>
<main style="padding:1rem"><h1>${links[0]}</h1><p>The first link is the current page (aria-current="page").</p></main>`;

export const Forge = {
  globals: { brand: 'forge' },
  render: () => header({ brand: '<span class="brand__mark" aria-hidden="true">&gt;_</span> Forge', links: ['Apps', 'About', 'Contact'] }),
};

export const CityLoom = {
  globals: { brand: 'cityloom' },
  render: () =>
    `<div style="background:var(--land);min-height:100vh;padding:1px 0">${header({ brand: 'CityLoom', links: ['Projects', 'About'] })}</div>`,
};

export const ShovelsUp = {
  globals: { brand: 'shovelsup' },
  render: () => header({ brand: 'ShovelsUp', links: ['Permits', 'Map', 'About'] }),
};

export const Kiln = {
  globals: { brand: 'kiln' },
  render: () => header({ brand: 'Kiln', links: ['Now', 'Pull requests', 'Report'], lang: false }),
};
