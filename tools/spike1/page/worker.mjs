// W0A-2 SPIKE1 bench worker (module worker): times one case on TypeScript and WebAssembly in a fresh worker, as
// production runs the engine off the main thread. Message in: { id, wasm } (wasm: 'plain' or 'simd' to force a
// build; otherwise SIMD where supported). Message out: { ok, results } or { ok: false, error }.
import { measureInterleaved } from './protocol.mjs';
import { buildFile, createWasmRunner, measureCase, pickBuild } from './wasm-runner.mjs';

const json = async (file) => (await fetch(new URL(file, import.meta.url))).json();

self.onmessage = async ({ data: { id, wasm } }) => {
  try {
    const [{ cases }, { outputs }] = await Promise.all([json('./cases.json'), json('./expected.json')]);
    const c = cases.find((x) => x.id === id);
    if (!c) throw new Error(`unknown case ${id}`);
    const { prepareSpikeCase } = await import('./ts-kernels.mjs');
    const wasmBuild = pickBuild(wasm ?? undefined);
    const bytes = await (await fetch(new URL(`./${buildFile(wasmBuild)}`, import.meta.url))).arrayBuffer();
    const records = measureCase(prepareSpikeCase(c), await createWasmRunner(bytes), c, outputs[id], measureInterleaved);
    self.postMessage({ ok: true, results: records.map((r) => ({ id, kernel: c.kernel, size: c.size, ...r, wasmBuild })) });
  } catch (e) {
    self.postMessage({ ok: false, error: String(e && e.stack ? e.stack : e) });
  }
};
