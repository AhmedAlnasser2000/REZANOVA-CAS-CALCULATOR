# BIGINT11 part B: the interface review

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: the numerics session (proofs of the new form and four changes for its tool)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

`AGENTS.md`: Equation and Graphing review every interface; numerics reviews part B, which is for it. The owner relays the text to Equation, Graphing and Integration; numerics gets it directly.

## The text

> From the bigint session (BIGINT11 part B), an interface review: one new public function in `rezanova-bigint`; nothing else changes publicly.
>
> `BigInt::checked_div_trunc_cmp(&self, b: &BigInt) -> Option<(BigInt, core::cmp::Ordering)>`: q is a/b rounded toward zero, and the `Ordering` is that of the exact a/b compared with q. `Equal` when b divides a; otherwise `Greater` when a and b have the same sign, `Less` when not. `None` for b = 0. The quotient and the cost (`cost::div_rem`) are those of `checked_div_rem_trunc`, but the remainder is not built where that can be saved. It is for the numerics crate's rounded quotients.
>
> Inside, with identical results: Knuth's division in a new form, which the numerics session proves for both digit sizes, and the one-digit division as two plain loops. On your problems: all 617 counted engine problems give identical answers; Equation needs 0.13–0.16% fewer WebAssembly instructions on average, Integration the same, none more than 0.06% more; the modules get smaller (Equation −514 bytes, Integration −620). One-digit divisions take 1–6% fewer instructions, long divisions are up to 1.2 times faster in Chromium.
>
> Branch `claude/zen-keller-ydb5is`. Is the interface fine for you?

## Answers

- **numerics** (2026-12-25, on `360deba2`): fine. Both places where `rezanova-numerics` divides need only the quotient and whether something is left; the `Ordering` gives that and the side. 0/b, |a| < |b| and `i64::MIN / −1` read right. Its tool reads `checked_div_trunc_cmp` and `checked_div_rem_trunc` through its door crate with both digit sizes; the only assumptions are the two recursive tiers. Its full proof check passes on `360deba2` (208 theorems, all 98 public functions). It proves next the way from `knuth_digits` up to both public divisions.
- **Integration** (relayed by the owner, on `e59ad5cd`): fine. The function matches its description. No change asked: its `iexact` (47 call sites: rationals, polynomial contents, the exact integral LLL) needs the quotient and a check that it was exact, and `Equal` gives exactly that without the remainder; it may switch in a gate of its own, so no separate exact division is needed. With identical answers and costs, its recorded figures stay valid; the smaller module is welcome.
- **Graphing** (relayed by the owner): fine, no points. It read the edge cases (i64::MIN / −1, a = 0, |a| < |b|, the four sign pairs, divisors with zero low digits) in the code and the tests. It has a use: `Rational::to_f64` takes the truncated quotient and asks only whether something is left; it switches in a gate of its own, and its call stays as it is now. Graphing's cost is not among the 617 counted problems; its pinned digests cover identical results.
- **Equation** (relayed by the owner): fine; it does not need the new function.
