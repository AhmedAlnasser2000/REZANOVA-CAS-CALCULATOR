import { createId } from '../logic/appUtils';
import type {
  CanonicalRuntimeOutcome,
  AnswerDomain,
  HistoryEntry,
  ModeId,
  SolutionKind,
  TableResponse,
  VariableSubstitutionSnapshot,
} from '../../types/calculator';
import {
  resolveCanonicalResultForConsumer,
  type CanonicalResultPresentation,
} from '../../lib/result-contract/consumer';

type SuccessfulCanonicalOutcome = Extract<CanonicalRuntimeOutcome, { kind: 'success' }>;

export type CommitHistoryDisplayContext = Partial<Pick<
  HistoryEntry,
  | 'calculusScreen'
  | 'calculusSeed'
  | 'runtimeElapsedMs'
>> & {
  answerDomain?: AnswerDomain;
  historyTicketId?: string | null;
  historyLaunchOrder?: number;
  solutionKind?: SolutionKind;
  suppressDisplayCommit?: boolean;
  suppressWorkspaceDisplayCommit?: boolean;
  tableResponse?: TableResponse;
  variableSubstitutions?: VariableSubstitutionSnapshot[];
};

export type BuildHistoryDisplayEntryOptions = {
  outcome: SuccessfulCanonicalOutcome;
  inputLatex: string;
  mode: ModeId;
  context: CommitHistoryDisplayContext;
  currentCalculusHistoryContext: () => Partial<HistoryEntry>;
};

export type HistoryResultReadModel = {
  source: 'structured';
  sourceVersion: 1 | 2 | 3 | 4 | 7;
  outcome: SuccessfulCanonicalOutcome;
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
  const resolution = resolveCanonicalResultForConsumer(outcome);
  if (resolution.ok && resolution.presentation.outcomeKind === 'success') {
    const { presentation, semantics } = resolution;
    return {
      source: 'structured',
      sourceVersion: resolution.sourceVersion,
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
  throw new Error('History entry requires a valid canonical result document.');
}

export function buildHistoryDisplayEntry({
  outcome,
  inputLatex,
  mode,
  context,
  currentCalculusHistoryContext,
}: BuildHistoryDisplayEntryOptions): HistoryEntry {
  const resultDocument = resolveCanonicalResultForConsumer(outcome);
  if (!resultDocument.ok || resultDocument.presentation.outcomeKind !== 'success') {
    throw new Error('History success entries require native canonical result authority.');
  }

  return {
    id: createId(),
    mode: mode,
    inputLatex,
    resultDocument: resultDocument.rawDocument,
    ...(mode === 'calculus'
      ? {
          ...currentCalculusHistoryContext(),
          ...(context.calculusScreen ? { calculusScreen: context.calculusScreen } : {}),
          ...(context.calculusSeed ? { calculusSeed: context.calculusSeed } : {}),
        }
      : {}),
    ...(context.historyLaunchOrder !== undefined
      ? { historyLaunchOrder: context.historyLaunchOrder }
      : {}),
    ...(context.runtimeElapsedMs !== undefined
      ? { runtimeElapsedMs: context.runtimeElapsedMs }
      : {}),
    timestamp: new Date().toISOString(),
  };
}
