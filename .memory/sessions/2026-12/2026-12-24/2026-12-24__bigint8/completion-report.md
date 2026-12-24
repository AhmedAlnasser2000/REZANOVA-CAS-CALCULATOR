# Completion report: BIGINT8

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Outcome

Specification: `docs/architecture/bigint/bigint8-spec.md`.

- **`Fixed`:** numbers of 1 to 25 words that never use the heap, for the numerics crate and Graphing's X2. Sums of shifted products are 2 to 22 times faster than with `BigInt`.
- **One work meter** in `rezanova_bigint::cost`.
- **Part B:** faster loops for adding and subtracting in place. Packed polynomials of medium length multiply 1.2 to 1.3 times faster.
- **A defect fixed:** shifts by 2³⁷ bits or more answered wrongly in WebAssembly.
- **Integration is faster,** 1.19× on heavy problems and 1.06× on typed ones, by skipping a gcd that is always 1.
- **Small functions reworded,** so that the numerics session can prove them.

## Differences from the approved plan

- **Names to 25 words** and `add_shl`, `sub_shl`: asked for by the numerics session's review.
- **The rewording and the shift fix** were not in the plan. The owner approved both.
- **Part B stayed** although the core benchmark's timing did not pass (`verification-summary.md`).
- **Switch points were measured again and left alone.**

## Limits

- Speed was measured in Chromium only, on one machine.
- `Fixed` multiplies operands of up to 8 words. Graphing expects 1,024 bits and more now and then; that needs `BigInt` or a longer kernel in the numerics crate's plan.
- Today's Equation and Graphing pages gain nothing.

## Next

- The numerics session proves the reworded functions and the loops once this is on `main`.
- The primes crate has its own copy of the meter; it can use the shared one when that session wants to.
- Open for the owner: where cost figures that follow real time should live (`open-questions.md`), and which bigint gate comes next (`bigint-roadmap.md`, §1).
- A suggestion: the instruction count beside the core benchmark. It settled what timing could not. It needs an outside program (Wasmtime) for testing only.

## Durable memory files updated

`.memory/decisions.md`, `.memory/approvals.md`, `.memory/current-state.md`, `.memory/open-questions.md`, `.memory/journal/2026-12/2026-12-24.md`, `docs/architecture/bigint/bigint-roadmap.md`, `docs/architecture/bigint/bigint8-spec.md`, this dossier and BIGINT5's.
