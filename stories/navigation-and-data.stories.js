// The shared tabs, data table, menu and copy button. One markup for every brand: pick a brand in the toolbar.
// These are still pictures of the markup; the keyboard, the opening and the copying come with the Leptos components.
export default { title: 'Forge/Tabs, table, menu and copy' };

export const Tabs = {
  render: () => `
<div class="tab-list" role="tablist" aria-label="Notes">
  <button class="tab-list__tab" type="button" role="tab" id="t-streets" aria-controls="t-streets-panel" aria-selected="true" tabindex="0">Streets</button>
  <button class="tab-list__tab" type="button" role="tab" id="t-checks" aria-controls="t-checks-panel" aria-selected="false" tabindex="-1"><span>Checks</span><span class="tab-list__count status-tag status-tag--warning" aria-hidden="true">3</span> <span class="visually-hidden">3 failing</span></button>
  <button class="tab-list__tab" type="button" role="tab" id="t-changes" aria-controls="t-changes-panel" aria-selected="false" tabindex="-1">Changes</button>
</div>
<div class="tab-panel" role="tabpanel" id="t-streets-panel" aria-labelledby="t-streets" tabindex="0">Two streets meet here.</div>
<div class="tab-panel" role="tabpanel" id="t-checks-panel" aria-labelledby="t-checks" tabindex="0" hidden>Every check passes.</div>
<div class="tab-panel" role="tabpanel" id="t-changes-panel" aria-labelledby="t-changes" tabindex="0" hidden>No changes yet.</div>`,
};

export const VerticalTabs = {
  render: () => `
<div style="max-width:14rem"><div class="tab-list tab-list--vertical" role="tablist" aria-label="Settings" aria-orientation="vertical">
  <button class="tab-list__tab" type="button" role="tab" aria-selected="true" tabindex="0">General</button>
  <button class="tab-list__tab" type="button" role="tab" aria-selected="false" tabindex="-1">Notifications</button>
</div></div>`,
};

export const TabLinks = {
  render: () => `
<nav class="tab-list" aria-label="Status">
  <a class="tab-list__tab" href="#pending" aria-current="page">Pending</a>
  <a class="tab-list__tab" href="#approved">Approved</a>
  <a class="tab-list__tab" href="#rejected">Rejected</a>
</nav>`,
};

export const DataTable = {
  render: () => `
<div class="data-table" role="region" tabindex="0" aria-labelledby="d-caption">
  <table>
    <caption id="d-caption">Attempts</caption>
    <thead><tr><th scope="col">Step</th><th scope="col">Started</th><th scope="col">Result</th><th scope="col">Branch</th><th scope="col" class="data-table__num">Minutes</th></tr></thead>
    <tbody>
      <tr><th scope="row">Build</th><td>21 December, 14:02</td><td>Passed</td><td>add-shared-components</td><td class="data-table__num">4.5</td></tr>
      <tr><th scope="row">Test</th><td>21 December, 14:07</td><td>Failed</td><td>add-shared-components</td><td class="data-table__num">12.0</td></tr>
    </tbody>
  </table>
</div>`,
};

export const MenuButton = {
  render: () => `
<div style="min-height:14rem"><div class="menu-button">
  <button class="btn btn--secondary" type="button" id="m-share" aria-expanded="true" aria-controls="m-share-panel"><span>Share</span><svg class="menu-button__arrow" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false"><path d="M2.5 4.5 6 8l3.5-3.5"></path></svg></button>
  <div class="menu-button__panel" id="m-share-panel" role="group" aria-labelledby="m-share" tabindex="-1">
    <a class="menu-button__item" href="#print">Print</a>
    <button class="menu-button__item" type="button">Export as an image</button>
  </div>
</div></div>`,
};

export const CopyButton = {
  render: () => `
<p><span class="copy-button"><button class="btn btn--secondary" type="button">Copy link</button><span class="copy-button__outcome" role="status"></span></span></p>
<p><span class="copy-button"><button class="btn btn--secondary" type="button">Copy link</button><span class="copy-button__outcome" role="status">Copied</span></span></p>`,
};

export const StatusTags = {
  render: () => `
<p style="display:flex;gap:.5rem;flex-wrap:wrap"><span class="status-tag">French</span><span class="status-tag status-tag--accent">In force</span><span class="status-tag status-tag--good">Approved</span><span class="status-tag status-tag--warning">Waiting</span><span class="status-tag status-tag--stopped">Refused</span></p>`,
};

export const RecordList = {
  render: () => `
<ul class="record-list" role="list">
  <li class="record">
    <div class="record__main"><a class="record__title" href="#106"><span class="record__code">CLM-106</span> <span>Share links</span></a><div class="record__detail">Changed yesterday</div></div>
    <div class="record__aside"><span class="status-tag status-tag--warning">Waiting</span></div>
    <div class="record__actions"><button class="btn btn--outline" type="button">Rename</button><button class="btn btn--quiet" type="button">Delete</button></div>
  </li>
  <li class="record">
    <div class="record__main"><span class="record__title"><span>Main Street</span></span><div class="record__detail">Two streets, no name given</div></div>
    <div class="record__aside"><span class="status-tag status-tag--good">Approved</span></div>
  </li>
</ul>`,
};

export const Switch = {
  render: () => `
<div class="choice-switch" role="group" aria-label="Units"><button class="choice-switch__choice" type="button" aria-pressed="true">Metres</button><button class="choice-switch__choice" type="button" aria-pressed="false">Feet</button></div>`,
};

export const Pills = {
  render: () => `
<div class="choice-switch choice-switch--pills" role="group" aria-label="Category"><a class="choice-switch__choice" href="#all" aria-current="true">All categories</a><a class="choice-switch__choice" href="#housing">Housing</a><a class="choice-switch__choice" href="#roads">Roads</a><a class="choice-switch__choice" href="#parks">Parks</a></div>`,
};

export const FactList = {
  render: () => `
<dl class="fact-list"><div class="fact-list__item"><dt>Category</dt><dd>Housing</dd></div><div class="fact-list__item"><dt>Floor area</dt><dd>1,200 m²</dd></div><div class="fact-list__item"><dt>Reference number</dt><dd>3003456789</dd></div></dl>`,
};

export const Folds = {
  render: () => `
<div><details class="fold"><summary class="fold__summary"><svg class="fold__arrow" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false"><path d="M4.5 2.5 8 6l-3.5 3.5"></path></svg><h3 class="fold__label">Signals</h3> <span class="fold__aside">2 phases</span> <span class="fold__warning status-tag status-tag--warning">1 problem</span></summary><div class="fold__body">Body</div></details>
<details class="fold" open><summary class="fold__summary"><svg class="fold__arrow" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false"><path d="M4.5 2.5 8 6l-3.5 3.5"></path></svg><span class="fold__label">Bicycles</span></summary><div class="fold__body">Bicycles turn with the cars.</div></details></div>`,
};

export const Events = {
  render: () => `
<ol class="event-list" role="list"><li class="event-list__item"><time class="event-list__date" datetime="2026-11-02">2 November 2026</time><div>Proposed</div></li><li class="event-list__item"><time class="event-list__date" datetime="2026-12-07">7 December 2026</time><div>Referred to the planning committee</div></li><li class="event-list__item"><time class="event-list__date" datetime="2026-12-21">21 December 2026</time><div>Approved</div></li></ol>`,
};
