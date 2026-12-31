// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { devices, test, expect, type Page } from '@playwright/test';

// The owner's report of 2026-12-30: on a phone, a second function key took everything already in the brackets into
// itself, and deleting it afterwards froze the website for good. One test for each cause, and the keys that froze it.
test.use({
  viewport: { width: 375, height: 812 }, isMobile: true, hasTouch: true, userAgent: devices['Pixel 7'].userAgent,
});

const layer = (page: Page) => page.locator('.ML__keyboard .MLK__layer.is-visible');
const escaped = (label: string) => label.replace(/[.*+?^${}()|[\]\\]/gu, '\\$&');
const tab = (page: Page, label: string) => layer(page).locator('.MLK__toolbar .left > div').filter({ hasText: new RegExp(`^${escaped(label)}$`, 'u') }).first().tap();
/** Taps keys in turn, on whichever of the two pages has them. `f:` is the functions page. */
async function type(page: Page, keys: string) {
  for (const name of keys.split(' ')) {
    const [wanted, label] = name.startsWith('f:') ? ['f(x)', name.slice(2)] : ['123', name];
    if (await layer(page).getAttribute('id') !== (wanted === '123' ? 'rezanova-phone-keys' : 'rezanova-phone-functions')) await tab(page, wanted);
    await layer(page).locator('.MLK__row > div').filter({ hasText: new RegExp(`^${escaped(label)}`, 'u') }).first().tap();
  }
}
const backspace = (page: Page) => layer(page).locator('.MLK__row > div.action').filter({ has: page.locator('use[*|href="#svg-delete-backward"]') }).first().tap();
const latexOf = (page: Page) => page.getByTestId('new-equation-row-1').evaluate((el) => (el as HTMLElement & { getValue(format: string): string }).getValue('latex'));

async function openEquation(page: Page) {
  await page.goto('/');
  await page.getByTestId('new-equation-row-1').tap();
  await expect(layer(page)).toBeVisible();
}

for (const [keys, latex] of [
  ['f:sin x x² f:cos x', String.raw`\sin\left(x^2\cos\left(x\right)\right)`],
  ['2 x + 3 f:ln x', String.raw`2x+3\ln\left(x\right)`],
] as const) {
  test(`a function key starts a function of its own and leaves what is before the caret alone: ${keys}`, async ({ page }) => {
    await openEquation(page);
    await type(page, keys);
    expect(await latexOf(page)).toBe(latex);
  });
}

for (const [keys, latex] of [
  ['f:sin x + f:cos x ) ) = 1', String.raw`\sin\left(x+\cos\left(x\right)\right)=1`],
  ['f:sin x + |x| x ) = 1', String.raw`\sin\left(x+\left|x\right|\right)=1`],
  ['f:sin ( x + 1 ) x ) = 1', String.raw`\sin\left((x+1)x\right)=1`],
] as const) {
  test(`the ) key leaves the bracket the caret is in, and closes one opened with the ( key first: ${keys}`, async ({ page }) => {
    await openEquation(page);
    await type(page, keys);
    expect(await latexOf(page)).toBe(latex);
  });
}

test('Backspace takes a nested formula away piece by piece, never leaving half a bracket', async ({ page }) => {
  await openEquation(page);
  await type(page, 'f:sin x + f:cos |x| x ) )');
  const seen = [await latexOf(page)];
  for (let press = 0; press < 24 && seen.at(-1) !== ''; press += 1) { await backspace(page); seen.push(await latexOf(page)); }
  expect(seen.at(-1), seen.join('\n')).toBe('');
  expect(seen.filter((latex) => /\\(?:left|right)[.?]/u.test(latex))).toEqual([]);
});

test('typing functions into each other and deleting them never holds the page (Graphing)', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('workspace-tab-add').tap();
  await page.getByTestId('workspace-tab-create-menu').getByRole('menuitem', { name: 'Graphing', exact: true }).tap();
  const field = page.locator('.graph-expression-list math-field').first();
  await field.tap(); await expect(layer(page)).toBeVisible();
  await type(page, 'f:∫ f:ln f:tan f:logₐ 2 |x| 2 f:cos');
  await tab(page, '123');
  for (let press = 0; press < 24; press += 1) await backspace(page);
  expect(await field.evaluate((el) => (el as HTMLElement & { getValue(format: string): string }).getValue('latex'), undefined, { timeout: 10_000 })).toBe('');
});
