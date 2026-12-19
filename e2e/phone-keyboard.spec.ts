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

/** Touching a field opens the keyboard (PHONE-KEYBOARD-FIX): no script opens it in these tests. */
async function openKeyboard(page: Page, testId: string) {
  await page.getByTestId(testId).tap();
  await expect(layer(page)).toBeVisible();
}

/** The middle of a field's own keyboard icon (inside MathLive's shadow tree, so it is tapped by its place on screen). */
const iconOf = (page: Page, testId: string) => page.getByTestId(testId).evaluate((el) => {
  const box = el.shadowRoot!.querySelector('[part=virtual-keyboard-toggle]')!.getBoundingClientRect();
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
});
const tapIcon = async (page: Page, testId: string) => { const at = await iconOf(page, testId); await page.touchscreen.tap(at.x, at.y); };
/** The field that holds the browser's focus, by its test id. */
const focusedField = (page: Page) => page.evaluate(() => document.activeElement?.getAttribute('data-testid') ?? null);

/**
 * Makes this browser treat focus as iOS does (the user's iPhone 15 Pro, Chrome): a `focus()` call that is not made
 * inside a touch, click or key event is ignored. MathLive focuses a touched field from a timer, which iOS drops.
 */
function focusOnlyInsideUserEvents() {
  let inside = false;
  for (const type of ['touchend', 'pointerup', 'mousedown', 'mouseup', 'click', 'keydown', 'keyup']) {
    window.addEventListener(type, () => { inside = true; setTimeout(() => { inside = false; }, 0); }, true);
  }
  const focus = HTMLElement.prototype.focus;
  HTMLElement.prototype.focus = function focusAsIosDoes(this: HTMLElement, options?: FocusOptions) { if (inside) focus.call(this, options); };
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

// PHONE-KEYBOARD-FIX (user, 2026-12-19, on an iPhone 15 Pro in Chrome): touching a field opens the keyboard, the icon
// answers the first tap on any row, a tap elsewhere closes the keyboard, and the touched field stays above the keys.
test('touching a field opens the keyboard, its icon closes and opens it, and a tap elsewhere closes it', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('new-equation-row-1')).toBeVisible();
  expect(await keyboardVisible(page)).toBe(false);
  // The icon of a row that was never touched opens the keyboard on the first tap, and closes it on the next.
  await tapIcon(page, 'new-equation-row-1');
  await expect(layer(page)).toBeVisible();
  expect(await focusedField(page)).toBe('new-equation-row-1');
  await tapIcon(page, 'new-equation-row-1');
  await expect.poll(() => keyboardVisible(page)).toBe(false);
  // Touching the field opens it again, and the keys type into that field.
  await page.getByTestId('new-equation-row-1').tap();
  await expect(layer(page)).toBeVisible();
  for (const label of ['x', '=', '7']) await tapKey(page, label);
  expect(await latexOf(page, 'new-equation-row-1')).toBe('x=7');
  // Add row moves the focus to the new row: the keyboard stays, and types there.
  await page.getByRole('button', { name: '+ Add row' }).tap();
  await expect(page.getByTestId('new-equation-row-3')).toBeVisible();
  await page.waitForTimeout(600);
  expect(await keyboardVisible(page)).toBe(true);
  await tapKey(page, 'y');
  expect(await latexOf(page, 'new-equation-row-3')).toBe('y');
  // A tap on anything else closes it.
  await page.getByRole('button', { name: 'Real', exact: true }).tap();
  await expect.poll(() => keyboardVisible(page)).toBe(false);
});

test('on a browser that ignores late focus calls (iOS), a touch still focuses the field, opens the keyboard and types', async ({ page }) => {
  await page.addInitScript(focusOnlyInsideUserEvents);
  await page.goto('/');
  await page.getByTestId('new-equation-row-1').tap();
  await expect(layer(page)).toBeVisible();
  // The touch itself gave the field the browser's focus; without it the field's icon would not answer touches.
  expect(await focusedField(page)).toBe('new-equation-row-1');
  for (const label of ['x', '=', '7']) await tapKey(page, label);
  expect(await latexOf(page, 'new-equation-row-1')).toBe('x=7');
  await tapIcon(page, 'new-equation-row-1');
  await expect.poll(() => keyboardVisible(page)).toBe(false);
  await tapIcon(page, 'new-equation-row-1');
  await expect(layer(page)).toBeVisible();
  // Another row: the same from its icon, never touched before.
  await hideKeyboard(page);
  await tapIcon(page, 'new-equation-row-2');
  await expect(layer(page)).toBeVisible();
  expect(await focusedField(page)).toBe('new-equation-row-2');
  await tapKey(page, 'y');
  expect(await latexOf(page, 'new-equation-row-2')).toBe('y');
});

test('a field at the bottom of the screen ends up above the keys when it is touched', async ({ page }) => {
  await page.goto('/');
  for (let added = 0; added < 5; added += 1) await page.getByRole('button', { name: '+ Add row' }).tap();
  const last = page.getByTestId('new-equation-row-7');
  await expect(last).toBeVisible();
  expect(await keyboardVisible(page)).toBe(false);
  await last.evaluate((el) => el.scrollIntoView({ block: 'end' }));
  const before = (await last.boundingBox())!;
  await page.touchscreen.tap(before.x + 60, before.y + before.height / 2);
  await expect(layer(page)).toBeVisible();
  const keysTop = await page.evaluate(() => window.innerHeight - (window as unknown as { mathVirtualKeyboard: { boundingRect: DOMRect } }).mathVirtualKeyboard.boundingRect.height);
  await expect.poll(async () => { const box = (await last.boundingBox())!; return box.y + box.height; }).toBeLessThanOrEqual(keysTop);
});
