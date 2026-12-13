// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0A-5 MATHLIVE1 part 5b: the overlay prototype on real MathLive, with readings from the input language's binder.
// The marks, gutter icons, lightbulb and meaning menus, completion, the side panel, and their layout.
import { expect, test, type Page } from '@playwright/test';

const field = (page: Page, row: number) => page.getByTestId(`row-${row}`);
const value = (page: Page, row: number) => field(page, row).evaluate(f => (f as HTMLElement & { getValue(): string }).getValue());

async function open(page: Page, example?: string) {
  await page.goto('/index.html');
  await page.evaluate(() => window.prototype.ready);
  if (example) await page.getByLabel('Example problem').selectOption({ label: example });
  await expect(page.locator('#status')).toContainText('Read by the input language');
  await page.waitForFunction(() => [...document.querySelectorAll('.mle-layer')].every(l => (l as HTMLElement).dataset.state === 'drawn'));
}
async function focusRow(page: Page, row: number, caret?: number) {
  await field(page, row).click();
  await expect.poll(() => field(page, row).evaluate(f => document.activeElement === f && f.shadowRoot?.activeElement != null)).toBe(true);
  if (caret !== undefined) await field(page, row).evaluate((f, c) => { (f as HTMLElement & { position: number }).position = c; }, caret);
}
/** Screen boxes of a field's atoms at these caret offsets. */
const atomBoxes = (page: Page, row: number, offsets: number[]) => field(page, row).evaluate((f, os) => os.map(o => {
  const b = (f as HTMLElement & { getElementInfo(o: number): { bounds?: DOMRect } }).getElementInfo(o)?.bounds;
  return b ? { left: b.left, right: b.right, bottom: b.bottom } : null;
}), offsets);
const menuLabels = (page: Page) => page.locator('.mle-menu .mle-menu-text').allTextContents();

test('marks sit under their exact symbols', async ({ page }) => {
  await open(page);
  // Row 5, \sin x y=1: the two-readings error covers \sin x y (atoms 1–3), not = 1.
  const error = page.locator('.row:nth-child(5) .mle-mark--error');
  await expect(error).toHaveCount(1);
  const mark = (await error.boundingBox())!;
  const [sin, , y, eq] = await atomBoxes(page, 5, [1, 2, 3, 4]);
  expect(Math.abs(mark.x - sin!.left)).toBeLessThan(1.5);
  expect(Math.abs(mark.x + mark.width - y!.right)).toBeLessThan(1.5);
  expect(mark.x + mark.width).toBeLessThan(eq!.left);
  expect(mark.y).toBeGreaterThanOrEqual(Math.max(sin!.bottom, y!.bottom));
  // Row 1, param mass: the unused warning under the four letters.
  const warning = (await page.locator('.row:nth-child(1) .mle-mark--warning').boundingBox())!;
  const [m, , , s] = await atomBoxes(page, 1, [1, 2, 3, 4]);
  expect(Math.abs(warning.x - m!.left)).toBeLessThan(1.5);
  expect(Math.abs(warning.x + warning.width - s!.right)).toBeLessThan(1.5);
});

test("every example is placed: each row's binder ranges map to its atoms", async ({ page }) => {
  await open(page);
  const labels = await page.locator('#examples option').allTextContents();
  expect(labels.length).toBeGreaterThan(5);
  for (const label of labels) {
    await open(page, label); // waits until every row's layer is drawn, never unplaced
    const rows = await page.locator('.row').count();
    expect(await page.locator('.mle-layer[data-state=drawn]').count(), label).toBe(rows);
  }
});

test('the error badge shows on any row; the bulb only on the row being edited, with no layout shift', async ({ page }) => {
  await open(page);
  await expect(page.locator('.row:nth-child(5) .gutter-icon')).toHaveAttribute('data-state', 'error');
  await expect(page.locator('.row:nth-child(4) .gutter-icon')).not.toHaveAttribute('data-state', /./);
  const before = await page.locator('.row').evaluateAll(rows => rows.map(r => r.getBoundingClientRect().toJSON()));
  await focusRow(page, 4, 1);
  await expect(page.locator('.row:nth-child(4) .gutter-icon')).toHaveAttribute('data-state', 'bulb');
  const after = await page.locator('.row').evaluateAll(rows => rows.map(r => r.getBoundingClientRect().toJSON()));
  expect(after).toEqual(before);
});

test('the lightbulb menu by keyboard: a switch applies, and Undo restores', async ({ page }) => {
  await open(page);
  await focusRow(page, 4, 1); // just after \log
  await page.keyboard.press('Control+.');
  await expect(page.locator('.mle-menu')).toBeVisible();
  // Binder texts mark their maths (W0B-1 1b); the prototype drops the markers and shows the LaTeX as written.
  expect(await menuLabels(page)).toEqual(['\\log · natural logarithm · default', '\\log_{10}, log base 10']);
  await expect(page.locator('.mle-menu-line--switch')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('.mle-menu')).toHaveCount(0);
  await expect.poll(() => value(page, 4)).toBe(String.raw`\log_{10} x=2`);
  await expect(page.locator('.chip--reading', { hasText: 'natural logarithm' })).toHaveCount(0);
  await expect(page.locator('#toast')).toContainText('log base 10');
  await page.locator('#toast button').click();
  await expect.poll(() => value(page, 4)).toBe(String.raw`\log x=2`);
  await expect(page.locator('.chip--reading', { hasText: 'natural logarithm' })).toHaveCount(1);
});

test('Escape closes the menu and the focus goes back to the row', async ({ page }) => {
  await open(page);
  await focusRow(page, 5, 1);
  await page.keyboard.press('Alt+Enter');
  await expect(page.locator('.mle-menu')).toBeVisible();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Escape');
  await expect(page.locator('.mle-menu')).toHaveCount(0);
  await expect.poll(() => page.evaluate(() => (document.activeElement as HTMLElement | null)?.dataset.testid)).toBe('row-5');
});

test('a click on an underlined symbol opens its menu, with both fixes', async ({ page }) => {
  await open(page);
  const [, x] = await atomBoxes(page, 5, [1, 2]);
  const box = (await field(page, 5).boundingBox())!;
  await page.mouse.click((x!.left + x!.right) / 2, box.y + box.height / 2);
  await expect(page.locator('.mle-menu')).toBeVisible();
  const labels = await menuLabels(page);
  expect(labels.filter(l => l.startsWith('\\sin('))).toHaveLength(2);
  expect(labels).toContain('A function without brackets before several letters reads two ways.');
});

test('a fix from the Problems list rewrites the row and clears its problem', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'make it mass (row 2)' }).click();
  await expect.poll(() => value(page, 2)).toContain('mass');
  await expect(page.locator('.problem-text', { hasText: 'is declared but not used' })).toHaveCount(0);
  await expect(page.locator('#params .chip')).not.toContainText(['m', 'a', 's']);
});

test('the meaning menu sets the meaning of one occurrence', async ({ page }) => {
  await open(page);
  await expect(page.locator('.problem-text', { hasText: 'e has two meanings' })).toHaveCount(1);
  // Row 3: I=I_0\left(e^{…}…: the first e (Euler's number by default) is the first atom whose LaTeX is e.
  const firstE = await field(page, 3).evaluate(f => {
    const m = f as HTMLElement & { lastOffset: number; getElementInfo(o: number): { latex?: string } | undefined };
    for (let o = 1; o <= m.lastOffset; o++) if (m.getElementInfo(o)?.latex === 'e') return o;
    return -1;
  });
  await focusRow(page, 3, firstE);
  await page.keyboard.press('Control+.');
  const labels = await menuLabels(page);
  expect(labels).toContain("e · Euler's number · default");
  expect(labels).toContain('the elementary charge (this occurrence)');
  await page.locator('.mle-menu-line', { hasText: 'the elementary charge (this occurrence)' }).click();
  await expect.poll(() => value(page, 3)).toMatch(/^I=I_0\\left\(\\htmlData\{sym=elementary-charge\}\{e\}\^/);
  await expect(page.locator('.problem-text', { hasText: 'e has two meanings' })).toHaveCount(0);
  await expect(page.locator('.chip--reading', { hasText: "Euler's number" })).toHaveCount(0);
});

test('completion offers declared names and inserts with Tab', async ({ page }) => {
  await open(page, 'A typo of a declared name');
  await focusRow(page, 2);
  await field(page, 2).evaluate(f => { (f as HTMLElement & { setValue(v: string): void; position: number; lastOffset: number }).setValue(''); });
  await page.keyboard.type('F=ma', { delay: 40 });
  await expect(page.locator('.mle-completion [role=option]').first()).toContainText('mass');
  await page.keyboard.press('Tab');
  await expect(page.locator('.mle-completion')).toHaveCount(0);
  await expect.poll(() => value(page, 2)).toBe(String.raw`F=\mathit{mass}`);
  await expect(page.locator('.problem-text', { hasText: 'is declared but not used' })).toHaveCount(0);
});

test('marks follow a field that moves without being drawn again (the adapter drops MathLive\'s cached boxes)', async ({ page }) => {
  await page.setViewportSize({ width: 1300, height: 820 });
  await open(page, 'Diode with constant e (the trap)');
  const mark = page.locator('.row:nth-child(1) .mle-mark--hint');
  const under = async () => {
    const m = (await mark.boundingBox())!, field = (await page.getByTestId('row-1').boundingBox())!;
    return { left: m.x - field.x, top: m.y - field.y };
  };
  const wide = await under();
  // The phone layout moves the name field (same size, so MathLive does not draw it again).
  await page.setViewportSize({ width: 400, height: 860 });
  await expect.poll(async () => { const now = await under(); return Math.abs(now.left - wide.left) + Math.abs(now.top - wide.top); }).toBeLessThan(1.5);
});

test('the side panel sits beside the rows on a wide screen and under them on a narrow one', async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 900 });
  await open(page);
  let rows = (await page.locator('.rows-panel').boundingBox())!, side = (await page.locator('.side').boundingBox())!;
  expect(side.x).toBeGreaterThan(rows.x + rows.width - 1);
  await page.setViewportSize({ width: 900, height: 900 });
  await page.waitForTimeout(200);
  rows = (await page.locator('.rows-panel').boundingBox())!;
  side = (await page.locator('.side').boundingBox())!;
  expect(side.y).toBeGreaterThan(rows.y + rows.height - 1);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});
