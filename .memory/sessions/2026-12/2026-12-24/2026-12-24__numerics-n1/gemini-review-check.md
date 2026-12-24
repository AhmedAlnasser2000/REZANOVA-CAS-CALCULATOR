# Gemini's review of N1, checked, and what the literature adds

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: three readers (subagents of the same session, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. The reply: `gemini-review-reply.md`. The owner forbids reusing external libraries and asked for a study of the literature before N1 starts. Three readers read papers, not library code, and checked the reply (`literature/cost.md`, `form.md`, `proof.md`). Mathlib stays a tool for checking proofs only.

**A fourth reader, on the sign of a polynomial at a point and on refining roots, was stopped by the model's safety system** (label "cryptanalysis"). Its work was not reviewed and is not used, and nobody has done it instead. So the reply's point 2, its Q12 and most of its Q11 are **not checked**. They concern Graphing's X2 and our N4, not N1's code.

## Right, and adopted for N1

| Point | Checked by |
|---|---|
| Zero comes first in every operation, and also in the range and cost formulas. Otherwise 0 + 2^(10^6) is charged 31,268 units, and 0 + 2^(2^40) is refused | reader, session |
| Exponent checks for products and for × 2^k; a size check for `to_ratio` | reader |
| `16 + w(a)·w(b)` charges large products too much, by up to 10 times against small ones | reader, session |
| 6/3 is accepted: num/den is dyadic exactly when the odd part of den divides num. One division, no GCD; num is stripped first | reader, session (51,200 fractions) |
| Statements for `compare`, `floor_log2`, `from_ratio`, `to_ratio`; the meter untouched by a range refusal | reader |
| A limit of 2^28 bits, **for memory,** not for the reason he gives | reader, session |

## Wrong or overstated

| Claim | Finding |
|---|---|
| Reuse `rezanova-bigint::cost::mul`, it models sub-quadratic scaling | **Wrong.** It is w(a)·w(b): 175 times off on our own table (session) |
| His two-piece cost formula | 16 times off as written (reader) |
| 2^32 bits overflow `usize` in WebAssembly | **Wrong.** Bits are `u64`; digits fit. 2^32 is the largest safe power of two for "two sizes plus one digit" (reader, session) |
| A generic meter bloats the proofs | **Not here.** It translates cleanly, and a theorem for any meter needs one step (session) |
| An odd midpoint forces an extra shift in balls | **Wrong.** Rounding and stripping fit in one shift (reader's proof; session: every M below 4,096, three rounding modes) |
| His one-pass sum | Its buffer can be one digit short: (B² − 1) + (B + 1) with B = 2^64 (session). In WebAssembly a shift in place is as fast (reader) |
| "Simplest number in an interval" is Conway's rule, and shortens bisection | **Wrong.** Another rule; and in bisection it is just the midpoint (reader) |
| `Mathlib.Data.Dyadic` gives a ready type | That file is an empty, deprecated stub (session, reader). We state values as rational numbers and prove uniqueness ourselves: 31 lines |
| An always-`Range` program satisfies our theorem 1 | Wrong as stated; the real hole is that nothing is said when the size check fails (reader) |

## Found by the readers, in neither text

1. **Two planned assumptions contradict each other.** "Addition is exact for all inputs" and "the 64-bit `bit_len` is exact for all inputs" together prove `False`, and from that everything. The session proved it again on its own (`literature/lean/Contradiction.lean`). **So every assumption about bigint gets a size limit, and a model must satisfy all assumptions together.** N0 is not affected: its one fact is a condition of the theorem, not an axiom.
2. **Our draft's theorems were too weak:** 10 of 16 planted wrong programs passed them. The complete list (`literature/proof.md` §3) rejects all 16.
3. **"Charged first" cannot be seen** in a translation whose work cannot fail. The refusal is therefore proved for arbitrary big-integer operations, panics included.
4. **"Out of range" can always be known before the work:** a sum with equal exponents is refused if e + max(bits) ≥ 2^62, by sizes alone. This removes the one late refusal, and `new` gets the same rule.
5. **A better cost for products** (wa ≥ wb): `16 + min(wa·wb, 15·wa·isqrt(256·wb)/32, 33·(wa+wb)·bitlen(wa+wb)/4)`. It is within 1.17 times on our Chrome table (session). A combination of two bounds from Brent and Zimmermann, not a published model. Not known above 24,576 words in Chrome.
6. **The turns' promise in the roadmap holds in charged work.** In time it is at most (1 + c) times the faster method when time per unit varies by a factor c. Proved by the reader, simulated by the session. A band of 1.5 gives 2.5 times.
7. **One file of word lemmas** can replace our 64-bit and 32-bit twins.
8. **For N2:** rounding up, the odd mantissa is (⌊M / 2^(s+t)⌋ | 1), with t the trailing ones of ⌊M / 2^s⌋. No carry pass. Not found in a paper.

## Not checked

- Everything on polynomial signs and root refinement (see above).
- Chrome's speed for products above 24,576 words; an in-place shift in Chrome with our own crate.
- The papers in `papers-wanted.md`. No result above rests on them.
