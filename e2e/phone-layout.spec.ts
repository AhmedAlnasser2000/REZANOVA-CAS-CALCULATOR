// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openTab } from './helpers';

// APP-FRAME1, F4 (docs/architecture/app-shell/app-frame1-spec.md): a phone has one title bar, its menus come up from the
// bottom, and Graphing gives the screen to the graph, with the list and Analyze as sheets under it.
test.skip(({ browserName }) => browserName === 'firefox', 'Firefox has no phone emulation');

const UPRIGHT = { width: 390, height: 844 }; const SIDEWAYS = { width: 844, height: 390 };
const phone = (viewport: { width: number; height: number }) => ({ viewport, isMobile: true, hasTouch: true });
const PAGES = ['Equation', 'Graphing', 'Integration', 'Notebook', 'Guide', 'History', 'Settings'] as const;

const sheet = (page: Page) => page.locator('.graph-sheet:not(.is-analyze)');
const handle = (page: Page) => sheet(page).getByTestId('graph-sheet-handle');
const viewport = (page: Page) => page.locator('.graph-viewport-panel');
const boxOf = async (one: Locator) => (await one.boundingBox())!;
const share = async (page: Page) => { const { width, height } = await boxOf(viewport(page)); const { width: w, height: h } = page.viewportSize()!; return (width * height) / (w * h); };
const inside = (inner: { y: number; height: number }, top: number, bottom: number) => inner.y >= top - 1 && inner.y + inner.height <= bottom + 1;
const keysTop = (page: Page) => page.evaluate(() => { const board = (window as unknown as { mathVirtualKeyboard?: { visible: boolean; boundingRect: DOMRect } }).mathVirtualKeyboard; return board?.visible ? innerHeight - board.boundingRect.height : innerHeight; });
/** Everything one can touch that is smaller than a finger. */
const small = (page: Page, selector: string, least: number) => page.locator(selector).evaluateAll((all, size) => all.map((one) => {
  const { width, height } = one.getBoundingClientRect(); return `${one.getAttribute('aria-label') ?? one.textContent} ${Math.round(width)}×${Math.round(height)}`;
}).filter((text) => { const [, width, height] = /(\d+)×(\d+)$/u.exec(text)!; return Number(width) > 0 && Math.min(Number(width), Number(height)) < size; }), least);

async function graphs(page: Page, formulas: readonly string[]) {
  await page.goto('/'); await openTab(page, 'Graphing');
  const fields = page.locator('.graph-expression-list math-field');
  for (const [index, formula] of formulas.entries()) {
    await fields.nth(index).evaluate((field, latex) => { (field as HTMLElement & { setValue(value: string): void }).setValue(latex); field.dispatchEvent(new Event('input', { bubbles: true, composed: true })); }, formula);
    await expect(page.getByTestId('graph-expression-row')).toHaveCount(index + 1);
  }
  await page.evaluate(() => (window as unknown as { mathVirtualKeyboard: { hide(): void } }).mathVirtualKeyboard.hide());
}

test.describe('upright', () => {
  test.use(phone(UPRIGHT));

  test('every page has one title bar and no strip of tabs, and Settings and History have no bottom line', async ({ page }) => {
    await page.goto('/');
    for (const name of PAGES) {
      if (name !== 'Equation') await openTab(page, name);
      await expect(page.getByTestId('phone-bar-title')).toHaveText(name); await expect(page.getByTestId('workspace-tab')).toHaveCount(0);
      const bar = await boxOf(page.getByTestId('phone-bar')); expect(bar.y).toBe(0); expect(bar.height).toBeLessThanOrEqual(48);
    }
    await expect(page.locator('.app-page-shell-footer')).toBeHidden();
    await page.getByRole('combobox', { name: 'Settings section' }).tap(); await page.getByRole('option', { name: 'Graphing' }).tap();
    await expect(page.getByRole('heading', { name: 'Keys and mouse actions' })).toBeVisible();
    await openTab(page, 'History'); await expect(page.locator('.app-page-shell-footer')).toBeHidden(); await expect(page.locator('.history-page-timeline')).toBeHidden();
  });

  test('the title lists the open tabs with their formula; one is opened, closed and renamed there', async ({ page }) => {
    await graphs(page, ['y=x^2-4']); await openTab(page, 'Graphing');
    const title = page.getByTestId('phone-bar-title'); await expect(title).toHaveText('Graphing 2'); await title.tap();
    const list = page.getByTestId('phone-tab-list'); await expect(list.getByTestId('phone-tab')).toHaveCount(3);
    await expect(list.getByRole('menuitemradio', { checked: true })).toHaveText('Graphing 2');
    await expect(list.getByTestId('phone-tab').nth(1).locator('.phone-tab-formula .katex, .phone-tab-formula math, .phone-tab-formula [class*="ML__"]').first()).toBeVisible();
    await list.getByRole('menuitem', { name: 'Close Equation' }).tap(); await expect(list.getByTestId('phone-tab')).toHaveCount(2);
    await list.getByRole('menuitemradio').first().tap(); await expect(list).toHaveCount(0); await expect(title).toHaveText('Graphing');
    await title.tap(); await page.getByRole('menuitem', { name: 'Rename Graphing' }).tap();
    await page.getByTestId('phone-bar').getByRole('textbox').fill('Parabola'); await page.keyboard.press('Enter'); await expect(title).toHaveText('Parabola');
  });

  test('menus come up from the bottom with finger-sized rows, and a tap beside one only closes it', async ({ page }) => {
    await graphs(page, ['y=x^2']);
    const menus = [['workspace-tab-add', '.anchored-menu'], ['workspace-tab-add-menu', '.anchored-menu'], ['phone-bar-title', '.anchored-menu'], ['graph-domain-menu', '.anchored-menu'],
      ['graph-row-more', '.anchored-menu'], ['graph-toolbar-more', '.graph-toolbar-more-menu']] as const;
    for (const [button, menu] of menus) {
      await page.getByTestId(button).first().tap();
      const box = await boxOf(page.locator(menu)); expect(box.x, button).toBe(0); expect(box.width, button).toBe(UPRIGHT.width); expect(Math.round(box.y + box.height), button).toBe(UPRIGHT.height);
      expect(await small(page, `${menu} :is([role^="menuitem"], .graph-toolbar-button)`, 48), button).toEqual([]);
      await page.touchscreen.tap(330, 22); await expect(page.locator(menu), button).toHaveCount(0);
      await expect(page.locator('html'), button).not.toHaveAttribute('data-sheet', 'open');
    }
  });

  test('the graph has two thirds of the screen, and more with the list low', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'y=2\\sin(x)', 'x^2+y^2=9']);
    expect(await share(page)).toBeGreaterThanOrEqual(0.65);
    await handle(page).tap(); await expect(sheet(page)).toHaveAttribute('data-rest', 'low'); await expect.poll(() => share(page)).toBeGreaterThan(0.77);
    const row = await boxOf(page.getByTestId('graph-expression-row').first()); expect(inside(row, 0, UPRIGHT.height)).toBe(true);
    await handle(page).focus(); await page.keyboard.press('ArrowUp'); await page.keyboard.press('ArrowUp'); await expect(sheet(page)).toHaveAttribute('data-rest', 'full');
    await page.keyboard.press('ArrowDown'); await expect(sheet(page)).toHaveAttribute('data-rest', 'half');
  });

  test('the graph keeps its size while the list is dragged, and the list rests where it is let go', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'y=2\\sin(x)']);
    const before = await boxOf(viewport(page)); const from = await boxOf(handle(page)); const x = from.x + 60; const y = from.y + 14;
    await page.mouse.move(x, y); await page.mouse.down(); const seen: number[] = [];
    for (let step = 1; step <= 12; step++) { await page.mouse.move(x, y - step * 30); seen.push((await boxOf(viewport(page))).height); }
    expect(new Set(seen.map(Math.round))).toEqual(new Set([Math.round(before.height)]));
    expect((await boxOf(sheet(page))).y).toBeLessThan(from.y - 300);
    await page.mouse.up(); await expect(sheet(page)).toHaveAttribute('data-rest', 'full');
    expect(Math.round((await boxOf(viewport(page))).height)).toBe(Math.round(before.height));
    const top = await boxOf(handle(page)); await page.mouse.move(x, top.y + 14); await page.mouse.down();
    for (let step = 1; step <= 12; step++) await page.mouse.move(x, top.y + 14 + step * 60);
    await page.mouse.up(); await expect(sheet(page)).toHaveAttribute('data-rest', 'low');
  });

  test('the row being typed in and the graph are both above the keys', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'y=2\\sin(x)', 'x^2+y^2=9']);
    await page.locator('.graph-expression-list math-field').nth(1).tap(); await expect(page.locator('html')).toHaveAttribute('data-keyboard', 'open');
    const seen = async (index: number) => { const row = await boxOf(page.locator('.graph-expression-list math-field').nth(index)); const top = await boxOf(page.locator('.graph-sheet:not(.is-analyze) .graph-sheet-top')); return inside(row, top.y + top.height, await keysTop(page)); };
    await expect.poll(() => seen(1)).toBe(true); expect((await boxOf(viewport(page))).height).toBeGreaterThan(200);
    await page.locator('.graph-expression-list math-field').nth(3).evaluate((field) => (field as HTMLElement).focus()); await expect.poll(() => seen(3)).toBe(true);
  });

  test('Analyze is a sheet of its own; closing it gives the exact view back', async ({ page }) => {
    await graphs(page, ['y=x^2-4']); await expect(viewport(page).locator('.graph-svg-viewport')).toBeVisible();
    const numbers = () => page.locator('.graph-svg-ticks text').evaluateAll((all) => all.map((one) => { const { x, y } = one.getBoundingClientRect(); return `${one.textContent} at ${Math.round(x)}, ${Math.round(y)}`; }).sort()); await expect.poll(async () => (await numbers()).length).toBeGreaterThan(8); const before = await numbers();
    await page.getByRole('button', { name: 'Analyze', exact: true }).tap(); const analyze = page.locator('.graph-sheet.is-analyze'); await expect(analyze).toBeVisible(); await expect(sheet(page)).toBeHidden();
    const graph = await boxOf(viewport(page)); const box = await boxOf(analyze); expect(box.y).toBeGreaterThanOrEqual(graph.y + graph.height - 1); expect(Math.round(box.y + box.height)).toBe(UPRIGHT.height);
    await analyze.getByRole('button', { name: /close/iu }).tap(); await expect(sheet(page)).toBeVisible(); await expect.poll(numbers).toEqual(before);
  });

  test('every control of Graphing is finger-sized, down to a small phone', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'z^5-1']);
    for (const width of [390, 360]) {
      await page.setViewportSize({ width, height: width === 360 ? 640 : 844 });
      expect(await small(page, '.phone-bar button, .graph-toolbar:not([inert]) .graph-toolbar-button, .graph-domain-menu-button, .graph-sheet .graph-icon-button', 40), `${width}`).toEqual([]);
      const bar = await boxOf(page.locator('.graph-toolbar')); const last = await boxOf(page.getByTestId('graph-toolbar-more')); expect(last.x + last.width).toBeLessThanOrEqual(bar.x + bar.width);
      expect(await share(page), `${width}`).toBeGreaterThanOrEqual(width === 360 ? 0.6 : 0.65);
    }
  });

  test('turning the phone with a menu, the sheet or the keyboard open leaves everything in its place', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'y=2\\sin(x)']);
    const wide = () => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    await page.getByTestId('workspace-tab-add').tap(); await page.setViewportSize(SIDEWAYS);
    const menu = page.locator('.anchored-menu'); if (await menu.count()) { const box = await boxOf(menu); expect(inside(box, 0, SIDEWAYS.height)).toBe(true); await page.keyboard.press('Escape'); }
    await expect(page.locator('html')).not.toHaveAttribute('data-sheet', 'open'); expect(await wide()).toBeLessThanOrEqual(0); await expect(page.locator('.graph-sheet')).toHaveCount(0);
    await page.setViewportSize(UPRIGHT); await handle(page).focus(); await page.keyboard.press('ArrowUp'); await expect(sheet(page)).toHaveAttribute('data-rest', 'full');
    await page.setViewportSize(SIDEWAYS); await expect.poll(async () => (await boxOf(viewport(page))).height).toBeGreaterThan(300); await page.setViewportSize(UPRIGHT);
    await page.locator('.graph-expression-list math-field').first().tap(); await expect(page.locator('html')).toHaveAttribute('data-keyboard', 'open');
    await page.setViewportSize(SIDEWAYS); await expect.poll(async () => { const graph = await boxOf(viewport(page)); return inside(graph, 0, await keysTop(page)); }).toBe(true); expect(await wide()).toBeLessThanOrEqual(0);
  });
});

test.describe('on its side', () => {
  test.use(phone(SIDEWAYS));

  test('one bar holds the tools; with the list closed the graph has four fifths of the screen', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'y=2\\sin(x)', 'x^2+y^2=9']);
    await expect(page.getByTestId('phone-bar').getByRole('toolbar', { name: 'Graph controls' })).toBeVisible();
    const tools = page.getByTestId('phone-bar').locator('.graph-toolbar'); const add = await boxOf(page.getByTestId('workspace-tab-add'));
    for (const domain of ['Real', 'Complex', 'Both']) {
      await page.getByTestId('graph-domain-menu').tap(); await page.getByRole('menuitemradio', { name: domain, exact: true }).tap();
      const last = await boxOf(tools.getByTestId('graph-toolbar-more')); expect(last.x + last.width, domain).toBeLessThanOrEqual(add.x + 1);
    }
    await page.getByRole('button', { name: 'Collapse expression rail' }).tap(); expect(await share(page)).toBeGreaterThanOrEqual(0.8);
    await page.getByRole('button', { name: 'Analyze', exact: true }).tap(); const graph = await boxOf(viewport(page)); const analyze = await boxOf(page.locator('.graph-analyze-overlay'));
    expect(analyze.x).toBeGreaterThanOrEqual(graph.x + graph.width - 1);
    await page.getByRole('button', { name: 'Expand expression rail' }).tap(); await expect(page.locator('.graph-analyze-overlay')).toHaveCount(0);
  });

  test('the row being typed in and part of the graph are above the keys', async ({ page }) => {
    await graphs(page, ['y=x^2-4', 'y=2\\sin(x)', 'x^2+y^2=9']); const row = page.locator('.graph-expression-list math-field').last();
    await row.tap(); await expect(page.locator('html')).toHaveAttribute('data-keyboard', 'open');
    await expect.poll(async () => inside(await boxOf(row), 0, await keysTop(page))).toBe(true);
    const graph = await boxOf(viewport(page)); expect(graph.height).toBeGreaterThan(90); expect(graph.y + graph.height).toBeLessThanOrEqual(await keysTop(page) + 1);
  });

  test('menus open at their button and stay inside the window; the title bar stays while a long page scrolls', async ({ page }) => {
    await page.goto('/'); await openTab(page, 'Settings');
    for (const button of ['workspace-tab-add', 'workspace-tab-add-menu', 'phone-bar-title']) {
      await page.getByTestId(button).tap(); const at = await boxOf(page.getByTestId(button)); const menu = await boxOf(page.locator('.anchored-menu'));
      expect(Math.abs(menu.y - at.y - at.height), button).toBeLessThanOrEqual(8); expect(inside(menu, 0, SIDEWAYS.height), button).toBe(true); expect(menu.x).toBeGreaterThanOrEqual(0); expect(menu.x + menu.width).toBeLessThanOrEqual(SIDEWAYS.width);
      await page.keyboard.press('Escape'); await expect(page.locator('.anchored-menu')).toHaveCount(0);
    }
    await page.mouse.move(400, 250); await page.mouse.wheel(0, 500); await expect.poll(async () => Math.round((await boxOf(page.getByTestId('phone-bar'))).y)).toBe(0);
  });
});
