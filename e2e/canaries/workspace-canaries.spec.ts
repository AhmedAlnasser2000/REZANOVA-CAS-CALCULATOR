// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import {
  applySettingsOnSettingsPage,
  installClipboardCapture,
  setMathFieldLatex,
} from '../helpers';
import {
  WORKSPACE_CANARIES,
  type CanaryCase,
  type CanaryExpectation,
} from './canary-registry';
import { isLauncherLeafAvailable } from '../../src/lib/workspaces/availability';

async function runCanary(page: Page, canary: CanaryCase) {
  const { driver } = canary;
  // The app starts on Equation.
  await setMathFieldLatex(page, driver.inputLatex, 'new-equation-row-1');
  await page.getByTestId('new-equation-page').getByRole('button', { name: 'Solve', exact: true }).click();
}

async function assertExpectation(page: Page, expectation: CanaryExpectation) {
  // The answer shows before it is checked: wait for a current, verified answer.
  const answer = page.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-outdated', 'false', { timeout: 60_000 });
  await expect(answer).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
  await expect(answer).toHaveAttribute('data-outcome', expectation.outcome);
  await page.getByTestId('new-equation-page').getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe(expectation.copyText);
}

test.beforeEach(async ({ page }) => {
  await installClipboardCapture(page);
  await page.addInitScript(() => {
    window.localStorage.clear();
    window.sessionStorage.clear();
  });
  await page.goto('/');
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
});

// Only workspaces that can be opened run; the retired workspaces' cases stay in the registry for their rebuild
// (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B, user decision 2026-10-15).
for (const workspace of WORKSPACE_CANARIES.filter((entry) => isLauncherLeafAvailable(entry.workspace))) {
  test.describe(workspace.label, () => {
    for (const canary of workspace.cases) {
      test(canary.id, async ({ page }) => {
        await applySettingsOnSettingsPage(page, canary.settings);
        await runCanary(page, canary);
        await assertExpectation(page, canary.expectation);
      });
    }
  });
}
