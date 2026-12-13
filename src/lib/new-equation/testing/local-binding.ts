// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// TEST CODE ONLY: the problem reader's binding on the calling thread, for Node and jsdom tests (they have no workers).
// It reads the module `npm run build:input-wasm` built, synchronously.
import { readFileSync } from 'node:fs';
import { createBinder } from '../../input-language/binder';
import { INPUT_WASM_PATH } from '../../input-language/binder-node';
import { lowerProblem } from '../bridge';
import type { LocalBinding } from '../problem-reader';

let binding: LocalBinding | undefined;

export function localBinding(): LocalBinding {
  if (binding) return binding;
  const binder = createBinder(new WebAssembly.Instance(new WebAssembly.Module(readFileSync(INPUT_WASM_PATH)), {}));
  binding = {
    meanings: binder.meanings,
    read: rows => {
      try {
        const problem = binder.bind(rows);
        return { kind: 'ok', problem, lowered: lowerProblem(problem), build: binder.build };
      } catch (e) {
        return { kind: 'failed', message: `These rows could not be read (${e instanceof Error ? e.message : String(e)}).` };
      }
    },
  };
  return binding;
}
