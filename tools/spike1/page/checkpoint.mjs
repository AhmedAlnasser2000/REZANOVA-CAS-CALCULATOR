// W0A-2 SPIKE1 checkpoint (user decision, 2026-12-02): per kernel, the geometric mean over its medium and heavy
// cases of speed-up = TypeScript median ÷ WebAssembly-with-crossing median. Below 1.5× on any kernel (after
// profiling) pauses before W0C. Stress cases are reported but never gate.

export const GATE = 1.5;
export const KERNELS = ['factor', 'cad', 'groebner'];
const geomean = (xs) => Math.exp(xs.reduce((s, x) => s + Math.log(x), 0) / xs.length);

/** Per-case speed-ups from one runtime's result records ({ id, engine, medianMs }). */
export function speedups(results, cases) {
  const median = (id, engine) => results.find((r) => r.id === id && r.engine === engine)?.medianMs;
  return cases.map((c) => {
    const ts = median(c.id, 'ts');
    const crossing = median(c.id, 'wasm+crossing');
    const bare = median(c.id, 'wasm');
    return {
      id: c.id, kernel: c.kernel, size: c.size, ts, crossing, bare,
      speedCrossing: ts && crossing ? ts / crossing : undefined,
      speedBare: ts && bare ? ts / bare : undefined,
    };
  });
}

/** The verdict per kernel; `complete` is false when a gated case has no measurement. */
export function checkpoint(results, cases) {
  const rows = speedups(results, cases);
  const kernels = KERNELS.map((kernel) => {
    const gated = rows.filter((r) => r.kernel === kernel && (r.size === 'medium' || r.size === 'heavy'));
    const complete = gated.length > 0 && gated.every((r) => r.speedCrossing !== undefined);
    const value = complete ? geomean(gated.map((r) => r.speedCrossing)) : undefined;
    const bare = complete && gated.every((r) => r.speedBare !== undefined) ? geomean(gated.map((r) => r.speedBare)) : undefined;
    return { kernel, cases: gated.map((r) => r.id), speedUp: value, speedUpWithoutCrossing: bare, complete, pass: complete && value >= GATE };
  });
  return { gate: GATE, kernels, pass: kernels.every((k) => k.pass) };
}
