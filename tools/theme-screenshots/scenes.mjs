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
  await clickTestId('workspace-tab-add-menu');
  const menu = await waitFor(() => byTestId('workspace-tab-create-menu'), 'the tab menu');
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
await menuItem('Open Settings Page');
await waitFor(() => byTestId('settings-page'), 'Settings');
await clickTestId('settings-category-${category}');
`;

const WIDE = { width: 1440, height: 900 };
const NARROW = { width: 1024, height: 768 };

const scene = (id, title, steps, viewport = WIDE, init = '') => ({ id, title, viewport, init, steps: `${steps}\n${FINISH}` });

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
  scene('equation', 'New Equation tab with the tab strip', ''),
  scene('equation-narrow', 'New Equation tab, 1024×768', '', NARROW),
  scene('menu', 'The tab strip\'s Menu', `
await clickTestId('workspace-tab-add-menu');
await waitFor(() => byTestId('workspace-tab-create-menu'), 'the tab menu');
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
await menuItem('Open History Page');
await waitFor(() => byTestId('history-page'), 'History');
`),
  scene('history-entries', 'History with rows in each chip tone', `
await menuItem('Open History Page');
await waitFor(() => byTestId('history-page-row'), 'a History row', 20000);
`, WIDE, HISTORY_SEED),
  scene('guide-home', 'Guide home', `
await menuItem('Open Guide Page');
await waitFor(() => byTestId('guide-page'), 'Guide');
`),
  scene('guide-article', 'Guide: the New Equation article', `
await menuItem('Open Guide Page');
const main = await waitFor(() => byTestId('guide-page-main'), 'Guide');
(await waitFor(() => [...main.querySelectorAll('button.guide-entry')].find((b) => b.textContent.includes('Algebra')), 'Algebra')).click();
await sleep(200);
(await waitFor(() => [...main.querySelectorAll('button.guide-entry')].find((b) => b.textContent.includes('New Equation')), 'the article')).click();
await sleep(300);
`),
  scene('guide-symbols', 'Guide: symbol lookup', `
await menuItem('Open Guide Page');
await clickTestId('guide-route-symbols');
`),
  scene('new-integration', 'New Integration', `
await menuItem('New Integration');
await waitFor(() => document.querySelector('.new-integration-page'), 'New Integration');
`),
  scene('graph', 'A new Graph tab (chrome only; unchanged)', `
await menuItem('New Graph');
await waitFor(() => document.querySelector('.app-page--graphing'), 'Graph');
await sleep(800);
`),
  scene('notebook', 'A new Notebook tab (chrome only; unchanged)', `
await menuItem('New Notebook');
await waitFor(() => document.querySelector('.app-page--notebook'), 'Notebook');
await sleep(800);
`),
];
