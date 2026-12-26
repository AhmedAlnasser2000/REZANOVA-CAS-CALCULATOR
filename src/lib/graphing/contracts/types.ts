// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { SerializableMathJson } from '../../../types/calculator/math-payload-types';
import type { CanonicalMathValue } from '../../../types/calculator/canonical-result-common';
import type { CanonicalResultDocument } from '../../../types/calculator/canonical-result-current';

export type GraphSourceV1 = {
  sourceKind: 'mathlive-latex';
  sourceLatex: string;
  sourceRevision: number;
};

export type GraphExpressionIR = {
  mathJson: SerializableMathJson;
  freeSymbols: string[];
};

export type GraphComparator = '<' | '<=' | '=' | '>=' | '>';
export type GraphInequalityComparator = Exclude<GraphComparator, '='>;

export type GraphConditionIR =
  | {
      kind: 'comparison';
      left: GraphExpressionIR;
      operator: GraphComparator;
      right: GraphExpressionIR;
    }
  | {
      kind: 'chain';
      operands: GraphExpressionIR[];
      operators: GraphInequalityComparator[];
    }
  | { kind: 'and'; clauses: GraphConditionIR[] }
  | { kind: 'or'; clauses: GraphConditionIR[] }
  /** left ≠ right: everywhere except where they are equal. */
  | { kind: 'not-equal'; left: GraphExpressionIR; right: GraphExpressionIR }
  | {
      kind: 'interval-membership';
      value: GraphExpressionIR;
      minimum?: GraphExpressionIR;
      maximum?: GraphExpressionIR;
      minimumInclusive: boolean;
      maximumInclusive: boolean;
    }
  | { kind: 'constant'; value: boolean };

export type GraphRelationIR =
  | {
      kind: 'explicit-y';
      rhs: GraphExpressionIR;
      origin: 'authored-relation' | 'bare-expression';
      /** User opt-in: also draw principal-branch Re and Im where the value is not real. */
      complexValues?: true;
    }
  | { kind: 'explicit-x'; rhs: GraphExpressionIR }
  | {
      kind: 'implicit-equality';
      left: GraphExpressionIR;
      right: GraphExpressionIR;
    }
  | {
      kind: 'inequality';
      left: GraphExpressionIR;
      operator: GraphInequalityComparator;
      right: GraphExpressionIR;
    }
  | {
      kind: 'chained-inequality';
      operands: GraphExpressionIR[];
      operators: GraphInequalityComparator[];
    }
  | {
      kind: 'polar-radius';
      radius: GraphExpressionIR;
      angleSymbol: 'theta';
      domain?: GraphConditionIR;
    }
  | {
      kind: 'parametric-curve';
      parameterSymbol: string;
      x: GraphExpressionIR;
      y: GraphExpressionIR;
      domain?: GraphConditionIR;
    }
  | {
      kind: 'real-surface';
      z: GraphExpressionIR;
      bounds?: {
        xMin: number;
        xMax: number;
        yMin: number;
        yMax: number;
      };
    }
  | {
      kind: 'complex-mapping';
      inputSymbol: 'z';
      outputSymbol: 'w' | 'f';
      expression: GraphExpressionIR;
      authoredForm: 'function' | 'output-relation' | 'bare-expression';
    }
  | {
      kind: 'complex-trajectory';
      parameterSymbol: string;
      value: GraphExpressionIR;
      domain?: GraphConditionIR;
    }
  | {
      /** Real-valued conditions on z alone (|z-1| = 2, Re(z^2) < 1): curves and regions in the complex plane. */
      kind: 'complex-locus';
      clauses: GraphComplexLocusClauseIR[];
    }
  | {
      /** An equation in z alone whose sides are complex-valued (z^2 + z = 3): its solutions as points. */
      kind: 'complex-roots';
      left: GraphExpressionIR;
      right: GraphExpressionIR;
    };

export type GraphComplexLocusClauseIR = {
  left: GraphExpressionIR;
  operator: GraphComparator;
  right: GraphExpressionIR;
};

/** At most four chained comparisons, like real chained inequalities on the GPU. */
export const GRAPH_COMPLEX_LOCUS_MAX_CLAUSES = 4;

export type GraphPiecewiseSpecV1 = {
  version: 1;
  branches: Array<{
    branchId: string;
    relation: GraphRelationIR;
    condition: GraphConditionIR;
  }>;
  otherwise?: GraphRelationIR;
};

export type GraphStopReasonCode =
  | 'ambiguous-bare-expression'
  | 'unsupported-relation'
  | 'unsupported-operator'
  | 'expression-budget-exceeded'
  | 'unsafe-expression'
  | 'invalid-condition'
  | 'condition-budget-exceeded'
  | 'invalid-parameter'
  | 'cyclic-parameter'
  | 'coordinate-parameter-conflict'
  | 'sampling-budget-exceeded'
  | 'sampling-cancelled'
  | 'region-topology-inconclusive'
  | 'analysis-unsupported'
  | 'analysis-inconclusive'
  | 'complex-interpretation-unsupported'
  | 'renderer-capability-unavailable'
  | 'export-budget-exceeded';

export type GraphStopReason = {
  code: GraphStopReasonCode;
  path?: string;
  detailCode?: string;
};

type GraphParameterCommonV1 = {
  parameterId: string;
  symbol: string;
  origin: 'authored-definition' | 'slider-created';
  source?: GraphSourceV1;
  value: number;
  minimum: number;
  maximum: number;
  /**
   * How Play was stored before GRAPH-MOTION1. Still read, so that old documents open, but no longer used:
   * whether a slider is playing is not saved, and an updated slider is written without this field.
   */
  animation?: {
    enabled: boolean;
    direction: 'forward' | 'reverse' | 'alternate';
    periodMs: number;
  };
};

/** How a slider plays: its mode, and its speed as a multiple of one sweep of the range in five seconds. */
export type GraphSliderPlayV1 = {
  mode: 'back-and-forth' | 'repeat' | 'once' | 'indefinitely';
  speed: number;
};

export type GraphParameterSpecV1 = GraphParameterCommonV1 & { version: 1; step: number };

/**
 * Version 2 (GRAPH-MOTION1): the step is optional. Without one the slider is continuous: it moves on the
 * finest decimal grid no coarser than one pixel of its track. A version 1 slider keeps its step.
 * `play` holds the chosen mode and speed; without it the slider plays back and forth at speed 1.
 */
export type GraphParameterSpecV2 = GraphParameterCommonV1 & { version: 2; step?: number; play?: GraphSliderPlayV1 };

export type GraphParameterSpec = GraphParameterSpecV1 | GraphParameterSpecV2;

export type GraphItemPresentationV1 = {
  version: 1;
  colorToken: string;
  stroke: 'solid' | 'dashed';
  strokeWidth: 'thin' | 'normal' | 'strong';
  fillOpacity: number;
  label: 'auto' | 'always' | 'never';
};

export type GraphColorChoiceV1 =
  | { kind: 'token'; token: string }
  | { kind: 'custom'; value: string };

export type GraphItemPresentationV2 = {
  version: 2;
  color: GraphColorChoiceV1;
  stroke: 'solid' | 'dashed' | 'dotted';
  strokeWidth: 'thin' | 'normal' | 'strong';
  strokeOpacity: number;
  regionOpacity: number;
  halo: 'none' | 'soft';
  markers: 'semantic' | 'none';
  label: 'auto' | 'always' | 'never';
  /** Asymptote lines: while selected (auto, the default), always, or never. */
  asymptotes?: 'auto' | 'always' | 'off';
};

export type GraphItemPresentation = GraphItemPresentationV1 | GraphItemPresentationV2;

export type GraphItemSpecV1 =
  | {
      version: 1;
      kind: 'relation';
      itemId: string;
      source: GraphSourceV1;
      relation: GraphRelationIR;
      visible: boolean;
      presentation: GraphItemPresentation;
    }
  | {
      version: 1;
      kind: 'invalid-relation-draft';
      itemId: string;
      source: GraphSourceV1;
      parseStop: GraphStopReason;
      visible: boolean;
      presentation: GraphItemPresentation;
    }
  | {
      version: 1;
      kind: 'piecewise';
      itemId: string;
      source: GraphSourceV1;
      piecewise: GraphPiecewiseSpecV1;
      visible: boolean;
      presentation: GraphItemPresentation;
      /**
       * Per-branch style overrides keyed by branch ID (`otherwise` for the
       * otherwise branch). Kept beside the mathematics so a recolour never
       * resamples; a branch without an entry gets its own palette colour.
       */
      branchPresentation?: Record<string, GraphItemPresentationV2>;
    }
  | {
      version: 1;
      kind: 'parameter';
      itemId: string;
      parameter: GraphParameterSpec;
      visible: boolean;
    }
  | {
      version: 1;
      kind: 'point-set';
      itemId: string;
      source: GraphSourceV1;
      points: Array<{ x: SerializableMathJson; y: SerializableMathJson }>;
      visible: boolean;
      presentation: GraphItemPresentation;
    };

export type GraphDocumentV1 = {
  version: 1;
  documentId: string;
  title: string;
  documentRevision: number;
  items: GraphItemSpecV1[];
};

export type GraphNoteItemV1 = {
  version: 1;
  kind: 'note';
  itemId: string;
  text: string;
};

export type GraphItemSpecV2 = GraphItemSpecV1 | GraphNoteItemV1;

export type GraphDocumentV2 = {
  version: 2;
  documentId: string;
  title: string;
  contentRevision: number;
  mathematicsRevision: number;
  items: GraphItemSpecV2[];
};

export type GraphDocumentV3 = {
  version: 3;
  documentId: string;
  title: string;
  contentRevision: number;
  mathematicsRevision: number;
  items: GraphItemSpecV2[];
};

export type GraphAuthoredAssumptionV1 = {
  version: 1;
  assumptionId: string;
  sourceLatex: string;
  sourceRevision: number;
  factKind: 'domain-exclusion' | 'domain-constraint' | 'branch-principal-range' | 'complex-domain-note';
};

export type GraphDocumentV4 = Omit<GraphDocumentV3, 'version'> & {
  version: 4;
  assumptions: GraphAuthoredAssumptionV1[];
};

export type GraphViewportV1 = {
  coordinateSystem: 'cartesian' | 'polar' | 'argand';
  xMin: number;
  xMax: number;
  yMin: number;
  yMax: number;
};

export type GraphViewPolicyV1 =
  | { mode: 'real' }
  | { mode: 'complex'; interpretation: 'real-parameterized-argand-trajectory' }
  | {
      mode: 'both';
      interpretation: 'real-parameterized-argand-trajectory';
      layout: 'synchronized-split';
    };

export type GraphGridPolicyV1 = {
  kind: 'cartesian' | 'polar' | 'none';
  major: boolean;
  minor: boolean;
  axisNumbers: boolean;
  angleLabels: boolean;
  unitCircle: boolean;
};

export type GraphSurfaceStateV1 = {
  version: 1;
  viewport: GraphViewportV1;
  viewportRevision: number;
  parameterRevision: number;
  viewPolicy: GraphViewPolicyV1;
  grid: GraphGridPolicyV1;
  expressionRailCollapsed: boolean;
  analyzeOpen: boolean;
  selectedItemId: string | null;
  presentationMode: boolean;
};

export type GraphAppearanceThemeV1 = 'technical' | 'paper' | 'aurora' | 'luminous';
/** The space a 3D graph stands in: its sky, its ground and its light. */
export type GraphSpaceV1 = 'studio' | 'day' | 'evening' | 'dark';
export type GraphSpaceColorsV1 = {
  /** The sky straight up, higher up and at the horizon, and the ground with its lines. */
  zenith: string; high: string; horizon: string; ground: string; line: string;
  axes: readonly [x: string, y: string, z: string];
  /** The light from the sky, from the ground and from the sun. */
  skyLight: string; groundLight: string; sun: string;
  /** The thin edge that keeps a curve apart from a background as bright as the curve; null where every curve colour stands out. */
  edge: string | null;
  /** The horizon is a narrow light line, for who wants to see where it is. */
  horizonLine?: boolean;
};

export type GraphSurfaceStateV2 = Omit<GraphSurfaceStateV1, 'version'> & {
  version: 2;
  appearance: {
    theme: GraphAppearanceThemeV1;
    colorVisionMode: 'standard' | 'color-vision-friendly';
    /** Null until the graph is first seen in 3D; absent in graphs saved before there were spaces. */
    space?: GraphSpaceV1 | null | undefined;
  };
};

export type GraphVector3V1 = { x: number; y: number; z: number };

export type GraphCameraStateV1 = {
  version: 1;
  projection: 'perspective' | 'orthographic';
  orientation: 'free' | 'top' | 'front' | 'right' | 'isometric';
  position: GraphVector3V1;
  target: GraphVector3V1;
  up: GraphVector3V1;
  perspectiveFovDegrees: number;
  orthographicScale: number;
};

export type GraphPaneViewStateV1 = {
  version: 1;
  dimension: '2d' | '3d';
  camera3d: GraphCameraStateV1;
  verticalExaggeration: number;
  wireframe: boolean;
  flythroughEnabled: boolean;
};

export type GraphSurfaceStateV3 = Omit<GraphSurfaceStateV2, 'version'> & {
  version: 3;
  panes: {
    real: GraphPaneViewStateV1;
    complex: GraphPaneViewStateV1;
  };
};

/**
 * 'style' is a persisted legacy value only: the Style tab was removed, and the
 * session migration reopens such sessions on 'features'.
 */
export type GraphAnalyzeTabV1 = 'features' | 'evidence' | 'style';

export type GraphPinnedAnnotationV1 = {
  version: 1;
  annotationId: string;
  feature: GraphAnalysisFeature;
  level: Extract<GraphEvidenceLevel, 'exact-proved' | 'numeric-validated'>;
  itemIds: string[];
  coordinates: { x?: GraphFeatureValueV1; y?: GraphFeatureValueV1 };
};

export type GraphSurfaceStateV4 = Omit<GraphSurfaceStateV3, 'version'> & {
  version: 4;
  analyze: {
    width: number;
    activeTab: GraphAnalyzeTabV1;
    pinnedAnnotations: GraphPinnedAnnotationV1[];
  };
};

export type GraphPinnedAnnotationV2 = Omit<GraphPinnedAnnotationV1, 'version' | 'coordinates'> & {
  version: 2;
  coordinates: { x?: GraphFeatureValueV1; y?: GraphFeatureValueV1; z?: GraphFeatureValueV1 };
};

export type GraphSurfaceStateV5 = Omit<GraphSurfaceStateV4, 'version' | 'analyze'> & {
  version: 5;
  analyze: Omit<GraphSurfaceStateV4['analyze'], 'pinnedAnnotations'> & {
    pinnedAnnotations: GraphPinnedAnnotationV2[];
  };
};

export type GraphComplexDisplayModeV1 = 'domain-coloring' | 'components';

export type GraphSurfaceStateV6 = Omit<GraphSurfaceStateV5, 'version' | 'viewPolicy'> & {
  version: 6;
  viewPolicy:
    | { mode: 'real' }
    | { mode: 'complex'; interpretation: 'complex-mapping' }
    | { mode: 'both'; interpretation: 'complex-mapping'; layout: 'synchronized-split' };
  complex: {
    displayMode: GraphComplexDisplayModeV1;
    searchRegion: { reMin: number; reMax: number; imMin: number; imMax: number } | null;
  };
  /** Workbench layout the user dragged (GRAPHING-UI1); absent fields use the defaults. */
  layout?: GraphSurfaceLayoutV1;
};

export type GraphSurfaceLayoutV1 = {
  /** Expression list width in CSS pixels at 100% UI scale. */
  railWidth?: number;
  /** The Real pane's share of the Both view, 0.25–0.75. */
  bothSplit?: number;
  /** The same share when a compact window stacks Real above Complex. */
  bothStackSplit?: number;
};

export type GraphRevisionSetV2 = {
  mathematics: number;
  viewport: number;
  parameter: number;
};

export type GraphSceneLabelV1 = {
  labelId: string;
  itemId?: string;
  role: 'axis' | 'tick' | 'relation' | 'feature' | 'trace';
  anchor: { x: number; y: number };
  priority: number;
  mathJson?: SerializableMathJson;
  plainText?: string;
};

/** A line of the grid as CSS pixel pairs x, y: two ends, or for a ring its start and then three points for each cubic piece. */
export type GraphGridStrokeV3 = { role: 'major' | 'minor' | 'axis'; points: number[]; curved?: true };

/** A number of an axis. Its place follows from the view (`placeAxisNumber`), so that it can still move while it fades out. */
export type GraphAxisNumberV3 = {
  key: string;
  text: string;
  /** How many characters at the front are drawn fainter. */
  faint: number;
  width: number;
  /** Under the x axis or left of the y axis at `value`, at the origin, or at a place of the picture (polar). */
  stands: 'x' | 'y' | 'origin' | { x: number; y: number };
  value: number;
  /** Shown at this zoom. A number that is not fades out while zooming. */
  shown: boolean;
  /** While zooming: the share of the zooms nearby at which it is shown. */
  share?: number;
};

export type GraphGridSceneV3 = {
  version: 3;
  kind: 'cartesian' | 'polar' | 'none';
  strokes: GraphGridStrokeV3[];
  numbers: GraphAxisNumberV3[];
  /** The kinds of lines on the ground of a 3D graph; both when absent. */
  lines?: { minor: boolean; major: boolean };
  /** Changes when other lines carry the numbers, never while the view only moves. */
  mark: string;
  /** Changes with the zoom, never while the view only moves. */
  zoom: string;
};

export type GraphScenePathRuntimeV2 = {
  pathId: string;
  itemId: string;
  coordinates: Float64Array;
  segmentOffsets: Uint32Array;
  parameterValues?: Float64Array;
  closed: boolean;
  strokeRole?: 'default' | 'strict-boundary' | 'teaching-overlay' | 'complex-real' | 'complex-imaginary';
};

export type GraphSceneRegionRuntimeV2 = {
  regionId: string;
  itemId: string;
  vertices: Float64Array;
  triangleIndices: Uint32Array;
  boundaryPathIds: string[];
};

export type GraphScenePointBatchRuntimeV2 = {
  pointBatchId: string;
  itemId: string;
  coordinates: Float64Array;
  marker?: 'filled' | 'open';
};

export type SampledSceneRuntimeV2 = {
  sceneRevision: number;
  mathematicsRevision: number;
  viewportRevision: number;
  parameterRevision: number;
  paths: GraphScenePathRuntimeV2[];
  regions: GraphSceneRegionRuntimeV2[];
  pointBatches: GraphScenePointBatchRuntimeV2[];
  labels: GraphSceneLabelV1[];
};

export type SampledSceneSnapshotV2 = {
  version: 2;
  revisions: { scene: number } & GraphRevisionSetV2;
  viewport: GraphViewportV1;
  paths: Array<Omit<GraphScenePathRuntimeV2, 'coordinates' | 'segmentOffsets' | 'parameterValues'> & {
    coordinates: number[];
    segmentOffsets: number[];
    parameterValues?: number[];
  }>;
  regions: Array<Omit<GraphSceneRegionRuntimeV2, 'vertices' | 'triangleIndices'> & {
    vertices: number[];
    triangleIndices: number[];
  }>;
  pointBatches: Array<Omit<GraphScenePointBatchRuntimeV2, 'coordinates'> & {
    coordinates: number[];
  }>;
  labels: GraphSceneLabelV1[];
};

export type GraphRendererCapabilities = {
  rendererId: 'headless' | 'svg' | 'three-webgl' | 'gpu-field-webgl';
  interactive: boolean;
  hitTesting: boolean;
  regionFill: boolean;
  polarGrid: boolean;
  contextRecovery: boolean;
  maximumVertices: number;
};

export type GraphRenderPolicy = {
  quality: 'interactive-preview' | 'settled' | 'export';
  reducedMotion: boolean;
  maximumVertices: number;
  maximumLabels: number;
  pixelRatioCap: number;
};

export type GraphRendererViewFrameV1 = {
  version: 1;
  viewport: GraphViewportV1;
  grid: GraphGridSceneV3;
  policy: GraphRenderPolicy;
};

export type GraphRendererSceneFrameV1 = {
  version: 1;
  scene: SampledSceneRuntimeV2;
  sourceViewport: GraphViewportV1;
  policy: GraphRenderPolicy;
};

export type GraphSurfaceMeshRuntimeV1 = {
  meshId: string;
  itemId: string;
  positions: Float64Array;
  triangleIndices: Uint32Array;
  normals: Float32Array;
  contourCoordinates: Float64Array;
  contourOffsets: Uint32Array;
  truncated: boolean;
};

export type GraphComplexDomainTileRuntimeV1 = {
  tileId: string;
  itemId: string;
  width: number;
  height: number;
  bounds: { reMin: number; reMax: number; imMin: number; imMax: number };
  rgba: Uint8Array;
  values: Float32Array;
  analyticity: 'holomorphic' | 'non-holomorphic' | 'unknown';
  branchCuts: Array<{ family: string; from: { re: number; im: number }; to: { re: number; im: number } }>;
  branchPoints: Array<{ family: string; z: { re: number; im: number } }>;
  truncated: boolean;
};

export type GraphSpatialSceneRuntimeV1 = {
  version: 1;
  planarScene: SampledSceneRuntimeV2;
  surfaceMeshes: GraphSurfaceMeshRuntimeV1[];
};

export type GraphSpatialSceneRuntimeV2 = Omit<GraphSpatialSceneRuntimeV1, 'version'> & {
  version: 2;
  complexTiles: GraphComplexDomainTileRuntimeV1[];
};

export type GraphRendererSceneFrameV2 = {
  version: 2;
  scene: GraphSpatialSceneRuntimeV1;
  sourceViewport: GraphViewportV1;
  policy: GraphRenderPolicy;
};

export type GraphRendererSceneFrameV3 = {
  version: 3;
  scene: GraphSpatialSceneRuntimeV2;
  sourceViewport: GraphViewportV1;
  policy: GraphRenderPolicy;
};

export type GraphRendererSceneFrame = GraphRendererSceneFrameV1 | GraphRendererSceneFrameV2 | GraphRendererSceneFrameV3;

export type GraphRendererCameraFrameV1 = {
  version: 1;
  camera: GraphCameraStateV1;
  verticalExaggeration: number;
  wireframe: boolean;
  selectedItemId: string | null;
};

export type GraphRendererPresentationFrameV1 = {
  version: 1;
  contentRevision: number;
  items: Array<{ itemId: string; presentation: GraphItemPresentation }>;
};

export type GraphRendererPresentationFrameV2 = {
  version: 2;
  contentRevision: number;
  theme: GraphAppearanceThemeV1;
  /** Read by the 3D renderer in place of the theme; Dark when absent. */
  space?: GraphSpaceV1;
  /** The colours of the space, from the app's theme. */
  spaceColors?: GraphSpaceColorsV1;
  colorVisionMode: 'standard' | 'color-vision-friendly';
  /** `branches` holds each piecewise branch's resolved style, keyed by branch ID. */
  items: Array<{ itemId: string; presentation: GraphItemPresentation; branches?: Record<string, GraphItemPresentation> }>;
};

export type GraphRendererPresentationFrame =
  | GraphRendererPresentationFrameV1
  | GraphRendererPresentationFrameV2;

export type GraphHitResult = {
  itemId: string;
  sceneRevision: number;
  pathIndex?: number;
  pointIndex?: number;
  parameterValue?: number;
  world: { x: number; y: number; z?: number };
  distancePixels: number;
  /** In 3D: how far from the camera it is drawn, and the part of the floor its drawn triangle covers. */
  depth?: number;
  cell?: { xMin: number; xMax: number; yMin: number; yMax: number };
};

/** Without perspective, a line of sight starts this many camera distances behind the camera. */
export const GRAPH_FLAT_SIGHT_START = 1000;

/** The grid a surface is drawn on: `resolution` points along each side of `domain`. */
export type GraphDrawnSurfaceGridV1 = {
  domain: { xMin: number; xMax: number; yMin: number; yMax: number };
  resolution: number;
};

export interface InteractiveGraphRenderer {
  readonly capabilities: GraphRendererCapabilities;
  mount(target: HTMLElement): void;
  resize(cssWidth: number, cssHeight: number, devicePixelRatio: number): void;
  setView(frame: GraphRendererViewFrameV1): void;
  setScene(frame: GraphRendererSceneFrame | null): void;
  setPresentation(frame: GraphRendererPresentationFrame): void;
  hitTest(clientX: number, clientY: number): GraphHitResult | null;
  handleContextRestored(): void;
  dispose(): void;
}

export interface InteractiveGraph3dRenderer extends InteractiveGraphRenderer {
  setCamera(frame: GraphRendererCameraFrameV1): void;
  /** The grid the graphics card draws a surface on; null when its sampled mesh is drawn instead. */
  getSurfaceGrid(itemId: string): GraphDrawnSurfaceGridV1 | null;
}

export type GraphRendererLifecycleCallbacksV1 = {
  onContextLost: () => void;
  onContextRestored: () => void;
  /** Surfaces that were still being made for the graphics card are drawn by it now. */
  onFieldsReady?: () => void;
};

/** Internal sampler guardrails. These are derived from the live view, never authored by users. */
export type GraphSamplingLimitsV2 = {
  maximumSamples: number;
  maximumTimeMs: number;
  maximumVertices: number;
};

export type GraphSamplingQualityV3 = 'preview' | 'settled' | 'polish';

export type GraphSamplingPriorityV1 = {
  activeItemId?: string;
  dependentItemIds: string[];
};

export type GraphSamplingMovementHintV1 = {
  panVelocityX: number;
  panVelocityY: number;
  zoomRatio: number;
};

export type GraphPiecewiseConditionEvidenceV1 = {
  version: 1;
  independentSymbol: 'x' | 'y' | 'theta';
  basis: 'exact-global' | 'adaptive-current-viewport' | 'mixed' | 'unresolved';
  validatedInterval: { minimum: number; maximum: number; tolerancePixels: number };
  branchApplicability: Array<{
    branchId: string;
    status: 'applicable-global' | 'applicable-current-viewport' | 'offscreen'
      | 'impossible-global' | 'impossible-current-viewport' | 'unresolved'
      /** Its condition holds in view, but earlier branches cover all of it (first match wins). */
      | 'shadowed';
  }>;
  overlapBranchPairs: Array<{
    branchIds: [string, string];
    scope: 'global' | 'current-viewport';
  }>;
  uncoveredGaps: Array<{
    minimum: number;
    maximum: number;
    minimumInclusive: boolean;
    maximumInclusive: boolean;
  }>;
  /** Boundaries known in closed form, by value (`√2` for 1.414…), for wording intervals exactly. */
  exactValues?: Array<{ value: number; label: string }>;
  /** Where each branch is drawn in view after first-match-wins (the otherwise branch is drawn on `uncoveredGaps`). */
  drawnIntervals?: Array<{
    branchId: string;
    intervals: Array<{ minimum: number; maximum: number; minimumInclusive: boolean; maximumInclusive: boolean }>;
  }>;
  boundaries: Array<{
    value: number;
    includedBranchIds: string[];
    excludedBranchIds: string[];
  }>;
  unresolvedBoundaryCount: number;
};

export type GraphSamplingItemEvidenceV1 = {
  itemId: string;
  route: GraphRelationIR['kind'] | 'piecewise' | 'point-set' | 'unit-circle';
  achievedQuality: 'coarse' | 'settled' | 'polished' | 'reduced-detail' | 'unresolved';
  estimatedMaximumErrorPixels: number;
  cache: 'miss' | 'reused' | 'extended';
  refinable: boolean;
  stopReason?: GraphStopReason;
  piecewiseCondition?: GraphPiecewiseConditionEvidenceV1;
  /**
   * Implicit curves (PTX-ENGINE1): boundary cells whose curve is certified to
   * be one simple arc (Plantinga–Vegter), those not certified, and the
   * crossings or cusps joined through their singular point.
   */
  topology?: { certifiedCells: number; uncertifiedCells: number; singularPoints: number };
};

export type GraphClassifiedItemSnapshotV2 = {
  [Kind in Extract<GraphItemSpecV1['kind'], 'relation' | 'piecewise' | 'point-set'>]:
    Omit<Extract<GraphItemSpecV1, { kind: Kind }>, 'presentation' | 'branchPresentation'>
}[Extract<GraphItemSpecV1['kind'], 'relation' | 'piecewise' | 'point-set'>];

export type GraphSampleRequestV4 = {
  version: 4;
  requestId: string;
  workspaceInstanceId: string;
  documentId: string;
  revisions: { scene: number } & GraphRevisionSetV2;
  items: GraphClassifiedItemSnapshotV2[];
  parameterEnvironment: Record<string, number>;
  viewport: GraphViewportV1;
  cssSize: { width: number; height: number };
  overlays: { unitCircle: boolean };
  quality: GraphSamplingQualityV3;
  priority: GraphSamplingPriorityV1;
  movement: GraphSamplingMovementHintV1;
};

export type GraphSampleResultV4 = {
  version: 4;
  requestId: string;
  workspaceInstanceId: string;
  documentId: string;
  revisions: { scene: number } & GraphRevisionSetV2;
  viewport: GraphViewportV1;
  quality: GraphSamplingQualityV3;
  status: 'complete' | 'partial' | 'cancelled';
  scene: SampledSceneRuntimeV2;
  snapshotHash: string;
  stopReasons: GraphStopReason[];
  itemEvidence: GraphSamplingItemEvidenceV1[];
  evidence: {
    sampleCount: number;
    vertexCount: number;
    elapsedMs: number;
    cacheBytes: number;
    schedulerPasses: number;
  };
};

export type GraphSampleRequestV5 = Omit<GraphSampleRequestV4, 'version'> & {
  version: 5;
};

export type GraphSampleResultV5 = Omit<GraphSampleResultV4, 'version' | 'scene'> & {
  version: 5;
  scene: GraphSpatialSceneRuntimeV1;
};

export type GraphSampleRequestV6 = Omit<GraphSampleRequestV5, 'version'> & {
  version: 6;
};

export type GraphSampleResultV6 = Omit<GraphSampleResultV5, 'version' | 'scene'> & {
  version: 6;
  scene: GraphSpatialSceneRuntimeV2;
};

export const GRAPH_ANALYSIS_FEATURES = [
  'root', 'x-intercept', 'y-intercept', 'extremum', 'intersection', 'hole', 'pole',
  'vertical-asymptote', 'horizontal-asymptote', 'oblique-asymptote',
  'domain-boundary', 'piecewise-continuity', 'level-contour', 'stationary-point',
  'local-extremum', 'complex-zero', 'complex-pole', 'branch-point',
  // PTX3: points of interest of any curve kind and of regions.
  'turning-point', 'curve-endpoint', 'origin-crossing', 'region-corner',
] as const;

export type GraphAnalysisFeature = typeof GRAPH_ANALYSIS_FEATURES[number];

export type GraphEvidenceLevel =
  | 'exact-proved'
  /** Proved by interval arithmetic (a Krawczyk test or a guaranteed sign change), PTX-ENGINE1. */
  | 'interval-proved'
  | 'conditional'
  | 'numeric-validated'
  | 'sampled-estimate'
  | 'suspected'
  | 'inconclusive'
  | 'unsupported';

export type GraphFeatureValueV1 =
  | { kind: 'exact'; value: CanonicalMathValue }
  | { kind: 'approximate'; value: number; errorBound?: number };

export type GraphAnalysisEvidenceV1 = {
  version: 1;
  evidenceId: string;
  documentId: string;
  revisions: GraphRevisionSetV2;
  itemIds: string[];
  feature: GraphAnalysisFeature;
  level: GraphEvidenceLevel;
  coordinates?: { x?: GraphFeatureValueV1; y?: GraphFeatureValueV1; z?: GraphFeatureValueV1 };
  relationValue?: GraphFeatureValueV1;
  /**
   * What kind of point it is, where the feature alone does not say: which way
   * a turning point or extremum faces, which end of a curve, whether an end or corner
   * belongs to the curve or region, and the curve parameter there.
   */
  detail?: {
    kind?: 'highest' | 'lowest' | 'leftmost' | 'rightmost' | 'start' | 'end' | 'maximum' | 'minimum';
    included?: boolean;
    parameter?: { symbol: string; value: number };
    /** How often a zero or pole of a complex map counts, when more than once. */
    multiplicity?: number;
    /** A proved count instead of a point: how many zeros and poles the region has, each as often as it counts. */
    counted?: { zeros: number; poles: number };
    /**
     * A stretch rather than a point: a root found on a whole interval (the
     * curve lies on the x-axis there) or an intersection where two curves lie
     * on top of each other. Ends at the edge of the analysed window are
     * open-ended (the stretch may go on beyond it).
     */
    interval?: {
      minimum: number;
      maximum: number;
      minimumInclusive: boolean;
      maximumInclusive: boolean;
      minimumOpenEnded: boolean;
      maximumOpenEnded: boolean;
    };
    /** Points along the part two curves share (any kinds: implicit, parametric, polar), where an x-interval cannot describe it. */
    shared?: Array<{ x: number; y: number }>;
    /** A piecewise boundary: how the function behaves there, with its one-sided limits and value where they exist. */
    boundary?: {
      kind: 'continuous' | 'jump' | 'removable' | 'vertical-asymptote' | 'one-sided';
      left?: number;
      right?: number;
      value?: number;
      /** right − left at a jump. */
      jump?: number;
    };
  };
  conditions: CanonicalMathValue[];
  basis: {
    source: 'graph-symbolic' | 'reviewed-public-fact' | 'numeric-validator' | 'sampler';
    validator?: string;
    residualBound?: number;
    sampleSceneRevision?: number;
  };
  stopReason?: GraphStopReason;
};

export type GraphAnalysisRequestV1 = {
  version: 1;
  requestId: string;
  workspaceInstanceId: string;
  documentId: string;
  revisions: GraphRevisionSetV2;
  items: GraphClassifiedItemSnapshotV2[];
  parameterEnvironment: Record<string, number>;
  assumptions?: GraphAuthoredAssumptionV1[];
  complexSearchRegion?: { reMin: number; reMax: number; imMin: number; imMax: number };
  features: GraphAnalysisFeature[];
  /**
   * Only these items' own features are worked out (all, when absent); other items are still intersected with
   * them. Points of interest focus on the selected item and items whose asymptotes show (GRAPHING-PERF1).
   */
  focusItemIds?: string[];
  numericWindow?: GraphViewportV1;
  maximumTimeMs: number;
};

export type GraphAnalysisResultV1 = {
  version: 1;
  requestId: string;
  workspaceInstanceId: string;
  documentId: string;
  revisions: GraphRevisionSetV2;
  status: 'complete' | 'partial' | 'cancelled';
  evidence: GraphAnalysisEvidenceV1[];
  canonicalResult: CanonicalResultDocument;
  stopReasons: GraphStopReason[];
  diagnostics: {
    elapsedMs: number;
    evaluatedPointCount: number;
    exactFindingCount: number;
    validatedFindingCount: number;
    analysisRevision: number;
  };
};
