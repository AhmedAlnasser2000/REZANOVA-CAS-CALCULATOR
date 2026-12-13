// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { EngineHost } from './host';

/** A minimal module in the raw-export convention (prefix `t`): `t_solve` answers "ok"; with `preview`, it first hands
 * "hi" to the imported `env.t_preview`. Built byte by byte, so the host is tested without the Rust toolchain. */
function module(preview: boolean): WebAssembly.Module {
  const leb = (n: number) => { const out: number[] = []; do { let b = n & 0x7f; n >>>= 7; if (n) b |= 0x80; out.push(b); } while (n); return out; };
  const vec = (items: number[][]) => [...leb(items.length), ...items.flat()];
  const name = (s: string) => [...leb(s.length), ...new TextEncoder().encode(s)];
  const section = (id: number, body: number[]) => [id, ...leb(body.length), ...body];
  const types = [[0x60, 0, 1, 0x7f], [0x60, 2, 0x7f, 0x7f, 1, 0x7f], [0x60, 1, 0x7f, 1, 0x7f], [0x60, 2, 0x7f, 0x7f, 0]];
  const imports = [[...name('env'), ...name('memory'), 2, 0, 1]];
  if (preview) imports.push([...name('env'), ...name('t_preview'), 0, 3]);
  const base = preview ? 1 : 0;
  const exported = ['t_build', 't_out_ptr', 't_out_len', 't_solve', 't_alloc', 't_free'];
  const body = (code: number[]) => [...leb(code.length + 2), 0, ...code, 0x0b];
  // "ok" at 0, "hi" at 2; the output is always "ok".
  const solve = preview ? [0x41, 2, 0x41, 2, 0x10, 0, 0x41, 0] : [0x41, 0];
  const bytes = [
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
    ...section(1, vec(types)),
    ...section(2, vec(imports)),
    ...section(3, vec([[0], [0], [0], [1], [2], [3]])),
    ...section(7, vec(exported.map((n, i) => [...name(n), 0, ...leb(base + i)]))),
    ...section(10, vec([body([0x41, 0]), body([0x41, 0]), body([0x41, 2]), body(solve), body([0x41, 16]), body([])])),
    ...section(11, vec([[0, 0x41, 0, 0x0b, ...name('okhi')]])),
  ];
  return new WebAssembly.Module(new Uint8Array(bytes));
}

describe('the engine host (W0C-1 PORT1, PORT2b)', () => {
  it("hands a call's preview to its listener during the call, before the answer", () => {
    const host = new EngineHost(module(true), 1, 2, 't', ['solve']);
    const heard: string[] = [];
    const outcome = host.call('solve', 'x', text => heard.push(text));
    expect(heard).toEqual(['hi']);
    expect(outcome).toEqual({ kind: 'answer', status: 0, text: 'ok' });
    // Without a listener the preview is dropped; a later call's listener hears only its own.
    expect(host.call('solve', 'x')).toEqual({ kind: 'answer', status: 0, text: 'ok' });
    const again: string[] = [];
    host.call('solve', 'y', text => again.push(text));
    expect(again).toEqual(['hi']);
    expect(heard).toEqual(['hi']);
  });

  it('loads a module without the preview import, which hands over nothing', () => {
    const m = module(false);
    expect(WebAssembly.Module.imports(m).map(i => i.name)).toEqual(['memory']);
    const host = new EngineHost(m, 1, 2, 't', ['solve']);
    const heard: string[] = [];
    expect(host.call('solve', 'x', text => heard.push(text))).toEqual({ kind: 'answer', status: 0, text: 'ok' });
    expect(heard).toEqual([]);
  });
});
