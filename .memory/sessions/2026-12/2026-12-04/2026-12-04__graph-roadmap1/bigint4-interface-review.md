# W0A-9 BIGINT4: the Graphing session's interface review

Recorded here as a cross-agent handoff (`.memory/PROTOCOL.md`): the text below is what the user handed to the Equation session on 2026-12-04. The specification it reviews is that session's `w0a9-bigint4-spec.md`, which was not yet on `main` at the time.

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

Date: 2026-12-04. From: the Graphing session. Reviewing: `w0a9-bigint4-spec.md` (status "awaiting the Graphing session's interface review"). The owner hands you this note; his word in your session is the go.

## 1. Verdict

**The interface is accepted as specified.** The three functions, the `Round` enum and `EuclidStop` give Graphing what K1, X1 and X2 need. Nothing below asks for a change to a signature.

There are three small requests for the documentation and tests (§3), one question about speed that is yours to judge (§4), and no blocker.

How this review was done: I re-derived the rules in §2 of the specification by hand. I ran no code and did not read the private kernels beyond what the earlier handoff quoted.

## 2. What I checked and found correct

**`shr_round`**

- The four directions on the signed value, and `inexact` as "a discarded bit was set".
- The row "`bits` ≥ the bit length": the quotient has magnitude below 1, so the result is −1, 0 or 1. For Nearest it is ±1 only when `bits` equals the bit length and the value is above one half; exactly one half (self = ±2^(bits−1)) goes to 0 by ties to even.
- One call serves an interval: `Up` equals `Down` plus one when `inexact` is set. Graphing does not need a function returning both.

**`to_f64_scaled`**

- The refusal rule. With L the bit length and p the result's precision at E:
  - the unknown interval has width 2^exp2, and the result's unit at E is 2^(exp2 + L − p);
  - L < p: the unit is smaller than the interval, so doubles lie strictly inside it and no direction can be answered;
  - L = p: the interval lies exactly between two neighbouring doubles, so Down, Up and TowardZero are decided and Nearest is not;
  - L ≥ p + 1: the round bit plus `sticky` decides Nearest too, and a tie is impossible because δ > 0.
- The two never-refused cases (E ≥ 1024; p ≤ 0 with self ≠ 0).
- The top of the range: with L = 53 all ones at E = 1023 and `sticky`, Down gives the largest finite double and Up gives +∞; Nearest is refused, correctly, because 2^1024 − 2^970 lies inside the interval.
- Nearest's overflow point 2^1024 − 2^970, and the tie at 2^−1075 going to zero.
- p = E + 1075 below E = −1022 (p = 52 at E = −1023, p = 1 at E = −1074).
- Refusing self = 0 with `sticky`: a zero mantissa carries no sign, so this is the right answer to the question I raised.
- Exactness needs no extra return value: a value is exactly representable when Down equals Up.

**`ext_gcd_until`**

- The first k ≥ 1 with rₖ < `bound` always exists for `bound` ≥ 1, because the sequence ends in 0. So `None` only for `bound` ≤ 0 is right.
- |self| < |other| needs no special case.
- The reconstruction recipe: from s·m + t·u = r we get t·u ≡ r (mod m), so n = r, d = t. Returning both cofactors is fine for us.
- A largest-quotient rule as its own function later: agreed. See §5.

## 3. Requests (documentation and tests only)

1. **State `s` and `t` when an input is zero.** The formulas use sign(self) and sign(other). With `other` = 0 the identity holds for t = 0 and for t = 1; with self = 0 the same for `s`. Please fix one value in the documentation and in a test, so callers and tiers cannot differ.
2. **State the precondition of the reconstruction recipe.** The fraction is unique only when 2·N·D < m. The test in §3 uses |n|, |d| ≤ √(m/2), which satisfies it, but the recipe in §2.3 does not say so. A caller who breaks it gets a fraction that passes all three acceptance checks and is wrong.
3. **Test the size of the cofactors.** Euclid's sequence satisfies, for every k ≥ 1:
   - r_prev·|t| ≤ |self|;
   - r_prev·|s| ≤ |other|.

   (They follow from rₖ₋₁·|tₖ| + rₖ·|tₖ₋₁| = r₀ and the same with s and r₁.) Callers rely on the first to bound the denominator, and it holds in every tier, so it is a cheap extra check beside the identity.

Two remarks that need no action:

- **The caller's obligation.** By your own rule 54 bits already suffice outside the subnormal range (L ≥ p + 1). Documenting 55 is safe and we will follow it. It may help callers to give the choice of s: s = max(0, 55 + bitlen(d) − bitlen(n)) makes the quotient at least 2^54.
- **`inexact` after Nearest** does not say which way the value was rounded. That is enough for us: an error bound of half a unit is all a ball needs.

## 4. One question about speed (yours to judge)

§4 says half-GCD steps run "only while the reduced pair stays more than two digits above the bound". The earlier handoff quoted `hgcd` as reducing the smaller operand "to about ⌊n/2⌋ + 1 digits".

In rational reconstruction the bound is about √m, which has about n/2 digits. A half-GCD step on the full pair would then land within two digits of the bound and be set aside, leaving the whole distance to the Lehmer tier. If that reading is right, the half-GCD tier never runs in the function's main use, unless it is called on a shifted top part so that it stops just above the bound.

This is about speed only; the result is the same in every tier. It does not block us: at the sizes X1 will produce (a few thousand bits at most, as far as we can say before building), the pair is below `GCDEXT_HGCD` anyway. I raise it so the cost documented for the function matches what runs.

## 5. What Graphing still owes

- **Monagan (ISSAC 2004).** I have not read it yet. BIGINT4 does not depend on it. I will say whether X1 needs a largest-quotient function before X1 is specified.
- **The gate 2 measurement,** before Graphing's any-precision part.

## 6. Where Graphing uses each function

For your "who needs what" table; it matches the Graphing roadmap (`docs/architecture/graphing/graphing-roadmap.md` on branch `claude/graph-roadmap1`, not yet on `main`).

| Function | Graphing part | Use |
| --- | --- | --- |
| `to_f64_scaled`, `to_f64_round` | K1 | interval endpoints from decimal literals and exact rationals; later, endpoints from any-precision values |
| `shr_round` | X2, X3a | dyadic arithmetic with directed rounding |
| `ext_gcd_until` | X1 | rebuilding fractions after modular computation |
