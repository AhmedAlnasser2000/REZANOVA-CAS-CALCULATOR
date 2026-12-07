# Completion report — W0C-1 PORT1

Date: 2026-12-07. Specification: `docs/architecture/equation/w0c1-port-spec.md` (§1 decisions, §8 PORT1, §9 findings, §10 results).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## What was asked

Port Equation's solver to Rust in four parts, one pull request each; PORT1 is the design of the whole port, the engine's host, and the base layers. The user decided (2026-12-07):
- all the maths moves to Rust; the page keeps the TypeScript solver until W0C-2;
- byte-for-byte parity on each part's share (a verified Rust answer where TypeScript stopped counts as better);
- four parts by dependency, the design inside PORT1, one loader for every workspace;
- TypeScript's bugs are ported faithfully and logged, except wrong answers, which are fixed in both engines after asking;
- INPUT1's group-8 answers become PORT4's parity cases;
- floats: correctly rounded functions of our own; where V8's are not correctly rounded, the difference is logged and compared by meaning.

## What was built

- **The specification** (`w0c1-port-spec.md`): decisions, the measured inventory (142 files, 20,704 lines; two import cycles), the crates and layers, the parts table, records and parity, the boundary and the loader.
- **The base layers** in `crates/rezanova-equation/src/core/`: the spike's modules moved to the TypeScript paths, and new ports of the domain traits, linear algebra, resultants, Gaussian and fixed-point arithmetic, certified complex disks, cyclotomic and shift helpers, all of `root-of.ts`, and root arithmetic through resultants; `core/float.rs` gives correctly rounded sin, cos, log2 and exp2.
- **The referee** (`tools/equation-port/`): 171 corpus polynomials and seeded vectors, 16,791 in all, replayed natively with 64-bit and 32-bit digits and in both WebAssembly builds, with the same outputs (one digest) and work counts.
- **`rezanova-contract`:** JSON equal to `JSON.parse` and `JSON.stringify`; the schema-7 error document.
- **`rezanova-equation-wasm`:** the `req_` exports, imported memory, the out-of-memory flag, the build identity, the harness exports. Every request is answered "Not solved by the Rust engine yet." in PORT1.
- **The loader** (`src/lib/wasm-engine/`): the build choice, compile once, one ready worker, Stop, the memory maximum per workspace (Equation's is 1 GiB), typed outcomes. Not wired to the page.
- **Checks:** `npm run test:equation-engine` (Node and Chromium) in CI's e2e job; the Rust steps in `npm run test:rust-core`.

## Found in TypeScript

- Root multiplication on one corpus cubic never settles (spec §9, owner W1). Not a wrong answer.
- V8's sin, cos and log2 are not correctly rounded on 523 of the recorded values; ours are proven nearer the exact value.

## Left for later

- **PORT2:** representation, the one-unknown polynomial slice, the router's shell, reading rows, the answer, replay and display.
- **PORT3 and PORT4** as the parts table says; **W0C-2** wires the page and retires the TypeScript engine.
- **Nothing on the page changes,** so there is no manual checklist for this part.
