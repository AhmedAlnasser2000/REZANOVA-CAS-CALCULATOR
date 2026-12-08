// W0C-1 benchmark, WebAssembly side (tools/equation-port/bench/run.mjs runs it): each selected vector of a parity file
// through a harness module's req_outputs, one vector per call, best of 3 timed passes after a warm-up pass. Writes
// `name<TAB>ms` lines.
//   node tools/equation-port/bench/wasm.mjs <harness.wasm> <vectors.tsv> <op> <out.tsv>
import { readFileSync, writeFileSync } from 'node:fs';
import { importedMemoryMinimum } from '../../../src/lib/wasm-engine/module.ts';

const [file, vectors, op, out] = process.argv.slice(2);
const bytes = new Uint8Array(readFileSync(file));
const memory = new WebAssembly.Memory({ initial: importedMemoryMinimum(bytes), maximum: 16_384 });
// The preview listener (PORT2b): a response vector's preview is handed over and dropped, as the harness keeps it itself.
const x = new WebAssembly.Instance(new WebAssembly.Module(bytes), { env: { memory, req_preview: () => {} } }).exports;
const call = input => {
  const data = new TextEncoder().encode(input), ptr = x.req_alloc(data.length);
  new Uint8Array(memory.buffer, ptr, data.length).set(data);
  const status = x.req_outputs(ptr, data.length);
  x.req_free(ptr, data.length);
  if (status !== 0) throw new Error(`req_outputs status ${status}`);
};
const lines = readFileSync(vectors, 'utf8').split('\n').filter(l => l.split('\t')[1] === op);
const best = new Array(lines.length).fill(Infinity);
for (let pass = 0; pass < 4; pass++) {
  lines.forEach((line, i) => {
    const t0 = performance.now();
    call(line);
    if (pass > 0) best[i] = Math.min(best[i], performance.now() - t0);
  });
}
writeFileSync(out, lines.map((l, i) => `${l.split('\t')[0]}\t${best[i].toFixed(4)}`).join('\n') + '\n');
