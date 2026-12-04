# Completion report — GRAPH-KERNEL1 K1, the specification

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

## Outcome

Records only (`backend`); no code. The user decided K1's shape in planning rounds on 2026-12-04; this writes it down as `docs/architecture/graphing/k1-core-spec.md`.

- **The specification:** decisions, what K1 carries and refuses, seven gates with their evidence (crates and wiring; exact rationals; exact directed rounding; intervals and decorations; the tape, evaluator, lists and shortening; the WebAssembly boundary; parity, benchmark and report), the corpus, crate and tooling, exit criteria, risks, open items.
- **Roadmap:** step 1 now records the order E0, K1, X1 and that W0A-9 BIGINT4 is built.

## Facts found while grounding (not decisions)

- Today's tape is a postfix list of at most 512 instructions; numbers and the constants π, e and φ enter as plain doubles.
- On the pinned toolchain (Rust 1.100.1, `no_std`, `wasm32-unknown-unknown`), `f64::sqrt`, `f64::floor` and `f64::mul_add` do not compile, and `core::f64::math` is unstable; `%` and `abs` compile. Checked by compiling one-line libraries. K1 therefore computes square root, floor, ceiling, round and the remainder itself.
- Input's and Integration's boundaries pass versioned JSON documents; each crate has its own JSON reader.
- The compiled tape is not part of any persisted Graphing contract.
- Today's `continuous` and `smooth` flags hold "wherever defined", which IEEE 1788's `dac` does not express; the specification keeps two flags of our own beside the standard decorations.
- Today's mod is the remainder of truncated division (JavaScript's `%`); Desmos's takes the sign of the divisor.

## Choices the agent made in the specification (for the user's approval)

- K1's operator list, and typed refusal for everything else.
- Integer powers above the square: exact through big integers in K1, with K2 adding a fast path that must return the same bits.
- Lists of unequal length take the shorter length, as in Desmos; a range's elements are exact values enclosed once.
- Two flags of our own beside the five standard decorations (the planning summary had said one; grounding showed two are needed).
- The allowed-import table for the three modules.

## Next

1. The user's approval of the specification.
2. E0, the experience investigation: planned with the user next.
3. K1's batch interface completed after E0; then K1's code, on the user's explicit go (route CRITICAL).

## Durable memory updated

`.memory/decisions.md`, `.memory/journal/2026-12/2026-12-04.md`, `.memory/current-state.md` (the Graphing line), `.memory/open-questions.md`, this dossier.
