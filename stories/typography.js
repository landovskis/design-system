// The Typography story every brand shares: each role drawn with the brand's own tokens (forge.css defaults, then
// styles/brands/<brand>.css), in English and in French, since Kiln goes bilingual and every face must carry accents.

const ROLES = [
  ['Display', 'display', 'font-display text-display weight-display leading-display tracking-display'],
  ['Title', 'title', 'font-display text-title weight-title tracking-title'],
  ['Lede', 'lede', 'text-lede'],
  ['Body', 'body', 'sans text-body leading-body'],
  ['Control', 'control', 'sans text-control weight-control'],
  ['Label', 'label', 'font-label text-label weight-label tracking-label case-label'],
  ['Small', 'small', 'font-label text-small'],
  ['Code', 'code', 'mono'],
];

const SAMPLE = {
  display: ['Plans that hold together', 'Des plans qui tiennent'],
  title: ['Rue Saint-Denis at Ontario', 'Rue Saint-Denis à l’angle d’Ontario'],
  lede: ['One calm place to see what changed and what is next.', 'Un seul endroit, calme, pour voir ce qui a changé et la suite.'],
  body: [
    'Reading text sits at the body size and leading, capped near 68 characters a line so it stays easy to follow.',
    'Le texte courant garde la taille et l’interlignage du corps, à environ 68 caractères par ligne : déjà lisible, même à l’écran.',
  ],
};

const specimen = (role) => {
  switch (role) {
    case 'display':
    case 'title':
      return SAMPLE[role].map((t, i) => `<p class="${role}" lang="${i ? 'fr' : 'en'}">${t}</p>`).join('');
    case 'lede':
      return SAMPLE.lede.map((t, i) => `<p class="lede" lang="${i ? 'fr' : 'en'}">${t}</p>`).join('');
    case 'body':
      return SAMPLE.body.map((t, i) => `<p style="margin:0 0 .5rem;max-width:68ch" lang="${i ? 'fr' : 'en'}">${t}</p>`).join('');
    case 'control':
      return `<button class="btn btn--primary" type="button">Save changes</button>
<button class="btn btn--secondary" type="button" lang="fr">Enregistrer l’ébauche</button>`;
    case 'label':
      return `<p class="eyebrow">Next step</p><p class="eyebrow" lang="fr">Étape suivante</p>
<ul class="tags"><li class="tag">permit</li><li class="tag" lang="fr">déclaré</li></ul>`;
    case 'small':
      return `<span class="swatch" style="margin:0">Updated 3 min ago · Mis à jour il y a 3 min</span>`;
    case 'code':
      return `<p style="margin:0">Run <code>cargo test --workspace</code> · <code>état = « prêt »</code></p>`;
  }
};

// Reads each token's value off the root once the story is on the page, so the table shows the brand's real values.
const fill = (root) =>
  requestAnimationFrame(() => {
    const css = getComputedStyle(document.documentElement);
    root.querySelectorAll('[data-token]').forEach((el) => {
      el.textContent = css.getPropertyValue(`--${el.dataset.token}`).trim() || '(unset)';
    });
  });

export const typography = () => {
  const root = document.createElement('div');
  root.style.display = 'grid';
  root.style.gap = '2rem';
  root.innerHTML = ROLES.map(
    ([name, role, tokens]) => `<section style="display:grid;gap:.5rem;padding-top:1rem;border-top:1px solid var(--line)">
  <p class="eyebrow" style="color:var(--muted)">${name}</p>
  <div>${specimen(role)}</div>
  <dl style="display:grid;grid-template-columns:max-content 1fr;gap:.15rem 1rem;margin:0;font:var(--text-small)/1.4 var(--mono);color:var(--muted)">
    ${tokens
      .split(' ')
      .map((t) => `<dt>--${t}</dt><dd style="margin:0" data-token="${t}"></dd>`)
      .join('')}
  </dl>
</section>`,
  ).join('');
  fill(root);
  return root;
};
