// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';

// The numbers of the axes as a person meets them: a real mouse, wheel and fingers (GRAPH-TRUTH1 T3). That every number
// is exactly the number of its line is checked in src/lib/graphing/axes/axes.test.ts; here the drawn page is measured.

type Shown = { text: string; x: number; y: number; left: number; right: number; top: number; bottom: number; opacity: number };
const errors = new WeakMap<Page, string[]>();
const graph = (page: Page) => page.getByTestId('graph-viewport');

async function openGraph(page: Page, latex: string, inView = true) {
  const seen: string[] = []; errors.set(page, seen); page.setDefaultTimeout(8000); page.on('pageerror', (error) => seen.push(error.message));
  await page.goto('/'); await page.getByTestId('workspace-tab-add-menu').click(); await page.getByRole('menuitem', { name: 'New Graph' }).click();
  await type(page, latex, inView);
}
async function type(page: Page, latex: string, inView = true) {
  const field = page.locator('.graph-expression-rail math-field').last(); await expect(page.locator('.graph-toolbar')).toBeVisible(); await page.waitForTimeout(150);
  if (!await field.isVisible()) await page.getByRole('button', { name: 'Expand expression rail' }).click();
  await field.evaluate((element, value) => {
    const math = element as HTMLElement & { setValue: (source: string) => void }; math.focus(); math.setValue(value);
    math.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); math.blur();
  }, latex);
  if (inView) await expect(page.locator('[data-testid="graph-scene-paths"] path').first()).toHaveAttribute('d', /L/u); else await page.waitForTimeout(500);
}
/** The numbers as they stand on the page. */
const numbers = (page: Page) => page.evaluate(() => [...document.querySelectorAll<SVGTextElement>('[data-testid="graph-scene-grid-labels"] text')].map((node): Shown => {
  const { left, right, top, bottom } = node.getBoundingClientRect();
  return { text: node.dataset.written!.split('|')[0]!, x: Number(node.getAttribute('x')), y: Number(node.getAttribute('y')), left, right, top, bottom, opacity: Number(node.style.opacity || 1) };
}));
const texts = async (page: Page) => (await numbers(page)).map(({ text }) => text);
async function chooseAxis(page: Page, axis: 'x' | 'y', name: 'Plain numbers' | 'Multiples of π') {
  await page.getByRole('button', { name: 'Grid & Axes', exact: true }).click();
  await page.getByRole('group', { name: `Numbers on the ${axis} axis` }).getByRole('button', { name }).click(); await page.getByRole('button', { name: 'Close grid settings' }).click();
}
async function wheel(page: Page, by: number, times: number, fx = 0.5, fy = 0.5) {
  const box = (await graph(page).boundingBox())!; await page.mouse.move(box.x + box.width * fx, box.y + box.height * fy);
  for (let step = 0; step < times; step += 1) { await page.mouse.wheel(0, by); await page.waitForTimeout(16); }
}
/** Numbers that touch each other, a thing on the graph, or the edge of the picture. */
const collisions = (page: Page) => page.evaluate(() => {
  const host = document.querySelector('[data-testid="graph-viewport"]')!; const frame = host.getBoundingClientRect();
  // The letters of a font leave room above and below the digits; what counts is the digits, raised ones included.
  const ink = (node: SVGTextElement) => { const { left, right } = node.getBoundingClientRect(); const base = frame.top + Number(node.getAttribute('y')); const raised = node.querySelector('.graph-axis-number-raised') ? 3 : 0; return new DOMRect(left, base - 9 - raised, right - left, 10 + raised); };
  const all = [...document.querySelectorAll<SVGTextElement>('[data-testid="graph-scene-grid-labels"] text')].map((node) => ({ name: node.dataset.written!, box: ink(node) }));
  const things = [...(host.closest('.graph-viewport-panel') ?? host).querySelectorAll<HTMLElement>('[data-covers-graph]')].filter((element) => element.checkVisibility()).map((element) => ({ name: element.className, box: element.getBoundingClientRect() }));
  const meet = (a: DOMRect, b: DOMRect) => Math.min(a.right, b.right) - Math.max(a.left, b.left) > 0.5 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 0.5;
  return all.flatMap((one, index) => [
    ...[...all.slice(index + 1), ...things].filter((other) => meet(one.box, other.box)).map((other) => `${one.name} × ${other.name}`),
    ...(one.box.left < frame.left || one.box.right > frame.right || one.box.top < frame.top - 1 || one.box.bottom > frame.bottom + 1 ? [`${one.name} leaves the picture`] : []),
  ]);
});

test.afterEach(({ page }) => { expect(errors.get(page) ?? []).toEqual([]); });

test('the choice for each axis is made on the graph or in Settings and survives a reload', async ({ page }) => {
  await openGraph(page, String.raw`y=2\sin(x)`); expect(await texts(page)).toEqual(expect.arrayContaining(['−10', '10', '4'])); const curve = await page.locator('[data-testid="graph-scene-paths"] path').first().getAttribute('d');
  await chooseAxis(page, 'x', 'Multiples of π'); await expect.poll(() => texts(page)).toEqual(expect.arrayContaining(['−π', 'π', '2π', '4']));
  expect(await page.locator('[data-testid="graph-scene-paths"] path').first().getAttribute('d')).toBe(curve);
  await page.waitForTimeout(600); await page.reload(); await page.getByTestId('workspace-tab-add-menu').click(); await page.getByRole('menuitem', { name: 'New Graph' }).click(); await type(page, String.raw`y=2\sin(x)`); await expect.poll(() => texts(page)).toEqual(expect.arrayContaining(['π', '2π', '4']));
  await page.getByTestId('workspace-tab-add-menu').click(); await page.getByRole('menuitem', { name: 'Open Settings Page' }).click().catch(() => page.getByRole('button', { name: 'Settings' }).first().click());
  await page.getByTestId('settings-category-graphing').click(); const axes = page.getByTestId('graph-axes-settings');
  await expect(axes.getByRole('group', { name: 'Numbers on the x axis' }).getByRole('button', { name: 'Multiples of π' })).toHaveAttribute('aria-pressed', 'true');
  await axes.getByRole('group', { name: 'Numbers on the x axis' }).getByRole('button', { name: 'Plain numbers' }).click(); await axes.getByRole('group', { name: 'Numbers on the y axis' }).getByRole('button', { name: 'Multiples of π' }).click();
  await page.getByRole('tab', { name: /Untitled Graph/u }).first().click(); await expect.poll(() => texts(page)).toEqual(expect.arrayContaining(['4', 'π', '−π'])); expect((await numbers(page)).filter(({ text }) => text === 'π')).toHaveLength(1);
});

test('no number meets another one, a control or the edge, near and far, with long numbers and powers of ten', async ({ page }) => {
  await openGraph(page, String.raw`y=x^3-3x`); let count = 0; let widest = 0;
  const look = async (where: string) => { await page.waitForTimeout(260); expect(await collisions(page), where).toEqual([]); const now = await numbers(page); count += now.length; widest = Math.max(widest, ...now.map(({ text }) => text.length)); };
  await look('at first'); for (let zoom = 0; zoom < 12; zoom += 1) { await wheel(page, 420, 3); await look(`out ${zoom}`); }
  await page.getByRole('button', { name: 'Auto-Fit' }).click(); for (let zoom = 0; zoom < 14; zoom += 1) { await wheel(page, -420, 3, 0.83, 0.31); await look(`in ${zoom}`); }
  expect(count).toBeGreaterThan(300); expect(widest).toBeGreaterThan(12);
  // Browsers do not agree how wide the thin space between groups of digits is, so it is drawn as a distance.
  expect(await page.evaluate(() => { const all = [...document.querySelectorAll<SVGTextElement>('[data-testid="graph-scene-grid-labels"] text')].filter((node) => node.dataset.written!.includes('\u202f')); return [all.length > 0, all.some((node) => node.textContent!.includes('\u202f') || !node.querySelector('[dx]'))]; })).toEqual([true, false]);
});

test('moving the graph changes no number, and zooming fades them and settles', async ({ page }) => {
  // Opening ends with a zoom to equal axes; its fade is over before the graph is moved.
  await openGraph(page, String.raw`y=\sin(x)`); await page.waitForTimeout(700); const box = (await graph(page).boundingBox())!; const before = new Map((await numbers(page)).map((number) => [number.text, number]));
  await page.mouse.move(box.x + 300, box.y + 330); await page.mouse.down(); const changed: string[] = [];
  for (let step = 1; step <= 24; step += 1) {
    await page.mouse.move(box.x + 300 + step * 5, box.y + 330 - step * 2); await page.waitForTimeout(16); const now = await numbers(page);
    for (const { text, opacity } of now) if (opacity !== 1) changed.push(`${text} fades while moving`);
    // What stood well inside the picture is still there, as it was.
    for (const [text, { left, right }] of before) if (left > box.x + 90 && right < box.x + box.width - 220 && !now.some((number) => number.text === text)) changed.push(`${text} left after ${step}`);
  }
  await page.mouse.up(); expect(changed).toEqual([]);
  let faded = 0; await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  for (let step = 0; step < 30; step += 1) { await page.mouse.wheel(0, 45); await page.waitForTimeout(16); if ((await numbers(page)).some(({ opacity }) => opacity > 0.02 && opacity < 0.98)) faded += 1; }
  expect(faded).toBeGreaterThan(2); await page.waitForTimeout(450); expect((await numbers(page)).every(({ opacity }) => opacity === 1)).toBe(true);
});

test('with reduced motion the numbers change at once', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' }); await openGraph(page, String.raw`y=\sin(x)`); const box = (await graph(page).boundingBox())!; await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  for (let step = 0; step < 24; step += 1) { await page.mouse.wheel(0, 45); await page.waitForTimeout(16); expect((await numbers(page)).every(({ opacity }) => opacity === 1)).toBe(true); }
});

test('numbers stand above the curves, readable on every theme, the faint digits too', async ({ page }) => {
  // A curve that runs straight through the row of numbers under the x axis.
  await openGraph(page, String.raw`y=-0.55`); await wheel(page, 300, 1); await page.waitForTimeout(500);
  expect(await page.evaluate(() => { const [geometry, over] = ['.graph-svg-geometry-canvas', '.graph-svg-numbers-canvas'].map((name) => document.querySelector(`[data-testid="graph-viewport"] ${name}`)!); return Boolean(geometry.compareDocumentPosition(over) & Node.DOCUMENT_POSITION_FOLLOWING); })).toBe(true);
  for (let near = 0; near < 9; near += 1) await wheel(page, -420, 2, 0.83, 0.31);
  await page.waitForTimeout(500); const worst: Record<string, number> = {};
  for (const theme of ['Technical', 'Paper', 'Aurora', 'Luminous']) {
    await page.getByRole('combobox', { name: 'Graph theme' }).selectOption({ label: theme }); await page.waitForTimeout(250);
    worst[theme] = await page.evaluate(() => {
      const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
      const rgb = (colour: string) => { paint.clearRect(0, 0, 1, 1); paint.fillStyle = colour; paint.fillRect(0, 0, 1, 1); return [...paint.getImageData(0, 0, 1, 1).data].slice(0, 3).map((value) => value / 255); };
      const light = (parts: number[]) => { const [r, g, b] = parts.map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4)); return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!; };
      return Math.min(...[...document.querySelectorAll<SVGTSpanElement>('[data-testid="graph-scene-grid-labels"] tspan')].map((part) => {
        const style = getComputedStyle(part); const under = rgb(style.stroke); const over = rgb(style.fill).map((value, index) => value * Number(style.fillOpacity) + under[index]! * (1 - Number(style.fillOpacity)));
        const [a, b] = [light(over), light(under)]; return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      }));
    });
    expect(await page.locator('.graph-axis-number-faint').count()).toBeGreaterThan(0);
  }
  for (const [theme, ratio] of Object.entries(worst)) expect(ratio, theme).toBeGreaterThanOrEqual(4.5);
});

test('zooming in ends where the computer has no numbers in between, says so, and turns back at once', async ({ page }) => {
  await openGraph(page, String.raw`y=x^2`); const width = async () => { const [least, most] = (await graph(page).getAttribute('data-viewport'))!.split(',').map(Number); return most! - least!; };
  await wheel(page, -500, 70, 0.83, 0.31); await expect(page.getByTestId('graph-zoom-limit')).toBeVisible(); await expect(page.getByTestId('graph-zoom-limit')).toHaveText('As close as it goes: the computer has no numbers between these.');
  await page.waitForTimeout(400); expect(await collisions(page)).toEqual([]);
  const closest = await width(); await wheel(page, -500, 5, 0.83, 0.31); expect(await width()).toBeCloseTo(closest, 20); const shown = await texts(page); expect(new Set(shown).size).toBe(shown.length);
  await wheel(page, 500, 1, 0.83, 0.31); await expect(page.getByTestId('graph-zoom-limit')).toBeHidden(); expect(await width()).toBeGreaterThan(closest);
});

test('no other way leads closer than that, and the note goes with its view', async ({ page }) => {
  await openGraph(page, String.raw`y=x^2`); const note = page.getByTestId('graph-zoom-limit'); await wheel(page, -500, 70, 0.83, 0.31); await expect(note).toBeVisible();
  await page.getByRole('button', { name: 'Auto-Fit' }).click(); await expect(note).toBeHidden();
  // A flat curve far from 0: a view of two units would show the same number again and again.
  await openGraph(page, String.raw`y=4\cdot10^{15}`, false); await page.getByRole('button', { name: 'Equal axes' }).click(); await wheel(page, 500, 52);
  await page.waitForTimeout(500); await page.getByRole('button', { name: 'Auto-Fit' }).click(); await page.waitForTimeout(500);
  const upright = (await numbers(page)).filter(({ text }) => text.startsWith('4\u202f000') || text.startsWith('3\u202f999')); expect(upright.length).toBeGreaterThan(3);
  expect(new Set(upright.map(({ text }) => text)).size).toBe(upright.length); expect(new Set(upright.map(({ y }) => y)).size).toBe(upright.length); expect(await collisions(page)).toEqual([]);
});

test('the numbers keep clear of the hint of an empty graph, also when Analyze moves it', async ({ page }) => {
  await openGraph(page, String.raw`y=x`); await page.getByTestId('workspace-tab-add-menu').click(); await page.getByRole('menuitem', { name: 'New Graph' }).click();
  await expect(page.locator('.graph-viewport-empty')).toBeVisible(); await page.waitForTimeout(400); expect(await collisions(page)).toEqual([]);
  const away = async () => (await page.locator('.graph-viewport-empty p').boundingBox())!.x; const before = await away();
  await page.getByRole('button', { name: 'Analyze' }).click(); await page.waitForTimeout(500); expect(await away()).toBeLessThan(before - 60); expect(await collisions(page)).toEqual([]);
});

test('a polar grid writes its angles as parts of π, keeps distances with the pole out of view, and does not stop far in', async ({ page }) => {
  await openGraph(page, String.raw`r=1+\cos(\theta)`); await page.getByRole('button', { name: 'Switch to Polar grid' }).click();
  await expect.poll(() => texts(page)).toEqual(expect.arrayContaining(['π/6', 'π/2', '7π/6', '4'])); await page.waitForTimeout(300); expect(await collisions(page)).toEqual([]);
  const box = (await graph(page).boundingBox())!; await page.mouse.move(box.x + box.width * 0.4, box.y + box.height * 0.5); await page.mouse.down(); await page.mouse.move(box.x + box.width * 0.95, box.y + box.height * 0.52, { steps: 8 }); await page.mouse.up();
  await page.waitForTimeout(400); expect((await texts(page)).filter((text) => /^\d+$/u.test(text) && text !== '0').length).toBeGreaterThan(1); expect(await collisions(page)).toEqual([]);
  // The tip of the heart at the pole once filled the list of places to click until the page stopped.
  await page.getByRole('button', { name: 'Auto-Fit' }).click(); await page.waitForTimeout(300); const pole = await page.evaluate(() => { const view = document.querySelector('[data-testid="graph-viewport"]')!; const [a, b, c, d] = view.getAttribute('data-viewport')!.split(',').map(Number); return [-a! / (b! - a!), d! / (d! - c!)]; });
  await wheel(page, -500, 45, pole[0], pole[1]); await expect(graph(page)).toBeVisible(); await expect(page.getByRole('heading', { name: 'Something went wrong' })).toHaveCount(0);
});

test.describe('with fingers', () => {
  test.use({ viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true });
  test('pinching zooms the numbers, and they settle without meeting', async ({ page, browserName }) => {
    test.skip(browserName !== 'chromium', 'Fingers are sent through Chromium.'); await openGraph(page, String.raw`y=\sin(x)`);
    await page.touchscreen.tap(3, 3); await page.waitForTimeout(400); const box = (await graph(page).boundingBox())!; const touch = await page.context().newCDPSession(page); const before = await texts(page);
    const fingers = (apart: number) => [-1, 1].map((side) => ({ x: box.x + box.width / 2 + side * apart, y: box.y + box.height / 2, id: side + 2 }));
    await touch.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: fingers(20) });
    for (let apart = 20; apart <= 140; apart += 6) { await touch.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: fingers(apart) }); await page.waitForTimeout(16); }
    await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] }); await page.waitForTimeout(450); const after = await numbers(page);
    expect(after.map(({ text }) => text)).not.toEqual(before); expect(after.length).toBeGreaterThan(3); expect(after.every(({ opacity }) => opacity === 1)).toBe(true); expect(await collisions(page)).toEqual([]);
  });
});
