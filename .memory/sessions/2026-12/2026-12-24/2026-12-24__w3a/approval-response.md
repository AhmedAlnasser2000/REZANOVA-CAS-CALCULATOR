# W3a Approval Response (A3a)

Everything in `approval-list.md` has been reviewed and validated. Below are the decisions on your three items, one hold to clear before recording, and a few non-blocking notes for W5.

---

## Decisions

### 1. The list itself (Parts 1–4): **Approved, with 1 hold (`L879`)**
- **Part 1 (10 changed answers):** Approved. All case partitions are exhaustive, pairwise disjoint, and mathematically exact.
- **Part 2 (17 former refusals):**
  - **16 proven problems:** Approved (including `L80` and `L158` under the current product-reading convention).
  - **Hold on `L879` (`\frac{z+a}{z+b}+\frac{z+c}{z+d}=e`):** Do not record this one yet. Because it is `not checked` and its actual piecewise output was not printed in `approval-list.md`, please print the full solver output for `L879` so it can be inspected manually before sign-off.
- **Part 3 (29 benchmark problems):** Approved. All 29 solver outputs match the exact real solution sets.
- **Part 4 (Regression & planted-mistake metrics):** Approved.

### 2. Unknown-name dependence on `024` (`vxy + ux^2 + x = 0 ; uy^2 + x^2 = 0`): **Defer to W3b**
- Approved to leave as-is for W3a and address in W3b.
- Keep the named regression test in place so any change in behavior is caught immediately.

### 3. Coalescing roots at boundaries (`003`, `013`, etc.): **Defer to W5**
- Approved to keep as-is for W3a and handle all boundary-coalescing cases together in W5.

---

## Non-blocking notes to log for W5 (do not change in W3a)

These are presentation/formatting quirks noticed during validation; no action needed now, just keep them on the W5 radar:
- **Exact tuples using `≈` (`020`, `022`):** `(x, y) ≈ (r₁, a/x)` and `(x, y, z) ≈ (r₁, r₂, r₃)` use `≈` for exact symbolic roots, which can be misread as numerical approximation.
- **Self-referential tuple (`020`):** `(x, y) ≈ (r₁, a/x)` references `x` on the right-hand side instead of `(r₁, a/r₁)`.
- **Skipped root subscript (`L499`):** Roots are labeled `r₁, r₂, r₃, r₆`.
- **Inverted root order (`030`):** `r₁` is the 3rd smallest root and `r₃` is the smallest.

---

## Next step

1. Print the full solver output for **`L879`** so I can sign off on it.
2. You are cleared to record all other approved items from Parts 1–4.