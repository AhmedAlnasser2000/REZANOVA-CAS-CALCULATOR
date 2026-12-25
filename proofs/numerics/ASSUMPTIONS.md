# What our proofs assume

Our theorems hold if everything on this page holds. `node tools/proofs-check.mjs` fails if a proof rests on a name that is neither one of Lean's three standard axioms (`Classical.choice`, `Quot.sound`, `propext`) nor written here.

## The tools

- Lean's checker is right.
- **Charon and Aeneas translate our Rust faithfully.** Neither is proved. Aeneas's Lean library describes Rust's own functions, and that description is trusted too.
- The Rust compiler, and the browser or processor, run the program as written.

## `rezanova-bigint`

Our exact numbers, rounded numbers and balls call 27 things of `rezanova-bigint`. Lean knows them by name and type only; together they are `Dyadics.ops`. What our proofs use about them is one structure, `Bigint.Facts`, in `proofs/numerics/Proofs/Bigint.lean`. Every theorem that needs it takes it as a condition, so it is never a hidden axiom. `Bigint.facts_consistent` proves that the facts can all hold at once.

The steps B1 to B5, with deadlines, are in `docs/architecture/numerics/numerics-roadmap.md`. Until a part is proved, it stands here, and `crates/rezanova-numerics/tests/bigint_contract.rs` tests it on all four builds. A test is not a proof.

**The numbers.** `numerics.rezanova_bigint.repr.BigInt` stands for a whole number below 2^50 bits. A shift to the left, a sum, a product or a division promises its result up to 2^30 bits, four times our own limit. **We also assume that memory does not run out:** an operation within its limit returns.

### Proved

A1 to A5, A7 and the division in A6 are proved about bigint's own Rust code, with 64-bit and with 32-bit digits, from `BigInt` down to its digits (`BigInt64.known` and `BigInt32.known`; `proved.txt` lists each function). `Bigint.Known` holds them.

| | The fact | Functions |
|---|---|---|
| A1 | The constants are 0 and 1. A machine integer becomes the same number. A copy is the same number. | `numerics.rezanova_bigint.repr.BigInt.ZERO` `numerics.rezanova_bigint.repr.BigInt.ONE` `numerics.rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from` `numerics.rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone` |
| A2 | Zero or not, odd or not, and the sign are right. The highest 64 bits are those of the absolute value, the highest set bit on top, and it is said rightly whether anything is left below them. The length is the number of bits of the absolute value, 0 for zero. The trailing zeros are how often 2 divides the number, and none for zero. | `numerics.rezanova_bigint.repr.BigInt.is_zero` `numerics.rezanova_bigint.repr.BigInt.is_odd` `numerics.rezanova_bigint.repr.BigInt.signum` `numerics.rezanova_bigint.arith.BigInt.top_bits` `numerics.rezanova_bigint.repr.BigInt.bit_len` `numerics.rezanova_bigint.repr.BigInt.trailing_zeros` |
| A3 | Equality and order are those of the numbers. | `numerics.rezanova_bigint.repr.BigInt.Insts.CoreCmpPartialEqBigInt.eq` `numerics.rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp` |
| A4 | A shift to the left multiplies by 2^k. A shift to the right divides by 2^k and rounds down. | `numerics.rezanova_bigint.ops.BigInt.shl` `numerics.rezanova_bigint.ops.BigInt.shr_floor` |
| A5 | The negative is exact, and so are the sum and the difference of two numbers of up to 2^30 bits. | `numerics.Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg` `numerics.Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add` `numerics.Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub` |
| A6, division | Division by a number that is not zero gives the quotient rounded toward zero, and says rightly whether the exact fraction is equal to it, above it or below it. **Without any assumption** when the divisor has at most 3,008 bits, or the dividend at most 2,976 bits more than the divisor. Longer divisions use the recursive method, and hold if that one is exact (below). | `numerics.rezanova_bigint.division.BigInt.checked_div_trunc_cmp` |
| A7 | A `Fixed` with D digits of 32 bits is a number below 2^(32·D), for an even D up to 64. The constant is 0. The absolute value of a `BigInt` is taken over if it fits, and only then. The product of two factors of up to 16 digits, with exactly the room it needs, is exact. A shift to the right divides and rounds down. Adding or subtracting a number that is shifted by less than 32·D bits is right modulo 2^(32·D). Read as a number with a sign, a `Fixed` becomes the same `BigInt`. | `numerics.rezanova_bigint.fixed.Fixed` `numerics.rezanova_bigint.fixed.Fixed.ZERO` `numerics.rezanova_bigint.fixed.Fixed.from_abs` `numerics.rezanova_bigint.fixed.Fixed.set_mul` `numerics.rezanova_bigint.fixed.Fixed.shr` `numerics.rezanova_bigint.fixed.Fixed.add_shl` `numerics.rezanova_bigint.fixed.Fixed.sub_shl` `numerics.rezanova_bigint.fixed.Fixed.to_bigint_signed` |

**What is left to trust here:**
- **The same functions.** Our crate's proofs and these proofs read two separate translations. That both mean the same Rust functions is not a theorem; we read it off their names.
- **A stored number is as bigint stores it:** in an `i64` when it fits, otherwise without a zero digit on top, below 2^50 bits. The proofs show that every function of A1, A4 and A5, and the division, gives such a number.

### Still assumed

| | We assume | Functions | Proved in step |
|---|---|---|---|
| A6, products | The product is exact. | `numerics.Shared1BigInt.Insts.CoreOpsArithMulShared0BigIntBigInt.mul` | B3 to B5 |
| A6, long divisions | The recursive method of division (Burnikel and Ziegler) gives the exact quotient and remainder of two digit lists. In our proofs this is `Bigint.Facts.long`; for bigint's code it is `DivWhole64.Recursive`. | `integer64.rezanova_bigint.nat.bz.div_rem` `integer32.rezanova_bigint.nat.bz.div_rem` | after B3 |

**Named, but nothing is assumed about it:** `integer64.rezanova_bigint.nat.newton.div_rem` and `integer32.rezanova_bigint.nat.newton.div_rem`, bigint's third method of division. It is switched off in every build, and `choose_div` is proved never to choose it. Lean lists its name because the code around it mentions it.

**Also proved,** with 64-bit and with 32-bit digits: the basic product `mul_basecase_into` and the basic squaring `square_basecase_into`. If the output has as many digits as the factors together, its number is exactly the product, or the square. And from step B2 the sum and the difference of two digit lists, `nat::add::add` and `nat::add::sub`; the difference for a ≥ b without zero digits on top, as `BigInt` calls it.

**From the basic division** (step B2), with 64-bit and with 32-bit digits: the reciprocals `reciprocal_word` and `reciprocal_3by2`; two digits by one and three by two, `div_2by1` and `div_3by2`; `submul`, which subtracts a multiple of the divisor in place; one digit of the quotient, where one correction is enough, `quotient_digit`; the loop over all digits, `knuth_digits`; division by one digit, `LimbDivisor::div_rem`; the choice of the method, `choose_div`; and the whole division of digit lists, `div_rem` and `div_left`.

**Proved, and not used by our crate any more:** `BigInt::checked_div_rem_trunc`, the quotient with its remainder.

**Not used yet:** all other operations of `rezanova-bigint`. A gate adds each one here when its code first calls it, or proves it.

## How to read `proved.txt`

Each line is `function | theorem | what it rests on | its conditions`. The conditions are the requirements on the inputs: `Dyadics.Good` is a number our crate can make, `Bigint.Facts.fine` is a `BigInt` stored as `rezanova-bigint` stores it, `Radii.Stored` is an error bound in range, and `Balls.Fine` is a ball of two such parts. The real numbers in the theorems about balls (`Exact.add_inside` and its relatives) are Mathlib's.

Printing a number for debugging (`Debug`) has no theorem.
