// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Reads a tab's rows off the main thread (W0B-1 WIRING1): the input binder's WebAssembly module binds them, and the
// bridge turns the bound problem into solver rows. One problem per message, answered with its id.
import wasmUrl from '../input-language/generated/rezanova-input.wasm?url';
import { loadBinder, type Binder } from '../input-language/binder';
import type { RowInput } from '../input-language/contract';
import { lowerProblem } from './bridge';
import type { ProblemReading, ProblemWorkerReply } from './problem-reader';

let binder: Promise<Binder> | undefined;
let sentMeanings = false;
const reply = (message: ProblemWorkerReply) => self.postMessage(message);
const reason = (e: unknown) => (e instanceof Error ? e.message : String(e));

self.onmessage = async (event: MessageEvent<{ id: number; rows: RowInput[] }>) => {
  const { id, rows } = event.data;
  let module: Binder;
  try {
    module = await (binder ??= loadBinder(wasmUrl));
  } catch (e) {
    binder = undefined;
    reply({ id, fatal: true, reading: { kind: 'failed', message: `The input reader could not start (${reason(e)}).` } });
    return;
  }
  let reading: ProblemReading;
  try {
    const problem = module.bind(rows);
    reading = { kind: 'ok', problem, lowered: lowerProblem(problem), build: module.build };
  } catch (e) {
    reading = { kind: 'failed', message: `These rows could not be read (${reason(e)}).` };
  }
  reply({ id, reading, ...(sentMeanings ? {} : { meanings: module.meanings }) });
  sentMeanings = true;
};
