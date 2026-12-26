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

test('every key shows and types its own symbol, whatever numbers MathLive draws for its keys', async ({ page }) => {
  // MathLive names its keys at random, and two could get one name: 4 on the 7 key. Here it always draws the same number.
  await page.addInitScript(() => { Math.random = () => 0.5; });
  await page.goto('/');
  await openKeyboard(page, 'new-equation-row-1');
  const names = await page.locator('.ML__keyboard .MLK__layer .MLK__row > div').evaluateAll((keys) => keys.map((element) => element.id));
  expect(names.length).toBeGreaterThan(100);
  expect(new Set(names).size).toBe(names.length);
  for (const label of ['7', '−', '4', 'x', '=', '9']) await tapKey(page, label);
  expect(await latexOf(page, 'new-equation-row-1')).toBe('7-4x=9');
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
    await page.getByTestId('workspace-tab-add').tap();
    await page.getByTestId('workspace-tab-create-menu').getByRole('menuitem', { name, exact: true }).tap();
  };
  await menu('Graphing');
  const rail = page.locator('.graph-expression-rail');
  await expect(rail).toBeVisible();
  await expect(rail.locator('math-field').first()).toBeVisible();
  // Graphing's keyboard: the shared functions, and the names its plotter draws behind them.
  await rail.locator('math-field').first().tap();
  await tab(page, 'f(x)');
  await expect(key(page, '⌊x⌋').locator('.rz-more')).toHaveText('⌈x⌉');
  await hideKeyboard(page);
  await testInfo.attach('phone-graph-empty', { body: await page.screenshot(), contentType: 'image/png' });
  // A phone turned on its side shows the graph alone: the empty graph's prompt opens the list.
  await page.setViewportSize({ width: 812, height: 375 });
  await expect(rail).toBeHidden();
  await page.getByTestId('graph-empty-open').tap();
  await expect(rail).toBeVisible();
  await page.setViewportSize({ width: 375, height: 812 });

  await menu('Integration');
  await expect(page.locator('.new-integration-page > header')).toBeHidden();
  await page.getByTestId('new-integration-editor').evaluate((el) => {
    (el as HTMLElement & { setValue(value: string): void }).setValue('\\int \\frac{1}{x^2+1}\\,dx');
    el.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  await page.getByRole('button', { name: 'Integrate', exact: true }).tap();
  const result = page.getByTestId('integration-result');
  await expect(result).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  // Right under the tab strip, which stays on the screen, or as high as a short page lets it go.
  await expect.poll(async () => {
    const strip = (await page.locator('.workspace-tabs-shell').boundingBox())!; const under = (await result.boundingBox())!.y - strip.y - strip.height;
    const atEnd = await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight - window.scrollY < 1);
    return under >= 0 && (under < 40 || atEnd);
  }, { timeout: 5000 }).toBe(true);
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

// A sweep across a long input only scrolls it; selecting takes a long press first (user, 2026-12-19, on the iPhone:
// "the input is highlighted and scrolled while being highlighted").
test('a sweep across a long input scrolls it without selecting, and a long press then a drag selects', async ({ page, context }) => {
  await page.goto('/');
  const field = page.getByTestId('new-equation-row-1');
  await field.evaluate((el) => {
    (el as HTMLElement & { setValue(value: string): void }).setValue('x^2+3x+5+7y+9z+11a+13b+15c+17d+19e+21f+23g=1234567890');
    el.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  type Probe = HTMLElement & { selectionIsCollapsed: boolean; position: number };
  const read = () => field.evaluate((el) => ({
    scrolled: Math.round(el.shadowRoot!.querySelector('[part=content]')!.scrollLeft),
    collapsed: (el as Probe).selectionIsCollapsed,
    caret: (el as Probe).position,
  }));
  const touch = await context.newCDPSession(page);
  const box = (await field.boundingBox())!;
  const y = box.y + box.height / 2;
  /** A finger put down at `from`, rested for `rest` ms, then moved to `to` and lifted. */
  const drag = async (from: number, to: number, rest: number) => {
    await touch.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: box.x + from, y, id: 1 }] });
    await page.waitForTimeout(rest);
    for (let step = 1; step <= 12; step += 1) {
      await touch.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: box.x + from + ((to - from) * step) / 12, y, id: 1 }] });
      await page.waitForTimeout(25);
    }
    await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    await page.waitForTimeout(400);
  };

  const start = await read();
  expect(start).toMatchObject({ scrolled: 0, collapsed: true });
  // A long press as the very first touch (it also focuses the field, and MathLive redraws at once): it selects.
  await drag(200, 60, 950);
  const first = await read();
  expect(first.collapsed).toBe(false);
  expect(first.scrolled).toBeLessThan(20);
  await expect(layer(page)).toBeVisible();
  await page.reload();
  await field.evaluate((el) => {
    (el as HTMLElement & { setValue(value: string): void }).setValue('x^2+3x+5+7y+9z+11a+13b+15c+17d+19e+21f+23g=1234567890');
    el.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  // A field that was never touched scrolls under a sweep, nothing is selected, and the caret stays where it was.
  await drag(220, 40, 0);
  const swept = await read();
  expect(swept.scrolled).toBeGreaterThan(100);
  expect(swept).toMatchObject({ collapsed: true, caret: start.caret });
  expect(await keyboardVisible(page)).toBe(false);
  // And back.
  await drag(60, 240, 0);
  expect((await read()).scrolled).toBeLessThan(swept.scrolled - 100);
  expect((await read()).collapsed).toBe(true);
  // A pause of half a second before the sweep is still a sweep (the long press is 0.7 s; at 0.45 s such a sweep selected).
  const paused = await read();
  await drag(220, 40, 500);
  const afterPause = await read();
  expect(afterPause.collapsed).toBe(true);
  expect(afterPause.scrolled).toBeGreaterThan(paused.scrolled + 100);
  await drag(60, 240, 0);
  // A long press, then a drag: the field stays still and what the finger crossed is selected.
  const rested = await read();
  await drag(220, 40, 950);
  const selected = await read();
  expect(selected.collapsed).toBe(false);
  expect(Math.abs(selected.scrolled - rested.scrolled)).toBeLessThan(20);
});

// OFFLINE1 decision 30 (user, 2026-12-19): after a long press a bar above the field offers Cut, Copy, Paste and Select
// all; with nothing selected it offers Paste and Select all.
test('a long press brings up the edit bar: copy a selection, then paste it into another row', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/');
  const first = page.getByTestId('new-equation-row-1');
  await first.evaluate((el) => {
    (el as HTMLElement & { setValue(value: string): void }).setValue('x^2+3x+5=0');
    el.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  const touch = await context.newCDPSession(page);
  /** A long press at `from` on a field, dragged to `to` (the same point for a press without a drag). */
  const longPress = async (testId: string, from: number, to: number) => {
    const box = (await page.getByTestId(testId).boundingBox())!;
    const y = box.y + box.height / 2;
    await touch.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: box.x + from, y, id: 1 }] });
    await page.waitForTimeout(950);
    for (let step = 1; step <= 8 && to !== from; step += 1) {
      await touch.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: box.x + from + ((to - from) * step) / 8, y, id: 1 }] });
      await page.waitForTimeout(25);
    }
    await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  };
  const bar = page.getByTestId('phone-edit-bar');
  const offered = bar.locator('button:not([hidden])');

  await longPress('new-equation-row-1', 150, 30);
  await expect(bar).toBeVisible();
  await expect(offered).toHaveText(['Cut', 'Copy', 'Paste', 'Select all']);
  // Just above the field, on screen, each button a finger-sized target.
  const field = (await first.boundingBox())!;
  const shown = (await bar.boundingBox())!;
  expect(shown.y + shown.height).toBeLessThanOrEqual(field.y);
  expect(field.y - (shown.y + shown.height)).toBeLessThan(16);
  expect(shown.x).toBeGreaterThanOrEqual(0);
  expect(shown.x + shown.width).toBeLessThanOrEqual(page.viewportSize()!.width);
  for (const box of await offered.evaluateAll((buttons) => buttons.map((button) => button.getBoundingClientRect().height))) expect(box).toBeGreaterThanOrEqual(40);
  // The keyboard is open too, and its own edit icons know about the selection.
  await expect(layer(page)).toBeVisible();
  await expect(page.locator('.ML__keyboard')).toHaveClass(/can-copy/u);

  const selected = await first.evaluate((el) => (el as HTMLElement & { getValue(start: unknown, format: string): string; selection: unknown }).getValue((el as unknown as { selection: unknown }).selection, 'latex'));
  expect(selected.length).toBeGreaterThan(0);
  await offered.filter({ hasText: 'Copy' }).tap();
  await expect(bar).toBeHidden();
  // The tap on the bar kept the keyboard and the field.
  expect(await keyboardVisible(page)).toBe(true);
  expect(await focusedField(page)).toBe('new-equation-row-1');

  // A long press on an empty row, without a drag: Paste only.
  await longPress('new-equation-row-2', 120, 120);
  await expect(bar).toBeVisible();
  await expect(offered).toHaveText(['Paste']);
  await offered.filter({ hasText: 'Paste' }).tap();
  // What was copied arrives as maths (MathLive copies it between `$$` marks), and the page reads the row.
  await expect.poll(() => latexOf(page, 'new-equation-row-2')).toBe(selected);
  await expect(page.locator('.ne-row').nth(1)).not.toHaveAttribute('data-row-kind', 'empty');

  // Select all, then Cut empties the row.
  await longPress('new-equation-row-2', 120, 120);
  await expect(offered).toHaveText(['Paste', 'Select all']);
  await offered.filter({ hasText: 'Select all' }).tap();
  await expect(offered).toHaveText(['Cut', 'Copy', 'Paste', 'Select all']);
  await offered.filter({ hasText: 'Cut' }).tap();
  await expect.poll(() => latexOf(page, 'new-equation-row-2')).toBe('');
  // A touch elsewhere takes the bar away.
  await longPress('new-equation-row-1', 150, 150);
  await expect(bar).toBeVisible();
  await page.getByRole('button', { name: 'Real', exact: true }).tap();
  await expect(bar).toBeHidden();
});
