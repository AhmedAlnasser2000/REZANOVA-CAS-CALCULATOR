// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { openTab } from './helpers';

// Typing with a 3D graph open (GRAPH3D-FIX1). Each graphics context costs a phone tens of megabytes, and a page may hold
// few of them, so all 3D graphs are drawn with one; and a half-typed formula never takes the person out of 3D.

type Seen = Window & { contexts: number; left: number };

async function watch(page: Page) {
  await page.addInitScript(() => {
    const seen = window as unknown as Seen; seen.contexts = 0; const known = new WeakSet<HTMLCanvasElement>(); const get = HTMLCanvasElement.prototype.getContext as (...values: unknown[]) => unknown;
    HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, ...values: unknown[]) {
      const context = get.apply(this, values); if (context && String(values[0]).startsWith('webgl') && this.classList.contains('graph-three-canvas') && !known.has(this)) { known.add(this); seen.contexts += 1; } return context;
    } as typeof HTMLCanvasElement.prototype.getContext;
  });
  await page.goto('/'); await openTab(page, 'Graphing');
}
const seen = (page: Page) => page.evaluate(() => { const { contexts, left } = window as unknown as Seen; return { contexts, left }; });
const three = (page: Page) => page.getByTestId('graph-three-viewport');
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
async function retype(page: Page, text: string) {
  await page.locator('math-field').first().click(); await page.keyboard.press('Control+A'); await page.keyboard.press('Backspace'); await page.keyboard.type(text, { delay: 60 });
}

test('formula after formula is typed in 3D, on one canvas and without leaving 3D', async ({ page }) => {
  await watch(page); await button(page, '3D').click(); await expect(three(page)).toHaveAttribute('data-ready', 'true');
  await page.evaluate(() => { const seen = window as unknown as Seen; seen.left = 0; new MutationObserver(() => { if (!document.querySelector('[data-testid="graph-three-viewport"]')) seen.left += 1; }).observe(document.body, { childList: true, subtree: true }); });
  // On the way each of these is a map of z, or z times i, for a moment.
  for (const formula of ['z=sin(x)', 'z=xy', 'z=x^2-y']) { await retype(page, formula); await expect(three(page)).toHaveAttribute('data-surface-mesh-count', '1'); await page.waitForTimeout(700); }
  expect(await seen(page)).toEqual({ contexts: 1, left: 0 });
  for (let turn = 0; turn < 4; turn += 1) { await button(page, '2D').click(); await expect(three(page)).toHaveCount(0); await button(page, '3D').click(); await expect(three(page)).toHaveAttribute('data-ready', 'true'); }
  expect((await seen(page)).contexts).toBe(1); await expect(three(page)).toHaveAttribute('data-surface-mesh-count', '1');
});

test('a complex map opens Complex when its row is finished in 3D, and when typing rests in 2D', async ({ page }) => {
  await watch(page); await button(page, '3D').click(); await expect(three(page)).toHaveAttribute('data-ready', 'true');
  await retype(page, 'z^2+1'); await page.waitForTimeout(900); await expect(three(page)).toBeVisible(); await expect(button(page, 'Real')).toHaveAttribute('aria-pressed', 'true');
  await page.keyboard.press('Enter'); await expect(button(page, 'Complex')).toHaveAttribute('aria-pressed', 'true'); await expect(three(page)).toHaveCount(0);
  await openTab(page, 'Graphing'); await retype(page, 'z^2'); await expect(button(page, 'Complex')).toHaveAttribute('aria-pressed', 'true');
});
