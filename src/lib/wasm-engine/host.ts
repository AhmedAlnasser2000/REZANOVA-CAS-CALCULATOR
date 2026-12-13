// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The engine loader's worker side (W0C-1 PORT1; spec §6–§7): one instance of an engine module in its own memory with
 * the workspace's maximum, called through the raw-export convention `<prefix>_alloc`, `<prefix>_free`,
 * `<prefix>_out_ptr`, `<prefix>_out_len`, `<prefix>_build` and `<prefix>_out_of_memory`. A trap is typed: the memory
 * stop when the module's allocator recorded a failed allocation, a crash otherwise. A host that trapped is dead.
 *
 * A module may import `env.<prefix>_preview(ptr, len)` (W0C-1 PORT2b): during a call it hands over UTF-8 text that
 * arrives before the call's answer (Equation's preview), which the host decodes and passes to that call's listener.
 * No maths happens here; the text is passed on as it is.
 *
 * Only the workspace's callable names can be called. The call table is built once from the instance's own exports, so
 * no export is ever looked up by a name that arrived in a message (CodeQL, W0C-1 PORT2a).
 */

export type EngineOutcome =
  | { readonly kind: 'answer'; readonly status: number; readonly text: string }
  | { readonly kind: 'memory' }
  | { readonly kind: 'crash'; readonly message: string; readonly build: string };

type EngineFunction = (...args: number[]) => number;

/** The functions the loader itself calls on every engine module. */
const INTERNAL = new Set(['alloc', 'free', 'out_ptr', 'out_len', 'build', 'out_of_memory']);

export class EngineHost {
  readonly build: string;
  #dead = false;
  readonly #memory: WebAssembly.Memory;
  /** The loader's own functions and the callable ones, by name without the prefix. */
  readonly #functions: ReadonlyMap<string, EngineFunction>;
  readonly #callable: ReadonlySet<string>;
  /** The current call's preview listener. */
  #listener: ((text: string) => void) | undefined;

  /** `callable`: the names (without the prefix) the workspace's pages may call, as `solve`. */
  constructor(module: WebAssembly.Module, initialPages: number, maximumPages: number, prefix: string, callable: readonly string[]) {
    if (maximumPages < initialPages) throw new Error('the memory maximum is below what the module needs');
    this.#memory = new WebAssembly.Memory({ initial: initialPages, maximum: maximumPages });
    const preview = (ptr: number, len: number) => {
      // Decoded at once: the bytes are valid only during the import call.
      const text = new TextDecoder().decode(new Uint8Array(this.#memory.buffer, ptr, len));
      this.#listener?.(text);
    };
    // The listener goes only to a module that imports it, under the one name the convention allows.
    const listener = `${prefix}_preview`;
    const wants = WebAssembly.Module.imports(module).some(i => i.module === 'env' && i.kind === 'function' && i.name === listener);
    const env = Object.fromEntries<WebAssembly.ImportValue>(wants ? [['memory', this.#memory], [listener, preview]] : [['memory', this.#memory]]);
    const instance = new WebAssembly.Instance(module, { env });
    this.#callable = new Set(callable.filter(name => !INTERNAL.has(name)));
    const functions = new Map<string, EngineFunction>();
    for (const [name, value] of Object.entries(instance.exports)) {
      const short = name.startsWith(`${prefix}_`) ? name.slice(prefix.length + 1) : undefined;
      if (short !== undefined && typeof value === 'function' && (INTERNAL.has(short) || this.#callable.has(short))) functions.set(short, value as EngineFunction);
    }
    this.#functions = functions;
    const built = this.#invoke('build');
    this.build = built.kind === 'answer' ? built.text : 'unknown build';
  }

  get dead(): boolean { return this.#dead; }

  #fn(name: string): EngineFunction {
    const f = this.#functions.get(name);
    if (!f) throw new Error(`the engine module has no ${name}`);
    return f;
  }

  #output(): string {
    const ptr = this.#fn('out_ptr')(), len = this.#fn('out_len')();
    return new TextDecoder().decode(new Uint8Array(this.#memory.buffer, ptr, len));
  }

  /**
   * Calls `<prefix>_<name>` for a callable `name`: with an input, `(ptr, len) → status`; without, `() → status`.
   * `onPreview` hears the text the module hands over during the call, before its answer.
   */
  call(name: string, input?: string, onPreview?: (text: string) => void): EngineOutcome {
    if (!this.#callable.has(name)) throw new Error(`the engine does not offer ${name}`);
    this.#listener = onPreview;
    try {
      return this.#invoke(name, input);
    } finally {
      this.#listener = undefined;
    }
  }

  #invoke(name: string, input?: string): EngineOutcome {
    if (this.#dead) throw new Error('the engine trapped before; start a new worker');
    try {
      if (input === undefined) {
        const status = this.#fn(name)();
        return { kind: 'answer', status, text: this.#output() };
      }
      const bytes = new TextEncoder().encode(input);
      const ptr = this.#fn('alloc')(bytes.length);
      new Uint8Array(this.#memory.buffer, ptr, bytes.length).set(bytes);
      const status = this.#fn(name)(ptr, bytes.length);
      const text = this.#output();
      this.#fn('free')(ptr, bytes.length);
      return { kind: 'answer', status, text };
    } catch (e) {
      if (!(e instanceof WebAssembly.RuntimeError)) throw e;
      this.#dead = true;
      let outOfMemory = false;
      try { outOfMemory = this.#fn('out_of_memory')() === 1; } catch { /* the flag is unreadable: a crash */ }
      return outOfMemory ? { kind: 'memory' } : { kind: 'crash', message: e.message, build: this.build ?? 'unknown build' };
    }
  }
}
