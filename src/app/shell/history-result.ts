// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  AnswerDomain,
  CanonicalRuntimeOutcome,
  HistoryEntry,
  SolutionKind,
  TableResponse,
} from '../../types/calculator';
import {
  readCanonicalRuntimeResult,
  type CanonicalResultPresentation,
} from '../../lib/result-contract/consumer';

type SuccessfulCanonicalOutcome = Extract<CanonicalRuntimeOutcome, { kind: 'success' }>;

/** Shown for a stored answer of a kind with its own workspace read model (an Equation outcome, a typed antiderivative). */
export const HISTORY_RESULT_NOT_SHOWN = "This result can't be shown in History yet.";

/**
 * A saved History entry read for the History page. `unsupported` is a current (schema 7) answer whose kind the generic
 * read model does not show: the row keeps its input and replay, with a notice in place of the answer.
 */
export type HistoryResultReadModel = {
  source: 'structured' | 'unsupported';
  outcome: SuccessfulCanonicalOutcome;
  notice?: string;
  title: string;
  primaryLatex?: string;
  resolvedInputLatex?: string;
  approxText?: string;
  answerDomain?: AnswerDomain;
  solutionKind?: SolutionKind;
  supplementLatex: string[];
  detailSearchText: string[];
  warnings: string[];
  tableResponse?: TableResponse;
};

function canonicalDetailSearchText(
  details: CanonicalResultPresentation['details'],
) {
  return details?.flatMap((section) => [
    section.title,
    ...section.lines.map((line) => line.map((part) =>
      part.kind === 'math' ? part.latex : part.text).join('')),
  ]) ?? [];
}

function canonicalTableResponse(
  presentation: {
    outcomeKind: 'success' | 'error';
    error?: string;
    warnings: string[];
    table?: { headers: string[]; rows: Array<{ x: string; primary: string; secondary?: string }> };
  },
): TableResponse | undefined {
  if (!presentation.table) return undefined;
  return {
    headers: [...presentation.table.headers],
    rows: presentation.table.rows.map((row) => ({
      x: row.x,
      primary: row.primary,
      ...(row.secondary ? { secondary: row.secondary } : {}),
    })),
    warnings: [...presentation.warnings],
    ...(presentation.outcomeKind === 'error' && presentation.error
      ? { error: presentation.error }
      : {}),
  };
}

export function readHistoryResult(entry: HistoryEntry): HistoryResultReadModel {
  const outcome = {
    kind: 'success',
    canonicalResult: entry.resultDocument,
  } as SuccessfulCanonicalOutcome;
  const resolution = readCanonicalRuntimeResult(outcome);
  if (resolution.ok && resolution.presentation.outcomeKind === 'success') {
    const { presentation, semantics } = resolution;
    return {
      source: 'structured',
      outcome,
      title: presentation.title,
      primaryLatex: presentation.primaryLatex,
      resolvedInputLatex: presentation.requestLatex,
      approxText: presentation.approximations?.primary,
      answerDomain: semantics.metadata?.answerDomain,
      solutionKind: semantics.metadata?.solutionKind,
      supplementLatex: presentation.supplements ?? [],
      detailSearchText: canonicalDetailSearchText(presentation.details),
      warnings: [...presentation.warnings],
      tableResponse: canonicalTableResponse(presentation),
    };
  }
  if (!resolution.ok && resolution.failure.reason === 'unsupported-semantics') {
    return {
      source: 'unsupported',
      outcome,
      notice: HISTORY_RESULT_NOT_SHOWN,
      title: entry.resultDocument.title,
      supplementLatex: [],
      detailSearchText: [],
      warnings: [...entry.resultDocument.warnings],
    };
  }
  throw new Error('History entry requires a valid canonical result document.');
}
