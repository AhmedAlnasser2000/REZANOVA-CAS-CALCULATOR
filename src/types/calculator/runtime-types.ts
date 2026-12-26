// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  EquationScreen,
  LauncherCategoryId,
  LauncherLeafId,
  MathNotationDisplay,
  ModeId,
  NumericNotationMode,
  OutputStyle,
  ScientificNotationStyle,
} from './mode-types';
import type { HistoryReplaySnapshotV1 } from './history-replay-types';
import type { CanonicalResultDocument } from './canonical-result-current';
import {
  DEFAULT_LANGUAGE_CODE,
  type LanguageCode,
} from '../../lib/language';
import {
  DEFAULT_NOTEBOOK_PREFERENCES,
  type NotebookPreferences,
} from '../../lib/notebook/preferences';
import { DEFAULT_GRAPH_THREE_CONTROLS, type GraphThreeControlsSetting } from '../../lib/graphing/three-controls/setting';
import { PLAIN_AXES, type AxisUnits } from '../../lib/graphing/axes/units';
import type { GraphSpaceV1 } from '../../lib/graphing/contracts/types';
import { FIRST_GRAPH_SPACE } from '../../lib/graphing/spaces';

export * from './mode-types';
export * from './execution-types';
export * from './runtime-profile-types';
export * from './runtime-policy-types';
export * from './math-payload-types';
export * from './solver-types';
export type {
  EquationSystemCell,
  EquationReplaySeed,
  EquationReplayTarget,
} from './equation-replay-types';
export type CapabilityId =
  | 'keyboard-foundation'
  | 'algebra-core'
  | 'discrete-core'
  | 'calculus-core'
  | 'linear-algebra-core'
  | 'trigonometry-core'
  | 'statistics-core'
  | 'geometry-core';
export type SupportLevel = 'hidden' | 'insert' | 'numeric' | 'symbolic';

export type KeyboardContext = {
  mode: ModeId;
  equationScreen?: EquationScreen;
  enabledCapabilities: CapabilityId[];
};

export type KeyboardAction =
  | { kind: 'insert-latex'; latex: string }
  | { kind: 'insert-template'; latex: string }
  | { kind: 'execute-command'; command: string }
  | { kind: 'open-page'; pageId: string };

export type KeyboardKeySpec = {
  id: string;
  label: string;
  action: KeyboardAction;
  capability: CapabilityId;
  supportLevel: SupportLevel;
  pageId: string;
  modeVisibility?: ModeId[];
  equationVisibility?: EquationScreen[];
  variants?: KeyboardKeySpec[];
  duplicateGroup?: string;
  lessonRef?: string;
};

export type KeyboardPageSpec = {
  id: string;
  label: string;
  capability: CapabilityId;
  rows: KeyboardKeySpec[][];
  modeVisibility?: ModeId[];
  equationVisibility?: EquationScreen[];
};

export type LessonSpec = {
  id: string;
  milestone: string;
  title: string;
  concepts: string[];
  examples: {
    title: string;
    steps: string[];
    expected: string;
  }[];
  pitfalls: string[];
};

export type GuideDomainId = 'algebra' | 'start' | 'input' | 'graphs' | 'integrals' | 'notebook' | 'app' | 'help' | 'functions' | 'logic' | 'geometry' | 'calculus';

export type GuideRoute =
  | { screen: 'home' }
  | { screen: 'domain'; domainId: GuideDomainId }
  | { screen: 'article'; articleId: string; section?: string }
  | { screen: 'symbolLookup'; query: string }
  | { screen: 'search'; query: string };

export type GuideRouteMeta = {
  title: string;
  breadcrumb: string[];
  description: string;
  focusTarget: 'menu' | 'search' | 'article';
};

export type GuideArticleId = string;
export type GuideSymbolId = string;

export type GuideExample = {
  target:
    | { kind: 'equation'; rows: string[];
        declarations?: ({ keyword: 'var' | 'param'; main: string; where?: string }
          | { keyword: 'constant'; main: string; meaning: string }
          | { keyword: 'let'; main: string })[];
        unknowns?: string[]; domain?: 'real' | 'complex' }
    | { kind: 'integration'; source: string }
    | { kind: 'graph'; rows: string[]; view?: 'real' | 'complex' | 'both'; dimension?: '2d' | '3d'; viewport?: { xMin: number; xMax: number; yMin: number; yMax: number } };
  id: string;
  title: string;
  explanation: string;
  steps: string[];
  expected: string;
  /** The status an Equation answer must reach; "Verified exactly" when left out. */
  status?: 'tested';
  /** What the workspace must show: answer fragments for Equation and Integration (an error's title when it refuses), each row's item kind for Graphing. */
  shows: readonly string[];
};

export type GuideArticle = {
  id: GuideArticleId;
  domainId: GuideDomainId;
  title: string;
  summary: string;
  sections: { id: string; title: string; paragraphs: string[]; keywords?: string[]; messages?: string[];
    depth?: 'Why it works' | 'Go deeper'; formula?: string; diagram?: 'axis' | 'interval' | 'slope' | 'distance' | 'axis-balls' }[];
  examples: GuideExample[];
  relatedArticleIds: GuideArticleId[];
};

export type GuideSymbolRef = {
  id: GuideSymbolId;
  label: string;
  latex: string;
  keyboardPageId?: string;
  supportLevel: 'insert' | 'numeric' | 'symbolic';
  meaning: string;
  articleIds: GuideArticleId[];
  active: boolean;
};

export type GuideDomain = {
  id: GuideDomainId;
  title: string;
  summary: string;
  articleIds: GuideArticleId[];
};

export type GuideHomeEntryId =
  | GuideDomainId
  | 'symbolLookup';

export type GuideHomeEntry = {
  id: GuideHomeEntryId;
  hotkey: string;
  title: string;
  description: string;
};

export type GuideSearchResult =
  | {
      kind: 'domain';
      id: GuideDomainId;
      title: string;
      description: string;
      route: GuideRoute;
    }
  | {
      kind: 'article';
      domainId: GuideDomainId;
      id: GuideArticleId;
      title: string;
      description: string;
      route: GuideRoute;
    }
  | {
      kind: 'symbol';
      id: GuideSymbolId;
      title: string;
      description: string;
      route: GuideRoute;
      symbolId: GuideSymbolId;
    };


export type LauncherAppEntry = {
  id: LauncherLeafId;
  label: string;
  description: string;
  hotkey: string;
};

export type LauncherCategory = {
  id: LauncherCategoryId;
  label: string;
  description: string;
  hotkey: string;
  entries: LauncherAppEntry[];
};

export type StoredVariableValue = {
  name: string;
  valueLatex: string;
  numericValue: number;
  updatedAt?: string;
};
export type HistoryEntry = {
  id: string;
  mode: ModeId;
  inputLatex: string;
  historyLaunchOrder?: number;
  runtimeElapsedMs?: number;
  replaySnapshot?: HistoryReplaySnapshotV1;
  resultDocument: CanonicalResultDocument;
  timestamp: string;
};

export type PendingHistoryTicket = {
  id: string;
  mode: ModeId;
  inputLatex: string;
  inputRevisionId?: string;
  capabilityId?: string;
  workspaceInstanceId?: string;
  workspaceInstanceLabel?: string;
  workspaceInstanceRevision?: number;
  historyLaunchOrder: number;
  startedAtMs: number;
  status?: 'running' | 'stopping';
  timestamp: string;
};

export type Settings = {
  languageCode: LanguageCode;
  outputStyle: OutputStyle;
  mathNotationDisplay: MathNotationDisplay; historyPageNotationMode: MathNotationDisplay;
  historyEnabled: boolean;
  /** Whether the open tabs and the last closed ones are kept on this device for the next start (APP-FRAME1). */
  rememberTabs: boolean;
  /** Whether the desktop app asks for a newer version when it starts, and the version the user skipped (RELEASE4). */
  checkForUpdates: boolean; skippedUpdate: string;
  calculatorMemoryEnabled: boolean;
  calculatorMemoryAutosaveMode: 'settled' | 'interval';
  calculatorMemoryAutosaveIntervalSeconds: number;
  /** Desktop native zoom step (see `src/lib/app-state/ui-scale.ts`); the browser's own zoom on the web. */
  uiScale: 80 | 90 | 100 | 110 | 125 | 150 | 175 | 200;
  mathScale: 100 | 115 | 130 | 145;
  resultScale: 100 | 115 | 130 | 145;
  highContrast: boolean;
  symbolicDisplayMode: 'roots' | 'powers' | 'auto';
  flattenNestedRootsWhenSafe: boolean;
  approxDigits: number;
  numericNotationMode: NumericNotationMode;
  scientificNotationStyle: ScientificNotationStyle;
  detailedFactsEnabled: boolean;
  graphGpuRendering: 'auto' | 'off';
  /** What the mouse, the trackpad and the keys do on 3D graphs (GRAPH-TRUTH1 T2). */
  graph3dControls: GraphThreeControlsSetting;
  /** Plain numbers or multiples of π on the x and the y axis of 2D graphs (GRAPH-TRUTH1 T3). */
  graphAxes: AxisUnits;
  /** The space of a 3D graph the person chose last, which the next new one opens in (APP-FRAME1 F3b). */
  graphSpace: GraphSpaceV1;
  graphHorizonLine: boolean;
  /** Warning and hint rules of the Equation input language the user hid (W0B-1 WIRING1 part 1b); errors never. */
  equationHiddenRules: string[];
  notebook: NotebookPreferences;
};

export type SettingsPatch = Partial<Settings>;

export type AppBootstrap = {
  settings: Settings;
  historyCount: number;
  version: string;
};

export type CalculatorMemorySnapshotV1 = {
  version: 1;
  savedAt: string;
  currentMode: ModeId;
  previousNonGuideMode?: Exclude<ModeId, 'guide'>;
  settings: Settings;
  history: HistoryEntry[];
  variableMemory: StoredVariableValue[];
  ansLatex: string;
  displayOutcome?: unknown;
  session: Record<string, unknown>;
};

export type CalculatorMemorySnapshot = CalculatorMemorySnapshotV1;

export type TableRow = {
  x: string;
  primary: string;
  secondary?: string;
};

export type TableResponse = {
  headers: string[];
  rows: TableRow[];
  warnings: string[];
  error?: string;
};

export const DEFAULT_SETTINGS: Settings = {
  languageCode: DEFAULT_LANGUAGE_CODE,
  outputStyle: 'both',
  mathNotationDisplay: 'rendered', historyPageNotationMode: 'rendered',
  historyEnabled: true,
  rememberTabs: true,
  checkForUpdates: true, skippedUpdate: '',
  calculatorMemoryEnabled: true,
  calculatorMemoryAutosaveMode: 'settled',
  calculatorMemoryAutosaveIntervalSeconds: 20,
  uiScale: 100,
  mathScale: 100,
  resultScale: 100,
  highContrast: false,
  symbolicDisplayMode: 'auto',
  flattenNestedRootsWhenSafe: true,
  approxDigits: 6,
  numericNotationMode: 'decimal',
  scientificNotationStyle: 'times10',
  detailedFactsEnabled: false,
  graphGpuRendering: 'auto',
  graph3dControls: DEFAULT_GRAPH_THREE_CONTROLS,
  graphAxes: PLAIN_AXES,
  graphSpace: FIRST_GRAPH_SPACE,
  graphHorizonLine: false,
  equationHiddenRules: [],
  notebook: DEFAULT_NOTEBOOK_PREFERENCES,
};


export const DEFAULT_LAUNCHER_CATEGORIES: LauncherCategory[] = [
  {
    id: 'core',
    label: 'Core',
    description: 'Core calculator, equation, and table workflows',
    hotkey: '1',
    entries: [
      {
        id: 'calculate',
        label: 'Calculate',
        description: 'Exact and numeric textbook calculations',
        hotkey: '1',
      },
      {
        // The New Equation page, named Equation since the old Equation workspace was retired (stage 17).
        id: 'new-equation',
        label: 'Equation',
        description: 'Verified exact equations, inequalities and systems, one relation per row',
        hotkey: '2',
      },
      {
        id: 'table',
        label: 'Table',
        description: 'Function tables over a range',
        hotkey: '3',
      },
    ],
  },
  {
    id: 'linear',
    label: 'Linear',
    description: 'Matrix and vector workflows',
    hotkey: '2',
    entries: [
      {
        id: 'matrix',
        label: 'Matrix',
        description: 'Matrix operations and transforms',
        hotkey: '1',
      },
      {
        id: 'vector',
        label: 'Vector',
        description: 'Vector operations and angles',
        hotkey: '2',
      },
    ],
  },
  {
    id: 'calculus',
    label: 'Calculus',
    description: 'Guided calculus workflows',
    hotkey: '3',
    entries: [
      {id: 'new-integration', label: 'New Integration', description: 'Verified exact rational integration with editable integral notation', hotkey: '1'},
    ],
  },
  {
    id: 'shapeMath',
    label: 'Shape Math',
    description: 'Trig and geometry workflows',
    hotkey: '4',
    entries: [
      {
        id: 'trigonometry',
        label: 'Trigonometry',
        description: 'Identities, triangles, angle conversion, and unit-circle reference',
        hotkey: '1',
      },
      {
        id: 'geometry',
        label: 'Geometry',
        description: 'Formula-first shapes, circles, triangles, and coordinate tools',
        hotkey: '2',
      },
    ],
  },
  {
    id: 'data',
    label: 'Data',
    description: 'Dataset and probability workflows',
    hotkey: '5',
    entries: [
      {
        id: 'statistics',
        label: 'Statistics',
        description: 'Dataset entry, descriptive statistics, probability, inference, and regression basics',
        hotkey: '1',
      },
    ],
  },
];
