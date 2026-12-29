// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// zod's `new Function` probe is off wherever these schemas load (TRUSTED-TYPES1 spec §4.1).
import '../security/zod-jitless';
import { z } from 'zod';
import { normalizeUiScale, UI_SCALE_STEPS, type UiScale } from './ui-scale';
import type {
  CanonicalResultDocument,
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
import { sanitizeHiddenRules } from '../input-language/rules';
import { sanitizeGraphThreeControls, type GraphThreeControlsSetting } from '../graphing/three-controls/setting';
import { sanitizeGraphSpace } from '../graphing/spaces';
import type { GraphSpaceV1 } from '../graphing/contracts/types';
import { sanitizeAxisUnits, type AxisUnits } from '../graphing/axes/units';
import { validateCanonicalResultDocument } from '../result-contract/current';

export const modeIdSchema = z.enum([
  'calculate',
  'equation',
  'matrix',
  'vector',
  'table',
  'guide',
  'trigonometry',
  'statistics',
  'geometry',
  'labs',
]);

const outputStyleSchema = z.enum(['exact', 'decimal', 'both']);
const mathNotationDisplaySchema = z.enum(['rendered', 'plainText', 'latex']);
const numericNotationModeSchema = z.enum(['decimal', 'scientific', 'auto']);
const scientificNotationStyleSchema = z.enum(['times10', 'e']);
const calculatorMemoryAutosaveModeSchema = z.enum(['settled', 'interval']);
const languageCodeSchema = z.preprocess(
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
  historyPageNotationMode: mathNotationDisplaySchema.default('rendered'),
  historyEnabled: z.boolean(),
  rememberTabs: z.boolean().default(true),
  checkForUpdates: z.boolean().default(true), skippedUpdate: z.string().default(''),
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
  // Damaged or unknown parts are left out one by one; the rest of the person's controls stay (GRAPH-TRUTH1 T2).
  graph3dControls: z.preprocess(sanitizeGraphThreeControls, z.custom<GraphThreeControlsSetting>()),
  graphAxes: z.preprocess(sanitizeAxisUnits, z.custom<AxisUnits>()),
  graphSpace: z.preprocess(sanitizeGraphSpace, z.custom<GraphSpaceV1>()),
  graphHorizonLine: z.boolean().default(false),
  // Only the warning and hint rules a user may hide, each once (W0B-1 WIRING1 part 1b); anything else is dropped.
  equationHiddenRules: z.preprocess((value) => (Array.isArray(value) ? sanitizeHiddenRules(value) : []), z.array(z.string())),
  notebook: notebookPreferencesSchema,
});

const storedVariableValueSchema = z.object({
  name: z.string(),
  valueLatex: z.string(),
  numericValue: z.number().finite(),
  updatedAt: z.string().optional(),
});

export const historyEntrySchema = z.object({
  id: z.string(),
  mode: modeIdSchema,
  inputLatex: z.string(),
  historyLaunchOrder: z.number().finite().optional(),
  runtimeElapsedMs: z.number().int().nonnegative().optional(),
  replaySnapshot: z.object({
    version: z.literal(1),
    ansLatex: z.string(),
    outputStyle: outputStyleSchema,
    mathNotationDisplay: mathNotationDisplaySchema,
    historyPageNotationMode: mathNotationDisplaySchema,
    symbolicDisplayMode: z.enum(['roots', 'powers', 'auto']),
    flattenNestedRootsWhenSafe: z.boolean(),
    approxDigits: z.number().int().min(0).max(20),
    numericNotationMode: numericNotationModeSchema,
    scientificNotationStyle: scientificNotationStyleSchema,
    detailedFactsEnabled: z.boolean(),
  }).optional(),
  // Only the current result format (schema 7) is read; V1–V6 rows were retired (CANONICAL-RESULT-RETIREMENT1).
  resultDocument: z.custom<CanonicalResultDocument>((value) => {
    const validation = validateCanonicalResultDocument(value);
    return validation.ok && validation.validated.value.outcomeKind === 'success';
  }, 'Expected a valid current success canonical result'),
  timestamp: z.string(),
}).passthrough().superRefine((entry, context) => {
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
    'resultStorageMode',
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
  const validation = validateCanonicalResultDocument(document);
  return validation.ok && validation.validated.value.outcomeKind === 'success';
}

/** What the app reads at start. The calculator shell's mode, mode tree and variables left it with OLD-CODE-REMOVAL. */
export const appBootstrapSchema = z.object({
  settings: settingsSchema,
  historyCount: z.number(),
  version: z.string(),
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
