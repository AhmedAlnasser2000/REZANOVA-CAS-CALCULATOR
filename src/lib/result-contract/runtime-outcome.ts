// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CurrentCanonicalRuntimeAction, CurrentCanonicalRuntimeResult } from '../../types/calculator/canonical-result-runtime';
import type { CanonicalResultDocument } from '../../types/calculator/canonical-result-current';
import type { CanonicalRuntimeOutcome, PromptOutcome, RuntimeAdvisories } from '../../types/calculator';
import { validateCanonicalResultDocument } from './current';
import type { CanonicalResultValidationFailure } from './limits';
import {
  CANONICAL_RUNTIME_OUTCOME_MAX_ACTIONS,
  CANONICAL_RUNTIME_OUTCOME_MAX_BYTES,
  CANONICAL_RUNTIME_OUTCOME_MAX_DEPTH,
  CANONICAL_RUNTIME_OUTCOME_MAX_NODES,
  validateRuntimeAdvisories,
} from './runtime-outcome-common';
import { inspectJsonCompatibleStructuredValue, type StructuredValueInspectionFailure } from './structured-value';

export {
  CANONICAL_RUNTIME_OUTCOME_MAX_ACTIONS,
  CANONICAL_RUNTIME_OUTCOME_MAX_BYTES,
  CANONICAL_RUNTIME_OUTCOME_MAX_DEPTH,
  CANONICAL_RUNTIME_OUTCOME_MAX_NODES,
  validateRuntimeAdvisories,
} from './runtime-outcome-common';

/**
 * Runtime outcomes: a prompt (control flow) or a result carrying a current (schema 7) canonical document, with
 * optional transfer actions and runtime advisories. The versioned V1–V6 outcomes were retired with
 * CANONICAL-RESULT-RETIREMENT1 (docs/architecture/result-contract/consolidation-spec.md).
 */
const MODE_IDS = new Set(['calculate', 'equation', 'matrix', 'vector', 'table', 'guide', 'trigonometry', 'statistics', 'geometry', 'labs']);
const TRANSFER_TARGETS = new Set(['calculate', 'equation']);
const CORE_DRAFT_MODES = new Set(['geometry', 'trigonometry', 'statistics']);
/** Typed answers derive editor and clipboard transfer from their own typed authority, never from actions. */
const TYPED_KINDS = new Set(['special-function-expression', 'rational-antiderivative', 'exponential-antiderivative', 'non-elementary', 'equation-outcome']);

export type CanonicalRuntimeOutcomeValidationFailure = {
  reason:
    | 'invalid-outcome'
    | 'invalid-document'
    | 'invalid-action'
    | 'action-version-mismatch'
    | 'invalid-advisories'
    | StructuredValueInspectionFailure['reason'];
  message: string;
  path?: string;
  documentFailure?: CanonicalResultValidationFailure;
};

export type ValidatedCanonicalRuntimeOutcome = {
  value: CanonicalRuntimeOutcome;
  nodeCount: number;
  depth: number;
  byteLength: number;
};

export type CanonicalRuntimeOutcomeValidation =
  | { ok: true; validated: ValidatedCanonicalRuntimeOutcome }
  | { ok: false; failure: CanonicalRuntimeOutcomeValidationFailure };
type Failure = Extract<CanonicalRuntimeOutcomeValidation, { ok: false }>;

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function hasOnlyKeys(value: Record<string, unknown>, keys: readonly string[]) {
  const allowed = new Set(keys);
  return Object.keys(value).every((key) => allowed.has(key));
}

function fail(reason: CanonicalRuntimeOutcomeValidationFailure['reason'], message: string, path?: string): Failure {
  return { ok: false, failure: { reason, message, ...(path ? { path } : {}) } };
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((entry) => typeof entry === 'string');
}

function validatePrompt(value: Record<string, unknown>): CanonicalRuntimeOutcomeValidation {
  if (!hasOnlyKeys(value, ['kind', 'title', 'message', 'targetMode', 'carryLatex', 'warnings', 'runtimeAdvisories'])) {
    return fail('invalid-outcome', 'Prompt outcomes contain only declared control fields.', '$');
  }
  if (
    typeof value.title !== 'string'
    || value.title.trim().length === 0
    || typeof value.message !== 'string'
    || typeof value.carryLatex !== 'string'
    || !MODE_IDS.has(String(value.targetMode))
    || !isStringArray(value.warnings)
  ) {
    return fail('invalid-outcome', 'Prompt outcome shape is invalid.', '$');
  }
  if (value.runtimeAdvisories !== undefined && !validateRuntimeAdvisories(value.runtimeAdvisories)) {
    return fail('invalid-advisories', 'Prompt runtime advisories are invalid.', '$.runtimeAdvisories');
  }
  return { ok: true, validated: { value: value as PromptOutcome, nodeCount: 0, depth: 0, byteLength: 0 } };
}

function validateAction(value: unknown, index: number): { ok: true; value: CurrentCanonicalRuntimeAction } | Failure {
  const path = `$.actions[${index}]`;
  if (!isRecord(value)) return fail('invalid-action', 'Runtime actions must be typed plain objects.', path);
  if (value.version !== 7) {
    return fail('action-version-mismatch', 'Current canonical documents require version 7 runtime actions.', `${path}.version`);
  }
  if (!hasOnlyKeys(value, value.kind === 'send' ? ['version', 'kind', 'target', 'math'] : ['version', 'kind', 'mode', 'math'])) {
    return fail('invalid-action', 'Runtime action shape is invalid.', path);
  }
  if (value.kind === 'send' && !TRANSFER_TARGETS.has(String(value.target))) {
    return fail('invalid-action', 'Send actions require a supported target.', `${path}.target`);
  }
  if (value.kind === 'load-core-draft' && !CORE_DRAFT_MODES.has(String(value.mode))) {
    return fail('invalid-action', 'Core-draft actions require a supported mode.', `${path}.mode`);
  }
  if (value.kind !== 'send' && value.kind !== 'load-core-draft') {
    return fail('invalid-action', `Unsupported runtime action kind: ${String(value.kind)}.`, `${path}.kind`);
  }
  // The action's math is checked as the primary of a one-value document.
  const math = validateCanonicalResultDocument({
    version: 7, outcomeKind: 'success', title: 'Runtime action', primary: { kind: 'math', value: value.math }, warnings: [],
  });
  const primary = math.ok ? math.validated.value.primary : undefined;
  if (!math.ok || primary?.kind !== 'math') {
    return fail('invalid-action', math.ok ? 'Runtime action math is missing.' : math.failure.message, `${path}.math`);
  }
  const action = value.kind === 'send'
    ? { version: 7 as const, kind: 'send' as const, target: value.target as 'calculate' | 'equation', math: primary.value }
    : { version: 7 as const, kind: 'load-core-draft' as const, mode: value.mode as 'geometry' | 'trigonometry' | 'statistics', math: primary.value };
  return { ok: true, value: action };
}

export function validateCanonicalRuntimeOutcome(input: unknown): CanonicalRuntimeOutcomeValidation {
  const inspection = inspectJsonCompatibleStructuredValue(input, {
    label: 'Canonical runtime outcome',
    maxNodes: CANONICAL_RUNTIME_OUTCOME_MAX_NODES,
    maxDepth: CANONICAL_RUNTIME_OUTCOME_MAX_DEPTH,
    maxBytes: CANONICAL_RUNTIME_OUTCOME_MAX_BYTES,
  });
  if (!inspection.ok) return { ok: false, failure: inspection.failure };

  const value = JSON.parse(inspection.serialized) as unknown;
  if (!isRecord(value) || typeof value.kind !== 'string') {
    return fail('invalid-outcome', 'Canonical runtime outcome shape is invalid.', '$');
  }
  if (value.kind === 'prompt') {
    const prompt = validatePrompt(value);
    return prompt.ok ? { ok: true, validated: { ...prompt.validated, ...inspection } } : prompt;
  }
  if (!['success', 'error'].includes(value.kind) || !hasOnlyKeys(value, ['kind', 'canonicalResult', 'actions', 'runtimeAdvisories'])) {
    return fail('invalid-outcome', 'Result outcomes contain only canonical result authority and transient runtime fields.', '$');
  }
  const document = validateCanonicalResultDocument(value.canonicalResult);
  if (!document.ok) {
    return {
      ok: false,
      failure: {
        reason: 'invalid-document',
        message: document.failure.message,
        path: document.failure.path ? `$.canonicalResult${document.failure.path.slice(1)}` : '$.canonicalResult',
        documentFailure: document.failure,
      },
    };
  }
  const doc = document.validated.value;
  if (doc.outcomeKind !== value.kind) {
    return fail('invalid-outcome', 'Runtime kind must match the canonical result document outcome kind.', '$.kind');
  }
  if (value.runtimeAdvisories !== undefined && !validateRuntimeAdvisories(value.runtimeAdvisories)) {
    return fail('invalid-advisories', 'Runtime advisories are invalid.', '$.runtimeAdvisories');
  }
  let actions: CurrentCanonicalRuntimeAction[] | undefined;
  if (value.actions !== undefined) {
    if (doc.integrationRestrictions !== undefined || TYPED_KINDS.has(doc.primary?.kind ?? '')) {
      return fail('invalid-action', 'Typed formal results derive editor and clipboard transfer from typed expression authority.', '$.actions');
    }
    if (!Array.isArray(value.actions) || value.actions.length > CANONICAL_RUNTIME_OUTCOME_MAX_ACTIONS) {
      return fail('invalid-action', `Runtime outcomes support at most ${CANONICAL_RUNTIME_OUTCOME_MAX_ACTIONS} actions.`, '$.actions');
    }
    actions = [];
    for (const [index, action] of value.actions.entries()) {
      const checked = validateAction(action, index);
      if (!checked.ok) return checked;
      actions.push(checked.value);
    }
  }
  const outcome: CurrentCanonicalRuntimeResult = {
    kind: value.kind as 'success' | 'error',
    canonicalResult: doc,
    ...(actions ? { actions } : {}),
    ...(value.runtimeAdvisories ? { runtimeAdvisories: value.runtimeAdvisories as RuntimeAdvisories } : {}),
  };
  return { ok: true, validated: { value: outcome, nodeCount: inspection.nodeCount, depth: inspection.depth, byteLength: inspection.byteLength } };
}

export function requireCanonicalRuntimeOutcome(input: unknown): CanonicalRuntimeOutcome {
  const validation = validateCanonicalRuntimeOutcome(input);
  if (!validation.ok) {
    throw new Error(`Canonical runtime outcome rejected ${validation.failure.reason}: ${validation.failure.message}`);
  }
  return validation.validated.value;
}

/** A checked runtime result for a current canonical document. */
export function createCanonicalRuntimeResult(
  canonicalResult: CanonicalResultDocument,
  options: { actions?: readonly CurrentCanonicalRuntimeAction[]; runtimeAdvisories?: RuntimeAdvisories } = {},
): CurrentCanonicalRuntimeResult {
  return requireCanonicalRuntimeOutcome({
    kind: canonicalResult.outcomeKind,
    canonicalResult,
    ...(options.actions?.length ? { actions: [...options.actions] } : {}),
    ...(options.runtimeAdvisories ? { runtimeAdvisories: options.runtimeAdvisories } : {}),
  }) as CurrentCanonicalRuntimeResult;
}
