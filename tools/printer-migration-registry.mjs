// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

const exact = (...values) => values.map((value) => ({ kind: 'exact', value }));
const prefix = (...values) => values.map((value) => ({ kind: 'prefix', value }));

export const RESULT_PROPERTY_NAMES = [
  'answerLatex',
  'exactLatex',
  'resultLatex',
  'solutionLatex',
];

export const REFERENCE_CONTENT_MATCHERS = prefix(
  'src/lib/__golden__/',
  'src/lib/guide/',
  'src/lib/surface-protocol/fixtures.ts',
);

export const NON_PRODUCER_RESULT_REGISTRATIONS = [
  {
    id: 'history-schema-v1',
    category: 'persistence-schema',
    owner: 'app-state-history',
    rationale: 'The History schema names stored compatibility fields but does not author mathematical output.',
    matchers: exact('src/lib/app-state/schemas.ts'),
    properties: ['resultLatex'],
  },
  {
    id: 'notebook-evidence-document-v1',
    category: 'notebook-document-content',
    owner: 'notebook-authoring',
    rationale: 'Notebook evidence snapshots preserve authored reference LaTeX through document schemas, templates, and Tiptap attributes without computing solver output.',
    matchers: exact(
      'src/app/shell/notebook/canvas/extensions.tsx',
      'src/app/shell/notebook/canvas/selection.ts',
      'src/lib/notebook/document/migrate-v1.ts',
      'src/lib/notebook/document/templates.ts',
      'src/lib/notebook/document/tiptap-adapter.ts',
    ),
    properties: ['resultLatex'],
  },
  {
    id: 'canonical-result-normalized-presentation-v2',
    category: 'downstream-presentation',
    owner: 'canonical-result-consumer-authority',
    rationale: 'The normalized V1/V2 authority copies producer-owned canonical values into version-neutral presentation fields without reparsing or authoring mathematical output.',
    matchers: exact('src/lib/result-contract/normalized-result.ts'),
    properties: ['exactLatex', 'resultLatex'],
  },
];

export const FALLBACK_REGISTRATIONS = [
  {
    id: 'app-history-result-v1',
    lane: 'history-compatibility',
    owner: 'app-runtime-history',
    rationale: 'History and app-flow adapters retain legacy result strings until HISTORY-STRUCTURED-RESULT2.',
    matchers: prefix('src/app/logic/', 'src/app/runtime/'),
    properties: RESULT_PROPERTY_NAMES,
  },
  {
    id: 'calculus-result-v1',
    lane: 'calculus',
    owner: 'calculus-runtime',
    rationale: 'Calculus engine and guided workspace producers retain compatibility output until the Calculus profile slice.',
    matchers: prefix('src/lib/calculus/'),
    properties: RESULT_PROPERTY_NAMES,
  },
];

export const INPUT_LATEX_PROPERTY_NAMES = new Set([
  'ansLatex',
  'argumentLatex',
  'bodyLatex',
  'carryLatex',
  'editorExpressionLatex',
  'equationInputLatex',
  'equationLatex',
  'expressionLatex',
  'inputLatex',
  'originalLatex',
  'plannerResolvedLatex',
  'rawLatex',
  'requestLatex',
  'resolvedInputLatex',
  'resolvedLatex',
  'sourceLatex',
]);

export const PROSE_PROPERTY_NAMES = new Set([
  'description',
  'error',
  'label',
  'lines',
  'message',
  'text',
  'title',
  'warnings',
]);

export const MIGRATION_MARKER_NAMES = new Set([
  'answerMathJson',
  'antiderivativeExpression',
  'antiderivativeNode',
  'primaryMath',
  'primaryMathJson',
  'resultMathJson',
]);
