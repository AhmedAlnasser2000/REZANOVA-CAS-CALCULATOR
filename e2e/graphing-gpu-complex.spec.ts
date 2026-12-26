// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { choose, expectNoNewTileWhileDragging, openTab } from './helpers';

async function openGraph(page: Page) {
  await openTab(page, 'Graphing');
  await expect(page.getByTestId('graph-page')).toBeVisible();
}

async function enterExpression(page: Page, latex: string) {
  await page.locator('math-field').first().evaluate((element, value) => {
    const mathField = element as HTMLElement & { setValue: (source: string) => void };
    mathField.setValue(value);
    mathField.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
  }, latex);
}

test.describe('Graph GPU complex domain colouring @gpu', () => {
  test('draws every gesture frame on the GPU and falls back with a visible reason', async ({ page }, testInfo) => {
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('console', (message) => { if (message.type() === 'error') errors.push(message.text()); });
    await page.addInitScript(() => {
      const draws: number[] = [];
      (window as unknown as { __gpuDraws: number[] }).__gpuDraws = draws;
      const original = WebGL2RenderingContext.prototype.drawArrays;
      WebGL2RenderingContext.prototype.drawArrays = function drawArrays(...args) {
        draws.push(performance.now());
        return original.apply(this, args);
      };
    });
    await page.setViewportSize({ width: 1440, height: 940 });
    await page.goto('/'); await openGraph(page);
    await enterExpression(page, String.raw`f(z)=\frac{z^3}{z^2+1}`);
    const complex = page.getByTestId('graph-complex-viewport');
    const chip = page.getByTestId('graph-complex-renderer');
    await expect(chip).toHaveText('GPU');
    await page.screenshot({ path: testInfo.outputPath('gpu-complex-initial.png') });

    const canvas = complex.getByLabel('Complex mapping visualization');
    const tileBefore = await canvas.getAttribute('data-tile-bounds');
    const box = await canvas.boundingBox();
    if (!box) throw new Error('complex canvas has no bounds');
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    const drawsBefore = await page.evaluate(() => (window as unknown as { __gpuDraws: number[] }).__gpuDraws.length);
    for (let step = 0; step < 8; step += 1) {
      await page.mouse.wheel(0, -80);
      await page.evaluate(() => new Promise(requestAnimationFrame));
    }
    const drawsDuring = await page.evaluate(() => (window as unknown as { __gpuDraws: number[] }).__gpuDraws.length) - drawsBefore;
    // Every gesture frame is a GPU draw.
    expect(drawsDuring).toBeGreaterThanOrEqual(6);
    await page.screenshot({ path: testInfo.outputPath('gpu-complex-mid-gesture.png') });
    await expect.poll(() => canvas.getAttribute('data-tile-bounds'), { timeout: 5_000 }).not.toBe(tileBefore);
    await expectNoNewTileWhileDragging(page, canvas);

    // Trace reads the CPU evaluator at the exact point.
    await page.mouse.click(box.x + box.width * 0.75, box.y + box.height * 0.5);
    await expect(complex.locator('.graph-complex-trace')).toContainText('w ≈');

    // Decimals draw too.
    await enterExpression(page, String.raw`f(z)=0.5z+0.25i`);
    await expect(chip).toHaveText('GPU'); await expect(page.locator('.graph-status')).toContainText('Ready');

    // An expression the CPU authority cannot evaluate is never GPU-drawn.
    await enterExpression(page, String.raw`f(z)=z+\ln(0)`);
    await expect(chip).toHaveText('Standard rendering');
    await expect(chip).toHaveAttribute('title', /not supported by the complex evaluator/u);
    await expect(complex.locator('.graph-complex-trace')).toHaveCount(0);
    expect(errors).toEqual([]);
  });
});

// One sample near a pole used to set the colours of the whole picture: it went nearly dark, and changed with the window's width.
for (const renderer of ['GPU', 'Standard rendering']) test(`a pole does not dim the 2×2 components (${renderer})`, async ({ page }) => {
  if (renderer !== 'GPU') await page.addInitScript(() => {
    const original = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function getContext(this: HTMLCanvasElement, kind: string, ...rest: unknown[]) { return kind === 'webgl2' ? null : Reflect.apply(original, this, [kind, ...rest]); } as typeof original;
  });
  await page.setViewportSize({ width: 1440, height: 810 }); await page.goto('/'); await openGraph(page); await enterExpression(page, String.raw`f(z)=\frac{1}{z^2+1}+z`);
  await choose(page.getByRole('combobox', { name: 'Complex map display' }), 'components');
  const canvas = page.getByLabel('Complex mapping visualization'); await expect(canvas).toHaveAttribute('data-tile-bounds', /.+/u, { timeout: 30_000 }); await expect(page.getByTestId('graph-complex-renderer')).toHaveText(renderer);
  const seen: number[][] = [];
  for (const width of [1440, 1400, 1360]) {
    const before = await canvas.getAttribute('data-tile-bounds'); await page.setViewportSize({ width, height: 810 });
    if (width !== 1440) await expect.poll(() => canvas.getAttribute('data-tile-bounds'), { timeout: 20_000 }).not.toBe(before);
    await page.waitForTimeout(300); const box = (await canvas.boundingBox())!;
    // Re f where z is near 5 + 4i, read from the picture.
    seen.push(await page.evaluate(async ([png, x, y]) => {
      const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob()); const context = new OffscreenCanvas(image.width, image.height).getContext('2d')!;
      context.drawImage(image, 0, 0); return [...context.getImageData(x, y, 1, 1).data].slice(0, 3);
    }, [(await page.screenshot()).toString('base64'), Math.round(box.x + box.width * 0.375), Math.round(box.y + box.height * 0.1)] as const));
  }
  // Clearly yellow, and the same in every window.
  for (const [red, , blue] of seen) expect(red! - blue!).toBeGreaterThan(30);
  for (const channel of [0, 1, 2]) expect(Math.max(...seen.map((color) => color[channel]!)) - Math.min(...seen.map((color) => color[channel]!))).toBeLessThanOrEqual(4);
});
