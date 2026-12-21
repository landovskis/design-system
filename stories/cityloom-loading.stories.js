// CityLoom loader: a route finding its way through city blocks (a design guess). Tokens and keyframes are in styles/brands/cityloom.css.
// The story locks the Brand toolbar to cityloom; Theme still switches light and dark. With reduced motion on, it is a still picture.
import { loader } from './loader.js';

export default { title: 'CityLoom/Loading', globals: { brand: 'cityloom' } };

export const English = { render: () => loader('Loading…') };
export const French = { render: () => loader('Chargement…', 'fr-CA') };
