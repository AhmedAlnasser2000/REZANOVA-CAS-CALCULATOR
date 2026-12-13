// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The input language's WebAssembly module in the prototype page (plain build), through the app's own loader and the
// strict decoder of contract version 2 (W0B-1 WIRING1 moved both into src/lib/input-language/).
import wasmUrl from '../../src/lib/input-language/generated/rezanova-input.wasm?url';
import { loadBinder as load, type Binder } from '../../src/lib/input-language/binder';

export type { Binder };

export function loadBinder(): Promise<Binder> {
  return load(wasmUrl);
}
