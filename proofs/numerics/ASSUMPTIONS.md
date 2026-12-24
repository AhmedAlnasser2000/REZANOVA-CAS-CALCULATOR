# What our proofs assume

Our theorems hold if everything on this page holds. `node tools/proofs-check.mjs` fails if a proof rests on a name that is neither one of Lean's three standard axioms (`Classical.choice`, `Quot.sound`, `propext`) nor written here.

## The tools

- Lean's checker is right.
- **Charon and Aeneas translate our Rust faithfully.** Neither is proved. Aeneas's Lean library describes Rust's own functions, and that description is trusted too.
- The Rust compiler, and the browser or processor, run the program as written.

## `rezanova-bigint`

Its steps B1 to B5, with deadlines, are in `docs/architecture/numerics/numerics-roadmap.md`. Until a part is proved, it stands here, and `crates/rezanova-numerics/tests/bigint_contract.rs` tests it on all four builds. A test is not a proof.

| | We assume | Proved in step |
|---|---|---|
| A1 | `numerics.rezanova_bigint.repr.BigInt` stands for a whole number, and `numerics.rezanova_bigint.repr.BigInt.bit_len` gives the number of bits of its absolute value, and 0 for zero. | B1 |

**Already proved, so not assumed:** the basic product `mul_basecase_into`, with 64-bit and with 32-bit digits. It says: if the output has as many digits as both factors together, the output's number is exactly the product.

**Not used yet:** all other operations of `rezanova-bigint`. Gate N1 adds each one here when its code first calls it, or proves it.
