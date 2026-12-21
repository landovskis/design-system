// Forge loader: a hammer striking a hot bronze bar on an anvil (a design guess). Tokens and keyframes are in styles/forge.css.
// The story locks the Brand toolbar to forge; Theme still switches light and dark. With reduced motion on, it is a still picture.
import { loader } from './loader.js';

export default { title: 'Forge/Loading', globals: { brand: 'forge' } };

export const English = { render: () => loader('Loading…') };
export const French = { render: () => loader('Chargement…', 'fr-CA') };
