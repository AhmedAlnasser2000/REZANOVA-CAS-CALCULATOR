# EQUATION-TIDY2 implementation plan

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

**Goal:** right answers are shown short and without impossible cases, most "Tested" answers become proven, and no right answer is thrown away for its size.

**Spec:** `docs/architecture/equation/tidy2-spec.md`, approved by the owner on 2026-12-24 ("Yes approved"). The full tables are in `gemini-handoff.md` §3.2 to §3.4, with the additions of `review-evaluation.md` §3.

**How it is built:** inline in this session, tests first, a commit and push after each task on `claude/equation-tidy2`. No pull request until the owner asks.

**Shape:** `service.rs` decides, applies assumptions, and then calls one new step, `core/tidy::tidy_answer`, before the preview. That step rewrites the answer and asks the checker's own `core/parameters/same_cases` whether both say the same. If not, the first answer goes on unchanged. The routes, their checkers and their recorded outcomes do not change. Part 3 adds `core/unfold`, called in one place: at the end of `verify_equation_outcome`, and before the route's own check for the simple shapes.

## Constraints for every task

- No outside crates; `#![forbid(unsafe_code)]`; a file stays under 1,300 code lines; the licence header; every operation metered through `Ctx`.
- Work limits only (`ExpressionStore::capped`), never time limits. When tidying reaches its limit, the first answer is shown.
- `same_cases` and `unfold` never call `core/tidy`.
- No own any-precision numerics and no number theory: enclosures from `representation/enclosure`, square factors from today's integer code with a bounded search.
- `responses.tsv` and the benchmark's grades change only in Task 4, after the owner has seen the list. The other recorded vectors do not change at all.
- Never run: the crusher cases, the parked slow runs, `npm run test:gate`, Notebook's or Integration's full suites.
- Checks before each push: the crate's unit tests, the new tests, clippy and formatting for the crate, the policy tool, the memory check.

## What is most likely to go wrong

| Input or condition | Expected | Pinned in |
|---|---|---|
| A condition loses the note that it has a value (kT ≠ 0 after e^(0q/(kT)) became 1) | the comparison refuses, the first answer is shown | Task 1, `lost_conditions_are_refused` |
| The first list does not cover some letters | a new case there is refused | Task 1, `a_case_where_nothing_was_claimed_is_refused` |
| A letter with a negative value under a root taken apart (√(a²u)) | the root stays | Task 1, `letters_stay_under_roots` |
| Two equal conditions, each implied by the other, both dropped | one stays | Task 2, `one_of_two_equal_conditions_stays` |
| Values of k that pile up at the end of a domain (cos(ln x) = 1/2), k at an exact boundary (cos(x²) = 1) | proven, or "Tested"; never refused | Task 3, `boundaries_of_k` |

## Task 1. Tidy values and conditions

**Files:** create `src/core/tidy/{mod,length,value,condition}.rs`, `src/core/tidy/tests.rs`, `src/core/parameters/same_cases.rs` with its tests; change `src/core/parameters/assume.rs` (the comparison moves out), `src/service/service.rs`.

**Produces**
- `tidy::length::length(store, id) -> u64`: 2 for each letter, 1 for each number, sum, product, power and unary minus.
- `tidy::value::shorter_value(store, id, domain) -> Res<ExprId>`: common numbers out of sums and radicands, square numbers out of roots, √ of a negative number over ℂ, each kept only when it is shorter.
- `tidy::condition::shorter_condition(store, c, known, domain) -> Res<Option<Condition>>` (`None`: always true) and `Never` when it cannot hold.
- `same_cases::says_the_same(store, domain, given: &[Condition], before: &[Case], after: &[Case]) -> Res<bool>`: every old case that can hold leads to a new one with the same solutions; every new case leads to an old one with the same solutions, or, where the old list is proven to cover every value, cannot hold with an old case that has others. Two values are the same when they are identical, or their difference is zero and both have a value under the case's conditions.
- `tidy::tidy_answer(store, problem, given: &[Condition], outcome) -> Res<EquationOutcome>`.

**Steps**
- [x] `same_cases` tests first, with the lists of `review-evaluation.md` §2 and §6: `cancelling_needs_the_sign`, `lost_conditions_are_refused`, `a_case_where_nothing_was_claimed_is_refused`, `zero_over_m_is_zero_inside_its_case`, `both_have_a_value`.
- [x] Move the comparison out of `assume.rs`, add the three rules, run the tests of CHECK1 unchanged.
- [x] `length` tests: the owner's five examples (m(g − a), a(b + c), b(bc − 1), z(z − a), (d − c − 2)(d − c + 2) win; r² − b² stays; a name such as N₀ counts as one letter).
- [x] Value tests: (√(4r² − 4b²) + 2a)/2 → a + √(r² − b²); (−2b + √(4b² − 4ac))/(2a) → (−b + √(b² − ac))/a; √(−4) → 2i over ℂ, √(−u) and √(a²u) stay; √12 → 2√3; 0/m → 0 only beside m ≠ 0.
- [x] Condition tests: 4b = 0 → b = 0; 2 = 0 never; m/2 ≠ 0 → m ≠ 0; 4ac + 4ab > 0 beside a > 0 → b + c > 0; m(E − ghm) > 0 beside m ≠ 0 stays; (a² + 1)p > 0 → p > 0.
- [x] `tidy_answer`, the service, and a test over every recorded problem: the tidied answer equals the first at exact values inside every case, and tidying twice changes nothing.
- [x] Commit and push.

**What came out differently**
- The comparison asks that every new case leads to a single old one, for every list. The weaker rule for lists that cover every value is not needed.
- Whole square numbers always come out of roots (√12 = 2√3), whatever the length; a fraction only where that is shorter.
- A condition already solved for a letter (c = 2√(−3ab³)/(9a)) keeps that form, and an answer keeps the order of its cases.
- A condition is dropped only beside conditions without roots, functions or divisions, so that a > 0 stays readable beside such a root.
- i is printed before a root (i√3), because √3i could be read as √(3i).
- Result: 2,272 recorded answers with a set, all proven the same, compared at exact values, and unchanged by a second run. 139 of 1,777 texts change so far, and 2 problems over ℂ go from "Tested" to proven, because the prover now knows where a logarithm over ℂ exists.

## Task 2. Tidy cases

**Files:** create `src/core/tidy/cases.rs`; change `src/core/tidy/mod.rs`, `src/service/service.rs` ("Conditions used").

**Produces**
- `tidy::cases::tidy_cases(store, cases, given, domain) -> Res<Vec<Case>>`: own equation into the other conditions and values where that is shorter, impossible cases out, implied conditions out with the longest tried first; repeated until nothing changes.
- `tidy::cases::needed(store, conditions, given, domain) -> Res<Vec<Condition>>` for "Conditions used".

**Steps**
- [x] Tests: the eight "weaker form" problems read as in the spec's §3 (exact text pinned); `one_of_two_equal_conditions_stays`; the order of the input does not change the result (reversed lists give the same text); no recorded list keeps an impossible case the prover can see.
- [x] Build it, measure the work over all recorded lists, set the limit from the largest.
- [x] Mutations: drop each rule's guard in turn; every one must be caught.
- [x] Commit and push.

**What came out differently**
- Every step goes from the longest condition to the shortest, not only the dropping. With the first version, b ≠ 0 disappeared beside b² > 0. The test that turns the order of the conditions around found it.
- b² > 0 is written b ≠ 0, and a condition solved for a letter has its other side as a product where that is shorter: I = g(cv + b²), c = −(a − b)²/4.
- A minus and a common number under a root come out: √(−4(y − 10))/2 is √(10 − y), √(−4a)/2 is √(−a). The checker's comparison learned the same identities by itself.
- Result: all 2,272 recorded answers are proven the same, agree at exact values, hold no case that the prover can rule out, do not depend on the order of the conditions, and stay as they are when tidied again. 193 of 1,777 texts change, and none is lost. The most work one answer took is 12 million, so the limit is 100 million.
- 58 mutations of the rules and of the comparison: all caught, one of them only by the recorded problems. The first round let 19 through. They led to new tests, to two guards that did nothing (removed), and to one rule that now compares all its candidates.

## Task 3. The checker unfolds a problem itself

**Files:** create `src/core/unfold/{mod,conditions,shape,real,intervals,complex,families,differs}.rs` and tests; change `src/core/decide.rs`.

**Produces**
- `unfold::check(store, problem, outcome) -> Res<Verdict>`: `Proven`, `Wrong(reason)` with the values kept by `Ctx::refute`, or `Open(why)`.

**Steps**
- [x] A trial over the 82 "Tested" problems with equations over ℝ first. **Fewer than 45 of the 63 in reach: stop and go back to the owner.** 50 were reached.
- [x] Tests for every line of the tables, at its ends (c = ±1, 0, ±π/2, ±i, Im c = ±π).
- [x] The normal form of repeating answers, against direct lists of members.
- [x] Planted answers for every line: a branch left out, a wrong side condition, k one too early or late, a value added; the review's 18 problems and its wrong answers. None may come back proven, and none of the right ones refused.
- [x] The simple shapes first, in place of the second run.
- [x] Commit and push after ℝ, after intervals, after ℂ. (One commit for all three, see below.)

**What came out differently**
- **Result:** of the 82 recorded answers that were "Tested", 69 are proven now: 67 by the unfolding, 2 by Task 1's comparison. 13 stay, where about 15 were expected: ln(x − 1) + 1/(x − 2) = 3 (four times), three systems, sin z + log z + 2ᶻ = 0, three polynomials of degree 4 and 6 with letters, and two quotients with a letter over ℂ.
- Every problem where the unknown stands inside a function or a root is unfolded, not only the simple shapes: 1,073 recorded answers are proven this way. It runs **after** the existing check, not in its place. Eleven older tests showed why: that check also reads the record of the steps, and an answer whose record had been tampered with came back proven.
- The prover now names roots and functions beside a single letter too (c ≥ 0 and c ≠ √(c²) cannot hold), which √(ax + b) = c needed.
- Two families are compared by a link k → mk + s, found with digits at small k and then proven for every k, instead of a normal form with a common period. The same links decide which k are covered.
- **Over ℂ no branch of a root is chosen.** What is left is a polynomial in x with k in it, and the answer must give it as the product of all (x − root).
- A repeating answer in intervals is compared interval by interval. Two answers that cut the same set differently are left open.
- **Refuting** happens only at exact values with proven bounds: a value of the answer that does not solve the problem, or a solution that no k of the answer reaches. Over ℂ only the first.
- **Three gaps found by the new tests before anything was pushed:** a quotient such as 1/(1 + 1/t) + 2/(t + 1) lost the gap at t = 0 when written as one fraction; 0·ln x = 0 was read as ln x = 0; and the digits were taken so far from k = 0 that one example cost 100 million units of work (now 1.9 million).
- The three parts went into one commit. They share the comparison, and it changed until ℂ was done.

## Task 4. The list, the Guide and the pictures

- [x] Every changed answer read before the list is made. One rule was added for it: a minus goes into a divisor that is a sum (−fu/(f − u) = fu/(u − f)), but not beside a root, so that ± pairs stay pairs.
- [x] The last planted mistakes of Task 3: 34 were tried again and six survived. Four got a test, one guard was idle and is gone, and one mistake is harmless (the comparison of values also refuses a k without a value).
- [x] One list of every changed answer, old beside new, with counts by kind, as a file and a page for the owner (2026-12-24, private page "Tidy answers list"). 180 of 1,777 recorded answers change: 53 are written with i, 47 have shorter values, 29 fewer cases (132 → 74), 26 shorter conditions, and in 25 only the order differs. 22 benchmark grades are proposed as "pass" (18 from "weaker form"). The owner approved it: "approved, do the steady order first, ask me where needed".
- [x] One order for the terms of a sum ("Textbook, pairs match"): `rezanova-display/src/printer/order.rs`, with tests that turn every sum around; 19 planted mistakes, all caught. It changes 329 recorded answers beyond the first list (434 of 1,777 with both). One more rule for values came out of reading them: powers of sums are multiplied out where that is shorter ((2a + 1)² − 4(a² + a + 1) is −3), in the tidying and in the comparison.
- [x] A second list with only these changes, for the owner (private page "Term order list"): 370 different lines, and four more benchmark grades that stay "pass".
- [x] The owner's word on it: "Yes approved" (2026-12-24). Nothing was recorded before it.
- [x] The panel "Conditions used" was missing from both lists: 147 sets of conditions, found when every changed text was compared with the lists. Added to the second page (rows 371 to 517) and shown before anything was recorded. Owner: "Record them too (Recommended)".
- [x] The records (`1ce9af1a`): 1,549 of the 5,695 lines of `responses.tsv` change. Each of the 851 changed texts and 137 changed statuses (all from tested to proven) is on an approved list. 18 benchmark grades go from weaker form to pass (256 of 377 pass, 238 before), 24 benchmark problems hold the approved text, and four pinned proofs go from tested to proven. The recorded work grows by 0.28 %, the memory requested by 16 %. Two lines (L1257 over ℂ) keep V8's own digits, as before.
- [x] The Guide: the articles on cases, on proof and on checks in "Equation", a new section on how an answer is written (`answer/order`), the control list, and examples run on the real engine, one of them still only "Tested".
- [x] Browser tests at desktop width and at 390 px (`e2e/new-equation-tidy.spec.ts`), and the older ones that named an old text.
- [x] The checks on the final code, all passed:
  - 538 library tests of Equation and 10 of the printer; format, and lints for 64-bit digits, 32-bit digits and both WebAssembly builds.
  - Every recorded lane natively with 64-bit and with 32-bit digits, and again in both WebAssembly builds (5,695 responses, and 292 benchmark cases against their grades).
  - All 5,695 responses through the app's own loader and result validator, in both builds.
  - 168 affected unit tests, 126 affected page tests (Notebook's own suites left out), and the browser tests of Equation, the Guide, offline use and the security policy.
  - The static gates: file sizes, licences, Rust policy, dead code, compartments, memory protocol.
  - Again after main was merged in, with its new memory allocator: both WebAssembly builds, the app's loader, and 65 browser tests.
  - Not run here: the full suites, which run in the pull request's CI, and the parked slow runs.

## Task 5. Large answers (second pull request)

Being planned (the first pull request is merged). The owner's decisions are in `decisions.md`: today's limit stays, very long polynomials are folded, and Show never freezes the page.

**Measured with the limit off, on the engine of `ad828ed1`** (values are what the limit counts, 10,000 today; "once" is a simulation):

| Problem | Roots | Polynomials | Values | Once | Bytes | Once |
|---|---|---|---|---|---|---|
| S₆ (degree 64) | 64 | 1 | 17,246 | 1,249 | 337,504 | 17,341 |
| Katsura-5 | 84 | 6 | 21,515 | 1,996 | 395,068 | 28,248 |
| Katsura-6 | 190 | 14 | 77,622 | 4,465 | 1,987,267 | 74,511 |
| Chandrasekhar-5 | 80 | 5 | 11,634 | 1,325 | 321,315 | 23,915 |
| Chandrasekhar-6 | 192 | 6 | 52,336 | 3,005 | 2,254,299 | 66,913 |
| Chandrasekhar-7 | 448 | 7 | 236,654 | 6,845 | 18,682,689 | 218,494 |
| Bacillus | 120 | 10 | 44,893 | 2,874 | 3,129,056 | 141,173 |

- **Katsura-7** stopped at the work limit while its preview was laid out (solved after 11.1 billion units). With the savings below it finishes with 19.5 of 20 billion: 336 roots, 8 polynomials of degree up to 126, 346,088 values, 7,753 once, 240,627 bytes.
- **Where the work goes:** reading the roots back (all roots isolated again, the complex ones too, once per root) and each root's digits found six times. A trial that asks only for the real roots, reads each polynomial once and finds digits and position once gives the same documents and rows for eight problems: Bacillus 11.9 → 3.2 billion units, Katsura-6 2.2 → 0.8, d1 10.6 → 6.8, Chandrasekhar-7 9.2 → 6.4, S₆ 0.43 → 0.40.
- **Drawing by terms:** the longest polynomial (34,060 characters) takes 170 ms whole and 155 ms by terms, with 5 ms for the slowest term (Node).
- **The rows are not bounded today.** The three styles of Chandrasekhar-7 are 97 MB of text, and d1, which is shown today, has 9.8 MB.
- **The page** (Chromium, from delivery to drawn): S₆ 4.4 s, Katsura-5 5.6 s, Katsura-6 20.4 s; with each polynomial written once 0.6 s, 0.8 s, 1.6 s. Chandrasekhar-7 takes 4.3 s that way, and 1.4 s with long polynomials folded.
- **Recorded answers that repeat a polynomial in their text:** 49; 3 with one longer than 40 characters.
- **Also in this task:** `test:affected` must select the tests that use the built engine when a Rust crate changes.

**The work, in four tasks** (Gemini's reply is checked in `review-evaluation-2.md`; the owner approved the design in `tidy2-spec.md`, Part 5, on 2026-12-24):
- [x] **5a. The engine stores and reads each polynomial once.** `result.rs` (the list, a root's number), `result_read.rs` (read once, the strict rules), `factor.rs` (a factor is remembered as irreducible), `presentation` (the run's roots, digits and position once per root), the TypeScript types and validator, the comparison tools. First step built: a run remembers its factors as irreducible, the display borrows the run's roots, digits and position are found once per root, and every recorded text is unchanged. A converter writes every new recorded document out in the old form and compares it with the old one. Tampered lists are refused.
- [x] **5b. The rows.** Names, the closing list, references, terms and degree for folding, both copies, and the message for an answer that is too large. Planted mistakes for each rule.
- [x] **5c. The page.** Rows in steps, the Show chip (Show, Loading, Hide), tapping a name, wrapping. Browser tests with the largest answers at 1280 and 390 pixels that fail on a step above 100 ms.
- [x] **5d. Close.** The list of changed texts for the owner, then the records; the Guide; `test:affected`; all checks **including the golden corpus and every step of `ci-linux`**; the pull request on the owner's word, with the two golden texts. Results: `verification-summary.md`.

**Built so far (2026-12-24), on the real engine:**
- All eight problems show their answers within today's limits: Katsura-7 7,753 values and 240,627 bytes, Chandrasekhar-7 6,845 and 218,494, as the simulation said. Katsura-7 needs 13.6 of 20 billion units and 101 s natively.
- All 5,695 recorded answers replayed: 384 change their stored form, and each equals the old one when it is written out again.
- Two recorded texts change, not three (`L64/complex` and `L612/complex`, each recorded twice). The third repeated polynomial has 39 characters; the first count had included its " = 0". The owner approved the list, with two benchmark entries ("Record all four"), and it is recorded.
- A polynomial longer than 300 characters gets a name also when only one root uses it, because the page needs the name to fold it.
- The page with Chandrasekhar-7 (512 rows, 7 polynomials of up to 34,060 characters): complete after about 2.9 s, longest step of its own work 72 ms. Two longer steps had one cause outside Equation: the notation setting was a new object at every render of the app, so every formula on the page was drawn again. It is one value now.
