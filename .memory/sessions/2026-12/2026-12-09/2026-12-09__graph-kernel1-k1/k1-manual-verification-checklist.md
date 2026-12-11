# GRAPH-KERNEL1 K1 Manual Verification Checklist

Date: 2026-12-11. For the user, at the close of K1 (the kernel's core in Rust).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What Is Achieved Now

- **Graphing has a numeric kernel in Rust,** in `crates/rezanova-graph` with its WebAssembly boundary `crates/rezanova-graph-wasm`: exact rationals, intervals whose bounds are rounded exactly in both directions, the five decorations of IEEE 1788 and the flag "differentiable", a tape with one evaluator for any interval type, lists, and a tape shortened per cell.
- **Typed numbers are exact inside operations:** 0.1 is one tenth, not the nearest double, and a value that the evaluation has decided on a cell stays what it is.
- **On the repository's 623 formulas** the kernel is never wider than today's evaluator where that one is right, and loses no decision when numbers are read as typed.
- **A first short run of its speed** in Node: `docs/architecture/graphing/k1-g10-short-run.md`.
- **The app does not use this kernel yet.** That is K6. Nothing on the Graphing page has changed.

## Manual App Steps

1. **Open the app and the Graphing page.** Plot `x^2 + y^2 = 25`, `y = mod(x, 0.1)` and a formula with a slider; drag the slider and pan the view.
2. **Optional, in a terminal at the repository's root:** `npm run test:graph-kernel-corpus`.
3. **Optional:** `npx vite-node tools/graph-kernel/short-run.ts -- --module crates/target/wasm32-unknown-unknown/release/rezanova_graph_wasm.wasm` after `npm run test:rust-core` has built the module (about ten seconds).

## Expected Results

1. **Everything looks and moves as before K1:** the page still runs today's TypeScript evaluator. A difference here would be a fault, since K1 touches nothing the app loads.
2. The check ends with the corpus accepted: the written corpus is the one in the repository and TypeScript's recorded answers are today's.
3. A table of nanoseconds per cell for the kernel and for TypeScript, of the same kind as the report's (the figures differ from machine to machine).

## Known Limits

- The kernel evaluates arithmetic, square roots, whole powers, absolute value, minimum, maximum, the steps and `mod`. The elementary functions come with K2, complex numbers with K4.
- Speed is known from a short run on one machine in Node only. The benchmark by the published method, on Node, Chromium and WebKit, is K6's.
- `mod(x, 0.1)` on a view with round edges is 8% slower than before the kernel computed it exactly (accepted on 2026-12-11).
