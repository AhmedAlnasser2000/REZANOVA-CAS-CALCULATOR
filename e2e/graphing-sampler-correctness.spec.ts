// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { openTab } from './helpers';

async function openGraph(page: Page) {
  await openTab(page, 'Graphing');
  await expect(page.getByTestId('graph-page')).toBeVisible();
}

async function enterExpression(page: Page, latex: string) {
  await page.locator('math-field').last().evaluate((element, value) => {
    const mathField = element as HTMLElement & { setValue: (source: string) => void };
    mathField.setValue(value);
    mathField.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
  }, latex);
}

async function wheel(page: Page, target: ReturnType<Page['getByTestId']>, deltaY: number, steps: number) {
  const box = await target.boundingBox();
  if (!box) throw new Error('gesture target has no bounds');
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  for (let step = 0; step < steps; step += 1) {
    await page.mouse.wheel(0, deltaY);
    await page.evaluate(() => new Promise(requestAnimationFrame));
  }
}

test.describe('Graph sampler correctness', () => {
  test('places shifted branch cuts and keeps complex zoom live without resampling mid-gesture', async ({ page }, testInfo) => {
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.setViewportSize({ width: 1440, height: 940 });
    await page.goto('/'); await openGraph(page);
    await enterExpression(page, String.raw`f(z)=\log(z-1)`);
    const complex = page.getByTestId('graph-complex-viewport');
    await expect(page.locator('.graph-complex-said').getByText(/holomorphic on its domain; 1 branch cut in view/iu)).toBeVisible();
    const canvas = complex.getByLabel('Complex mapping visualization');
    await expect(canvas).toHaveAttribute('data-tile-bounds', /.+/u);
    await page.waitForTimeout(900);
    const before = await canvas.getAttribute('data-tile-bounds');
    await page.screenshot({ path: testInfo.outputPath('complex-shifted-log-before.png') });

    await wheel(page, canvas, -60, 6);
    // During the gesture the stale tile is re-placed; no new tile is committed.
    expect(await canvas.getAttribute('data-tile-bounds')).toBe(before);
    await page.screenshot({ path: testInfo.outputPath('complex-shifted-log-mid-gesture.png') });
    await expect.poll(() => canvas.getAttribute('data-tile-bounds'), { timeout: 5_000 }).not.toBe(before);
    await page.screenshot({ path: testInfo.outputPath('complex-shifted-log-settled.png') });

    await enterExpression(page, String.raw`f(z)=\ln(z^2+1)`);
    await expect(page.locator('.graph-complex-said').getByText('The graph could not determine the branch cuts. A cut may still be present.')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('keeps hard implicit graphs drawn after zooming out', async ({ page }, testInfo) => {
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.setViewportSize({ width: 1440, height: 940 });
    await page.goto('/'); await openGraph(page);
    await enterExpression(page, String.raw`xy^{\sin(x)-\cos(x)}=y^{3x}`);
    const viewport = page.getByTestId('graph-viewport');
    const paths = page.getByTestId('graph-scene-paths').locator('path');
    await expect(paths.first()).toBeAttached();
    await page.screenshot({ path: testInfo.outputPath('implicit-mixed-power-initial.png') });

    await wheel(page, viewport, 120, 8);
    await expect(viewport).toHaveAttribute('data-scene-pending', 'false', { timeout: 10_000 });
    await page.waitForTimeout(1_800);
    await expect(paths.first()).toBeAttached();
    await expect(page.getByText('Could not resolve this item')).toHaveCount(0);
    await page.screenshot({ path: testInfo.outputPath('implicit-mixed-power-zoomed-out.png') });

    await enterExpression(page, String.raw`\sin(\ln(\cos(y)+x))=0`);
    await page.waitForTimeout(1_800);
    await expect(paths.first()).toBeAttached();
    await page.screenshot({ path: testInfo.outputPath('implicit-nested-log.png') });
    expect(errors).toEqual([]);
  });
});

test('a failed refinement keeps a current complex map at desktop scale', async ({page}, info) => {
  await page.setViewportSize({width:2554,height:1250});
  await page.addInitScript(() => {
    const NativeWorker = window.Worker;
    window.Worker = class extends NativeWorker {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        if (options?.name !== 'graph-sampling-worker-runtime') return;
        this.addEventListener('message', event => {
          const {kind, requestId, result} = event.data;
          if (kind !== 'completed' || result.quality !== 'polish' || !result.scene.complexTiles.length) return;
          event.stopImmediatePropagation();
          this.dispatchEvent(new MessageEvent('message', {data:{kind:'failed', requestId, message:'Refinement interrupted'}}));
        });
      }
    };
  });
  await page.goto('/');
  await openGraph(page);
  await enterExpression(page, String.raw`z^3+\sin z`);
  const map = page.getByTestId('graph-complex-viewport');
  await expect(page.getByText(/Refinement stopped/)).toHaveAttribute('title', /Refinement interrupted/);
  await expect(map.getByLabel('Complex mapping visualization')).toHaveAttribute('data-tile-bounds', /.+/);
  await expect(page.locator('.graph-complex-said').getByText(/holomorphic on its domain/i)).toBeVisible();
  await page.screenshot({path:info.outputPath('complex-refinement.png')});
});
