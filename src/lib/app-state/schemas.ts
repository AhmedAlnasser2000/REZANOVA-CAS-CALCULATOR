import { z } from 'zod';
import { normalizeUiScale, UI_SCALE_STEPS, type UiScale } from './ui-scale';
import type {
  CanonicalResultDocument,
  LauncherCategory,
  LauncherLaunchTarget,
  MenuNode,
} from '../../types/calculator';
import {
  DEFAULT_LANGUAGE_CODE,
  resolveLanguageCode,
} from '../language';
import {
  DEFAULT_NOTEBOOK_PREFERENCES,
  NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS,
  NOTEBOOK_GRID_STEP_PT_OPTIONS,
  NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS,
  NOTEBOOK_RETAINED_VERSION_OPTIONS,
  NOTEBOOK_RETENTION_DAYS_OPTIONS,
} from '../notebook/preferences';
import { validateCanonicalResultDocumentVersioned } from '../result-contract/validation-router';
export const variableSubstitutionSnapshotSchema = z.object({
  name: z.string(),
  valueLatex: z.string(),
  numericValue: z.number().finite(),
});

export const modeIdSchema = z.enum([
  'calculate',
  'equation',
  'matrix',
  'vector',
  'table',
  'guide',
  'calculus',
  'trigonometry',
  'statistics',
  'geometry',
  'labs',
]);

export const outputStyleSchema = z.enum(['exact', 'decimal', 'both']);
export const answerDomainSchema = z.enum(['real', 'complex', 'conditional-real', 'unknown-domain']);
export const solutionKindSchema = z.enum([
  'exact-symbolic',
  'approximate-numeric',
  'isolate-formula',
  'inequality-solution-set',
  'condition-fact-only-stop',
]);
export const mathNotationDisplaySchema = z.enum(['rendered', 'plainText', 'latex']);
export const numericNotationModeSchema = z.enum(['decimal', 'scientific', 'auto']);
export const scientificNotationStyleSchema = z.enum(['times10', 'e']);
export const calculatorMemoryAutosaveModeSchema = z.enum(['settled', 'interval']);
export const languageCodeSchema = z.preprocess(
  (value) => resolveLanguageCode(value),
  z.literal(DEFAULT_LANGUAGE_CODE),
);
const notebookBoundedPointSchema = (minimum: number, maximum: number, fallback: number) => z.preprocess(
  (value) =>
    typeof value === 'number'
      ? Math.min(maximum, Math.max(minimum, Math.round(value)))
      : value,
  z.number().int().min(minimum).max(maximum).default(fallback),
);
const notebookPreferencesSchema = z.object({
  authoring: z.object({
    advancedArrangeVisible: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.advancedArrangeVisible),
    defaultFloatingAnchor: z.enum(['paragraph', 'page']).default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.defaultFloatingAnchor),
    defaultObjectPlacement: z.enum(['flow', 'floating']).default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.defaultObjectPlacement),
    defaultObjectWidthPt: notebookBoundedPointSchema(72, 720, DEFAULT_NOTEBOOK_PREFERENCES.authoring.defaultObjectWidthPt),
    defaultReference: z.enum(['margins', 'page']).default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.defaultReference),
    defaultWrap: z.enum(['square', 'top-and-bottom', 'in-front', 'behind']).default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.defaultWrap),
    gridStepPt: z.union(NOTEBOOK_GRID_STEP_PT_OPTIONS.map((value) => z.literal(value)) as [
      z.ZodLiteral<6>,
      z.ZodLiteral<12>,
      z.ZodLiteral<18>,
      z.ZodLiteral<24>,
    ]).default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.gridStepPt),
    showAnchors: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.showAnchors),
    showBoundaries: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.showBoundaries),
    showCoordinates: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.showCoordinates),
    showGrid: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.showGrid),
    showGuides: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.authoring.showGuides),
    textDistancePt: notebookBoundedPointSchema(0, 72, DEFAULT_NOTEBOOK_PREFERENCES.authoring.textDistancePt),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.authoring),
  export: z.object({
    defaultScope: z.enum(['document', 'sections']).default(DEFAULT_NOTEBOOK_PREFERENCES.export.defaultScope),
    rememberChoices: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.export.rememberChoices),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.export),
  images: z.object({
    defaultAlignment: z.enum(['left', 'center', 'right']).default(DEFAULT_NOTEBOOK_PREFERENCES.images.defaultAlignment),
    defaultWidthPt: notebookBoundedPointSchema(72, 720, DEFAULT_NOTEBOOK_PREFERENCES.images.defaultWidthPt),
    numberCaptionsByDefault: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.images.numberCaptionsByDefault),
    warningMode: z.enum(['confirm', 'notify']).default(DEFAULT_NOTEBOOK_PREFERENCES.images.warningMode),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.images),
  interface: z.object({
    contextualTabs: z.enum(['automatic', 'manual']).default(DEFAULT_NOTEBOOK_PREFERENCES.interface.contextualTabs),
    initialInspectorMode: z.enum(['auto', 'manual', 'pinned', 'collapsed']).default(DEFAULT_NOTEBOOK_PREFERENCES.interface.initialInspectorMode),
    initialObjectsLayersState: z.enum(['outline', 'objects']).default(DEFAULT_NOTEBOOK_PREFERENCES.interface.initialObjectsLayersState),
    initialOutlineState: z.enum(['open', 'collapsed']).default(DEFAULT_NOTEBOOK_PREFERENCES.interface.initialOutlineState),
    statusBarDetail: z.enum(['standard', 'coordinates']).default(DEFAULT_NOTEBOOK_PREFERENCES.interface.statusBarDetail),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.interface),
  largeDocuments: z.object({
    openBehavior: z.enum(['ask', 'draft']).default(DEFAULT_NOTEBOOK_PREFERENCES.largeDocuments.openBehavior),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.largeDocuments),
  newDocuments: z.object({
    defaultViewMode: z.enum(['print', 'draft']).default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments.defaultViewMode),
    differentFirstPage: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments.differentFirstPage),
    margins: z.enum(['normal', 'narrow', 'moderate', 'wide']).default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments.margins),
    orientation: z.enum(['portrait', 'landscape']).default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments.orientation),
    pageNumbering: z.boolean().default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments.pageNumbering),
    paper: z.enum(['a4', 'letter', 'legal']).default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments.paper),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.newDocuments),
  savingHistory: z.object({
    autosaveSeconds: z.union(NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS.map((value) => z.literal(value)) as [
      z.ZodLiteral<0.5>,
      z.ZodLiteral<0.75>,
      z.ZodLiteral<1.5>,
      z.ZodLiteral<3>,
    ]).default(DEFAULT_NOTEBOOK_PREFERENCES.savingHistory.autosaveSeconds),
    periodicVersionMinutes: z.union(NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS.map((value) => z.literal(value)) as [
      z.ZodLiteral<5>,
      z.ZodLiteral<10>,
      z.ZodLiteral<15>,
      z.ZodLiteral<30>,
    ]).default(DEFAULT_NOTEBOOK_PREFERENCES.savingHistory.periodicVersionMinutes),
    retainedVersions: z.union(NOTEBOOK_RETAINED_VERSION_OPTIONS.map((value) => z.literal(value)) as [
      z.ZodLiteral<25>,
      z.ZodLiteral<50>,
      z.ZodLiteral<100>,
    ]).default(DEFAULT_NOTEBOOK_PREFERENCES.savingHistory.retainedVersions),
    retentionDays: z.union(NOTEBOOK_RETENTION_DAYS_OPTIONS.map((value) => z.literal(value)) as [
      z.ZodLiteral<7>,
      z.ZodLiteral<30>,
      z.ZodLiteral<90>,
    ]).default(DEFAULT_NOTEBOOK_PREFERENCES.savingHistory.retentionDays),
  }).default(DEFAULT_NOTEBOOK_PREFERENCES.savingHistory),
}).default(DEFAULT_NOTEBOOK_PREFERENCES);

export const settingsSchema = z.object({
  languageCode: languageCodeSchema.default(DEFAULT_LANGUAGE_CODE),
  outputStyle: outputStyleSchema,
  mathNotationDisplay: mathNotationDisplaySchema.default('rendered'),
  historyInspectorNotationMode: mathNotationDisplaySchema.default('rendered'),
  historyPageNotationMode: mathNotationDisplaySchema.default('latex'),
  historyEnabled: z.boolean(),
  calculatorMemoryEnabled: z.boolean().default(true),
  calculatorMemoryAutosaveMode: calculatorMemoryAutosaveModeSchema.default('settled'),
  calculatorMemoryAutosaveIntervalSeconds: z.preprocess(
    (value) =>
      typeof value === 'number'
        ? Math.max(20, Math.trunc(value))
        : value,
    z.number().int().default(20),
  ),
  // Old saves used 100/115/130/145; each maps to the nearest current step.
  uiScale: z.preprocess((value) => (value === undefined ? value : normalizeUiScale(value)),
    z.union(UI_SCALE_STEPS.map((step) => z.literal(step)) as unknown as [z.ZodLiteral<UiScale>, z.ZodLiteral<UiScale>, ...z.ZodLiteral<UiScale>[]]).default(100)),
  mathScale: z.union([z.literal(100), z.literal(115), z.literal(130), z.literal(145)]).default(100),
  resultScale: z.union([z.literal(100), z.literal(115), z.literal(130), z.literal(145)]).default(100),
  highContrast: z.boolean().default(false),
  symbolicDisplayMode: z.enum(['roots', 'powers', 'auto']).default('auto'),
  flattenNestedRootsWhenSafe: z.boolean().default(true),
  approxDigits: z.preprocess(
    (value) =>
      typeof value === 'number'
        ? Math.min(20, Math.max(0, Math.trunc(value)))
        : value,
    z.number().int().default(6),
  ),
  numericNotationMode: numericNotationModeSchema.default('decimal'),
  scientificNotationStyle: scientificNotationStyleSchema.default('times10'),
  detailedFactsEnabled: z.boolean().default(false),
  graphGpuRendering: z.enum(['auto', 'off']).default('auto'),
  notebook: notebookPreferencesSchema,
});

export const menuNodeSchema: z.ZodType<MenuNode> = z.lazy(() =>
  z.object({
    id: z.string(),
    label: z.string(),
    hotkey: z.string().optional(),
    children: z.array(menuNodeSchema).optional(),
  }),
);

const calculateScreenSchema = z.enum(['standard', 'calculusHome', 'derivative', 'derivativePoint', 'integral', 'limit']);
const calculusScreenSchema = z.enum([
  'home',
  'derivativesHome',
  'derivative',
  'derivativePoint',
  'implicitDerivative',
  'integralsHome',
  'indefiniteIntegral',
  'definiteIntegral',
  'improperIntegral',
  'limitsHome',
  'limit',
  'finiteLimit',
  'infiniteLimit',
  'seriesHome',
  'maclaurin',
  'taylor',
  'laplace',
  'partialsHome',
  'partialDerivative',
  'odeHome',
  'odeFirstOrder',
  'odeSecondOrder',
  'odeNumericIvp',
]);
const trigScreenSchema = z.enum([
  'home',
  'functions',
  'identitiesHome',
  'identitySimplify',
  'identityConvert',
  'equationsHome',
  'equationSolve',
  'trianglesHome',
  'rightTriangle',
  'sineRule',
  'cosineRule',
  'angleConvert',
  'periodPhase',
  'specialAngles',
]);
const statisticsScreenSchema = z.enum([
  'home',
  'dataEntry',
  'descriptive',
  'frequency',
  'probabilityHome',
  'inferenceHome',
  'binomial',
  'normal',
  'poisson',
  'meanInference',
  'regression',
  'correlation',
]);
const geometryScreenSchema = z.enum([
  'home',
  'shapes2dHome',
  'shapes3dHome',
  'triangleHome',
  'circleHome',
  'coordinateHome',
  'triangleArea',
  'triangleHeron',
  'rectangle',
  'square',
  'circle',
  'arcSector',
  'cube',
  'cuboid',
  'cylinder',
  'cone',
  'sphere',
  'distance',
  'midpoint',
  'slope',
  'lineEquation',
]);
const equationScreenSchema = z.enum([
  'home',
  'symbolic',
  'polynomialMenu',
  'quadratic',
  'cubic',
  'quartic',
  'simultaneousMenu',
  'linear2',
  'linear3',
  'polynomialSystem2',
]);
export const storedVariableValueSchema = z.object({
  name: z.string(),
  valueLatex: z.string(),
  numericValue: z.number().finite(),
  updatedAt: z.string().optional(),
});

const SEED_GREEK_VARIABLES = new Set(['alpha', 'beta', 'gamma', 'delta', 'theta', 'lambda', 'mu']);

/** A saved Calculus seed's variable: one Latin letter or a Greek name (old Calculus's rule, kept for saved History). */
const derivativeVariableSchema = z.string().transform((value, ctx) => {
  const trimmed = value.trim();
  const cleaned = trimmed.startsWith('\\') ? trimmed.slice(1) : trimmed;
  if (/^[A-Za-z]$/u.test(cleaned)) {
    return cleaned;
  }
  if (SEED_GREEK_VARIABLES.has(cleaned.toLowerCase())) {
    return cleaned.toLowerCase();
  }
  ctx.addIssue({ code: z.ZodIssueCode.custom, message: 'Use one symbol such as x, t, or theta.' });
  return z.NEVER;
});
const calculusSeedSchema = z.object({
  requestLatex: z.string().optional(),
  bodyLatex: z.string().optional(),
  point: z.string().optional(),
  lower: z.string().optional(),
  upper: z.string().optional(),
  lowerKind: z.enum(['finite', 'negInfinity']).optional(),
  upperKind: z.enum(['finite', 'posInfinity']).optional(),
  target: z.string().optional(),
  direction: z.enum(['two-sided', 'left', 'right']).optional(),
  targetKind: z.enum(['posInfinity', 'negInfinity']).optional(),
  kind: z.enum(['maclaurin', 'taylor']).optional(),
  center: z.string().optional(),
  order: z.number().optional(),
  variable: derivativeVariableSchema.optional(),
  independentVariable: derivativeVariableSchema.optional(),
  dependentVariable: derivativeVariableSchema.optional(),
  relationLatex: z.string().optional(),
  operatorLatex: z.string().optional(),
  lhsLatex: z.string().optional(),
  rhsLatex: z.string().optional(),
  classification: z.enum(['separable', 'linear', 'exact']).optional(),
  a2: z.string().optional(),
  a1: z.string().optional(),
  a0: z.string().optional(),
  forcingLatex: z.string().optional(),
  x0: z.string().optional(),
  y0: z.string().optional(),
  xEnd: z.string().optional(),
  step: z.string().optional(),
  method: z.enum(['rk4', 'rk45']).optional(),
});

export const launcherLaunchTargetSchema: z.ZodType<LauncherLaunchTarget> = z.union([
  z.object({ mode: z.literal('calculate'), calculateScreen: calculateScreenSchema.optional() }),
  z.object({ mode: z.literal('equation'), equationScreen: equationScreenSchema.optional() }),
  z.object({ mode: z.literal('matrix') }),
  z.object({ mode: z.literal('vector') }),
  z.object({ mode: z.literal('table') }),
  z.object({ mode: z.literal('calculus'), calculusScreen: calculusScreenSchema.optional() }),
  z.object({ mode: z.literal('trigonometry'), trigScreen: trigScreenSchema.optional() }),
  z.object({ mode: z.literal('statistics'), statisticsScreen: statisticsScreenSchema.optional() }),
  z.object({ mode: z.literal('geometry'), geometryScreen: geometryScreenSchema.optional() }),
  z.object({ mode: z.literal('labs') }),
]);

export const launcherCategorySchema: z.ZodType<LauncherCategory> = z.object({
  id: z.enum(['core', 'linear', 'calculus', 'shapeMath', 'data', 'labs']),
  label: z.string(),
  description: z.string(),
  hotkey: z.string(),
  entries: z.array(z.object({
    id: z.enum([
      'calculate',
      'equation',
      'matrix',
      'vector',
      'table',
      'trigonometry',
      'statistics',
      'geometry',
      'labs',
    ]),
    label: z.string(),
    description: z.string(),
    hotkey: z.string(),
    launch: launcherLaunchTargetSchema,
  })),
});

export const historyEntrySchema = z.object({
  id: z.string(),
  mode: modeIdSchema,
  inputLatex: z.string(),
  calculusScreen: calculusScreenSchema.optional(),
  calculusSeed: calculusSeedSchema.optional(),
  historyLaunchOrder: z.number().finite().optional(),
  runtimeElapsedMs: z.number().int().nonnegative().optional(),
  replaySnapshot: z.object({
    version: z.literal(1),
    ansLatex: z.string(),
    outputStyle: outputStyleSchema,
    mathNotationDisplay: mathNotationDisplaySchema,
    historyInspectorNotationMode: mathNotationDisplaySchema,
    historyPageNotationMode: mathNotationDisplaySchema,
    symbolicDisplayMode: z.enum(['roots', 'powers', 'auto']),
    flattenNestedRootsWhenSafe: z.boolean(),
    approxDigits: z.number().int().min(0).max(20),
    numericNotationMode: numericNotationModeSchema,
    scientificNotationStyle: scientificNotationStyleSchema,
    detailedFactsEnabled: z.boolean(),
  }).optional(),
  resultDocument: z.custom<CanonicalResultDocument>((value) => {
    const validation = validateCanonicalResultDocumentVersioned(value);
    return validation.ok && validation.validated.value.outcomeKind === 'success';
  }, 'Expected a valid supported success canonical result'),
  resultStorageMode: z.literal('canonical-only-fallback').optional(),
  timestamp: z.string(),
}).passthrough().superRefine((entry, context) => {
  if (entry.resultDocument.version !== 1 && entry.resultStorageMode) {
    context.addIssue({
      code: z.ZodIssueCode.custom,
      path: ['resultStorageMode'],
      message: 'Canonical-only History fallback is limited to V1 documents.',
    });
  }
  for (const field of [
    'resolvedInputLatex',
    'resultLatex',
    'exactSupplementLatex',
    'approxText',
    'detailSections',
    'systemReadback',
    'answerDomain',
    'solutionKind',
    'variableSubstitutions',
    'resultDocumentOmissionReason',
  ] as const) {
    if (Object.prototype.hasOwnProperty.call(entry, field)) {
      context.addIssue({
        code: z.ZodIssueCode.custom,
        path: [field],
        message: `History result field ${field} has been removed.`,
      });
    }
  }
});

export function hasValidHistoryResultDocument(entry: unknown) {
  if (entry === null || typeof entry !== 'object') return false;
  const document = (entry as Record<string, unknown>).resultDocument;
  const validation = validateCanonicalResultDocumentVersioned(document);
  return validation.ok && validation.validated.value.outcomeKind === 'success';
}

export const appBootstrapSchema = z.object({
  currentMode: modeIdSchema,
  settings: settingsSchema,
  modeTree: z.array(menuNodeSchema),
  historyCount: z.number(),
  variableMemory: z.array(storedVariableValueSchema).default([]),
  version: z.string(),
});

export const modeStateSchema = z.object({
  activeMode: modeIdSchema,
  menu: z.array(menuNodeSchema),
});

export const calculatorMemorySnapshotSchema = z.object({
  version: z.literal(1),
  savedAt: z.string(),
  currentMode: modeIdSchema,
  previousNonGuideMode: modeIdSchema.exclude(['guide']).optional(),
  settings: settingsSchema,
  history: z.array(historyEntrySchema).default([]),
  variableMemory: z.array(storedVariableValueSchema).default([]),
  ansLatex: z.string().default('0'),
  displayOutcome: z.unknown().nullable().optional(),
  session: z.record(z.string(), z.unknown()).default({}),
});
