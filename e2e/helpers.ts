// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { Locator, Page } from '@playwright/test';
import { expect } from '@playwright/test';

declare global {
  interface Window {
    __calcwizClipboardText?: string;
  }
}

export async function setMathFieldLatex(page: Page, latex: string, testId: string) {
  const editor = page.getByTestId(testId);
  await editor.waitFor();
  await editor.evaluate((element, nextLatex) => {
    const field = element as HTMLElement & { setValue: (value: string) => void };
    field.focus();
    field.dispatchEvent(new Event('focus', { bubbles: false, composed: true }));
    field.setValue(nextLatex as string);
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }, latex);
}

export async function getMathFieldLatex(page: Page, testId: string) {
  const editor = page.getByTestId(testId);
  await editor.waitFor();
  return editor.evaluate((element) => {
    const field = element as HTMLElement & { getValue?: (format?: string) => string };
    return typeof field.getValue === 'function' ? field.getValue('latex') : '';
  });
}

export async function installClipboardCapture(page: Page) {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        readText: async () => window.__calcwizClipboardText ?? '',
        writeText: async (text: string) => {
          window.__calcwizClipboardText = String(text);
        },
      },
    });
  });
}

/** Takes an entry of the app's own dropdown, as a person does: a press on the button, then one on the entry. */
export async function choose(dropdown: Locator, value: string) {
  await dropdown.click();
  await dropdown.page().getByRole('listbox').locator(`[role="option"][data-value="${value}"]`).click();
  await expect(dropdown).toHaveAttribute('value', value);
}

type WorkspaceName = 'Equation' | 'Graphing' | 'Integration' | 'Notebook' | 'Guide' | 'History' | 'Settings';
const IN_APP_MENU: readonly string[] = ['Guide', 'History', 'Settings'];

/** Opens a workspace by its name, as a person does: a new tab from the "+" list, or a page of the app from its menu. */
export async function openTab(page: Page, name: WorkspaceName) {
  const inAppMenu = IN_APP_MENU.includes(name);
  await page.getByTestId(inAppMenu ? 'workspace-tab-add-menu' : 'workspace-tab-add').click();
  await page.getByTestId(inAppMenu ? 'workspace-tab-app-menu' : 'workspace-tab-create-menu').getByRole('menuitem', { name, exact: true }).click();
}

/** A tap beside a field, on the open tab or in the free middle of an upright phone's title bar, as on a phone or tablet to put the maths keyboard away. */
export async function tapBesideField(page: Page) {
  const tab = page.locator('.workspace-tab.is-active [role="tab"]');
  if (await tab.count()) await tab.tap(); else await page.getByTestId('phone-bar').tap();
}

/** Sets the output style on the Settings page, then returns to the tab that was active. */
export async function applySettingsOnSettingsPage(
  page: Page,
  settings: { outputStyle: 'exact' | 'decimal' | 'both' },
) {
  const returnKind = await page.locator('.workspace-tab.is-active').getAttribute('data-workspace-kind');
  await openTab(page, 'Settings');
  const settingsPage = page.getByTestId('settings-page');
  await settingsPage.getByTestId('settings-category-general').click();
  await settingsPage.getByTestId('settings-active-category')
    .getByRole('button', { name: settings.outputStyle.toUpperCase(), exact: true }).first().click();
  await expect(settingsPage.getByTestId('settings-preview-exact')).toHaveCount(settings.outputStyle === 'decimal' ? 0 : 1);
  await expect(settingsPage.getByTestId('settings-preview-decimal')).toHaveCount(settings.outputStyle === 'exact' ? 0 : 1);
  await page.locator(`.workspace-tab[data-workspace-kind="${returnKind}"]`).first().getByRole('tab').click();
}

const uiScaleBaseViewports = new WeakMap<Page, { width: number; height: number }>();

/**
 * UI scale is the webview's (or browser's) native zoom (GRAPHING-UI1): at a scale the page gets 1/scale as many CSS
 * pixels. This emulates that on the window size the test set before its first call.
 */
export async function emulateUiScale(page: Page, scale: number, window?: { width: number; height: number }) {
  const base = window ?? uiScaleBaseViewports.get(page) ?? page.viewportSize() ?? { width: 1440, height: 1000 };
  uiScaleBaseViewports.set(page, base);
  await page.setViewportSize({ width: Math.round(base.width / scale), height: Math.round(base.height / scale) });
}

/** Opens a Guide article from the Guide's search, reusing the Guide tab when one is open. */
export async function openGuideArticle(page: Page, query: string, title: string) {
  const tab = page.locator('.workspace-tab[data-workspace-kind="guide-page"] [role="tab"]').first();
  if (await tab.count()) await tab.click();
  else await openTab(page, 'Guide');
  await page.getByTestId('guide-route-search').click();
  await page.locator('.guide-search-input').fill(query);
  await page.locator('button.guide-entry').filter({ hasText: title }).first().click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText(title);
}

/** Presses Open in New Tab on one worked example of the open Guide article. */
export async function launchGuideExample(page: Page, id: string) {
  await page.locator(`[data-section="${id}"]`).getByText('Open in New Tab').click();
}

/**
 * The minimal polynomial of 2cos(2π/n) for a prime n: 1 + C₁ + … + C_m with C₁ = x and C_k = x·C_(k−1) − C_(k−2),
 * m = (n − 1)/2. It is irreducible and all its m roots are real, so an equation of one line has a large answer.
 */
export function cosinePolynomial(n: number): { latex: string; text: string; degree: number } {
  const m = (n - 1) / 2;
  let before = [2n], now = [0n, 1n];
  const sum: bigint[] = Array<bigint>(m + 1).fill(0n);
  sum[0] = 1n;
  for (let k = 1; k <= m; k++) {
    now.forEach((c, i) => { sum[i] += c; });
    const next = [0n, ...now];
    before.forEach((c, i) => { next[i] -= c; });
    [before, now] = [now, next];
  }
  const write = (power: (k: number) => string) => sum.map((c, k) => ({ c, k })).reverse().filter(t => t.c !== 0n)
    .map(({ c, k }, i) => `${i === 0 ? '' : c < 0n ? ' - ' : ' + '}${(c === 1n || c === -1n) && k > 0 ? '' : c < 0n ? -c : c}${power(k)}`).join('');
  return { degree: m, latex: write(k => (k === 0 ? '' : k === 1 ? 'x' : `x^{${k}}`)), text: write(k => (k === 0 ? '' : k === 1 ? 'x' : `x^${k}`)) };
}

/** Drags the map: while the button is down its samples stay the old ones, moved along; after the release new ones come. */
export async function expectNoNewTileWhileDragging(page: Page, canvas: Locator) {
  const box = (await canvas.boundingBox())!; const at = { x: box.x + box.width / 2, y: box.y + box.height / 2 }; const before = await canvas.getAttribute('data-tile-bounds'); const view = await canvas.getAttribute('data-viewport');
  await page.mouse.move(at.x, at.y); await page.mouse.down(); await page.mouse.move(at.x + 90, at.y + 30, { steps: 8 }); await page.waitForTimeout(600);
  expect(await canvas.getAttribute('data-viewport')).not.toBe(view); expect(await canvas.getAttribute('data-tile-bounds')).toBe(before);
  await page.mouse.up(); await expect.poll(() => canvas.getAttribute('data-tile-bounds'), { timeout: 5_000 }).not.toBe(before);
}
