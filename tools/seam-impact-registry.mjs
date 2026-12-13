// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export const SEAM_COMMANDS = [
  {
    id: 'codex-agent-workflow',
    label: 'Controlled Codex agent workflow governance ratchet',
    argv: ['npm', 'run', 'test:codex-agent-workflow'],
  },
  {
    id: 'graph-contracts',
    label: 'Graphing contracts, performance budgets, and import boundaries',
    argv: ['npm', 'run', 'test:graph-contracts'],
  },
  {
    id: 'graph-parser',
    label: 'Graphing MathLive, MathJSON, and relation-classifier contracts',
    argv: ['npm', 'run', 'test:graph-parser'],
  },
  {
    id: 'graph-sampling',
    label: 'Graphing allowlisted evaluator and adaptive sampling contracts',
    argv: ['npm', 'run', 'test:graph-sampling'],
  },
  {
    id: 'graph-scene',
    label: 'Graphing runtime scene assembly and headless semantic evidence',
    argv: ['npm', 'run', 'test:graph-scene'],
  },
  {
    id: 'graph-ooe',
    label: 'Graphing application sampling host, cancellation, and latest-only OOE contracts',
    argv: ['npm', 'run', 'test:graph-ooe'],
  },
  {
    id: 'graph-workspace-runtime',
    label: 'Graphing workspace identity, session, and lazy-runtime contracts',
    argv: ['npm', 'run', 'test:graph-workspace-runtime'],
  },
  {
    id: 'workspace-runtime-contracts',
    label: 'Workspace runtime contract matrix',
    argv: ['npm', 'run', 'test:workspace-runtime-contracts'],
  },
  {
    id: 'feature-probes',
    label: 'Cross-workspace feature probes',
    argv: ['npm', 'run', 'test:feature-probes'],
  },
  {
    id: 'app-runtime-contracts',
    label: 'App runtime and logic contracts',
    argv: ['npm', 'run', 'test:app-runtime-contracts'],
  },
  {
    id: 'display-contracts',
    label: 'Display library and shell contracts',
    argv: ['npm', 'run', 'test:display-contracts'],
  },
  {
    id: 'result-contracts',
    label: 'Canonical result document contracts',
    argv: ['npm', 'run', 'test:result-contract', '--', '--maxWorkers=1'],
  },
  {
    id: 'mathjson-coverage-ratchet',
    label: 'Producer-proven MathJSON coverage ratchet',
    argv: ['npm', 'run', 'test:mathjson-coverage'],
  },
  {
    id: 'app-state-contracts',
    label: 'App-state and shared schema contracts',
    argv: ['npm', 'run', 'test:app-state-contracts'],
  },
  {
    id: 'printer-migration-ratchet',
    label: 'Printer result-path migration ratchet',
    argv: ['npm', 'run', 'test:printer-migration'],
  },
  {
    id: 'clipboard-contracts',
    label: 'Canonical Clipboard envelope and host contracts',
    argv: ['npm', 'run', 'test:clipboard-contract'],
  },
  {
    id: 'notebook-gesture-ratchet',
    label: 'Notebook image geometry, floating layout, and publication ratchet',
    argv: ['npm', 'run', 'test:notebook-gesture-ratchet'],
  },
];

export const BASELINE_EVIDENCE = [
  { id: 'workspace-canaries', command: 'npm run test:canaries:browser' },
  { id: 'runtime-probes', command: 'npm run test:runtime-probes' },
  { id: 'ooe-boundaries', command: 'npm run test:ooe-boundaries' },
  { id: 'compartment-boundaries', command: 'npm run test:compartments-boundaries' },
  { id: 'surface-protocol', command: 'npm run test:surface-protocol' },
  { id: 'ui-tests', command: 'npm run test:ui' },
  { id: 'app-identity', command: 'npm run test:app-identity' },
  { id: 'file-sizes', command: 'npm run test:file-sizes' },
  { id: 'colour-literals', command: 'npm run test:colour-literals' },
];

const exact = (...paths) => paths.map((path) => ({ kind: 'exact', value: path }));
const prefix = (...paths) => paths.map((path) => ({ kind: 'prefix', value: path }));

export const SEAM_REGISTRY = [
  {
    id: 'codex-agent-workflow-governance',
    label: 'Project-scoped controlled Codex agent workflow',
    matchers: [
      ...prefix('.codex/'),
      ...exact(
        'AGENTS.md',
        'tools/codex-agent-workflow-core.mjs',
        'tools/codex-agent-workflow-model-baseline.json',
        'tools/validate-codex-agent-workflow.mjs',
        'tools/validate-codex-agent-workflow.test.mjs',
      ),
    ],
    additionalCommandIds: ['codex-agent-workflow'],
    baselineEvidenceIds: ['file-sizes'],
  },
  {
    id: 'graphing-contracts',
    label: 'Graphing document, sampling, scene, and renderer-neutral contracts',
    matchers: [
      ...prefix('src/lib/graphing/'),
      ...exact(
        'tools/graphing-boundary-ratchet.mjs',
        'tools/graphing-boundary-ratchet.test.mjs',
      ),
    ],
    additionalCommandIds: ['graph-contracts'],
    baselineEvidenceIds: ['compartment-boundaries', 'file-sizes'],
  },
  {
    id: 'graphing-parser',
    label: 'Graphing bounded MathJSON adapter and relation classifier',
    matchers: prefix('src/lib/graphing/parser/'),
    additionalCommandIds: ['graph-parser'],
    baselineEvidenceIds: ['compartment-boundaries', 'file-sizes'],
  },
  {
    id: 'graphing-sampling',
    label: 'Graphing evaluator and bounded adaptive sampler',
    matchers: prefix(
      'src/lib/graphing/evaluator/',
      'src/lib/graphing/sampling/',
    ),
    additionalCommandIds: ['graph-sampling'],
    baselineEvidenceIds: ['compartment-boundaries', 'file-sizes'],
  },
  {
    id: 'graphing-scene-headless',
    label: 'Graphing renderer-neutral scene and headless validation',
    matchers: prefix(
      'src/lib/graphing/scene/',
      'src/lib/graphing/headless/',
    ),
    additionalCommandIds: ['graph-scene'],
    baselineEvidenceIds: ['compartment-boundaries', 'file-sizes'],
  },
  {
    id: 'graphing-sample-ooe',
    label: 'Graphing application sampling host and OOE runtime shell',
    matchers: [
      ...prefix('src/lib/graphing/ooe/'),
      ...exact(
        'src/lib/graphing/sampling/request.ts',
        'src/lib/graphing/sampling/request.test.ts',
      ),
    ],
    additionalCommandIds: ['graph-ooe'],
    baselineEvidenceIds: ['ooe-boundaries', 'compartment-boundaries', 'file-sizes'],
  },
  {
    id: 'graphing-workspace-runtime',
    label: 'Graphing workspace identity, session state, and lazy runtime',
    matchers: [
      ...prefix('src/app/graphing/'),
      ...exact(
        'src/app/runtime/app-page-workspaces.ts',
        'src/app/runtime/graph-workspace-module-loader.ts',
        'src/app/runtime/graph-workspace-module-loader.test.ts',
        'src/app/runtime/useWorkspaceInstancesRuntime.ts',
        'src/app/runtime/useWorkspaceInstancesRuntime.ui.test.tsx',
        'src/app/runtime/useWorkspaceTabsRuntime.ts',
        'src/app/runtime/useWorkspaceTabsShellRuntime.ui.test.tsx',
        'src/app/runtime/workspace-instances.ts',
        'src/app/runtime/workspace-instances.test.ts',
        'src/app/runtime/workspace-surfaces.ts',
        'src/app/runtime/workspace-surfaces.test.ts',
        'src/app/shell/WorkspaceTabs.ui.test.tsx',
      ),
    ],
    additionalCommandIds: ['graph-workspace-runtime'],
    baselineEvidenceIds: [
      'ooe-boundaries',
      'compartment-boundaries',
      'ui-tests',
      'file-sizes',
    ],
  },
  {
    id: 'app-shell-root',
    label: 'App shell composition root',
    matchers: exact('src/AppMain.tsx'),
    additionalCommandIds: ['app-runtime-contracts', 'display-contracts'],
    baselineEvidenceIds: ['workspace-canaries', 'compartment-boundaries', 'ui-tests'],
  },
  {
    id: 'app-runtime',
    label: 'App runtime and routing',
    matchers: prefix('src/app/runtime/', 'src/app/logic/'),
    additionalCommandIds: ['workspace-runtime-contracts', 'app-runtime-contracts'],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'ooe-boundaries',
      'compartment-boundaries',
      'ui-tests',
    ],
  },
  {
    id: 'workspace-instances',
    label: 'Workspace instance and tab contracts',
    matchers: exact(
      'src/types/calculator/workspace-instance-types.ts',
      'src/app/runtime/workspace-instances.ts',
      'src/app/runtime/workspace-surfaces.ts',
      'src/app/runtime/workspaceTabJobs.ts',
      'src/app/runtime/useWorkspaceInstancesRuntime.ts',
      'src/app/runtime/useWorkspaceTabsRuntime.ts',
    ),
    additionalCommandIds: [
      'workspace-runtime-contracts',
      'app-runtime-contracts',
      'app-state-contracts',
    ],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'ooe-boundaries',
      'compartment-boundaries',
      'ui-tests',
    ],
  },
  {
    id: 'ooe-control',
    label: 'Order of Execution control',
    matchers: prefix('src/lib/ooe/'),
    additionalCommandIds: ['workspace-runtime-contracts'],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'ooe-boundaries',
      'compartment-boundaries',
    ],
  },
  {
    id: 'kernel-runtime',
    label: 'Kernel runtime contracts',
    matchers: prefix('src/lib/kernel/'),
    additionalCommandIds: ['workspace-runtime-contracts'],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'compartment-boundaries',
    ],
  },
  {
    id: 'engine-core',
    label: 'Shared engine core',
    matchers: prefix('src/lib/engine/'),
    additionalCommandIds: ['workspace-runtime-contracts'],
    baselineEvidenceIds: ['workspace-canaries', 'runtime-probes', 'compartment-boundaries'],
  },
  {
    id: 'clipboard-contract',
    label: 'Canonical Clipboard contracts and integration surfaces',
    matchers: [
      ...prefix('src/lib/clipboard/'),
      ...exact(
        'src/AppMain.tsx',
        'src/components/MathEditor.tsx',
        'src/components/OoeDiagnosticsPanel.tsx',
        'src/app/logic/clipboardPipeline.ts',
        'src/app/logic/expressionRouting.ts',
        'src/app/shell/ActiveSurfaceHost.tsx',
        'src/app/shell/DisplayPanel.tsx',
        'src/app/shell/HistoryPage.tsx',
        'src/app/shell/display-panel/DisplayOutcomeShell.tsx',
        'src/app/shell/display-panel/DisplayPreviewSurface.tsx',
        'src-tauri/Cargo.toml',
        'src-tauri/src/lib.rs',
        'src-tauri/capabilities/default.json',
        'tools/clipboard-capability-audit-core.mjs',
        'tools/clipboard-capability-audit.mjs',
        'tools/clipboard-capability-audit.test.mjs',
      ),
    ],
    additionalCommandIds: ['clipboard-contracts', 'app-runtime-contracts', 'display-contracts'],
    baselineEvidenceIds: ['workspace-canaries', 'compartment-boundaries', 'ui-tests', 'file-sizes'],
  },
  {
    id: 'notebook-authoring-publication',
    label: 'Notebook authoring, object manipulation, and publication surfaces',
    matchers: [
      ...prefix(
        'src/app/shell/notebook/',
        'src/lib/notebook/',
        'src/styles/app/notebook-',
        'e2e/notebook-',
      ),
      ...exact(
        'src/app/shell/NotebookPage.tsx',
        'src/app/shell/NotebookPage.ui.test.tsx',
      ),
    ],
    additionalCommandIds: ['notebook-gesture-ratchet'],
    baselineEvidenceIds: ['ui-tests', 'file-sizes'],
  },
  {
    id: 'display-contract',
    label: 'Display outcome and rendering contracts',
    matchers: [
      ...prefix('src/lib/display/', 'src/app/shell/display-panel/'),
      ...exact('src/app/shell/DisplayPanel.tsx'),
    ],
    additionalCommandIds: [
      'display-contracts',
      'printer-migration-ratchet',
    ],
    baselineEvidenceIds: [
      'workspace-canaries',
      'surface-protocol',
      'compartment-boundaries',
      'ui-tests',
    ],
  },
  {
    id: 'canonical-result-contract',
    label: 'Canonical result document and compatibility projections',
    matchers: [
      ...prefix('src/lib/result-contract/'),
      ...exact(
        'src/types/calculator/canonical-result-common.ts',
        'src/types/calculator/canonical-result-current.ts',
        'src/types/calculator/canonical-result-equation.ts',
        'src/types/calculator/canonical-result-integration.ts',
        'src/types/calculator/canonical-result-runtime.ts',
        'src/types/calculator/canonical-result-special.ts',
        'src/types/calculator/canonical-runtime-outcome-types.ts',
        'tools/mathjson-coverage-ratchet.ts',
        'tools/mathjson-coverage-baseline.json',
      ),
    ],
    additionalCommandIds: [
      'workspace-runtime-contracts',
      'feature-probes',
      'result-contracts',
      'mathjson-coverage-ratchet',
      'display-contracts',
      'printer-migration-ratchet',
    ],
    baselineEvidenceIds: [
      'workspace-canaries',
      'surface-protocol',
      'compartment-boundaries',
      'ui-tests',
      'file-sizes',
    ],
  },
  {
    id: 'equation-solve-result-contract',
    label: 'Equation internal solve-result carrier and compatibility boundary',
    matchers: [
      ...prefix('src/lib/equation/solve-result/'),
      ...exact(
        'src/lib/equation/equation-solve-result.ts',
        'src/lib/equation/presentation/finite-roots.ts',
        'src/lib/equation/solution/finite-root-set.ts',
      ),
    ],
    additionalCommandIds: [
      'workspace-runtime-contracts',
      'feature-probes',
      'result-contracts',
    ],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'compartment-boundaries',
      'ui-tests',
      'file-sizes',
    ],
  },
  {
    id: 'app-state-schema',
    label: 'App-state and replay schemas',
    matchers: exact(
      'src/lib/app-state/schemas.ts',
      'src/lib/app-state/history-schema.ts',
      'src/types/calculator/defaults.ts',
      'src/types/calculator/equation-replay-types.ts',
    ),
    additionalCommandIds: ['app-state-contracts', 'app-runtime-contracts'],
    baselineEvidenceIds: ['workspace-canaries', 'surface-protocol', 'ui-tests'],
  },
  {
    id: 'shared-type-contract',
    label: 'Shared calculator type contracts',
    matchers: [
      ...exact('src/types/calculator.ts'),
      ...prefix('src/types/calculator/'),
    ],
    additionalCommandIds: [
      'workspace-runtime-contracts',
      'display-contracts',
      'result-contracts',
      'mathjson-coverage-ratchet',
      'app-state-contracts',
      'printer-migration-ratchet',
      'clipboard-contracts',
    ],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'surface-protocol',
      'compartment-boundaries',
      'ui-tests',
    ],
  },
  {
    id: 'shared-configuration',
    label: 'Shared repository configuration',
    matchers: [
      ...exact(
        'package.json',
        'package-lock.json',
        'eslint.config.js',
        'playwright.config.ts',
        'tsconfig.json',
        'tsconfig.app.json',
        'tsconfig.node.json',
        'vite.config.ts',
        'vitest.config.ts',
        'vitest.canary.config.ts',
        'vitest.integration-heavy.config.ts',
        'vitest.playground.config.ts',
        'vitest.ui.config.ts',
        'src/lib/compartments/manifest.ts',
      ),
      ...prefix('.github/workflows/'),
    ],
    additionalCommandIds: [
      'workspace-runtime-contracts',
      'app-runtime-contracts',
      'display-contracts',
      'result-contracts',
      'app-state-contracts',
      'printer-migration-ratchet',
    ],
    baselineEvidenceIds: [
      'workspace-canaries',
      'runtime-probes',
      'ooe-boundaries',
      'compartment-boundaries',
      'surface-protocol',
      'ui-tests',
      'app-identity',
      'file-sizes',
    ],
  },
];

// G1 STRIP1 (2026-12-04) removed the Calculate, Trigonometry, Geometry, Statistics, Matrix, Vector and Table lanes with
// their workspaces.
export const LANE_REGISTRY = [
  { id: 'graphing', matchers: prefix('src/lib/graphing/', 'src/app/graphing/', 'src/styles/app/graphing-', 'e2e/graphing-') },
  { id: 'equation', matchers: prefix('src/lib/equation/', 'src/lib/modes/equation') },
  { id: 'calculus', matchers: prefix('src/lib/calculus/', 'src/lib/symbolic-engine/') },
  {
    id: 'guide-notebook',
    matchers: [
      ...prefix(
        'src/lib/guide/',
        'src/lib/notebook/',
        'src/app/shell/notebook/',
        'src/styles/app/notebook-',
        'e2e/notebook-',
      ),
      ...exact('src/app/shell/NotebookPage.tsx', 'src/app/shell/NotebookPage.ui.test.tsx'),
    ],
  },
  { id: 'tooling', matchers: prefix('tools/', 'e2e/') },
  { id: 'docs-memory', matchers: prefix('docs/', '.memory/') },
  { id: 'configuration', matchers: prefix('.github/', '.codex/', 'package', 'tsconfig', 'vite', 'vitest', 'playwright', 'eslint') },
];
