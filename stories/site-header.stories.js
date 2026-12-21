// One site header for every brand, side by side: the same markup (forge_ui's SiteHeader, Brand, SiteNav, NavLink,
// LangSwitch), styled per brand by the --header-*, --brand-* and --nav-* tokens of styles/forge.css, which each brand
// sets in its own file. Each brand's section has the same story too. Each story locks the Brand toolbar.
import { forgeHeader, cityloomHeader, shovelsupHeader, kilnHeader } from './site-header.js';

export default { title: 'Forge/Site header', parameters: { layout: 'fullscreen' } };

export const Forge = { globals: { brand: 'forge' }, render: forgeHeader };
export const CityLoom = { globals: { brand: 'cityloom' }, render: cityloomHeader };
export const ShovelsUp = { globals: { brand: 'shovelsup' }, render: shovelsupHeader };
export const Kiln = { globals: { brand: 'kiln' }, render: kilnHeader };
