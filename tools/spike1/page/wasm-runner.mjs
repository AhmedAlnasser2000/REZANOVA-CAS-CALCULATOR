// W0A-2 SPIKE1: the thin JavaScript side of rezanova-spike's raw WebAssembly interface (Node and browsers).
// "With crossing" = encode the case as JSON text, copy it in, parse and prepare it in Rust, run, and decode the
// output text into a JavaScript string. "Bare" (without crossing) = the case is already loaded; only the kernel run
// (fresh metered context, result text produced inside WebAssembly) is timed.

const STATUS = ['ok', 'no case loaded', 'malformed case', 'engine failure'];

export async function createWasmRunner(bytes) {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const ex = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const output = () => decoder.decode(new Uint8Array(ex.memory.buffer, ex.sp_out_ptr(), ex.sp_out_len()));
  const fail = (what, status) => new Error(`${what}: ${STATUS[status] ?? status}: ${output()}`);
  const load = (caseObject) => {
    const text = encoder.encode(JSON.stringify(caseObject));
    const ptr = ex.sp_alloc(text.length);
    new Uint8Array(ex.memory.buffer, ptr, text.length).set(text);
    const status = ex.sp_load(ptr, text.length);
    ex.sp_free(ptr, text.length);
    if (status !== 0) throw fail('load', status);
  };
  const run = () => {
    const status = ex.sp_run();
    if (status !== 0) throw fail('run', status);
  };
  return { ex, load, run, output };
}

/**
 * The two WebAssembly engines for one case, plus the bare kernel's peak heap from one untimed run (bytes allocated
 * above the loaded case, measured by the harness's counting allocator).
 */
export function wasmEngines(runner, caseObject) {
  runner.load(caseObject);
  runner.ex.sp_reset_peak();
  runner.run();
  const peakHeapBytes = runner.ex.sp_peak_bytes() >>> 0;
  let crossed = '';
  return {
    peakHeapBytes,
    memoryBytes: () => runner.ex.memory.buffer.byteLength,
    engines: [
      { engine: 'wasm+crossing', run: () => { runner.load(caseObject); runner.run(); crossed = runner.output(); }, output: () => crossed },
      { engine: 'wasm', run: runner.run, output: runner.output },
    ],
  };
}

/** Times TypeScript and both WebAssembly engines on one case, interleaved. */
export function measureCase(prepared, runner, caseObject, expected, measureInterleaved) {
  let last = '';
  const ts = { engine: 'ts', run: () => { last = prepared.run(); }, output: () => last };
  const wasm = wasmEngines(runner, caseObject);
  const records = measureInterleaved([ts, ...wasm.engines], expected);
  const memoryBytes = wasm.memoryBytes();
  return records.map((r) => (r.engine === 'ts' ? r : { ...r, memoryBytes, ...(r.engine === 'wasm' ? { peakHeapBytes: wasm.peakHeapBytes } : {}) }));
}
