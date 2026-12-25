# Review of the two clutter notes

Reviewer's report, 2026-12-25. It reviews `clutter-values.md` (called V below) and `clutter-conditions.md` (called C below). No repository file was changed. The notes were not rewritten.

## Tags

- **[read: source §]**: I opened that source and saw it. For papers, "l." gives the line in the note-writers' `paper.txt` / `raw.txt` text file in the paper's download folder. For the engine, the source is a file under `crates/rezanova-equation/src/core/`.
- **[checked: script]**: I re-derived it with sympy 1.14, exact arithmetic. My script is `fr-scripts/review_checks.py` and its output is `fr-scripts/review_checks.out` (51 checks, all pass). It shares no logic with the notes' scripts.
- **[derived]**: my own short deduction.
- **[memory]**: my own recall, not seen in an opened source.
- **[own judgement]**: my opinion on fit or priority.

Two disclosures [own judgement]:
- I ran `git status` once in the repository before I switched to `GIT_OPTIONAL_LOCKS=0`. That command can refresh cached file times in `.git/index`. It changes no tracked content. No cargo or npm command was run.
- I did not run the engine. Every statement about what the engine does comes from reading its code.

---

## 1. Summary verdict

- **The notes are careful and mostly right.** I opened the sources behind 42 groups of [read] citations. All say what the notes claim, except one misattribution and five small looseness points (section 2). [read: see table]
- **All mathematics marked [checked] or [derived] holds**, with two limits the notes do not state (section 3). [checked: review_checks.py]
- **One rule is false as written for this engine.** V rule 8 says (w^β)^γ → w^(βγ) when −1 < β ≤ 1. That is a principal-branch fact. REZANOVA's real domain takes the real odd root of a negative number, and there the rule fails: ((−8)^(2/3))^(3/2) = 8, not −8. [checked: E9] [read: representation/evaluate.rs `rational_power`]
- **One citation is misattributed.** C credits Wilson–Bradford–Davenport §3.2 with the condition "leading coefficient non-zero on the case". The paper does not state it. It says an even power is enough. The note's mathematics is right and the paper's sentence is the loose one. [read: cc-dl-1205.6285 l.248–249] [checked: C1–C5]
- **The two notes agree with each other.** I found no real conflict, only loose ends (section 4).
- **The main weakness is fit.** Neither note read the engine. Most of the cheap rules they recommend are already in `core/tidy/`. The engine's checker does not consume certificates; it proves again from nothing. Some recommended rules cannot pass that checker today. And the checker's all-or-nothing fallback, which neither note mentions, is the likeliest reason the owner saw clutter that existing rules already remove (sections 5 and 6). [read: tidy/*.rs, parameters/same_cases.rs] [own judgement]
- **No recommended rule is a heuristic that decides an answer.** Every choice in them is a choice among forms proven equal, or a work limit that keeps the old form. [own judgement]

---

## 2. Citation checks

### 2.1 Claims marked [read]

Verdicts: **OK** = the source says it at the place given. **OK, loose** = right in substance, with a caveat. **Wrong** = the source does not say it.

| # | Claim | Note | Verdict | Evidence |
|---|---|---|---|---|
| 1 | A fixed term order gives a unique reduced Gröbner basis (Wibmer, abstract) | V §1.1, C §3 | OK | [read: cc-dl-math_0608019 l.19–20]. The sentence is about the ideal of a fibre, which is an ordinary ideal. |
| 2 | f ∈ I iff remainder on a Gröbner basis is 0; radical membership; Rabinowitsch 1 ∈ ⟨B, 1 − tf⟩; ideal equality by both inclusions; Delahaye–Mayero (Shen et al. §3.1–3.2) | V §1.1, §1.3, §5 | OK | [read: cv-2604.13514 l.65, l.161–182, l.249, l.282–301] |
| 3 | Lemma 2.1 (radical and real radical tests), Thm 2.2 (both Nullstellensätze), real radical "much more difficult" (Lasserre–Laurent–Rostalski) | V §1.2 | OK | [read: cv-math_0609528 l.113–117, l.372–390] |
| 4 | "it is not sufficient to divide it by N … must test if it belongs to √N" (Montes 2007 §2) | V §1.2 | OK, loose | [read: cc-dl-math_0601674 l.175–180]. Montes says this of the older specification whose N is not radical. His own Def. 4 then requires N radical, so division is enough there. |
| 5 | Red-specification, Def. 4, three conditions (Montes 2007) | V §4, C §2.2 | OK | [read: same l.184–198] |
| 6 | Reduced polynomial Def. 5; specializes well Def. 6; W* | V §1.5, C §2.2 | OK | [read: same l.215–228] |
| 7 | BUILDTREE property 3, "reduced wrt Σv (not faithful)" | V §4 | OK | [read: same l.243–247] |
| 8 | Can-specification Def. 11, Thm 12 unique, DIFFTOCANSPEC, closure is V(N) (Montes 2007 §4) | C §3 | OK | [read: same l.523, l.621–643, l.667–690] |
| 9 | Conjecture 7 | V §4, C §3 | OK | [read: same l.290] |
| 10 | CGS definition; MCCGS Def. 1 (i)–(iv); GENIMAGE "uses arbitrary bounds" (Manubens–Montes) | V §4 | OK | [read: cv-math_0611948 l.93–104, l.121–122] |
| 11 | Step ii groups segments with a common reduced basis; "final simple description" | C §0, §3, §4 | OK | [read: same l.182–184, l.243] |
| 12 | Thm 2 unique can-specification; P-tree Defs 3–5; Thm 7; the example where a point is hung under a branch | V §4, C §3 | OK | [read: same l.219–232, l.259–287, l.318–325, l.332] |
| 13 | Saturated ideal, quasi-component, closure; prem = 0 iff null; NormalForm; Normalize; Thm 1 of their [4] (Li–Moreno Maza–Pan) | V §1.3, §1.4 | OK | [read: cv-0903.3690 l.139–145, l.165–186, l.244–254, l.720] |
| 14 | Radical membership by an extra letter; cheap inclusion tests; Thm 4.3; Nabeshima (Bigatti et al.) | V §1.3, C §2.3 | OK | [read: cc-dl-2404.13514 l.33–37, l.200–202, l.218–219, l.292] |
| 15 | Stoutemyer 2012: "build in provisos … attached automatically" | V §1.3 | OK, loose | [read: cv-1203.1350 l.277–279]. The source says "optionally attached automatically". The note's ellipsis drops "optionally". |
| 16 | Stoutemyer 2012: goal 1, goals 6 and 7, ranking sentence, three definitions, "unnecessarily costly" | V §1.3, §3 | OK | [read: same l.166, l.178, l.182, l.198, l.292–298, l.332–336] |
| 17 | Stoutemyer 2012: eq. (7) and (22) csgn; Props 2–4; eq. (24); mal-transformation | V §2 | OK | [read: same l.597–599, l.1085–1087, l.949–958, l.1123, l.351–353]. All are stated for complex w and the principal branch. |
| 18 | Stoutemyer 2013: candid form §4.3.1 and its example; domain contraction §4.3.3 | V §1.3, §1.5, §3 | OK | [read: cv-1305.3215 l.817, l.823–825, l.1069–1070] |
| 19 | Thomas decomposition: Defs 2.2, 2.4; Ex. 2.5; "does not need to be a canonical normal form"; Cor. 2.8; Rem. 2.9; Wang 1998 Thm 4 (Bächler et al.) | V §1.4, §4 | OK | [read: cv-1108.0817 l.157, l.191, l.199–219, l.319–346] |
| 20 | "first truly algorithmic approach is ten years old ([20], refined in [7])"; the "Manipulation" error class (Davenport et al.) | V §2 | OK | [read: cv-1212.5417 l.41, l.309–310]. I confirmed the text; I did not check each section label. |
| 21 | Incompatibility S + N + Z = 0, Def. 1.2.4 (Lombardi–Perrucci–Roy) | V §2 | OK | [read: dl-1404.2338 l.226–238] |
| 22 | Rich–Stoutemyer "absurd numbers" | V §2 | OK | [read: cv-1302.2169 l.29–57] |
| 23 | Moses' paper "possibly his most highly-cited"; Richardson and Caviness passage; the date mismatch (history paper) | V §3 | OK | [read: cv-2501.16457 l.367, l.512–517, l.1032–1033] |
| 24 | "A comprehensive result lists explicit expressions …" given as (Def. 1.1, 1.2) (Corless–Jeffrey–Stoutemyer) | V §3 | OK, loose | [read: cv-2009.08431 l.93–95, l.199–220]. The quoted sentence is in the abstract. Defs 1.1 and 1.2 define a comprehensive and a generic *antiderivative*. The table practice quote is at l.215–217 and is right. |
| 25 | Cofactor representation "can be considered as a certificate"; sparsest is NP-complete (Hofstadler–Verron) | V §5 | OK, loose | [read: cv-2302.02832 abstract]. The NP-complete problem is "a representation with a bounded number of terms". |
| 26 | Kapur–Yang: faithful CGS, monic leading coefficients | V §4 | OK | [read: cc-dl-2003.07957 l.72, l.148, l.179–185] |
| 27 | Regular semi-algebraic system [Q, T, P>]; border polynomial; Prop. 1; "after some simplification" 4a³ + 27b² > 0 (Chen et al. 2010) | V §4, C §3 | OK | [read: cc-dl-1002.4784 l.31–41, l.97–101, l.184–185, l.203] |
| 28 | Guards "undergo sophisticated simplification … Dolzmann and Sturm (1997b)"; "sufficient but not necessary" (Košta–Sturm) | V §4 | OK | [read: cc-dl-1501.05098 l.154–157, l.275–278] |
| 29 | RegularChains simplifier "was incorrectly discarding certain positivity conditions", Software Remark 1 under §4.1.1 | C §0, (a) | OK | [read: cc-dl-1902.04882 l.667, l.781–790] |
| 30 | QEPCAD B "performs better than Redlog at simple solution formula construction" | C §1.4 | OK | [read: same l.612] |
| 31 | "Can the fact that B is in the context … be used to simplify B?"; "adding/subtracting a multiple of an element of G is adding/subtracting 0"; "never … made things worse"; "generally cheap" (Wilson–Bradford–Davenport) | C §0, §2.1 | OK | [read: cc-dl-1205.6285 l.88–89, l.280–284, l.616–619] |
| 32 | **Pseudo-remainder keeps the sign "only with an even power of a leading coefficient that is non-zero on the case [read: same, §3.2]"** | C §0 item 2, table in §5 | **Wrong attribution** | [read: same l.243–252]. The paper says: "When g = 0 and c > 0, or when d − e + 1 is even, prem(f, g) has the same sign as f." It gives no non-zero condition. The note's own counterexample shows the paper's sentence fails at c = 0 [checked: C1–C3]. The condition is the note's finding. It should be tagged [checked], not [read]. C §2.1 does tag it [checked] there. |
| 33 | Parametric Gauss: branching, D1, D2, Props 6 and 7, "does not refer to ⊢K"; Alg. 2; Ballarin–Kauers remark (Seiler–Seiß–Sturm) | C §0, §1.5 | OK | [read: cc-dl-2003.00740 l.343, l.354, l.414–417, l.459–462, l.616–634] |
| 34 | "DNF guards are easier to read [§5]"; "non-trivial to define what optimal should mean [§4]"; "harder to read" | C §0, §4 | OK, loose | [read: same l.613, l.648–649, l.878–879]. "Easier to interpret" is in §4, not §5. "Much harder to read" is in §5. |
| 35 | Standard simplifier is "[19, Sect. 5.2]"; positive variables | C §1.1 | OK (as secondary) | [read: same l.687–689] |
| 36 | Redlog's simplifier "implicitly discovers" entailed constraints | C §1.1 | OK (as secondary) | [read: cc-dl-1902.04882 l.1005–1008; cc-dl-1706.08794 l.268] |
| 37 | Def. 2.1 consistency; N = {ab} means both non-zero; Suzuki–Sato on irreducible factors; KSW passes Gröbner bases, "consistency checks rely on such bases"; coverage test; Gröbner cover sentence; "need not be faithful" (Cagliero et al.) | C §0, §2.2, §3 | OK | [read: cc-dl-2611.26457 l.39, l.58, l.84–91, l.703–731, l.742] |
| 38 | Brown 2024 Alg. 2 line 18, "Gi satisfies ¬C ⇒ (Gi ⇔ W)"; "standard mathematical practice" | C §0, §4 | OK | [read: cc-dl-2412.00963 l.78, l.756] |
| 39 | Verified atom rules: Unpower (even and odd n), constants, p = q into p − q = 0 (Scharager et al.) | C §1.2 | OK | [read: cc-dl-2105.14183 l.446–447, l.1205–1226] |
| 40 | Equational constraints: Def. 2, Ex. 1(c), Collins 1998, Ex. 3 resultant −2y² (England et al.) | C §2.1 | OK | [read: cc-dl-1903.08999 l.149–160, l.511–514] |
| 41 | Tarski `bbwb` used before linear substitution | C §1.2 | OK | [read: cc-dl-2201.00544 l.237–238] |
| 42 | Hierarchical CTD: disjoint V(Aᵢ) \ V(Bᵢ) | C §3 | OK (as secondary) | [read: cc-dl-1406.0599 l.116–133] |

### 2.2 Claims marked [secondary] or [memory]

| Claim | Note | Status | Basis |
|---|---|---|---|
| Monagan–Pearce 2006: prime ideal needed; minimises total degree of numerator plus denominator; DOI 10.1145/1145768.1145809 | V §1.5 | Confirmed at the secondary level | [read: the installed sympy 1.14 docstring of `ratsimpmodprime`, which says exactly this and gives that DOI]. The paper itself stays unread. |
| Normal form is a canonical simplifier on k[x]/I (Cox–Little–O'Shea) | V §1.1 | Confirmed by test, and standard | [checked: A3] [memory] |
| J ∩ k[x] = I : q^∞ for J = I + ⟨qt − 1⟩ (CLO ch. 4 §4) | V §1.3 | Confirmed by test, and standard | [checked: B1, six ideals, against a saturation computed without t] [memory] |
| Buchberger–Loos 1982, pp. 11–43; canonical and normal simplifier definitions | V §1.5, §3 | Bibliography and definitions agree with my recall | [memory]. Unit-normal wording unconfirmed. |
| Stoutemyer, Ten commandments, JSC 46(7) 859–887, 2011 | V §3 | Confirmed | [read: cv-1203.1350 l.1267; cv-1305.3215 l.1600] |
| Moses 1971, "politics of simplification" | V §3 | Agrees with my recall. The ACM proceedings acronym is usually written SYMSAC '71 | [memory] |
| Richardson, J. Symbolic Logic 33(4) 514–520, 1968 | V §3 | Agrees with my recall | [memory] |
| Caviness, JACM 17(2), 1970 | V §3 | Agrees with my recall | [memory] |
| Carette 2004 and 2007 | V §3 | Bibliography agrees with my recall. "Def. 1 on the slides" unconfirmed | [memory] |
| Corless–Jeffrey unwinding number; Beaumont et al. 2007; Bradford et al. 2002 | V §2 | Bibliography agrees with my recall | [memory] |
| Denesting classics (Borodin et al., Landau, Zippel) | V §2 | Titles in Cavallo's reference list confirmed. Landau, SIAM J. Comput. 21 (1992), agrees with my recall | [read: cv-2403.04776 l.489–504] [memory] |
| Dolzmann–Sturm 1997 rules (a)–(e), exactness and costs | C §1.1 | Agrees with my recall in outline: atom normal form, smart simplification with a background theory, Gröbner simplifier, tableau. Section numbers and costs **unconfirmed** | [memory]. The engine itself cites this paper as "§6.3" for factor signs [read: parameters/signs.rs header], so a copy may exist with the owner. |
| Brown 2009/2012, Brown–Strzeboński 2010: black box, white box, monomial inequalities | C §1.2 | Outline agrees with my recall. The NP-completeness is, as I recall, for the non-strict case; the strict case is polynomial. **Unconfirmed** | [memory] |
| Brown–Vale-Enriquez, JSC 100 (2020) | C §1.2 | Confirmed as a reference | [read: cc-dl-2411.03070 l.1601] |
| Chen–Moreno Maza, CASC 2015 | C §1.3 | Exists as cited. Content **unconfirmed** | [memory] |
| Dillig–Dillig–Aiken SAS 2010, "no leaf can be replaced by true or false" | C §5 | Agrees with my recall | [memory] |
| Lazard–Rouillier 2007; Corless–Jeffrey 1992 on generic versus complete answers | C §4, V §4 | Agrees with my recall | [memory] |
| Buchberger–Hong 1991; Phisanbut 2011 ch. 8 | C §2.1 | Confirmed as references in the paper read. The thesis's own precondition for the pseudo-remainder rule is **unconfirmed** | [read: cc-dl-1205.6285 l.243, l.675] |
| KSW 2010/2013 details; Montes–Wibmer Table 6; CTD 2007 | C §3 | Only as described by the papers read | [read: cc-dl-2611.26457 §4.2–4.3] |

---

## 3. Mathematics checks

All by `fr-scripts/review_checks.py`. Labels are the script's.

### 3.1 Normal form modulo a reduced Gröbner basis

- It is canonical for the **ideal**. Sixty random pairs that differ by an element of ⟨a + c, c² − b⟩ have equal normal forms. [checked: A3]
- It is not canonical for the **points**. Modulo ⟨a²⟩ the value a stays a. [checked: A1]
- Over ℝ the real radical is needed. Modulo ⟨a² + b²⟩ the value a stays a, and a is not even in the complex radical: (i, 1) is a zero, and 1 ∉ ⟨a² + b², 1 − ta⟩. [checked: A2, A2b, A2c]
- So V §1.2 and C §2.2 "real-only gap" are right: reduction is sound always, complete on the points only after the radical (ℂ) or real radical (ℝ). [checked] [derived]
- The normal form depends on the order. V's example is right. [checked: A4]
- ⟨b, b⟩ → {b}; ⟨c − a, c⟩ → {a, c}; ⟨b, b, c − a, c⟩ → {a, b, c}. [checked: A5, A6]
- **Limit the notes do not state.** Over ℝ a case also has sign conditions. The polynomials that vanish on the case's points can then exceed even the real radical of its equations. The saturation by strict-inequality polynomials in C R3′ covers the product case (ab = 0, a > 0 gives b = 0). Nothing ideal-based covers the rest. This costs completeness only, never soundness. [derived]

### 3.2 Saturation through t·q − 1

- Eliminating t from I + ⟨tq − 1⟩ gives I : q^∞. I compared it with a saturation built from repeated ideal quotients, on six ideals. All agree. [checked: B1]
- V's four worked cases are right: NF(c·t) = 1; −c/a → 1 on a + c = 0; b/a → a on b = a²; ⟨ac, at − 1⟩ contains c with the cofactors given. [checked: B2–B5]
- ab − 1 = 0 gives a ≠ 0 by 1 = −(ab − 1) + b·a. [checked: B6]
- The step is sound only for a q certified non-zero on the case. Without a ≠ 0, "ab = 0 → b = 0" loses the point (0, 1). Both notes say so. [checked: B8]
- **Limit the notes do not state.** V §1.3 says "t is printed as 1/q" with q the *product* of the ≠ polynomials. With q = ab the value 1/a has normal form b·t, which prints as b/(ab). That is longer than the input. One letter per irreducible ≠ factor avoids it; V's own check B3 quietly uses two letters. [checked: B7]

### 3.3 Pseudo-remainder

- prem(x² − a, c·x, x) = −a·c², and c²·f − prem = (c·x)·g. [checked: C1, C2]
- At c = 0, x = 2, a = 1 the old conditions g = 0 and f > 0 hold and the new atom −a·c² > 0 is false. C's counterexample is right. [checked: C3]
- With c ≠ 0 the signs agree on g = 0, at 16 exact points. [checked: C4]
- With an odd power the sign also depends on the sign of c. [checked: C5]
- So the rule needs both: an even power, and c ≠ 0 implied by the case. [derived]

### 3.4 The discriminant example

- D′ = −27b² + 18bcx − 4bx³ − 4c³ + c²x². [checked: D1]
- On c = x²/3 it is −(x³ − 27b)²/27. [checked: D2, D5]
- The cofactor identity with q = −(x⁴ + 3cx² + 36c² − 162bx)/9 expands to zero. [checked: D3]
- With b = x³/27 as well, the cubic is (t + x/3)³. [checked: D4]
- So "c = x²/3 and D′ ≤ 0" is "c = x²/3". C §6.2 is right. [checked]

### 3.5 Square roots

- Over ℝ, √(u²) = |u|; it equals u iff u ≥ 0 and −u iff u ≤ 0. [checked: E1, E2]
- Over ℂ, √(z²) = z exactly when Re z > 0, or Re z = 0 and Im z ≥ 0. Checked on 25 Gaussian integers and on V's eight points. This is Stoutemyer's eq. (22). [checked: E3, E4]
- (√z)² = z at z = −1 − 2i. √(−1)·√(−1) = −1 ≠ √(1). [checked: E5, E6]
- Modulo r² + 2a: r² → −2a and r³ → −2a·r. [checked: E7]
- **Limit V states only in passing.** The name r with r² = u does not carry r ≥ 0. Modulo r² − a² neither r − a nor r + a reduces to zero. So √(u²) → ±u can never come from the normal form. It needs the sign of u as a separate fact. [checked: E8]
- **V rule 8 is unsafe over ℝ here.** See section 1. [checked: E9]

### 3.6 Denesting and rational simplification

- The square-root denesting formula holds at four test triples and fails at (a, b, c) = (−3, 2, 2). [checked: F1, F2]
- V's condition "a ≥ d ≥ 0" is the same as "a ≥ 0" once c ≥ 0 and a² − b²c ≥ 0 hold. [checked: F3] [derived]
- `ratsimpmodprime` returns 1 for −c/a modulo ⟨a + c⟩, and 0 for (a² − b)/(a − b) modulo ⟨a² − b⟩ with no proviso, although the denominator vanishes on the case at a = b = 0 and a = b = 1. V's warning is right. [checked: G1, G2]

### 3.7 Small rules of C

- −(b − a²/4) = (1/4)(a² − 4b). [checked: H1]
- Sign-set unions for merging. [checked: H3]
- −27s² ≤ 0 always, and ≥ 0 iff s = 0. [checked: H4]
- A sum of squares is not visible after expansion: (a − b)² + c² expands with a negative coefficient. So C R5's "recognised structurally" finds p = c·q² and sums of even monomials only. That is sound and incomplete. It is a fixed test, not a heuristic. [checked: H5] [own judgement]

---

## 4. Agreement between the notes

**Where they agree** [read: both notes]:
- Replace a case's equations by the reduced Gröbner basis under one fixed order (V rule 1; C R3).
- Reduce the other atoms and the values modulo that basis (V rules 2–4; C R4, R9).
- Saturate by what is non-zero on the case (V §1.3; C R3′).
- Certificates are cofactor identities; sign facts cover the rest.
- Ideal methods are sound over ℝ and incomplete; squares that must vanish are the cheap patch (V rule 1 optional step; C R5).
- Among proven-equal forms, show the shorter (V rule 3, step 7; C R4, criterion 5).
- Montes's Def. 4 and Def. 5 are the model for a clean case.

**Loose ends, not contradictions** [own judgement]:
1. **Term order.** V suggests "the letters' order in the problem, last letter eliminated first". C suggests "lex with the CAD's last letter highest". One order must be chosen for both conditions and values, or a case's equations and its values will keep different letters.
2. **What saturation uses.** V saturates by the ≠ polynomials only. C also uses the strict-inequality polynomials. C's version is stronger and still sound; take C's.
3. **Shorter form against canonical form.** V wants a fixed point (rule 10). C keeps "whichever of p and NF(p) is shorter". If the unreduced p is shown, two equal atoms can look different. Deduplication (C R1) and same-polynomial merging (C R2) must then compare normal forms, not shown forms.
4. **Order of C's steps.** C runs R1 and R2 before R3 and R4 and says "repeat from R3". Atoms that become equal only after reduction need R1 and R2 again. The loop should run all steps to a fixed point. The engine's tidy loop already does that. [read: tidy/cases.rs `Beside::shorter`]
5. **The letter t = 1/q** is V's alone. C keeps denominators and certifies each factor. C's way has no length hazard (3.2).
6. **Merging cases** (C R11) and **radicals** (V rules 6–9) each appear in one note only. No overlap, no conflict.
7. **Pseudo-remainder.** C allows it with a guard. V calls it a zero test only. These are consistent.

---

## 5. Fit to REZANOVA

### 5.1 What the engine already does

I read `tidy/mod.rs`, `tidy/value.rs`, `tidy/cases.rs`, `tidy/condition.rs`, `tidy/length.rs`, `parameters/same_cases.rs`, `parameters/prover.rs`, `parameters/surd.rs`, `parameters/given.rs` and the head of `systems/linear_unknowns.rs`.

- **The checker proves again; it takes no certificate.** `says_the_same` asks `implies` for every condition and `Same::expression` for every value. So a rule "fits" when those two can prove its result inside their work limits. A cofactor certificate is at most a hint for the proposer. [read: same_cases.rs `says_the_same`]
- **`implies` is a refutation.** It shows that the givens with the negation cannot hold, by `can_hold`. Over ℝ `can_hold` tries: one-letter samples; factor signs; an equation that gives a letter outright (substitution); an example; named roots; then the cylindrical decomposition under a work limit. The Nullstellensatz test with checked cofactors (`never_over_c`) runs **only over ℂ**. [read: prover.rs `can_hold`, `implies`, `never_over_c`]
- **Values are compared in two steps.** First, old and new must be defined at the same places under the case (`defined_alike`, by `needs` and `implies`). Second, the difference must vanish (`Under::zero`). `Under::zero` knows square roots only, at most three, each as a name g with g² = radicand. It does not know g ≥ 0. A root inside a root, or a cube root, gives "not shown". [read: same_cases.rs `Same::expression`, `equal`; surd.rs `Value::of`, `vanishes`]
- **Each new case must imply one old case that became it.** [read: same_cases.rs, the `from` vector in `says_the_same`]
- **If any step is not shown, the whole first answer is shown.** [read: tidy/mod.rs `shorter`, `shown`; docs/architecture/equation/tidy2-spec.md l.61]
- **Condition kinds are ≠, >, ≥, =, ≠-other and "defined".** There is no < or ≤. [read: representation/relation.rs `ConditionKind`]
- **Tidy already has** [read: tidy/condition.rs, tidy/cases.rs, tidy/value.rs]:
  - the number in front of a condition removed, with its sign;
  - factor-by-factor reading, with factors of known sign removed;
  - b² > 0 as b ≠ 0, and −b² ≥ 0 as b = 0;
  - the shorter of the multiplied-out and the product form, and a form solved for a letter;
  - a condition implied by the others removed (the general prover, longest first);
  - a case that cannot hold removed;
  - an equation that gives a letter outright put into the other conditions and the values, where shorter;
  - 0·u → 0 and common factors of a quotient cancelled, only where the value is defined on the case;
  - a minus moved into a sum; numbers taken out of roots;
  - since today, whole powers of roots.
- **The engine has its own Gröbner code** with tracked cofactors and a cofactor check. So Gröbner rules need no outside crate. [read: systems/groebner.rs `groebner_tracked`, `check_cofactors`]

### 5.2 Each rule judged

Soundness column: every rule's result is re-proven by the checker, so a wrong rule costs a lost tidy, not a wrong answer, as long as the checker is sound. I still judge each rule's own soundness over ℝ. "Passes today" means the present `implies` and `Under::zero` can prove it, as far as I can tell from the code. [own judgement throughout this table, on the code read above]

| Rule | In the engine? | (a) Sound over ℝ | (b) Passes today's checker | (c) Owner's examples fixed | (d) Work |
|---|---|---|---|---|---|
| **C R10** build one conjunction at a branch join, never concatenate | No (planned) | Yes | Yes: it happens before the answer check, or tidy's `needed` proves it | "b = 0 and b = 0" | A scan of the list |
| **C R1** deduplicate | Yes, inside tidy (`needed` finds an identical condition at once) | Yes | Yes | "b = 0 and b = 0" | n log n |
| **C R0** normalise an atom | Mostly: number and sign removed, shortest form | Yes | Yes | "−b = 0"; "−(b − a²/4) > 0" | Linear |
| **C R2** one sign condition per polynomial | Partly: an implied atom goes. Two atoms are not combined into one (p ≥ 0 and p ≠ 0 into p > 0; p ≥ 0 and −p ≥ 0 into p = 0) | Yes | Yes, both directions are one-polynomial facts | None listed | n log n |
| **V 5** 0·X → 0, 0/a → 0, X/X → 1 | Yes (proposer); the comparison learned 0·X today | Yes, only where X is defined on the case. The rule enlarges the domain otherwise | Yes | "0·a⁻¹", "c·c⁻¹", "−c·c⁻¹" | One `implies` per denominator |
| **V 4** cancel gcd(N, D) | Yes, where the value is defined | Yes, same proviso | Yes | "c·c⁻¹" | One gcd |
| **V 6** (√u)^(2k) → u^k | Yes, since today | Yes over ℝ where √u is defined. Whole exponents are also right for real odd roots | Yes for a plain root (g² = radicand). For a root under a root, `Under::zero` gives up; I could not see from the code how the comparison then proves it | "√(−4a − 3(√(−a))²)" | Linear |
| **C R4 / R9 / V 2–3, linear case**: use an equation that gives a letter | Yes | Yes | Yes: the prover's own third method is this substitution | "c = a and c = 0"; "−c/a" with a = −c | Substitution |
| **C R3, linear case**: reduced row echelon form of several linear equations | Partly (one equation at a time, shortest first) | Yes | Yes, by substitution | "c = a and c = 0" | Gaussian elimination |
| **C R5** decide squares | Partly: pure even powers after factoring | Yes | Yes | The D′ ≤ 0 example (the substitution of c already exposes the square) | One factorisation |
| **C R6, R7, R8** implied ≠, factor signs, general implied atom | Yes | Yes | Yes; R8 is the same prover call | None listed | R8 can reach the decomposition's limit |
| **C R3 / V 1, non-linear**: reduced Gröbner basis of the equations | No | Yes | Doubtful over ℝ: the proof that old and new equations imply each other falls to the decomposition, since the cofactor test is ℂ-only | None listed | One basis; then possibly a decomposition per atom |
| **C R3′ / V §1.3** saturation | No | Yes, if every saturating polynomial is certified non-zero on the case | Same doubt | None listed ("ac = 0, a ≠ 0" is V's extra example) | One basis with extra letters |
| **C R4 / V 2–4, non-linear**: normal forms modulo the basis | No | Yes | Same doubt for conditions. For values `Under::zero` asks `implies` per coefficient | None listed | Division; proofs as above |
| **V 4 canonical variant**: the letter t = 1/q | No | Yes | As above | None; can lengthen (3.2) | One basis |
| **C R11** merge cases that differ in one sign set | No | Yes | **No.** The merged case implies neither old case alone, so the `from` test fails | None listed | Linear to propose |
| **V 7** √(u²) → \|u\| → ±u | No; `tidy/value.rs` says letters are never taken out of a root | Yes with the sign fact | **No.** `Under::zero` has no g ≥ 0 | None listed | One sign proof |
| **V 8** √u·√v ↔ √(uv); (w^β)^γ | No | First two parts yes with the sign facts. **The clause "−1 < β ≤ 1" is false for real odd roots** | **No**: three different root names | None listed | Sign proofs |
| **V 9** denesting | No | Yes with c ≥ 0, a² − b²c ≥ 0, a ≥ 0 and the sign of b | **No**: nested roots | None (V says so) | — |
| **C R4 pseudo-remainder variant** | No | Only with an even power and c ≠ 0 proven | Yes if proposed correctly | None | Cheap |
| **V 10** one order; fixed point | The loop runs to a fixed point | — | — | — | — |

### 5.3 (e) Is any rule a forbidden heuristic?

- No. [own judgement]
- "Keep the shorter form" is a fixed choice among proven-equal forms. The engine already has the owner's length measure (a letter counts twice). V's "Carette length or character count" should simply be that measure. [read: tidy/length.rs]
- C R8's budget is a work limit that keeps the atom. That is allowed.
- C R5's square test and Brown's fast tests are sound and incomplete. They decide nothing wrongly.
- Deleting a case (C R2, R3, R10) changes the answer's shape. The checker already demands a proof that the case can never hold. [read: same_cases.rs, the `None` branch of `leads_to`]
- Two things in the literature are heuristic and the notes rightly do **not** recommend them: MCCGS grouping by GENIMAGE "that uses arbitrary bounds" [read: cv-math_0611948 l.121–122], and searching for a general sum-of-squares certificate [own judgement].

### 5.4 Ranking: most clutter removed for least risk

1. **C R10 with R1: one conjunction at the branch join.** Removes "b = 0 and b = 0". Trivial work. No checker change. [own judgement]
2. **V 5 and V 4: zero products, 0/a, X/X, gcd cancelling, where the old value is defined.** Removes 0/a, c/c, −c/c. Already proposed by tidy; today's comparison change lets the proof pass. Keep the "defined on the case" guard exactly as it is. [own judgement] [read: tidy/value.rs `product`, `shorter_value`]
3. **V 6: whole powers of roots.** Removes the √(−4a − 3(√(−a))²) form. Done today. Add a test that a root under a root is proven, since `Under::zero` alone will not do it. [own judgement] [read: surd.rs `Value::of`]
4. **Own linear equations into conditions and values (C R3 linear, R4, R9; V 1–3 for linear equations).** Removes "c = a and c = 0" and "−c/a" on a = −c. Exists for one equation at a time; a full row reduction is the small step left. The prover's substitution method proves it cheaply. [own judgement] [read: tidy/cases.rs `with_own_equations`; prover.rs `given_outright`]
5. **C R0 and R2: atom sign and one sign condition per polynomial.** Removes "−b = 0" and "−(b − a²/4) > 0". R0 exists. R2's combining of two atoms is new, cheap and provable. Note: with only > and ≥ kinds, "positive leading coefficient" cannot always be reached; "b < a²/4" is a matter for the printer. [own judgement] [read: relation.rs `ConditionKind`]
6. **C R5, R6, R7, R8.** Already present. No new work. [read: tidy/condition.rs, tidy/cases.rs `needed`]
7. **Non-linear Gröbner rules (C R3, R3′, R4, R9; V 1–4).** Sound. No owner example needs them. They pay off only after the cofactor test is also allowed over ℝ (section 6, item 3); until then one failed proof discards the whole tidy. [own judgement]
8. **C R11 merging.** Sound, but it needs a change in the trusted checker. Do it only with the wider merging work of `compact-cases.md`. [own judgement]
9. **V 7, V 8 (without the β clause), V 9, the pseudo-remainder variant, the letter t.** No owner example. Each needs new checker knowledge or risks a longer form. Leave them. [own judgement]

**Which owner examples are left?** None, if items 1–5 hold in practice. I could not run the engine, so this is from the code only. [own judgement]

---

## 6. What both notes missed

1. **All or nothing.** One unproven rewrite in one case throws away every tidy step of the answer. An exact duplicate such as "b = 0 and b = 0" is removed by the existing `needed` at once, and "−b = 0" by the existing `shorter_condition`. So when the owner saw them, either the tidy proof had failed somewhere else in that answer (the 0·a⁻¹ value is a likely place, now fixed), or those conditions were never given to tidy. A per-case fallback (keep the old form of the one case whose proof fails) would stop one hard case from spoiling the rest. It needs care: `leads_to` and the "new implies old" test are per case already, so the change looks small. [read: tidy/mod.rs `shorter`; tidy/cases.rs `needed`; tidy/condition.rs] [own judgement]
2. **Most cheap rules exist.** Neither note compared its list with `core/tidy/`. The useful new work is small: the join (R10), combining atoms (R2), row reduction of linear equations. [read: section 5.1]
3. **Over ℝ the checker has no ideal test.** "No complex solution" implies "no real solution". So `never_over_c`, with > read as ≠ and ≥ dropped, is a sound extra method for ℝ: when it answers "never", the real answer is "never". Its cofactors are already checked. Without it, every Gröbner-style rewrite of conditions is proven by decomposition or not at all. This matches the main session's plan to use a case's own equations in implications. [read: prover.rs `can_hold`, `never_over_c`] [derived]
4. **The checker blocks merges.** See R11 in 5.2. To allow them, "new implies old" must become "new implies the union of the old cases that lead to it". For two cases that differ in one polynomial's sign set this is one refutation. [read: same_cases.rs] [derived]
5. **`Under::zero` has no g ≥ 0.** So no rule that turns √(u²) into ±u, or joins or splits roots, can pass, however good its sign certificate. Nested roots and odd roots are outside it too. [read: surd.rs] [checked: E8]
6. **Real odd roots.** Over ℝ the engine reads u^(1/3) for u < 0 as the real root. Rules copied from principal-branch papers (Stoutemyer's Props 2–4, csgn) need a second look before use over ℝ. Whole outer exponents are safe. [read: evaluate.rs `rational_power`; prover.rs `needs`] [checked: E9]
7. **No < or ≤ kind.** A "wrapped negative" in an inequality is partly a printing matter. Neither note looked at how a condition is printed. I did not either; the owner's words "extra parenthesis" suggest the printer deserves a look. [read: relation.rs] [own judgement]
8. **A condition must be defined, not only true.** `implies` answers "yes" only if the conclusion is defined wherever the givens hold. Reducing or cancelling inside a condition that has a denominator or a root changes where it is defined. The rules must treat conditions with the same "defined on the case" guard as values. C does not say this. [read: prover.rs `implies`]
9. **The proposer and the checker share the prover.** Tidy drops an atom because `implies` says so, and the checker confirms with the same `implies`. That is by design, but it means C's warning about the RegularChains bug is answered by the prover's own tests, not by independence. [read: tidy/cases.rs `needed`; same_cases.rs `follows`]
10. **A normal form can be longer.** Lex bases and normal forms can grow. Every Gröbner rule needs the "only if shorter" guard and a work limit. C says this for atoms; V only for values. [own judgement]

---

## 7. Sources still worth the owner bringing

In order of use for this work [own judgement]:

1. **Dolzmann and Sturm 1997**, J. Symbolic Comput. 24(2), 209–231. The engine already builds on it and C's account of its rules is from memory. Needed: the atom normal form, smart simplification, the Gröbner simplifier and the section numbers.
2. **Phisanbut 2011**, PhD thesis, Bath, chapter 8. To see whether she states the non-zero leading coefficient condition that Wilson–Bradford–Davenport's summary omits.
3. **Brown and Strzeboński 2010** (ISSAC) and **Brown 2012** (J. Symbolic Comput. 47). For exact cheap sign rules beyond factor signs, and to settle the NP-completeness statement.
4. **Monagan and Pearce 2006** (ISSAC). Only if rational values modulo non-linear equations are wanted (rank 7).
5. **Stoutemyer 2011**, "Ten commandments", J. Symbolic Comput. 46(7). For the display goals; low urgency.
6. **Montes and Wibmer 2010**, J. Symbolic Comput. 45, and **Chen and Moreno Maza 2015**, CASC. Only for case merging (rank 8).

Not needed for the clutter work: the denesting classics, Carette 2004/2007, Moses 1971, Richardson and Caviness, Lazard–Rouillier. [own judgement]

## Files

- This review: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/clutter-review.md`
- My checks: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/fr-scripts/review_checks.py`
- Their output: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/fr-scripts/review_checks.out`
