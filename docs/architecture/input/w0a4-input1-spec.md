# W0A-4 INPUT1 — The Input Language in Rust

Date: 2026-12-03. **Parts 4a and 4b-1 built; parts 4b-2 and 4c planned.**

This gate builds the [math input language specification](math-input-language-spec.md) in Rust as `rezanova-input`, compiled to WebAssembly, together with the reserved parts of the [units and dimensions specification](units-dimensions-spec.md) (§3, §5, §7, §13 and §16). It is part of the [Phase 2 roadmap](../equation/equation-phase2-roadmap.md)'s Wave 0, on the critical path W0A-4 → W0B-2 → W0C-1.

## 1. Decisions

**For this gate** (user, 2026-12-03):
- **INPUT1 proves the reading only.** For every §12 case it shows the tree, the bound symbols and their origins, the chips and notes, the diagnostics with fixes, and the LaTeX round trip.
  - Editor behaviour (§12 group 7) goes to W0A-5 MATHLIVE1 and W0B-1 WIRING1.
  - Solved answers (much of group 8) go to W0C and later.
  - Each such case is listed with the gate that owns it (§9).
- **Three parts, one pull request each:**
  - **4a** (this part): the lexer, the lossless surface tree, the round trip, and the reserved unit and uncertainty tokens and record formats;
  - **4b**: the binder, in two pull requests (user decision, 2026-12-03): **4b-1**, the binding core (§11), and **4b-2**, the inference of §7, superscripts on function heads (§8), angles (§15) and the rest of the checker catalogue;
  - **4c**: the contract, the WebAssembly build and the corpus comparison.
- **Seam 1 is a structural comparison** with today's Compute Engine reading on the 1,540-row parity corpus (4c):
  - both readings are lowered to one canonical exact form;
  - every difference must be explained by a named rule of the specification;
  - no unexplained difference may remain.

**Nesting depth** (user decision, 2026-12-03, after the measurements in §8):
- **Bounded now at 32 levels** (`MAX_DEPTH`): deeper input is the typed error `too-deep`, never a stack overflow.
  - A level is one thing inside another: a bracket, a fraction's top or bottom, a root, a script's contents, a Σ or ∫ body, a sign or `!` stacked on another. Terms side by side and the number of rows never count.
  - Without a bound the reader crashed, and in WebAssembly the crash left the module unusable for every later row until it was reloaded.
  - Hand-written formulas from every field tried use 2–7 levels; 32 is also the limit Calculus's limit route already uses.
- **Option B, at Phase 2's close-out:** after every other wave lands, the bound rises to **256 levels** and every WebAssembly module gets an **8 MiB stack**, tested once then rather than in every gate. 256 covers machine-shaped input pasted from code or a CAS: Horner polynomials to degree 255, continued fractions and nested commutators to 256 terms.
- **Until then** (so the raise is a constant and one test round, not a rewrite): every crate that walks a user's tree (the binder, the solver, the Graphing and Integration kernels) keeps its stack use per level small, and writes its depth tests against `MAX_DEPTH`, never a literal.

**Taken while building 4a** (for the user to confirm): **a unit token's display is kept verbatim**, not read as mathematics. The token's id is what it means, and a display such as °C (`{}^{\circ}\mathrm{C}`) is not an expression on its own.

## 2. Layout

| Path | Contents |
| --- | --- |
| `crates/rezanova-input/src/lex.rs` | LaTeX tokens with byte spans, read on demand; TeX's argument rules |
| `crates/rezanova-input/src/tree.rs` | the surface tree |
| `crates/rezanova-input/src/math.rs` | the math-row reader: precedence climbing, juxtaposition, postfix operators and scripts, the nesting bound |
| `crates/rezanova-input/src/atoms.rs` | what can start a term: symbols, numbers, brackets, fractions, roots, accents, text, markers, big operators |
| `crates/rezanova-input/src/print.rs` | the tree back to canonical LaTeX |
| `crates/rezanova-input/src/sexp.rs` | a compact text form of the tree for tests and reports |
| `crates/rezanova-input/src/tokens.rs` | in-token markers: meanings, units, uncertainty |
| `crates/rezanova-input/src/decl.rs` | declaration rows: structure, canonical text, round trip |
| `crates/rezanova-input/src/units.rs` | the unit-record and kind-table formats; the exact rational over `rezanova-bigint` |
| `crates/rezanova-input/src/error.rs` | typed errors with byte spans |
| `crates/rezanova-input/src/bind/` | the binder (part 4b-1, §11) |
| `crates/rezanova-input/tests/` | the §12 trees, declarations, binding, the corpus, sweeps, source ranges |

The crate is `no_std` with `alloc`, forbids `unsafe`, and depends only on `rezanova-bigint`.

## 3. The surface tree

It keeps what was written, not what it means. Nothing is reordered, evaluated or simplified.

| Node | Written as |
| --- | --- |
| number | digits with an optional fraction, as written (`0.500` keeps its zeros) |
| symbol | a letter, Greek letter, other symbol (∞, ∂, ∇, ℏ, ℓ, ∅) or styled word, with style (italic, upright, bold, blackboard, calligraphic, sans, operator), primes, pre-subscript and pre-superscript, subscript (comma-separated parts are a `,` chain), superscript, and a meaning stored in the token |
| inline name, text, placeholder | `@mass`, `\text{…}` verbatim, `\placeholder{}` |
| unit token | `\htmlData{unit=<id>}{<display>}` |
| lone sign, bound | a script holding only `+`, `-`, `\pm`, `\mp` or `*` (`0^{+}`, `x^{*}`), or a relation with no left side (`\mathbb{R}_{>0}`, `\mathbb{N}_{\ge 1}`) |
| D°M′S″ | degrees, arcminutes and arcseconds after numbers, as one number |
| group | brackets with both delimiters (`[0, 1)` is kept), and whether `\left`/`\right` was used; `( ) [ ] \{ \} | | ‖ ‖ ⟨ ⟩`, `\left.`, plain TeX braces |
| structures | fraction, binomial, root with its index, accent, scripts on a base that is not a symbol |
| operators | prefix (−, +, ±, ∓, ¬), postfix (`!`, `°` on anything but a number, `\%`), a quantifier with its variable part and statement, a big operator (Σ, ∏, ∫, ∬, ∭, ∮, lim) with its limits and body |
| juxtaposition | adjacent terms in order, for the binder to read as a product, an application, a name or a differential |
| chain | binary operators of one precedence level with their operands in order; relations stay chained (`0 < a < b`) |

"Lossless" covers the mathematics and glyph style. It does not cover spacing (`\,`, `\quad`), display sizes (`\dfrac`, `\big`) or synonyms (`\leq`, `\le`), which have one canonical spelling.

## 4. Reading

**Precedence, lowest first:**
1. `;`
2. `\mid` and `:`
3. `,`
4. `\iff`, then `\implies`, then `\lor`, then `\land`
5. `\lnot` and the quantifiers (a quantifier's statement runs as far right as the logic levels allow)
6. relation chains: `= \ne < \le > \ge \in \notin \subset \subseteq \supset \supseteq \to \mapsto \approx \equiv \sim`
7. `\cup`, `\cap`, `\setminus`
8. `+`, `-`, `\pm`, `\mp`, and the uncertainty token
9. `\cdot`, `\times`, `/`, `\div`, `*`, `\circ`
10. prefix signs
11. juxtaposition
12. postfix operators and scripts

**Rules:**
- **TeX's argument rules:** an argument is a braced group, a command, or one character, so `\frac12` is ½ and `x^23` is x²·3. A command name is a backslash and letters, so `\quadx` is one unknown command, as in TeX.
- **Big operators:** a big operator's body runs to the next additive operator at its level: `\int x\,dx + x` is (∫ x dx) + x.
- **Bars:** a bare `|` opens a group where a term must start, and closes the innermost open bar group elsewhere; every other bracket starts afresh inside. `||x|-1|` and `|f(|x|)|` read as written; an odd number of bars is an error.
- **Primes:** primes are `'` or `^{\prime}` (and `\doubleprime`); primes then a superscript (`y'^2`) are allowed, a superscript then primes is a double script, as in TeX. After a number, ′ and ″ are arcminutes and arcseconds (§15).
- **Degrees:** `^{\circ}` (or `\degree`) on a number is degrees; on anything else (a letter, a bracket, `x^{2}`) it is the postfix °, kept for the binder's checks (x²° is an error with two fixes, binder-level).
- **D°M′S″:** degrees, arcminutes and arcseconds written next to each other in that order are one number, so −30°15′ negates the whole angle.
- **Pre-scripts:** `{}_2F_1` and `{}_a^{C}D_t^{\alpha}` attach to the symbol after them.
- **Skipped:** an empty `{}` with no scripts after it, `~`, spacing commands and display directives; nothing else is skipped.
- **Errors:** anything else unknown is a typed error naming the construct, with its byte range (§8).

**Synonyms read as one:** `\exponentialE` is `\mathrm{e}`; `\imaginaryI` is upright i; `\R` is `\mathbb{R}`; `\operatorname{sin}` is `\sin`.

**Canonical LaTeX** uses MathLive's forms: `\le`, `\ne`, `\left(`, `^{\prime}`, `^{\circ}`, `\mathrm{e}`. Two choices:
- unsized bars print as `\lvert … \rvert`, which cannot be misread whatever surrounds them;
- `\,` separates adjacent numbers, and an inline name from a following letter.

For every tree the reader produces, reading the printed LaTeX gives the same tree, and printing is idempotent.

## 5. In-token markers (reserved formats)

| Marker | Data | Body | Meaning |
| --- | --- | --- | --- |
| meaning | `sym=<id>` | one symbol | the symbol's meaning for this occurrence: `\htmlData{sym=elementary-charge}{e}` |
| unit | `unit=<id>` | the unit's display, verbatim | a unit from the registry: `\htmlData{unit=km}{\mathrm{km}}` |
| uncertainty | `unc=std`, `unc=exp,k=<k>` or `unc=bnd` | `\pm` | a standard uncertainty, an expanded one with its coverage factor, or bounds (units spec §16) |

**Rules:**
- Ids are ASCII letters, digits, `-`, `_` and `.`; a coverage factor is a positive exact decimal.
- A plain `\pm` keeps its mathematical meaning; only the token is an uncertainty.
- The uncertainty token is an additive operator, so `150 km ±ᵤ 1 km` and `(150 ±ᵤ 1) km` read as written. The bare `150 ±ᵤ 1 km` also reads, as 150 ±ᵤ (1 km), so the binder can give its one-click fix.
- MathLive 0.108.3 keeps `\htmlData{…}{…}` intact. Whether its editing respects the markers is W0A-5's check.
- **Not reserved here:** asymmetric bounds written with scripts (12.3^{+0.2}_{-0.1}) read as ordinary scripts until the uncertainty wave gives them a marker; siunitx paste (`\qty{12.3(1)}{m}`) is an editor conversion (W0B-1).

## 6. Declaration rows

A row is a keyword, a MathLive field, and for `var` and `param` an optional `where` field. Its canonical text is `keyword field[ where field]`: `param a, b > 0 where a < b`.

| Keyword | Field |
| --- | --- |
| `let` | `c = 3`, `V(x, y) = x^2 + y^2` |
| `var`, `param` | `a, b > 0`, `x, y \in \mathbb{R}`, `m [kg] > 0` |
| `function`, `field` | `y(t)`, `u(x, t): \mathbb{R}^2 \to \mathbb{R}` (a field always has its signature) |
| `sequence` | `F(n)`, `F(n \in \mathbb{N}_0): \to \mathbb{R}` |
| `index` | `n, k \in \mathbb{Z}` |
| `matrix` | `A \in \mathbb{R}^{2 \times 2}` |

**Rules:**
- **Names:** a name is adjacent symbols read as one name (`mass`, `\Delta t`); only the last may carry primes and a subscript (`x'`, `v_{\mathrm{max}}`).
- **Guards:** guards (`> 0`, `\ge 0`, `\ne 1`, `\in \mathbb{Z}`) follow the last name and apply to every name. Their constants are kept as typed (`param a > 1/2`).
- **Sets:** sets are ℝ, ℂ, ℚ, ℤ, ℕ₀ and ℕ≥1 (`\mathbb{N}_0`, `\mathbb{N}_{\ge 1}`; ℕ₁ reads as ℕ≥1), with an optional power. A bare ℕ is the typed error `bare-naturals`, never stored.
- **Annotations** (units spec §3) are reserved and kept uninterpreted:
  - bare brackets hold a unit expression;
  - `[\text{dim: …}]` and `[\text{kind: …}]` hold a dimension or a kind;
  - an annotation follows the last name and applies to every name.
- **`where`** holds relations only, comma-separated.

**Left to the binder (4b):** a declaration whose meaning is wrong still reads here, and the binder rejects it:
- `param mass, m, a, s` (a collision);
- `param a, b < c` (a relation between names in a header);
- `let f(x) = f(x − 1) + 1` (a recursive `let`);
- `param k` with `var k` (a conflict between rows).

## 7. Unit records and kinds (reserved formats)

**The unit record** (units spec §5), one per unit:

| Field | Contents |
| --- | --- |
| id and symbol | as stored in unit tokens, and the display LaTeX |
| aliases | input aliases for completion (l for L) |
| dimension | rational exponents over length, mass, time, electric current, temperature, amount and luminous intensity |
| factor | exact rational; exact with a power of π; or measured, with its standard uncertainty and its source stamp |
| scale | linear; an affine point with its offset (SI value = factor × (value + offset); °C: 5463/20); a logarithmic level with its reference, power or field, and step; or a logarithmic gain with its step (dB, B, Np) |
| prefix policy | all 24 SI prefixes, none, or the binary IEC prefixes |
| system | SI, accepted, US customary, imperial, CGS mechanical, or data |

**Checks on a record:** ids and aliases are valid; factors are positive; a measured factor has a source; points and logarithmic units take no prefixes; a level's reference is positive.

**Numbers:** exact rationals over `BigInt`, read exactly from decimals with exponents (1.602176634e-19).

**The kind table** (units spec §7, with §3's temperature difference):
- energy, with its children work and heat;
- torque;
- active, apparent and reactive power;
- frequency, angular velocity and activity;
- absorbed dose, dose equivalent and specific energy;
- plane angle, solid angle, information and pure number (dimension 1);
- temperature difference.

Each kind has its parent, dimension and coherent units.

**Content:** the units wave fills in the registry. 4a's tests use sample records that exercise every field; the one measured sample is a labelled placeholder, not a constant.

## 8. Evidence

**The parity corpus** (`tools/equation-parity/corpus.json`, 1,540 rows):
- 1,486 rows read, and every one survives the round trip.
- 54 give typed errors, all pinned by class, so any change in what the reader accepts is visible:
  - 36 `expected-operand`: rows typed only partly (`x=`, `=b`, `\Delta=`), placeholders in outputs (`\sin(\cdot)`), ASCII relations that are not LaTeX (`<=`, `=<`, `~=`), `e^(3)` (a superscript `(`), and seven unbalanced bars;
  - 13 `unknown-command`: `\substack{…` fragments, `\mathtip{\error…}`, `\\`, and words TeX reads as one command (`\quadx`, `\imaginaryIx`);
  - 2 `missing-argument` (`\sqrt[3]` alone), 2 `unexpected` (prose such as "Factor z-a=0 has multiplicity 3."), 1 `unclosed`.
- Rows that Compute Engine reads but this reader rejects are listed for 4c's comparison.
- Nesting in the corpus never passes 7 levels.

**§12 cases** (`tests/acceptance.rs`, `tests/declarations.rs`): every math input of groups 1 to 6 and 8, and the declaration rows, give the expected tree and round trip. So do unit and uncertainty inputs drawn from the units spec's §3, §14 and §16.

**Sweeps** (fixed xorshift seeds, our own generator):
- 20,000 token-soup rows read or give a typed error with a valid span, never panic, and whatever reads round-trips;
- 6,000 rows from a small grammar all read and round-trip;
- 15,000 random declaration rows never panic, and whatever reads round-trips.

**Nesting:** each of eight kinds of nesting (brackets, sized brackets, fractions, signs, superscripts, factorials, negations, sums):
- reads, prints, reads again and drops at 32 levels on a 1 MiB stack, unoptimised;
- gives `too-deep` at 33.

Measured before the bound, on 1 MiB:
- with one recursive call per precedence level: about 130 nested brackets optimised and 25 unoptimised;
- with precedence climbing: 365 and 56, and 217 and 35 nested fractions.

**In WebAssembly** (a probe module outside the repository, Node 24; reading and printing):
- Without the bound, on the default 1 MiB stack: 411 nested fractions, 414 sized brackets and 703 superscripts read; one more failed in under 2 ms with `RuntimeError: memory access out of bounds`. After that failure every later row on the same module failed too, even `x+1=2`, because the module's stack pointer stays where the failure left it.
- With the bound: a 5,000-deep row gives `too-deep` and the next rows read. A typical row takes 0.007–0.016 ms, a 34 KB row with 4,000 terms 2.2 ms, and 32 nested fractions 0.04 ms.
- With an 8 MiB stack and no bound: 882 nested fractions, 835 sized brackets and 1,182 superscripts; at 1,000 fractions the engine's own call stack ran out (`RangeError: Maximum call stack size exceeded`). That ceiling belongs to the engine and differs between browsers and between a page and a worker, so the close-out measures it in Node and Chromium, page and worker.

**Levels used by real formulas** (the reader's own count): the Einstein field equations 2; the normal distribution, Schrödinger, Planck's law, Black–Scholes d₁, Cardano, the Lorentz factor, the Feynman propagator, the oscillator eigenstate, the hydrogen orbital and Fermi–Dirac 4; the Gumbel CDF, a PID loop and a power tower of 6 5; the path integral and Ramanujan's radical to 6 levels 6; the Rogers–Ramanujan continued fraction to 5 levels 7. Generated forms grow with their size: a Horner polynomial of degree n uses n + 1, a continued fraction or nested commutator of n terms uses n. Of 4,453 LaTeX strings in the repository's tests, none nests deeper than 7; Calculus's 40 nested `sin(` exists to test its own refusal.

**Mutation checks** (each alone, then reverted; tests failing):

| Mutation | Failing tests |
| --- | --- |
| `+` bound like `·` | 2 |
| a dropped prime | 7 |
| comma-separated subscript parts merged when printed | 6 |
| D°M′S″ not merged | 2 |
| a bar never opening where a term must start | 2 |
| the uncertainty token read as a plain ± | 2 |
| annotations dropped | 2 |
| decimals losing their fraction | 5 |
| adjacent numbers not separated when printed | 2 |
| no nesting bound | 1 |

**Gates:**
- `npm run test:rust-core`: policy, formatting, clippy for 64-bit, 32-bit, wasm32 and wasm32 SIMD, and tests with both digit sizes; the existing WebAssembly checks still pass.
- `test:file-sizes`, `test:ci-gate-alignment` and the memory validator.

## 9. Where the rest of §12 is checked

| §12 | Part 4a (here) | Owner of the rest |
| --- | --- | --- |
| 1. the measured table | trees and round trips, typed and template-inserted | 4b-1 ✅: symbols, origins, chips and switches; 4b-2: sequences, derivatives, differentials |
| 2. shadowing | trees; declarations read | 4b-1 ✅: products, Bessel J₀ from the template, the collision error; 4b-2: mass·x″(t)'s derivative |
| 3. scope | trees; declarations read | 4b-1 ✅: order independence, the local index, the recursive-`let` and conflict errors |
| 4. superscripts and inference | trees | 4b-2: parameter slot, derivative, the f²(x) question, the switch, sequences |
| 5. Phase 3 forms | trees; `matrix` reads | 4b-2: the comma fix and the convention question; typed refusals: W0C (the workspace's capability check) |
| 6. `where` | trees; declarations read | 4b-1 ✅: the lowering and the relation-between-names hint |
| 7. editor | — | W0A-5 MATHLIVE1 and W0B-1 WIRING1 |
| 8. meanings and angles | trees, markers in tokens | 4b-1 ✅: the defaults e, i, π and log with their chips and switches; 4b-2: the two-meanings hint, the degree checker rules; W0C and later: the solved answers |

## 10. Parts 4b-2 and 4c (outline; each planned in its own round)

**4b-2, the rest of the binder:**
- **§7 inference:** primes as derivatives (with the independent-variable chip; x′ switchable to a name), sequences from operations in subscripts or Σ indices, partial derivatives, italic dy/dx, differential forms, d/dx as a unary prefix;
- **§8 superscripts on function heads:** primes before application, f^{(k)} and parameter slots, sin², sin⁻¹ with its chip, f²(x) asks; Δt's chip;
- **§15 angles:** ° multiplies by π/180, trigonometric arguments in radians, the degree rules;
- **the rest of the checker catalogue** (page features plan, groups 1–5 and 7), each rule with its fix;
- **§12** groups 4, 5 and 8 at reading level; every `read-in-4b-2` diagnostic of 4b-1 is replaced by a reading or a rule.

**4c, contract and comparison:**
- the bound-problem contract (versioned JSON);
- a WebAssembly boundary crate (`rezanova-input-wasm`, listed with the other boundary crates);
- a Node harness;
- both readings lowered to the canonical exact form, and the corpus comparison report with every difference explained by a named rule;
- the remaining §12 cases tagged with their owning gates.

## 11. Part 4b-1: the binding core

**Decisions** (user, 2026-12-03):
- **Unknowns:** Equation keeps today's automatic pick for undeclared names (`src/lib/new-equation/parse.ts`: x, y, z, t, then alphabetical; as many as there are equation rows). The binder reports the declared targets and the free names with their origins; it picks nothing.
- **Fixes and switches** are edits at byte ranges of the user's own LaTeX, plus rows to add or remove, so text a fix does not touch stays exactly as written.
- **The meaning registry** is the spec's set (e, i, π and a plain log by default; the elementary charge, Boltzmann's constant and a plain name as alternatives; the registry's function meanings) plus named constants without values: c, h, ħ, N_A, R, F (exact) and G, mₑ, ε₀, μ₀ (measured).

**Taken while building 4b-1** (for the user to confirm):
- **Source positions:** every surface node carries its byte range (`Node { kind, src }`); equality, printing and the s-expression ignore it, so every 4a test passed unchanged. Each node's range, read alone, gives the node again (`tests/spans.rs`, over 13,000 corpus nodes).
- **Readings never depend on row order:** an undeclared name used in an earlier row never makes a later occurrence explicit; every occurrence shows its own default.
- **One d⟨x⟩ is a product** (a coefficient d, as in a x⁴ + … + d x + e = 0); two or more different d⟨x⟩ in a row are a differential form, and a fraction over d⟨x⟩ or ∂⟨x⟩ is a derivative, both part 4b-2's (§7). A declared d is always a name.
- **max, min, gcd and lcm** take any number of arguments.
- **A sign subscript** (F₊, s_±) and a subscript holding a meaning token are labels, part of the name.
- **A switch's new declaration** takes its parameters from the brackets when they are plain letters (x(t) gives `function x(t)`), otherwise x, or x₁, x₂, …
- **A redeclared name** is not registered a second time; the error names both rows (counted from 1, as the page shows them), with a fix that jumps to the first.
- **A switch on a brace-less argument** (`\sqrt\pi`, `x^e`) writes its replacement in braces, so the row still reads.
- **The arguments of `function y(t)` and the index of `sequence F(n)`** are not symbols: in math rows they are free names. Reading t as the independent variable is part 4b-2's (§7).

**Layout** (`crates/rezanova-input/src/bind/`):

| File | Contents |
| --- | --- |
| `mod.rs` | `bind(rows) -> Bound`; reading errors become `unreadable` diagnostics; the two passes |
| `symbols.rs` | the symbol table: kinds, origins, guards, targets, scopes of local variables |
| `registry.rs` | built-in functions: written form, strength, arity, slots |
| `meanings.rs` | constants, sets and the plain name |
| `names.rs` | name keys; splitting runs of letters into declared names |
| `expr.rs` | the bound tree |
| `rows.rs` | binding a math tree: functions, constants, names, defaults, local variables |
| `decls.rs` | declarations: redeclaration, collisions, shadowing, guards, `where`, `let` cycles, unused names |
| `rules.rs` | rules, readings, diagnostics, fixes, and applying a fix |
| `dump.rs` | a text dump of a bound problem, for tests and 4c's reports |

**Binding order** (spec §5–§6):
1. **Pass 1**, every declaration row in any order: names, kinds and targets. A redeclared name, a multi-letter name that reads as other declared names (`param mass, m, a, s`), and a declaration hiding e, i, π or a built-in are reported.
2. **Pass 2:** `let` values (their parameters local), guards, `where` conditions, then math rows: explicit names (declarations, `@name`), meanings stored in tokens, strong built-ins, then the defaults, each recorded as a reading with its switches.
3. **Afterwards:** `let` cycles and unused declarations.

**Rules:**

| Rule | Kind | Fix or switch |
| --- | --- | --- |
| `default-meaning` | reading: e, i, π, ℏ, a plain log | the meaning menu's alternatives for this occurrence; log base 10 |
| `adjacent-letters` | reading: undeclared letters as a product | "make Heat one name" (adds `var Heat`); "treat Δt as one variable" |
| `letter-before-brackets`, `weak-builtin` | reading: a product | "read f as a function" (adds `function f(x)`); "read as Lambert W" (a meaning token) |
| `upright-word`, `subscript-label`, `indexed-name` | reading: one name | "split into m·a·x"; "make x a sequence" (adds `sequence x(n)`) |
| `redeclared`, `name-collision` | error | jump to the other declaration |
| `shadowing` | warning | — |
| `recursive-let` | error | replace the row with `function f(x)` or `sequence f(n)` and an equation row |
| `guard-not-constant` | error | move the guard into `where` |
| `unused` | warning | remove the name, or its row |
| `ambiguous-split`, `ambiguous-subscript` | error | one fix per reading |
| `bare-naturals` | error | write ℕ₀ or ℕ≥1 |
| `unknown-function`, `unknown-meaning`, `wrong-arity`, `missing-argument`, `unreadable` | error | — |
| `read-in-4b-2` | error (internal) | — (removed by 4b-2) |

**Evidence:**
- **§12 at reading level** (`tests/binding.rs`, 20 tests and 36 cases): groups 1, 2, 3 and 6, the units spec's tokens, the §15 defaults, local variables, built-ins, sets and every rule. Each case pins the dump: symbols with kinds, origins, targets, guards and uses; the bound rows; readings with their switches; and diagnostics with their fixes. Every fix and switch is applied, and the rows it gives read and bind with fewer occurrences of its rule.
- **The corpus:** all 1,486 rows that read also bind, with their ranges and fixes checked. 1,242 have no reading or diagnostic. 41 are blocked: 32 wait for part 4b-2 (sin², dy/dx, and the app's own `\text{Conditions: …}` output rows), 8 name operators the registry does not have (the app's output forms `\operatorname{cis}`, `PrincipalRoot`, `Cardano`), and `t = \sin` has no argument. The rows each rule occurs in are pinned. Words typed as letters (`abs(z)`, `mass`, `Start`) are products with a chip: there is no dictionary (spec §6).
- **Corpus findings fixed while building:** `\max(x^7-x,0)` was a wrong arity, F₊ and s_± were sequences, and the d in a x⁴ + … + d x + e was a differential.
- **Sweeps:** the token soup's rows that read, 2,000 generated rows under six sets of declarations, and every third of the 15,000 random declaration rows beside a math row bind without panicking, with ranges and fixes checked. They found two bugs, both fixed: a switch on `\sqrt\pi` gave LaTeX that did not read, and "make x a sequence" was offered beside a declared x.
- **Nesting:** each of the eight kinds of nesting at `MAX_DEPTH` binds and dumps on the 1 MiB (optimised) and 2 MiB (unoptimised) stack. The binder's own walks over a whole row (differential forms, brace-less arguments) keep their own stack.
- **Time** (native, optimised): a 46 KB row with 7,000 readings binds in 23 ms (reading it takes 6 ms); a 44 KB row with 5,000 different names in 10 ms. The first brace check read the row again for every switch, so that row took 12.6 s; one walk per row now finds the brace-less arguments, and names are looked up in an ordered map.

**Mutation checks** (each alone, then reverted; tests failing):

| Mutation | Failing tests |
| --- | --- |
| runs of letters ignore declared multi-letter names | 6 |
| Σ's index not local | 3 |
| weak built-ins bind when typed by hand | 2 |
| guards never checked constant | 1 |
| a recursive `let` never found | 1 |
| the product's switch declares the wrong name | 4 |
| replacements never braced | 1 |
| readings depend on row order | 2 |
| one d⟨x⟩ read as a differential form | 1 |
| `where` chains not lowered | 2 |

**Gates:** `npm run test:rust-core` (policy, formatting, clippy for 64-bit, 32-bit, wasm32 and wasm32 SIMD, tests with both digit sizes, the WebAssembly checks), `test:file-sizes`, `test:ci-gate-alignment` and the memory validator.
