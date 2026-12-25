// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE8: the Guide's graph pictures and its live parabola.
// The pictures are made ahead of time from what Graphing draws: each example is opened in a Graph tab (standard
// rendering, so implicit curves and regions are drawn as SVG), and its drawing is read back as picture data. With
// GUIDE8_PICTURES_WRITE=1 the data is written to src/lib/guide/pictures; otherwise it must equal what is stored.

import { readFileSync, writeFileSync } from 'node:fs';
import { devices, expect, test, type Page } from '@playwright/test';
import { GUIDE_ARTICLES } from '../src/lib/guide/content';
import { GUIDE_PICTURE_IDS } from '../src/lib/guide/pictures';
import { extractGuidePicture } from './guide8/picture-extract';
import { launchGuideExample, openGuideArticle, openTab } from './helpers';

const pictureFile = (id: string) => `src/lib/guide/pictures/${id}.picture.json`;
/** Examples whose article refers to the curve's asymptotes: drawn with Asymptotes set to Always (Auto shows them only
 * while the curve is selected). */
const ASYMPTOTES_SHOWN = new Set(['poles']);

async function standardRendering(page: Page) {
  await openTab(page, 'Settings');
  await page.getByTestId('settings-category-graphing').click();
  await page.getByRole('group', { name: 'GPU rendering' }).getByRole('button', { name: 'Off', exact: true }).click();
}

/** The drawing once two reads a moment apart agree (the last refinement has landed). */
async function settledPicture(page: Page, id: string) {
  let previous = '';
  for (let attempt = 0; attempt < 20; attempt += 1) {
    const current = JSON.stringify(await extractGuidePicture(page, id));
    if (current === previous) return JSON.parse(current) as unknown;
    previous = current;
    await page.waitForTimeout(500);
  }
  throw new Error(`the drawing of ${id} did not settle`);
}

test('each picture is what Graphing draws', async ({ page }) => {
  test.setTimeout(300_000);
  // The window in which the graph has the pictures' size, 852 by 504.
  await page.setViewportSize({ width: 1210, height: 653 });
  await page.goto('/');
  await standardRendering(page);
  for (const id of GUIDE_PICTURE_IDS) {
    const article = GUIDE_ARTICLES.find((candidate) => candidate.examples.some((example) => example.id === id))!;
    const example = article.examples.find((candidate) => candidate.id === id)!;
    await openGuideArticle(page, example.title, article.title);
    await launchGuideExample(page, id);
    if (ASYMPTOTES_SHOWN.has(id)) {
      const graph = page.getByTestId('graph-page').filter({ visible: true });
      await graph.getByRole('button', { name: 'Show item options' }).first().click();
      await graph.getByRole('group', { name: 'Asymptotes' }).getByRole('button', { name: 'Always', exact: true }).click();
    }
    await expect(page.getByTestId('graph-page').filter({ visible: true }).locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
    if (process.env.GUIDE8_PICTURES_WRITE) {
      writeFileSync(pictureFile(id), `${JSON.stringify(await settledPicture(page, id))}\n`);
      continue;
    }
    // On a busy computer a drawing can pause before its last part, so it is compared until it matches.
    await expect.poll(() => extractGuidePicture(page, id), {
      message: `${id}: Graphing now draws something else; regenerate with GUIDE8_PICTURES_WRITE=1`, timeout: 60_000,
    }).toEqual(JSON.parse(readFileSync(pictureFile(id), 'utf8')));
  }
});

// The live parabola (design 5.1): tried in place, held in memory only, never started by reading.

const GRAPH_ARTICLE = 'Draw a graph and vary a parameter';
const CURVE_FIELD = 'graph-expression-editor-guide.live.parabola.item.2';
const card = (page: Page) => page.locator('[data-section="parabola"]');
const live = (page: Page) => page.getByTestId('guide-live-graph');
const curvePath = (page: Page) => live(page).locator('[data-testid="graph-scene-paths"] path').first();
const aValue = (page: Page) => live(page).getByRole('slider', { name: 'a slider' });

async function openParabola(page: Page) {
  await openGuideArticle(page, 'From two crossings to one touch', GRAPH_ARTICLE);
  await card(page).scrollIntoViewIfNeeded();
}

/** Drawn and settled. The status reads Ready before the first drawing too (as a Graph tab's does), so the curve is
 * waited for first. */
async function ready(page: Page) {
  // A crash screen fails at once, with its message (a result released twice once showed it here; GUIDE8 fixed it).
  const crash = page.getByRole('heading', { name: 'Something went wrong' });
  await expect(curvePath(page).or(crash)).toBeVisible({ timeout: 60_000 });
  const message = await page.evaluate(() => document.querySelector('[role="alert"] details pre')?.textContent ?? '');
  await expect(crash, message).toHaveCount(0);
  await expect(curvePath(page)).toHaveAttribute('d', /L/u, { timeout: 60_000 });
  await expect(live(page).getByTestId('guide-live-graph-status')).toContainText('Ready', { timeout: 60_000 });
}

async function tryIt(page: Page) {
  await card(page).getByRole('button', { name: 'Try it here', exact: true }).click();
  await ready(page);
}

async function setA(page: Page, value: number) {
  const box = live(page).getByRole('spinbutton', { name: 'a value' });
  await box.fill(String(value));
  await box.press('Enter');
}

async function setCurve(page: Page, latex: string) {
  await page.getByTestId(CURVE_FIELD).evaluate((field, value) => {
    (field as HTMLElement & { setValue(latex: string): void }).setValue(value);
    field.dispatchEvent(new Event('input', { bubbles: true }));
  }, latex);
}

const latexOf = (field: ReturnType<Page['locator']>) => field
  .evaluate((element) => (element as HTMLElement & { getValue(format: string): string }).getValue('latex'));
const curveLatex = (page: Page) => latexOf(page.getByTestId(CURVE_FIELD));

/** The curve's lowest point on screen (its vertex): the same parabola sampled at another density has the same one. */
async function vertex(page: Page) {
  const d = await curvePath(page).getAttribute('d') ?? '';
  const points = [...d.matchAll(/[ML](-?[\d.]+) (-?[\d.]+)/gu)].map((match) => ({ x: Number(match[1]), y: Number(match[2]) }));
  return points.reduce((lowest, point) => (point.y > lowest.y ? point : lowest));
}

async function expectVertexNear(page: Page, expected: { x: number; y: number }) {
  await expect.poll(async () => {
    const at = await vertex(page);
    return Math.abs(at.x - expected.x) <= 4 && Math.abs(at.y - expected.y) <= 2;
  }).toBe(true);
}

/** Every Graph sampling or analysis worker the page has started. */
function graphWorkers(page: Page) {
  const started: string[] = [];
  page.on('worker', (worker) => { if (/graph-(sampling|analysis)/u.test(worker.url())) started.push(worker.url()); });
  return started;
}

const storage = (page: Page) => page.evaluate(() => Object.fromEntries(Object.keys(localStorage).sort()
  .filter((key) => key !== 'rezanova.guide.reading.v1').map((key) => [key, localStorage.getItem(key)])));

test.describe('the live parabola', () => {
  test('reading the graph article starts no computation, and shows the pictures', async ({ page }) => {
    const workers = graphWorkers(page);
    await page.goto('/');
    await openParabola(page);
    await expect(page.getByRole('img', { name: /touching the x-axis once/u })).toBeVisible();
    await expect(page.locator('[data-section="points"]').getByRole('img')).toBeVisible();
    await page.getByTestId('guide-page-main').evaluate((main) => { main.scrollTop = main.scrollHeight; });
    await page.waitForTimeout(1500);
    expect(workers).toEqual([]);
    await expect(live(page)).toHaveCount(0);
  });

  test('Try it here draws; the slider and a row edit redraw; Reset restores a = 2 and the rows; Close stops it', async ({ page }) => {
    await page.goto('/');
    await openParabola(page);
    await tryIt(page);
    await expect(card(page).getByRole('img')).toHaveCount(0);
    const atTwo = await vertex(page);
    await setA(page, 3);
    await expect.poll(async () => (await vertex(page)).x).not.toBe(atTwo.x);
    await ready(page);
    const atThree = await curvePath(page).getAttribute('d');
    await setCurve(page, 'y=x^2+ax+3');
    await expect.poll(() => curvePath(page).getAttribute('d')).not.toBe(atThree);
    await live(page).getByRole('button', { name: 'Reset', exact: true }).click();
    await ready(page);
    await expect(aValue(page)).toHaveValue('2');
    expect(await curveLatex(page)).toBe('y=x^2+ax+1');
    await expectVertexNear(page, atTwo);
    await live(page).getByRole('button', { name: 'Close', exact: true }).click();
    await expect(live(page)).toHaveCount(0);
    await expect(card(page).getByRole('button', { name: 'Try it here', exact: true })).toBeFocused();
    await expect(card(page).getByRole('img')).toBeVisible();
  });

  test('Reset while a sample is in flight: what is drawn afterwards is a = 2', async ({ page }) => {
    await page.goto('/');
    await openParabola(page);
    await tryIt(page);
    const atTwo = await vertex(page);
    await setA(page, -3);
    await live(page).getByRole('button', { name: 'Reset', exact: true }).click();
    await ready(page);
    await page.waitForTimeout(1000);
    await expectVertexNear(page, atTwo);
    await expect(aValue(page)).toHaveValue('2');
  });

  test('leaving the article mid-run: no error, and nothing is drawn elsewhere', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(String(error)));
    await page.goto('/');
    await openParabola(page);
    await card(page).getByRole('button', { name: 'Try it here', exact: true }).click();
    await setA(page, 3);
    await page.getByRole('button', { name: '← Back' }).click();
    await expect(live(page)).toHaveCount(0);
    await openGuideArticle(page, 'Curves, regions and piecewise functions', 'Curves, regions and piecewise functions');
    await page.waitForTimeout(1500);
    await expect(page.locator('[data-testid="graph-scene-paths"]')).toHaveCount(0);
    expect(errors).toEqual([]);
  });

  test('edits stay across tabs and clear on reload; Open in New Tab carries them and leaves other tabs alone', async ({ page }) => {
    await page.goto('/');
    await openParabola(page);
    await tryIt(page);
    await setA(page, 3);
    await setCurve(page, 'y=x^2+ax+2');
    await ready(page);
    // Another tab and back: the card is closed, and Try it here brings the edits back.
    await page.locator('.workspace-tab[data-workspace-kind="new-equation"] [role="tab"]').first().click();
    await page.locator('.workspace-tab[data-workspace-kind="guide-page"] [role="tab"]').first().click();
    await openParabola(page);
    await tryIt(page);
    await expect(aValue(page)).toHaveValue('3');
    expect(await curveLatex(page)).toBe('y=x^2+ax+2');
    // Open in New Tab: one more tab, holding the current rows and a.
    const tabs = await page.locator('.workspace-tab').count();
    await live(page).getByRole('button', { name: 'Open in New Tab', exact: true }).click();
    await expect(page.locator('.workspace-tab')).toHaveCount(tabs + 1);
    const graph = page.getByTestId('graph-page').filter({ visible: true });
    await expect(graph.locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
    await expect(graph.getByRole('slider', { name: 'a slider' })).toHaveValue('3');
    expect(await latexOf(graph.locator('math-field').nth(1))).toBe('y=x^2+ax+2');
    await expect(page.locator('.workspace-tab[data-workspace-kind="new-equation"]')).toHaveCount(1);
    // A reload clears the practice.
    await page.reload();
    await openParabola(page);
    await tryIt(page);
    await expect(aValue(page)).toHaveValue('2');
  });

  test('a Graph tab that was drawing is Ready again after practice', async ({ page }) => {
    await page.goto('/');
    await openGuideArticle(page, 'A gap that should stay open', 'Trace, analyze and interpret a marker');
    await launchGuideExample(page, 'poles');
    const graph = page.getByTestId('graph-page').filter({ visible: true });
    await expect(graph.locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
    await page.locator('.workspace-tab[data-workspace-kind="guide-page"] [role="tab"]').first().click();
    await openParabola(page);
    await tryIt(page);
    for (const value of [1, 0, -1, -2]) await setA(page, value);
    await page.locator('.workspace-tab[data-workspace-kind="graphing"] [role="tab"]').first().click();
    await expect(graph.locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
    await expect(graph.locator('[data-testid="graph-scene-paths"] path').first()).toHaveAttribute('d', /L/u);
  });

  test('practice leaves storage as it was, apart from the reading position', async ({ page }) => {
    await page.goto('/');
    await openParabola(page);
    await page.waitForTimeout(1000);
    const before = await storage(page);
    await tryIt(page);
    await setA(page, 3);
    await setCurve(page, 'y=x^2+ax+5');
    await ready(page);
    await live(page).getByRole('button', { name: 'Reset', exact: true }).click();
    await ready(page);
    await live(page).getByRole('button', { name: 'Close', exact: true }).click();
    await page.waitForTimeout(1500);
    expect(await storage(page)).toEqual(before);
  });
});

test.describe('the live parabola on a 360 px touch phone', () => {
  test.use({ viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true, userAgent: devices['Pixel 7'].userAgent });

  test('a swipe over the graph scrolls the article, a tapped row opens the keyboard, and the controls fit', async ({ page, context }) => {
    await page.goto('/');
    await openParabola(page);
    await tryIt(page);
    for (const name of ['Reset', 'Open in New Tab', 'Close']) {
      const box = (await live(page).getByRole('button', { name, exact: true }).boundingBox())!;
      expect(box.x + box.width, name).toBeLessThanOrEqual(360);
    }
    const view = page.getByTestId('graph-viewport').filter({ visible: true });
    await view.scrollIntoViewIfNeeded();
    const main = page.getByTestId('guide-page-main');
    const before = await main.evaluate((element) => element.scrollTop);
    const box = (await view.boundingBox())!;
    const x = box.x + box.width / 2; const y = box.y + box.height * 0.75;
    const touch = await context.newCDPSession(page);
    await touch.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y, id: 1 }] });
    for (let step = 1; step <= 10; step += 1) {
      await touch.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x, y: y - step * 15, id: 1 }] });
      await page.waitForTimeout(16);
    }
    await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    await expect.poll(() => main.evaluate((element) => element.scrollTop)).toBeGreaterThan(before + 40);
    await page.getByTestId(CURVE_FIELD).tap();
    await expect(page.locator('.ML__keyboard .MLK__layer.is-visible')).toBeVisible();
  });
});
