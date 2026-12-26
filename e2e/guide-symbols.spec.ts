// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { openTab, setMathFieldLatex } from './helpers';

// The Guide's Symbols page (APP-FRAME1): what it tells a person to type gives that symbol in Equation, the search finds
// it, and the groups can be reached on every screen.

async function openSymbols(page: Page) {
  await page.goto('/'); await openTab(page, 'Guide'); await page.getByTestId('guide-route-symbols').click();
  await expect(page.locator('.guide-symbols')).toBeVisible();
}

/** The parts of a formula in their order: its commands, signs and letters, without spacing, brackets of commands and empty places. */
const parts = (latex: string): readonly string[] => (latex.replace(/\\(?:placeholder\{\}|textstyle|left(?![a-z])|right(?![a-z])|quad|mathrm|[;,!])/gu, ' ')
  .replaceAll('\\lbrack', '[').replaceAll('\\rbrack', ']').replaceAll('\\lbrace', '\\{').replaceAll('\\rbrace', '\\}')
  .match(/\\[a-zA-Z]+|\\[{}]|[^\s{}\\]/gu) ?? []);

test('what the page tells a person to type gives that symbol in Equation', async ({ page }) => {
  await openSymbols(page);
  const rows = await page.locator('.guide-symbol[data-typed]').evaluateAll((all) => all.map((row) => ({ typed: (row as HTMLElement).dataset.typed!, latex: row.querySelector<HTMLElement>('[data-raw-latex]')!.dataset.rawLatex! })));
  expect(rows.length).toBeGreaterThan(50);
  await page.getByRole('tab', { name: 'Equation' }).click(); const field = page.getByTestId('new-equation-row-1');
  for (const { typed, latex } of rows) {
    if (typed === '0 … 9') continue; // Ten digits, not a word.
    await setMathFieldLatex(page, '', 'new-equation-row-1'); await field.click(); await page.keyboard.type(typed, { delay: 10 });
    await expect.poll(async () => {
      const given = parts(await field.evaluate((element) => (element as HTMLElement & { getValue: () => string }).getValue())); const shown = parts(latex); let at = 0;
      for (const part of shown) if (given[at] === part) at += 1;
      // Everything it gives stands in the symbol, in that order, and no command of the symbol is missing. An arrow is only an example's.
      return given.length > 0 && at === given.length && shown.every((part) => !/^\\[a-z]/iu.test(part) || part === '\\to' || given.includes(part));
    }, { message: `"${typed}" for ${latex}`, timeout: 2_000 }).toBe(true);
  }
});

test('the search finds a symbol by its name, by what is typed and by the sign itself', async ({ page }) => {
  await openSymbols(page); const search = page.getByRole('searchbox', { name: 'Find a symbol' }); const meanings = page.locator('.guide-symbol > span:nth-child(2)');
  await expect(search).toBeFocused();
  for (const [words, first] of [['sigma', 'Sum'], ['<=', 'Less than or equal'], ['∀', 'For all real values'], ['sqrt', 'Square root']] as const) { await search.fill(words); await expect(meanings.first()).toHaveText(first); }
  await search.fill('zzzz'); await expect(page.getByText('No match. Try a shorter phrase or a symbol.')).toBeVisible();
  // A symbol of a workspace being rebuilt opens by itself when it is what was looked for; otherwise its group stays folded.
  await search.fill(''); const rebuilt = page.locator('.guide-symbols details'); await expect(rebuilt).not.toHaveAttribute('open', ''); await search.fill('det'); await expect(rebuilt).toHaveAttribute('open', '');
});

test('the groups are reached by one press, and nothing is wider than the screen', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 }); await openSymbols(page);
  await page.getByRole('group', { name: 'Groups of symbols' }).getByRole('button', { name: 'Greek letters' }).click();
  await expect(page.getByRole('heading', { name: 'Greek letters' })).toBeInViewport();
  for (const size of [{ width: 390, height: 844 }, { width: 360, height: 640 }, { width: 844, height: 390 }, { width: 1440, height: 810 }]) {
    await page.setViewportSize(size); const main = page.getByTestId('guide-page-main');
    expect(await main.evaluate((element) => element.scrollWidth - element.clientWidth), `${size.width}`).toBeLessThanOrEqual(1);
    expect(await page.locator('.guide-symbol:visible > span').evaluateAll((all) => all.filter((part) => part.scrollWidth > part.clientWidth + 1 && getComputedStyle(part).overflow !== 'visible').map((part) => part.textContent)), `${size.width}`).toEqual([]);
  }
});
