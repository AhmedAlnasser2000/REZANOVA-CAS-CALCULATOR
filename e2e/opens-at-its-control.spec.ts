// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openTab, setMathFieldLatex } from './helpers';

// APP-FRAME1: whatever opens, opens at the control that asked for it, inside the window and on top. The menus of the tab
// strip are in app-frame.spec.ts.

const WINDOWS = [{ width: 1440, height: 810 }, { width: 1280, height: 720 }, { width: 844, height: 390 }, { width: 390, height: 844 }, { width: 360, height: 640 }];

/** How the open layer stands to its control: its distance above or below, whether it shares its width, is inside the window and on top. */
const standing = async (control: Locator, layer: Locator) => layer.evaluate((element, button) => {
  const [a, b] = [element.getBoundingClientRect(), button!.getBoundingClientRect()]; const over = document.elementFromPoint((a.left + a.right) / 2, (a.top + a.bottom) / 2);
  return { away: Math.round(Math.max(a.top - b.bottom, b.top - a.bottom)), beside: a.left <= b.right && a.right >= b.left, inside: a.left >= 0 && a.top >= 0 && a.right <= innerWidth && a.bottom <= innerHeight, onTop: over === null || element.contains(over) || getComputedStyle(element).pointerEvents === 'none' };
}, await control.elementHandle());

async function expectAt(control: Locator, layer: Locator, where: string) {
  await expect(layer, where).toBeVisible(); const at = await standing(control, layer);
  expect(at, where).toMatchObject({ beside: true, inside: true, onTop: true }); expect(at.away, where).toBeGreaterThanOrEqual(0); expect(at.away, where).toBeLessThanOrEqual(8);
}

/** Opens every dropdown that shows now, and closes it again without changing anything. */
async function everyDropdown(page: Page, where: string) {
  expect(await page.locator('select').count(), `${where}: a dropdown of the browser`).toBe(0);
  const all = page.locator('button.dropdown:not([aria-haspopup="menu"]):visible'); const count = await all.count();
  for (let index = 0; index < count; index += 1) {
    const dropdown = all.nth(index); const before = await dropdown.getAttribute('value'); await dropdown.scrollIntoViewIfNeeded(); await dropdown.click();
    await expectAt(dropdown, page.getByRole('listbox'), `${where}: ${await dropdown.getAttribute('aria-label')}`);
    await page.keyboard.press('Escape'); await expect(page.getByRole('listbox')).toHaveCount(0); await expect(dropdown).toBeFocused(); await expect(dropdown).toHaveAttribute('value', before!);
  }
  return count;
}

test('every dropdown opens at its button, inside the window and on top', async ({ page }) => {
  await page.goto('/');
  const each = async (name: string, least: number, prepare?: () => Promise<unknown>) => {
    await page.setViewportSize(WINDOWS[0]!); await prepare?.(); await expect.poll(() => page.locator('button.dropdown:not([aria-haspopup="menu"]):visible').count(), name).toBeGreaterThanOrEqual(least); let most = 0;
    for (const size of WINDOWS) { await page.setViewportSize(size); await page.waitForTimeout(250); most = Math.max(most, await everyDropdown(page, `${name} at ${size.width}`)); }
    expect(most, name).toBeGreaterThanOrEqual(least);
  };
  await each('Equation', 1, () => setMathFieldLatex(page, 'x=1', 'new-equation-row-1'));
  await each('Graphing', 1, () => openTab(page, 'Graphing'));
  await each('Graphing in 3D', 2, () => page.getByRole('button', { name: '3D', exact: true }).click());
  await each('Notebook', 3, async () => { await openTab(page, 'Notebook'); await page.getByRole('tab', { name: 'Layout' }).click(); });
  await each('History', 1, () => openTab(page, 'History'));
});

test('a dropdown near the bottom of the window opens upwards, and a long list scrolls inside it', async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 300 }); await page.goto('/'); await setMathFieldLatex(page, 'x=1', 'new-equation-row-1');
  const kind = page.getByRole('combobox', { name: 'Row 1 kind' }); await kind.click(); await expectAt(kind, page.getByRole('listbox'), 'Row 1 kind in a low window');
  await page.keyboard.press('End'); await expect(page.getByRole('option').last()).toBeInViewport({ ratio: 0.95 });
});

test('the panels of the Graphing page open at their button', async ({ page }) => {
  await page.goto('/'); await openTab(page, 'Graphing'); await setMathFieldLatex(page, 'y=x^2', (await page.locator('.graph-expression-rail math-field').first().getAttribute('data-testid'))!);
  for (const size of WINDOWS) {
    await page.setViewportSize(size); await page.waitForTimeout(300); const more = page.getByRole('button', { name: 'More graph controls' }); const grid = page.locator('.graph-toolbar').getByRole('button', { name: 'Grid & Axes', exact: true });
    // In a narrow window the button is in the "…" menu; the panel then opens at "…".
    const inToolbar = await grid.first().isVisible(); if (!inToolbar) { await more.click(); await expectAt(more, page.locator('.graph-toolbar-more-menu'), `the "…" menu at ${size.width}`); }
    await grid.first().click(); await expectAt(inToolbar ? grid.first() : more, page.locator('.graph-grid-panel'), `Grid & Axes at ${size.width}`); await page.keyboard.press('Escape'); await expect(page.locator('.graph-grid-panel')).toHaveCount(0);
    const list = page.getByRole('button', { name: 'Expand expression rail' }); if (await list.isVisible()) { await list.click(); await page.waitForTimeout(300); }
    const style = page.getByRole('button', { name: /^Style /u }).first(); await style.scrollIntoViewIfNeeded(); await style.click(); const popover = page.locator('.graph-style-popover'); await expect(popover).toBeVisible();
    // Curve style is tall: where it fits neither below nor above its button, it stands beside it.
    const [a, b] = [(await popover.boundingBox())!, (await style.boundingBox())!]; const across = Math.max(a.x - b.x - b.width, b.x - a.x - a.width, 0); const down = Math.max(a.y - b.y - b.height, b.y - a.y - a.height, 0);
    expect(Math.max(across, down), `Curve style at ${size.width}`).toBeLessThanOrEqual(8); expect(await standing(style, popover), `Curve style at ${size.width}`).toMatchObject({ inside: true, onTop: true });
    await page.keyboard.press('Escape'); await expect(popover).toHaveCount(0);
  }
});

test('a tip of the app shows at its control, once, and leaves with the mouse', async ({ page }) => {
  await page.goto('/'); await openTab(page, 'Graphing'); await expect(page.getByTestId('graph-page')).toBeVisible(); const tip = page.locator('.tip'); let seen = 0;
  for (const control of (await page.locator('button[title]:visible').all()).slice(0, 8)) {
    const text = await control.getAttribute('title'); if (!text) continue;
    const held = await control.elementHandle(); await control.hover(); await expect(tip).toHaveText(text); await expect(tip).toHaveCount(1); seen += 1;
    // While the app's tip shows, the browser has none to show.
    expect(await held!.evaluate((element) => element.hasAttribute('title')), text).toBe(false);
    const at = await tip.evaluate((element, button) => { const [a, b] = [element.getBoundingClientRect(), (button as Element).getBoundingClientRect()]; return { away: Math.round(Math.max(a.top - b.bottom, b.top - a.bottom)), inside: a.left >= 0 && a.top >= 0 && a.right <= innerWidth && a.bottom <= innerHeight }; }, held);
    expect(at.inside, text).toBe(true); expect(at.away, text).toBeGreaterThanOrEqual(0); expect(at.away, text).toBeLessThanOrEqual(8);
    await page.mouse.move(700, 500); await expect(tip).toHaveCount(0); expect(await held!.evaluate((element) => element.getAttribute('title'))).toBe(text);
  }
  expect(seen).toBeGreaterThanOrEqual(3);
});

test('the card at a resting tab names it and shows its formulas', async ({ page }) => {
  await page.goto('/'); await setMathFieldLatex(page, 'x^2=1', 'new-equation-row-1'); await openTab(page, 'Graphing');
  const tab = page.locator('.workspace-tab').first(); await tab.hover(); const card = page.getByTestId('workspace-tab-card');
  await expectAt(tab, card, 'the card'); await expect(card).toContainText('Equation'); await expect(card.locator('[data-raw-latex="x^2=1"]')).toBeVisible();
  await page.mouse.move(700, 500); await expect(card).toHaveCount(0);
});
