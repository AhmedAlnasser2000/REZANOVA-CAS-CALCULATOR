// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { z } from 'zod';
import {
  MATH_JSON_MAX_BYTES,
  MATH_JSON_MAX_DEPTH,
  MATH_JSON_MAX_NODES,
  validateSerializableMathJson,
} from '../../display/printer/math-json';
import {
  inspectJsonCompatibleStructuredValue,
  type StructuredValueInspectionFailure,
} from '../../result-contract/structured-value';
import type { SerializableMathJson } from '../../../types/calculator/math-payload-types';
import type {
  GraphConditionIR,
  GraphDocumentV1,
  GraphDocumentV2,
  GraphDocumentV3,
  GraphDocumentV4,
  GraphExpressionIR,
  GraphItemPresentation,
  GraphItemPresentationV1,
  GraphItemPresentationV2,
  GraphParameterSpec,
  GraphPiecewiseSpecV1,
  GraphRelationIR,
  GraphRenderPolicy,
  GraphRendererCapabilities,
  GraphRevisionSetV2,
  GraphSampleRequestV5,
  GraphSampleRequestV6,
  GraphSourceV1,
  GraphStopReason,
  GraphSurfaceStateV1,
  GraphSurfaceStateV2,
  GraphSurfaceStateV3,
  GraphSurfaceStateV4,
  GraphSurfaceStateV5,
  GraphSurfaceStateV6,
  GraphViewportV1,
  SampledSceneSnapshotV2,
} from './types';
import { GRAPH_ANALYSIS_FEATURES, GRAPH_COMPLEX_LOCUS_MAX_CLAUSES } from './types';

export const GRAPH_DOCUMENT_MAX_ITEMS = 100;
export const GRAPH_POINT_SET_MAX_POINTS = 2_000;
export const GRAPH_PIECEWISE_MAX_BRANCHES = 32;
export const GRAPH_CONDITION_MAX_CLAUSES = 64;
export const GRAPH_CONDITION_MAX_DEPTH = 16;
export const GRAPH_FREE_SYMBOL_MAX_COUNT = 64;
export const GRAPH_NOTE_MAX_CHARACTERS = 16_384;

const idSchema = z.string().trim().min(1).max(160);
const revisionSchema = z.number().int().nonnegative().max(Number.MAX_SAFE_INTEGER);
const finiteSchema = z.number().finite();
const expressionSchema = z.custom<GraphExpressionIR>((value) => {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const record = value as Record<string, unknown>;
  if (Reflect.ownKeys(record).some((key) => key !== 'mathJson' && key !== 'freeSymbols')) {
    return false;
  }
  const symbols = record.freeSymbols;
  return Array.isArray(symbols)
    && symbols.length <= GRAPH_FREE_SYMBOL_MAX_COUNT
    && new Set(symbols).size === symbols.length
    && symbols.every((symbol) => typeof symbol === 'string' && symbol.length > 0 && symbol.length <= 80)
    && validateSerializableMathJson(record.mathJson, {
      maxNodes: MATH_JSON_MAX_NODES,
      maxDepth: MATH_JSON_MAX_DEPTH,
      maxBytes: MATH_JSON_MAX_BYTES,
    }).ok;
}, 'bounded standard MathJSON expression');

const comparatorSchema = z.enum(['<', '<=', '=', '>=', '>']);
const inequalityComparatorSchema = z.enum(['<', '<=', '>=', '>']);

const conditionSchema: z.ZodType<GraphConditionIR> = z.lazy(() => z.discriminatedUnion('kind', [
  z.strictObject({
    kind: z.literal('comparison'),
    left: expressionSchema,
    operator: comparatorSchema,
    right: expressionSchema,
  }),
  z.strictObject({
    kind: z.literal('chain'),
    operands: z.array(expressionSchema).min(2).max(GRAPH_CONDITION_MAX_CLAUSES + 1),
    operators: z.array(inequalityComparatorSchema).min(1).max(GRAPH_CONDITION_MAX_CLAUSES),
  }).refine((value) => value.operators.length === value.operands.length - 1, {
    message: 'Condition chain operator count must be one less than operand count.',
  }),
  z.strictObject({
    kind: z.literal('and'),
    clauses: z.array(conditionSchema).min(1).max(GRAPH_CONDITION_MAX_CLAUSES),
  }),
  z.strictObject({
    kind: z.literal('or'),
    clauses: z.array(conditionSchema).min(1).max(GRAPH_CONDITION_MAX_CLAUSES),
  }),
  z.strictObject({ kind: z.literal('not-equal'), left: expressionSchema, right: expressionSchema }),
  z.strictObject({
    kind: z.literal('interval-membership'),
    value: expressionSchema,
    minimum: expressionSchema.optional(),
    maximum: expressionSchema.optional(),
    minimumInclusive: z.boolean(),
    maximumInclusive: z.boolean(),
  }).refine((value) => value.minimum !== undefined || value.maximum !== undefined, {
    message: 'Interval membership needs at least one bound.',
  }),
  z.strictObject({ kind: z.literal('constant'), value: z.boolean() }),
]));

const relationSchema: z.ZodType<GraphRelationIR> = z.discriminatedUnion('kind', [
  z.strictObject({
    kind: z.literal('explicit-y'),
    rhs: expressionSchema,
    origin: z.enum(['authored-relation', 'bare-expression']),
    complexValues: z.literal(true).optional(),
  }),
  z.strictObject({ kind: z.literal('explicit-x'), rhs: expressionSchema }),
  z.strictObject({
    kind: z.literal('implicit-equality'),
    left: expressionSchema,
    right: expressionSchema,
  }),
  z.strictObject({
    kind: z.literal('inequality'),
    left: expressionSchema,
    operator: inequalityComparatorSchema,
    right: expressionSchema,
  }),
  z.strictObject({
    kind: z.literal('chained-inequality'),
    operands: z.array(expressionSchema).min(2).max(GRAPH_CONDITION_MAX_CLAUSES + 1),
    operators: z.array(inequalityComparatorSchema).min(1).max(GRAPH_CONDITION_MAX_CLAUSES),
  }).refine((value) => value.operators.length === value.operands.length - 1, {
    message: 'Relation chain operator count must be one less than operand count.',
  }),
  z.strictObject({
    kind: z.literal('polar-radius'),
    radius: expressionSchema,
    angleSymbol: z.literal('theta'),
    domain: conditionSchema.optional(),
  }),
  z.strictObject({
    kind: z.literal('parametric-curve'),
    parameterSymbol: idSchema,
    x: expressionSchema,
    y: expressionSchema,
    domain: conditionSchema.optional(),
  }),
  z.strictObject({
    kind: z.literal('real-surface'),
    z: expressionSchema,
    bounds: z.strictObject({
      xMin: finiteSchema,
      xMax: finiteSchema,
      yMin: finiteSchema,
      yMax: finiteSchema,
    }).refine((value) => value.xMin < value.xMax && value.yMin < value.yMax, {
      message: 'Surface bounds minimums must be less than maximums.',
    }).optional(),
  }),
  z.strictObject({
    kind: z.literal('complex-mapping'),
    inputSymbol: z.literal('z'),
    outputSymbol: z.enum(['w', 'f']),
    expression: expressionSchema,
    authoredForm: z.enum(['function', 'output-relation', 'bare-expression']),
  }),
  z.strictObject({
    kind: z.literal('complex-trajectory'),
    parameterSymbol: idSchema,
    value: expressionSchema,
    domain: conditionSchema.optional(),
  }),
  z.strictObject({
    kind: z.literal('complex-locus'),
    clauses: z.array(z.strictObject({ left: expressionSchema, operator: comparatorSchema, right: expressionSchema }))
      .min(1).max(GRAPH_COMPLEX_LOCUS_MAX_CLAUSES),
  }),
  z.strictObject({
    kind: z.literal('complex-roots'),
    left: expressionSchema,
    right: expressionSchema,
  }),
]);

const sourceSchema: z.ZodType<GraphSourceV1> = z.strictObject({
  sourceKind: z.literal('mathlive-latex'),
  sourceLatex: z.string().max(32_000),
  sourceRevision: revisionSchema,
});

const stopReasonSchema: z.ZodType<GraphStopReason> = z.strictObject({
  code: z.enum([
    'ambiguous-bare-expression', 'unsupported-relation', 'unsupported-operator',
    'expression-budget-exceeded', 'unsafe-expression', 'invalid-condition',
    'condition-budget-exceeded', 'invalid-parameter', 'cyclic-parameter',
    'coordinate-parameter-conflict', 'sampling-budget-exceeded', 'sampling-cancelled',
    'region-topology-inconclusive', 'analysis-unsupported', 'analysis-inconclusive',
    'complex-interpretation-unsupported', 'renderer-capability-unavailable',
    'export-budget-exceeded',
  ]),
  path: z.string().max(500).optional(),
  detailCode: z.string().max(160).optional(),
});

const presentationV1Schema: z.ZodType<GraphItemPresentationV1> = z.strictObject({
  version: z.literal(1),
  colorToken: idSchema,
  stroke: z.enum(['solid', 'dashed']),
  strokeWidth: z.enum(['thin', 'normal', 'strong']),
  fillOpacity: finiteSchema.min(0).max(1),
  label: z.enum(['auto', 'always', 'never']),
});

const presentationV2Schema: z.ZodType<GraphItemPresentationV2> = z.strictObject({
  version: z.literal(2),
  color: z.discriminatedUnion('kind', [
    z.strictObject({ kind: z.literal('token'), token: idSchema }),
    z.strictObject({ kind: z.literal('custom'), value: z.string().regex(/^#[0-9a-fA-F]{6}$/u) }),
  ]),
  stroke: z.enum(['solid', 'dashed', 'dotted']),
  strokeWidth: z.enum(['thin', 'normal', 'strong']),
  strokeOpacity: finiteSchema.min(0.15).max(1),
  regionOpacity: finiteSchema.min(0).max(0.8),
  halo: z.enum(['none', 'soft']),
  markers: z.enum(['semantic', 'none']),
  label: z.enum(['auto', 'always', 'never']),
  asymptotes: z.enum(['auto', 'always', 'off']).optional(),
});

const presentationSchema: z.ZodType<GraphItemPresentation> = z.union([
  presentationV1Schema,
  presentationV2Schema,
]);

const parameterCommonShape = {
  parameterId: idSchema,
  symbol: idSchema,
  origin: z.enum(['authored-definition', 'slider-created']),
  source: sourceSchema.optional(),
  value: finiteSchema,
  minimum: finiteSchema,
  maximum: finiteSchema,
  animation: z.strictObject({
    enabled: z.boolean(),
    direction: z.enum(['forward', 'reverse', 'alternate']),
    periodMs: finiteSchema.positive().max(3_600_000),
  }).optional(),
};

// Version 1 always has a step; version 2 (GRAPH-MOTION1) may leave it out: a continuous slider.
const parameterSchema: z.ZodType<GraphParameterSpec> = z.union([
  z.strictObject({ version: z.literal(1), ...parameterCommonShape, step: finiteSchema.positive() }),
  z.strictObject({
    version: z.literal(2), ...parameterCommonShape, step: finiteSchema.positive().optional(),
    play: z.strictObject({
      mode: z.enum(['back-and-forth', 'repeat', 'once', 'indefinitely']),
      speed: finiteSchema.positive().max(1000),
    }).optional(),
  }),
]).refine((value) => value.minimum <= value.maximum, {
  message: 'Parameter minimum must not exceed maximum.',
}).refine((value) => value.value >= value.minimum && value.value <= value.maximum, {
  message: 'Parameter value must lie within its bounds.',
}).refine((value) => value.origin !== 'authored-definition' || value.source !== undefined, {
  message: 'Authored parameters require source provenance.',
});

const piecewiseSchema: z.ZodType<GraphPiecewiseSpecV1> = z.strictObject({
  version: z.literal(1),
  branches: z.array(z.strictObject({
    branchId: idSchema,
    relation: relationSchema,
    condition: conditionSchema,
  })).min(1).max(GRAPH_PIECEWISE_MAX_BRANCHES),
  otherwise: relationSchema.optional(),
}).refine((value) => new Set(value.branches.map((branch) => branch.branchId)).size === value.branches.length, {
  message: 'Piecewise branch IDs must be unique.',
});

const pointSchema = z.strictObject({
  x: z.custom<SerializableMathJson>((value) => validateSerializableMathJson(value).ok),
  y: z.custom<SerializableMathJson>((value) => validateSerializableMathJson(value).ok),
});

const itemSchema = z.discriminatedUnion('kind', [
  z.strictObject({
    version: z.literal(1), kind: z.literal('relation'), itemId: idSchema,
    source: sourceSchema, relation: relationSchema, visible: z.boolean(),
    presentation: presentationSchema,
  }),
  z.strictObject({
    version: z.literal(1), kind: z.literal('invalid-relation-draft'), itemId: idSchema,
    source: sourceSchema, parseStop: stopReasonSchema, visible: z.boolean(),
    presentation: presentationSchema,
  }),
  z.strictObject({
    version: z.literal(1), kind: z.literal('piecewise'), itemId: idSchema,
    source: sourceSchema, piecewise: piecewiseSchema, visible: z.boolean(),
    presentation: presentationSchema,
    branchPresentation: z.record(idSchema, presentationV2Schema).optional(),
  }),
  z.strictObject({
    version: z.literal(1), kind: z.literal('parameter'), itemId: idSchema,
    parameter: parameterSchema, visible: z.boolean(),
  }),
  z.strictObject({
    version: z.literal(1), kind: z.literal('point-set'), itemId: idSchema,
    source: sourceSchema, points: z.array(pointSchema).max(GRAPH_POINT_SET_MAX_POINTS),
    visible: z.boolean(), presentation: presentationSchema,
  }),
]);

const noteSchema = z.strictObject({
  version: z.literal(1), kind: z.literal('note'), itemId: idSchema,
  text: z.string().max(GRAPH_NOTE_MAX_CHARACTERS),
});

const legacyItemSchema = itemSchema.refine((item) => (
  item.kind !== 'relation' || item.relation.kind !== 'real-surface'
), { message: 'Real surfaces require Graph document V3.' });
const itemV2Schema = z.union([legacyItemSchema, noteSchema]);
const itemV3RelationSchema = itemSchema.refine((item) => (
  item.kind !== 'relation' || !['complex-mapping', 'complex-trajectory', 'complex-locus', 'complex-roots'].includes(item.relation.kind)
), { message: 'Complex mappings require Graph document V4.' });
const itemV3Schema = z.union([itemV3RelationSchema, noteSchema]);
const itemV4Schema = z.union([itemSchema, noteSchema]);

const samplingItemSchema = z.discriminatedUnion('kind', [
  z.strictObject({
    version: z.literal(1), kind: z.literal('relation'), itemId: idSchema,
    source: sourceSchema, relation: relationSchema, visible: z.boolean(),
  }),
  z.strictObject({
    version: z.literal(1), kind: z.literal('piecewise'), itemId: idSchema,
    source: sourceSchema, piecewise: piecewiseSchema, visible: z.boolean(),
  }),
  z.strictObject({
    version: z.literal(1), kind: z.literal('point-set'), itemId: idSchema,
    source: sourceSchema, points: z.array(pointSchema).max(GRAPH_POINT_SET_MAX_POINTS),
    visible: z.boolean(),
  }),
]);
const samplingItemV4Schema = samplingItemSchema.refine((item) => (
  item.kind !== 'relation' || item.relation.kind !== 'real-surface'
), { message: 'Real surfaces require Graph sample request V5.' });
const samplingItemV5Schema = samplingItemSchema.refine((item) => (
  item.kind !== 'relation' || !['complex-mapping', 'complex-trajectory', 'complex-locus', 'complex-roots'].includes(item.relation.kind)
), { message: 'Complex mappings require Graph sample request V6.' });

const viewportSchema: z.ZodType<GraphViewportV1> = z.strictObject({
  coordinateSystem: z.enum(['cartesian', 'polar', 'argand']),
  xMin: finiteSchema,
  xMax: finiteSchema,
  yMin: finiteSchema,
  yMax: finiteSchema,
}).refine((value) => value.xMin < value.xMax && value.yMin < value.yMax, {
  message: 'Viewport minimums must be less than maximums.',
});

const gridPolicySchema = z.strictObject({
  kind: z.enum(['cartesian', 'polar', 'none']),
  major: z.boolean(), minor: z.boolean(), axisNumbers: z.boolean(),
  angleLabels: z.boolean(), unitCircle: z.boolean(),
});

const revisionsSchema: z.ZodType<GraphRevisionSetV2> = z.strictObject({
  mathematics: revisionSchema,
  viewport: revisionSchema,
  parameter: revisionSchema,
});

const sampleRequestRevisionsSchema = z.strictObject({
  scene: revisionSchema,
  mathematics: revisionSchema,
  viewport: revisionSchema,
  parameter: revisionSchema,
});

const documentV1Schema = z.strictObject({
  version: z.literal(1),
  documentId: idSchema,
  title: z.string().trim().min(1).max(240),
  documentRevision: revisionSchema,
  items: z.array(legacyItemSchema).max(GRAPH_DOCUMENT_MAX_ITEMS),
}).refine((value) => new Set(value.items.map((item) => item.itemId)).size === value.items.length, {
  message: 'Graph item IDs must be unique.',
}) as z.ZodType<GraphDocumentV1>;

const documentSchema = z.strictObject({
  version: z.literal(2),
  documentId: idSchema,
  title: z.string().trim().min(1).max(240),
  contentRevision: revisionSchema,
  mathematicsRevision: revisionSchema,
  items: z.array(itemV2Schema).max(GRAPH_DOCUMENT_MAX_ITEMS),
}).refine((value) => new Set(value.items.map((item) => item.itemId)).size === value.items.length, {
  message: 'Graph item IDs must be unique.',
}) as z.ZodType<GraphDocumentV2>;

const documentV3Schema = z.strictObject({
  version: z.literal(3),
  documentId: idSchema,
  title: z.string().trim().min(1).max(240),
  contentRevision: revisionSchema,
  mathematicsRevision: revisionSchema,
  items: z.array(itemV3Schema).max(GRAPH_DOCUMENT_MAX_ITEMS),
}).refine((value) => new Set(value.items.map((item) => item.itemId)).size === value.items.length, {
  message: 'Graph item IDs must be unique.',
}) as z.ZodType<GraphDocumentV3>;

const authoredAssumptionSchema = z.strictObject({
  version: z.literal(1), assumptionId: idSchema,
  sourceLatex: z.string().trim().min(1).max(8_192), sourceRevision: revisionSchema,
  factKind: z.enum(['domain-exclusion', 'domain-constraint', 'branch-principal-range', 'complex-domain-note']),
});
const documentV4Schema = z.strictObject({
  version: z.literal(4), documentId: idSchema, title: z.string().trim().min(1).max(240),
  contentRevision: revisionSchema, mathematicsRevision: revisionSchema,
  items: z.array(itemV4Schema).max(GRAPH_DOCUMENT_MAX_ITEMS),
  assumptions: z.array(authoredAssumptionSchema).max(64),
}).refine((value) => new Set(value.items.map((item) => item.itemId)).size === value.items.length, {
  message: 'Graph item IDs must be unique.',
}).refine((value) => new Set(value.assumptions.map((fact) => fact.assumptionId)).size === value.assumptions.length, {
  message: 'Graph assumption IDs must be unique.',
}) as z.ZodType<GraphDocumentV4>;

const surfaceV1Schema: z.ZodType<GraphSurfaceStateV1> = z.strictObject({
  version: z.literal(1),
  viewport: viewportSchema,
  viewportRevision: revisionSchema,
  parameterRevision: revisionSchema,
  viewPolicy: z.discriminatedUnion('mode', [
    z.strictObject({ mode: z.literal('real') }),
    z.strictObject({
      mode: z.literal('complex'),
      interpretation: z.literal('real-parameterized-argand-trajectory'),
    }),
    z.strictObject({
      mode: z.literal('both'),
      interpretation: z.literal('real-parameterized-argand-trajectory'),
      layout: z.literal('synchronized-split'),
    }),
  ]),
  grid: gridPolicySchema,
  expressionRailCollapsed: z.boolean(),
  analyzeOpen: z.boolean(),
  selectedItemId: idSchema.nullable(),
  presentationMode: z.boolean(),
});

const surfaceV2Schema = z.strictObject({
  version: z.literal(2),
  viewport: viewportSchema,
  viewportRevision: revisionSchema,
  parameterRevision: revisionSchema,
  viewPolicy: z.discriminatedUnion('mode', [
    z.strictObject({ mode: z.literal('real') }),
    z.strictObject({
      mode: z.literal('complex'),
      interpretation: z.literal('real-parameterized-argand-trajectory'),
    }),
    z.strictObject({
      mode: z.literal('both'),
      interpretation: z.literal('real-parameterized-argand-trajectory'),
      layout: z.literal('synchronized-split'),
    }),
  ]),
  grid: gridPolicySchema,
  expressionRailCollapsed: z.boolean(),
  analyzeOpen: z.boolean(),
  selectedItemId: idSchema.nullable(),
  presentationMode: z.boolean(),
  appearance: z.strictObject({
    theme: z.enum(['technical', 'paper', 'aurora', 'luminous']),
    colorVisionMode: z.enum(['standard', 'color-vision-friendly']),
  }),
}) satisfies z.ZodType<GraphSurfaceStateV2>;

const vector3Schema = z.strictObject({ x: finiteSchema, y: finiteSchema, z: finiteSchema });
const cameraSchema = z.strictObject({
  version: z.literal(1),
  projection: z.enum(['perspective', 'orthographic']),
  orientation: z.enum(['free', 'top', 'front', 'right', 'isometric']),
  position: vector3Schema,
  target: vector3Schema,
  up: vector3Schema,
  perspectiveFovDegrees: finiteSchema.min(15).max(90),
  orthographicScale: finiteSchema.positive().max(1_000_000),
});
const paneViewSchema = z.strictObject({
  version: z.literal(1),
  dimension: z.enum(['2d', '3d']),
  camera3d: cameraSchema,
  verticalExaggeration: finiteSchema.positive().max(100),
  wireframe: z.boolean(),
  flythroughEnabled: z.boolean(),
});
const surfaceV3ObjectSchema = surfaceV2Schema.extend({
  version: z.literal(3),
  panes: z.strictObject({ real: paneViewSchema, complex: paneViewSchema }),
});
const surfaceV3Schema = surfaceV3ObjectSchema as z.ZodType<GraphSurfaceStateV3>;
const featureSchema = z.enum(GRAPH_ANALYSIS_FEATURES);
const featureValueSchema = z.discriminatedUnion('kind', [
  z.strictObject({ kind: z.literal('exact'), value: z.strictObject({
    canonicalLatex: z.string().trim().min(1).max(16_384),
    mathJson: z.unknown().refine((value) => validateSerializableMathJson(value).ok, 'standard MathJSON'),
  }) }),
  z.strictObject({ kind: z.literal('approximate'), value: finiteSchema, errorBound: finiteSchema.nonnegative().optional() }),
]);
const surfaceSchema: z.ZodType<GraphSurfaceStateV4> = surfaceV3ObjectSchema.extend({
  version: z.literal(4),
  analyze: z.strictObject({
    width: finiteSchema.min(300).max(560),
    activeTab: z.enum(['features', 'evidence', 'style']),
    pinnedAnnotations: z.array(z.strictObject({
      version: z.literal(1), annotationId: idSchema, feature: featureSchema,
      level: z.enum(['exact-proved', 'numeric-validated']),
      itemIds: z.array(idSchema).min(1).max(GRAPH_DOCUMENT_MAX_ITEMS),
      coordinates: z.strictObject({ x: featureValueSchema.optional(), y: featureValueSchema.optional() }),
    })).max(100),
  }),
}) as z.ZodType<GraphSurfaceStateV4>;

const surfaceV5ObjectSchema = surfaceV3ObjectSchema.extend({
  version: z.literal(5),
  analyze: z.strictObject({
    width: finiteSchema.min(300).max(560),
    activeTab: z.enum(['features', 'evidence', 'style']),
    pinnedAnnotations: z.array(z.strictObject({
      version: z.literal(2), annotationId: idSchema, feature: featureSchema,
      level: z.enum(['exact-proved', 'numeric-validated']),
      itemIds: z.array(idSchema).min(1).max(GRAPH_DOCUMENT_MAX_ITEMS),
      coordinates: z.strictObject({
        x: featureValueSchema.optional(), y: featureValueSchema.optional(), z: featureValueSchema.optional(),
      }),
    })).max(100),
  }),
});
const surfaceV5Schema = surfaceV5ObjectSchema as z.ZodType<GraphSurfaceStateV5>;

/** Bounds of the dragged expression-list width (GRAPHING-UI1). */
export const GRAPH_RAIL_MIN_WIDTH = 240;
export const GRAPH_RAIL_MAX_WIDTH = 900;

const complexViewPolicySchema = z.discriminatedUnion('mode', [
  z.strictObject({ mode: z.literal('real') }),
  z.strictObject({ mode: z.literal('complex'), interpretation: z.literal('complex-mapping') }),
  z.strictObject({ mode: z.literal('both'), interpretation: z.literal('complex-mapping'), layout: z.literal('synchronized-split') }),
]);
const surfaceV6Schema: z.ZodType<GraphSurfaceStateV6> = surfaceV5ObjectSchema.extend({
  version: z.literal(6),
  viewPolicy: complexViewPolicySchema,
  complex: z.strictObject({
    displayMode: z.enum(['domain-coloring', 'components']),
    searchRegion: z.strictObject({ reMin: finiteSchema, reMax: finiteSchema, imMin: finiteSchema, imMax: finiteSchema })
      .refine((value) => value.reMin < value.reMax && value.imMin < value.imMax).nullable(),
  }),
  layout: z.strictObject({
    railWidth: finiteSchema.min(GRAPH_RAIL_MIN_WIDTH).max(GRAPH_RAIL_MAX_WIDTH).optional(),
    bothSplit: finiteSchema.min(0.25).max(0.75).optional(),
    bothStackSplit: finiteSchema.min(0.25).max(0.75).optional(),
  }).optional(),
}) as z.ZodType<GraphSurfaceStateV6>;

const rendererCapabilitiesSchema: z.ZodType<GraphRendererCapabilities> = z.strictObject({
  rendererId: z.enum(['headless', 'svg', 'three-webgl', 'gpu-field-webgl']),
  interactive: z.boolean(), hitTesting: z.boolean(), regionFill: z.boolean(),
  polarGrid: z.boolean(), contextRecovery: z.boolean(),
  maximumVertices: z.number().int().positive().max(10_000_000),
});

const renderPolicySchema: z.ZodType<GraphRenderPolicy> = z.strictObject({
  quality: z.enum(['interactive-preview', 'settled', 'export']),
  reducedMotion: z.boolean(),
  maximumVertices: z.number().int().positive().max(10_000_000),
  maximumLabels: z.number().int().nonnegative().max(10_000),
  pixelRatioCap: finiteSchema.positive().max(8),
});

const sampleRequestSchema = z.strictObject({
  version: z.literal(4), requestId: idSchema, workspaceInstanceId: idSchema,
  documentId: idSchema, revisions: sampleRequestRevisionsSchema,
  items: z.array(samplingItemV4Schema).max(GRAPH_DOCUMENT_MAX_ITEMS),
  parameterEnvironment: z.record(idSchema, finiteSchema),
  viewport: viewportSchema,
  cssSize: z.strictObject({
    width: z.number().int().positive().max(16_384),
    height: z.number().int().positive().max(16_384),
  }),
  overlays: z.strictObject({ unitCircle: z.boolean() }),
  quality: z.enum(['preview', 'settled', 'polish']),
  priority: z.strictObject({
    activeItemId: idSchema.optional(),
    dependentItemIds: z.array(idSchema).max(GRAPH_DOCUMENT_MAX_ITEMS),
  }),
  movement: z.strictObject({
    panVelocityX: finiteSchema,
    panVelocityY: finiteSchema,
    zoomRatio: finiteSchema.positive().max(100),
  }),
});

const sampleRequestV5Schema = sampleRequestSchema.extend({
  version: z.literal(5),
  items: z.array(samplingItemV5Schema).max(GRAPH_DOCUMENT_MAX_ITEMS),
}) as unknown as z.ZodType<GraphSampleRequestV5>;
const sampleRequestV6Schema = sampleRequestSchema.extend({
  version: z.literal(6),
  items: z.array(samplingItemSchema).max(GRAPH_DOCUMENT_MAX_ITEMS),
}) as unknown as z.ZodType<GraphSampleRequestV6>;

export type GraphContractValidationFailure = {
  reason: 'structure' | 'condition-depth' | 'condition-clause-limit';
  message: string;
  path?: string;
};

export type GraphContractValidationResult<T> =
  | { ok: true; validated: { value: T; nodeCount: number; depth: number; byteLength: number } }
  | { ok: false; failure: GraphContractValidationFailure | StructuredValueInspectionFailure };

function conditionMetrics(condition: GraphConditionIR): { depth: number; clauses: number } {
  if (condition.kind !== 'and' && condition.kind !== 'or') return { depth: 1, clauses: 1 };
  const children = condition.clauses.map(conditionMetrics);
  return {
    depth: 1 + Math.max(0, ...children.map((child) => child.depth)),
    clauses: children.reduce((sum, child) => sum + child.clauses, 0),
  };
}

function collectConditions(value: unknown, output: GraphConditionIR[] = []): GraphConditionIR[] {
  if (!value || typeof value !== 'object') return output;
  if ('kind' in value && ['comparison', 'chain', 'and', 'or', 'not-equal', 'interval-membership', 'constant'].includes(String(value.kind))) {
    output.push(value as GraphConditionIR);
  }
  for (const child of Object.values(value)) {
    if (Array.isArray(child)) child.forEach((entry) => collectConditions(entry, output));
    else collectConditions(child, output);
  }
  return output;
}

function validateJsonContract<T>(
  input: unknown,
  label: string,
  schema: z.ZodType<T>,
  limits: { maxNodes: number; maxDepth: number; maxBytes: number },
): GraphContractValidationResult<T> {
  const inspection = inspectJsonCompatibleStructuredValue(input, { label, ...limits });
  if (!inspection.ok) return { ok: false, failure: inspection.failure };
  const parsed = schema.safeParse(input);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    return {
      ok: false,
      failure: {
        reason: 'structure',
        message: issue?.message ?? `${label} is invalid.`,
        ...(issue?.path.length ? { path: `$.${issue.path.join('.')}` } : {}),
      },
    };
  }
  for (const condition of collectConditions(parsed.data)) {
    const metrics = conditionMetrics(condition);
    if (metrics.depth > GRAPH_CONDITION_MAX_DEPTH) {
      return { ok: false, failure: { reason: 'condition-depth', message: `Graph conditions exceed depth ${GRAPH_CONDITION_MAX_DEPTH}.` } };
    }
    if (metrics.clauses > GRAPH_CONDITION_MAX_CLAUSES) {
      return { ok: false, failure: { reason: 'condition-clause-limit', message: `Graph conditions exceed ${GRAPH_CONDITION_MAX_CLAUSES} clauses.` } };
    }
  }
  return {
    ok: true,
    validated: {
      value: JSON.parse(inspection.serialized) as T,
      nodeCount: inspection.nodeCount,
      depth: inspection.depth,
      byteLength: inspection.byteLength,
    },
  };
}

const standardLimits = { maxNodes: 50_000, maxDepth: 96, maxBytes: 2_000_000 };

export const validateGraphDocument = (input: unknown) =>
  validateJsonContract(input, 'Graph document', documentV4Schema, standardLimits);
export const validateGraphDocumentV1 = (input: unknown) =>
  validateJsonContract(input, 'Graph V1 document', documentV1Schema, standardLimits);
export const validateGraphSource = (input: unknown) =>
  validateJsonContract(input, 'Graph source', sourceSchema, standardLimits);
export const validateGraphExpression = (input: unknown) =>
  validateJsonContract(input, 'Graph expression', expressionSchema, standardLimits);
export const validateGraphCondition = (input: unknown) =>
  validateJsonContract(input, 'Graph condition', conditionSchema, standardLimits);
export const validateGraphRelation = (input: unknown) =>
  validateJsonContract(input, 'Graph relation', relationSchema, standardLimits);
export const validateGraphPiecewise = (input: unknown) =>
  validateJsonContract(input, 'Graph piecewise', piecewiseSchema, standardLimits);
export const validateGraphParameter = (input: unknown) =>
  validateJsonContract(input, 'Graph parameter', parameterSchema, standardLimits);
export const validateGraphStopReason = (input: unknown) =>
  validateJsonContract(input, 'Graph stop reason', stopReasonSchema, standardLimits);
export const validateGraphViewport = (input: unknown) =>
  validateJsonContract(input, 'Graph viewport', viewportSchema, standardLimits);
export const validateGraphSurfaceState = (input: unknown) =>
  validateJsonContract(input, 'Graph surface state', surfaceV6Schema, standardLimits);
export const validateGraphSurfaceStateV1 = (input: unknown) =>
  validateJsonContract(input, 'Graph V1 surface state', surfaceV1Schema, standardLimits);
export const validateGraphSurfaceStateV2 = (input: unknown) =>
  validateJsonContract(input, 'Graph V2 surface state', surfaceV2Schema, standardLimits);
export const validateGraphSurfaceStateV3 = (input: unknown) =>
  validateJsonContract(input, 'Graph V3 surface state', surfaceV3Schema, standardLimits);
export const validateGraphDocumentV2 = (input: unknown) =>
  validateJsonContract(input, 'Graph V2 document', documentSchema, standardLimits);
export const validateGraphDocumentV3 = (input: unknown) =>
  validateJsonContract(input, 'Graph V3 document', documentV3Schema, standardLimits);
export const validateGraphDocumentV4 = (input: unknown) =>
  validateJsonContract(input, 'Graph V4 document', documentV4Schema, standardLimits);
export const validateGraphSurfaceStateV4 = (input: unknown) =>
  validateJsonContract(input, 'Graph V4 surface state', surfaceSchema, standardLimits);
export const validateGraphSurfaceStateV5 = (input: unknown) =>
  validateJsonContract(input, 'Graph V5 surface state', surfaceV5Schema, standardLimits);
export const validateGraphSurfaceStateV6 = (input: unknown) =>
  validateJsonContract(input, 'Graph V6 surface state', surfaceV6Schema, standardLimits);
export const validateGraphRevisionSet = (input: unknown) =>
  validateJsonContract(input, 'Graph revision set', revisionsSchema, standardLimits);
export const validateGraphRendererCapabilities = (input: unknown) =>
  validateJsonContract(input, 'Graph renderer capabilities', rendererCapabilitiesSchema, standardLimits);
export const validateGraphRenderPolicy = (input: unknown) =>
  validateJsonContract(input, 'Graph render policy', renderPolicySchema, standardLimits);
export const validateGraphSampleRequest = (input: unknown) =>
  validateJsonContract(input, 'Graph sample request', sampleRequestV6Schema, standardLimits);
export const validateGraphSampleRequestV5 = (input: unknown) =>
  validateJsonContract(input, 'Graph V5 sample request', sampleRequestV5Schema, standardLimits);

export const graphContractSchemas = {
  condition: conditionSchema,
  document: documentV4Schema,
  expression: expressionSchema,
  parameter: parameterSchema,
  piecewise: piecewiseSchema,
  relation: relationSchema,
  renderPolicy: renderPolicySchema,
  rendererCapabilities: rendererCapabilitiesSchema,
  revisions: revisionsSchema,
  sampleRequest: sampleRequestV6Schema,
  source: sourceSchema,
  stopReason: stopReasonSchema,
  surface: surfaceV6Schema,
  viewport: viewportSchema,
};

export type { SampledSceneSnapshotV2 };
