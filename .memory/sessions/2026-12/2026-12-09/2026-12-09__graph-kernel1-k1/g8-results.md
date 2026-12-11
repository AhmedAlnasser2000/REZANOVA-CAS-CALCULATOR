# G8 results — exact typed numbers inside operations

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

## What exists now

A typed number that is not a double (0.1, 10^23, −0.7) is no longer two neighbouring doubles to the operations next to it.

| Piece | What it does | Example |
| --- | --- | --- |
| Exact numbers (`base/exact.rs`) | typed numbers, sliders' values and what the fraction-closed operations make of them are fractions, computed once | `floor(10^23) − 10^23` loads as 0; `x/a` with the slider at 0 has no value |
| The length limit (`MAX_EXACT_BITS`, 65,536) | a longer result is enclosed once, nothing is refused | `1e19000` is exact; `1e19999` is the enclosure [largest double, +∞] |
| Powers and roots that are not kept (`kernel/round/power.rs`) | the two doubles around the result, without forming it | `1.0000001^(10^9)` is the two doubles around 2.688…·10^43 |
| The form `p·x + q` (`Instruction::Affine`, made by the loader) | one operation, rounded once per end of the cell | `(x + 0.1) + 0.2` is `x + 0.3`; at x = 0 the two doubles around 0.3 |
| Operations that read a form | decided from the form's exact ends | `floor(0.1·x + 0.3)` on [7, 7.5] is 1 (at 7 the form is exactly 1); `mod(x, 0.1)` knows on which side of 0.3 a cell ends |
| The remainder of a number by a variable | its true range | `mod(10, x)` on [3.2, 4.9] is [0, 10/3] |
| Shortening | an exact number or a form kept for a decided minimum, maximum or absolute value stays behind a cap | the shortened tape gives the full tape's bits |
| The claim of an operation on a form | from the form's own value, by G4's one rule | `min(a, e·a)` at the largest double is `a`, `dac`; `max(0.5, 0·|x|)` is 0.5, differentiable |
| The boundary | prepares a tape once per call; fourteenth export `rg_max_exact_bits` | |

## Results

- **The exit rule holds: on the true reading the kernel loses no decision on any cell** (asserted in `tests/corpus.rs`). G7a: 78 decisions lost in 7 formulas (1 exclusion, 37 usable, 40 with slope). G8: 2, both of one formula at a single point.
- **True reading, width:** tighter 15,879, same 5,059; wider although TypeScript encloses the exact result in 39 answers of 9 formulas (G7a: 128 of 30). Of the 39: 21 are π, e and φ (K2); 16 are a decided minimum or maximum whose value is a typed number (`x / min(0.3, x)^-3`, 15 answers; `mod(max(6.8, x), …)` at x = 0.1, which is also the formula with the two lost decisions); 2 are a variable at a single point (X3a).
- **TypeScript's reading:** tighter 15,985 (G7a: 15,937), same 5,121, wider 6 where TypeScript is wrong; never wider and no decision worse where TypeScript is right. Kernel-only decisions: 1,615 exclusions, 2,110 usable, 2,262 with slope (G7a: 1,574, 2,036, 2,189).
- **Tightness of the new operations:** 6,000 generated forms (150,000 optimized), each through the form, four steps, the absolute value, two remainders, the quotient and two comparisons, against the definitions of G4's referee: the exact range rounded once, with exactly the true claim.
- **Powers and roots of fractions:** every value of the small formats and 3,456 fractions, exponents to ±40; 1,500 generated in binary64.
- **Planted faults:** 79 of 79 caught on an assertion on the final code (34 in the exact operations, 19 in the loader's pass, 10 in the evaluator, 5 in the shortening, 3 in the kernel's primitives, 8 in the powers and roots).
- **Identical bytes:** tape replay `d87847cc5eb04dec` and corpus `df8e05bd20ec87d2` (3,987 calls), new and pinned, natively for both digit sizes and in both WebAssembly builds; rounding `6011a73f6869dad0`, intervals `eb28b4ed2db3de90` and the session's 37 answers unchanged.
- **The product module:** 14 exports, no imports, 318,351 bytes (318,716 with SIMD); before G8 260,448 (263,511). (Note of G10: G9's two figures were recorded with the plain and the SIMD build exchanged; these were written the same way and are not checked again.)

## What was corrected on the way

- **A statement of the plan changes for the better.** The plan gave the remainder of an exact number by a variable the bound "not above the divisor's upper end, nor above the number". The true supremum is known exactly and is built: the largest jump below the divisor's upper end. `mod(10, x)` on [3.2, 4.9] is [0, 10/3], not [0, 4.9].
- **A power is exact exactly within the limit.** The first code declared a power too long from an estimate (the base's length times the exponent), which called 2^30000 too long although it has 30,002 bits. Now a power whose shortest possible length fits is formed and measured.
- **Shortening and exactness met in one generated tape.** `0.1 / min(y, 0.1)` on a cell above 0.1: the shortened tape replaced the minimum by the number 0.1 and computed `0.1/0.1` exactly, the full tape divided by the enclosure of 0.1, and the two differed in the last digit. The kept number now stays behind a cap, so both compute the same. The other way (keeping the value exact on the cell) is a lead for the user.
- **The large generated sets (150,000 tapes, optimized) found three things the ordinary run and the plan did not have.** (1) A decided maximum replaced by its winning side, where that side is a form: the shortened tape read the form's exact ends and came out a last digit tighter than the full tape (`1 / max(y, 0.001 − y)`). A kept form now stays behind a cap, like a kept exact number. (2) `min(a, e·a)` with the slider at the largest double: the exact path claimed `com` from the form's base while the form's own enclosure had overflowed. (3) `max(1/36, 0·(…))`: the exact path lost "differentiable" from the base although the form `0·x` is a constant. One rule covers (2) and (3): ends from the base, claim from the form's own value. Each has named cases.
- **The tests' referee was wrong once, the kernel was right.** For a value within 10^-308 of the square of a double the referee's square root (on a grid of the fraction's own denominator) gave an upper bound a hair above the kernel's correct double. The referee's root is now on a grid that holds every double.
- **The session's answers did not change** (the plan expected them to): the ring's forms round to the same doubles as before.
- **Three expectations of my own tests were wrong** and were corrected against the definitions (a count of loaded instructions; a base that was not large enough for a "huge power" in the small format; an index in the test of the limit). No kernel code changed for them.
- **The first planted-fault run:** 68 of 72 caught (the second, of 79 on the final code: all). The four survivors showed gaps in the tests, now closed: no test subtracted two forms that both have an addend; none read two sliders at their own places; none looked at the claim of an exact part whose enclosure cannot tell whether it has a value (`1/(√2 − √2)`); none took the root of a number a hair above a square, where only the division's remainder says that the root is inexact. One fault (the limit removed inside a call) shows only as a test that does not end within 7 minutes.
- **The cause I gave for the last loss was wrong.** I expected the two decisions that remain to be "a variable at a single point" (X3a). The probe shows another cause: `max(6.8, x)` at x = 0.1 is the typed 6.8, and the kernel carries that value as two doubles, so the remainder after it cannot be decided. This is the lead below, not the single point.

## Decisions of the user in this gate (2026-12-10)

- Round 1: "Numbers, sliders, mixed operations"; "Tightest enclosure, no limit" (replaced in round 3); π and e "In K2".
- A handoff for another model's review before the build; its reply checked point by point.
- Round 3 (plan mode): "A document limit in bits"; a power "Exact within the limit of choice 1"; the form as one operation "Yes, in G8"; the flag "Leave it, write the meaning down".

## Reading

Notes in `.task_tmp/graph-research/literature-notes.md`, sections EX-a to EX-e (Graphest's exact rational path; the remainder's cases; the review's citations checked, two of them not saying what was claimed). Möller and Granlund (2011) is to be read in full before G10's fast path.

## Not done here

G10 is the benchmark gate, named G7b until 2026-12-10 (user: gate numbers follow the order of work from now on); G9, exact on the cell, comes before it.

- The fast paths (forms with short numbers, small whole powers) and the benchmark: G10. Until then every `a·x + b` is computed with big-integer fractions.
- The final value of the limit: the user's, after G10's cost per bit.
- **The lead, for the user to decide:** keep a value exact on a cell where a decided minimum or maximum (or a step) makes it equal to an exact number. It is what remains of G7a's losses on the corpus (16 wider answers and the 2 decisions at a point). It means arithmetic with fractions per cell where such a decision happens; the plan's exact parts are computed per call.
