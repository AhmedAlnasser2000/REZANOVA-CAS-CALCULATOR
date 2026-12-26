// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { choose, openTab } from './helpers';

// The space around a 3D graph as it is really drawn: the sky over the ground, lines that end at the horizon, and a
// choice that the graph keeps and the app remembers (APP-FRAME1 F3b).

const host = (page: Page) => page.getByTestId('graph-three-viewport');
const themes = (page: Page) => page.getByRole('combobox', { name: 'Graph theme' });
const errors = new WeakMap<Page, string[]>();

async function openIn3D(page: Page, latex: string) {
  const seen: string[] = []; errors.set(page, seen); page.on('pageerror', (error) => seen.push(error.message)); page.on('console', (message) => { if (message.type() === 'error') seen.push(message.text()); });
  await page.goto('/'); await openTab(page, 'Graphing');
  if (latex) await page.locator('math-field').last().evaluate((element, value) => { const field = element as HTMLElement & { setValue: (source: string) => void }; field.setValue(value); field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); field.blur(); }, latex);
  await page.waitForTimeout(400); await page.getByRole('button', { name: '3D', exact: true }).click(); await expect(host(page)).toHaveAttribute('data-ready', 'true'); await expect(host(page)).toHaveAttribute('data-camera-position', /.+/u); await page.waitForTimeout(500);
}
/** The mean colour of a small patch of the picture, and how much it varies, at shares of its width and height. */
async function patches(page: Page, places: Array<[number, number]>) {
  await page.waitForTimeout(250); const picture = (await host(page).screenshot()).toString('base64');
  return page.evaluate(async ([source, spots]) => {
    const image = new Image(); image.src = `data:image/png;base64,${source}`; await image.decode(); const canvas = document.createElement('canvas'); canvas.width = image.width; canvas.height = image.height; const paint = canvas.getContext('2d')!; paint.drawImage(image, 0, 0);
    return spots.map(([x, y]) => { const { data } = paint.getImageData(Math.round(x * image.width) - 20, Math.round(y * image.height) - 10, 40, 20); const mean = [0, 0, 0]; const low = [255, 255, 255]; const high = [0, 0, 0];
      for (let at = 0; at < data.length; at += 4) for (let c = 0; c < 3; c += 1) { mean[c]! += data[at + c]! / (data.length / 4); low[c] = Math.min(low[c]!, data[at + c]!); high[c] = Math.max(high[c]!, data[at + c]!); }
      return { mean, varies: Math.max(...high.map((value, c) => value - low[c]!)) }; });
  }, [picture, places] as const);
}
const bright = ([r, g, b]: number[]) => 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
const SKY: [number, number] = [0.2, 0.05]; const GROUND: [number, number] = [0.12, 0.9];

test.describe('3D spaces @gpu', () => {
  test.use({ viewport: { width: 1200, height: 760 } });
  test.afterEach(({ page }) => { expect(errors.get(page)).toEqual([]); });

  test('a new graph stands in Studio, low enough to see the sky, and each space has its own sky and ground', async ({ page }) => {
    await openIn3D(page, String.raw`z=\sin(x)\cos(y)`); await expect(host(page)).toHaveAttribute('data-space', 'studio');
    const looks: Record<string, number[][]> = {};
    for (const space of ['studio', 'day', 'evening', 'dark']) { await choose(themes(page), space); await expect(host(page)).toHaveAttribute('data-space', space); looks[space] = (await patches(page, [SKY, GROUND])).map(({ mean }) => mean); }
    const [daySky, dayGround] = looks.day!; expect(daySky![2]).toBeGreaterThan(daySky![0]! + 15); expect(dayGround![0]).toBeGreaterThan(dayGround![2]!); expect(bright(daySky!)).toBeGreaterThan(bright(dayGround!) + 40);
    const [red, green, blue] = looks.evening![0]!; expect(blue!).toBeGreaterThan(green! + 15); expect(red!).toBeGreaterThan(green!); expect(bright(looks.evening![0]!)).toBeLessThan(bright(daySky!) - 40); expect(bright(looks.dark![0]!)).toBeLessThan(45); expect(bright(looks.studio![1]!)).toBeGreaterThan(bright(looks.dark![1]!) + 15);
  });

  test('the ground has lines to the horizon, the sky has none, and None clears them', async ({ page }) => {
    await openIn3D(page, ''); await choose(themes(page), 'day'); let [sky, ground] = await patches(page, [SKY, GROUND]); expect(ground!.varies, `${sky!.varies}`).toBeGreaterThan(sky!.varies + 10);
    await page.getByRole('button', { name: 'Grid & Axes' }).click(); await page.getByRole('button', { name: 'None', exact: true }).click(); await page.keyboard.press('Escape'); [ground] = await patches(page, [GROUND]); expect(ground!.varies).toBeLessThan(8);
    // Without perspective there is no horizon: one plain colour.
    await page.getByRole('button', { name: 'Perspective', exact: true }).click(); [sky, ground] = await patches(page, [SKY, GROUND]); sky!.mean.forEach((value, c) => expect(Math.abs(value - ground!.mean[c]!)).toBeLessThan(2));
    // From below the ground the sky is what lies behind it.
    await page.getByRole('button', { name: 'Perspective', exact: true }).click(); await page.getByRole('button', { name: 'Look from the bottom' }).click(); await page.waitForTimeout(700); const [above] = await patches(page, [[0.4, 0.5]]); expect(above!.mean[2]).toBeGreaterThan(above!.mean[0]! + 40);
  });

  test('the sky keeps its colour down to the ground, unless a light line is asked for, which every graph and a restart keep', async ({ page }) => {
    await openIn3D(page, ''); await choose(themes(page), 'day');
    // The brightness of the sky from its top to the ground, one row of pixels after the other.
    const sky = async () => { const rows = await patches(page, Array.from({ length: 40 }, (_, at): [number, number] => [0.12, 0.02 + at * 0.008])); const all = rows.map(({ mean }) => bright(mean)); const edge = all.findIndex((value, at) => at > 0 && value < all[at - 1]! - 12); expect(edge).toBeGreaterThan(8); return Math.max(...all.slice(0, edge)) - all[0]!; };
    const line = page.getByRole('checkbox', { name: 'Horizon line' }); const plain = await sky(); expect(plain).toBeLessThan(25);
    await page.getByRole('button', { name: 'Grid & Axes' }).click(); await expect(line).not.toBeChecked(); await line.click(); await expect(line).toBeChecked(); await page.keyboard.press('Escape'); expect(await sky()).toBeGreaterThan(plain + 15); await page.waitForTimeout(1200);
    await page.reload(); await openTab(page, 'Graphing'); await page.getByRole('button', { name: '3D', exact: true }).click(); await page.getByRole('button', { name: 'Grid & Axes' }).click(); await expect(line).toBeChecked();
  });

  test('the choice survives a restart, holds for the next graph, and leaves the 2D background alone', async ({ page }) => {
    await openIn3D(page, String.raw`z=xy`); await choose(themes(page), 'evening'); await page.getByRole('button', { name: '2D', exact: true }).click(); await expect(themes(page)).toContainText('Technical');
    await page.getByRole('button', { name: '3D', exact: true }).click(); await expect(host(page)).toHaveAttribute('data-space', 'evening'); await page.waitForTimeout(1200);
    await page.reload(); await openTab(page, 'Graphing'); await page.getByRole('button', { name: '3D', exact: true }).click(); await expect(host(page)).toHaveAttribute('data-space', 'evening'); await expect(themes(page)).toContainText('Evening');
  });

  test('the lines stay as clear far from 0 as near it', async ({ page }) => {
    await openIn3D(page, String.raw`z=0`); await choose(themes(page), 'day'); await page.getByRole('button', { name: /surface bounds/iu }).first().click().catch(() => undefined);
    const far = [['x min', '1000000'], ['x max', '1000020'], ['y min', '1000000'], ['y max', '1000012']] as const;
    // Raised in an order that keeps every minimum below its maximum.
    for (const name of ['x max', 'x min', 'y max', 'y min']) { const field = page.getByRole('spinbutton', { name: new RegExp(`${name}`, 'iu') }).or(page.getByLabel(new RegExp(`${name}`, 'iu'))).first(); await field.fill(far.find(([one]) => one === name)![1]); await field.press('Enter'); await page.waitForTimeout(200); }
    await page.waitForTimeout(800); await page.getByRole('button', { name: 'Back to the first view' }).click(); await page.waitForTimeout(800); const x = Number((await host(page).getAttribute('data-camera-target'))!.split(',')[0]); expect(x).toBeGreaterThan(999_000);
    const [ground] = await patches(page, [GROUND]); expect(ground!.varies).toBeGreaterThan(14);
  });
});
