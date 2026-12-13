// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test } from '@playwright/test';
import { openPageFromTabMenu } from './helpers';

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
  await openPageFromTabMenu(page, 'Open Guide Page');
  await expect(page.getByTestId('guide-page')).toBeVisible();
});

// OLD-CODE-REMOVAL (2026-12-04): Guide keeps New Equation's article and the symbol reference; the articles of the
// workspaces that are gone, the Mode Guide and the example launches were removed.
test('Guide home lists Algebra and Symbol Lookup, and opens New Equation\'s article', async ({ page }) => {
  const main = page.getByTestId('guide-page-main');
  await expect(main.locator('button.guide-entry')).toHaveText([/Algebra/, /Symbol Lookup/]);
  await expect(page.getByTestId('guide-route-modeGuide')).toHaveCount(0);

  await main.locator('button.guide-entry', { hasText: 'Algebra' }).click();
  await main.locator('button.guide-entry', { hasText: 'New Equation' }).click();
  await expect(main).toContainText('What It Is');
  await expect(main).toContainText('Menu (Ctrl+K) → New Equation tab');
  await expect(page.getByRole('heading', { name: 'Worked Examples' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Open in Tool' })).toHaveCount(0);
});

test('Guide search finds the article and symbols, and the symbol lookup filters', async ({ page }) => {
  const main = page.getByTestId('guide-page-main');
  await page.getByTestId('guide-route-search').click();
  await main.locator('.guide-search-input').fill('quantifier');
  await expect(main.locator('button.guide-entry', { hasText: 'New Equation' })).toBeVisible();

  await page.getByTestId('guide-route-symbols').click();
  await main.locator('.guide-search-input').fill('sigma');
  await expect(main.locator('button.guide-entry').first()).toBeVisible();
});
