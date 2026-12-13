// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalResultDocument, HistoryEntry } from '../types/calculator';
import type { CanonicalResultSemanticMetadata } from '../types/calculator/canonical-result-common';
import { fixtureMath } from './canonical-result-current-fixture';

export { fixtureMath };

/** History fixtures in the current result format (schema 7). */
export type HistoryResultDocumentOptions = {
  title?: string;
  primaryLatex?: string;
  metadata?: CanonicalResultSemanticMetadata;
  overrides?: Partial<CanonicalResultDocument>;
};

export function historyResultDocument(
  primaryLatex = '1',
  options: HistoryResultDocumentOptions = {},
): CanonicalResultDocument {
  return {
    version: 7,
    outcomeKind: 'success',
    title: options.title ?? 'Result',
    primary: { kind: 'math', value: fixtureMath(options.primaryLatex ?? primaryLatex) },
    warnings: [],
    ...(options.metadata ? { metadata: options.metadata } : {}),
    ...options.overrides,
  };
}

/** A detail section given as rendered lines, the way the History tests describe them. */
export type HistoryFixtureDetailSection = {
  title: string;
  lines: string[];
  lineKind?: 'math' | 'text';
  lineKinds?: Array<'math' | 'text'>;
  lineParts?: Array<Array<{ kind: 'math'; latex: string } | { kind: 'text'; text: string }> | undefined>;
};

export type HistoryFixtureSystemReadback = {
  variablesLatex: string[];
  rows: Array<{ valuesLatex: string[]; approxText?: string }>;
  label?: string;
  source?: string;
};

export type HistoryEntryFixtureInput = Partial<Omit<HistoryEntry, 'resultDocument'>> & {
  resultDocument?: CanonicalResultDocument;
  resolvedInputLatex?: string;
  resultLatex?: string;
  exactSupplementLatex?: string[];
  approxText?: string;
  detailSections?: HistoryFixtureDetailSection[];
  systemReadback?: HistoryFixtureSystemReadback;
  answerDomain?: CanonicalResultSemanticMetadata['answerDomain'];
  solutionKind?: CanonicalResultSemanticMetadata['solutionKind'];
  variableSubstitutions?: Array<{ name: string; valueLatex: string; numericValue: number }>;
};

export function historyEntryFixture(input: HistoryEntryFixtureInput = {}): HistoryEntry {
  const {
    resolvedInputLatex,
    resultLatex = '1',
    exactSupplementLatex,
    approxText,
    detailSections,
    systemReadback,
    answerDomain,
    solutionKind,
    variableSubstitutions,
    resultDocument,
    ...current
  } = input;
  const metadata: CanonicalResultSemanticMetadata = {
    ...(resolvedInputLatex ? { resolvedInput: fixtureMath(resolvedInputLatex) } : {}),
    ...(answerDomain ? { answerDomain } : {}),
    ...(solutionKind ? { solutionKind } : {}),
    ...(variableSubstitutions?.length
      ? {
          variableSubstitutions: variableSubstitutions.map((substitution) => ({
            name: substitution.name,
            value: fixtureMath(substitution.valueLatex),
            numericValue: substitution.numericValue,
          })),
        }
      : {}),
  };

  return {
    id: 'history.fixture',
    mode: 'calculate',
    inputLatex: '1',
    timestamp: '2026-07-13T00:00:00.000Z',
    ...current,
    resultDocument: resultDocument ?? historyResultDocument(resultLatex, {
      title: 'History',
      metadata: Object.keys(metadata).length > 0 ? metadata : undefined,
      overrides: {
        ...(exactSupplementLatex?.length
          ? {
              supplements: exactSupplementLatex.map((latex) => ({
                role: 'general' as const,
                presentationLatex: latex,
                math: fixtureMath(latex),
              })),
            }
          : {}),
        ...(approxText ? { approximations: { primary: approxText } } : {}),
        ...(detailSections?.length
          ? {
              details: detailSections.map((section) => ({
                title: section.title,
                lines: section.lines.map((line, index) => {
                  const parts = section.lineParts?.[index];
                  if (parts) {
                    return parts.map((part) => part.kind === 'math'
                      ? { kind: 'math' as const, math: fixtureMath(part.latex) }
                      : { kind: 'text' as const, text: part.text });
                  }
                  return section.lineKinds?.[index] === 'text' || section.lineKind === 'text'
                    ? [{ kind: 'text' as const, text: line }]
                    : [{ kind: 'math' as const, math: fixtureMath(line) }];
                }),
              })),
            }
          : {}),
        ...(systemReadback
          ? {
              systemReadback: {
                variables: systemReadback.variablesLatex.map(fixtureMath),
                rows: systemReadback.rows.map((row) => ({
                  values: row.valuesLatex.map(fixtureMath),
                  ...(row.approxText ? { approxText: row.approxText } : {}),
                })),
                ...(systemReadback.label ? { label: systemReadback.label } : {}),
                ...(systemReadback.source ? { source: systemReadback.source } : {}),
              },
            }
          : {}),
      },
    }),
  };
}
