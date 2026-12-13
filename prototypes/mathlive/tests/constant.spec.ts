// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0A-8 CONSTANT1 on the prototype: a `constant` row's meaning slot (typed with suggestions, the ▾ list, an unknown
// meaning underlined with its fix), the meaning menu's problem scope writing the row, and the checks the binder
// reports (j beside i, the e-power trap, Coulomb's e² clean), with the Constants chips.
import { expect, test, type Page } from '@playwright/test';

const field = (page: Page, row: number) => page.getByTestId(`row-${row}`);
const slot = (page: Page, row: number) => page.getByTestId(`meaning-${row}`);
const value = (page: Page, row: number) => field(page, row).evaluate(f => (f as HTMLElement & { getValue(): string }).getValue());
const stored = (page: Page, row: number) => page.evaluate(r => window.prototype.rows()[r - 1]?.meaning, row);
const problems = (page: Page) => page.locator('.problem-text');
const options = (page: Page) => page.locator('.meaning-list:visible [role=option] span');

async function open(page: Page, example?: string) {
  await page.goto('/index.html');
  await page.evaluate(() => window.prototype.ready);
  if (example) await page.getByLabel('Example problem').selectOption({ label: example });
  await expect(page.locator('#status')).toContainText('Read by the input language');
  await page.waitForFunction(() => [...document.querySelectorAll('.mle-layer')].every(l => (l as HTMLElement).dataset.state === 'drawn'));
}

test('the slot shows the name, suggests as you type, and Tab stores the id', async ({ page }) => {
  await open(page, 'Coulomb with constant e');
  await expect(slot(page, 1)).toHaveValue('the elementary charge');
  await slot(page, 1).click();
  await page.keyboard.type('boltz');
  await expect(options(page).first()).toHaveText("Boltzmann's constant");
  await page.keyboard.press('Tab');
  await expect(slot(page, 1)).toHaveValue("Boltzmann's constant");
  expect(await stored(page, 1)).toBe('boltzmann');
  // e is not one of Boltzmann's constant's usual symbols: a quiet note.
  await expect(problems(page).filter({ hasText: "e is an unusual symbol for Boltzmann's constant" })).toHaveCount(1);
});

test('▾ lists the constants, the symbol\'s usual ones first', async ({ page }) => {
  await open(page, 'Electrical: j is the imaginary unit');
  await page.getByRole('button', { name: 'Row 1: all constants' }).click();
  await expect(page.locator('.meaning-list')).toBeVisible();
  expect((await options(page).allTextContents()).slice(0, 2)).toEqual(['the imaginary unit', "Euler's number"]);
  await page.keyboard.press('Escape');
  await expect(page.locator('.meaning-list')).toBeHidden();
  expect(await stored(page, 1)).toBe('imaginary-i');
});

test('an unknown meaning is underlined, and its fix writes the closest constant', async ({ page }) => {
  await open(page, 'Coulomb with constant e');
  await slot(page, 1).fill('elemntary-charge');
  await page.locator('#status').click(); // leave the slot: the text is kept as written
  await expect(page.locator('.meaning-slot--error')).toHaveCount(1);
  await expect(page.locator('.row:nth-child(1) .gutter-icon')).toHaveAttribute('data-state', 'error');
  await page.getByRole('button', { name: 'the elementary charge (elementary-charge)' }).click();
  await expect(page.locator('.meaning-slot--error')).toHaveCount(0);
  await expect(slot(page, 1)).toHaveValue('the elementary charge');
  expect(await stored(page, 1)).toBe('elementary-charge');
});

test('the meaning menu writes a constant row for the whole problem, and Undo removes it', async ({ page }) => {
  await open(page, 'Diode: two meanings of e');
  const firstE = await field(page, 2).evaluate(f => {
    const m = f as HTMLElement & { lastOffset: number; getElementInfo(o: number): { latex?: string } | undefined };
    for (let o = 1; o <= m.lastOffset; o++) if (m.getElementInfo(o)?.latex === 'e') return o;
    return -1;
  });
  await field(page, 2).click();
  await expect.poll(() => field(page, 2).evaluate(f => document.activeElement === f && f.shadowRoot?.activeElement != null)).toBe(true);
  await field(page, 2).evaluate((f, c) => { (f as HTMLElement & { position: number }).position = c; }, firstE);
  await page.keyboard.press('Control+.');
  const line = page.locator('.mle-menu-line', { hasText: 'the elementary charge (every e in the problem)' });
  await expect(line).toContainText('adds `constant e: elementary-charge`');
  await line.click();
  await expect(page.locator('.row')).toHaveCount(3);
  await expect(slot(page, 1)).toHaveValue('the elementary charge');
  await expect(page.locator('#constants .chip')).toContainText(['e · the elementary charge']);
  // The exponential's e now reads as the charge too: the binder says so.
  await expect(problems(page).filter({ hasText: 'e here means the elementary charge (row 1), not Euler\'s number.' })).toHaveCount(1);
  await page.locator('#toast button').click();
  await expect(page.locator('.row')).toHaveCount(2);
});

test('j beside i: one constant under two names, and `var i` clears it', async ({ page }) => {
  await open(page, 'Electrical: j is the imaginary unit');
  await expect(problems(page).filter({ hasText: 'one constant under two names' })).toHaveCount(1);
  await page.getByRole('button', { name: 'make i a plain name: adds the row var i' }).click();
  await expect(problems(page).filter({ hasText: 'one constant under two names' })).toHaveCount(0);
  expect((await page.evaluate(() => window.prototype.rows())).map(r => `${r.kind} ${r.main}`)).toContain('var i');
});

test('the e-power trap is fixed by marking Euler\'s number; Coulomb\'s e² stays clean', async ({ page }) => {
  await open(page, 'Diode with constant e (the trap)');
  await page.getByRole('button', { name: 'make this e Euler\'s number' }).click();
  await expect.poll(() => value(page, 3)).toBe(String.raw`I=I_s\left(\mathrm{e}^{eV/(kT)}-1\right)`);
  await expect(problems(page).filter({ hasText: 'not Euler\'s number.' })).toHaveCount(0);
  await open(page, 'Coulomb with constant e');
  await expect(page.locator('#counts')).toHaveText('✖ 0  ▲ 0  • 1');
});

test('declared constants are chips; their names are not parameters or unknowns', async ({ page }) => {
  await open(page, 'Diode with q and k');
  await expect(page.locator('#constants .chip')).toHaveText(['q · the elementary charge', "k · Boltzmann's constant"]);
  await expect(page.locator('#params .chip', { hasText: /^q$/ })).toHaveCount(0);
  await expect(page.locator('#counts')).toHaveText('✖ 0  ▲ 0  • 0');
});
