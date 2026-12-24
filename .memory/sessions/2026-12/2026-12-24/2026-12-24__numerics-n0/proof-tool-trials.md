# The proof-tool trials: results

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: one subagent per proof tool (same session, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. Specification: `docs/architecture/numerics/n0-spec.md` §3. The subagents' own reports are `trials/lean-report.md` and `trials/rocq-report.md`, and the proofs are beside them. The session re-ran both checks from a clean start and planted its own faults.

## Result

| | Aeneas with Lean 4 | hax with Rocq | Aeneas with Rocq (in hax's place) |
|---|---|---|---|
| S1 rounding | proved | not translated (`while` unsupported) | proved |
| S2 radius product | proved | translated text refused by Rocq | proved |
| S3 exp against the real e^x | proved | not translated | proved |
| S4a bigint's basic product, 64-bit digits | proved | not translated (`continue` unsupported) | proved |
| **S4a with 32-bit digits, as in WebAssembly** | **proved** (session) | — | not tried |
| S4b Karatsuba | not as written; accepted after 5 changed lines, dispatcher left out | 294 errors | not as written; its own code after one changed loop, dispatcher left out |
| Rust changed for the proofs | nothing | | nothing |
| Our own definitions of Rust's functions that must be trusted | **none** | | **about 230 lines** |
| Assumptions | Lean's three standard axioms | | word-size axioms, plus one to three of Rocq's |
| Check from clean, measured by the session | 72 s, 4.7 GB of memory at most | | 28 s, 0.7 GB for the largest process |
| Download | about 1.2 GB, and a Rust nightly | | about 0.6 GB, and the same Rust nightly |

Both proofs of S1 also assume that a slice is no larger than Rust allows. That is true of every real slice.

## What the session checked itself

- **Statements:** the four theorems of each side against the samples' "Ensures" lines. They match.
- **Clean runs:** all 13 steps pass in Lean, all modules and the independent checker in Rocq.
- **Its own faults,** unknown to the subagents. Each was rejected by both sides:
  - S1: the lowest word is ignored when deciding a tie;
  - S2: rounding up misses a remainder of 1;
  - S3: the sum starts one unit too high;
  - S4a: a digit equal to 1 is skipped.
- **A harmless change** (one more term in S3, where the claim stays true) also breaks the proof on both sides. The proofs follow the shape of the code, so changing proved code means repairing its proof.
- **32-bit digits:** bigint's `limb32` build translates to the same text with other types. The Lean proof passes after replacing 128 by 64 and 64 by 32 in 50 of 316 lines, with the same three axioms, and still rejects the S4a fault.
- **Aeneas's Rocq library:** its remainder has no test for zero. Confirmed in the source.
- **Not checked again by the session:** hax's failures (logs were read, not repeated) and the subagents' estimates.

## Corrections to the specification

- Mathlib 4.36.0 already has an interval tactic for exp (`dyadic_interval`). It proved a bound at one point. It did not prove one over a range in one try, and not for sin or log.
- hax's Rocq output is not only experimental: it could not be used for any sample.

## What stays trusted with either choice

Charon and Aeneas translate the Rust, and neither is proved. Lean's models of Rust's functions belong to Aeneas's library. The compiled Rust and the Lean translation agreed on 5,536 test inputs (S1 to S3).

## For bigint

- The basic product is used below 31 digits: up to 960 bits in WebAssembly and 1,920 natively (`thresholds.rs`, `MUL_KARATSUBA`). Graphing's balls of 64 to 512 bits lie inside.
- Karatsuba, Toom and the transform lie above. The tools cannot translate Toom and the transform today. The subagents estimate Karatsuba at 500 to 900 lines of Lean, or 3 to 5 times S4a in Rocq.
- The add and subtract loops may change in BIGINT5, so their proofs wait for it. (Update, same day: BIGINT5 was closed without changing them, so they need not wait.)
