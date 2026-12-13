// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalResultDocument, CanonicalResultPrimary } from '../../types/calculator/canonical-result-current';
import type {
  CanonicalMathValue,
  CanonicalResultDetailPart,
  CanonicalResultPeriodicFamily,
  CanonicalResultRequest,
  CanonicalResultRowOperation,
  CanonicalResultSemanticMetadata,
} from '../../types/calculator/canonical-result-common';
import type { CanonicalSpecialFunctionExpression } from '../../types/calculator/canonical-result-special';
import { renderCanonicalSpecialFunctionExpression } from './special-function-expression';

/**
 * The generic read model of a current (schema 7) result document: its presentation as LaTeX strings and its
 * semantics as typed values. Answer kinds with their own workspace read model (Equation outcomes, Integration's
 * typed antiderivatives and restrictions) are not read here; see `canUseOrdinaryReadModel`.
 */
const ORDINARY_KINDS = ['math', 'period-phase', 'linear-map-profile', 'linear-independence', 'angle-quantity', 'special-function-expression'] as const;
export type CanonicalResultPrimarySemantics = Extract<CanonicalResultPrimary, { kind: (typeof ORDINARY_KINDS)[number] }>;
export type CanonicalResultRequestSemantics = CanonicalResultRequest;
export type CanonicalResultRowOperationSemantics = CanonicalResultRowOperation;

export type CanonicalResultPresentationDetailPart =
  | { kind: 'text'; text: string }
  | { kind: 'math'; latex: string };

export type CanonicalResultPresentation = {
  outcomeKind: 'success' | 'error';
  title: string;
  error?: string;
  primaryLatex?: string;
  requestLatex?: string;
  answerRows?: {
    label?: string;
    rows: Array<{ latex: string; label?: string }>;
  };
  branchReadback?: {
    targetLatex: string;
    relationLatex: '=' | '\\in' | '\\approx';
    branchesLatex: string[];
    countLabel?: 'roots' | 'candidateRoots';
    label?: string;
    source?: string;
  };
  systemReadback?: {
    variablesLatex: string[];
    rows: Array<{ valuesLatex: string[]; approxText?: string }>;
    label?: string;
    source?: string;
  };
  periodicFamily?: {
    carrierLatex: string;
    parameterLatex: string;
    parameterConstraintLatex?: string[];
    branchesLatex: string[];
    discoveredFamilies?: string[];
    representatives?: Array<{ label: string; exactLatex?: string; approxText?: string }>;
    suggestedIntervals?: Array<{ label: string; start: string; end: string }>;
    piecewiseBranches?: Array<{ conditionLatex: string; resultLatex: string }>;
    principalRangeLatex?: string;
    reducedCarrierLatex?: string;
    structuredStopReason?:
      | 'second-periodic-parameter'
      | 'outside-principal-range'
      | 'unsupported-sawtooth-closure'
      | 'multi-parameter-periodic-family'
      | 'periodic-depth-cap'
      | 'unmerged-periodic-branches';
  };
  supplements?: string[];
  approximations?: { primary?: string };
  details?: Array<{
    title: string;
    lines: CanonicalResultPresentationDetailPart[][];
  }>;
  summaries?: {
    solve?: CanonicalResultPresentationDetailPart[][];
    transform?: { text?: string; mathLatex?: string };
  };
  warnings: string[];
  table?: {
    headers: string[];
    rows: Array<{ x: string; primary: string; secondary?: string }>;
  };
};

export type CanonicalResultSemantics = {
  primary?: CanonicalResultPrimarySemantics;
  request?: CanonicalResultRequestSemantics;
  answerRows?: {
    label?: string;
    rows: Array<{ math: CanonicalMathValue; label?: string }>;
  };
  branchReadback?: {
    target: CanonicalMathValue;
    relation: '=' | '\\in' | '\\approx';
    branches: CanonicalMathValue[];
    countLabel?: 'roots' | 'candidateRoots';
    label?: string;
    source?: string;
  };
  systemReadback?: {
    variables: CanonicalMathValue[];
    rows: Array<{ values: CanonicalMathValue[]; approxText?: string }>;
    label?: string;
    source?: string;
  };
  periodicFamily?: CanonicalResultPeriodicFamily;
  supplements?: Array<{
    role?: 'general' | 'exclusion' | 'condition' | 'parameter-constraint';
    math: CanonicalMathValue;
  }>;
  details?: Array<{
    title: string;
    lines: Array<Array<
      | { kind: 'text'; text: string }
      | { kind: 'math'; math: CanonicalMathValue }
      | { kind: 'special-function'; expression: CanonicalSpecialFunctionExpression }
      | {
          kind: 'row-operation';
          operation: CanonicalResultRowOperationSemantics;
        }
    >>;
  }>;
  summaries?: {
    solve?: Array<Array<
      | { kind: 'text'; text: string }
      | { kind: 'math'; math: CanonicalMathValue }
      | { kind: 'special-function'; expression: CanonicalSpecialFunctionExpression }
      | {
          kind: 'row-operation';
          operation: CanonicalResultRowOperationSemantics;
        }
    >>;
    transform?: { text?: string; math?: CanonicalMathValue };
  };
  metadata?: CanonicalResultSemanticMetadata;
  table?: {
    headers: string[];
    rows: Array<{
      x: CanonicalMathValue;
      primary:
        | { kind: 'value'; value: CanonicalMathValue }
        | { kind: 'undefined'; reason: 'outside-real-domain' | 'pole' };
      secondary?:
        | { kind: 'value'; value: CanonicalMathValue }
        | { kind: 'undefined'; reason: 'outside-real-domain' | 'pole' };
    }>;
  };
};

export type NormalizedCanonicalResult = {
  rawDocument: CanonicalResultDocument;
  presentation: CanonicalResultPresentation;
  semantics: CanonicalResultSemantics;
};

function presentationPart(part: CanonicalResultDetailPart): CanonicalResultPresentationDetailPart {
  if (part.kind === 'text') return { kind: 'text', text: part.text };
  if (part.kind === 'math') return { kind: 'math', latex: part.math.canonicalLatex };
  if (part.kind === 'special-function') return { kind: 'math', latex: renderCanonicalSpecialFunctionExpression(part.expression) };
  return { kind: 'math', latex: part.presentationLatex };
}

function semanticPart(part: CanonicalResultDetailPart) {
  if (part.kind === 'text') return { kind: 'text' as const, text: part.text };
  if (part.kind === 'math') return { kind: 'math' as const, math: part.math };
  if (part.kind === 'special-function') return part;
  return {
    kind: 'row-operation' as const,
    operation: part.operation,
  };
}

function presentationPeriodicFamily(
  family: CanonicalResultPeriodicFamily | undefined,
): CanonicalResultPresentation['periodicFamily'] {
  if (!family) return undefined;
  return {
    carrierLatex: family.carrier.canonicalLatex,
    parameterLatex: family.parameter.canonicalLatex,
    ...(family.parameterConstraints
      ? { parameterConstraintLatex: family.parameterConstraints.map((value) => value.canonicalLatex) }
      : {}),
    branchesLatex: family.branches.map((value) => value.canonicalLatex),
    ...(family.discoveredFamilies
      ? { discoveredFamilies: family.discoveredFamilies.map((value) => value.canonicalLatex) }
      : {}),
    ...(family.representatives
      ? {
          representatives: family.representatives.map((representative) => ({
            label: representative.label,
            ...(representative.exact
              ? { exactLatex: representative.exact.canonicalLatex }
              : {}),
            ...(representative.approxText ? { approxText: representative.approxText } : {}),
          })),
        }
      : {}),
    ...(family.suggestedIntervals
      ? {
          suggestedIntervals: family.suggestedIntervals.map((interval) => ({
            label: interval.label,
            start: interval.start.canonicalLatex,
            end: interval.end.canonicalLatex,
          })),
        }
      : {}),
    ...(family.piecewiseBranches
      ? {
          piecewiseBranches: family.piecewiseBranches.map((branch) => ({
            conditionLatex: branch.condition.canonicalLatex,
            resultLatex: branch.result.canonicalLatex,
          })),
        }
      : {}),
    ...(family.principalRange
      ? { principalRangeLatex: family.principalRange.canonicalLatex }
      : {}),
    ...(family.reducedCarrier
      ? { reducedCarrierLatex: family.reducedCarrier.canonicalLatex }
      : {}),
    ...(family.structuredStopReason
      ? { structuredStopReason: family.structuredStopReason }
      : {}),
  };
}

function commonPresentation(
  document: CanonicalResultDocument,
): Omit<CanonicalResultPresentation, 'primaryLatex' | 'requestLatex' | 'answerRows' | 'supplements' | 'table'> {
  return {
    outcomeKind: document.outcomeKind,
    title: document.title,
    ...(document.error ? { error: document.error } : {}),
    ...(document.branchReadback
      ? {
          branchReadback: {
            targetLatex: document.branchReadback.target.canonicalLatex,
            relationLatex: document.branchReadback.relation,
            branchesLatex: document.branchReadback.branches.map((value) => value.canonicalLatex),
            ...(document.branchReadback.countLabel
              ? { countLabel: document.branchReadback.countLabel }
              : {}),
            ...(document.branchReadback.label ? { label: document.branchReadback.label } : {}),
            ...(document.branchReadback.source ? { source: document.branchReadback.source } : {}),
          },
        }
      : {}),
    ...(document.systemReadback
      ? {
          systemReadback: {
            variablesLatex: document.systemReadback.variables.map((value) => value.canonicalLatex),
            rows: document.systemReadback.rows.map((row) => ({
              valuesLatex: row.values.map((value) => value.canonicalLatex),
              ...(row.approxText ? { approxText: row.approxText } : {}),
            })),
            ...(document.systemReadback.label ? { label: document.systemReadback.label } : {}),
            ...(document.systemReadback.source ? { source: document.systemReadback.source } : {}),
          },
        }
      : {}),
    ...(document.periodicFamily
      ? {
          periodicFamily: presentationPeriodicFamily(document.periodicFamily),
        }
      : {}),
    ...(document.approximations ? { approximations: { ...document.approximations } } : {}),
    ...(document.details
      ? {
          details: document.details.map((section) => ({
            title: section.title,
            lines: section.lines.map((line) => line.map(presentationPart)),
          })),
        }
      : {}),
    ...(document.summaries
      ? {
          summaries: {
            ...(document.summaries.solve
              ? {
                  solve: document.summaries.solve.map((line) =>
                    line.map(presentationPart)),
                }
              : {}),
            ...(document.summaries.transform
              ? {
                  transform: {
                    ...(document.summaries.transform.text
                      ? { text: document.summaries.transform.text }
                      : {}),
                    ...(document.summaries.transform.math
                      ? { mathLatex: document.summaries.transform.math.canonicalLatex }
                      : {}),
                  },
                }
              : {}),
          },
        }
      : {}),
    warnings: [...document.warnings],
  };
}

function commonSemantics(document: CanonicalResultDocument): Omit<
  CanonicalResultSemantics,
  'primary' | 'request' | 'supplements' | 'table'
> {
  return {
    ...(document.answerRows ? { answerRows: document.answerRows } : {}),
    ...(document.branchReadback ? { branchReadback: document.branchReadback } : {}),
    ...(document.systemReadback ? { systemReadback: document.systemReadback } : {}),
    ...(document.periodicFamily
      ? {
          periodicFamily: document.periodicFamily,
        }
      : {}),
    ...(document.details
      ? {
          details: document.details.map((section) => ({
            title: section.title,
            lines: section.lines.map((line) => line.map(semanticPart)),
          })),
        }
      : {}),
    ...(document.summaries
      ? {
          summaries: {
            ...(document.summaries.solve
              ? { solve: document.summaries.solve.map((line) => line.map(semanticPart)) }
              : {}),
            ...(document.summaries.transform
              ? { transform: document.summaries.transform }
              : {}),
          },
        }
      : {}),
    ...(document.metadata
      ? { metadata: document.metadata }
      : {}),
  };
}

function requestLatex(request: CanonicalResultDocument['request']) {
  if (!request) return undefined;
  return request.kind === 'math' ? request.value.canonicalLatex : request.presentationLatex;
}

type OrdinaryDocument = Omit<CanonicalResultDocument, 'primary'> & { primary?: CanonicalResultPrimarySemantics };

function normalizeOrdinary(document: OrdinaryDocument): NormalizedCanonicalResult {
  const compoundPresentation = document.primary
    && document.primary.kind !== 'math'
    && document.primary.kind !== 'special-function-expression'
    ? document.primary.presentation
    : undefined;
  const answerRows = compoundPresentation?.answerRows ?? (
    document.answerRows
      ? {
          ...(document.answerRows.label ? { label: document.answerRows.label } : {}),
          rows: document.answerRows.rows.map((row) => ({
            latex: row.math.canonicalLatex,
            ...(row.label ? { label: row.label } : {}),
          })),
        }
      : undefined
  );
  return {
    rawDocument: document,
    presentation: {
      ...commonPresentation(document),
      ...(document.primary
        ? {
            primaryLatex: document.primary.kind === 'math'
              ? document.primary.value.canonicalLatex
              : document.primary.kind === 'special-function-expression'
                ? renderCanonicalSpecialFunctionExpression(document.primary.expression)
                : document.primary.presentation.primaryLatex,
          }
        : {}),
      ...(document.request
        ? { requestLatex: requestLatex(document.request) }
        : document.metadata?.resolvedInput
          ? { requestLatex: document.metadata.resolvedInput.canonicalLatex }
          : {}),
      ...(answerRows ? { answerRows } : {}),
      ...(document.supplements
        ? { supplements: document.supplements.map((value) => value.presentationLatex) }
        : {}),
      ...(document.table
        ? {
            table: {
              headers: [...document.table.headers],
              rows: document.table.rows.map((row) => ({
                x: row.x.canonicalLatex,
                primary: row.primary.kind === 'value'
                  ? row.primary.value.canonicalLatex
                  : row.primary.presentationLatex,
                ...(row.secondary
                  ? {
                      secondary: row.secondary.kind === 'value'
                        ? row.secondary.value.canonicalLatex
                        : row.secondary.presentationLatex,
                    }
                  : {}),
              })),
            },
          }
        : {}),
    },
    semantics: {
      ...commonSemantics(document),
      ...(document.primary
        ? { primary: document.primary }
        : {}),
      ...(document.request
        ? { request: document.request }
        : {}),
      ...(document.supplements
        ? {
            supplements: document.supplements.map((supplement) => ({
              role: supplement.role,
              math: supplement.math,
            })),
          }
        : {}),
      ...(document.table
        ? {
            table: {
              headers: [...document.table.headers],
              rows: document.table.rows.map((row) => ({
                x: row.x,
                primary: row.primary.kind === 'value'
                  ? { kind: 'value' as const, value: row.primary.value }
                  : { kind: 'undefined' as const, reason: row.primary.reason },
                ...(row.secondary
                  ? {
                      secondary: row.secondary.kind === 'value'
                        ? { kind: 'value' as const, value: row.secondary.value }
                        : { kind: 'undefined' as const, reason: row.secondary.reason },
                    }
                  : {}),
              })),
            },
          }
        : {}),
    },
  };
}

export function normalizeCanonicalResultDocument(
  document: CanonicalResultDocument,
): NormalizedCanonicalResult {
  if (!canUseOrdinaryReadModel(document)) throw new Error('This answer requires its typed workspace read model.');
  return normalizeOrdinary(document);
}

export function canUseOrdinaryReadModel(document: CanonicalResultDocument): document is OrdinaryDocument {
  return document.integrationRestrictions === undefined
    && (!document.primary || (ORDINARY_KINDS as readonly string[]).includes(document.primary.kind));
}
