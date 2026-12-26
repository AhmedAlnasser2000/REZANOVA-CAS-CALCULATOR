// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { openTab, tapBesideField } from './helpers';

// Nothing on the Graphing page interferes with another thing (GRAPH-TRUTH1 T3, owner's rule of 2026-12-25). An open menu
// or panel may lie over other things, but it is then wholly on top: nothing is drawn over it or shines through, and every
// control in it can be pressed. While nothing is open, no two things share a place.

/** Everything that stands on the graph. A new thing there belongs in this list. */
const STANDING = ['.graph-three-controls', '.graph-axis-balls', '.graph-view-corner-buttons', '.graph-view-pad', '.graph-change-controls', '.graph-walk-help',
  '.graph-trace-callout', '.graph-renderer-fallback', '.graph-real-renderer', '.graph-surface-renderer', '.graph-complex-legend', '.graph-complex-trace',
  '.graph-polar-grid-suggestion', '.graph-zoom-limit', '.graph-pending-badge', '.graph-dimension-switch', '.graph-domain-switch', '.graph-toolbar-button',
  '.graph-toolbar .dropdown', '.graph-view-chip', '.graph-complex-said', '.graph-complex-renderer', '.graph-page-footer .graph-status', '.graph-footer-brand'];
const PANELS = '.graph-grid-panel, .graph-toolbar-more-menu, .graph-analyze-overlay, .graph-style-popover, .graph-add-item-menu, .graph-examples, .graph-slider-play-menu, .graph-piecewise-menu';
const SIZES = {
  computer: { viewport: { width: 1280, height: 800 } },
  narrow: { viewport: { width: 900, height: 700 } },
  tablet: { viewport: { width: 768, height: 1024 }, hasTouch: true },
  phone: { viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true },
  'phone on its side': { viewport: { width: 780, height: 390 }, hasTouch: true, isMobile: true },
} as const;
const WAVE = String.raw`z=\sin(x)\cos(y)`;

async function openGraph(page: Page, latex: string) {
  page.setDefaultTimeout(8000);
  await page.goto('/'); await openTab(page, 'Graphing');
  const field = page.locator('.graph-expression-rail math-field').last();
  await expect(page.locator('.graph-toolbar')).toBeVisible(); await page.waitForTimeout(200);
  if (!await field.isVisible()) await page.getByRole('button', { name: 'Expand expression rail' }).click();
  await field.evaluate((element, value) => {
    const math = element as HTMLElement & { setValue: (source: string) => void }; math.focus(); math.setValue(value);
    math.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); math.blur();
  }, latex);
  await page.waitForTimeout(500);
  // The on-screen keyboard goes away with a tap beside the field: on the page's corner, where no button is near.
  if (await page.locator('.ML__keyboard.is-visible').count()) await tapBesideField(page);
  await expect(page.locator('.ML__keyboard.is-visible')).toHaveCount(0);
}
/** A click, or a tap where there are fingers. */
const touch = (page: Page, finger: boolean, x: number, y: number) => (finger ? page.touchscreen.tap(x, y) : page.mouse.click(x, y));
/** In a small window the open list lies over the graph's left side; this puts it away. */
async function putListAway(page: Page) {
  const list = page.getByRole('button', { name: 'Collapse expression rail' }); if (await page.locator('.is-rail-drawer').count() && await list.isVisible()) { await list.click(); await page.waitForTimeout(500); }
}

/** The pairs of things on the graph that share a place, and what one of them hides of the other. */
function sharing(page: Page) {
  return page.evaluate((standing) => {
    const shown = [...new Set(document.querySelectorAll<HTMLElement>(standing.join(',')))].filter((element) => !element.closest('[inert]')
      && element.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && element.getBoundingClientRect().width > 2);
    const name = (element: HTMLElement) => element.getAttribute('aria-label') ?? element.textContent?.trim().slice(0, 30) ?? element.className;
    return shown.flatMap((one, index) => shown.slice(index + 1).flatMap((other) => {
      if (one.contains(other) || other.contains(one)) return [];
      const a = one.getBoundingClientRect(); const b = other.getBoundingClientRect();
      const wide = Math.min(a.right, b.right) - Math.max(a.left, b.left); const high = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
      return wide > 1 && high > 1 ? [`${name(one)} × ${name(other)}: ${Math.round(wide)} by ${Math.round(high)} px`] : [];
    }));
  }, STANDING);
}

/** What is wrong with the open panels: drawn over, see-through, cut off, or with a control that cannot be pressed. */
function interference(page: Page) {
  return page.evaluate(({ panels, standing }) => {
    // Things that let clicks through are seen by the check too.
    const all = document.createElement('style'); all.textContent = '*{pointer-events:auto!important}'; document.head.append(all);
    const wrong: string[] = [];
    const name = (element: Element | null) => (element ? `${element.tagName.toLowerCase()}.${[...element.classList].join('.')} "${element.textContent?.trim().slice(0, 24) ?? ''}"` : 'nothing');
    const open = [...document.querySelectorAll<HTMLElement>(panels)].filter((element) => element.checkVisibility());
    for (const [order, panel] of open.entries()) {
      const { left, top, right, bottom } = panel.getBoundingClientRect(); const title = name(panel).split(' ')[0];
      if (left < 0 || top < 0 || right > innerWidth + 0.5 || bottom > innerHeight + 0.5) wrong.push(`${title} leaves the window`);
      const colour = getComputedStyle(panel).backgroundColor; if (/rgba|\//u.test(colour)) wrong.push(`${title} is see-through: ${colour}`);
      // A later panel may lie over an earlier one, but wholly on top of it.
      const mine = (element: Element | null) => element !== null && (panel.contains(element) || open.some((other, index) => index !== order && other.contains(element)));
      const over = new Set<string>();
      for (let x = left + 6; x < right - 5; x += 9) for (let y = top + 6; y < bottom - 5; y += 9) { const met = document.elementFromPoint(x, y); if (!mine(met)) over.add(name(met)); }
      if (over.size) wrong.push(`over ${title}: ${[...over].join(', ')}`);
      for (const control of panel.querySelectorAll<HTMLElement>('button, select, input, a')) {
        if (!control.checkVisibility()) continue; control.scrollIntoView({ block: 'nearest' }); const box = control.getBoundingClientRect(); const met = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
        if (!met || !(control.contains(met) || met.contains(control) && panel.contains(met) || open.some((other) => other !== panel && other.contains(met)))) wrong.push(`${title}: ${name(control)} cannot be pressed, ${name(met)} is there`);
      }
      // No sliver of a covered button is left at the edge of a panel that stays open (a point's label stays with its point).
      if (panel.matches('.graph-analyze-overlay')) for (const thing of document.querySelectorAll<HTMLElement>(standing.join(','))) {
        if (panel.contains(thing) || thing.matches('.graph-trace-callout') || !thing.checkVisibility() || !thing.closest('.graph-viewport-panel')) continue; const box = thing.getBoundingClientRect(); const now = panel.getBoundingClientRect();
        const wide = Math.min(box.right, now.right) - Math.max(box.left, now.left); const high = Math.min(box.bottom, now.bottom) - Math.max(box.top, now.top);
        const out = Math.max(now.left - box.left, box.right - now.right, now.top - box.top, box.bottom - now.bottom);
        if (wide > 1 && high > 1 && out > 0.5 && out < 12) wrong.push(`${name(thing)} sticks out from under ${title} by ${Math.round(out * 10) / 10} px`);
      }
    }
    all.remove(); return { wrong, open: open.length };
  }, { panels: PANELS, standing: STANDING });
}

/** Presses a toolbar control, from the "…" menu when it is there. */
async function press(page: Page, name: string) {
  const domain = page.getByTestId('graph-domain-menu');
  if (['Real', 'Complex', 'Both'].includes(name) && await domain.count()) {
    await domain.click(); await page.waitForTimeout(150); expect((await interference(page)).wrong).toEqual([]);
    await page.getByRole('menuitemradio', { name, exact: true }).click(); await page.waitForTimeout(250); return;
  }
  const button = page.locator('.graph-toolbar').getByRole('button', { name, exact: true });
  if (!await button.first().isVisible()) { await page.getByRole('button', { name: 'More graph controls' }).click(); await page.waitForTimeout(150); expect((await interference(page)).wrong).toEqual([]); }
  await button.first().click(); await page.waitForTimeout(250);
}

async function checkMenus(page: Page, where: string) {
  await expect.poll(() => sharing(page), { message: `${where}: nothing shares a place` }).toEqual([]);
  const more = page.getByRole('button', { name: 'More graph controls' });
  if (await more.isVisible()) {
    await more.click(); await page.waitForTimeout(150);
    expect(await interference(page), `${where}: the "…" menu`).toEqual({ wrong: [], open: 1 }); await page.keyboard.press('Escape');
  }
  await press(page, 'Grid & Axes');
  const grid = await interference(page); expect(grid.wrong, `${where}: Grid & Axes`).toEqual([]); expect(grid.open).toBeGreaterThan(0);
  await page.getByRole('button', { name: 'Close grid settings' }).click(); await page.keyboard.press('Escape');
  await press(page, 'Analyze');
  expect((await interference(page)).wrong, `${where}: Analyze`).toEqual([]);
  await press(page, 'Grid & Axes');
  expect((await interference(page)).wrong, `${where}: Grid & Axes over Analyze`).toEqual([]);
  await page.getByRole('button', { name: 'Close grid settings' }).click(); await page.keyboard.press('Escape');
  await page.locator('.graph-analyze-overlay').getByRole('button', { name: /close/iu }).first().click();
  // The graph takes its place back, and with it a new view.
  await page.waitForTimeout(250);
}

for (const [size, options] of Object.entries(SIZES)) {
  test.describe(`${size}`, () => {
    test.use(options);

    test('2D: a curve, a label and the polar suggestion', async ({ page, hasTouch }) => {
      await openGraph(page, String.raw`y=x^3-3x`); await checkMenus(page, 'a curve'); await putListAway(page);
      const box = (await page.getByTestId('graph-viewport').boundingBox())!;
      await touch(page, hasTouch, box.x + box.width / 2, box.y + box.height / 2); await expect(page.locator('.graph-trace-callout').first()).toBeVisible();
      await checkMenus(page, 'a label');
      await openGraph(page, String.raw`r=1+\cos(\theta)`); await checkMenus(page, 'polar');
    });

    test('3D: a surface, a point, walking and the arrow buttons', async ({ page, hasTouch }) => {
      await openGraph(page, WAVE); await press(page, '3D'); const host = page.getByTestId('graph-three-viewport');
      await expect(host).toHaveAttribute('data-surface-mesh-count', '1'); await checkMenus(page, 'a surface'); await putListAway(page);
      const box = (await host.boundingBox())!; await touch(page, hasTouch, box.x + box.width / 2, box.y + box.height * 0.55); await expect(page.locator('.graph-three-trace')).toBeVisible();
      await checkMenus(page, 'a point'); await page.keyboard.press('Escape');
      for (const name of ['Walk', 'Arrow buttons']) {
        const button = page.getByRole('button', { name, exact: true }); if (!await button.isVisible()) continue;
        await button.click(); await page.waitForTimeout(250); await expect.poll(() => sharing(page), { message: name }).toEqual([]); await page.keyboard.press('Escape');
      }
    });

    test('the menus of the expression list', async ({ page }) => {
      await openGraph(page, String.raw`y=a\sin(x)`); const list = page.locator('.graph-expression-rail');
      await list.getByRole('button', { name: /^Style /u }).first().click(); await page.waitForTimeout(200); expect(await interference(page), 'Curve style').toEqual({ wrong: [], open: 1 }); await page.keyboard.press('Escape');
      await list.getByRole('button', { name: '+ Add item' }).click(); await page.waitForTimeout(150); expect(await interference(page), 'Add item').toEqual({ wrong: [], open: 1 });
      await page.getByRole('menuitem', { name: 'Examples…' }).click(); await page.waitForTimeout(300); expect(await interference(page), 'Examples').toEqual({ wrong: [], open: 1 }); await page.keyboard.press('Escape');
      await list.getByRole('button', { name: /Create slider for a/u }).click(); await list.getByRole('button', { name: /play options/u }).first().click(); await page.waitForTimeout(200);
      expect(await interference(page), 'Play options').toEqual({ wrong: [], open: 1 }); await page.keyboard.press('Escape');
      await list.getByRole('button', { name: '+ Add item' }).click(); await page.getByRole('menuitem', { name: 'Piecewise Function' }).click();
      const parts = list.locator('.graph-piecewise-menu-button[aria-haspopup="menu"]'); await expect(parts.first()).toBeVisible();
      for (let index = 0; index < await parts.count(); index += 1) { await parts.nth(index).click(); await page.waitForTimeout(150); expect(await interference(page), `Piecewise menu ${index + 1}`).toEqual({ wrong: [], open: 1 }); await page.keyboard.press('Escape'); }
    });

    test('Complex and Both', async ({ page }) => {
      await openGraph(page, String.raw`w=z^2-1`); await press(page, 'Complex'); await checkMenus(page, 'Complex');
      await press(page, 'Both'); await checkMenus(page, 'Both'); await press(page, '3D'); await page.waitForTimeout(600); await checkMenus(page, 'Both, with 3D');
    });
  });
}

test('a menu goes when its row is scrolled out of the list', async ({ page }) => {
  await openGraph(page, String.raw`y=\sin(x)`); const list = page.locator('.graph-expression-rail');
  for (let row = 0; row < 9; row += 1) { await list.getByRole('button', { name: '+ Add item' }).click(); await page.getByRole('menuitem', { name: 'Note', exact: true }).click(); }
  const style = list.getByRole('button', { name: /^Style /u }).first(); await style.scrollIntoViewIfNeeded(); await style.click(); const menu = page.locator('.graph-style-popover'); await expect(menu).toBeVisible();
  // Beside the menu, at the list's edge.
  const box = (await style.boundingBox())!; const edge = (await list.locator('.graph-expression-list').boundingBox())!; await page.mouse.move(edge.x + 6, edge.y + edge.height / 2);
  // A little: the menu goes with its button. All the way: it closes.
  await page.mouse.wheel(0, 12); await page.waitForTimeout(150); await expect(menu).toBeVisible(); expect(Math.abs((await menu.boundingBox())!.y - (await style.boundingBox())!.y)).toBeLessThan(60);
  await page.mouse.wheel(0, 900); await expect(menu).toHaveCount(0); expect((await style.boundingBox())!.y).toBeLessThan(box.y - 100);
});
