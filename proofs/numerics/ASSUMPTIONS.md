# What our proofs assume

Our theorems hold if everything on this page holds. `node tools/proofs-check.mjs` fails if a proof rests on a name that is neither one of Lean's three standard axioms (`Classical.choice`, `Quot.sound`, `propext`) nor written here.

## The tools

- Lean's checker is right.
- **Charon and Aeneas translate our Rust faithfully.** Neither is proved. Aeneas's Lean library describes Rust's own functions, and that description is trusted too.
- The Rust compiler, and the browser or processor, run the program as written.

## `rezanova-bigint`

Our exact numbers call 18 things of `rezanova-bigint`. Lean knows them by name and type only; together they are `Dyadics.ops`. What we assume about them is one structure, `Bigint.Facts`, in `proofs/numerics/Proofs/Bigint.lean`. Every theorem that needs it takes it as a condition, so it is never a hidden axiom. `Bigint.facts_consistent` proves that the facts can all hold at once.

The steps B1 to B5, with deadlines, are in `docs/architecture/numerics/numerics-roadmap.md`. Until a part is proved, it stands here, and `crates/rezanova-numerics/tests/bigint_contract.rs` tests it on all four builds. A test is not a proof.

**The numbers.** `numerics.rezanova_bigint.repr.BigInt` stands for a whole number below 2^50 bits. A shift to the left, a sum, a product or a division promises its result up to 2^30 bits, four times our own limit. **We also assume that memory does not run out:** an operation within its limit returns.

| | We assume | Functions | Proved in step |
|---|---|---|---|
| A1 | The constants are 0 and 1. A machine integer becomes the same number. A copy is the same number. | `numerics.rezanova_bigint.repr.BigInt.ZERO` `numerics.rezanova_bigint.repr.BigInt.ONE` `numerics.rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from` `numerics.rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone` | B1 |
| A2 | Zero or not, odd or not, and the sign are right. The length is the number of bits of the absolute value, 0 for zero. The trailing zeros are how often 2 divides the number, and none for zero. | `numerics.rezanova_bigint.repr.BigInt.is_zero` `numerics.rezanova_bigint.repr.BigInt.is_odd` `numerics.rezanova_bigint.repr.BigInt.signum` `numerics.rezanova_bigint.repr.BigInt.bit_len` `numerics.rezanova_bigint.repr.BigInt.trailing_zeros` | B1 |
| A3 | Equality and order are those of the numbers. | `numerics.rezanova_bigint.repr.BigInt.Insts.CoreCmpPartialEqBigInt.eq` `numerics.rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp` | B1 |
| A4 | A shift to the left multiplies by 2^k. A shift to the right divides by 2^k and rounds down. | `numerics.rezanova_bigint.ops.BigInt.shl` `numerics.rezanova_bigint.ops.BigInt.shr_floor` | B1 |
| A5 | The negative, the sum and the difference are exact. | `numerics.Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg` `numerics.Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add` `numerics.Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub` | B2 |
| A6 | The product is exact. Division by a number that is not zero gives the quotient rounded toward zero, and its remainder. | `numerics.Shared1BigInt.Insts.CoreOpsArithMulShared0BigIntBigInt.mul` `numerics.rezanova_bigint.division.BigInt.checked_div_rem_trunc` | B2; large products B3 to B5 |

**Already proved, so not assumed:** the basic product `mul_basecase_into`, with 64-bit and with 32-bit digits. It says: if the output has as many digits as both factors together, the output's number is exactly the product.

**Not used yet:** all other operations of `rezanova-bigint`. A gate adds each one here when its code first calls it, or proves it.

## How to read `proved.txt`

Each line is `function | theorem | what it rests on | its conditions`. The conditions are the requirements on the inputs: `Dyadics.Good` is a number our crate can make, `Bigint.Facts.fine` is a `BigInt` stored as `rezanova-bigint` stores it.

Printing a number for debugging (`Debug`) has no theorem.
