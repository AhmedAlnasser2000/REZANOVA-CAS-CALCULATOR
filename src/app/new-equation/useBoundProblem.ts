// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { useEffect, useReducer, useState } from 'react';
import type { RowInput } from '../../lib/input-language/contract';
import { problemReader, type ProblemReader, type ProblemReading } from '../../lib/new-equation/problem-reader';

/** Quiet time after the last keystroke before changed rows are read (the prototype's pace, W0A-5). */
export const PROBLEM_READ_DEBOUNCE_MS = 120;

export interface BoundRows {
  /** The rows' reading, or undefined while they are being read. */
  readonly current: ProblemReading | undefined;
  /** The latest reading that succeeded, standing in while the rows are read (chips, names and notes stay put). */
  readonly settled: Extract<ProblemReading, { kind: 'ok' }> | undefined;
  /** The rows `settled` was read from, so its notes can follow their rows after an insertion or a removal. */
  readonly settledRows: readonly RowInput[] | undefined;
  readonly reading: boolean;
  /** Why rows cannot be read at all (the module did not start). */
  readonly failure: string | undefined;
}

/**
 * A tab's rows as the input binder reads them (W0B-1 WIRING1): off the main thread, after a short pause in typing;
 * nothing is read during render.
 */
export function useBoundProblem(owner: string, rows: readonly RowInput[], reader: ProblemReader = problemReader): BoundRows {
  const [, refresh] = useReducer((n: number) => n + 1, 0);
  const [last, setLast] = useState<{ reading: Extract<ProblemReading, { kind: 'ok' }>; rows: readonly RowInput[] } | undefined>(undefined);
  const key = JSON.stringify(rows);

  useEffect(() => reader.subscribe(refresh), [reader]);
  useEffect(() => {
    const t = setTimeout(() => reader.want(owner, JSON.parse(key) as RowInput[]), PROBLEM_READ_DEBOUNCE_MS);
    return () => clearTimeout(t);
  }, [reader, owner, key]);
  useEffect(() => () => reader.release(owner), [reader, owner]);

  const current = reader.peek(rows);
  // Readings are cached objects, so an unchanged one compares equal and this settles at once.
  if (current?.kind === 'ok' && current !== last?.reading) setLast({ reading: current, rows });
  const settled = current?.kind === 'ok' ? { reading: current, rows } : last;
  return { current, settled: settled?.reading, settledRows: settled?.rows, reading: current === undefined, failure: reader.failure };
}
