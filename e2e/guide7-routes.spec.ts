// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 (design 5.5): every path into the Guide lands on the right section. The pages' own Guide links, every
// routed message typed into the Guide's search, and the Explain links a browser can bring up (with no Guide tab open
// and with one showing another article), plus the Explain links on a 360 px touch phone. Settings and History's links
// are checked by e2e/guide6.spec.ts; messages only the desktop app or a forced storage fault can show are checked by
// component tests (src/lib/guide/explain-sites.test.ts lists every site).

import { expect, test, type Locator, type Page } from '@playwright/test';
import { GUIDE_ARTICLES } from '../src/lib/guide/content';
import { MESSAGE_LINKS } from '../src/lib/guide/coverage';
import {
  launchGuideExample, openGuideArticle, openPageFromTabMenu, openWorkspaceFromMenu, setMathFieldLatex,
} from './helpers';

test.use({ launchOptions: { args: ['--enable-unsafe-swiftshader'] } });

const APP_STATE_KEY = 'rezanova-cas:app-state:v1';
const RETIREMENT_WIPE_KEY = 'rezanova.history-wipe.equation-retirement.v1';
const INDEPENDENT = String.raw`\int e^x+e^{x^2}\,dx`;

const articleTitle = (id: string) => GUIDE_ARTICLES.find(article => article.id === id)!.title;

async function expectGuideAt(page: Page, article: string, section?: string) {
  await expect(page.getByTestId('guide-page')).toBeVisible();
  await expect(page.locator('.guide-panel-header h2')).toHaveText(articleTitle(article));
  if (section) await expect(page.locator(`[data-section="${section}"]`)).toBeInViewport();
}

const tab = (page: Page, kind: string) => page.locator(`.workspace-tab[data-workspace-kind="${kind}"] [role="tab"]`);
const guideTabs = (page: Page) => page.locator('.workspace-tab[data-workspace-kind="guide-page"]');

/** One stored History record this version cannot read, so the app removes it and says so in the singular. */
async function seedOneIncompatibleHistoryRecord(page: Page) {
  await page.addInitScript(({ key, wipeKey }) => {
    window.localStorage.clear();
    window.localStorage.setItem(wipeKey, 'done');
    window.localStorage.setItem(key, JSON.stringify({
      version: 1, currentMode: 'calculate', history: [{ id: 'history.malformed.1', mode: 'calculate' }], variableMemory: [],
    }));
  }, { key: APP_STATE_KEY, wipeKey: RETIREMENT_WIPE_KEY });
}

async function refuseIndependentIntegral(page: Page) {
  await openWorkspaceFromMenu(page, 'New Integration');
  await setMathFieldLatex(page, INDEPENDENT, 'new-integration-editor');
  const workspace = page.getByTestId('new-integration-page').filter({ visible: true });
  await workspace.getByRole('button', { name: 'Integrate', exact: true }).click();
  const alert = workspace.getByTestId('integration-result').getByRole('alert').first();
  await expect(alert).toContainText('independent exponential families', { timeout: 60_000 });
  return alert;
}

test('Equation’s Guide links open their sections', async ({ page }) => {
  await page.goto('/');
  const workspace = page.getByTestId('new-equation-page').filter({ visible: true });
  const back = () => tab(page, 'new-equation').first().click();

  await workspace.getByRole('button', { name: 'Guide', exact: true }).click();
  await expectGuideAt(page, 'algebra-new-equation');

  // A blank draft has two rows, so a new declaration is row 3.
  await back();
  await setMathFieldLatex(page, 'x^2=4', 'new-equation-row-1');
  await workspace.getByText('+ Declaration ▾').click();
  await workspace.getByRole('menuitem', { name: 'param' }).click();
  await setMathFieldLatex(page, 'k', 'new-equation-row-3');
  const problems = workspace.getByTestId('new-equation-problems');
  await expect(problems).toContainText('declared but not used');
  await workspace.getByRole('button', { name: 'Understand problems' }).click();
  await expectGuideAt(page, 'equation-help');

  await back();
  await problems.getByRole('button', { name: 'Explain' }).first().click();
  await expectGuideAt(page, 'input-help');

  await back();
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', { name: 'Quadratic' }).click();
  await workspace.getByRole('button', { name: 'Stop solving for x' }).click();
  await workspace.getByRole('button', { name: 'Choose a name' }).click();
  await expectGuideAt(page, 'equation-help', 'names');

  await back();
  await setMathFieldLatex(page, String.raw`x^2-4\le0`, 'new-equation-row-1');
  await workspace.getByRole('button', { name: 'Complex', exact: true }).click();
  await workspace.getByRole('button', { name: 'Why Real?' }).click();
  await expectGuideAt(page, 'equation-help', 'real');
  await expect(guideTabs(page)).toHaveCount(1);
});

test('Graphing, Integration and Notebook’s Guide links open their articles', async ({ page }) => {
  await page.goto('/');
  await openPageFromTabMenu(page, 'New Graph');
  const graph = page.getByTestId('graph-page').filter({ visible: true });
  await graph.getByRole('button', { name: 'Guide', exact: true }).click();
  await expectGuideAt(page, 'graph');

  await tab(page, 'graphing').first().click();
  const field = graph.locator('[data-testid="graph-expression-row"], [data-testid="graph-expression-blank-row"]')
    .first().locator('math-field');
  await field.evaluate((element) => {
    const mathField = element as HTMLElement & { setValue: (value: string) => void };
    mathField.focus();
    mathField.setValue('y=x+');
    mathField.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  await page.keyboard.press('Tab');
  await graph.getByRole('button', { name: 'Graph help' }).click();
  await expectGuideAt(page, 'graph-help');

  await openWorkspaceFromMenu(page, 'New Integration');
  await page.getByTestId('new-integration-page').filter({ visible: true })
    .getByRole('button', { name: 'Guide', exact: true }).click();
  await expectGuideAt(page, 'integrate');

  await openPageFromTabMenu(page, 'New Notebook');
  await page.getByTestId('notebook-page').filter({ visible: true }).getByRole('button', { name: 'File' }).click();
  await page.getByRole('navigation', { name: 'Notebook File sections' }).getByRole('button', { name: 'Guide' }).click();
  await expectGuideAt(page, 'write');
  await expect(page.getByRole('dialog', { name: 'Notebook File' })).toHaveCount(0);
});

test('every routed message found through the Guide’s search opens its section', async ({ page }) => {
  await page.goto('/');
  for (const [message, path] of MESSAGE_LINKS) {
    const [article, section] = path.split('/');
    await openGuideArticle(page, message, articleTitle(article));
    await expect(page.locator(`[data-section="${section}"]`), message).toBeInViewport();
  }
});

test('Explain beside a refused integral opens its section, with or without a Guide tab', async ({ page }) => {
  await page.goto('/');
  let alert = await refuseIndependentIntegral(page);
  await expect(guideTabs(page)).toHaveCount(0);
  await alert.getByRole('button', { name: 'Explain' }).click();
  await expectGuideAt(page, 'integration-help', 'syntax');

  await openGuideArticle(page, 'Save, reopen and verify a derivation', articleTitle('derivation'));
  alert = await refuseIndependentIntegral(page);
  await alert.getByRole('button', { name: 'Explain' }).click();
  await expectGuideAt(page, 'integration-help', 'syntax');
  await expect(guideTabs(page)).toHaveCount(1);
});

test('Explain beside the singular History notice opens its section', async ({ page }) => {
  await seedOneIncompatibleHistoryRecord(page);
  await page.goto('/');
  const notice = page.getByTestId('app-notice');
  await expect(notice).toContainText('1 incompatible History record was removed.');
  await notice.getByRole('button', { name: 'Explain' }).click();
  await expectGuideAt(page, 'history', 'notices');
});

test('Explain beside invalid surface bounds opens its section', async ({ page }) => {
  await page.goto('/');
  await openGuideArticle(page, 'A wave in two directions', articleTitle('surfaces'));
  await launchGuideExample(page, 'wave');
  const graph = page.getByTestId('graph-page').filter({ visible: true });
  await graph.getByRole('button', { name: 'Expand surface bounds' }).click();
  const xMin = graph.getByRole('region', { name: 'Surface domain' }).getByLabel('x min');
  await xMin.fill('100');
  await xMin.press('Enter');
  const alert = graph.getByRole('alert').filter({ hasText: 'Bounds must be finite' });
  await alert.getByRole('button', { name: 'Explain' }).click();
  await expectGuideAt(page, 'graph-help', 'bounds');
});

test('Explain beside a saved file for another problem opens its section', async ({ page }, info) => {
  await page.goto('/');
  await openGuideArticle(page, 'Recognize the same derivative', articleTitle('primitive'));
  await launchGuideExample(page, 'rational');
  const workspace = page.getByTestId('new-integration-page').filter({ visible: true });
  await workspace.getByRole('button', { name: 'Integrate', exact: true }).click();
  const save = workspace.getByRole('button', { name: 'Export derivation' });
  await expect(save).toBeEnabled({ timeout: 60_000 });
  const pending = page.waitForEvent('download');
  await save.click();
  const path = info.outputPath('original.json');
  await (await pending).saveAs(path);
  await setMathFieldLatex(page, String.raw`\int x^2\,dx`, 'new-integration-editor');
  await workspace.getByRole('button', { name: 'Verify against current problem' }).click();
  await page.getByTestId('integration-artifact-file').setInputFiles(path);
  const status = workspace.locator(':scope > p[role="status"]');
  await expect(status).toContainText('saved integrand differs');
  await status.getByRole('button', { name: 'Explain' }).click();
  await expectGuideAt(page, 'derivation', 'walkthrough');
});

test('Explain links fit beside their messages on a 360 px touch phone', async ({ browser }, info) => {
  const context = await browser.newContext({ viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  await seedOneIncompatibleHistoryRecord(page);
  await page.goto('/');
  const fits = async (container: Locator, name: string) => {
    const explain = container.getByRole('button', { name: 'Explain' });
    await expect(explain, name).toBeInViewport();
    const widths = await container.evaluate(element => [element.scrollWidth, element.clientWidth]);
    expect(widths[0], `${name} overflows`).toBeLessThanOrEqual(widths[1] + 1);
    await container.screenshot({ path: info.outputPath(`${name}.png`) });
  };
  await fits(page.getByTestId('app-notice'), 'history-notice');
  await page.getByTestId('app-notice').getByRole('button', { name: 'Dismiss' }).click();
  await fits(await refuseIndependentIntegral(page), 'integration-refusal');
  await context.close();
});
