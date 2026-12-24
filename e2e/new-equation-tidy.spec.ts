// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Page } from '@playwright/test';
import { installClipboardCapture, setMathFieldLatex } from './helpers';

// EQUATION-TIDY2 (docs/architecture/equation/tidy2-spec.md): answers read short and in one order on the real page, and
// an equation with one function inside another is proven. Each row is what "Copy text" gives.
const answer = (page: Page) => page.getByTestId('new-equation-answer');

const PROBLEMS: readonly { id: string; row: string; domain?: 'Complex'; text: string }[] = [
  { id: 'circle', row: '(x-a)^2+b^2=r^2',
    text: 'If b^2 - r^2 = 0:\n  x = a\nIf r^2 - b^2 > 0:\n  x = a + √(r^2 - b^2)\n  x = a - √(r^2 - b^2)\nIf b^2 - r^2 > 0:\n  No solution' },
  { id: 'imaginary', row: 'x^2+x+1=0', domain: 'Complex', text: 'x = (-1 + i√3)/2\nx = (-1 - i√3)/2' },
  { id: 'nested', row: '\\sin(x^2)=\\frac{1}{2}',
    text: 'x = -√(5π/6 + 2πk), k ∈ ℤ, k ≥ 0\nx = √(5π/6 + 2πk), k ∈ ℤ, k ≥ 0\nx = √(π/6 + 2πk), k ∈ ℤ, k ≥ 0\nx = -√(π/6 + 2πk), k ∈ ℤ, k ≥ 0' },
];

for (const [name, viewport] of [['desktop', { width: 1280, height: 800 }], ['narrow', { width: 390, height: 844 }]] as const) {
  test(`New Equation: short answers in one order (${name})`, async ({ page }, testInfo) => {
    await installClipboardCapture(page);
    await page.setViewportSize(viewport);
    for (const problem of PROBLEMS) {
      await page.goto('/');
      const workspace = page.getByTestId('new-equation-page');
      // The page keeps the last choice in its draft.
      await workspace.getByRole('button', { name: problem.domain ?? 'Real', exact: true }).click();
      await setMathFieldLatex(page, problem.row, 'new-equation-row-1');
      await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
      const line = answer(page).getByTestId('new-equation-verified');
      await expect(line.locator('summary')).toHaveText('✓ Verified exactly', { timeout: 60000 });
      await answer(page).getByRole('button', { name: 'Exact', exact: true }).click();
      await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
      await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe(problem.text);
      await answer(page).screenshot({ path: testInfo.outputPath(`${problem.id}-${name}.png`) });
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    }
  });
}
