// ShovelsUp loader: a shovel lifting earth onto a heap (a design guess). Tokens and keyframes are in styles/brands/shovelsup.css.
// The story locks the Brand toolbar to shovelsup; Theme still switches light and dark. With reduced motion on, it is a still picture.
import { loader } from './loader.js';

export default { title: 'ShovelsUp/Loading', globals: { brand: 'shovelsup' } };

export const English = { render: () => loader('Loading…') };
export const French = { render: () => loader('Chargement…', 'fr-CA') };
