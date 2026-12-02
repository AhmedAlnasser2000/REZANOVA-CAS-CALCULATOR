// W0A-2 SPIKE1 timing protocol, shared by the Node runner and the bench page's worker (the native harness mirrors
// its tiers in Rust). Every engine's first run is checked against TypeScript's expected output and counts as
// warm-up; then 5, 2 or 1 more warm-up rounds and 21, 11 or 5 timed rounds, chosen from the slowest first run
// (under 100 ms, under 1 s, or longer). Engines are interleaved round-robin, with the starting engine rotating each
// round, so they share the host's conditions: on a shared machine the same binary drifts between speed levels for
// seconds at a time (native showed 33 ms and 41 ms streaks), which back-to-back measurement would turn into a
// fake speed-up. Reported per engine: median (the middle run) and the nearest-rank 95th percentile. Outputs are
// compared outside the timed interval; a mismatch fails the case, so no timing ever comes from a wrong answer.

export function tier(firstMs) {
  return firstMs < 100 ? [5, 21] : firstMs < 1000 ? [2, 11] : [1, 5];
}

export function summarize(times) {
  const s = [...times].sort((a, b) => a - b);
  const n = s.length;
  const rank = Math.max(1, Math.ceil((n * 95) / 100));
  return { n, medianMs: s[n >> 1], p95Ms: s[rank - 1], minMs: s[0], maxMs: s[n - 1] };
}

/**
 * Times engines `{ engine, run, output }` (`run` performs one complete measured run; `output()` returns the last
 * result text) interleaved, and returns one record per engine.
 */
export function measureInterleaved(engines, expected, now = () => performance.now()) {
  const check = (e, when) => {
    if (e.output() !== expected) throw new Error(`${e.engine}: ${when} output differs from TypeScript's expected output`);
  };
  const first = engines.map((e) => {
    const t = now();
    e.run();
    const ms = now() - t;
    check(e, 'first');
    return ms;
  });
  const [warm, timed] = tier(Math.max(...first));
  for (let i = 0; i < warm; i++) for (const e of engines) e.run();
  const runs = engines.map(() => []);
  for (let i = 0; i < timed; i++) {
    for (let k = 0; k < engines.length; k++) {
      const j = (i + k) % engines.length;
      const t = now();
      engines[j].run();
      runs[j].push(now() - t);
    }
  }
  for (const e of engines) check(e, 'last');
  return engines.map((e, j) => ({ engine: e.engine, firstMs: first[j], ...summarize(runs[j]), runsMs: runs[j] }));
}
