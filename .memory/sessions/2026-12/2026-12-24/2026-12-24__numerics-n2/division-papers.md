# The published proofs of the basic division, compared with ours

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

The owner brought both papers on 2026-12-25. Our proofs were finished before; nothing in them had to change. Of the thesis only the prose and the lemmas on the long division (its section 4.2) were read, no library code.

1. N. Möller, T. Granlund, "Improved division by invariant integers" (IEEE Trans. Computers, 2011; the authors' draft).
2. R. Rieu-Helft, "Development and verification of arbitrary-precision integer arithmetic libraries" (thesis, 2020).

| | Published | Ours |
|---|---|---|
| Three by two, the candidate remainder r | Paper 1, Theorem 4: c − β² ≤ r < c with c = max(β² − D, q₀·β) | The same range (`DivDigit.candidate3` in `DivisionThree.lean`) |
| Its proof | Three cases: u₂ < d₁; u₂ = d₁ with D ≤ β(β − 1); and the rest | One sum of terms that are not negative, without cases. Derived by the researcher (`division/3by2-notes.txt`), checked by Lean |
| The reciprocal for three by two | Paper 1, Algorithm 6, with comments instead of a proof | bigint's `reciprocal_3by2` has the same steps. Proved: `middle_stage` and `low_stage` in `DivisionThree.lean`, and the real code |
| The digit loop: the estimate is at most one too high | Paper 2, Lemma 5 | Proved for any digit size: `Window.estimate` and `one_add_back` in `DivisionLoop.lean` |
| Equal top digits: the digit β − 1 is right | Paper 2, section 4.2 | The same: `Window.equal_top` |

**What follows:** one add-back is enough in the digit loop. It was proved on 2026-12-25, and the bigint session plans its new loop with an `if` instead of a `while` (BIGINT11). The proof about the program follows when that loop is on a branch.
