// Kiln loader: a pot firing in a kiln (a design guess). Tokens and keyframes are in styles/brands/kiln.css.
// The story locks the Brand toolbar to kiln; Theme still switches light and dark. With reduced motion on, it is a still picture.
import { loader } from './loader.js';

export default { title: 'Kiln/Loading', globals: { brand: 'kiln' } };

export const English = { render: () => loader('Loading…') };
export const French = { render: () => loader('Chargement…', 'fr-CA') };
