import '../styles/forge.css';

const BRANDS = ['forge', 'cityloom', 'shovelsup'];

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
};

export const initialGlobals = { brand: 'forge' };

export const decorators = [
  (story, context) => {
    document.documentElement.dataset.brand = context.globals.brand;
    return story();
  },
];

export const parameters = {
  layout: 'padded',
  backgrounds: { disabled: true },
};
