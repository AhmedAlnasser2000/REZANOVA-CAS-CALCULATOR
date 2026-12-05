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

## Outcome (CANONICAL-RESULT-RETIREMENT1, folded in)

- **One result format:** the V1–V6 validators, builders, version router, versioned runtime outcomes, native-result authority, their types and fixtures are deleted. Every result is a schema-7 `CanonicalResultDocument`; the generic read model is `readCanonicalRuntimeResult`, the typed dispatcher `resolveCanonicalResultForConsumer`.
- **History reads schema 7 only**, in the app and the desktop store. V1–V6 rows are removed on load with the existing notice; newer rows stay unread; the V1 size fallback is gone; appends accept 7 only; the desktop's start-up count reads schema 7 (it counted V1–V3).
- **A typed answer in History** (an Equation outcome) keeps its row and replay, with "This result can't be shown in History yet." until W0B-2.
- **Found and fixed:** History and calculator memory clean up concurrently, and a full write-back hid one side's removals from the notice (1 or 2 where 3 rows went). Each now writes back only its own field.
- **Two gates retired** (display-contract inversion, detail-segment migration); AGENTS.md's policy rewritten for the current contract; the Equation printer is `equation.ts`.
- **Size:** eager JavaScript 1,359.37 → 1,323.82 kB raw (384.51 → 377.61 kB gzip).

## Not done here

- The full simplifier: SIMPLIFY-DESIGN1 designs it, W5 builds it in Rust. Seen in the corpus for it: polynomial conditions are not factored; `0/(abs)` is not reduced.
- A subscripted parameter (Iₛ) prints upright in the answer and italic in the input (the printer's name rule, not this gate's).
- History display of typed answers (Equation outcomes, typed antiderivatives): W0B-2.
- The print-hygiene report keeps its `canonicalResult.primaryMath` path label for the primary answer (a stable report key in its accepted baseline).
