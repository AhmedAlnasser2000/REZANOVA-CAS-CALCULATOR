# Completion report — W0A-9 BIGINT4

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
- attribution_basis: live

## Outcome

- W0A-9 BIGINT4 built: the first extension of `rezanova-bigint` asked for by another workspace (owner decisions 2026-12-04; `docs/architecture/equation/w0a9-bigint4-spec.md`).
- **Process:** the Graphing session's handoff, the Equation session's reply, the owner's decision (two gates), the specification, the Graphing session's interface review (accepted, no signature change, three documentation and test requests folded in), then the code.
- **Added, nothing changed:**
  - `Round` and `BigInt::shr_round` (`src/round.rs`);
  - `BigInt::to_f64_scaled` and `BigInt::to_f64_round` (`src/float.rs`, beside the untouched `to_f64`);
  - `BigInt::ext_gcd_until` and `EuclidStop` (`src/gcd.rs`), on a new `nat::lehmer::reduce_until`;
  - `tiers::ext_gcd_until_with`; the check crate's ops 37–40; the JavaScript referees in `tools/bigint-wasm-check.mjs`.
- **Unchanged:** every existing function, kernel, threshold and cost formula; so SPIKE1 was not re-run (the crate rule).
- **Records:** the specification's evidence, the Phase 2 roadmap row, the pause roadmap, `AGENTS.md` (the crate-change rules), decisions, journal, current state.

## Not done here

- Gate 2 (an opaque magnitude type, an exact `mul_shr_round`): waits for the Graphing session's measurement.
- A half-GCD on the top part for `ext_gcd_until`: when sizes past `GCDEXT_HGCD` appear.
- Equation's adoption of `shr_round` in `sign.rs`: W0A-6 SIGNREFINE1.
