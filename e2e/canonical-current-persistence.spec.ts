// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {mkdir} from 'node:fs/promises';
import {expect, test} from '@playwright/test';
import {DEFAULT_SETTINGS} from '../src/types/calculator';
import {DEFAULT_INTEGRATION_LIMITS} from '../src/lib/calculus/new-integration/types';
import {INTEGRATION_DRAFT_KEY} from '../src/app/runtime/new-integration-drafts';
import {DEFAULT_EQUATION_LIMITS} from '../src/lib/new-equation/types';
import { getMathFieldLatex } from './helpers';

test('focused migration cleans incompatible results and preserves independent workspace drafts', async ({page}) => {
  const directory = '.task_tmp/canonical-result-consolidation/persistence-browser';
  await mkdir(directory, {recursive: true});
  await page.addInitScript(({settings, integrationLimits, integrationDraftKey, equationLimits}) => {
    if (sessionStorage.getItem('current-persistence-seeded')) return;
    localStorage.clear();
    sessionStorage.setItem('current-persistence-seeded', 'yes');
    // A well-formed row of the retired V2 format (CANONICAL-RESULT-RETIREMENT1): removed from History and memory.
    const legacy = {id: 'retired-result', mode: 'calculate', inputLatex: '2', timestamp: '2026-10-06T00:00:00Z',
      resultDocument: {version: 2, outcomeKind: 'success', title: 'Retired result', primary: {kind: 'math', value: {canonicalLatex: '2', mathJson: 2}}, warnings: []}};
    const current = {...legacy, id: 'current-result', resultDocument: {...legacy.resultDocument, version: 7}};
    const invalid = {...legacy, id: 'incompatible-result', resultDocument: {version: 7}};
    const savedSettings = {...settings, calculatorMemoryEnabled: true};
    localStorage.setItem('rezanova-cas:app-state:v1', JSON.stringify({version: 1, currentMode: 'calculate',
      settings: savedSettings, history: [legacy, current], variableMemory: [], calculatorMemory: {
        version: 1, savedAt: '2026-10-06T00:00:00Z', settings: savedSettings, history: [legacy, current, invalid],
        variableMemory: [], ansLatex: '99', displayOutcome: {kind: 'success', canonicalResult: invalid.resultDocument}, session: {},
      }}));
    // Today's drafts (Integration PORT4 G1: version 2, Rust's two limits); older drafts are discarded by design.
    localStorage.setItem(integrationDraftKey, JSON.stringify([{title: 'Preserved integral', formulaView: 'full',
      draft: {source: '\\int \\frac{1}{x^2+1}\\,dx', limits: integrationLimits}}]));
    localStorage.setItem('rezanova.new-equation.drafts.v1', JSON.stringify([{title: 'Preserved equation',
      draft: {rows: ['x^2=2'], targets: null, domain: 'real', style: 'exact', limits: equationLimits}}]));
    localStorage.setItem('unrelated-document', 'untouched');
    // The one-time History wipe of EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B already ran in this profile.
    localStorage.setItem('rezanova.history-wipe.equation-retirement.v1', 'done');
  }, {settings: DEFAULT_SETTINGS, integrationLimits: DEFAULT_INTEGRATION_LIMITS, integrationDraftKey: INTEGRATION_DRAFT_KEY, equationLimits: DEFAULT_EQUATION_LIMITS});
  await page.goto('/');
  // One retired row from History, and the retired and the invalid row from calculator memory.
  await expect(page.getByTestId('app-notice')).toContainText('3 incompatible History records were removed.');
  await page.screenshot({path: `${directory}/cleanup-notice.png`, fullPage: true});
  const stored = await page.evaluate(() => JSON.parse(localStorage.getItem('rezanova-cas:app-state:v1') ?? '{}'));
  expect(stored.calculatorMemory.ansLatex).toBe('0');
  expect(stored.calculatorMemory.history.map((row: {id: string}) => row.id)).toEqual(['current-result']);
  expect(stored.history.map((row: {id: string}) => row.id)).toEqual(['current-result']);
  // The drafts Equation and Integration kept for themselves open as tabs (APP-FRAME1).
  await page.getByRole('tab', {name: /Preserved integral/}).click();
  const integral = page.getByTestId('new-integration-page');
  expect(await getMathFieldLatex(page, 'new-integration-editor')).toContain('x^2');
  await expect(integral.getByTestId('integration-result')).toHaveCount(0);
  await integral.getByRole('button', {name: 'Integrate', exact: true}).click();
  await expect(integral.getByRole('heading', {name: 'Verified antiderivative'})).toBeVisible();
  await expect(integral.getByRole('button', {name: 'Show compact formula'})).toBeVisible();
  await integral.getByText('Conditions', {exact: true}).click();
  await page.screenshot({path: `${directory}/restored-integral.png`, fullPage: true});
  // Equation is the starting workspace: its saved draft was restored into the first tab.
  await page.getByRole('tab', {name: /Preserved equation/}).click();
  expect(await getMathFieldLatex(page, 'new-equation-row-1')).toContain('x^2');
  await expect(page.getByTestId('new-equation-answer')).toHaveCount(0);
  await page.getByTestId('new-equation-page').getByRole('button', {name: 'Solve', exact: true}).click();
  await expect(page.getByTestId('new-equation-answer')).toBeVisible();
  await page.screenshot({path: `${directory}/restored-equation.png`, fullPage: true});
  expect(await page.evaluate(() => localStorage.getItem('unrelated-document'))).toBe('untouched');
  await page.reload();
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
  await expect(page.getByTestId('app-notice')).toHaveCount(0);
});
