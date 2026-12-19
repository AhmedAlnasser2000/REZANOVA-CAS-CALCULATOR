// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { devices, test, expect, type Page } from '@playwright/test';

// OFFLINE1 decisions 20–25 (docs/architecture/app-shell/offline1-spec.md §13): on a phone the keyboard fills the
// width, a whole equation is typed from its first page, functions and operators share one f(x) page, a long press
// (hold, slide, lift) reaches what a key hides, and the pages are laid out for a narrow screen.
test.use({
  viewport: { width: 375, height: 812 }, isMobile: true, hasTouch: true, userAgent: devices['Pixel 7'].userAgent,
});

type KeyboardWindow = Window & { mathVirtualKeyboard: { show(): void; hide(): void; visible: boolean } };
const showKeyboard = (page: Page) => page.evaluate(() => (window as unknown as KeyboardWindow).mathVirtualKeyboard.show());
const hideKeyboard = (page: Page) => page.evaluate(() => (window as unknown as KeyboardWindow).mathVirtualKeyboard.hide());
const keyboardVisible = (page: Page) => page.evaluate(() => (window as unknown as KeyboardWindow).mathVirtualKeyboard.visible);

const layer = (page: Page) => page.locator('.ML__keyboard .MLK__layer.is-visible');
const escaped = (label: string) => label.replace(/[.*+?^${}()|[\]\\]/gu, '\\$&');
/** A key by the text it starts with (its corner mark, if it has one, follows in the same element). */
const key = (page: Page, label: string) => layer(page).locator('.MLK__row > div').filter({ hasText: new RegExp(`^${escaped(label)}`, 'u') }).first();
const tapKey = async (page: Page, label: string) => { await key(page, label).tap(); };
const tab = async (page: Page, label: string) => {
  await layer(page).locator('.MLK__toolbar .left > div').filter({ hasText: new RegExp(`^${escaped(label)}$`, 'u') }).first().tap();
};
const latexOf = (page: Page, testId: string) => page.getByTestId(testId).evaluate((el) => (el as HTMLElement & { getValue(format: string): string }).getValue('latex'));

async function openKeyboard(page: Page, testId: string) {
  await page.getByTestId(testId).tap();
  await showKeyboard(page);
  await expect(layer(page)).toBeVisible();
}

/** Hold a key, slide onto one of the keys it hides, and lift: the gesture a finger makes. */
async function holdAndSlide(page: Page, label: string, hiddenLabel: string) {
  const box = (await key(page, label).boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  const choice = page.locator('.MLK__variant-panel div').filter({ hasText: new RegExp(`^${escaped(hiddenLabel)}$`, 'u') }).first();
  await expect(choice).toBeVisible();
  const target = (await choice.boundingBox())!;
  await page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, { steps: 6 });
  await page.mouse.up();
}

test('a whole equation is typed from the first page, and Enter solves it and closes the keyboard', async ({ page }, testInfo) => {
  await page.goto('/');
  const field = page.getByTestId('new-equation-row-1');
  // The field has most of the row's width (it had about 42% beside its controls), and the page's own header is gone.
  const share = await field.evaluate((el) => el.getBoundingClientRect().width / window.innerWidth);
  expect(share).toBeGreaterThan(0.75);
  await expect(page.locator('.new-equation-page > header')).toBeHidden();

  await openKeyboard(page, 'new-equation-row-1');
  await expect(layer(page)).toHaveId('rezanova-phone-keys');
  // Four tabs, all on screen: 123, f(x), abc and Greek.
  const tabs = layer(page).locator('.MLK__toolbar .left > div');
  await expect(tabs).toHaveText(['123', 'f(x)', 'abc', 'αβγ']);
  expect((await tabs.last().boundingBox())!.x + (await tabs.last().boundingBox())!.width).toBeLessThan(375);
  // The keys fill the width, each a finger-sized target.
  const keys = await layer(page).locator('.MLK__row > div').evaluateAll((nodes) => nodes.map((node) => node.getBoundingClientRect()).map((r) => ({ left: r.left, right: r.right, width: r.width, height: r.height })));
  expect(Math.min(...keys.map((k) => k.left))).toBeLessThan(6);
  expect(Math.max(...keys.map((k) => k.right))).toBeGreaterThan(369);
  expect(Math.max(...keys.map((k) => k.right))).toBeLessThanOrEqual(375);
  expect(Math.min(...keys.map((k) => k.width))).toBeGreaterThanOrEqual(40);
  expect(Math.min(...keys.map((k) => k.height))).toBeGreaterThanOrEqual(44);
  await testInfo.attach('phone-keyboard-123', { body: await page.screenshot(), contentType: 'image/png' });

  for (const label of ['x', 'x²', '−', '5', 'x', '+', '6', '=', '0']) await tapKey(page, label);
  expect(await latexOf(page, 'new-equation-row-1')).toBe('x^2-5x+6=0');
  await layer(page).locator('.MLK__row > div.action').filter({ has: page.locator('use[*|href="#svg-commit"]') }).first().tap();
  const answer = page.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  await expect.poll(() => keyboardVisible(page)).toBe(false);
  await expect(answer).toBeInViewport();
});

test('a long press reaches what a key hides, and the first-time tip then goes for good', async ({ page }, testInfo) => {
  await page.goto('/');
  await openKeyboard(page, 'new-equation-row-1');
  const tip = page.getByTestId('phone-keyboard-tip');
  await expect(tip).toHaveText('Hold a key with a corner symbol for more');
  // A key that hides more shows its first hidden symbol in its corner.
  await expect(key(page, '=').locator('.rz-more')).toHaveText('≠');
  await expect(key(page, '(').locator('.rz-more')).toHaveCount(0);

  await tapKey(page, 'x');
  await holdAndSlide(page, '=', '≠');
  await tapKey(page, '0');
  expect(await latexOf(page, 'new-equation-row-1')).toBe('x\\ne0');
  await expect(tip).toHaveCount(0);

  // f(x): the workspace's functions and operators on one page, and Equation's extra names behind sin.
  await page.getByTestId('new-equation-row-2').tap();
  await tab(page, 'f(x)');
  await expect(layer(page)).toHaveId('rezanova-phone-functions');
  await expect(key(page, 'sin').locator('.rz-more')).toHaveText('sin⁻¹');
  await testInfo.attach('phone-keyboard-fx', { body: await page.screenshot(), contentType: 'image/png' });
  await holdAndSlide(page, 'sin', 'sin⁻¹');
  expect(await latexOf(page, 'new-equation-row-2')).toContain('\\arcsin');

  // The tip does not come back.
  await page.reload();
  await openKeyboard(page, 'new-equation-row-1');
  await expect(page.getByTestId('phone-keyboard-tip')).toHaveCount(0);
});

test('the letters page types a keyword and a space into a declaration row', async ({ page }) => {
  await page.goto('/');
  await openKeyboard(page, 'new-equation-row-1');
  await tapKey(page, 'abc');
  await expect(layer(page)).toHaveId('rezanova-phone-letters');
  for (const letter of 'param') await tapKey(page, letter);
  await expect(page.locator('.ne-row').first()).toHaveAttribute('data-kind', 'math');
  await tapKey(page, 'space');
  await expect(page.locator('.ne-row').first()).toHaveAttribute('data-kind', 'param');
});

test('an empty graph opens ready to type, and Integration brings its answer into view', async ({ page }, testInfo) => {
  await page.goto('/');
  const menu = async (name: string) => {
    await page.getByTestId('workspace-tab-add-menu').tap();
    await page.getByTestId('workspace-tab-create-menu').getByRole('menuitem', { name, exact: true }).tap();
  };
  await menu('New Graph');
  const rail = page.locator('.graph-expression-rail');
  await expect(rail).toBeVisible();
  await expect(rail.locator('math-field').first()).toBeVisible();
  // Graphing's keyboard: the shared functions, and the names its plotter draws behind them.
  await rail.locator('math-field').first().tap();
  await showKeyboard(page);
  await tab(page, 'f(x)');
  await expect(key(page, '⌊x⌋').locator('.rz-more')).toHaveText('⌈x⌉');
  await hideKeyboard(page);
  await testInfo.attach('phone-graph-empty', { body: await page.screenshot(), contentType: 'image/png' });
  // With the list closed, the empty graph's prompt opens it again.
  await page.getByRole('button', { name: 'Collapse expression rail' }).tap();
  await expect(rail).toBeHidden();
  await page.getByTestId('graph-empty-open').tap();
  await expect(rail).toBeVisible();

  await menu('New Integration');
  await expect(page.locator('.new-integration-page > header')).toBeHidden();
  await page.getByTestId('new-integration-editor').evaluate((el) => {
    (el as HTMLElement & { setValue(value: string): void }).setValue('\\int \\frac{1}{x^2+1}\\,dx');
    el.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  await page.getByRole('button', { name: 'Integrate', exact: true }).tap();
  const result = page.getByTestId('integration-result');
  await expect(result).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  await expect.poll(async () => (await result.boundingBox())!.y, { timeout: 5000 }).toBeLessThan(40);
  await expect.poll(async () => (await result.boundingBox())!.y).toBeGreaterThanOrEqual(0);
  await testInfo.attach('phone-integration-answer', { body: await page.screenshot(), contentType: 'image/png' });
});
