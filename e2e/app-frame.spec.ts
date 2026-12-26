// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { openTab } from './helpers';

// APP-FRAME1 (docs/architecture/app-shell/app-frame1-spec.md): the app fills its window edge to edge, every tab is
// known by its icon and name, and every menu opens at the button that was pressed.

const PAGES = ['Equation', 'Graphing', 'Integration', 'Notebook', 'Guide', 'History', 'Settings'] as const;
const WINDOWS = [{ width: 1440, height: 810 }, { width: 1280, height: 720 }, { width: 844, height: 390 }, { width: 390, height: 844 }, { width: 360, height: 640 }];

const frame = (page: Page) => page.evaluate(() => {
  const box = (selector: string) => { const { left, right, top, bottom } = document.querySelector(selector)!.getBoundingClientRect(); return { left, right, top, bottom }; };
  return { strip: box('.workspace-tabs-shell'), page: box('[data-testid="active-surface-page"]'), window: { width: innerWidth, height: innerHeight }, wide: document.documentElement.scrollWidth };
});

test('every page fills the window edge to edge under the tab strip and is never wider than it', async ({ page }) => {
  await page.goto('/');
  for (const name of PAGES) {
    if (name !== 'Equation') await openTab(page, name);
    for (const size of WINDOWS) {
      await page.setViewportSize(size);
      await expect.poll(async () => {
        const at = await frame(page);
        return { left: at.page.left, right: at.page.right - at.window.width, gap: Math.round(at.page.top - at.strip.bottom), empty: Math.max(0, Math.round(at.window.height - at.page.bottom)), wide: at.wide - at.window.width };
      }, `${name} at ${size.width} × ${size.height}`).toEqual({ left: 0, right: 0, gap: 0, empty: 0, wide: 0 });
    }
    await page.setViewportSize(WINDOWS[0]!);
  }
});

/** The opened menu against its button: whether they touch, share an edge or the window's limit, and all of it is inside. */
const menuAt = (page: Page, testId: string) => page.evaluate((id) => {
  const buttons = [...document.querySelectorAll(`[data-testid="${id}"]`)]; const button = buttons.at(-1)!.getBoundingClientRect();
  const layers = document.querySelectorAll('.anchored-layer'); const layer = layers[0]!.getBoundingClientRect();
  const over = document.elementFromPoint((layer.left + layer.right) / 2, layer.top + 14);
  return {
    count: layers.length,
    down: layer.top - button.bottom,
    // Straight under its button unless the window's edge pushes it: then it stands 8 px from that edge.
    aside: Math.min(Math.abs(layer.left - button.left), Math.abs(innerWidth - 8 - layer.right)),
    inside: layer.left >= 0 && layer.top >= 0 && layer.right <= innerWidth && layer.bottom <= innerHeight,
    onTop: layers[0]!.contains(over),
  };
}, testId);

test('each menu of the tab strip opens at its button, inside the window and on top, wherever the button is', async ({ page }) => {
  await page.goto('/');
  for (let tabs = 1; tabs <= 7; tabs += 1) {
    if (tabs > 1) await openTab(page, 'Graphing');
    for (const size of WINDOWS) {
      await page.setViewportSize(size);
      for (const id of ['workspace-tab-add', 'workspace-tab-add-menu', 'workspace-tab-menu-button']) {
        await page.getByTestId(id).click();
        const at = await menuAt(page, id); const where = `${id} with ${tabs} tabs at ${size.width}`;
        expect(at, where).toMatchObject({ count: 1, inside: true, onTop: true });
        expect(at.down, where).toBeGreaterThanOrEqual(0); expect(at.down, where).toBeLessThanOrEqual(8);
        expect(at.aside, where).toBeLessThanOrEqual(1);
        await page.keyboard.press('Escape');
        await expect(page.locator('.anchored-layer')).toHaveCount(0);
        await expect(page.getByTestId(id)).toBeFocused();
      }
    }
    await page.setViewportSize(WINDOWS[0]!);
  }
});

test('tabs carry the workspace name, numbered from the second on, and a short tab keeps its number', async ({ page }, testInfo) => {
  await page.goto('/');
  for (let k = 0; k < 11; k += 1) await openTab(page, 'Graphing');
  await openTab(page, 'Notebook'); await openTab(page, 'Integration');
  await expect(page.getByRole('tab', { name: 'Graphing', exact: true })).toBeVisible();
  for (const name of ['Equation', 'Graphing 2', 'Graphing 11', 'Notebook', 'Integration']) await expect(page.getByRole('tab', { name, exact: true })).toHaveCount(1);
  await page.setViewportSize({ width: 1024, height: 700 });
  const cut = await page.locator('.workspace-tab-title').evaluateAll((titles) => titles.filter((title) => title.children.length === 2).map((title) => {
    const [name, number] = [...title.children] as HTMLElement[]; const tab = title.closest('.workspace-tab')!.getBoundingClientRect(); const at = number!.getBoundingClientRect();
    return { nameCut: name!.scrollWidth > name!.clientWidth, numberWhole: number!.scrollWidth <= number!.clientWidth + 1 && at.right <= tab.right };
  }));
  expect(cut).toHaveLength(10);
  expect(cut.every(({ numberWhole }) => numberWhole)).toBe(true);
  await page.screenshot({ path: testInfo.outputPath('many-tabs.png') });
});

test('with many tabs the open one keeps its name and stays in view, and no tab shows beside the buttons', async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 600 }); await page.goto('/'); for (let more = 0; more < 13; more += 1) await openTab(page, more % 2 ? 'Integration' : 'Graphing');
  const at = () => page.evaluate(() => { const box = (selector: string) => document.querySelector(selector)!.getBoundingClientRect(); const [tab, end] = [box('.workspace-tab.is-active'), box('.workspace-tabs-end')];
    return { hidden: Math.max(0, Math.round(tab.right - end.left)) + Math.max(0, Math.round(-tab.left)), name: Math.round(box('.workspace-tab.is-active .workspace-tab-title > :first-child').width) >= 18, end: Math.round(innerWidth - end.right) }; });
  for (const width of [1024, 700, 1280]) { await page.setViewportSize({ width, height: 600 }); await expect.poll(at, `${width}`).toEqual({ hidden: 0, name: true, end: 0 }); }
  await page.locator('.workspace-tab').first().getByRole('tab').click(); await expect.poll(at).toEqual({ hidden: 0, name: true, end: 0 });
});

test('Ctrl+K opens the plus list from inside a formula, and the arrows and Enter open a workspace', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('new-equation-row-1').click();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('menuitem', { name: 'Equation' })).toBeFocused();
  // Asked again over the app's own menu, it replaces that menu.
  await page.keyboard.press('Escape');
  await page.getByTestId('workspace-tab-add-menu').click();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('menu')).toHaveCount(1);
  await page.keyboard.press('ArrowDown'); await page.keyboard.press('Enter');
  await expect(page.getByTestId('graph-page')).toBeVisible();
  await expect(page.getByRole('tab', { name: 'Graphing', exact: true })).toHaveAttribute('aria-selected', 'true');
});

test('the tab strip stays in view while a long page scrolls under it', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 640 });
  await page.goto('/');
  for (const name of ['Settings', 'History'] as const) {
    await openTab(page, name);
    await expect.poll(() => page.evaluate(() => { window.scrollTo(0, document.documentElement.scrollHeight); return window.scrollY; })).toBeGreaterThan(0);
    expect((await frame(page)).strip.top).toBe(0);
  }
});

test.describe('on a touch screen', () => {
  test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  test('no page is wider than a phone', async ({ page }) => {
    await page.goto('/');
    for (const name of PAGES) {
      if (name !== 'Equation') await openTab(page, name);
      for (const width of [360, 375, 390]) {
        await page.setViewportSize({ width, height: 812 });
        await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), `${name} at ${width}`).toBe(0);
      }
    }
  });
});
