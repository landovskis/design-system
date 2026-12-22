// The shared form field, search field, radio choices, notice, empty state and confirm question. One markup for every brand: pick a brand in the toolbar.
export default { title: 'Forge/Forms and messages' };

const column = (html) => `<div style="display:grid;gap:1.25rem;max-width:32rem">${html}</div>`;

export const FormFields = {
  render: () => column(`
<div class="form-field">
  <label class="form-field__label" for="f-name">Project name</label>
  <input class="form-field__control" id="f-name" type="text" value="Main Street" aria-describedby="f-name-hint">
  <p class="form-field__hint" id="f-name-hint">Everyone with the link sees it.</p>
  <p class="form-field__error" id="f-name-error" aria-live="polite"></p>
</div>
<div class="form-field">
  <label class="form-field__label" for="f-city">City</label>
  <select class="form-field__control" id="f-city"><option>All cities</option><option>Montréal</option></select>
  <p class="form-field__error" id="f-city-error" aria-live="polite"></p>
</div>
<div class="form-field">
  <label class="form-field__label" for="f-from">From</label>
  <input class="form-field__control" id="f-from" type="text" value="31 June" aria-invalid="true" aria-describedby="f-from-hint f-from-error">
  <p class="form-field__hint" id="f-from-hint">Day and month.</p>
  <p class="form-field__error" id="f-from-error" aria-live="polite">June has 30 days. Choose another date.</p>
</div>
<div class="form-field">
  <label class="form-field__label" for="f-off">Region</label>
  <input class="form-field__control" id="f-off" type="text" value="Québec" disabled>
</div>`),
};

const searchIcon = '<svg class="search-field__icon" viewBox="0 0 20 20" width="20" height="20" aria-hidden="true" focusable="false"><circle cx="8.5" cy="8.5" r="5.5"></circle><path d="m12.8 12.8 4 4"></path></svg>';

export const SearchFields = {
  render: () => column(`
<form role="search"><div class="search-field">${searchIcon}<input class="search-field__input" type="search" aria-label="Search places" placeholder="Search places"></div></form>
<form role="search"><div class="form-field">
  <label class="form-field__label" for="s-address">Address or city</label>
  <div class="search-field">${searchIcon}<input class="search-field__input" id="s-address" type="search" placeholder="1234 Sherbrooke Street"><button class="btn btn--primary" type="submit">Search</button></div>
</div></form>`),
};

// The arrow keys need the Leptos component; here the options only show how they look.
const radio = (label, { chosen, help, note, off } = {}) => `<div class="radio-group__item"><button class="radio-group__option" type="button" role="radio" aria-checked="${!!chosen}"${off ? ' aria-disabled="true"' : ''} tabindex="${chosen ? 0 : -1}">
  <span class="radio-group__words"><span class="radio-group__label">${label}</span>${help ? ` <span class="radio-group__help">${help}</span>` : ''}</span>
  <svg class="radio-group__tick" viewBox="0 0 14 14" width="14" height="14" aria-hidden="true" focusable="false"><path d="M2.5 7.5 5.5 10.5 11.5 3.5"></path></svg></button>${note ? `<p class="radio-group__note">${note}</p>` : ''}</div>`;

export const RadioChoices = {
  render: () => column(`
<div class="radio-group" role="radiogroup" aria-label="Where projects are kept">
  ${radio('On this device', { chosen: true, help: 'Only this browser has them.' })}
  ${radio('In your account', { help: 'You can open them anywhere you sign in.' })}
  ${radio('In a shared folder', { off: true, note: 'Your account has no shared folder.' })}
</div>`),
};

export const CompactRadioChoices = {
  render: () => column(`
<div class="radio-group radio-group--compact" role="radiogroup" aria-label="Surface">${radio('Asphalt')}${radio('Concrete', { chosen: true })}${radio('Brick')}${radio('Grass', { off: true, note: 'Not under a travel lane.' })}</div>`),
};

export const Notices = {
  render: () => column(`
<div>
<div class="notice" role="status"><div class="notice__body">This design is a copy. Your changes stay on this device.</div></div>
<div class="notice notice--warning" role="status"><div class="notice__body">Nothing new for a while. What you see may be old.</div>
  <div class="notice__actions"><button class="btn btn--secondary" type="button">Dismiss</button></div></div>
<div class="notice notice--error" role="alert"><div class="notice__body">The timeline could not be loaded.</div>
  <div class="notice__actions"><button class="btn btn--secondary" type="button">Try again</button></div></div>
</div>`),
};

export const EmptyStates = {
  render: () => column(`
<div class="empty-state"><p>No projects yet.</p></div>
<div class="empty-state">
  <p class="empty-state__heading">No matches for your search</p>
  <p>Try a more general word, or check the spelling of the address.</p>
  <div class="empty-state__actions"><a class="btn btn--secondary" href="#">Clear filters</a></div>
</div>`),
};

export const ConfirmQuestion = {
  render: () => column(`
<div class="confirm" role="group" aria-labelledby="c-q" aria-describedby="c-w">
  <p id="c-q"><strong>Delete “Main Street”?</strong></p>
  <p id="c-w">Its share links stop working. This cannot be undone.</p>
  <div class="confirm__actions"><button class="btn btn--secondary" type="button">Keep it</button><button class="btn btn--danger" type="button">Delete</button></div>
</div>`),
};
