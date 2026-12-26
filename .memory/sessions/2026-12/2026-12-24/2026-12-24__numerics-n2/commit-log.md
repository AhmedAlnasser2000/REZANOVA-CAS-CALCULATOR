# NUMERICS N2: commit log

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-6
- committed_by_agent_family: opus-5.6
- attribution_basis: live

## Commits

On branch `claude/numerics-n2`, made from `main` at `706dbb1f` (N1 merged). The session commits and pushes to it freely and asks before its pull request.

- What is known before the plan (`n2-inputs.md`).
- **The owner approved N2's preparation** (2026-12-24, in plan mode; the first dialog had shown the old N1 plan by mistake, and the right one was shown and approved after that). Decisions: `decisions.md`.
- The draft specification, the trials (`trials.md` and the three programs) and the handoff for the outside review. The handoff went to the owner the same day; the short texts for Graphing and Integration are in `to-graphing-and-integration.md`.
- **Step B2, first part:** adding and subtracting digits is proved with 64-bit and with 32-bit digits; 82 theorems. A new planted fault: a difference that loses the borrow into its 100th digit. The basic division waits for the bigint session's answer whether BIGINT9 or BIGINT7 changes it.
- **On `main` after N1:** the job `proofs` passed in 13 minutes. `e2e-linux` still fails in Equation's test, as before N1.
- **The owner brought the L² paper** (Nguyen and Stehlé 2009). Rounding to nearest and the long sum meet the error model of its proof; it needs partial sums, which the draft lacks; a single product now goes through × (`trials.md` §5).
- **The outside review came back** (2026-12-24, through the owner) and is checked point by point (`gemini-review-check.md`). Two of its changes are in the draft: a finer unit for the radii in long sums, and another bound in the division. Its advice for Integration's matrix step goes to Integration.
- **The owner approved N2's plan and specification** (2026-12-24, in plan mode): two pull requests; the middle of a ball always in the shortest form.
- **Graphing and Integration reviewed the draft:** fine, with two additions from Graphing and all partial sums for Integration (`reviews.md`). So part 2 does not wait for anyone.
- **Part 1, the code** (2026-12-25): `round.rs`, `radius.rs`, `ball.rs`, `rounded.rs`. Every operation makes one exact number and one function rounds it. 5,042 new golden cases from Python (`golden-cases.py.txt`), costs included, matched at the first run except for two badly written cases. The proofs follow, so `tools/proofs-check.mjs` does not pass on this branch yet. The generator writes both golden files; `numerics-golden` would overwrite the expected answers with our own, so it is not used for these cases.
- **Part 1, the proofs** (2026-12-25), first half: what "rounded once" means for any fraction and that the answer is unique (`Rounding.lean`), rounding by floors and the tail (`RoundingInt.lean`), the program `round` (`Round.lean`), and that the program's sums, products and quotients round like the true ones (`Unrounded.lean`). The Rust was split into smaller functions for it, because the tool repeats the rest of a function in every branch of a combined condition; all 6,608 golden cases stay the same. Open: the costs, the radii, `Ball` and `Rounded`.
- **The arithmetic of the error bounds proved** (`Radius.lean`): a sum, product or quotient of two bounds is the least 30-bit number that is not below the exact one. New bigint fact `to_i64`, proved on its own code at both digit sizes.
- **`main` merged with BIGINT9 part A** (#174), and N1's speed measured again (N1 dossier, `speed-chrome.md`): met at 53 bits, at the limit at 128 bits in the plain build.
- **Costs and rounded numbers proved** (`Reference.lean`, `RoundedCost.lean`, `Rounded.lean`): every operation of `Rounded` charges the reference's fee first and gives the exact result rounded once.
- **The proofs found a mistake at the limit of the exponents.** `Ball::mul_pow2` let a radius have an exponent just below 2^62. As an exact number (`Radius::to_dyadic`) it drops up to 29 zeros, and then its exponent passed the limit. The rule now also looks at the radius's top. A test shows it, and 390 new golden cases, of which 74 fail with the old rule. It was only on this branch.
- **Balls, first group proved** (`BallReference.lean`, `Ball.lean`, `BallOps.lean`): for all real numbers in the operands' balls the exact sum, difference, product, quotient, and every number between two end points, lies in the ball of the reference; and the program's sum, difference, product, rounding, fraction, negative and powers of two are exactly those balls, with the reference's fee charged first.
- **Sign, "contains" and comparison of balls proved** (`BallDecide.lean`): right for every number in the balls; the sign is decided whenever all numbers in the ball share one.
- **BIGINT9 part B's interface reviewed for the bigint session** (`e918d9d5`): no objection. One request inside it: the digit part of `top_bits` as a function about a slice, because the proof tool cannot read it otherwise (tried in a private copy, at both digit sizes). The in-place operators `sum` and `shifted_sum` are not readable either; that waits until they are to be proved.
- **All of part 1 proved and listed:** 162 theorems, all 87 public functions; the ball between two numbers, the sizes and the quotient were the last. Hand-written examples for the references; "not too wide"; one answer whatever the digit size.
- **53 mistakes planted in the Rust, all caught** (`mutate.py.txt`, `planted-in-proofs.txt`), and three more planted mistakes in the check itself.
- **Speed measured** (`speed-chrome.md`): the target for one product of balls is missed at 1,000 bits by 3 to 7%; the remedy (`top_bits`) is tried and waits for BIGINT9 part B.
- **The owner allowed the first pull request** on 2026-12-25, to be opened and watched when part 1 is done.
