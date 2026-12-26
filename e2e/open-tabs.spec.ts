// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { openTab } from './helpers';

// APP-FRAME1 (docs/architecture/app-shell/app-frame1-spec.md §10): the open tabs come back, and a closed one can be brought back.

const tabs = (page: Page) => page.getByTestId('workspace-tab');
const names = (page: Page) => tabs(page).getByRole('tab').allInnerTexts().then((all) => all.map((name) => name.replace(/\s+/gu, ' ').trim()));
const front = (page: Page) => page.locator('.workspace-tab.is-active [role="tab"]').innerText().then((name) => name.replace(/\s+/gu, ' ').trim());
const firstFormula = (page: Page) => page.locator('.graph-expression-list math-field').first().evaluate((field) => (field as HTMLElement & { value: string }).value);
const saved = (page: Page) => page.evaluate(() => Object.keys(localStorage).filter((key) => key.startsWith('rezanova.tabs.')).map((key) => JSON.parse(localStorage[key])));

async function graph(page: Page, formula: string) {
  await openTab(page, 'Graphing');
  await page.locator('.graph-expression-list math-field').first().evaluate((field, latex) => {
    (field as HTMLElement & { setValue(value: string): void }).setValue(latex); field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }, formula);
  await expect(page.getByTestId('graph-expression-row')).toHaveCount(1);
  await page.evaluate(() => (window as unknown as { mathVirtualKeyboard: { hide(): void } }).mathVirtualKeyboard.hide());
}

test.describe('on a computer', () => {
  test.beforeEach(async ({ page }) => { await page.setViewportSize({ width: 1280, height: 720 }); await page.goto('/'); });

  test('a reload brings every tab back, in its order, with its name, its contents and the graph’s view', async ({ page }) => {
    await graph(page, 'y=x^2-4'); await graph(page, 'y=2\\sin(x)'); await openTab(page, 'Notebook'); await openTab(page, 'Settings');
    await page.getByRole('tab', { name: 'Graphing 2' }).click(); await page.locator('.graph-viewport-panel').hover(); await page.mouse.wheel(0, -600);
    await expect.poll(async () => (await saved(page))[0]?.tabs[2]?.surfaceState.surface.viewport.xMax).not.toBe(10);
    const view = async () => (await saved(page))[0].tabs[2].surfaceState.surface.viewport; const before = await view();
    await page.reload();
    await expect(tabs(page)).toHaveCount(5);
    expect(await names(page)).toEqual(['Equation', 'Graphing', 'Graphing 2', 'Notebook', 'Settings']); expect(await front(page)).toBe('Graphing 2');
    await expect.poll(() => firstFormula(page)).toContain('sin'); expect(await view()).toEqual(before);
    await page.getByRole('tab', { name: 'Graphing', exact: true }).click(); await expect.poll(() => firstFormula(page)).toContain('x^2');
  });

  test('what was typed the moment before a reload, or before closing the tab, is there too', async ({ page }) => {
    await openTab(page, 'Graphing'); const field = page.locator('.graph-expression-list math-field').first(); await expect(field).toBeVisible();
    // Typed and gone in one step, before the page has handed the change to its tab.
    const typeAnd = (latex: string, then: 'reload' | 'close') => field.evaluate((one, [text, next]) => {
      (one as HTMLElement & { setValue(value: string): void }).setValue(text); one.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
      if (next === 'reload') window.location.reload(); else document.querySelector<HTMLElement>('.workspace-tab.is-active .workspace-tab-close')!.click();
    }, [latex, then] as const);
    await Promise.all([page.waitForEvent('load'), typeAnd('y=x+7', 'reload')]); await expect.poll(() => firstFormula(page)).toContain('7');
    await typeAnd('y=x+8', 'close'); await page.getByTestId('closed-tab-note').getByRole('button', { name: 'Undo' }).click(); await expect.poll(() => firstFormula(page)).toContain('8');
  });

  test('the last words of a notebook are there after a reload in the same moment', async ({ page }) => {
    await openTab(page, 'Notebook'); const text = page.locator('.notebook-rich-editor'); await text.click(); await page.keyboard.type('First words');
    await expect(page.getByText('Saved locally')).toBeVisible();
    for (const words of [' and more', ' and the last ones']) {
      await text.click(); await page.keyboard.press('Control+End');
      await Promise.all([page.waitForEvent('load'), page.evaluate((typed) => { document.execCommand('insertText', false, typed); window.location.reload(); }, words)]);
      await expect(text).toContainText(words);
    }
    await expect(text).toContainText('First words and more and the last ones'); await expect(page.getByText('Saved locally')).toBeVisible();
    // Saved like any other change: it is there without the copy too.
    await page.reload(); await expect(text).toContainText('First words and more and the last ones');
  });

  test('so are the last words of a very long notebook, and a formula in it', async ({ page }) => {
    await openTab(page, 'Notebook'); const text = page.locator('.notebook-rich-editor'); await text.click(); await page.keyboard.type('Start '); await page.getByRole('button', { name: 'Math', exact: true }).first().click();
    const field = text.locator('math-field').first(); await expect(field).toBeVisible();
    await Promise.all([page.waitForEvent('load'), field.evaluate((one) => {
      (one as HTMLElement & { setValue(value: string): void }).setValue('x^2+7'); one.dispatchEvent(new Event('input', { bubbles: true, composed: true })); window.location.reload();
    })]);
    await expect.poll(() => field.evaluate((one) => (one as HTMLElement & { value: string }).value)).toContain('7');
    // Beyond 150,000 characters the page gives the notebook its text a moment later.
    await text.locator('p').first().click(); await page.keyboard.press('Home'); await page.evaluate(() => document.execCommand('insertText', false, 'word '.repeat(32_000))); await expect(page.getByText('Saved locally')).toBeVisible({ timeout: 20_000 });
    await text.locator('p').first().click(); await page.keyboard.press('Home');
    await Promise.all([page.waitForEvent('load'), page.evaluate(() => { document.execCommand('insertText', false, 'LASTWORD '); window.location.reload(); })]);
    await expect(text).toContainText('LASTWORD', { timeout: 20_000 });
  });

  test('they come back after the window was closed; a second window starts with its own', async ({ context, page }) => {
    await graph(page, 'y=x^2-4');
    const second = await context.newPage(); await second.goto('/'); await expect(tabs(second)).toHaveCount(1); expect(await names(second)).toEqual(['Equation']);
    await second.close(); await page.close();
    const next = await context.newPage(); await next.goto('/'); await expect.poll(() => names(next)).toEqual(['Equation', 'Graphing']);
  });

  test('a closed tab offers Undo beside the buttons, over nothing, and comes back where it was', async ({ page }) => {
    await graph(page, 'y=x^2-4'); await graph(page, 'y=x^3'); await page.getByRole('button', { name: 'Close Graphing', exact: true }).click();
    const note = page.getByTestId('closed-tab-note'); await expect(note).toContainText('Graphing closed');
    const at = (await note.boundingBox())!; const strip = (await page.locator('.workspace-tabs-list').boundingBox())!;
    expect(at.y).toBeGreaterThanOrEqual(strip.y); expect(at.y + at.height).toBeLessThanOrEqual(strip.y + strip.height + 1);
    for (const tab of await tabs(page).all()) { const box = (await tab.boundingBox())!; expect(box.x + box.width).toBeLessThanOrEqual(at.x); }
    await note.getByRole('button', { name: 'Undo' }).click();
    await expect.poll(() => names(page)).toEqual(['Equation', 'Graphing', 'Graphing 2']); expect(await front(page)).toBe('Graphing 2'); await expect(note).toHaveCount(0);
  });

  test('a tab closed before a reload is still in the plus list, and "Forget closed tabs" empties it', async ({ page }) => {
    await graph(page, 'y=x^2-4'); await page.getByRole('button', { name: 'Close Graphing', exact: true }).click(); await expect(page.getByTestId('closed-tab-note')).toBeVisible();
    await page.reload(); await expect(page.getByTestId('closed-tab-note')).toHaveCount(0);
    await page.getByTestId('workspace-tab-add').click(); await page.getByTestId('closed-tabs').getByRole('menuitem', { name: 'Graphing' }).click();
    await expect.poll(() => firstFormula(page)).toContain('x^2');
    await page.getByRole('button', { name: 'Close Graphing', exact: true }).click(); await openTab(page, 'Settings'); await page.getByTestId('settings-category-privacy').click();
    await page.getByRole('button', { name: 'Forget closed tabs' }).click(); await expect(page.getByRole('button', { name: 'Forget closed tabs' })).toBeDisabled();
    await page.getByTestId('workspace-tab-add').click(); await expect(page.getByTestId('workspace-tab-create-menu')).toBeVisible(); await expect(page.getByTestId('closed-tabs')).toHaveCount(0);
  });

  test('with "Remember my open tabs" off nothing is kept, and the app starts with one empty tab', async ({ page }) => {
    await graph(page, 'y=x^2-4'); await expect.poll(async () => (await saved(page)).length).toBe(1);
    await openTab(page, 'Settings'); await page.getByTestId('settings-category-privacy').click(); await page.getByRole('switch', { name: 'Remember my open tabs' }).locator('xpath=..').click();
    await expect.poll(async () => (await saved(page)).length).toBe(0);
    // The setting itself is saved a moment after the click.
    await expect.poll(() => page.evaluate(() => localStorage.getItem('rezanova-cas:app-state:v1'))).toContain('"rememberTabs":false');
    await page.reload(); await expect(tabs(page)).toHaveCount(1); expect(await names(page)).toEqual(['Equation']); expect(await saved(page)).toEqual([]);
  });

  test('switched off in one window, nothing is kept in the other either', async ({ context, page }) => {
    await graph(page, 'y=x^2-4'); const second = await context.newPage(); await second.goto('/'); await graph(second, 'y=x^3'); await expect.poll(async () => (await saved(page)).length).toBe(2);
    await openTab(page, 'Settings'); await page.getByTestId('settings-category-privacy').click(); await page.getByRole('switch', { name: 'Remember my open tabs' }).locator('xpath=..').click();
    await expect.poll(async () => (await saved(page)).length).toBe(0);
    await openTab(second, 'Settings'); await second.getByTestId('settings-category-privacy').click(); await expect(second.getByRole('switch', { name: 'Remember my open tabs' })).not.toBeChecked();
    await second.reload(); await expect(tabs(second)).toHaveCount(1); expect(await saved(second)).toEqual([]);
    await second.getByTestId('workspace-tab').first().waitFor(); await page.reload(); await expect(tabs(page)).toHaveCount(1); expect(await saved(page)).toEqual([]);
  });

  test('a tab that stops the app at the start does so once: the next time an empty one is in front', async ({ page }) => {
    await graph(page, 'y=x^2-4'); await expect.poll(async () => (await saved(page))[0]?.tabs.length).toBe(2);
    await page.goto('/robots.txt');
    await page.evaluate(() => { const key = Object.keys(localStorage).find((name) => name.startsWith('rezanova.tabs.'))!; const session = JSON.parse(localStorage[key]); session.tabs[1].surfaceState.authoring.piecewiseDrafts = [null]; localStorage[key] = JSON.stringify(session); });
    await page.goto('/'); await expect(page.getByTestId('app-crash-screen')).toBeVisible(); await page.getByRole('button', { name: 'Reload' }).click();
    await expect.poll(() => names(page)).toEqual(['Equation', 'Graphing', 'Equation 2']); expect(await front(page)).toBe('Equation 2');
  });

  test('the note shares a narrow strip full of tabs with them, and nothing leaves the window', async ({ page }) => {
    for (let count = 0; count < 6; count += 1) await openTab(page, 'Integration');
    await graph(page, 'y=x^2'); await page.setViewportSize({ width: 700, height: 600 }); await page.getByRole('button', { name: 'Close Graphing', exact: true }).click();
    const at = (await page.getByTestId('closed-tab-note').boundingBox())!; expect(at.x + at.width).toBeLessThanOrEqual(700);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(700);
    const open = (await page.locator('.workspace-tab.is-active').boundingBox())!; const end = (await page.locator('.workspace-tabs-end').boundingBox())!;
    expect(open.x).toBeGreaterThanOrEqual(-1); expect(open.x + open.width).toBeLessThanOrEqual(end.x + 1);
  });
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

  test('the closed tab’s place in the list offers Undo, and the plus list keeps it', async ({ page }) => {
    await page.goto('/'); await graph(page, 'y=x^2-4'); await graph(page, 'y=x^3');
    await page.getByTestId('phone-bar-title').tap(); await page.getByRole('menuitem', { name: 'Close Graphing', exact: true }).tap();
    const list = page.getByTestId('phone-tab-list'); const note = list.getByTestId('closed-tab-note'); await expect(note).toContainText('Graphing closed');
    const rows = await list.getByTestId('phone-tab').evaluateAll((all) => all.map((row) => row.getBoundingClientRect().top)); const at = (await note.boundingBox())!;
    expect(at.y).toBeGreaterThan(rows[0]); expect(at.y).toBeLessThan(rows[1]);
    const undo = note.getByRole('menuitem', { name: 'Undo' }); expect((await undo.boundingBox())!.height).toBeGreaterThanOrEqual(40);
    await undo.tap(); await expect(list.getByTestId('phone-tab')).toHaveCount(3); await expect(note).toHaveCount(0);
    await page.getByRole('menuitem', { name: 'Close Graphing', exact: true }).tap(); await page.keyboard.press('Escape');
    await page.getByTestId('workspace-tab-add').tap(); await page.getByTestId('closed-tabs').getByRole('menuitem', { name: 'Graphing' }).tap();
    await expect.poll(() => firstFormula(page)).toContain('x^2');
  });
});
