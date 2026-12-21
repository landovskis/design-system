// Kiln typography: each role with Kiln's own tokens. The story locks the Brand toolbar to kiln; Theme still switches.
import { typography } from './typography.js';

export default { title: 'Kiln/Typography', globals: { brand: 'kiln' } };

export const Roles = { render: typography };
