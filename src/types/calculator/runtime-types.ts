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
import type { CanonicalResultDocument } from './canonical-result-v4-types';
import {
  DEFAULT_LANGUAGE_CODE,
  type LanguageCode,
} from '../../lib/language';
import {
  DEFAULT_NOTEBOOK_PREFERENCES,
  type NotebookPreferences,
} from '../../lib/notebook/preferences';

export * from './mode-types';
export * from './execution-types';
export * from './runtime-profile-types';
export * from './runtime-policy-types';
export * from './abs-types';
export * from './display-types';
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

/** Guide's domains: Algebra, which holds New Equation's article, is the only one left (OLD-CODE-REMOVAL). */
export type GuideDomainId = 'algebra';

export type GuideRoute =
  | { screen: 'home' }
  | { screen: 'domain'; domainId: GuideDomainId }
  | { screen: 'article'; articleId: string }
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
  id: string;
  title: string;
  explanation: string;
  steps: string[];
  expected: string;
  copyLatex?: string;
};

export type GuideArticle = {
  id: GuideArticleId;
  domainId: GuideDomainId;
  title: string;
  summary: string;
  whatItIs: string[];
  whatItMeans?: string[];
  howToUse: string[];
  concepts: string[];
  whereToFindIt: string[];
  symbols: GuideSymbolId[];
  examples: GuideExample[];
  pitfalls: string[];
  exactVsNumeric?: string[];
  relatedArticleIds?: GuideArticleId[];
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

export type MenuNode = {
  id: string;
  label: string;
  hotkey?: string;
  children?: MenuNode[];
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
export type NumericIvpState = {
  bodyLatex: string;
  x0: string;
  y0: string;
  xEnd: string;
  step: string;
  method: 'rk4' | 'rk45';
};
export type NumericOdeMethod = NumericIvpState['method'];
export type NumericOdePoint = {
  x: number;
  y: number;
};
export type NumericOdeRequest = {
  expression: string;
  x0: number;
  y0: number;
  xEnd: number;
  step: number;
  method: NumericOdeMethod;
};
export type NumericOdeResponse = {
  finalX: number;
  finalY: number;
  samples: NumericOdePoint[];
  warnings: string[];
  error?: string;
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
  resultStorageMode?: 'canonical-only-fallback';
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
  notebook: NotebookPreferences;
};

export type SettingsPatch = Partial<Settings>;

export type AppBootstrap = {
  currentMode: ModeId;
  settings: Settings;
  modeTree: MenuNode[];
  historyCount: number;
  variableMemory: StoredVariableValue[];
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

export type ModeState = {
  activeMode: ModeId;
  menu: MenuNode[];
};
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
  mathNotationDisplay: 'rendered', historyPageNotationMode: 'latex',
  historyEnabled: true,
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
  notebook: DEFAULT_NOTEBOOK_PREFERENCES,
};

export const DEFAULT_MODE_TREE: MenuNode[] = [
  {
    id: 'calculate',
    label: 'Calculate',
    hotkey: 'Ctrl+1',
    children: [
      { id: 'simplify', label: 'Simplify', hotkey: 'F1' },
      { id: 'factor', label: 'Factor', hotkey: 'F2' },
      { id: 'expand', label: 'Expand', hotkey: 'F3' },
      { id: 'algebra', label: 'Algebra', hotkey: 'F4' },
      { id: 'clear', label: 'Clear', hotkey: 'F5' },
      { id: 'history', label: 'History', hotkey: 'F6' },
    ],
  },
  {
    id: 'equation',
    label: 'Equation',
    hotkey: 'Ctrl+2',
    children: [
      { id: 'solve', label: 'Solve', hotkey: 'F1' },
      { id: 'symbolic', label: 'Symbolic', hotkey: 'F2' },
      { id: 'linear2', label: '2x2', hotkey: 'F3' },
      { id: 'linear3', label: '3x3', hotkey: 'F4' },
      { id: 'clear', label: 'Clear', hotkey: 'F5' },
      { id: 'history', label: 'History', hotkey: 'F6' },
    ],
  },
  {
    id: 'matrix',
    label: 'Matrix',
    hotkey: 'Ctrl+3',
    children: [
      { id: 'add', label: 'A+B', hotkey: 'F1' },
      { id: 'subtract', label: 'A-B', hotkey: 'F2' },
      { id: 'multiply', label: 'A�B', hotkey: 'F3' },
      { id: 'detA', label: 'det(A)', hotkey: 'F4' },
      { id: 'inverseA', label: 'A?�', hotkey: 'F5' },
      { id: 'transposeA', label: 'A?', hotkey: 'F6' },
    ],
  },
  {
    id: 'vector',
    label: 'Vector',
    hotkey: 'Ctrl+4',
    children: [
      { id: 'dot', label: 'u.v', hotkey: 'F1' },
      { id: 'cross', label: 'u x v', hotkey: 'F2' },
      { id: 'normA', label: 'norm(u)', hotkey: 'F3' },
      { id: 'angle', label: 'angle(u,v)', hotkey: 'F4' },
      { id: 'add', label: 'u+v', hotkey: 'F5' },
      { id: 'subtract', label: 'u-v', hotkey: 'F6' },
    ],
  },
  {
    id: 'table',
    label: 'Table',
    hotkey: 'Ctrl+5',
    children: [
      { id: 'build', label: 'Build', hotkey: 'F1' },
      { id: 'toggleSecondary', label: 'g(x)', hotkey: 'F2' },
      { id: 'clear', label: 'Clear', hotkey: 'F3' },
      { id: 'history', label: 'History', hotkey: 'F4' },
    ],
  },
  {
    id: 'guide',
    label: 'Guide',
    hotkey: 'Ctrl+6',
    children: [
      { id: 'open', label: 'Open', hotkey: 'F1' },
      { id: 'search', label: 'Search', hotkey: 'F2' },
      { id: 'symbols', label: 'Symbols', hotkey: 'F3' },
      { id: 'modes', label: 'Modes', hotkey: 'F4' },
      { id: 'back', label: 'Back', hotkey: 'F5' },
      { id: 'exit', label: 'Exit', hotkey: 'F6' },
    ],
  },
  {
    id: 'calculus',
    label: 'Calculus',
    hotkey: 'Ctrl+8',
    children: [
      { id: 'open', label: 'Open', hotkey: 'F1' },
      { id: 'guide', label: 'Guide', hotkey: 'F2' },
      { id: 'back', label: 'Back', hotkey: 'F5' },
      { id: 'exit', label: 'Exit', hotkey: 'F6' },
    ],
  },
  {
    id: 'trigonometry',
    label: 'Trigonometry',
    hotkey: 'Ctrl+9',
    children: [
      { id: 'open', label: 'Open', hotkey: 'F1' },
      { id: 'guide', label: 'Guide', hotkey: 'F2' },
      { id: 'back', label: 'Back', hotkey: 'F5' },
      { id: 'exit', label: 'Exit', hotkey: 'F6' },
    ],
  },
  {
    id: 'statistics',
    label: 'Statistics',
    hotkey: 'Ctrl+Shift+1',
    children: [
      { id: 'open', label: 'Open', hotkey: 'F1' },
      { id: 'guide', label: 'Guide', hotkey: 'F2' },
      { id: 'back', label: 'Back', hotkey: 'F5' },
      { id: 'exit', label: 'Exit', hotkey: 'F6' },
    ],
  },
  {
    id: 'geometry',
    label: 'Geometry',
    hotkey: 'Ctrl+Shift+2',
    children: [
      { id: 'open', label: 'Open', hotkey: 'F1' },
      { id: 'guide', label: 'Guide', hotkey: 'F2' },
      { id: 'back', label: 'Back', hotkey: 'F5' },
      { id: 'exit', label: 'Exit', hotkey: 'F6' },
    ],
  },
  {
    id: 'labs',
    label: 'Labs',
    hotkey: 'Dev flag',
    children: [
      { id: 'open', label: 'Open', hotkey: 'F1' },
      { id: 'back', label: 'Back', hotkey: 'F5' },
      { id: 'exit', label: 'Exit', hotkey: 'F6' },
    ],
  },
];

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
