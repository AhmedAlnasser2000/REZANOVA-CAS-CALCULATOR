/**
 * The engine loader's worker side (W0C-1 PORT1; spec §6–§7): one instance of an engine module in its own memory with
 * the workspace's maximum, called through the raw-export convention `<prefix>_alloc`, `<prefix>_free`,
 * `<prefix>_out_ptr`, `<prefix>_out_len`, `<prefix>_build` and `<prefix>_out_of_memory`. A trap is typed: the memory
 * stop when the module's allocator recorded a failed allocation, a crash otherwise. A host that trapped is dead.
 */

export type EngineOutcome =
  | { readonly kind: 'answer'; readonly status: number; readonly text: string }
  | { readonly kind: 'memory' }
  | { readonly kind: 'crash'; readonly message: string; readonly build: string };

type Exports = Record<string, (...args: number[]) => number>;

export class EngineHost {
  readonly build: string;
  #dead = false;
  readonly #memory: WebAssembly.Memory;
  readonly #exports: Exports;
  readonly #prefix: string;

  constructor(module: WebAssembly.Module, initialPages: number, maximumPages: number, prefix: string) {
    if (maximumPages < initialPages) throw new Error('the memory maximum is below what the module needs');
    this.#memory = new WebAssembly.Memory({ initial: initialPages, maximum: maximumPages });
    const instance = new WebAssembly.Instance(module, { env: { memory: this.#memory } });
    this.#exports = instance.exports as unknown as Exports;
    this.#prefix = prefix;
    const built = this.call('build');
    this.build = built.kind === 'answer' ? built.text : 'unknown build';
  }

  get dead(): boolean { return this.#dead; }

  #fn(name: string): (...args: number[]) => number {
    const f = this.#exports[`${this.#prefix}_${name}`];
    if (typeof f !== 'function') throw new Error(`the engine module has no ${this.#prefix}_${name}`);
    return f;
  }

  #output(): string {
    const ptr = this.#fn('out_ptr')(), len = this.#fn('out_len')();
    return new TextDecoder().decode(new Uint8Array(this.#memory.buffer, ptr, len));
  }

  /** Calls `<prefix>_<name>`: with an input, `(ptr, len) → status`; without, `() → status`. */
  call(name: string, input?: string): EngineOutcome {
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
