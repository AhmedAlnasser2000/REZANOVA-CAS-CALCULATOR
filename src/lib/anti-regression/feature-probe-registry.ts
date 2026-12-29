// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { Settings } from '../../types/calculator';

export type ProbePolicyClass =
  | 'semantic-runtime'
  | 'formatting'
  | 'shell-accessibility'
  | 'persistence-privacy';

export type ExecutableProbeKind = 'native' | 'component' | 'persistence';

export type ExecutableFeatureProbe = {
  kind: ExecutableProbeKind;
  testFile: string;
  testName: string;
};

export const EXECUTABLE_FEATURE_PROBES = {
  'language-setting-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'shows the English language setting and patches languageCode from the chip',
  },
  // The old Equation engine's native probes were retired with it (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B), and the
  // angle-unit, Equation answer-mode, domain, complex-form and auto-switch settings with G1 STRIP1 (2026-12-04).
  'output-style-component': {
    kind: 'component',
    testFile: 'src/app/runtime/useNewEquationRuntime.ui.test.tsx',
    testName: 'starts from the settings style, keeps tabs independent and restores drafts without answers',
  },
  'math-notation-native': {
    kind: 'native',
    testFile: 'src/lib/display/notation/math-notation.test.ts',
    testName: 'keeps canonical latex when latex mode is selected',
  },
  'history-notation-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'chooses how the History page writes mathematics, without asking again',
  },
  // Nothing writes History since OLD-CODE-REMOVAL (2026-12-04) removed the calculator shell, so the setting's probe is
  // its Settings page control until a workspace writes History again.
  'history-enabled-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'patches the History setting from the General and Privacy categories',
  },
  'remember-tabs-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'remembers the open tabs, or not, and forgets the closed ones',
  },
  'check-for-updates-component': {
    kind: 'component',
    testFile: 'src/app/shell/offline/DesktopUpdates.ui.test.tsx',
    testName: 'asks nothing when the switch is off, also when it is turned on later',
  },
  'skipped-update-component': {
    kind: 'component',
    testFile: 'src/app/shell/offline/DesktopUpdates.ui.test.tsx',
    testName: 'Skip this version remembers it, Later only hides the bar',
  },
  'calculator-memory-restore-persistence': {
    kind: 'persistence',
    testFile: 'src/app/runtime/useAppPersistenceRuntime.ui.test.tsx',
    testName: 'restores settings and History from saved calculator memory and drops its old workspace state',
  },
  'calculator-memory-policy-persistence': {
    kind: 'persistence',
    testFile: 'src/lib/app-state/settings.test.ts',
    testName: 'defaults calculator memory settings and clamps interval to at least 20 seconds',
  },
  'calculator-memory-settings-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'configures calculator memory and exposes reset actions',
  },
  'graph-gpu-setting-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'patches Graph GPU rendering from the Graphing category',
  },
  'graph-axes-setting-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'patches the numbers of each graph axis from the Graphing category',
  },
  'graph-horizon-line-setting-component': {
    kind: 'component',
    testFile: 'src/app/graphing/GraphSpaces.ui.test.tsx',
    testName: 'shows a light line at the horizon of every 3D graph for who asks for it',
  },
  'graph-space-setting-component': {
    kind: 'component',
    testFile: 'src/app/graphing/GraphSpaces.ui.test.tsx',
    testName: 'opens a new 3D graph in the space chosen last and remembers a new choice',
  },
  'graph-3d-controls-setting-component': {
    kind: 'component',
    testFile: 'src/app/shell/settings/GraphControlsPanel.ui.test.tsx',
    testName: 'changes what the mouse and the keys do on 3D graphs from the Graphing category',
  },
  'equation-hidden-rules-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'hides and shows Equation warning and hint rules from the Equation category',
  },
  'notebook-settings-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'persists Notebook preferences through the Settings page',
  },
  'surface-scale-contrast-component': {
    kind: 'component',
    testFile: 'src/app/shell/ActiveSurfaceHost.ui.test.tsx',
    testName: 'applies page scale and high contrast to page surfaces',
  },
  'symbolic-notation-native': {
    kind: 'native',
    testFile: 'src/lib/display/notation/symbolic-display.test.ts',
    testName: 'flattens nested roots in root mode and prefers powers in power/auto modes',
  },
  'numeric-precision-native': {
    kind: 'native',
    testFile: 'src/lib/display/notation/numeric-output.test.ts',
    testName: 'formats decimal output with the configured digits',
  },
  'numeric-scientific-native': {
    kind: 'native',
    testFile: 'src/lib/display/notation/numeric-output.test.ts',
    testName: 'formats scientific output in e notation when requested',
  },
  'detailed-facts-component': {
    kind: 'component',
    testFile: 'src/app/shell/SettingsPage.ui.test.tsx',
    testName: 'offers detailed facts as an opt-in display setting',
  },
} as const satisfies Record<string, ExecutableFeatureProbe>;

export type FeatureProbeId = keyof typeof EXECUTABLE_FEATURE_PROBES;

export type ProbePolicy = {
  policyClass: ProbePolicyClass;
  probes: readonly [FeatureProbeId, ...FeatureProbeId[]];
};

export const FEATURE_PROBE_REGISTRY = {
  languageCode: {
    policyClass: 'shell-accessibility',
    probes: ['language-setting-component'],
  },
  outputStyle: {
    policyClass: 'semantic-runtime',
    probes: ['output-style-component'],
  },
  mathNotationDisplay: {
    policyClass: 'formatting',
    probes: ['math-notation-native'],
  },
  historyPageNotationMode: {
    policyClass: 'formatting',
    probes: ['history-notation-component'],
  },
  historyEnabled: {
    policyClass: 'persistence-privacy',
    probes: ['history-enabled-component'],
  },
  rememberTabs: {
    policyClass: 'persistence-privacy',
    probes: ['remember-tabs-component'],
  },
  checkForUpdates: {
    policyClass: 'persistence-privacy',
    probes: ['check-for-updates-component'],
  },
  skippedUpdate: {
    policyClass: 'persistence-privacy',
    probes: ['skipped-update-component'],
  },
  calculatorMemoryEnabled: {
    policyClass: 'persistence-privacy',
    probes: ['calculator-memory-restore-persistence', 'calculator-memory-settings-component'],
  },
  calculatorMemoryAutosaveMode: {
    policyClass: 'persistence-privacy',
    probes: ['calculator-memory-policy-persistence', 'calculator-memory-settings-component'],
  },
  calculatorMemoryAutosaveIntervalSeconds: {
    policyClass: 'persistence-privacy',
    probes: ['calculator-memory-policy-persistence', 'calculator-memory-settings-component'],
  },
  graphGpuRendering: {
    policyClass: 'shell-accessibility',
    probes: ['graph-gpu-setting-component'],
  },
  graph3dControls: {
    policyClass: 'shell-accessibility',
    probes: ['graph-3d-controls-setting-component'],
  },
  graphAxes: {
    policyClass: 'shell-accessibility',
    probes: ['graph-axes-setting-component'],
  },
  graphSpace: {
    policyClass: 'shell-accessibility',
    probes: ['graph-space-setting-component'],
  },
  graphHorizonLine: {
    policyClass: 'shell-accessibility',
    probes: ['graph-horizon-line-setting-component'],
  },
  equationHiddenRules: {
    policyClass: 'shell-accessibility',
    probes: ['equation-hidden-rules-component'],
  },
  notebook: {
    policyClass: 'persistence-privacy',
    probes: ['notebook-settings-component'],
  },
  uiScale: {
    policyClass: 'shell-accessibility',
    probes: ['surface-scale-contrast-component'],
  },
  mathScale: {
    policyClass: 'shell-accessibility',
    probes: ['surface-scale-contrast-component'],
  },
  resultScale: {
    policyClass: 'shell-accessibility',
    probes: ['surface-scale-contrast-component'],
  },
  highContrast: {
    policyClass: 'shell-accessibility',
    probes: ['surface-scale-contrast-component'],
  },
  symbolicDisplayMode: {
    policyClass: 'formatting',
    probes: ['symbolic-notation-native'],
  },
  flattenNestedRootsWhenSafe: {
    policyClass: 'formatting',
    probes: ['symbolic-notation-native'],
  },
  approxDigits: {
    policyClass: 'formatting',
    probes: ['numeric-precision-native'],
  },
  numericNotationMode: {
    policyClass: 'formatting',
    probes: ['numeric-precision-native', 'numeric-scientific-native'],
  },
  scientificNotationStyle: {
    policyClass: 'formatting',
    probes: ['numeric-scientific-native'],
  },
  detailedFactsEnabled: {
    policyClass: 'formatting',
    probes: ['detailed-facts-component'],
  },
} as const satisfies Record<keyof Settings, ProbePolicy>;
