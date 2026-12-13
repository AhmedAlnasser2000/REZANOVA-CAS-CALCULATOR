// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { DEFAULT_SETTINGS, type HistoryEntry } from '../src/types/calculator';
import type { CanonicalMathValue } from '../src/types/calculator/canonical-result-common';
import { openPageFromTabMenu } from './helpers';

const APP_STATE_KEY = 'rezanova-cas:app-state:v1';
const RETIREMENT_WIPE_KEY = 'rezanova.history-wipe.equation-retirement.v1';

/**
 * History is a page now (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B): the app starts on Equation and History opens from
 * the tab strip's "+" menu. Seeded History must also mark the one-time retirement wipe as done, or it would be wiped.
 */
async function openHistoryPage(page: Page) {
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
  await openPageFromTabMenu(page, 'Open History Page');
  await expect(page.getByTestId('history-page')).toBeVisible();
}

function historyRows(page: Page) {
  return page.getByTestId('history-page-row');
}

function rowResultMath(page: Page) {
  return historyRows(page).first().locator('.history-page-row-result [data-raw-latex]').first();
}

/** Entries from retired workspaces stay listed; replaying one is refused with the sign. */
async function expectReplayRefused(page: Page, workspaceLabel: string) {
  await historyRows(page).first().click();
  await page.getByRole('button', { name: 'Replay in Current Tab' }).click();
  await expect(page.getByTestId('app-notice')).toContainText(`${workspaceLabel}: Unavailable: being rebuilt`);
  await expect(page.getByTestId('history-page')).toBeVisible();
}

/** A math value in the current result format; its MathJSON stands in for the LaTeX (the contract checks shape only). */
const m = (canonicalLatex: string): CanonicalMathValue => ({
  canonicalLatex,
  mathJson: /^-?\d+$/.test(canonicalLatex) ? Number(canonicalLatex) : ['Latex', canonicalLatex],
});

const RICH_HISTORY_ENTRY: HistoryEntry & {
  futureHistoryExtension: { version: number; payload: string[] };
} = {
  id: 'history.browser-reload.1',
  mode: 'equation',
  inputLatex: 'x+y=3, x-y=-1',
  historyLaunchOrder: 7,
  runtimeElapsedMs: 42,
  replaySnapshot: {
    version: 1,
    ansLatex: '5',
    outputStyle: 'both',
    mathNotationDisplay: 'rendered',
    historyPageNotationMode: 'latex',
    symbolicDisplayMode: 'powers',
    flattenNestedRootsWhenSafe: false,
    approxDigits: 12,
    numericNotationMode: 'scientific',
    scientificNotationStyle: 'e',
    detailedFactsEnabled: true,
  },
  resultDocument: {
    version: 7,
    outcomeKind: 'success',
    title: 'Solved system',
    primary: { kind: 'math', value: m('(x,y)=(1,2)') },
    systemReadback: {
      variables: [m('x'), m('y')],
      rows: [{
        values: [m('1'), m('2')],
        approxText: '(1.0, 2.0)',
      }],
      source: 'linear-system',
    },
    details: [{
      title: 'Verification',
      lines: [[{ kind: 'math', math: m('x+y=3') }]],
    }],
    supplements: [
      { role: 'general', presentationLatex: 'x=1', math: m('x=1') },
      { role: 'general', presentationLatex: 'y=2', math: m('y=2') },
    ],
    approximations: { primary: '(1.0, 2.0)' },
    metadata: {
      resolvedInput: m('x+y=3, x-y=-1'),
      answerDomain: 'complex',
      solutionKind: 'exact-symbolic',
      variableSubstitutions: [{
        name: 'a',
        value: m('2'),
        numericValue: 2,
      }],
    },
    warnings: [],
  },
  timestamp: '2026-07-11T00:00:00.000Z',
  futureHistoryExtension: { version: 2, payload: ['kept', 'verbatim'] },
};

/**
 * The same row as an older save wrote it, with the fields of the workspaces and settings G1 STRIP1 removed
 * (2026-12-04). It must still load; the removed fields are dropped and the cleaned row is written back.
 */
const OLDER_SAVED_ROW = {
  ...RICH_HISTORY_ENTRY,
  calculusScreen: 'finiteLimit',
  calculusSeed: { bodyLatex: '1/x', target: '0', direction: 'left' },
  calculateScreen: 'limit',
  calculateSeed: { bodyLatex: '1/x', target: '0', direction: 'left', targetKind: 'finite' },
  geometryScreen: 'rectangle',
  geometrySeed: {
    screen: 'rectangle',
    request: { kind: 'rectangle', widthLatex: '3', heightLatex: '4' },
  },
  trigScreen: 'periodPhase',
  trigSeed: {
    screen: 'periodPhase',
    request: { kind: 'periodPhase', expressionLatex: '\\sin(x)', variable: 'x', angleUnit: 'rad' },
  },
  statisticsScreen: 'regression',
  statisticsSeed: {
    screen: 'regression',
    request: { kind: 'regression', points: [{ x: '1', y: '2' }, { x: '2', y: '4' }] },
    workingSource: 'dataset',
  },
  matrixSeed: { operation: 'rankA', matrixA: [[1, 2], [2, 4]] },
  vectorSeed: { operation: 'normA', vectorA: [3, 4], angleUnit: 'rad' },
  equationScreen: 'symbolic',
  equationSeed: {
    screen: 'symbolic',
    equationLatex: 'x+y=3, x-y=-1',
    equationSolveTarget: 'x',
    numericInterval: { start: '-10', end: '10', subdivisions: 40 },
  },
  equationSolveTarget: 'x',
  equationAnswerMode: 'exact',
  equationDomainIntent: 'complex',
  complexExactForm: 'rectangular',
  numericInterval: { start: '-10', end: '10', subdivisions: 40 },
  replaySnapshot: {
    ...RICH_HISTORY_ENTRY.replaySnapshot,
    historyInspectorNotationMode: 'plainText',
    angleUnit: 'rad',
    equationAnswerMode: 'exact',
    equationDomainIntent: 'complex',
    complexExactForm: 'rectangular',
  },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((wipeKey) => {
    window.localStorage.clear();
    window.sessionStorage.clear();
    window.localStorage.setItem(wipeKey, 'done');
  }, RETIREMENT_WIPE_KEY);
});

test('loads an older extension-rich History row, drops the removed fields and keeps it across a reload', async ({ page }) => {
  await page.addInitScript(({ key, entry, settings }) => {
    const calculatorMemory = {
      version: 1,
      savedAt: '2026-07-11T00:01:00.000Z',
      currentMode: 'calculate',
      previousNonGuideMode: 'calculate',
      settings,
      history: [entry],
      variableMemory: [],
      ansLatex: '0',
      displayOutcome: null,
      session: {},
    };
    window.localStorage.setItem(key, JSON.stringify({
      version: 1,
      currentMode: 'calculate',
      settings,
      history: [entry],
      variableMemory: [],
      calculatorMemory,
    }));
  }, {
    key: APP_STATE_KEY,
    entry: OLDER_SAVED_ROW as unknown,
    settings: {
      ...DEFAULT_SETTINGS,
      historyPageNotationMode: 'rendered',
      angleUnit: 'grad',
      equationAnswerMode: 'isolate',
      equationDomainIntent: 'complex',
      complexExactForm: 'cis',
      autoSwitchToEquation: true,
    } as unknown,
  });

  await page.goto('/');
  await openHistoryPage(page);
  await expect(historyRows(page).first()).toContainText('x+y=3');

  await page.reload();
  await openHistoryPage(page);
  await expect(historyRows(page).first()).toContainText('x+y=3');

  const persisted = await page.evaluate((key) => {
    const state = JSON.parse(window.localStorage.getItem(key) ?? '{}') as {
      history?: unknown[];
      calculatorMemory?: { history?: unknown[] };
    };
    return {
      historyEntry: state.history?.[0],
      calculatorMemoryEntry: state.calculatorMemory?.history?.[0],
    };
  }, APP_STATE_KEY);
  expect(persisted.historyEntry).toEqual(RICH_HISTORY_ENTRY);
  expect(persisted.calculatorMemoryEntry).toEqual(RICH_HISTORY_ENTRY);
});

// "keeps a new row in session and warns when browser persistence fails" created its row in Calculate, which is
// retired; no open workspace writes History today. It returns when a History-writing workspace is rebuilt.

test('renders stored canonical History math with current root and power preferences', async ({ page }) => {
  const entry: HistoryEntry = {
    id: 'history.current-presentation.1',
    mode: 'calculate',
    inputLatex: String.raw`(\sqrt{x})^{1/3}`,
    resultDocument: {
      version: 7,
      outcomeKind: 'success',
      title: 'Simplify',
      primary: { kind: 'math', value: { canonicalLatex: String.raw`(\sqrt{x})^{1/3}`, mathJson: ['Power', ['Sqrt', 'x'], ['Rational', 1, 3]] } },
      warnings: [],
    },
    timestamp: '2026-07-12T00:00:00.000Z',
  };
  for (const [symbolicDisplayMode, label] of [['powers', String.raw`x^{\frac{1}{6}}`], ['roots', String.raw`\sqrt[6]{x}`]]) {
    await page.addInitScript(({ key, historyEntry, settings }) => {
      window.localStorage.setItem(key, JSON.stringify({
        version: 1,
        currentMode: 'calculate',
        settings,
        history: [historyEntry],
        variableMemory: [],
      }));
    }, {
      key: APP_STATE_KEY,
      historyEntry: entry as unknown,
      settings: { ...DEFAULT_SETTINGS, historyPageNotationMode: 'rendered', symbolicDisplayMode } as unknown,
    });
    await page.goto('/');
    await openHistoryPage(page);
    await expect(rowResultMath(page)).toHaveAttribute('data-raw-latex', String.raw`(\sqrt{x})^{1/3}`);
    await expect(rowResultMath(page)).toHaveAttribute('aria-label', label);
  }
});

test('loads and renders a typed current History result; replay into retired Calculate is refused', async ({ page }) => {
  const entry: HistoryEntry = {
    id: 'history.typed-visible.1',
    mode: 'calculate',
    inputLatex: 'x=2',
    resultDocument: {
      version: 7,
      outcomeKind: 'success',
      title: 'Typed History Result',
      primary: {
        kind: 'math',
        value: { canonicalLatex: 'x=2', mathJson: ['Equal', 'x', 2] },
      },
      request: {
        kind: 'math',
        value: { canonicalLatex: 'x=2', mathJson: ['Equal', 'x', 2] },
      },
      supplements: [{
        role: 'exclusion',
        presentationLatex: 'x\\ne0',
        math: { canonicalLatex: 'x\\ne0', mathJson: ['NotEqual', 'x', 0] },
      }],
      warnings: [],
    },
    timestamp: '2026-07-14T00:00:00.000Z',
  };
  await page.addInitScript(({ key, historyEntry, settings }) => {
    window.localStorage.setItem(key, JSON.stringify({
      version: 1,
      currentMode: 'calculate',
      settings,
      history: [historyEntry],
      variableMemory: [],
    }));
  }, {
    key: APP_STATE_KEY,
    historyEntry: entry as unknown,
    settings: { ...DEFAULT_SETTINGS, historyPageNotationMode: 'rendered' } as unknown,
  });

  await page.goto('/');
  await openHistoryPage(page);
  await expect(historyRows(page)).toHaveCount(1);
  await expect(rowResultMath(page)).toHaveAttribute('data-raw-latex', 'x=2');
  await expectReplayRefused(page, 'Calculate');
});

test('loads and renders a current gradian angle quantity; replay into retired Vector is refused', async ({ page }) => {
  const entry: HistoryEntry = {
    id: 'history.angle-visible.1',
    mode: 'vector',
    inputLatex: 'angle(u,v)',
    resultDocument: {
      version: 7,
      outcomeKind: 'success',
      title: 'Angle',
      primary: {
        kind: 'angle-quantity',
        presentation: { primaryLatex: '100^{g}' },
        magnitude: { canonicalLatex: '100', mathJson: 100 },
        unit: 'grad',
      },
      warnings: [],
    },
    timestamp: '2026-07-15T00:00:00.000Z',
  };
  await page.addInitScript(({ key, historyEntry, settings }) => {
    window.localStorage.setItem(key, JSON.stringify({
      version: 1,
      currentMode: 'vector',
      settings,
      history: [historyEntry],
      variableMemory: [],
    }));
  }, {
    key: APP_STATE_KEY,
    historyEntry: entry as unknown,
    settings: { ...DEFAULT_SETTINGS, historyPageNotationMode: 'rendered' } as unknown,
  });
  await page.goto('/');
  await openHistoryPage(page);
  await expect(historyRows(page)).toHaveCount(1);
  await expect(rowResultMath(page)).toHaveAttribute('data-raw-latex', '100^{g}');
  await expectReplayRefused(page, 'Vector');
});

test('removes old, retired-format and malformed rows while preserving future result versions verbatim', async ({ page }) => {
  const legacyEntry = {
    id: 'history.legacy-only.1',
    mode: 'calculate',
    inputLatex: '2+3',
    resultLatex: '5',
    timestamp: '2026-07-12T00:00:00.000Z',
  };
  const malformed = {
    id: 'history.malformed.1',
    mode: 'calculate',
    inputLatex: '3+3',
    resultDocument: { version: 7, title: 'Missing canonical fields' },
    timestamp: '2026-07-12T00:00:01.000Z',
  };
  // Well-formed rows of the retired V1 and V6 formats (CANONICAL-RESULT-RETIREMENT1).
  const retiredV1 = {
    id: 'history.retired-v1.1',
    mode: 'calculate',
    inputLatex: '4+4',
    resultDocument: { version: 1, outcomeKind: 'success', title: 'V1', primaryMath: { canonicalLatex: '8', mathJson: 8 }, warnings: [] },
    timestamp: '2026-07-12T00:00:01.500Z',
  };
  const retiredV6 = {
    ...retiredV1,
    id: 'history.retired-v6.1',
    resultDocument: { version: 6, outcomeKind: 'success', title: 'V6', primary: { kind: 'math', value: m('8') }, warnings: [] },
  };
  const futureV8 = {
    id: 'history.future-v8.1',
    mode: 'calculate',
    inputLatex: 'future()',
    resultDocument: {
      version: 8,
      title: 'Future result',
      payload: ['kept', 'verbatim'],
    },
    timestamp: '2026-07-12T00:00:02.000Z',
  };
  await page.addInitScript(({ key, legacy, malformed, retired, future, settings }) => {
    window.localStorage.setItem(key, JSON.stringify({
      version: 1,
      currentMode: 'calculate',
      settings,
      history: [legacy, malformed, ...retired, future],
      variableMemory: [],
    }));
  }, {
    key: APP_STATE_KEY,
    legacy: legacyEntry,
    malformed,
    retired: [retiredV1, retiredV6] as unknown[],
    future: futureV8,
    settings: { ...DEFAULT_SETTINGS, historyPageNotationMode: 'rendered' } as unknown,
  });

  await page.goto('/');
  await expect(page.getByTestId('app-notice')).toContainText('4 incompatible History records were removed.');
  await openHistoryPage(page);
  await expect(historyRows(page)).toHaveCount(0);

  const persisted = await page.evaluate((key) => {
    const state = JSON.parse(window.localStorage.getItem(key) ?? '{}') as { history?: unknown[] };
    return state.history ?? [];
  }, APP_STATE_KEY);
  expect(persisted).toEqual([futureV8]);

  await page.reload();
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
  const afterReload = await page.evaluate((key) => {
    const state = JSON.parse(window.localStorage.getItem(key) ?? '{}') as { history?: unknown[] };
    return state.history ?? [];
  }, APP_STATE_KEY);
  expect(afterReload).toEqual([futureV8]);
});
