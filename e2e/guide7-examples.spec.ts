// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 (design 5.2): every worked example, opened from its article in a new tab and run there, shows what the
// example's `shows` list promises. Equation and Integration are read from the exact text their Copy button copies;
// Graphing from each row's item kind. A screenshot of each shown answer is kept for the owner's read.

import { expect, test, type Page } from '@playwright/test';
import { GUIDE_ARTICLES } from '../src/lib/guide/content';
import type { GuideExample } from '../src/types/calculator';
import { installClipboardCapture, launchGuideExample, openGuideArticle } from './helpers';

test.use({ launchOptions: { args: ['--enable-unsafe-swiftshader'] } });

const copied = (page: Page) => page.evaluate(() => window.__calcwizClipboardText ?? '');

async function checkEquation(page: Page, example: GuideExample) {
  const workspace = page.getByTestId('new-equation-page').filter({ visible: true });
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  const answer = workspace.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-checked', example.status ?? 'yes', { timeout: 60_000 });
  await answer.getByRole('button', { name: 'Copy LaTeX', exact: true }).click();
  const text = await copied(page);
  for (const fragment of example.shows) expect(text, example.id).toContain(fragment);
  return answer;
}

async function checkIntegration(page: Page, example: GuideExample) {
  const workspace = page.getByTestId('new-integration-page').filter({ visible: true });
  await workspace.getByRole('button', { name: 'Integrate', exact: true }).click();
  const result = workspace.getByTestId('integration-result');
  await expect(result).toBeVisible({ timeout: 60_000 });
  await expect.poll(() => result.getAttribute('data-checked'), { timeout: 60_000 }).not.toBe('no');
  if (await result.getAttribute('data-checked') === 'yes') {
    await result.getByRole('button', { name: /^Copy (LaTeX|conclusion)$/u }).click();
    const text = await copied(page);
    for (const fragment of example.shows) expect(text, example.id).toContain(fragment);
  } else {
    await expect(result.getByRole('heading')).toHaveText(example.shows[0]);
  }
  return result;
}

async function checkGraph(page: Page, example: GuideExample) {
  const graph = page.getByTestId('graph-page').filter({ visible: true });
  await expect(graph.locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
  const kinds = await graph.getByTestId('graph-expression-row')
    .evaluateAll(rows => rows.map(row => row.getAttribute('data-item-kind')));
  expect(kinds, example.id).toEqual(example.shows);
  return graph;
}

for (const article of GUIDE_ARTICLES) for (const example of article.examples) {
  test(`${example.id}: the workspace shows what the article promises`, async ({ page }, info) => {
    await installClipboardCapture(page);
    await page.goto('/');
    await openGuideArticle(page, example.title, article.title);
    await launchGuideExample(page, example.id);
    const kind = example.target.kind;
    const shown = kind === 'equation' ? await checkEquation(page, example)
      : kind === 'integration' ? await checkIntegration(page, example) : await checkGraph(page, example);
    await shown.screenshot({ path: info.outputPath(`${article.id}--${example.id}.png`) });
  });
}
