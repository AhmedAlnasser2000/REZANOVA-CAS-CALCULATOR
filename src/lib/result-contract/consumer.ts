// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalRuntimeOutcome } from '../../types/calculator';
import { validateCanonicalResultDocument } from './current';
import {
  normalizeCanonicalResultDocument,
  canUseOrdinaryReadModel,
  type NormalizedCanonicalResult,
} from './normalized-result';

export type {
  CanonicalResultPresentation,
  CanonicalResultPresentationDetailPart,
  CanonicalResultSemantics,
} from './normalized-result';

export type CanonicalResultConsumerFailure = {
  reason: 'prompt-outcome' | 'missing-document' | 'invalid-document' | 'unsupported-semantics';
  message: string;
};

export type CanonicalResultConsumerResolution =
  | {
      ok: true;
      source: 'native';
      rawDocument: NormalizedCanonicalResult['rawDocument'];
      presentation: NormalizedCanonicalResult['presentation'];
      semantics: NormalizedCanonicalResult['semantics'];
    }
  | {
      ok: false;
      failure: CanonicalResultConsumerFailure;
    };

/**
 * A runtime outcome's result read through the generic read model: the current (schema 7) document validated, then
 * normalized. Prompts, invalid documents and answer kinds with their own workspace read model are refused with a
 * reason. (The typed dispatcher for owned answer kinds is `resolveCanonicalResultForConsumer` in `./current`.)
 */
export function readCanonicalRuntimeResult(
  outcome: CanonicalRuntimeOutcome,
): CanonicalResultConsumerResolution {
  if (outcome.kind === 'prompt') {
    return {
      ok: false,
      failure: {
        reason: 'prompt-outcome',
        message: 'Prompt outcomes are control flow, not canonical results.',
      },
    };
  }

  if (!outcome.canonicalResult) {
    return {
      ok: false,
      failure: {
        reason: 'missing-document',
        message: 'Semantic result consumers require a native canonical result document.',
      },
    };
  }

  const validation = validateCanonicalResultDocument(outcome.canonicalResult);
  if (!validation.ok) {
    return {
      ok: false,
      failure: {
        reason: 'invalid-document',
        message: validation.failure.message,
      },
    };
  }
  const document = validation.validated.value;
  if (document.outcomeKind !== outcome.kind) {
    return {
      ok: false,
      failure: {
        reason: 'invalid-document',
        message: 'Runtime kind must match the canonical result document outcome kind.',
      },
    };
  }
  if (!canUseOrdinaryReadModel(document)) {
    return {
      ok: false,
      failure: {
        reason: 'unsupported-semantics',
        message: 'Use the typed workspace read model; generic answer reuse does not support this answer or its restrictions.',
      },
    };
  }
  return {
    ok: true,
    source: 'native',
    ...normalizeCanonicalResultDocument(document),
  };
}
