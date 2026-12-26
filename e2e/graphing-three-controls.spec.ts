// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { choose, openTab } from './helpers';

// The 3D controls as a person uses them: a real mouse, wheel, keys and fingers (GRAPH-TRUTH1 T2).

type Vec = [number, number, number];
type Seen = { eye: Vec; target: Vec; projection: string; orientation: string; dist: number; az: number; el: number };
const WAVE = String.raw`z=\sin(x)\cos(y)`;
const errors = new WeakMap<Page, string[]>();

const host = (page: Page) => page.getByTestId('graph-three-viewport');
const label = (page: Page) => page.locator('.graph-three-trace');
const away = (a: Vec, b: Vec) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/** The view once nothing moves any more. */
async function view(page: Page): Promise<Seen> {
  const [position, target, projection, orientation] = await host(page).evaluate((element) => new Promise<string[]>((resolve) => {
    let last = ''; let same = 0;
    const look = () => {
      const { cameraPosition, cameraTarget, cameraProjection, cameraOrientation } = element.dataset; const now = [cameraPosition!, cameraTarget!, cameraProjection!, cameraOrientation!];
      same = now.join('|') === last ? same + 1 : 0; last = now.join('|'); if (same >= 5) resolve(now); else requestAnimationFrame(look);
    };
    look();
  }));
  const eye = position!.split(',').map(Number) as Vec; const middle = target!.split(',').map(Number) as Vec; const dist = away(eye, middle);
  return { eye, target: middle, projection: projection!, orientation: orientation!, dist, az: Math.atan2(eye[1] - middle[1], eye[0] - middle[0]), el: Math.asin((eye[2] - middle[2]) / dist) };
}
async function openSurface(page: Page, latex = WAVE) {
  const seen: string[] = []; errors.set(page, seen); page.setDefaultTimeout(8000); page.on('pageerror', (error) => seen.push(error.message)); page.on('console', (message) => { if (message.type() === 'error') seen.push(message.text()); });
  await page.goto('/'); await openTab(page, 'Graphing');
  await page.locator('math-field').last().evaluate((element, value) => {
    const field = element as HTMLElement & { setValue: (source: string) => void }; field.setValue(value);
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); field.blur();
  }, latex);
  await page.waitForTimeout(400); await page.getByRole('button', { name: '3D', exact: true }).click();
  await expect(host(page)).toHaveAttribute('data-ready', 'true'); await expect(host(page)).toHaveAttribute('data-surface-mesh-count', '1'); await expect(host(page)).toHaveAttribute('data-camera-position', /.+/u);
  return view(page);
}
/** Where a place of the graph is on the page. */
async function placeOn(page: Page, point: Vec) {
  const { eye, target } = await view(page); const { left, top, width, height } = await at(page, 0, 0); const minus = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const dot3 = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; const cross = (a: Vec, b: Vec): Vec => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const unit = (a: Vec): Vec => { const long = Math.hypot(...a); return [a[0] / long, a[1] / long, a[2] / long]; };
  const ahead = unit(minus(target, eye)); const right = unit(cross(ahead, [0, 0, 1])); const from = minus(point, eye); const scale = height / (2 * Math.tan(Math.PI / 8) * dot3(from, ahead));
  return { x: left + width / 2 + dot3(from, right) * scale, y: top + height / 2 - dot3(from, cross(right, ahead)) * scale };
}
/** A place of the graph's picture, as shares of its width and height. */
async function at(page: Page, x: number, y: number) { const box = (await host(page).boundingBox())!; return { x: box.x + x * box.width, y: box.y + y * box.height, width: box.width, height: box.height, left: box.x, top: box.y }; }
async function drag(page: Page, from: { x: number; y: number }, dx: number, dy: number, button: 'left' | 'middle' | 'right' = 'left', steps = 8) {
  await page.mouse.move(from.x, from.y); await page.mouse.down({ button });
  for (let step = 1; step <= steps; step += 1) await page.mouse.move(from.x + dx * step / steps, from.y + dy * step / steps);
  await page.mouse.up({ button });
}
/** The dot of the point that was read, on the page. */
async function dot(page: Page) { await view(page); const box = (await page.locator('.graph-trace-marker').boundingBox())!; return { x: box.x + box.width / 2, y: box.y + box.height / 2 }; }
async function readAt(page: Page, x: number, y: number) {
  const place = await at(page, x, y); await page.mouse.click(place.x, place.y); await expect(label(page)).toBeVisible();
  return { place, text: await label(page).innerText() };
}
const numbers = (text: string) => text.replaceAll('−', '-').match(/-?\d+(?:\.\d+)?/gu)!.map(Number) as Vec;
async function hold(page: Page, key: string, ms = 200) { const before = await view(page); await page.keyboard.down(key); await page.waitForTimeout(ms); await page.keyboard.up(key); return [before, await view(page)] as const; }
async function openControls(page: Page) { await page.getByRole('button', { name: 'Change controls' }).click(); await expect(page.getByTestId('graph-controls-settings')).toBeVisible(); }
async function backToGraph(page: Page) { await page.getByRole('tab', { name: /Graphing/u }).click(); await expect(host(page)).toHaveAttribute('data-ready', 'true'); await expect(host(page)).toHaveAttribute('data-camera-position', /.+/u); }
async function useSet(page: Page, name: string) { await openControls(page); await page.getByRole('radio', { name }).check(); await backToGraph(page); }

test.describe('3D controls @gpu', () => {
  test.beforeEach(async ({ page }) => { await page.setViewportSize({ width: 1280, height: 800 }); });
  test.afterEach(({ page }) => { expect(errors.get(page) ?? []).toEqual([]); });

  test('the hand turns, moves and zooms the graph itself', async ({ page }) => {
    let before = await openSurface(page); const start = await at(page, 0.4, 0.55);
    await drag(page, start, 160, 0); let now = await view(page);
    // The whole movement counts: 160 pixels are 160/(0.43 · height) radians, and the height stays.
    expect(Math.sin(before.az - now.az)).toBeCloseTo(Math.sin(160 / (0.43 * start.height)), 4); expect(now.el).toBeCloseTo(before.el, 6); expect(now.dist).toBeCloseTo(before.dist, 6);
    before = now; await drag(page, start, 0, 70); now = await view(page); expect(now.el).toBeGreaterThan(before.el + 0.1);

    const { place } = await readAt(page, 0.45, 0.55); let mark = await dot(page); expect(Math.hypot(mark.x - place.x, mark.y - place.y)).toBeLessThan(2);
    await drag(page, mark, 120, -50, 'right'); let moved = await dot(page); expect(Math.hypot(moved.x - mark.x - 120, moved.y - mark.y + 50)).toBeLessThan(2);
    before = await view(page); await page.mouse.move(moved.x, moved.y); for (let turn = 0; turn < 4; turn += 1) await page.mouse.wheel(0, -100);
    now = await view(page); mark = await dot(page); expect(now.dist).toBeLessThan(before.dist * 0.7); expect(Math.hypot(moved.x - mark.x, moved.y - mark.y)).toBeLessThan(2.5);
    await page.mouse.dblclick(mark.x, mark.y); const middle = await at(page, 0.5, 0.5); moved = await dot(page); expect(Math.hypot(moved.x - middle.x, moved.y - middle.y)).toBeLessThan(3);

    // After a move the graph turns about what is in the middle of the picture, not about a place in the air.
    await drag(page, start, 90, 40, 'right'); await view(page); await readAt(page, 0.5, 0.5); await drag(page, start, 110, 25); moved = await dot(page);
    expect(Math.hypot(moved.x - middle.x, moved.y - middle.y)).toBeLessThan(3);

    // The turning point shows only while turning, and nothing goes on after letting go.
    await page.mouse.move(start.x, start.y); await page.mouse.down(); await page.mouse.move(start.x + 30, start.y); await page.mouse.move(start.x + 60, start.y);
    await expect(page.locator('.graph-turning-point')).toHaveClass(/is-shown/u); await page.mouse.up(); await expect(page.locator('.graph-turning-point')).not.toHaveClass(/is-shown/u);
    before = await view(page); await page.waitForTimeout(150); expect(await view(page)).toEqual(before);
    await page.getByRole('button', { name: 'Back to the first view' }).click(); expect((await view(page)).orientation).toBe('isometric');
  });

  test('a click reads the height of the formula at every Height and in both lenses', async ({ page }) => {
    await openSurface(page);
    for (const height of ['1', '2', '5']) for (const lens of ['perspective', 'orthographic']) {
      await choose(page.getByRole('combobox', { name: 'Vertical exaggeration' }), height);
      if (await host(page).getAttribute('data-camera-projection') !== lens) await page.getByRole('button', { name: 'Perspective', exact: true }).click();
      await expect(host(page)).toHaveAttribute('data-camera-projection', lens); await view(page);
      for (const [x, y] of [[0.42, 0.52], [0.55, 0.55]] as const) {
        const { place, text } = await readAt(page, x, y); const [px, py, pz] = numbers(text);
        expect(Math.abs(pz - Math.sin(px) * Math.cos(py)), `${text} at ${height}x, ${lens}`).toBeLessThan(1e-6);
        const mark = await dot(page); expect(Math.hypot(mark.x - place.x, mark.y - place.y), `${text} at ${height}x, ${lens}`).toBeLessThan(2);
      }
    }
    await label(page).click(); await expect(label(page)).toContainText('Proved: every digit shown is right.'); expect((await label(page).innerText()).length).toBeGreaterThan(40);
    // Esc right after the click on the label, which has the focus now.
    await page.keyboard.press('Escape'); await expect(label(page)).toHaveCount(0); await expect(host(page)).toBeFocused();
  });

  test('a false wall gives no number', async ({ page }) => {
    // The drawn net of z = tan x joins the two sides of x = π/2 by a wall that is not part of the graph.
    await openSurface(page, String.raw`z=\tan(x)`); let read = 0;
    for (let step = 0; step < 30; step += 1) {
      const place = await at(page, 0.42 + 0.15 * ((step * 0.618) % 1), 0.2 + 0.7 * ((step * 0.414) % 1)); await page.mouse.click(place.x, place.y); await view(page);
      if (await page.locator('button.graph-three-trace').count() === 0) continue;
      const text = await label(page).innerText(); const [x, , z] = numbers(text); read += 1; expect(Math.abs(z - Math.tan(x)), text).toBeLessThan(1e-5 * Math.abs(z) + 1e-6);
    }
    expect(read).toBeGreaterThan(4);
  });

  test('a plane that the usual direction shows as a strip opens from another side', async ({ page }) => {
    // From the usual direction z = x is a narrow strip. 20° or more above it, a click in the middle reads a point.
    const seen = await openSurface(page, 'z=x'); const above = (Math.sin(seen.el) - Math.cos(seen.el) * Math.cos(seen.az)) / Math.SQRT2; expect(Math.asin(Math.abs(above))).toBeGreaterThan(0.35);
    const { text } = await readAt(page, 0.5, 0.55); const [x, , z] = numbers(text); expect(z).toBe(x); await page.getByRole('button', { name: 'Back to the first view' }).click(); const again = await view(page); expect(again.az).toBeCloseTo(seen.az, 9);
    const usual = await (async () => { await page.goto('about:blank'); return openSurface(page); })(); expect(usual.orientation).toBe('isometric');
  });

  test('the wall between two steps gives no number, and the steps do', async ({ page }) => {
    await openSurface(page, String.raw`z=-\lfloor x\rfloor`); const step = await placeOn(page, [3.5, -1, -3]); await page.mouse.click(step.x, step.y); await expect(label(page)).toBeVisible();
    const [x, y, z] = numbers(await label(page).innerText()); expect(Math.hypot(x - 3.5, y + 1)).toBeLessThan(0.1); expect(z).toBe(-3); await host(page).focus(); await page.keyboard.press('Escape'); await expect(label(page)).toHaveCount(0);
    // The wall at x = 3 faces the camera. It is drawn there: a double-click brings it to the middle.
    const wall = await placeOn(page, [2.98, -1, -2.5]); await page.mouse.click(wall.x, wall.y); await expect(label(page)).toHaveText('No number here. The drawing may join two sides of a break.'); await page.waitForTimeout(600);
    await page.mouse.dblclick(wall.x, wall.y); await expect.poll(async () => away((await view(page)).target, [2.98, -1, -2.5])).toBeLessThan(0.3); await expect(page.locator('button.graph-three-trace')).toHaveCount(0);
  });

  test('the balls look along the axes, and the keys do the rest', async ({ page }) => {
    const first = await openSurface(page); const ball = (side: string) => page.getByRole('button', { name: `Look from the ${side}` });
    for (const [side, el] of [['top', Math.PI / 2], ['right', 0], ['front', 0]] as const) { await ball(side).click(); const now = await view(page); expect(now.orientation).toBe(side); expect(now.el).toBeCloseTo(el, 5); }
    await ball('front').click(); expect((await view(page)).eye[1]).toBeGreaterThan(5);
    await host(page).focus(); await page.keyboard.press('Home'); expect((await view(page)).eye[0]).toBeCloseTo(first.eye[0], 6);
    let [before, now] = await hold(page, 'ArrowLeft'); expect(now.az).not.toBeCloseTo(before.az, 2); expect(now.el).toBeCloseTo(before.el, 6);
    [before, now] = await hold(page, 'ArrowUp'); expect(now.el).not.toBeCloseTo(before.el, 2);
    await page.keyboard.down('Shift'); [before, now] = await hold(page, 'ArrowLeft'); await page.keyboard.up('Shift'); expect(now.az).toBeCloseTo(before.az, 6); expect(away(now.target, before.target)).toBeGreaterThan(0.2);
    [before, now] = await hold(page, 'ArrowRight', 0); expect(now.az).not.toBe(before.az);
    [before, now] = await hold(page, '+'); expect(now.dist).toBeLessThan(before.dist); [before, now] = await hold(page, '-'); expect(now.dist).toBeGreaterThan(before.dist);
    await page.keyboard.press('1'); expect((await view(page)).orientation).toBe('top'); await page.keyboard.press('0'); expect((await view(page)).orientation).toBe('isometric');
    await page.keyboard.press('p'); expect((await view(page)).projection).toBe('orthographic'); await page.keyboard.press('p');
    // F goes by its place on the keyboard, so an Arabic layout has it too.
    await readAt(page, 0.42, 0.55); const [x, y, z] = numbers(await label(page).innerText());
    await host(page).evaluate((element) => element.dispatchEvent(new KeyboardEvent('keydown', { key: 'ب', code: 'KeyF', bubbles: true, cancelable: true })));
    expect(away((await view(page)).target, [x, y, z])).toBeLessThan(1e-4);
    // Typing an expression is typing, not steering.
    before = await view(page); await page.locator('math-field').last().click(); await page.keyboard.type('1+p'); expect((await view(page)).eye).toEqual(before.eye);
  });

  test('walking goes through the graph and ends with Esc', async ({ page }) => {
    await openSurface(page); await page.getByRole('button', { name: 'Walk', exact: true }).click(); await expect(page.locator('.graph-walk-help')).toContainText('W A S D to go');
    let [before, now] = await hold(page, 'w', 300); expect(away(before.eye, now.eye)).toBeGreaterThan(0.3); expect(now.az).toBeCloseTo(before.az, 6);
    [before, now] = await hold(page, 'e', 200); expect(now.eye[2]).toBeGreaterThan(before.eye[2]);
    await drag(page, await at(page, 0.4, 0.5), 80, 0); before = now; now = await view(page); expect(away(before.eye, now.eye)).toBeLessThan(1e-6); expect(now.az).not.toBeCloseTo(before.az, 2);
    await page.keyboard.press('Escape'); await expect(page.locator('.graph-walk-help')).toHaveCount(0); await expect(page.getByRole('button', { name: 'Walk', exact: true })).toHaveAttribute('aria-pressed', 'false');
    // The view is kept when the graph is left and opened again.
    before = await view(page); await page.getByRole('button', { name: '2D', exact: true }).click(); await page.getByRole('button', { name: '3D', exact: true }).click();
    await expect(host(page)).toHaveAttribute('data-ready', 'true'); await expect(host(page)).toHaveAttribute('data-camera-position', /.+/u); expect(away((await view(page)).eye, before.eye)).toBeLessThan(1e-9);
  });

  test('a person changes what the mouse and the keys do, and it stays', async ({ page }) => {
    await openSurface(page); await openControls(page); await expect(page.getByTestId('settings-active-category').getByRole('heading', { name: 'Graphing', level: 2 })).toBeVisible();
    const ask = page.locator('.graph-control-ask'); const row = (name: string) => page.getByRole('group', { name, exact: true });
    await page.getByRole('button', { name: 'Add to Move', exact: true }).click(); await ask.click(); await expect(ask).toContainText('Left drag is now “Turn”.');
    await page.getByRole('button', { name: 'Leave it' }).click(); await expect(row('Turn')).toContainText('Left drag'); await expect(page.getByRole('button', { name: 'Add to Move', exact: true })).toBeFocused();
    await page.getByRole('button', { name: 'Add to Move', exact: true }).click(); await ask.click(); await page.getByRole('button', { name: 'Use it for “Move”' }).click(); await expect(row('Move')).toContainText('Left drag'); await expect(row('Turn')).toContainText('Not set');
    await page.getByRole('button', { name: 'Add to Turn', exact: true }).click(); await ask.click({ button: 'right', modifiers: ['Alt'] }); await expect(row('Turn')).toContainText('Alt + right drag');
    await page.getByRole('button', { name: 'Add to Zoom', exact: true }).click(); await ask.hover(); await page.keyboard.down('Shift'); await page.mouse.wheel(0, 60); await page.keyboard.up('Shift'); await expect(row('Zoom')).toContainText('Shift + scroll');
    await page.getByRole('button', { name: 'Add to Zoom in', exact: true }).click(); await page.keyboard.press('Control+y'); await expect(ask).toContainText('belong to the browser'); await page.keyboard.press('a'); await expect(row('Zoom in')).toContainText('A');
    await page.getByRole('switch', { name: 'Arrow buttons' }).focus(); await page.keyboard.press('Space');
    await backToGraph(page); await expect(page.locator('.graph-page-footer')).toContainText('Alt + right drag to turn · Right drag to move');
    let before = await view(page); await drag(page, await at(page, 0.4, 0.5), 100, 0); let now = await view(page); expect(now.az).toBeCloseTo(before.az, 6); expect(away(now.target, before.target)).toBeGreaterThan(0.3);
    const tip = (await page.getByRole('button', { name: 'Tip up' }).boundingBox())!; before = now; await page.mouse.move(tip.x + 9, tip.y + 9); await page.mouse.down(); await page.waitForTimeout(200); await page.mouse.up(); now = await view(page); expect(now.el).not.toBeCloseTo(before.el, 2);
    // Settings are written a moment after they change.
    await page.waitForTimeout(600); await page.reload(); await openTab(page, 'Settings'); await page.getByTestId('settings-category-graphing').click();
    await expect(row('Turn')).toContainText('Alt + right drag'); await page.getByRole('button', { name: 'Undo my changes' }).click(); await expect(row('Turn')).toContainText('Left drag'); await expect(row('Turn')).not.toContainText('Alt'); await expect(page.getByRole('button', { name: 'Undo my changes' })).toHaveCount(0);
  });

  test('the ready sets work as their names say', async ({ page }) => {
    await openSurface(page); const place = await at(page, 0.4, 0.5); let before: Seen; let now: Seen;
    const after = async (act: () => Promise<unknown>) => { before = await view(page); await act(); now = await view(page); };
    await useSet(page, 'Trackpad'); await page.mouse.move(place.x, place.y); await after(() => page.mouse.wheel(40, 30)); expect(now!.dist).toBeCloseTo(before!.dist, 6); expect(away(now!.target, before!.target)).toBeGreaterThan(0.1);
    await after(async () => { await page.keyboard.down('Control'); await page.mouse.wheel(0, -30); await page.keyboard.up('Control'); }); expect(now!.dist).toBeLessThan(before!.dist);
    await useSet(page, 'Like Blender'); await after(() => drag(page, place, 90, 0, 'middle')); expect(now!.az).not.toBeCloseTo(before!.az, 2);
    await after(async () => { await page.keyboard.down('Shift'); await drag(page, place, 90, 0, 'middle'); await page.keyboard.up('Shift'); }); expect(now!.az).toBeCloseTo(before!.az, 6); expect(away(now!.target, before!.target)).toBeGreaterThan(0.1);
    await after(() => drag(page, place, 90, 0)); expect(now!).toEqual(before!);
    await useSet(page, 'Like Unity'); await after(async () => { await page.keyboard.down('Alt'); await drag(page, place, 90, 0); await page.keyboard.up('Alt'); }); expect(now!.az).not.toBeCloseTo(before!.az, 2);
    await after(async () => { await page.mouse.move(place.x, place.y); await page.mouse.down({ button: 'right' }); await page.mouse.move(place.x + 30, place.y); await page.keyboard.down('w'); await page.waitForTimeout(250); await page.keyboard.up('w'); await page.mouse.up({ button: 'right' }); });
    expect(away(now!.eye, before!.eye)).toBeGreaterThan(0.3);
  });

  test('everything written on the graph can be read on every background', async ({ page }) => {
    /** The lowest contrast of the texts and icons on the graph with what is behind them, and which one it is. */
    const weakest = () => page.locator('.graph-viewport-panel').evaluate((panel) => {
      const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
      const read = (colour: string) => { paint.clearRect(0, 0, 1, 1); paint.fillStyle = colour; paint.fillRect(0, 0, 1, 1); const [r, g, b, a] = paint.getImageData(0, 0, 1, 1).data; return [r!, g!, b!, a! / 255]; };
      const over = (top: number[], under: number[]) => [0, 1, 2].map((i) => top[i]! * top[3]! + under[i]! * (1 - top[3]!)).concat(1);
      const light = (c: number[]) => { const [r, g, b] = c.map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4)); return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!; };
      const canvas = read(getComputedStyle(panel).getPropertyValue('--graph-canvas'));
      const behind = (element: Element) => { const layers: number[][] = []; for (let e: Element | null = element; e && e !== panel; e = e.parentElement) layers.push(read(getComputedStyle(e).backgroundColor)); return layers.reverse().reduce((under, top) => over(top, under), canvas); };
      let least = { ratio: 21, text: '', count: 0 };
      for (const element of panel.querySelectorAll<HTMLElement | SVGElement>('button, label, select, p:not(.graph-viewport-empty p), .graph-axis-balls text, .graph-surface-renderer, .graph-viewport-empty p > *')) {
        const style = getComputedStyle(element); const group = element.closest('.graph-axis-balls g'); if (element.getClientRects().length === 0 || element.closest('.graph-trace-instructions')) continue;
        let [ink, under] = [read(group ? style.fill : style.color), group ? read(getComputedStyle(group.querySelector('circle')!).fill) : behind(element)];
        if (group) { const share = Number(group.getAttribute('opacity')); [ink, under] = [ink, under].map((c) => over([c[0]!, c[1]!, c[2]!, share], canvas)) as [number[], number[]]; } else ink = over(ink, under);
        const [high, low] = [light(ink), light(under)].sort((a, b) => b - a); const ratio = (high! + 0.05) / (low! + 0.05);
        least = { ...(ratio < least.ratio ? { ratio, text: element.textContent || element.getAttribute('aria-label') || '' } : least), count: least.count + 1 };
      }
      return least;
    });
    await openSurface(page); await readAt(page, 0.45, 0.55); await page.getByRole('button', { name: 'Walk', exact: true }).click();
    const themes = page.getByRole('combobox', { name: 'Graph theme' }); const listed = async () => { await themes.click(); const names = await page.getByRole('option').evaluateAll((options) => options.map((option) => (option as HTMLElement).dataset.value!)); await page.keyboard.press('Escape'); return names; };
    const check = async (where: string, parts: number) => {
      const names = await listed(); expect(names).toContain(where === '3D' ? 'day' : 'paper');
      // The colours fade over from one background to the next; they are measured once they have.
      for (const name of names) { await choose(themes, name); await page.locator('.graph-viewport-panel').evaluate((panel) => Promise.all(panel.getAnimations({ subtree: true }).map((fade) => fade.finished))); const { count, ratio, text } = await weakest(); expect(count, `${where} ${name}`).toBeGreaterThanOrEqual(parts); expect(ratio, `${where} ${name}: ${text}`).toBeGreaterThanOrEqual(4.5); }
    };
    await check('3D', 13); await page.getByRole('button', { name: '2D', exact: true }).click(); await page.getByRole('button', { name: 'Delete expression' }).first().click(); await expect(page.locator('.graph-viewport-empty')).toBeVisible(); await check('an empty graph', 2);
  });

  test('without wish for motion, views change at once', async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' }); await openSurface(page);
    const seen = await page.getByRole('button', { name: 'Look from the top' }).evaluate((ball) => new Promise<number>((resolve) => {
      const graph = ball.closest<HTMLElement>('[data-testid="graph-three-viewport"]')!; const places = new Set<string>(); const start = performance.now();
      const look = () => { places.add(graph.dataset.cameraPosition!); if (performance.now() - start > 400) resolve(places.size); else requestAnimationFrame(look); };
      ball.dispatchEvent(new MouseEvent('click', { bubbles: true })); look();
    }));
    expect(seen).toBeLessThanOrEqual(2); expect((await view(page)).orientation).toBe('top');
  });
});

test.describe('3D controls by touch @gpu', () => {
  test.use({ viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true });
  test('one finger turns, two move and zoom, a tap reads, a double tap brings to the middle', async ({ page, context }) => {
    const first = await openSurface(page); const cdp = await context.newCDPSession(page); const from = await at(page, 0.35, 0.54);
    const send = (type: 'touchStart' | 'touchMove' | 'touchEnd', points: Array<[number, number]>) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([dx, dy], id) => ({ x: from.x + dx, y: from.y + dy, id })) });
    const strokes = async (path: (share: number) => Array<[number, number]>) => { const before = await view(page); await send('touchStart', path(0)); for (let step = 1; step <= 8; step += 1) await send('touchMove', path(step / 8)); await send('touchEnd', []); return [before, await view(page)] as const; };
    let [before, now] = await strokes((share) => [[share * 80, 0]]); expect(now.az).toBeLessThan(before.az - 0.2);
    [before, now] = await strokes((share) => [[-share * 30, 0], [60 + share * 30, 0]]); expect(now.dist / before.dist).toBeGreaterThan(0.4); expect(now.dist / before.dist).toBeLessThan(0.62);
    [before, now] = await strokes((share) => [[share * 40, 0], [60 + share * 40, 0]]); expect(now.dist / before.dist).toBeCloseTo(1, 1); expect(away(now.target, before.target)).toBeGreaterThan(0.2);
    await page.getByRole('button', { name: 'Back to the first view' }).tap(); expect(away((await view(page)).eye, first.eye)).toBeLessThan(1e-9);
    [before, now] = await strokes((share) => [[share * 8, 0]]); expect(now).toEqual(before);
    await page.waitForTimeout(350); await page.touchscreen.tap(from.x, from.y); await expect(label(page)).toBeVisible(); await page.waitForTimeout(350);
    // The first tap's label appears beside the finger, so the second tap may land on it.
    await page.keyboard.press('Escape'); await expect(label(page)).toHaveCount(0); await page.touchscreen.tap(from.x, from.y); await expect(label(page)).toBeVisible(); await page.waitForTimeout(60); await page.touchscreen.tap(from.x, from.y); const middle = await at(page, 0.5, 0.5); const mark = await dot(page); expect(Math.hypot(mark.x - middle.x, mark.y - middle.y)).toBeLessThan(3);
    await expect(page.getByRole('button', { name: 'Turn left' })).toHaveCount(0); await page.getByRole('button', { name: 'Arrow buttons' }).tap(); before = await view(page); await page.getByRole('button', { name: 'Turn left' }).tap(); expect((await view(page)).az).not.toBe(before.az);
    await expect(page.getByRole('button', { name: 'Walk', exact: true })).toHaveCount(0); expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  });
});
