// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 control census (design 5.3). Opens each page's states on a desktop and a 360 px touch phone, collects every
// named control the accessibility tree shows, and compares the union with src/lib/guide/controls.ts both ways: a drawn
// control missing from the list fails, and so does a listed control drawn in no state. GUIDE7_CENSUS_WRITE=<file>
// writes what was found instead (used to build and review the list).

import { expect, test, type Browser, type Page } from '@playwright/test';
import { writeFileSync } from 'node:fs';
import { GUIDE_ARTICLES } from '../src/lib/guide/content';
import { GUIDE_CONTROLS, type CensusPage } from '../src/lib/guide/controls';
import { collectControls, type CensusControl } from './guide7/census';
import { choose, cosinePolynomial, launchGuideExample, openGuideArticle, openTab, setMathFieldLatex } from './helpers';

test.use({ launchOptions: { args: ['--enable-unsafe-swiftshader'] }, actionTimeout: 15_000 });
test.describe.configure({ mode: 'serial' });

const drawn = new Map<string, CensusControl & { states: Set<string> }>();
const key = ({ page, role, name }: CensusControl) => `${page}|${role}|${name}`;
/** The tabs, or a phone's title bar: the 'tabs' state collects them. */
const TAB_STRIP = 'region "Workspace tabs"';

/** One stored History record per tone, in the current format (as tools/theme-screenshots/scenes.mjs seeds it). */
async function seedHistory(page: Page) {
  await page.addInitScript(() => {
    const entry = (n: number, mode: string, input: string, result: string, title: string) => ({
      id: `history.census.${n}`, mode, inputLatex: input, timestamp: `2026-12-0${n}T10:00:00.000Z`,
      resultDocument: { version: 7, outcomeKind: 'success', title,
        primary: { kind: 'math', value: { canonicalLatex: result, mathJson: ['Latex', result] } }, warnings: [] },
    });
    window.localStorage.setItem('rezanova.history-wipe.equation-retirement.v1', 'done');
    window.localStorage.setItem('rezanova-cas:app-state:v1', JSON.stringify({ version: 1, currentMode: 'calculate',
      history: [entry(4, 'equation', 'x^2=4', 'x=-2\\lor x=2', 'Solved equation'),
        entry(2, 'calculate', '\\sqrt{8}', '2\\sqrt{2}', 'Simplify')], variableMemory: [] }));
  });
}

async function take(page: Page, censusPage: CensusPage, state: string) {
  const scope = censusPage === 'tabs' ? page.getByRole('region', { name: 'Workspace tabs' }) : page.locator('body');
  // The strip's menus open over the page, outside the strip.
  const opened = censusPage === 'tabs' ? page.locator('.anchored-layer') : null;
  const found = await collectControls(scope, censusPage, censusPage === 'tabs' ? [] : [TAB_STRIP]);
  if (opened && await opened.count()) found.push(...await collectControls(opened.first(), censusPage, []));
  for (const control of found) {
    const entry = drawn.get(key(control)) ?? { ...control, states: new Set<string>() };
    entry.states.add(state);
    drawn.set(key(control), entry);
  }
}

const visible = (page: Page, testId: string) => page.getByTestId(testId).filter({ visible: true });

async function equationStates(page: Page, at: string) {
  const workspace = visible(page, 'new-equation-page');
  await expect(workspace).toBeVisible();
  await take(page, 'equation', `${at} equation empty`);
  await setMathFieldLatex(page, 'x^2=4', 'new-equation-row-1');
  await workspace.getByText('+ Declaration ▾').click();
  await take(page, 'equation', `${at} equation declaration menu`);
  await page.getByRole('menuitem', { name: 'param' }).click();
  await setMathFieldLatex(page, 'k', 'new-equation-row-3');
  await expect(workspace.getByTestId('new-equation-problems')).toContainText('declared but not used');
  await take(page, 'equation', `${at} equation problems and names`);
  await workspace.getByText('Example ▾').click();
  await take(page, 'equation', `${at} equation examples menu`);
  await page.getByRole('menuitem', { name: 'Quadratic' }).click();
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  await expect(workspace.getByTestId('new-equation-answer')).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  await take(page, 'equation', `${at} equation solved`);
  // A polynomial that its rows share and that is folded (EQUATION-TIDY2 part 5).
  await setMathFieldLatex(page, `${cosinePolynomial(73).latex}=0`, 'new-equation-row-1');
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  const show = workspace.getByRole('button', { name: 'Show', exact: true });
  await expect(show).toBeVisible({ timeout: 60_000 });
  await expect(workspace.getByTestId('new-equation-answer')).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  await take(page, 'equation', `${at} equation folded polynomial`);
  await show.click();
  await expect(workspace.getByRole('button', { name: 'Hide', exact: true })).toBeVisible();
  await take(page, 'equation', `${at} equation open polynomial`);
}

async function graphingStates(page: Page, at: string) {
  await openTab(page, 'Graphing');
  await expect(visible(page, 'graph-page')).toBeVisible();
  await take(page, 'graphing', `${at} graphing 2D`);
  const closeList = page.getByRole('button', { name: 'Collapse expression rail' });
  if (await closeList.isVisible()) { // a phone held upright has the list as a sheet instead
    await closeList.click(); await take(page, 'graphing', `${at} graphing list closed`);
    await page.getByRole('button', { name: 'Expand expression rail' }).click();
  }
  for (const [query, title, id] of [['Zeros and poles', 'See a complex function', 'complex-map'],
    ['A wave in two directions', 'Explore a surface in 3D', 'wave']] as const) {
    await openGuideArticle(page, query, title);
    await launchGuideExample(page, id);
    await expect(visible(page, 'graph-page').locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
    await take(page, 'graphing', `${at} graphing ${id}`);
  }
  // A point read on the surface, and on a touch screen the arrow buttons.
  const surface = visible(page, 'graph-three-viewport');
  await expect(surface).toHaveAttribute('data-surface-mesh-count', '1', { timeout: 60_000 });
  await surface.click({ position: await surface.evaluate(e => ({ x: e.clientWidth * 0.45, y: e.clientHeight * 0.5 })) });
  await expect(page.locator('.graph-three-trace')).toBeVisible();
  const arrows = surface.getByRole('button', { name: 'Arrow buttons', exact: true });
  if (await arrows.isVisible()) await arrows.click();
  await take(page, 'graphing', `${at} graphing point on the surface`);
}

async function integrationStates(page: Page, at: string) {
  await openTab(page, 'Integration');
  const workspace = visible(page, 'new-integration-page');
  await expect(workspace).toBeVisible();
  await take(page, 'integration', `${at} integration empty`);
  await setMathFieldLatex(page, String.raw`\int x^2\,dx`, 'new-integration-editor');
  await workspace.getByRole('button', { name: 'Integrate', exact: true }).click();
  await expect(workspace.getByTestId('integration-result')).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  await take(page, 'integration', `${at} integration result`);
}

async function notebookStates(page: Page, at: string) {
  await openTab(page, 'Notebook');
  const notebook = visible(page, 'notebook-page');
  await expect(notebook.getByLabel('Notebook title')).toBeVisible();
  await take(page, 'notebook', `${at} notebook`);
  for (const listName of ['Notebook ribbon tabs', 'Notebook rail view']) {
    const list = notebook.getByRole('tablist', { name: listName });
    // On a phone the rail is a drawer beside the screen: its tabs are drawn but cannot be pressed until it opens.
    const onScreen = await list.isVisible() && await list.evaluate(element => {
      const box = element.getBoundingClientRect();
      return box.right > 0 && box.left < window.innerWidth && box.bottom > 0 && box.top < window.innerHeight;
    });
    if (!onScreen) continue;
    for (const tabName of await list.getByRole('tab').allInnerTexts()) {
      await list.getByRole('tab', { name: tabName.trim(), exact: true }).click();
      await take(page, 'notebook', `${at} notebook ${listName} ${tabName.trim()}`);
    }
  }
  await notebook.getByRole('button', { name: 'File', exact: true }).click();
  const file = page.getByRole('dialog', { name: 'Notebook File' });
  await take(page, 'notebook', `${at} notebook file`);
  for (const view of ['Open', 'Version History', 'Trash']) {
    await file.getByRole('navigation', { name: 'Notebook File sections' }).getByRole('button', { name: view, exact: true }).click();
    await take(page, 'notebook', `${at} notebook file ${view}`);
  }
  await file.getByRole('button', { name: 'Close Notebook File' }).click();
}

async function historyAndSettingsStates(page: Page, at: string) {
  await openTab(page, 'History');
  await expect(visible(page, 'history-page').locator('.history-page-hero')).toBeVisible();
  await take(page, 'history', `${at} history`);
  await openTab(page, 'Settings');
  const settings = visible(page, 'settings-page');
  // On a phone the sections are a dropdown.
  const section = settings.getByRole('combobox', { name: 'Settings section' });
  await expect(section.or(settings.getByTestId('settings-category-general'))).toBeVisible();
  if (await section.isVisible()) {
    await section.click(); const names = await page.getByRole('option').evaluateAll(all => all.map(one => one.getAttribute('data-value')!)); await page.keyboard.press('Escape');
    for (const name of names) { if (await section.getAttribute('value') !== name) await choose(section, name); await take(page, 'settings', `${at} settings ${name}`); }
    return;
  }
  await expect(settings.getByTestId('settings-category-general')).toBeVisible();
  for (const category of await settings.locator('[data-testid^="settings-category-"]').all()) {
    await category.click();
    await take(page, 'settings', `${at} settings ${await category.getAttribute('data-testid')}`);
  }
}

async function guideStates(page: Page, at: string) {
  await openTab(page, 'Guide');
  await expect(visible(page, 'guide-page')).toBeVisible();
  await take(page, 'guide', `${at} guide home`);
  await page.getByTestId('guide-route-search').click();
  await page.locator('.guide-search-input').fill('root');
  await take(page, 'guide', `${at} guide search`);
  await page.getByTestId('guide-route-symbols').click();
  await take(page, 'guide', `${at} guide symbols`);
  const article = GUIDE_ARTICLES.find(a => a.examples.some(e => e.id === 'quadratic'))!;
  await openGuideArticle(page, 'Two ways to make a product zero', article.title);
  await take(page, 'guide', `${at} guide article`);
  // GUIDE8: the one live example, tried in place.
  const graph = GUIDE_ARTICLES.find(a => a.examples.some(e => e.id === 'parabola'))!;
  await openGuideArticle(page, 'From two crossings to one touch', graph.title);
  await take(page, 'guide', `${at} guide graph article`);
  await page.locator('[data-section="parabola"]').getByRole('button', { name: 'Try it here' }).click();
  const live = page.getByTestId('guide-live-graph');
  await expect(live.getByTestId('guide-live-graph-status')).toContainText('Ready', { timeout: 60_000 });
  await take(page, 'guide', `${at} guide live example`);
  await live.getByRole('button', { name: 'Close', exact: true }).click();
}

async function tabStates(page: Page, at: string) {
  // A tab that can be renamed, and whose work can be stopped.
  await openTab(page, 'Graphing');
  await take(page, 'tabs', `${at} tab strip`);
  const ofTheTab = await page.getByTestId('phone-bar-title').count() ? 'phone-bar-title' : 'workspace-tab-menu-button';
  for (const id of ['workspace-tab-add', 'workspace-tab-add-menu', ofTheTab]) {
    await page.getByTestId(id).click();
    await take(page, 'tabs', `${at} ${id}`);
    await page.keyboard.press('Escape');
  }
  // A tab closed with work in it: its note offers Undo.
  await openTab(page, 'Equation'); await setMathFieldLatex(page, 'x=1', 'new-equation-row-1');
  const phone = ofTheTab === 'phone-bar-title'; if (phone) await page.getByTestId(ofTheTab).click();
  await page.getByRole(phone ? 'menuitem' : 'button', { name: /^Close Equation/u }).last().click();
  await expect(page.getByTestId('closed-tab-note')).toBeVisible();
  await take(page, 'tabs', `${at} closed tab`);
}

async function censusAt(browser: Browser, at: string, options: Parameters<Browser['newContext']>[0]) {
  const context = await browser.newContext(options);
  const page = await context.newPage();
  await seedHistory(page);
  await page.goto('/');
  for (const states of [equationStates, graphingStates, integrationStates, notebookStates, historyAndSettingsStates,
    guideStates, tabStates]) {
    const started = Date.now();
    await states(page, at);
    console.log(`${at} ${states.name}: ${Date.now() - started} ms`);
  }
  await context.close();
}

test('census on a desktop window', async ({ browser }) => {
  test.setTimeout(400_000);
  await censusAt(browser, 'desktop', { viewport: { width: 1280, height: 800 } });
});

test('census on a 360 px touch phone', async ({ browser }) => {
  test.setTimeout(400_000);
  await censusAt(browser, 'phone', { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
});

test('every drawn control is in the Guide’s list, and every listed control is drawn', () => {
  const out = process.env.GUIDE7_CENSUS_WRITE;
  if (out) {
    writeFileSync(out, JSON.stringify([...drawn.values()].map(c => ({ ...c, states: [...c.states] })), null, 1));
    return;
  }
  const listed = new Set(GUIDE_CONTROLS.map(key));
  const unlisted = [...drawn.values()].filter(c => !listed.has(key(c))).map(c => `${key(c)} (${[...c.states][0]})`);
  const undrawn = GUIDE_CONTROLS.filter(c => !drawn.has(key(c))).map(key);
  expect(unlisted, 'drawn but not in src/lib/guide/controls.ts').toEqual([]);
  expect(undrawn, 'in src/lib/guide/controls.ts but drawn in no state').toEqual([]);
});
