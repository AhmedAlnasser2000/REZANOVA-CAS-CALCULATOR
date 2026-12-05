# Completion report — TIDY1 (with CANONICAL-RESULT-RETIREMENT1)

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

## Outcome (TIDY1)

- **The diode** reads "If I > −Iₛ: V = kT·ln((I + Iₛ)/Iₛ)/q / Otherwise: No solution". Before it read "If −I·Iₛ − Iₛ² ≥ 0: No solution / If I·Iₛ + Iₛ² > 0: V = kT·ln(−(−I − Iₛ)/Iₛ)/q".
- **Step 1, signs:** the exp route builds its argument over a positive-lead denominator; the printer takes a −1 into a fraction's lone sum only when that leaves fewer minus signs; a relation whose terms are all negative is flipped.
- **Step 2, factors of known sign** (under assumptions only): a factor whose sign the assumptions fix is dropped from a condition, certified both ways with `satisfiable` and the decomposition. The verifier accepts the tidied condition only by proving the equivalence itself.
- **Step 3:** a linear condition is read for one name, preferring a name no assumption mentions, dividing the rest term by term by a rational coefficient (`d = c`, `n = -99/400`).
- **Step 4:** two single-condition cases that are structural complements read "If … / Otherwise", with the solutions first, unless the answer has root definitions.
- **Corpus:** no outcome kind changed; 183 of 3,080 answer texts are tidier, each read (`docs/architecture/equation/tidy1-corpus-diff.md`).

## Not done here

- The full simplifier: SIMPLIFY-DESIGN1 designs it, W5 builds it in Rust. Seen in the corpus for it: polynomial conditions are not factored; `0/(abs)` is not reduced.
- A subscripted parameter (Iₛ) prints upright in the answer and italic in the input (the printer's name rule, not this gate's).
