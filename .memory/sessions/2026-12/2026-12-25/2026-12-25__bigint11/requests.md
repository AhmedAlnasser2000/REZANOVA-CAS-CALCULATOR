# BIGINT11: what the two sessions ask for (2026-12-25)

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

Nothing is approved for building yet.

## Primes (first part, products that stay in Montgomery form)
- odd moduli only; values always fully reduced; `_into` with the caller's scratch; copy into an existing value; no `a * b` style
- to/from form, mul, square, add, sub, negate, double, halve, mul_small (small signed word)
- 0, 1, −1 tests and equality in the form
- power in the form, exponent BigInt and u64; base-2 power with its own figure (2^(N−1))
- P3: an inverse that returns the gcd when there is none
- mixing moduli: debug check is enough
- halve stays: for a short time it was optional because of Hamburg's paper, until the primes session had read it itself (`sources.md`); mul_small stays too (ECM curves, the N+1 checker)
- sizes: P2 300–3,400 bits mostly (128 to 2^15); P3 ECM 128–700 bits
- cost figures for every operation, from bit lengths only; MODEL_VERSION rises if one changes later
- later: fixed width without heap, batch inversion, faster gcd at 1,000 digits
- docs of BIGINT9 part B: random_bits(0) takes no word; random_below takes ceil(bits(bound−1)/64) words per attempt

## Numerics (second part, division)
- keep reciprocal_word, div_2by1, reciprocal_3by2, div_3by2, submul as they are (being proved)
- new form of knuth first, on slices; one digit in a function of its own; `while j > 0 { j -= 1; … }`; counters behind cfg(test); add-back stays a loop until proved
- (a) quotient plus one bit "is anything left"; (b) speed at 64–2,000 bits; (c) no exact division
- before its N4 (cost figures final there)

## Equation, Graphing and Integration on the plan

- **Equation** (2026-12-25, from the owner's screenshot): no objection to the interface, and `Fixed::from_abs` is fine (it does not use `Fixed`). It divides exactly in 78 places through `iexact`, "a real cost", and does not ask for a faster form, because the earlier division prototype gave only 0.98 to 1.007×. If one is ever built, a division that is not exact must still be refused.
  - To keep in mind: that prototype saved memory blocks. Exact division from the low end was never measured.
- **Integration** (2026-12-25, from the owner's screenshot): fine with both parts. It uses `mod_pow` in four places in `irreducible.rs` and never `mod_mul`; the same results and no slowdown are all that it needs. It does not need the new quotient function.
  - **Exact division: "yes, often".** `iexact` at 47 places in 18 files, on its hottest paths: bringing fractions to lowest terms, removing the content of polynomials and dividing them exactly (`zmv.rs`), and the lattice step (`knapsack.rs`). A faster one is welcome only if it still reports a division that is not exact. Not needed in BIGINT11; "a later gate could measure the gain first".
- **Graphing** (2026-12-25, from the owner's screenshot): fine, with two points, both taken: the new function needs a name in the plan, and the "not slower" check needs short divisors, because its most common exact division has a 31-bit prime below and up to about 2,000 bits above. `Fixed::from_abs`: fine. It does not use `MontgomeryCtx`. It may use the quotient function later, in `to_f64`.
  - **Exact division: no faster one needed.** It timed every call natively on `main`: 0.1 to 2% of resultants, square-free splits and gcds; 3 to 11% of the prime tables for CRT; 4 to 9% of dividing polynomials; 24 to 41% of taking out a common factor, which takes 0.003 to 0.08 ms in all. Not measured: the browser, and X2, which is not built.

## The owner's decisions so far (2026-12-25)

- **Both parts in this gate,** the modular products first; two pull requests, like BIGINT9.
- **The plan is written after he has brought the sources** that cannot be reached from here: the write-up on Montgomery multiplication in WebAssembly (Bain Capital Crypto), IACR papers 2017/1057, 2025/2083, 2026/2340, 2022/1400, 2026/588 and 2026/1869, the Wasmati write-up (zkSecurity) and a HackMD note on number sizes in WebAssembly.
- Fable 5.2 may review the plan, and research agents may be used.
