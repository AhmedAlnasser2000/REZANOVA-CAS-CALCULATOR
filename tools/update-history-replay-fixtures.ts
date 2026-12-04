import { mkdir, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { DEFAULT_SETTINGS, type Settings } from '../src/types/calculator';
import {
  historyReplayCardinalities,
  historyReplayIdentity,
  normalizedHistoryReplayLatex,
  type HistoryReplayFixture,
  type HistoryReplayFixtureFile,
  type HistoryReplayWorkspace,
} from '../src/lib/history-replay/fixture-contract';
import { executeHistoryReplayRequest } from '../src/lib/history-replay/native-execution';
import { buildHistoryReplaySnapshot } from '../src/lib/history-replay/replay-snapshot';

type FixtureSeed = {
  id: string;
  workspace: HistoryReplayWorkspace;
  family: string;
  request: Record<string, unknown>;
  settings?: Partial<Settings>;
  ansLatex?: string;
};

const calculusBase = {
  screen: 'finiteLimit',
  derivative: { bodyLatex: 'x^2', variable: 'x' },
  derivativePoint: { bodyLatex: 'x^2', point: '2', variable: 'x' },
  implicitDerivative: {
    relationLatex: 'x^2+y^2=1',
    independentVariable: 'x',
    dependentVariable: 'y',
  },
  indefiniteIntegral: { bodyLatex: 'x' },
  definiteIntegral: { bodyLatex: 'x', lower: '0', upper: '1' },
  improperIntegral: {
    bodyLatex: '\\frac{1}{1+x^2}',
    lowerKind: 'finite',
    lower: '0',
    upperKind: 'posInfinity',
    upper: '',
  },
  finiteLimit: { bodyLatex: '\\frac{\\sin(x)}{x}', target: '0', direction: 'two-sided' },
  infiniteLimit: { bodyLatex: '\\frac{1}{x}', targetKind: 'posInfinity' },
  limit: { requestLatex: '\\lim_{x\\to0}\\frac{\\sin(x)}{x}' },
  maclaurin: { bodyLatex: 'e^x', kind: 'maclaurin', center: '0', order: 4 },
  taylor: { bodyLatex: 'e^x', kind: 'taylor', center: '1', order: 3 },
  laplace: { bodyLatex: '1' },
  partialDerivative: { bodyLatex: 'x^2y+y^2', variable: 'x' },
  firstOrderOde: { lhsLatex: '\\frac{dy}{dx}', rhsLatex: 'xy', classification: 'separable' },
  secondOrderOde: { a2: '1', a1: '0', a0: '1', forcingLatex: '0' },
  numericIvp: { bodyLatex: 'y', x0: '0', y0: '1', xEnd: '1', step: '0.1', method: 'rk4' },
  angleUnit: 'rad',
  outputStyle: 'both',
  equationDomainIntent: 'real',
  ansLatex: '0',
};

function calculusSeeds(): FixtureSeed[] {
  const rows: Array<[string, string, Record<string, unknown>]> = [
    ['indefinite-power', 'integrals', { screen: 'indefiniteIntegral', indefiniteIntegral: { bodyLatex: 'x^2' } }],
    ['indefinite-trig', 'integrals', { screen: 'indefiniteIntegral', indefiniteIntegral: { bodyLatex: '\\sin(x)' } }],
    ['indefinite-log', 'integrals', { screen: 'indefiniteIntegral', indefiniteIntegral: { bodyLatex: '\\frac{1}{x}' } }],
    ['definite-polynomial', 'integrals', { screen: 'definiteIntegral', definiteIntegral: { bodyLatex: 'x^2', lower: '0', upper: '2' } }],
    ['definite-sine', 'integrals', { screen: 'definiteIntegral', definiteIntegral: { bodyLatex: '\\sin(x)', lower: '0', upper: '\\pi' } }],
    ['improper-arctan', 'integrals', { screen: 'improperIntegral' }],
    ['finite-sinc', 'limits', { screen: 'finiteLimit' }],
    ['finite-left-pole', 'limits', { screen: 'finiteLimit', finiteLimit: { bodyLatex: '\\frac{1}{x}', target: '0', direction: 'left' } }],
    ['finite-right-pole', 'limits', { screen: 'finiteLimit', finiteLimit: { bodyLatex: '\\frac{1}{x}', target: '0', direction: 'right' } }],
    ['infinite-reciprocal', 'limits', { screen: 'infiniteLimit' }],
    ['natural-limit', 'limits', { screen: 'limit' }],
    ['maclaurin-exp', 'series-transforms', { screen: 'maclaurin' }],
    ['maclaurin-sine', 'series-transforms', { screen: 'maclaurin', maclaurin: { bodyLatex: '\\sin(x)', kind: 'maclaurin', center: '0', order: 5 } }],
    ['taylor-exp', 'series-transforms', { screen: 'taylor' }],
    ['laplace-one', 'series-transforms', { screen: 'laplace' }],
    ['laplace-exp', 'series-transforms', { screen: 'laplace', laplace: { bodyLatex: 'e^{2t}' } }],
    ['partial-polynomial', 'partials', { screen: 'partialDerivative' }],
    ['ode-separable', 'ode-ivp', { screen: 'odeFirstOrder' }],
    ['ode-second-order', 'ode-ivp', { screen: 'odeSecondOrder' }],
    ['ode-numeric-ivp', 'ode-ivp', { screen: 'odeNumericIvp' }],
  ];
  return rows.map(([id, family, override]) => ({
    id: `calculus-${id}`,
    workspace: 'calculus',
    family,
    request: { ...calculusBase, ...override },
  }));
}

async function main() {
  // G1 STRIP1 (2026-12-04) removed the other workspaces' seeds with their workspaces, and old Calculus's derivative
  // family with Calculate; Calculus's 20 leave with OLD-CODE-REMOVAL.
  const seeds = calculusSeeds();
  if (seeds.length !== 20) {
    throw new Error(`Expected 20 History replay seeds, received ${seeds.length}.`);
  }

  const hardLatexFamilies = new Set(['calculus:integrals', 'calculus:limits']);
  const fixtures: HistoryReplayFixture[] = [];
  for (const seed of seeds) {
    const settings = { ...DEFAULT_SETTINGS, ...seed.settings };
    const execution = await executeHistoryReplayRequest(seed.workspace, seed.request);
    fixtures.push({
      id: seed.id,
      workspace: seed.workspace,
      family: seed.family,
      ...(hardLatexFamilies.has(`${seed.workspace}:${seed.family}`)
        ? { latexComparison: 'hard' as const }
        : {}),
      snapshot: buildHistoryReplaySnapshot(settings, seed.ansLatex ?? '0'),
      request: seed.request,
      expected: {
        identity: historyReplayIdentity(execution.outcome),
        cardinalities: historyReplayCardinalities(execution),
        normalizedLatex: normalizedHistoryReplayLatex(execution),
      },
    });
  }

  const outputDir = resolve('src/lib/history-replay/fixtures/v1');
  const hardLatexWorkspaces = new Set<HistoryReplayWorkspace>(['calculus']);
  await mkdir(outputDir, { recursive: true });
  for (const workspace of new Set(fixtures.map((fixture) => fixture.workspace))) {
    const file: HistoryReplayFixtureFile = {
      version: 1,
      workspace,
      ...(hardLatexWorkspaces.has(workspace) ? { latexComparison: 'hard' as const } : {}),
      fixtures: fixtures.filter((fixture) => fixture.workspace === workspace),
    };
    await writeFile(
      resolve(outputDir, `${workspace}.json`),
      `${JSON.stringify(file, null, 2)}\n`,
      'utf8',
    );
  }
  process.stdout.write(`Wrote ${fixtures.length} History replay fixtures.\n`);
}

await main();
