<!-- Written by a reader (subagent of the numerics session, claude / claude-opus-5-6 / opus-5.6), 2026-12-24. What the session checked itself: ../gemini-review-check.md. -->
# Do our N1 theorems say enough? Check of the reply's proof claims

Date: 2026-12-24. Scope: important point 3 (second half), Q10, Q13, Q14 and "Better Machinery" item 1 of the reply.

**How to read the evidence.** "Opened" means I read the paper's text myself; page numbers are those of the PDF. "Search only" means I saw a search engine's summary and nothing else. "Machine-checked" means a small Lean or Python file of mine that you can rerun (list at the end). My Lean files use `ℤ` in place of our `BigInt`; they test *statements*, not our Rust.

**Names.** `B` is the largest number of bits of a mantissa and `X` the bound of the exponent (`2^32` and `2^62` in the handoff). `num(m)` is the integer a `BigInt` stands for, `bits(z)` its bit count (0 for zero), `v2(z)` its number of trailing zero bits (z ≠ 0), `val(x) = num(x.mant)·2^x.exp` a rational number.

---

## 1. Verdicts, one row per claim

### Point 3 (second half) and Q14: generic `&mut M`

| Claim of the reply | Verdict | Evidence |
|---|---|---|
| Generic functions with a trait bound and `&mut M` are "a known friction point"; "a top Aeneas extraction/proof pain point" | **Overstated, probably out of date** | Its source does say it: "Generic functions with trait bounds (e.g., F: Field + TwoAdicField) cannot be extracted directly: Aeneas needs concrete monomorphised types" (arXiv 2605.30106v2, p. 11). But the authors of Aeneas write in September 2026: "Aeneas supports common uses of nested borrows, loops (translated to recursive functions), traits (translated to structures), and mutable iterators" (2609.15648, p. 5), and they verified HMAC and HKDF, "illustrating the verification of Rust traits for algorithms parameterized by hash algorithms" (p. 10). Charon's paper lists "support for type and trait polymorphism" (2410.18042v3, p. 6). Our own `Generated/Numerics.lean` already has `Meter` as a structure with three instances. Whether a *generic function* over it goes through is your test. |
| Those functions have "`&mut` backward functions" | **Wrong for our case** | A backward function appears when a function *returns* a mutable borrow (2609.15648, p. 5). Ours returns none: the new meter is an ordinary second result. |
| Aeneas "often needs" concrete types (credited to the blog) | **Blog not opened.** The paper is stronger: "cannot … directly" | See section 5. |
| Fallback: prove the core for a concrete `Budget`, wrap the trait outside | **Weaker than it looks** | It gives up the statement "for any meter", which is what proves "exactly one charge" (section 2.3). |
| Prove digit lemmas once for a width W ∈ {32, 64} | **Right for lemmas about numbers, overstated for programs** | Machine-checked: one file of 101 lines (`WordsW.lean`) replaces our twins `Words64.lean` (95) and `Words32.lean` (96). But `bigint64` and `bigint32` are two translated programs, so each still needs its own program proof. |
| `while` loops become "partial recursive definitions" that need `termination_by` | **Half right** | A measure and an invariant are needed. The form is different: our files use the combinator `loop`, proved with `loop.spec_decr_nat (measure := …) (inv := …)`. |
| Keep loops to `while i < n`; avoid `iter`, `enumerate` | **Out of date** | `mul_basecase_into` uses `for i in 0..n` and `.iter().enumerate()`; both are translated and proved. (`last()`, `pop()` and closures: your own finding, not rechecked.) |
| Pin one set of tool versions; `BitVec` name clashes have happened | **Right; we already pin** | "A name collision (BitVec.toNat_pow) between Aeneas's bit-vector lemmas and Batteries / Mathlib4" (2605.30106v2, p. 11). |

### Q10: gaps in section 6

| Claim | Verdict | Evidence |
|---|---|---|
| Wrong programs can satisfy section 6 | **Right** | Machine-checked in Lean (`wrong_weak`) and by exhaustive test: 10 of 16 planted wrong programs pass section 6, none passes the list in section 3. |
| 1. `fn add(…) { Err(Range) }` satisfies theorem 1 | **Wrong as stated; there is a real hole beside it** | For 1 + 1 the size check passes and there is no edge case, so theorem 1 rejects it. It passes only if "the range check" means whatever the program checks. The real hole: section 6 is silent when the check *fails*, so `add` may then answer `Ok(0)`. |
| 2. `compare`, `floor_log2`, `from_ratio`, `to_ratio` have no statement | **Right** | "The same for every operation" speaks of `value(r)`; these return no such r. |
| 2a. `compare(a,b) = Ok(ord) ⟺ ord = cmp(…)` | **Wrong as written** | False whenever the meter refuses. The same fault is in both `⟺` for `from_ratio`. |
| 2b. `to_ratio(x) = Ok(…) ⟹ …` | **Too weak** | Only one direction: a program that always refuses satisfies it. |
| 3. Untouched meter when the check fails is not stated | **Right, and worse** | Statement 2 says "exactly one charge" for all inputs, which contradicts section 4. Machine-checked: no program satisfies both (`literal_two_contradicts`). |
| 4. Prove cost > 0, so that finite budgets guarantee termination | **Useful, not a hole of this kind; the bigger gap is missed** | It helps only for `Budget`, and only if every round of the caller's loop charges. The real gap: nothing says the cost twin equals the published formula. A twin that always answers 0 passes section 6. |

### Q13, Q5, the audit table and Better Machinery 1

| Claim | Verdict | Evidence |
|---|---|---|
| Q13.1 test the assumed `BigInt` facts at size limits | **Right** | It misses that the assumptions can *contradict each other*: section 2.4. |
| Q13.2 `i64::MIN` would be missed | **Overstated** | Statement 4 covers every `k: i64`, and overflow is a failure in the translation. It is a good test. |
| Q13.3 the edge example `(2^k+1)·2^(2^62−k) − 2^(2^62−k)` | **Right as a test** | The sum is exactly 2^(2^62). |
| Q13.4 check costs against real time | **Right, outside the proofs** | – |
| Q5: "only `add`/`sub`" can answer `Range` after the charge | **Wrong** | `new` can too, on both sides: `new(2, X−1)`, and `new(1, −X−3)`. Whether trailing zeros save the number is known only after counting them. |
| The WebAssembly shift bug "proves" that `MAX_BITS ≤ 2^28` is essential; `bit_len` overflows `u32` | **Wrong for our crate** | `bit_len` returns `u64` (`repr.rs:174`, and in the translation). Other reasons for a smaller limit are not my topic. |
| Seen in passing: `rezanova-bigint::cost::mul` "models sub-quadratic scaling" | **Wrong** | It is `wa.saturating_mul(wb)` (`cost.rs`). |
| BM1: "Mathlib4 already ships `Mathlib.Data.Dyadic`", odd mantissa; reuse it | **Wrong place; a type exists** | In our copy that file is an empty `deprecated_module` (since 2026-10-22). The type is in **Lean core**, `Init/Data/Dyadic/Basic.lean`. See section 6. |
| Source: "Aeneas README" | **Not verified** | Not opened. |

---

## 2. Question 1: can a wrong program satisfy section 6?

Yes. In a small world (`B = 4`, `X = 6`: 177 numbers, all 31,329 pairs) I planted 16 wrong programs.

| Accepted by section 6 (10) | Rejected by section 6 (6) |
|---|---|
| `add` answers 0 when the size check fails | `add` answers `Range` always |
| `add` pays, then answers `Range` when the check fails | `add` forgets to strip zeros |
| `add` answers `Range` for every equal-exponent sum near the edge | `mul` by zero keeps the exponent |
| the cost is always 0, and 0 is charged | `mul` has a wrong sign |
| the cost depends on digit values | `add` charges twice |
| `compare` always says Equal; `compare` reversed for negatives | `add` turns `Memory` into `Work` |
| `floor_log2` always `None`; `floor_log2` off by one | |
| `==` always false | |

The list of section 3 rejects all 16.

### 2.1 Gaps the reply does not name

1. **What happens when the check fails** is not stated (above).
2. **The cost twins are not tied to the table.**
3. **`==` has no theorem.** Statement 3 is about fields, not about the function.
4. **`Valid` must include that the `BigInt` itself is well formed:** small values inline, no zero digit on top. Without it, "one form" is false.
5. **"Same bits and same work counts everywhere" is no theorem,** although it is the main promise. It should be one: the 64-bit and the 32-bit translation give the same numbers and the same charges.
6. **"No panic for any meter" is false.** `charge` returns a `Result` in the translation, so a caller's meter may itself panic or loop. The statement needs "if the meter answers".
7. **`Range` now sits in the meter's own error type.** A meter may answer `Range`, and nobody can tell it from ours. Better: the meter keeps `Stop { Work, Memory }`, and operations return their own error type with `Range` added.
8. **"The edge case above" is not a condition.** An exact one: *no valid number has the value a + b.*

### 2.2 Problems in the design that writing the statements exposed

1. **a + 0.** Zero has exponent 0, so the gap formula of section 4 refuses `1·2^e + 0` once e is about `B` or more, and would charge for the gap. Zero needs its own case.
2. **The size check is stricter than necessary.** `a − a` is refused when a has `B` bits. So "`Range` exactly when the result does not fit" is false; the check itself must be in the statement.
3. **"16 + w(result)" cannot be computed before the work** for `new`, `from_ratio` and `mul_int`: the result's exact size is unknown then. The formula must use a bound from the input sizes.
4. **`compare` with equal exponents** reads all digits for the flat price of 16, by the table.
5. **`to_ratio`** has no size limit in the handoff.

### 2.3 What no statement about the translation can show

- **"Charged first" is invisible.** The translation is a pure function. If the work cannot fail, doing it before or after the charge gives *equal* Lean functions (machine-checked, `order_invisible`). A way out: prove the refusal **for arbitrary big-integer operations, panics included**. Charging first passes; working first fails (`chargeFirst_refuses`, `workFirst_caught`). While those operations are still assumed, the printed list of assumptions shows it: the refusal theorem must rest on no fact about `BigInt` addition or shifting.
- **"Exactly one charge" is provable**, because the meter is arbitrary: use a meter that writes down each charge (`one_charge`).
- **That the charge matches the real work or memory** cannot be stated. calf treats this properly, with a rule that "input/output behavior cannot depend on cost" (POPL 2022, arXiv 2107.04663v2, abstract), but in its own language, not for translated Rust.
- **Running out of real memory** is not modelled. It belongs in `ASSUMPTIONS.md`.
- **The WebAssembly SIMD path** (`nat/lanes.rs`) is never translated: `cfg` removes it. Tests are its only cover.

### 2.4 A trap in the planned assumptions

"`BigInt` addition is exact for all inputs" and "`bit_len`, a `u64`, is exact for all inputs" **contradict each other**: doubling 1 leaves the 64-bit range. From both, Lean proves `False`, and then everything (machine-checked, `exact_add_and_bitlen_clash`). So each assumed fact needs a size condition, for example `bits(a), bits(b) ≤ 2^33`.

`bit_len` itself needs one: it computes `(len − 1)·64 + …` in `u64`, which overflows from 2^58 + 1 digits on, and the translation allows vectors that long. Such a number fits in no memory, but Lean does not know that. (Read from the code, not machine-checked.)

Also prove once that a model satisfies all assumptions together.

---

## 3. The complete list of statements

### 3.1 Definitions

- **Well formed**, for a `BigInt`: stored inline exactly when it fits an `i64`; otherwise no zero digit on top; and at most `2^50` bits, or any limit you prefer. For the inputs of `new` and `from_ratio` this is a hypothesis of the theorem; every number that fits in a real machine's memory meets it.
- **Valid(x):** the `BigInt` is well formed, and either `num(m)` is odd, `bits(m) ≤ B`, `|e| < X`; or `num(m) = 0` and `e = 0`.
- **Fits(q):** some valid x has `val(x) = q`.
- **W(n) = max(1, ⌈n/64⌉).**
- **Paid(Pre, c, Out)** for an operation `op`: for **every** meter type, instance `I` and state `m`, and all valid inputs:
  1. if `Pre` is false: `op = ok (Err Range, m)`. No charge; the meter is untouched;
  2. if `Pre` holds and `I.charge m c = ok (Err s, m')`: `op = ok (Err s, m')`;
  3. if `Pre` holds and `I.charge m c = ok (Ok, m')`: `op = ok (Out, m')`;
  4. if `Pre` holds and `I.charge m c` panics or does not end, so does `op`.

These four cases say everything about refusals, the number of charges, panics and endless loops. "Out is the r with …" always means: `Out = Ok r`, r valid, and the equation holds. By statement 3.2.1 there is only one such r.

### 3.2 Numbers

1. **One form.** For valid x, y: `val(x) = val(y)` exactly when `num(x.mant) = num(y.mant)` and `x.exp = y.exp`; and then the fields are equal as stored.
2. **Nothing is missing.** `Fits(q)` exactly when `q = 0`, or `q = n·2^e` with n odd, `bits(n) ≤ B`, `|e| < X`.
3. **Every way to get a `Dyadic` gives a valid one:** `ZERO` (value 0), `ONE` (value 1), `clone`, `default` if it exists, and each operation below. A script should list all public functions that return a `Dyadic` and demand a theorem for each.
4. **Readers.** `mantissa` and `exponent` return the fields; `signum` is the sign of `val(x)`; `is_zero` is true exactly when `val(x) = 0`. None can panic.

### 3.3 Operations

| Operation | Pre: the check before the charge | Out: after an accepted charge |
|---|---|---|
| **new(m, e)** | `num(m) = 0`, or (`bits(m) ≤ B` and `−X − B < e < X`) | If `Fits(num(m)·2^e)`: the r with `val(r) = num(m)·2^e`. Otherwise **`Err Range`, after the charge**. For `num(m) ≠ 0` this happens exactly when `|e + v2(m)| ≥ X`. `new(0, e) = ZERO` for every e |
| **from_ratio(n, d)**, as designed | `bits(n) ≤ B` and `bits(d) ≤ B` | `Ok None` exactly when d is no `±2^k` (d = 0 included). Otherwise `Ok (Some r)` with `val(r) = n/d`. Never a late `Range` |
| **from_ratio(n, d)**, if 6/3 shall work | the same | `Ok None` exactly when d = 0 or n/d is not of the form `z·2^k`. Otherwise `Ok (Some r)` with `val(r) = n/d` |
| **add(a, b)** | a = 0, or b = 0, or `span(a,b) + 1 ≤ B` | If `Fits(val(a) + val(b))`: the r with `val(r) = val(a) + val(b)`. Otherwise **`Err Range`, after the charge** |
| **sub(a, b)** | the same as `add` | the same with `val(a) − val(b)` |
| **mul(a, b)** | a = 0, or b = 0, or (`bits(a) + bits(b) ≤ B` and `|a.exp + b.exp| < X`) | the r with `val(r) = val(a)·val(b)`. Never a late `Range` |
| **mul_int(a, k)** | a = 0, or k = 0, or (`bits(a) + bits(k) − v2(k) ≤ B` and `a.exp + v2(k) < X`) | the r with `val(r) = val(a)·k`. Never a late `Range` |
| **mul_pow2(a, k)** | a = 0, or `|a.exp + k| < X`, **the sum taken in ℤ, not in `i64`** | the r with `val(r) = val(a)·2^k`. Never a late `Range` |
| **compare(a, b)** | always true | `Less`, `Equal` or `Greater` as `val(a) <, =, > val(b)`. Never `Range` from us |
| **to_ratio(a)** | a = 0, or (`a.exp ≥ 0` and `bits(a) + a.exp ≤ B`), or (`a.exp < 0` and `1 − a.exp ≤ B`) | `(n, d)` with `num(n) = num(a.mant)·2^max(e,0)` and `num(d) = 2^max(−e,0)`. It follows that d > 0, n and d have no common factor, `n/d = val(a)`, and zero gives (0, 1) |

`span(a, b)` for nonzero a, b: with `hi` the one with the larger exponent, `max(bits(hi) + hi.exp − lo.exp, bits(lo))`. With a zero operand: the bits of the other.

**The late refusal of a sum, as a separate theorem:** when `Pre` holds, `Fits` fails exactly when `a.exp = b.exp`, `num(a.mant) + num(b.mant) ≠ 0`, and `a.exp + v2(num(a.mant) + num(b.mant)) ≥ X`. This needs `a.exp > X − B`.

### 3.4 Free functions

- **floor_log2(x):** `None` exactly when `val(x) = 0`; otherwise `Some k` with `2^k ≤ |val(x)| < 2^(k+1)`. (So it is about the absolute value; the name should say so.) No panic.
- **a == b:** answers `true` exactly when `val(a) = val(b)`, otherwise `false`. No panic. If `Hash` or `Ord` is ever added, each needs its theorem too.

### 3.5 Cost functions

For **all** valid inputs, also when `Pre` fails, each twin returns without panic, and no amount is cut off at `u64::MAX`:

| Twin | Work | Words |
|---|---|---|
| add_cost = sub_cost | `16 + 2·W(span)` | `2·W(span)` |
| mul_cost | `16 + W(bits a)·W(bits b)` | `W(bits a) + W(bits b)` |
| compare_cost | `16`; or `16 + 2n` with `n = W(max(bits a, bits b))`, exactly when a, b ≠ 0, the signs agree, `a.exp + bits a = b.exp + bits b`, and `a.exp ≠ b.exp` | `0`, or `n` |
| the others | `16 + W(s)`; **you must choose s from input sizes.** My proposal: new `bits(m)`; mul_int `bits(a) + bits(k)`; mul_pow2 `bits(a)`; from_ratio `bits(n) + bits(d)`; to_ratio the sum of both result sizes | `W(s)` |

Consequences worth stating: work ≥ 16; add_cost and mul_cost are symmetric; a `Budget` of w units allows at most w/16 operations; a cost depends only on zero-ness, sign, `bits` and `exp`.

### 3.6 Statements about the whole

1. **Same everywhere.** If the inputs of the 64-bit and the 32-bit translation stand for the same numbers, both give the same numbers, the same refusals and the same charges. It follows from 3.3 to 3.5 if both are proved against the *same* definitions of `Pre`, `Out` and cost.
2. **The list decides everything:** two programs that satisfy it agree on every valid input and every meter that answers. My model of this for `add` is `strong_unique`, 14 lines.
3. **The list can be met:** `ref_strong`.

**Shortest way to state it.** Write one small reference function per operation (check, charge, answer) and prove "program = reference". That covers 3.3 in one line per operation. The SymCrypt report uses the case style: its theorem for `decapsulate` lists each error with its reason and ends with `| _ => False` (2609.15648, Appendix C).

---

## 4. Question 2: finding specifications that are too weak

| Method | Source | For us |
|---|---|---|
| **Prove that the statement allows one result.** "a specification is weak if it accepts two distinct programs that disagree on some input, and strong if it determines a unique behavior for every admissible input" | DafnyCert, 2611.15548v1, p. 3 (preprint, opened). The same idea: SpecAgent, 2610.05132v2, p. 9 (preprint, opened); VeriEquivBench, ICLR 2026, 2510.06296 (opened in part) | **Do now.** One theorem per operation |
| **Plant wrong programs and see whether the proof still passes** | IronSpec, OSDI 2024 (search only: ten specification bugs in six systems); MutDafny, 2511.15403v2, p. 1 (preprint, opened): five weak specifications in 794 programs | **Do now**, against the *statements*, not only the tests |
| **An executable reference, compared with the program on random inputs** | Cedar, FSE Companion 2024, 2407.01688, p. 2 (opened): four bugs found by proving, 21 by random comparison and property tests | **Do now.** Let the Lean reference produce the golden files, beside Python |
| **Test the statement itself with random inputs in Lean** | LeetProof, 2604.16584v1, pp. 2, 4 (preprint, opened): defects in about 10 % of two published benchmark suites | Cheap; Mathlib brings the tool |
| **Exclude empty statements:** show that valid inputs exist and that the assumptions have a model | DafnyCert's check with `assert false` (opened) | **Do now**, because of section 2.4 |

Two warnings. Labels given by people are unreliable: of the single-method VeriEquivBench specifications labelled strong, "70.2% … are certified weak" (DafnyCert, p. 1). And one result per input is not the *right* result: a wrong definition of `val` would pass. So `val` must stay short enough to read.

---

## 5. Questions 3 and 4: what is proved about Aeneas, and the citations

**Aeneas 2022** (ICFP, 2206.07185, opened). It gives rules and a tool; it proves no correctness theorem for the translation. "The implementation is, naturally, trusted" (p. 32). Excluded: `unsafe` and interior mutability (p. 3); then also loops, nested borrows in signatures, type declarations with borrows, and "instantiating a polymorphic function with a type argument that contains a borrow" (p. 19). Traits were future work, which "should mostly be a matter of engineering" (p. 38).

**Soundness paper 2024** (Ho, Fromherz, Protzenko, 2404.02680, opened). It proves, on paper, that Aeneas's model of borrows agrees with a model with heap and addresses, and that its symbolic execution is a correct borrow checker, for programs whose functions all borrow-check. It adds loops. **It does not prove the translation:** "We leave a discussion of the correctness of the Aeneas functional translation to future work" (p. 3).

**New in November 2026** (Pak et al., "Partial Borrows in Rust", 2611.20576v1, preprint, opened). They repeated the soundness proof in Rocq, starting from Ho's thesis, and "uncovered many gaps" (p. 6). Of the central general statement they write: "The statement does not hold" (p. 8). They add that their example "does not make the borrow checker of Aeneas unsound; it leaves its soundness unproven" (p. 9), change a rule, and prove the repaired version. Their version "leaves out loops, boxes, copies and two-phase borrows" (p. 11), traits as well, and does not treat the translation to pure functions.

**For `ASSUMPTIONS.md`:** "neither is proved" is right. Add that no published proof covers the translation, and that the only machine-checked part leaves out loops and traits. The Aeneas authors trust the same things (2609.15648, p. 3).

**Traits, `&mut`, loops today:** see section 1. A caution from 2022: do not make M itself a type that contains a borrow (`M = &mut Budget`). Whether today's version accepts it I did not check.

**The local version** has moved on from the papers: `Result` is now an interaction tree with one effect, `fail` (`Aeneas/Std/Primitives.lean`), and `usize` is 32 *or* 64 bits, unknown to the proof. So a proof about `usize` must hold for both.

**The citations.**
- **arXiv 2605.30106 version 2 exists:** "A Rust-to-Lean Verification Pipeline with AI Provers: An Experience Report" (Klaus, Conejero, Tolmach; version 2 of 2 July 2026; preprint). It supports the claim, in stronger words, for the versions its authors used (Lean 4.28.0 for Aeneas). It reports no experiment with `&mut` generics.
- **The blog post exists** in search results, "From Rust Source Code to Mathematical Proof …". The site is blocked here. Two search summaries report the same sentence as the paper. **I could not check the wording or the date.** It is by the same company as the paper, so it is not a second, independent source.

---

## 6. Questions 5 and 6

### Machine-checked big numbers

I could open few of the classic papers, so this part is thin.

| Work | Digit sizes, shifts, normal forms | Cost | Opened? |
|---|---|---|---|
| SymCrypt with Aeneas, 2609.15648 (2026) | Several targets are translated together: Charon runs the compiler once per target and merges the results, "turning static branches into dynamic branches" (p. 7). FrodoKEM proofs are "parametrically in their width" (p. 10) | 16,680 lines of Rust, 237,160 of Lean; "a few dollars per line of Rust code" (p. 11) | yes |
| s2n-bignum, 2505.14348 | Machine code, one program at a time | 615 routines, "860k lines of proofs" (p. 8) | yes |
| Krebbers & Spitters, LMCS 2013, 1106.3448 | Dyadics as a pair (mantissa, exponent), **no normal form**; written for any integer type (p. 18). Equality is then a relation, not equality of fields | not stated | yes |
| FloatLib, 2609.19352v2 (2026) | Dyadic pairs in ℤ², no odd rule (p. 11); theorems hold for any binary format | not found | yes |
| WhyMP, ISSAC 2020 | – | "about four person-years" (abstract, opened) | abstract only |
| Fiat-Crypto 2019; HACL×N 2020; Myreen & Curello 2013 | By search summaries: general proof, then specialised; code shared between 32 and 64 bits; word length as a type variable | – | no |

**Expectation, not a finding:** share the mathematics (`WordsW.lean` shows it works) and keep two short program proofs. Merging the two translations may fail for us, because our digit *type* differs between targets, and the paper describes merging functions, not types.

### The dyadic type

**What exists locally:** `Init/Data/Dyadic/Basic.lean` in Lean core (Lean FRO, 2025):

```lean
inductive Dyadic where
  | zero
  | ofOdd (n : Int) (k : Int) (hn : n % 2 = 1)   -- stands for n * 2^(-k)
```

**The sign of the exponent is opposite to ours.** Core proves `toRat_inj` (one form), `toRat_add`, `toRat_mul` and the order. `Mathlib/Data/Dyadic/Basic.lean` adds the ring and order instances.

| | State values in ℚ, prove uniqueness ourselves | State values in `Dyadic` |
|---|---|---|
| Lines for "one form" (measured) | 31, definitions included | about 10 |
| Logical assumptions | Lean's three standard axioms | the same three |
| What a reader must trust in the *statement* | ℚ and powers of 2 | in addition the type, `toRat` and the opposite sign |
| Depends on | stable parts of Mathlib | a young type; Mathlib moved its own additions in October 2026 |

**Recommendation:** state everything in ℚ and prove uniqueness ourselves. Lean's type may be used *inside* a proof, never in a statement. Neither route ships anything in the product. The reply's saving is about 20 lines.

---

## 7. Question 7: further ideas

**Peer-reviewed**
- calf (POPL 2022, opened): results must not depend on cost. For us a cheap corollary: any two meters that accept give the same result.
- An executable Lean model as the test oracle (Cedar, FSE Companion 2024, opened).

**Preprints**
- A certificate that each statement is strong (DafnyCert, 2026).
- Translating Rust unit tests and running them in Lean and in Rust, to test Aeneas's model of the standard library (2609.15648, p. 6).
- One translation for several targets (2609.15648, p. 7). Our Aeneas version has the matching `get_target`.
- `#decompose`, which cuts a long translated function into proved pieces (2609.15648, pp. 5–6).

**My own expectation**
- "Program = reference function" as the only main theorem per operation.
- The refusal theorem for arbitrary big-integer operations (section 2.3).
- A checked model for `ASSUMPTIONS.md` (section 2.4).
- Making `charge` a visible effect of `Result`, now an interaction tree, so that order could be stated directly. This changes the tool's library, so: later, if ever.

---

## 8. Papers I could not open

| Work | What I wanted to check |
|---|---|
| Runtime Verification, "From Rust Source Code to Mathematical Proof: How We Verify Cryptographic and Safety-Critical Rust", blog, said to be May 2026. runtimeverification.com/blog/from-rust-source-code-to-mathematical-proof | The exact sentence on trait bounds, the date, the Aeneas version |
| S. Ho, "Formal Verification of Rust Programs by Functional Translation", PhD thesis, Université PSL, 2024. theses.hal.science/tel-05004605 | Whether it says more about the translation's correctness and about traits |
| G. Melquiond, R. Rieu-Helft, "WhyMP, a Formally Verified Arbitrary-Precision Integer Library", ISSAC 2020, 352–359, doi 10.1145/3373207.3404029. inria.hal.science/hal-02566654 | Digit sizes, shifts, normal form, lines of proof |
| R. Rieu-Helft, "Development and verification of arbitrary-precision integer arithmetic libraries", PhD thesis, 2020. theses.hal.science/tel-03032942 | The same, and which specifications changed during the work |
| R. Rieu-Helft, "A Why3 proof of GMP algorithms", J. Formalized Reasoning, 2019, doi 10.6092/issn.1972-5787/9730 | Statements for shifts and comparison |
| A. Erbsen, J. Philipoom, J. Gross, R. Sloan, A. Chlipala, "Simple High-Level Code for Cryptographic Arithmetic – With Proofs, Without Compromises", IEEE S&P 2019. dspace.mit.edu/handle/1721.1/130000 | One proof for all digit sizes? Lines of proof |
| M. Polubelova et al., "HACL×N: Verified Generic SIMD Crypto (for all your favourite platforms)", ACM CCS 2020. eprint.iacr.org/2020/572 | How 32- and 64-bit big numbers share one proof |
| M. Myreen, G. Curello, "A Verified Bignum Implementation in x86-64 Machine Code", CPP 2013. cl.cam.ac.uk/~mom22/cpp13.pdf | The word length as a variable; effort |
| S. Boldo, G. Melquiond, "Flocq: A Unified Library for Proving Floating-Point Algorithms in Coq". inria.hal.science/inria-00534854 | Uniqueness of the normal form |
| G. Melquiond, "Floating-point arithmetic in the Coq system", Information and Computation, 2012, doi 10.1016/j.ic.2011.09.005. inria.hal.science/hal-00797913 (ScienceDirect refused) | Normal form or not; cost of the proofs |
| E. Goldweber, W. Yu, S. A. Vakil Ghahani, M. Kapritsos, "IronSpec: Increasing the Reliability of Formal Specifications", OSDI 2024, 875–891. usenix.org/conference/osdi24/presentation/goldweber | The kinds of specification bugs; the method of "spec-testing proofs" |
| P. Fonseca, K. Zhang, X. Wang, A. Krishnamurthy, "An Empirical Study on the Correctness of Formally Verified Distributed Systems", EuroSys 2017, 328–343, doi 10.1145/3064176.3064183 | How many of the 16 bugs were in specifications |

## 9. What I did not do

- I did not test the generic `&mut M` question with the tool; you do that.
- No theorem was proved about our Rust `Dyadic`; it does not exist yet. The Lean files use a model with ℤ.
- Isabelle libraries: I opened no paper on them.
- I ran searches, not a complete survey: "no published proof of the translation" means I found none.

## 10. Files to rerun

In `<trials>/lit/proof/`: `lean/SpecStrength.lean` (wrong program, uniqueness, order, clash of assumptions), `lean/OneForm.lean` (both routes to "one form"), `lean/WordsW.lean` (one file for both digit sizes), `spec-test/spec_test.py` (planted wrong programs). For Lean: `. lean/env.sh`, then `$LEAN <file>` in `lean/`. For Python: `python3 -I spec_test.py`. All four ran without errors. The papers are in `arxiv/`.
