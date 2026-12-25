# BIGINT11 part A: the interface, for review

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

Branch `claude/zen-keller-ydb5is`; there is no pull request yet. Nothing in an engine is switched over, and no existing result or cost figure changes. The question to each session: **are these the names, meanings and refusals you would want?**

## Two new types

- **`Residue`:** a number modulo the odd modulus of the `MontgomeryCtx` that made it, kept in Montgomery form, always fully reduced. `==` compares without leaving the form; residues of different moduli are never equal. No `Hash`, no bytes, and `Debug` prints `Residue(..)`, because the digits inside depend on the build.
- **`MontScratch`:** working memory, from `MontScratch::default()`. It belongs to no modulus, grows when needed, and what it held before never matters.

Both may go to other threads, like the context.

## The operations, all methods of `MontgomeryCtx`

| Function | What it does |
|---|---|
| `enter(&BigInt) -> Residue`, `enter_into(out, a, scratch)` | any integer, also negative or above the modulus |
| `leave(&Residue) -> BigInt` | 0 to m − 1 |
| `zero()`, `one()`, `minus_one()`; `is_zero`, `is_one`, `is_minus_one` | without leaving the form |
| `mul_into(out, a, b, scratch)`, `mul_assign(x, b, scratch)` | product |
| `square_into(out, a, scratch)`, `square_assign(x, scratch)` | square (today the same code as a product) |
| `add_into(out, a, b)`, `add_assign(x, b)`; `sub_…`; `neg_…`; `double_…`; `halve_…` | `halve` is x/2 modulo m |
| `mul_small_into(out, a, k: i64, scratch)`, `mul_small_assign(x, k, scratch)` | one pass for \|k\| < 2^32, four for a larger one |
| `pow_into(out, base, &e, scratch) -> Option<()>`, `pow_u64_into(out, base, e, scratch)` | `None` for a negative exponent, and `out` stays as it was; a power 0 is 1 |
| `pow2(&e) -> Option<Residue>` | 2^e by squaring and doubling, starting with the largest power below the modulus |
| `invert(&x) -> Result<Residue, BigInt>` | the error is gcd(x, m), the modulus itself for 0 |
| `Residue::clone_from` | reuses memory |

- **"What `out` held does not matter":** every `_into` writes all of it, also from another modulus.
- **No memory in a chain:** measured, 0 requests in 2,000 steps of a Lucas ladder once every buffer had been used. `enter`, `leave`, `pow_into`, `pow2` and `invert` may ask for memory.
- **A residue of another modulus is refused** by every operation, in every build: it panics with "a residue of another modulus". The test is a 128-bit mark from the whole modulus, the same with both digit sizes. Two contexts of the same modulus belong together. The mark is not a proof that two moduli are equal.

## Cost figures, new in `cost.rs`

`residue_enter(a, m)`, `residue_leave(m)` (also the constants), `residue_mul(m)` (also square), `residue_add(m)` (also subtract, negate, double, halve, compare), `residue_mul_small(m, k)`, `residue_pow2(e, m)`, `residue_invert(m)`; a power of another base is charged by the existing `mod_pow`. From bit lengths only. `MODEL_VERSION` stays 1.

## Existing functions

`MontgomeryCtx::mod_mul` and `mod_pow`, and `BigInt::mod_pow`, keep their results and became faster (`measurements-part-a.md`). Preparing a context alone is slower below 3,300 bits, by 0.14 µs at 128 bits; the owner accepted that.

## Three lines, asked for by the numerics session

Each means the same for every input, and the proof tool knows the new form; with all three, the numerics session proved `BigInt`'s negative and difference on a copy of this branch.

- `neg_ref` in `ops.rs`: `0i64.checked_sub(*v)` instead of `v.checked_neg()` (compared on 20 million values and both ends), and `!*neg` instead of `!neg` on a `&bool`.
- `From<u64>` in `repr.rs`: `v <= i64::MAX as u64` instead of `i64::try_from(v)`.

The two translations in `proofs/numerics/Generated/` were written again with the tool installed here; three unknown functions disappear from them. Lean itself runs in the `proofs` check and in the numerics session.

## Answers

| Session | Answer |
|---|---|
| Primes | **Fine** (2026-12-25): names, meanings and refusals as wanted; nothing missing for the ladder; it switches to the residues in a gate of its own, with its own version bump of its figures. |
| Numerics | **Fine** while part A stays out of what it proves. It asked for one line in `neg_ref` (below). |
| Equation | **Fine** (2026-12-25, from the owner's screenshot): the engine calls none of the changed functions, so no cost figure changes. |
| Graphing | **Fine**, no points (2026-12-25): it read the overview and the code up to `20397988`, the first `neg_ref` change included. |
| Integration | **Fine** (2026-12-25): it uses only `BigInt::mod_pow`, four places in `irreducible.rs`; same results, faster, and its recorded work figures stay valid. |
