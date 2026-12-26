// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { choose, openTab, setMathFieldLatex } from './helpers';

// APP-FRAME1 F3: the Graphing page on a computer. The graph has most of the window, and Analyze stands beside it.

async function openGraph(page: Page, latex: string) {
  await page.goto('/'); await openTab(page, 'Graphing'); const field = page.locator('.graph-expression-rail math-field').first();
  await setMathFieldLatex(page, latex, (await field.getAttribute('data-testid'))!); await expect(page.locator('.graph-status')).toContainText('Ready');
}
const share = (page: Page) => page.locator('.graph-viewport-panel').evaluate((element) => { const { width, height } = element.getBoundingClientRect(); return width * height / (innerWidth * innerHeight); });
/** The graph's limits as it holds them: left, right, bottom, top. */
const limits = async (page: Page) => (await page.getByTestId('graph-viewport').getAttribute('data-viewport'))!.split(',').map(Number);
const analyze = (page: Page) => page.getByRole('complementary', { name: 'Analyze graph' });

test('the graph has at least three fifths of a computer window', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 810 }); await openGraph(page, 'y=x^2');
  expect(await share(page)).toBeGreaterThanOrEqual(0.6);
  // Nothing is left empty around the page.
  const around = await page.getByTestId('graph-page').evaluate((element) => { const box = element.getBoundingClientRect(); return [box.left, innerWidth - box.right, innerHeight - box.bottom]; });
  for (const gap of around) expect(Math.abs(gap)).toBeLessThanOrEqual(1);
});

test('Analyze stands beside the graph, keeps its left and right limits, and gives the exact view back', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 810 }); await openGraph(page, 'y=x^2-4');
  const map = page.getByTestId('graph-viewport'); const start = (await map.boundingBox())!;
  await page.mouse.move(start.x + 200, start.y + 200); await page.mouse.wheel(0, -240); await page.waitForTimeout(500);
  const before = await limits(page); const wide = (await map.boundingBox())!;
  await page.getByRole('button', { name: 'Analyze', exact: true }).click(); await expect(analyze(page)).toBeVisible();
  await expect.poll(async () => (await map.boundingBox())!.width).toBeLessThan(wide.width - 250);
  const box = (await map.boundingBox())!; expect(box.x + box.width).toBeLessThanOrEqual((await analyze(page).boundingBox())!.x + 1);
  await expect.poll(async () => (await limits(page)).slice(0, 2)).toEqual(before.slice(0, 2));
  await page.getByRole('button', { name: 'Close Analyze' }).click(); await expect(analyze(page)).toHaveCount(0);
  // The same view: at most the last binary digit of a height differs, far below a pixel.
  await expect.poll(async () => Math.max(...(await limits(page)).map((value, index) => Math.abs(value - before[index]!)))).toBeLessThan(1e-12);
});

test('the line beside Analyze is dragged, stepped with the keys and put back with a double-click', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 810 }); await openGraph(page, 'y=x^2-4');
  await page.getByRole('button', { name: 'Analyze', exact: true }).click(); const line = page.getByRole('separator', { name: 'Resize Analyze panel' });
  const width = async () => Math.round((await analyze(page).boundingBox())!.width); const first = await width(); const box = (await line.boundingBox())!;
  const at = { x: box.x + box.width / 2, y: box.y + box.height / 2 }; await page.mouse.move(at.x, at.y); await page.mouse.down(); await page.mouse.move(at.x - 90, at.y, { steps: 5 }); await page.mouse.up();
  await expect.poll(width).toBeGreaterThan(first + 80); const dragged = await width();
  await line.focus(); await page.keyboard.press('ArrowLeft'); await expect.poll(width).not.toBe(dragged);
  await line.dblclick(); await expect.poll(width).toBe(first);
  // However far it is dragged, a graph stays.
  await page.setViewportSize({ width: 960, height: 700 }); const now = (await line.boundingBox())!; await page.mouse.move(now.x + now.width / 2, now.y + 200); await page.mouse.down(); await page.mouse.move(10, now.y + 200, { steps: 5 }); await page.mouse.up();
  expect((await page.locator('.graph-viewport-panel').boundingBox())!.width).toBeGreaterThanOrEqual(240);
});

test('in a small window, opening Analyze puts the list away', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 810 }); await openGraph(page, 'y=x^2-4'); await page.setViewportSize({ width: 768, height: 1024 });
  const open = page.getByRole('button', { name: 'Expand expression rail' }); await open.click();
  await expect(page.locator('.graph-expression-rail math-field').first()).toBeVisible();
  await page.getByRole('button', { name: 'Analyze', exact: true }).click(); await expect(analyze(page)).toBeVisible();
  await expect(open).toBeVisible(); expect((await page.locator('.graph-viewport-panel').boundingBox())!.width).toBeGreaterThanOrEqual(320);
});

test('the choice of a complex map stands in the toolbar, and only with a complex map', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 810 }); await openGraph(page, 'w=z^2-1'); const display = page.getByRole('combobox', { name: 'Complex map display' });
  await expect(page.getByRole('button', { name: 'Complex', exact: true })).toHaveAttribute('aria-pressed', 'true'); await expect(display).toHaveAttribute('value', 'domain-coloring');
  await choose(display, 'components'); await page.getByRole('button', { name: 'Both', exact: true }).click(); await expect(display).toHaveAttribute('value', 'components');
  await expect(page.locator('.graph-page-footer .graph-complex-said')).toContainText('Holomorphic');
  await page.getByRole('button', { name: 'Real', exact: true }).click(); await expect(display).toHaveCount(0); await expect(page.locator('.graph-complex-said')).toHaveCount(0);
});

test('a marker of Analyze stands at its own place, in Real and in Both', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 810 }); await openGraph(page, 'y=x^2-4'); await page.getByRole('button', { name: 'Analyze', exact: true }).click();
  for (const mode of ['Real', 'Both']) {
    await page.getByRole('button', { name: mode, exact: true }).click(); await page.waitForTimeout(400); await page.locator('.graph-feature-card', { hasText: 'x = 2' }).first().hover();
    const mark = page.locator('.graph-analysis-marker.is-preview i'); await expect(mark).toHaveCount(1);
    const { x, y, width, height } = (await mark.boundingBox())!; const map = (await page.getByTestId('graph-viewport').boundingBox())!; const [left, right] = await limits(page);
    expect(Math.abs(x + width / 2 - (map.x + (2 - left!) / (right! - left!) * map.width)), mode).toBeLessThanOrEqual(1.5);
    // The root is on the axis, which is the middle of a new graph.
    expect(Math.abs(y + height / 2 - (map.y + map.height / 2)), `${mode}, up and down`).toBeLessThanOrEqual(1.5); await page.mouse.move(700, 5);
  }
});
