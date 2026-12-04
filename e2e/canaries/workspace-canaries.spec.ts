import { expect, test, type Page } from '@playwright/test';
import {
  applySettingsOnSettingsPage,
  openLauncherApp,
  setMathFieldLatex,
} from '../helpers';
import {
  WORKSPACE_CANARIES,
  type CanaryCase,
  type CanaryExpectation,
} from './canary-registry';
import { installClipboardCapture } from '../calculus-integral-evidence';
import { isLauncherLeafAvailable } from '../../src/lib/workspaces/availability';

async function clickVisibleMenuEntry(page: Page, label: string) {
  await page.locator('button.launcher-entry:visible')
    .filter({ has: page.locator('strong', { hasText: new RegExp(`^${label}$`, 'i') }) })
    .click();
}

async function runCanary(page: Page, canary: CanaryCase) {
  const { driver } = canary;
  if (driver.kind === 'new-equation') {
    // The app starts on Equation.
    await setMathFieldLatex(page, driver.inputLatex, 'new-equation-row-1');
    await page.getByTestId('new-equation-page').getByRole('button', { name: 'Solve', exact: true }).click();
    return;
  }
  if (driver.kind === 'calculus') {
    await openLauncherApp(page, 'Calculus', 'Calculus');
    const path = driver.tool === 'Derivative'
      ? ['Derivatives', 'Derivative']
      : ['Integrals', 'Indefinite'];
    for (const label of path) await clickVisibleMenuEntry(page, label);
    await setMathFieldLatex(page, driver.inputLatex);
    await page.getByTestId('soft-action-evaluate').click();
    return;
  }
  throw new Error(`Unsupported canary driver: ${(driver as { kind: string }).kind}`);
}

async function answerRawLatex(page: Page) {
  return page.getByTestId('display-outcome-answer-block').locator('[data-raw-latex]')
    .evaluateAll((nodes) => nodes.map((node) => node.getAttribute('data-raw-latex') ?? '').join('\n'));
}

async function assertExpectation(page: Page, expectation: CanaryExpectation) {
  await expect(page.getByTestId('display-outcome-error')).toHaveCount(0);
  if (expectation.surface === 'new-equation') {
    // The answer shows before it is checked: wait for a current, verified answer.
    const answer = page.getByTestId('new-equation-answer');
    await expect(answer).toHaveAttribute('data-outdated', 'false', { timeout: 60_000 });
    await expect(answer).toHaveAttribute('data-checked', 'yes', { timeout: 60_000 });
    await expect(answer).toHaveAttribute('data-outcome', expectation.outcome);
    await page.getByTestId('new-equation-page').getByRole('button', { name: 'Copy text', exact: true }).click();
    await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe(expectation.copyText);
    return;
  }
  await expect(page.getByTestId('display-outcome-success')).toBeVisible();
  for (const latex of expectation.rawLatexIncludes) {
    await expect.poll(() => answerRawLatex(page)).toContain(latex);
  }
  for (const text of expectation.visibleTextIncludes ?? []) {
    await expect(page.getByTestId('display-outcome-root')).toContainText(text);
  }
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
