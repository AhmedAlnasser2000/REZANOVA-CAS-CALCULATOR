// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Page } from '@playwright/test';

// The two sides of a bracket stay together under a real keyboard too (`keepBracketsWhole`, src/lib/mathlive-ext/
// adapter.ts). The phone's own keyboard is in e2e/phone-brackets.spec.ts.
type Field = HTMLElement & { value: string; position: number; getValue(format: string): string; focus(): void };
const row = (page: Page) => page.getByTestId('new-equation-row-1');
const latexOf = (page: Page) => row(page).evaluate((el) => (el as Field).getValue('latex'));
/** Puts a formula in the first row, with the caret after `position` steps, or at its end. */
async function put(page: Page, latex: string, position = -1) {
  await row(page).click();
  await row(page).evaluate((el, [value, at]) => { const field = el as Field; field.value = value as string; field.focus(); field.position = at as number; }, [latex, position] as const);
}
const press = async (page: Page, key: string, times = 1) => { for (let i = 0; i < times; i += 1) await page.keyboard.press(key); };

test.beforeEach(async ({ page }) => { await page.goto('/'); });

test('Backspace after a bracket goes into it, and both sides stay', async ({ page }) => {
  await put(page, String.raw`\sin\left(x+1\right)`);
  await press(page, 'Backspace');
  expect(await latexOf(page)).toBe(String.raw`\sin\left(x+1\right)`);
  await page.keyboard.type('5');
  expect(await latexOf(page)).toBe(String.raw`\sin\left(x+15\right)`);
  await press(page, 'Backspace', 9);
  expect(await latexOf(page)).toBe('');
});

test('Backspace at the start of a bracket and Delete at its end take both sides away and keep the inside', async ({ page }) => {
  // The caret's places: 1 after 2, 2 inside at the start, 5 inside at the end, 6 after the bracket.
  await put(page, String.raw`2\left(x+1\right)`, 2);
  await press(page, 'Backspace');
  expect(await latexOf(page)).toBe('2x+1');
  await press(page, 'Control+z');
  expect(await latexOf(page)).toBe(String.raw`2\left(x+1\right)`);
  await put(page, String.raw`2\left(x+1\right)`, 5);
  await press(page, 'Delete');
  expect(await latexOf(page)).toBe('2x+1');
  await put(page, String.raw`2\left(x+1\right)`, 1);
  await press(page, 'Delete');
  expect(await latexOf(page)).toBe(String.raw`2\left(x+1\right)`);
  await press(page, 'Delete', 4);
  expect(await latexOf(page)).toBe('2');
});

test('a formula saved with half a bracket can be deleted', async ({ page }) => {
  await put(page, String.raw`\sin\left.x\right)`);
  await press(page, 'Backspace', 6);
  expect(await latexOf(page)).toBe('');
});

test('typing brackets works as before', async ({ page }) => {
  await put(page, '');
  await page.keyboard.type('(x+1)(x-2)=0');
  expect(await latexOf(page)).toBe(String.raw`\left(x+1\right)\left(x-2\right)=0`);
  await put(page, '');
  await page.keyboard.type('2(x+(3');
  await press(page, 'Backspace', 2);
  await page.keyboard.type('4)=1');
  expect((await latexOf(page)).replaceAll(/\\left|\\right/gu, '')).toBe('2(x+4)=1');
});
