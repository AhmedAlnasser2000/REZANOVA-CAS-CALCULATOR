# PORT2 G4: the readability algebra for exponential answers (results)

Built on 2026-12-04 in `crates/rezanova-integration`. Reported before the commit, and committed with the owner's OK.

## Owner decisions (2026-12-04)

- **Scope:** number coefficients now. A log argument with x next to eˣ (e.g. the root sum of arctan(eˣ+x)) stays an exact root sum. Supporting it is a named follow-up: it changes only how such answers read, never what is computed, proved or saved, and it costs the same later.
- **Style:** plain exponentials only, never hyperbolic rewriting.
- **Carried over from PORT1:**
  - up to one square root;
  - logs with equal coefficients merged;
  - always-true conditions dropped from the main line and kept in the Exact form list.
- **Delivery:** one gate, reported before the commit.

## What G4 contains

- **`readable.rs`, refactored with no change in behavior** (PORT1's readable corpus test and contract tests pass unchanged):
  - `log_groups` and `check_groups` factored out of `readable_rational` and `check_readable`;
  - a `Positivity` mode for the |·| rule.
- **`sturm::positive_on_half_line`:** positivity for every t > 0. Powers of t are stripped, there is no root in (0, ∞) by Sturm's count from 0 to +∞, and the leading coefficient is positive.
- **`readable_exp` (L5):**
  - **The terms are split three ways:**
    - **degree 0 in t:** the embedded rational logs, as PORT1's terms in x;
    - **in t with number coefficients:** PORT1's root-log terms with t in place of x, through PORT1's pipeline (factoring, roots up to one square root, Rioboo, merging, integer arguments), with |·| dropped when the argument is positive for t > 0;
    - **x next to eˣ:** kept as exact root sums.
  - **Conditions:**
    - **Sources:** the exponential normalization's restrictions (mapped to polynomials in t when their exponents are integer multiples of g) and the answer's conditions, with TypeScript's origin categories.
    - **Merging:** normalized (powers of t removed, x-denominators cleared, numeric leading coefficient 1) and merged.
    - **Always true:** a nonzero constant, a polynomial in x with no real root, or a polynomial in t with number coefficients and no root for t > 0.
  - **`readable_conditions`** serves non-elementary results too.
  - **`check_readable_exponential`:** D(field part) + the x-groups' derivative + g′·t·(the t-groups' d/dt derivative) + the exact terms' traces = the integrand, with each group proved in its own field.

## Results

- **The corpus:** all 51 answers get a readable form that passes the derivative check.
  - Every answer with logs (19) reads fully familiar; none is left as a root sum.
  - 32 have no log part.
- **Conditions:**
  - the 51 answers keep 86 distinct conditions, 70 proved always true (for example e^{2x}+1 ≠ 0 and eˣ+2 ≠ 0);
  - the 29 non-elementary results keep 58, 41 always true.
  - Before merging there were 607 entries on the answers, 553 of them the trivial 1 ≠ 0.
- **Textbook forms:**
  - ∫eˣ/(e^{2x}+1) = arctan(eˣ);
  - ∫1/(1+eˣ) = x − ln(eˣ+1), with no |·|;
  - ∫eˣ/(e^{2x}+2eˣ+5) = ½·arctan((eˣ+1)/2);
  - ∫1/(eˣ+e⁻ˣ) = arctan(eˣ);
  - ∫eˣ/(e^{2x}−2) = (√2/4)·ln|(eˣ−√2)/(eˣ+√2)|;
  - ∫(eˣ+1)/(eˣ+x) stays a root sum (the owner's scope), and eˣ+x ≠ 0 is correctly not always true.
- **Rejected:** a tampered atan argument, coefficient, condition flag, dropped group or field part.
- **Stop sweeps:** the readable form and its check.
- **Speed (native, the 51 answers, mean of 5 runs):** 6.8 ms to build all readable forms and 13 ms to check them. TypeScript has no readable form for exponential answers; it shows root sums.
- **Limit (noted, no corpus case):** logs in x and logs in eˣ with equal coefficients are merged only among themselves.
- **Replay after the scratch area was cleared:** the session's scratch area was cleared after the report, removing the worktree with G4's uncommitted files. G4 was replayed from its scripted changes onto a worktree in `~/.cache/rezanova-worktrees/port2`, with identical results: the same pinned counts, and PORT1's tests unchanged.
