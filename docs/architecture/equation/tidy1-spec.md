# TIDY1: tidier Equation answers (signs, factors of known sign, isolation, "Otherwise")

Status: built (2026-12-05); results in §7. Approved plan: two tracks (user decision 2026-12-05). This gate is the small TypeScript track. The full simplifier is designed separately in SIMPLIFY-DESIGN1 and built in W5, in Rust.

## 1. The problem

The page answers correctly but untidily. The diode, with its constants and positive parameters:

```text
Assuming q > 0 and k > 0 and Iₛ > 0 and T > 0
If −I·Iₛ − Iₛ² ≥ 0:
  No solution
If I·Iₛ + Iₛ² > 0:
  V = kT·ln(−(−I − Iₛ)/Iₛ)/q
```

The same happens for `I = c(eⱽ − 1), c > 0` (`If cI + c² > 0`) and for `y = a·eˣ, a > 0` (`If ay > 0`). There are three sources:
- **The exp route** (`decideKernels`, `core/parameters/kernels.ts`):
  - it builds the positivity condition N·D > 0 as one expanded polynomial, so c·(I + c) becomes cI + c²;
  - it builds τ as `store.div(store.neg(P(a0)), P(a1))`, and the store never distributes, which leaves the double negative.
- **The assumption step** (`assumeOutcome`, `core/parameters/assume.ts`) can drop a case, or remove a condition the assumptions imply, but never rewrite a condition.
- **The printer** (`src/lib/display/printer/equation.ts`, named `equation-v6.ts` before this pull request):
  - it does not push a leading −1 into a lone sum over a denominator;
  - it flips a relation only when it has a single negative term.

**After TIDY1:**

```text
Assuming q > 0 and k > 0 and Iₛ > 0 and T > 0
If I > −Iₛ:
  V = kT·ln((I + Iₛ)/Iₛ)/q
Otherwise:
  No solution
```

The Phase 2 handoff (§4.6) and the follow-up ledger already list these items: "case conditions not simplified", "−(z − 1)/2 instead of (1 − z)/2", "quotient cancellation with free symbols". TIDY1 takes the deterministic part of them now. The rest stays with the full simplifier.

## 2. Decisions (user, 2026-12-05)

- **Two tracks:**
  - **TIDY1:** this gate, in TypeScript, after W0B-1 part 1a and before part 1b.
  - **SIMPLIFY-DESIGN1:** a design spec for the full simplifier, with an outside review, built in W5 in Rust.
- **Gemini's review** (shared by the user; it picks the spec with an outside review) sets five boundaries, all adopted:
  1. **This gate is fenced** to deterministic steps, each verified independently: no heuristics and no growth ahead of W0C.
  2. **A stricter safety rule:**
     - (a) exact value equality;
     - (b) domains and branches preserved under the assumptions;
     - (c) A ⊨ (C_orig ⇔ C_tidied), proved by an independent check, never by the tidier itself.
  3. **The Risch structure theorem** decides algebraic dependence of exp/log terms only modulo zero testing in the constant field. It does not decide unrestricted exp/ln equality.
  4. **E-graphs:**
     - polynomials stay in exact canonical forms, never AC saturation;
     - assumption-guarded rewrites need conditional ("colored") e-graphs;
     - our own deterministic Rust only, no outside crate.
  5. **Equation-only:** no simplifier shared with Integration. Only the input language and big integers are shared, as the roadmap's sharing rule says.

Points 3 and 4 concern the design track; they are recorded here so the two tracks stay consistent.

## 3. The four steps

The canonical V6 document changes only through step 1a (the answer's own expression) and step 2 (the kept conditions under assumptions). Steps 1b, 1c, 3 and 4 are layout only.

### Step 1: signs and double negatives

- **1a. At the source:** in `decideKernels`, τ = −a₀/a₁ is built from the negated polynomial and a denominator oriented to a positive leading coefficient. The numerator is `negate(a₀)`, with both negated together when `a₁` leads negatively. So ln(−(−I − c)/c) becomes ln((I + c)/c).
  - The value is unchanged by a ring identity.
  - The full and the assumed outcomes both carry the new form, and re-derivation verification covers it.
- **1b. In the printer, products:** a negative product whose numerator is one lone sum prints with the −1 distributed into that sum. So −(z − 1)/2 reads (1 − z)/2. This is a ring identity, within the printer's charter.
- **1c. In the printer, relations:** E op 0 where every term of E is negative flips to −E flip(op) 0. So −c² − cI ≥ 0 reads cI + c² ≤ 0. Today this happens only for a single negative term. A ring identity.

### Step 2: factors whose sign is known (under assumptions only)

New module `core/parameters/tidy.ts`, called at the end of `assumeOutcome` for each kept case:
- **Conditions considered:** `positive`, `nonnegative`, `nonzero`, `equal` with 0, and `not-equal` with 0, whose expression is a polynomial over ℚ in the parameters. A condition with a denominator, a function or a constant such as π is left alone.
- **The split:** E = k · ∏ pᵢ^eᵢ · R.
  - k is the rational content, made positive.
  - The product is the monomial content: each parameter's smallest exponent over the terms.
  - R is the rest.
  - Multivariate factorization is out of scope.
- **Sign facts:** pᵢ > 0 or pᵢ < 0 is proven when the opposite cannot hold. The check uses the assumptions and the case's other conditions on pᵢ alone, decided by cells (`parameterSamples` and `conditionHolds`).
  - A factor with a proven strict sign is dropped. A negative sign raised to an odd power flips the relation for `positive` and `nonnegative`.
  - Any strict sign makes the factor nonzero, so it can be dropped from `nonzero`, `equal 0` and `not-equal 0`.
  - A factor without a proven strict sign stays.
- **Certificate (safety rule c):** the new condition C′ replaces C only when both of these are proven unsatisfiable, with K the known facts restricted to the parameters of C and C′:
  - K ∧ C ∧ ¬C′;
  - K ∧ C′ ∧ ¬C.

  Fewer hypotheses make the claim stronger. The check uses the cells, or for several parameters the partial cylindrical decomposition (`conditionsSatisfiable`). An undecided check keeps C. The answer is never partial, only less tidy.
- **Then** `simplifyCases`' rules run again on the case. If R is a constant, the condition is left to the existing pruning.

**Not applied to outcomes without assumptions.** The plan also proposed calling this step from `caseOutcome`, with only a case's sibling conditions as facts. It is left out for two reasons:
- The outcome without assumptions is the reference that `verifyAssumedOutcome` compares against. Keeping it untouched keeps that check independent.
- Every parametric solve would pay for the equivalence checks.

Tidying with sibling facts alone belongs to the full simplifier.

### Step 3: solving a linear condition for one name (layout)

`printRelation` reads σ·r·x + rest op 0 as x op −rest/(σr), flipping when σr < 0, for a rational r ≠ 0. Today only r = 1 is read this way.
- **Which name:** `Layout.condition()` orders the candidates so that a parameter appearing in no assumption is preferred. Ties keep the existing order. So I + Iₛ > 0 reads I > −Iₛ.
- **Parameter coefficients** are already gone after step 2 where their sign is known. Otherwise the condition prints unisolated.

### Step 4: "Otherwise" (layout)

A case tree of exactly two cases prints its second case as "Otherwise:" when each has one condition and the two are structural complements:
- `positive E` with `nonnegative −E`, where the terms of E are those of −E with every sign flipped;
- `equal` with `not-equal` of the same sides;
- `equal 0` with `nonzero` of the same expression.

The case with solutions prints first. The canonical document and its case order are unchanged. Every other case tree prints as today.

## 4. The verifier amendment (safety rule c)

`verifyAssumedOutcome` checks that every kept case is a case of the full outcome with a subset of its conditions. It now also accepts a kept condition C′ that is not in the full case, when the full case has a condition C such that, with K the assumptions and the kept case's other conditions restricted to the parameters of C and C′:
- K ∧ C ∧ ¬C′ is unsatisfiable;
- K ∧ C′ ∧ ¬C is unsatisfiable.

The verifier runs this check itself, with `satisfiable` and the decomposition, and never calls `tidy.ts`. Its grid check and its re-derivation check are unchanged. Re-derivation repeats the deterministic tidy, so the outcome must come out identical. The adoption spec's evidence rule (`equation-adoption1-spec.md`) is amended to match.

**Safety rules a and b in this gate:**
- (a) Step 1a is a ring identity, checked by re-derivation, and by the parametric verifier substituting at samples. Steps 1b, 1c, 3 and 4 change no value: they are layout identities.
- (b) No rewrite touches a function's argument except by a ring identity on the argument as a whole (step 1a), so no domain or branch can change.

Substituting a symbolic answer back into the equation symbolically (exp∘ln under the case condition) needs the full simplifier. It belongs to SIMPLIFY-DESIGN1.

## 5. Out of scope (the full simplifier, SIMPLIFY-DESIGN1 then W5)

- multivariate factorization;
- sign facts from several parameters together;
- Dolzmann–Sturm formula simplification and CAD solution-formula construction;
- e-graphs;
- conditional ln/exp and radical rules;
- quotient cancellation with free symbols beyond step 1a;
- R1–R3 denesting;
- the other §4.6 items.

## 6. Evidence

- **Unit tests:**
  - each step, including where it must not fire: a factor of unknown sign; a non-strict sign (p ≥ 0); a condition with a denominator; an undecided certificate; two cases that are not complements;
  - the diode, `I = c(eⱽ − 1)`, `y = a·eˣ`, and a two-parameter case;
  - the verifier accepting proven-equivalent conditions and rejecting non-equivalent ones.
- **Updated expectations:** `kernels.test.ts`, `service.test.ts` and the golden corpus, with a before/after report of every changed answer text in the Equation corpus fast lanes. No outcome may move down the ladder.
- **Mutation checks**, each must be caught:
  1. a factor of unknown sign dropped;
  2. a relation flipped without a proven negative sign;
  3. isolation dividing by a negative coefficient without flipping;
  4. "Otherwise" printed for non-complements;
  5. the verifier accepting a non-equivalent condition.
- **Playwright:** the page's diode example reads "If I > −Iₛ" and "Otherwise".

## 7. Results (2026-12-05)

- **Built:** steps 1–4 and the verifier amendment, in `kernels.ts` (step 1a), the Equation printer (1b, 1c, 3), `core/parameters/tidy.ts` with `assume.ts` (2 and §4), and `presentation/layout.ts` (3, 4).
- **The diode** reads "If I > −Iₛ: V = kT·ln((I + Iₛ)/Iₛ)/q / Otherwise: No solution" on the page (Playwright, built app).
- **Corpus** (`tidy1-corpus-diff.md`, 3,080 runs a side, `main` against this branch):
  - no outcome kind changed;
  - 183 answer texts changed, each read: 114 to "Otherwise", 30 double negatives removed (`-(-` 30 → 0), 45 other sign and isolation changes;
  - no case went over the 60 s limit after; one did before, on a machine shared with another run.
- **The first corpus run found three worse texts**, corrected before this record: `d = 2c/2` (the rest is now divided term by term), `-(c + a)` printed `-c - a` (a −1 goes into a numerator only when that leaves fewer minus signs), and root definitions under "Otherwise" (an answer with root definitions keeps every case).
- **Mutation checks**, each caught by the tests:
  1. a factor of unknown sign dropped: the certificate keeps it; with the certificate removed too, three tests fail (the verifier rejects the outcome);
  2. a relation flipped without a proven negative sign: three tests fail;
  3. isolation by a negative coefficient without flipping: three tests fail;
  4. "Otherwise" without the complement check: one test fails; without the one-condition guard: the extra-condition test fails;
  5. the verifier's equivalence check always true: the equivalence test fails.
- **Seen, left for SIMPLIFY-DESIGN1:** polynomial conditions are not factored (`9999 + 160000n² + 80000n > 0`); `0/(abs)` is not reduced in the corpus rows that read `abs(z)` as a name. Not this gate's: a subscripted parameter (Iₛ) prints upright in the answer and italic in the input.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
