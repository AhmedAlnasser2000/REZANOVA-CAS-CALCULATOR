# BIGINT11 part A: the independent review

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

Fable 5.2 (allowed by the owner) read the code, tested it on a copy with both digit sizes, planted mistakes and searched for weak spots. It changed nothing in the repository.

**Its verdict: no wrong result, no value left unreduced, no panic on valid input, no overflow, no endless loop, no difference between the digit sizes, and no memory asked for inside a chain.** One real defect, and gaps:

| Finding | What was done |
|---|---|
| **The mark could be fooled on purpose.** Its two halves were updated apart, so a collision needed only a 64-bit match in one word; it built two 256-bit moduli with the same mark in about 10 seconds, and a residue of one was accepted by the context of the other. Confirmed here | Each word now enters both halves, which are mixed into each other in every step; every step can still be undone, so moduli that differ in one word stay apart. Its pair is refused now. The documentation and the README no longer promise more than the mark gives: a guard against mistakes, not against moduli built on purpose |
| The README counted powers and inverses among the operations without new memory | Corrected |
| `MontgomeryCtx` printed its digits in `Debug`, which depend on the build | It prints the modulus only |
| The small product: "at most 4 too small" | It derived 3, and measured at most 2; the comment says 3 |
| **Gaps:** a small product that ends exactly at a multiple of the modulus; `enter_into`, `pow_into` and `pow_u64_into` into a buffer of another modulus; four weaker marks, a mark per digit instead of per word, and the mark's agreement between the digit sizes; a chain that copies instead of swapping buffers; the widest window of a power | A test for each: fixed marks that both digit sizes must give, hard pairs (its pair, words in another order, lengths), buffers that stay the same over 50 rounds, 6,700,417 · 641 modulo 2^32 + 1, and powers modulo 2,300 bits |

**It also checked and found right:** every public method checks the mark first; no memory over 200 rounds of every operation, with both digit sizes, also with one working memory for two moduli in turn; every edge of addition, halving, `is_minus_one`, `mul_small` with `i64::MIN`, `pow2` and `invert`.

**Its mistakes planted again** in the new tests: 11 of 12 are noticed now. The twelfth compares only the first half of the mark: that weakens the guard to 64 bits without changing a result, and a test would need a pair whose marks agree in that half, which takes a search of some 2^32 marks to build. Left as it is.
