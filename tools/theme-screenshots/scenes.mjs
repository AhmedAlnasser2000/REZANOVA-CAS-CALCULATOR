// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The screens G2 THEME1 compares before and after (docs/architecture/app-shell/strip-theme-pause-roadmap.md). Each
// scene opens the built app fresh (empty storage), runs its steps inside the page and is captured at its viewport.
// Steps are plain JavaScript run as the body of an async function, so the same text drives Chromium (Playwright) and
// the system WebKitGTK (tools/theme-screenshots/webkitgtk.py). They return the boxes of the elements the comparison
// names regions after.

/** Helpers every scene's steps can call; defined at the top of each run. */
export const PRELUDE = String.raw`
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const byTestId = (id) => document.querySelector('[data-testid="' + id + '"]');
async function waitFor(find, what, ms = 20000) {
  const end = Date.now() + ms;
  for (;;) {
    const el = typeof find === 'string' ? document.querySelector(find) : find();
    if (el) return el;
    if (Date.now() > end) throw new Error('timed out waiting for ' + (what || find));
    await sleep(50);
  }
}
async function clickTestId(id) { (await waitFor(() => byTestId(id), id)).click(); await sleep(150); }
async function menuItem(name) {
  const inAppMenu = ['Guide', 'History', 'Settings'].includes(name);
  await clickTestId(inAppMenu ? 'workspace-tab-add-menu' : 'workspace-tab-add');
  const menu = await waitFor(() => byTestId(inAppMenu ? 'workspace-tab-app-menu' : 'workspace-tab-create-menu'), 'the menu');
  const item = await waitFor(() => [...menu.querySelectorAll('[role="menuitem"]')].find((el) => el.textContent.trim().startsWith(name)), name);
  item.click();
  await sleep(300);
}
async function settled() {
  await document.fonts.ready;
  for (let i = 0; i < 3; i++) await new Promise((r) => requestAnimationFrame(r));
  await sleep(400);
}
function freeze() {
  const style = document.createElement('style');
  style.textContent = '*,*::before,*::after{transition:none!important;animation:none!important;caret-color:transparent!important;scroll-behavior:auto!important}'
    + '[data-testid="graphics-diagnostics-field-test"]{visibility:hidden!important}';
  document.head.appendChild(style);
}
function boxes() {
  const out = [];
  for (const el of document.querySelectorAll('[data-testid], header, nav, main, aside, section, [role="menu"], [role="dialog"]')) {
    const r = el.getBoundingClientRect();
    if (r.width < 4 || r.height < 4 || r.bottom < 0 || r.right < 0) continue;
    const name = el.getAttribute('data-testid') || (el.className && typeof el.className === 'string' ? el.tagName.toLowerCase() + '.' + el.className.split(' ')[0] : el.tagName.toLowerCase());
    out.push({ name, x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) });
  }
  return out;
}
freeze();
await waitFor(() => byTestId('new-equation-page'), 'the app');
`;

/** Ends every scene: drop focus (no caret, no focus ring), let layout settle, report the element boxes. */
const FINISH = `
document.activeElement && document.activeElement.blur && document.activeElement.blur();
await settled();
return JSON.stringify(boxes());
`;

const settings = (category) => `
await menuItem('Settings');
await waitFor(() => byTestId('settings-page'), 'Settings');
await clickTestId('settings-category-${category}');
`;

const WIDE = { width: 1440, height: 900 };
const NARROW = { width: 1024, height: 768 };
const PHONE = { width: 390, height: 844 };

/** Equation page steps (W0B-1 1c): load an example, set rows as the editor would, solve. */
const EQUATION = `
async function example(label) {
  (await waitFor(() => [...document.querySelectorAll('.ne-examples summary')].find((el) => el.textContent.startsWith('Example')), 'Example')).click();
  await sleep(150);
  (await waitFor(() => [...document.querySelectorAll('.ne-examples [role="menuitem"]')].find((el) => el.textContent.startsWith(label)), label)).click();
  await sleep(300);
}
async function setRow(n, latex) {
  const field = await waitFor(() => byTestId('new-equation-row-' + n), 'row ' + n);
  field.focus();
  field.setValue(latex);
  field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  await sleep(400);
}
async function problemsSay(re) { await waitFor(() => re.test(byTestId('new-equation-problems')?.textContent || '') && byTestId('new-equation-problems'), String(re)); }
async function solve() {
  const button = await waitFor(() => { const b = document.querySelector('.ne-primary'); return b && !b.disabled ? b : undefined; }, 'Solve');
  button.click();
  await waitFor(() => byTestId('new-equation-verified'), 'a verified answer', 60000);
}
`;
const declarations = `${EQUATION}
await example('Diode');
await waitFor(() => /elementary charge/.test(byTestId('new-equation-names')?.textContent || '') && byTestId('new-equation-names'), 'the constants');
`;

const scene = (id, title, steps, viewport = WIDE, init = '') => ({ id, title, viewport, init, steps: `${steps}\n${FINISH}` });
/** A scene that keeps the keyboard focus it sets (FINISH drops focus). */
const KEEP_FOCUS = FINISH.replace(/^document\.activeElement.*\n/m, '');
const focusScene = (id, title, steps, viewport = WIDE) => ({ id, title, viewport, init: '', steps: `${steps}\n${KEEP_FOCUS}` });

/** Seeds History before the app starts (as e2e/history-persistence-parity.spec.ts does): one row per chip tone. */
const HISTORY_SEED = (() => {
  const entry = (n, mode, input, result, title) => ({
    id: `history.theme.${n}`, mode, inputLatex: input, timestamp: `2026-12-0${n}T10:00:00.000Z`,
    // The current result format (schema 7); the MathJSON stands in for the LaTeX, as History's fixtures do.
    resultDocument: { version: 7, outcomeKind: 'success', title, primary: { kind: 'math', value: { canonicalLatex: result, mathJson: ['Latex', result] } }, warnings: [] },
  });
  const history = [
    entry(4, 'equation', 'x^2=4', 'x=-2\\lor x=2', 'Solved equation'),
    entry(3, 'matrix', '\\begin{bmatrix}1&2\\\\3&4\\end{bmatrix}^{-1}', '\\frac{1}{2}', 'Inverse'),
    entry(2, 'calculate', '\\sqrt{8}', '2\\sqrt{2}', 'Simplify'),
  ];
  return `localStorage.setItem('rezanova.history-wipe.equation-retirement.v1', 'done');
localStorage.setItem('rezanova-cas:app-state:v1', ${JSON.stringify(JSON.stringify({ version: 1, currentMode: 'calculate', history, variableMemory: [] }))});`;
})();

export const SCENES = [
  scene('equation', 'Equation tab with the tab strip', ''),
  scene('equation-narrow', 'Equation tab, 1024×768', '', NARROW),
  // W0B-1 1c: the Equation page's Instrument look.
  scene('equation-declarations', 'Equation: declaration rows (constant, param, var) and the Names panel', declarations),
  scene('equation-declarations-narrow', 'Equation: declaration rows, 1024×768', declarations, NARROW),
  scene('equation-declarations-phone', 'Equation: declaration rows, 390×844', declarations, PHONE),
  scene('equation-error', 'Equation: an error under its row, Solve blocked', `${EQUATION}
await setRow(1, 'x^2+');
await problemsSay(/1 error/);
`),
  scene('equation-warning', 'Equation: a warning in the Problems panel', `${EQUATION}
await setRow(1, 'x^2=k');
await setRow(2, 'X=1');
await problemsSay(/differ only in case/);
`),
  scene('equation-answer', 'Equation: a verified answer on the answer LCD', `${EQUATION}
await example('Quadratic');
await solve();
`),
  scene('equation-high-contrast', 'Equation with high contrast on', `${settings('display')}
const toggle = await waitFor(() => [...document.querySelectorAll('[role="switch"], .settings-switch, button')].find((el) => /high contrast/i.test(el.getAttribute('aria-label') || '')), 'the High contrast switch');
toggle.click();
await sleep(300);
(await waitFor(() => [...document.querySelectorAll('.workspace-tab-main')].find((el) => el.textContent.includes('Equation')), 'the Equation tab')).click();
${declarations}
`),
  focusScene('tab-focus', 'Keyboard focus on a workspace tab', `
const tab = await waitFor(() => document.querySelector('.workspace-tab-main'), 'a tab');
tab.focus({ focusVisible: true });
await sleep(200);
`),
  scene('menu', 'The tab strip\'s Menu', `
await clickTestId('workspace-tab-add-menu');
await waitFor(() => byTestId('workspace-tab-app-menu'), 'the app menu');
`),
  ...['general', 'display', 'math', 'runtime', 'notebook', 'graphing', 'privacy', 'language'].map((c) =>
    scene(`settings-${c}`, `Settings: ${c}`, settings(c))),
  scene('settings-narrow', 'Settings: general, 1024×768', settings('general'), NARROW),
  scene('settings-high-contrast', 'Settings with high contrast on', `${settings('display')}
const toggle = await waitFor(() => [...document.querySelectorAll('[role="switch"], .settings-switch, button')].find((el) => /high contrast/i.test(el.getAttribute('aria-label') || '')), 'the High contrast switch');
toggle.click();
await sleep(300);
`),
  scene('history-empty', 'History, empty', `
await menuItem('History');
await waitFor(() => byTestId('history-page'), 'History');
`),
  scene('history-entries', 'History with rows in each chip tone', `
await menuItem('History');
await waitFor(() => byTestId('history-page-row'), 'a History row', 20000);
`, WIDE, HISTORY_SEED),
  scene('guide-home', 'Guide home', `
await menuItem('Guide');
await waitFor(() => byTestId('guide-page'), 'Guide');
`),
  scene('guide-article', 'Guide: the New Equation article', `
await menuItem('Guide');
const main = await waitFor(() => byTestId('guide-page-main'), 'Guide');
(await waitFor(() => [...main.querySelectorAll('button.guide-entry')].find((b) => b.textContent.includes('Algebra')), 'Algebra')).click();
await sleep(200);
(await waitFor(() => [...main.querySelectorAll('button.guide-entry')].find((b) => b.textContent.includes('New Equation')), 'the article')).click();
await sleep(300);
`),
  scene('guide-symbols', 'Guide: symbol lookup', `
await menuItem('Guide');
await clickTestId('guide-route-symbols');
`),
  scene('new-integration', 'Integration', `
await menuItem('Integration');
await waitFor(() => document.querySelector('.new-integration-page'), 'Integration');
`),
  scene('graph', 'A new Graph tab (chrome only; unchanged)', `
await menuItem('Graphing');
await waitFor(() => document.querySelector('.app-page--graphing'), 'Graph');
await sleep(800);
`),
  scene('notebook', 'A new Notebook tab (chrome only; unchanged)', `
await menuItem('Notebook');
await waitFor(() => document.querySelector('.app-page--notebook'), 'Notebook');
await sleep(800);
`),
];
