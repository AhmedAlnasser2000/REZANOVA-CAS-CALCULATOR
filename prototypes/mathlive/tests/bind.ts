// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Binds rows through the input language's WebAssembly module (plain build) in the test process, so a check can
// confirm that the LaTeX a field produced reads as intended. Build the module first (npm run test:mathlive-ext does).
import type { BoundProblem, RowInput } from '../../../src/lib/input-language/contract';
import { nodeBinder } from '../../../src/lib/input-language/binder-node';

export async function bindRows(rows: readonly RowInput[]): Promise<BoundProblem> {
  return (await nodeBinder()).bind(rows);
}
