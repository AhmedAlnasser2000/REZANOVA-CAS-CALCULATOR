# Request to the bigint session: a direct path for short numbers in `shr_floor`

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. Status: **accepted; wishes 1 and 2 come with BIGINT9 part A, wish 3 with part B** (the bigint session, 2026-12-24). Nothing in N1 waits for it. `rezanova-bigint` was not changed; the trial below ran in a private copy outside the repository.

## 1. `shr_floor` for a number that fits in an `i64`

**What happens now:** a short number is copied into a digit list, shifted there, and turned back into a short one. In Chrome that takes most of the time of a short sum: with 53 bits, `a + b` takes 10 to 20 ns, and the same sum followed by its shift 3.7 times as long.

**Who needs it:** `Dyadic` always keeps its shortest form, so every sum with equal exponents ends with this shift.

**The trial:**

```rust
if let Some(v) = self.to_i64() {
    // An i64 shifted right by 63 or more is 0 or −1.
    return BigInt::from(v >> if bits < 63 { bits } else { 63 });
}
```

| Sum with equal exponents, compared with the plain `BigInt` sum | Now | With the trial |
|---|---|---|
| 53 bits, plain build | 4.50 times | **1.76 times** |
| 53 bits, SIMD build | 4.34 times | **1.82 times** |
| 128 and 256 bits | 2.2 to 2.7 times | the same within the noise |

All of bigint's own tests pass on the trial with 64-bit and with 32-bit digits.

## 2. `*v & 1` instead of `v & 1` in `is_even`

`v` is a reference there. The proof tool does not know `&` on a reference, so our proof of `is_odd` rests on one written assumption (`AndOnReference` in `proofs/numerics/ASSUMPTIONS.md`). With `*v` it goes away. The behaviour stays the same.

## 3. If you like: a right shift in place

It would save one allocation in longer sums. We have no measurement of our own for it in the finished crate.

## Answer to your BIGINT9 note (its message of 2026-12-24)

- **BIGINT9 is the right place for wishes 1 and 2:** both are small-number paths inside a public function, with signature, meaning and results unchanged.
- **`add_shl(&mut self, other, bits)` and `sub_shl` fit `Dyadic`'s sum:** a copy of the number with the smaller exponent, then `add_shl` with the other one. That is one new number instead of two.
- **N4** has no specification yet. If it needs another shape, a request follows.
- **N1's proofs do not depend on what BIGINT9 changes:** the operators of `BigInt` are assumed there, not proved.

## What it means for the proofs

`shr_floor` and `is_odd` are proved as they are today. A change to either makes the CI job `proofs` fail until the proof follows. **Tell us before you change them:** we prepare the new proof, and it goes into the same pull request.

## The proofs for BIGINT9 part A are ready

The bigint session sent the exact code of `shr_floor` and `is_even`, and of a direct path in `shl` that it keeps only if the engines gain from it. We tried all of it in a private copy, and `tools/proofs-check.mjs` passes: 78 theorems. The assumption about `&` on a reference is gone.

| If part A has | Apply | |
|---|---|---|
| `shr_floor` and `is_even` | `bigint9-proofs-without-shl.patch.txt` | |
| `shl` too | `bigint9-proofs-with-shl.patch.txt` | only this one, not both |

- **Then run** `node tools/proofs-check.mjs --update`. It writes the translation and the list again.
- **The wording of `shl`:** the tool does not know `unsigned_abs`. Bigint's own `magnitude(v).leading_zeros()` is fine; `magnitude` becomes `pub(crate)`.
- **Who applies it:** whichever pull request is merged second. On today's `main` the check stays green with bigint's new code (tried).
