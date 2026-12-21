import '../styles/fonts/forge.css';
import '../styles/fonts/cityloom.css';
import '../styles/fonts/shovelsup.css';
import '../styles/fonts/kiln.css';
import '../styles/forge.css';
import '../styles/brands/cityloom.css';
import '../styles/brands/cityloom-editor.css';
import '../styles/brands/shovelsup.css';
import '../styles/brands/kiln.css';

const BRANDS = ['forge', 'cityloom', 'shovelsup', 'kiln'];
const THEMES = ['system', 'light', 'dark'];
const resolveTheme = (t) =>
  t === 'system' ? (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark') : t;

export const globalTypes = {
  brand: {
    description: 'Brand layer',
    toolbar: {
      title: 'Brand',
      icon: 'paintbrush',
      items: BRANDS,
      dynamicTitle: true,
    },
  },
  theme: {
    description: 'Colour mode',
    toolbar: {
      title: 'Theme',
      icon: 'circlehollow',
      items: THEMES,
      dynamicTitle: true,
    },
  },
};

export const initialGlobals = { brand: 'forge', theme: 'system' };

export const decorators = [
  (story, context) => {
    document.documentElement.dataset.brand = context.globals.brand;
    document.documentElement.dataset.theme = resolveTheme(context.globals.theme);
    return story();
  },
];

export const parameters = {
  layout: 'padded',
  backgrounds: { disabled: true },
};
