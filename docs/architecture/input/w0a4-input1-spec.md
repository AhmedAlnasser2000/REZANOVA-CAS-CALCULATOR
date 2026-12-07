# W0A-4 INPUT1 — The Input Language in Rust

Date: 2026-12-03. **All parts built: 4a, 4b-1, 4b-2a, 4b-2b, 4c-1 and 4c-2.**

This gate builds the [math input language specification](math-input-language-spec.md) in Rust as `rezanova-input`, compiled to WebAssembly, together with the reserved parts of the [units and dimensions specification](units-dimensions-spec.md) (§3, §5, §7, §13 and §16). It is part of the [Phase 2 roadmap](../equation/equation-phase2-roadmap.md)'s Wave 0, on the critical path W0A-4 → W0B-2 → W0C-1.

## 1. Decisions

**For this gate** (user, 2026-12-03):
- **INPUT1 proves the reading only.** For every §12 case it shows the tree, the bound symbols and their origins, the chips and notes, the diagnostics with fixes, and the LaTeX round trip.
  - Editor behaviour (§12 group 7) goes to W0A-5 MATHLIVE1 and W0B-1 WIRING1.
  - Solved answers (much of group 8) go to W0C and later.
  - Each such case is listed with the gate that owns it (§9).
- **Three parts, one pull request each:**
  - **4a** (this part): the lexer, the lossless surface tree, the round trip, and the reserved unit and uncertainty tokens and record formats;
  - **4b**: the binder, in three pull requests (user decisions, 2026-12-03): **4b-1**, the binding core (§11); **4b-2a**, inference and two readings (§12); and **4b-2b**, angles (§15) and the rest of the checker catalogue (§13);
  - **4c**: the contract, the WebAssembly build and the corpus comparison, in two pull requests (user decision, 2026-12-03): **4c-1**, the contract, the WebAssembly boundary and its Node check (§14); **4c-2**, the seam-1 comparison and its report (§15).
- **Seam 1 is a structural comparison** with today's Compute Engine reading on the 1,540-row parity corpus (4c):
  - both readings are lowered to one canonical exact form;
  - every difference must be explained by a named rule of the specification;
  - no unexplained difference may remain.
- **How seam 1 is run** (user decisions, 2026-12-03, for 4c-2):
  - **the canonical exact form is the TypeScript Equation engine's expression store:** the new bound problem is converted to MathJSON in a comparison tool, and both readings go through the same `readRelations` into one store, compared by relation keys (tool code only, nothing in the app);
  - **a tool and a pinned report:** the tool fails on any unexplained difference, and it runs on every input-language pull request until W0B-1 retires the Compute Engine reading; no CI job;
  - **"explained" is strict:** applying the rule's switch or fix and reading again makes both readings agree; a row only one side reads is explained by the new reader's reading or error on it.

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
| `crates/rezanova-input/src/bind/` | the binder and the problem checker's binder rules (parts 4b-1, 4b-2a and 4b-2b, §11–§13) |
| `crates/rezanova-input/src/contract/` | the bound-problem contract: our own JSON, rows in and the bound problem out (part 4c-1, §14) |
| `crates/rezanova-input-wasm/` | the WebAssembly boundary: raw exports over the contract (§14) |
| `tools/input-wasm-check.mjs` | the module's check in Node, run by `npm run test:rust-core` for both WebAssembly builds |
| `tools/input-parity/` | seam 1 (part 4c-2, §15): the contract's TypeScript decoder, the conversion to MathJSON, the comparison; its report is `docs/architecture/input/seam1-report.md` |
| `crates/rezanova-input/tests/` | the §12 trees, declarations, binding, the checker, the corpus, sweeps, source ranges |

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
- **Not reserved here:** asymmetric bounds written with scripts (12.3^{+0.2}_{-0.1}) read as ordinary scripts until the uncertainty wave gives them a marker; siunitx paste (`\qty{12.3(1)}{m}`) is an editor conversion ([W0B-1](../equation/w0b1-wiring1-spec.md) part 1b).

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
| 1. the measured table | trees and round trips, typed and template-inserted | 4b-1 ✅: symbols, origins, chips and switches; 4b-2a ✅: sequences, derivatives, differentials |
| 2. shadowing | trees; declarations read | 4b-1 ✅: products, Bessel J₀ from the template, the collision error; 4b-2a ✅: mass·x″(t)'s derivative |
| 3. scope | trees; declarations read | 4b-1 ✅: order independence, the local index, the recursive-`let` and conflict errors |
| 4. superscripts and inference | trees | 4b-2a ✅: parameter slot, derivative, the f²(x) question, the switch, sequences |
| 5. Phase 3 forms | trees; `matrix` reads | 4b-2a ✅: the comma fix and the convention question; typed refusals: W0C (the workspace's capability check) |
| 6. `where` | trees; declarations read | 4b-1 ✅: the lowering and the relation-between-names hint |
| 7. editor | — | W0A-5 MATHLIVE1 and W0B-1 WIRING1 |
| 8. meanings and angles | trees, markers in tokens | 4b-1 ✅: the defaults e, i, π and log with their chips and switches; 4b-2b ✅: the two-meanings hint, k_B, the radians chip, ° and D°M′S″, the degree rules; W0C and later: the solved answers and "answer in degrees" |

**Not checked in INPUT1, each with its owner** (complete with 4c-2):
- **group 5:** the typed refusals of `matrix` and of the delay equation in Phase 2's Equation: W0C-1 (the workspace's capability check);
- **group 7:** smart mode off, an undeclared "Heat" never becoming text, and mass snapping to one token after `param mass > 0`: W0A-5 MATHLIVE1 (the editor prototype) and W0B-1 WIRING1 (Playwright on the real page);
- **group 8, the display:** Euler's e upright and the charge italic, the markers, the meaning menu's k_B rewrite and the footnote: W0B-1 WIRING1;
- **group 8, the answers:** V = (kT/e)·ln(I/I₀ + 1) with its two cases, x = ±√(k_B·T/k), m = E/c² with the c = 0 cases, x = e², 100 and 8 for the four logarithms, sin 30° + cos(π/3) = 1, the degree equations and their answers in degrees, and 30°15′ = 121π/720 as a value: W0C-1 and later (the Equation engine on the new reading). They are parity cases of W0C-1's PORT4 ([port specification](../equation/w0c1-port-spec.md) §1, user decision 2026-12-07); what TypeScript doesn't answer right, and the answers in degrees, go to a later wave;
- **every case, end to end in the app:** W0B-1 sends the page's rows through the contract, and W0B-2 CONTRACT1 stores the bound problem in History.

The reading of every case above is checked here (§11–§13); seam 1 (§15) checks the new reading against today's on the corpus.

## 10. Part 4c

Both parts are built: **4c-1**, the contract, `rezanova-input-wasm` and its Node check (§14), and **4c-2**, the seam-1 comparison and its report (§15).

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

## 12. Part 4b-2a: inference and two readings

**Decisions** (user, 2026-12-03):
- **Part 4b-2 ships as two pull requests:** 4b-2a (this part) and 4b-2b (§10).
- **The independent variable** of a derivative written without its argument (y′ = y) comes from the problem: a declaration's argument (`function y(t)`), else the argument the function is written with in another row (y(t)), else x. It is shown on a chip either way.
- **The radians chip** and **the lone-name rule** are 4b-2b's (§13).

**Taken while building 4b-2a** (for the user to confirm):
- **Inference runs before any math row binds** (`bind/infer.rs`, one walk per row with its own stack). It registers every inferred function and sequence, and every derivative's and differential's variable, so a letter means the same in every row whatever their order. The sweeps found the order dependence when variables were still registered while binding.
- **`function y(t)` and `sequence F(n)` register t and n** as the function's variable and the sequence's index: neither is a free name for Equation's pick, nor a target.
- **The default variable** is x, or t for dots, but never the function's own name: x′ = x cos θ − y sin θ makes x a function of t.
- **A bare function beside its derivative** (y in y″ + y = 0) is the function itself. With no derivative anywhere in the problem, a declared function written alone is still an error.
- **Chips:**
  - one per inferred sequence ("a · a sequence in n · inferred", with the switch that declares it);
  - one per derivative occurrence ("y · a function of x · default", with the other usual variable and "y′ is a name", the rotated-coordinate switch).
- **Letters in a sequence's or matrix's index are plain index names:** i in A_{i,j} is not the imaginary unit.
- **sin 2x is sin(2x).** Only several letters after a function without brackets (sin x y) read two ways.
- **A Σ/∏ index marks a sequence but is not its index:** Σ a_k makes a a sequence; k stays local.
- **A subscript in error is still read,** so an error inside it is reported at once, not after the first is fixed.
- **The fix that declares a blocked sequence** uses the letter that blocked it (n in `var n ∈ ℝ`).
- **J_ν′(x) typed by hand** is the derivative of an inferred function J_ν, with the switch to Bessel J's derivative.
- **One italic d⟨x⟩ is a product; two or more different ones are a differential form,** now problem-wide: dy = 2x dx has two.

**Layout:**
- `rows.rs` was split into `walk.rs` (surface helpers and whole-row walks), `consts.rs` (constants and sets), `heads.rs` (function heads), `scopes.rs` (local variables) and `rows.rs` (the rest), as moves only;
- then `infer.rs` (cross-row inference) and `calculus.rs` (derivatives and differentials) were added.

**The bound tree gains:**
- `Derivative` (primes, dots, f^{(k)}, on a function with its slots);
- `Diff` (Leibniz and partial derivatives of an expression);
- `Differential`;
- `FracDeriv` (with its convention);
- `Nabla`.

**Symbols gain:**
- the origin `Inferred(rule)`;
- the kind `Independent`;
- `vars`: a function's variables or a sequence's index.

**Rules:**

| Rule | Kind | Fix or switch |
| --- | --- | --- |
| `derivative` | reading: y′, ẋ, (…)′ | the other usual variable (declares `function y(t)`); "y′ is a name" (`var y'`); for J_ν′, the weak built-in's derivative |
| `leibniz` | reading: italic dy/dx, d/dx | (d·y)/(d·x), a product (not for the operator d/dx) |
| `differential-form` | reading: M dx + N dy = 0 | d is a coefficient (`param d`) |
| `inverse-function` | reading: sin⁻¹ as arcsin | 1/sin, a reciprocal |
| `parameter-slot` | reading: Lₙ^{(α)} | — |
| `sequence` | reading: an inferred sequence | declare it |
| `boundary` | reading: ∂Ω, one name | — |
| `prime-on-variable` | error | the primed name (`var x'`); the variable as a function of t |
| `sequence-conflict` | error: a bare F beside F_{n+1} | jump to the indexed use or the declaration |
| `subscript-operation` | error: no sequence can be inferred | declare the sequence |
| `derivative-order` | error: ∂²u/∂x | the right order |
| `leibniz-ambiguous` | error: dy/dx with d used elsewhere | an upright d; a product |
| `differential-form-shape` | error: a term without a differential | d is a coefficient |
| `function-power` | error: f²(x) | (f(x))²; f(f(x)) |
| `two-readings` | error: sin x y | sin(x)·y; sin(xy) |
| `slash-juxtaposition` | error: 1/2x | (1/2)·x; 1/(2x) |
| `double-script` | error: 2^3^2 (pasted) | 2^{3^2}; (2^3)^2 |
| `matrix-index-comma` | error: A_{ij} | A_{i,j} |
| `initial-value-domain` | error: F₋₁ with ℕ₀ | the index set ℤ; remove the row |
| `no-initial-values` | hint | — |
| `fractional-convention` | error: a bare D^α | Caputo; Riemann–Liouville |
| `no-such-slot` | error: \sin_2, (x + 1)_n | — |

**Evidence:**
- **§12 at reading level** (`tests/binding.rs` and `tests/binding_rules.rs`, 20 tests, 99 cases):
  - groups 1 to 6, each input a problem of its own;
  - every rule fires once and stays quiet once;
  - each case pins the dump, and every fix and switch is applied and the rows re-bound.
- **The corpus:**
  - all 1,486 rows that read still bind with their ranges and fixes checked; 1,256 have no reading or diagnostic;
  - 24 are blocked: 14 wait for 4b-2b (the app's `\text{Conditions: …}` and `\text{Exclusions: …}` output rows), 8 name operators the registry lacks, `\ln_{3}` has a subscript ln has no slot for, and `t = \sin` has no argument;
  - sin², dy/dx and d/dx(…) now read.
- **Sweeps:**
  - the generator gained primes, dots, Leibniz fractions, sequences, ∂, ∇, D^α, f^{(2)}, sin⁻¹ and sin²;
  - 2,000 generated rows bind under eight sets of declarations;
  - d/dx, primes on brackets and ∂_x nested to `MAX_DEPTH` bind and dump on the 1 MiB and 2 MiB stacks.
- **Found by the sweeps and fixed:**
  - variables registered while binding made readings depend on order;
  - sin⁻¹ without its argument had no chip, so a switch elsewhere uncovered one;
  - a set symbol was taken as a sequence's index;
  - the fix that declares a sequence picked a letter with another role;
  - an erroring subscript was not read;
  - "make the order 1" wrote `\partialu`.
- **Time** (native, optimised): a 64 KB row of derivatives, sequence terms, dy/dx, sin⁻¹, ∂_x and ẋ with 5,000 chips binds in 35 ms (reading it takes 11 ms).

**Mutation checks** (each alone, then reverted; tests failing):

| Mutation | Failing tests |
| --- | --- |
| the written argument ignored for the variable | 2 |
| a sequence inferred over a declared real index | 1 |
| italic dy/dx a derivative even with d used elsewhere | 1 |
| one d⟨x⟩ makes a differential form | 1 |
| a run of letters swallows a differential's d | 1 |
| sin x y reads one way | 1 |
| a power on a declared function does not ask | 1 |
| signature matching ignores the subscript | 1 |
| index letters take default meanings | 1 |
| y beside y′ needs an argument | 2 |
| sin⁻¹'s switch writes the wrong reciprocal | 1 |

**Gates:** `npm run test:rust-core`, `test:file-sizes`, `test:ci-gate-alignment` and the memory validator, on Node 24.

## 13. Part 4b-2b: angles and the checker

**Decisions** (user, 2026-12-03):
- **The typo catch is a fix on the "unused" warning, not a rule of its own.** The rule as first worded (an undeclared name used once in a problem of two or more rows) warned on ordinary problems (x in 2x + y = 5 with y = 1) and missed its own example, since an undeclared `mas` reads as m·a·s. After comparing mock-ups of no rule (option 3) and this fix (option 4), the user chose option 4: when a declared name of two or more letters is unused and a run of letters read as a product is one letter from it (one added, dropped or changed, or two adjacent swapped), the "unused" warning names that row and offers "make it mass" first, before "remove this row".
- **The radians chip** only on a bare number in a trigonometric argument (§12's decisions).

**Taken while building 4b-2b** (for the user to confirm):
- **° keeps its node:** `Postfix(Degree, x)` is x·π/180 and `Dms` is (D + M/60 + S/3600)·π/180, documented on the bound tree; lowering is 4c's.
- **A system brace `\left\{ … \right.` is intended,** so the invisible-fence warning skips it (it reports `\left( … \right.` and the other fences).
- **A comma between digits** reads two ways only with no space around it and on its own: `1, 5` and `0,1,2` are lists (a number has one decimal comma). The "two items" fix writes `, `.
- **i as a Σ index** hints only when i is also the imaginary unit elsewhere in the problem.
- **A bound variable that is also a free name:** a function's own argument and a sequence's own index do not count (`function f(x)` with ∫ f(x) dx; `sequence a(k)` with Σ_k a_k).
- **Two meanings** fire only when a meaning token chose one of them; the k_B fix appears where the constant has a symbol of its own.
- **Fixes that delete** (text, an unknown command, formatting) write a space, so `\sin\,x` never becomes `\sinx`; a removal or rewrite is offered only when the row still reads afterwards (checked at most 16 times per row).
- **A row of spacing commands only** is blank, not unreadable.
- **x < −2 ∪ x > 2** (the app's own output form) reads x < (−2 ∪ x) > 2, since ∪ binds tighter than a relation: the both-ways warning offers ∨ for ∪.
- **A lone + or − on a name** is one-sided, as on a number (a⁺ in a limit's approach); a lone star is an error with the conjugate `\overline{z}` as its fix; a lone sign on a function means nothing.
- **Primes on a constant, a set, ∂ or ∇** are an error, never dropped.
- **∬, ∭ and ∮** bind with two, three and one integration variables; `BigOp` now holds a list of local variables.
- **`ExprKind::Pending` is renamed `Invalid`:** nothing is pending; a node that could not be bound has a named diagnostic.

**Layout:** `bind/angles.rs` (§15's angles and the degree rules) and `bind/checks.rs` (the structure, name, problem and pasted-LaTeX rules, with the occurrence index the name checks share), and `tests/checker.rs`.

**Rules:**

| Rule | Kind | Fix or switch |
| --- | --- | --- |
| `radians` | reading: a bare number in sin, cos, tan, cot, sec or csc | make it 30° |
| `degree-on-power` | error: x²° | (x²)°; x^{2°} |
| `partial-degrees` | hint: sin(x + 5°) | (x + 5)° |
| `slash-degree` | hint: 1/2° | (1/2)°; keep 1/(2°) |
| `degree-on-inverse` | hint: (arcsin x)° | remove the ° |
| `unclosed` | error (4a's) | close it at the end |
| `invisible-fence` | warning: `\left( … \right.` | the matching fence |
| `ambiguous-bars` | error: \|a\|b\|c\| | \|a\|·b·\|c\|; \|a·\|b\|·c\| (with `\lvert`, `\rvert`) |
| `empty-slot` | error: a template slot, an empty numerator | jump to it |
| `dangling-operator` | error: x + = 3 (4a's) | jump to the gap |
| `relation-both-ways` | warning: 1 < x > 2 | split into rows; ∨ for ∪ |
| `decimal-comma` | error: x = 1,5 | 1.5; two items |
| `unknown-command` | error (4a's, environments too) | remove it |
| `text-in-math` | error: `\text{if }` outside a subscript | remove it; ∧ or ∨ for "and" and "or" |
| `formatting-only` | hint: `\displaystyle`, `\big`, `\limits`. *Changed 2026-12-06 (user, W0B-1 1c): spacing commands (`\,`, `\quad`, `~`) are no longer reported, because the page's editor writes `\quad` for a typed space; reading still ignores them* | remove them |
| `case-only` | warning: x and X | jump to the other |
| `look-alike` | warning: φ and ϕ, v and ν, ε and ϵ, θ and ϑ | merge into either (not where both are declared) |
| `index-i` | hint: Σ over i beside the imaginary unit | rename the index |
| `two-meanings` | hint: one letter, two meanings, one from a token | write it as k_B |
| `duplicate-row` | warning | remove the copy |
| `repeated-guard` | hint: a row repeating a guard or `where` relation | remove the row |
| `bound-and-free` | warning: ∫₀¹ x dx = x | rename the bound variable |
| `unknown-set` | error: `\mathbb{P}` | — |
| `not-a-name` | error: primes on ℝ, ∞, ∂, ∇; a lone upright d | — |
| `bad-local` | error: a Σ, ∏, lim or ∀ variable that cannot be read | — |
| `missing-differential` | error: ∫ x; ∬ with one differential | — |
| `lone-script` | error: z^{*}, x^{±}, a sign on a function | for z^{*}, the conjugate |
| `unused` (4b-1's) | warning | now also "make it mass (row N)" |
| `wrong-arity`, `missing-argument` (4b-1's) | error | now jump to the declaration; add the declared argument |

**Evidence:**
- **§12 at reading level** (`tests/binding.rs`, `tests/binding_rules.rs` and `tests/checker.rs`, 25 tests, 186 cases):
  - group 8, each input a problem of its own (19 cases): the Coulomb row, the diode with and without `param I_0`, ½kx² = ½k_BT, E = mc², the four logarithms, sin 30° + cos(π/3), sin((x + 5)°), (2x + 10)° + (3x − 20)° = 180°, sin(x + 5°), θ with degree bounds, x²°, 1/2°, (arcsin x)°, 30°15′ and −30°15′;
  - every new rule fires once and stays quiet once (68 cases), each dump pinned, and every fix and switch applied and the rows re-bound.
- **The corpus:**
  - all 1,486 rows that read bind; 1,226 have no reading or diagnostic; nothing is pending;
  - 24 are blocked: the app's 14 `\text{Conditions: …}` rows (text in a math row), 8 unknown operators, `\ln_{3}` and `t = \sin`;
  - the new rules found: the app's 9 `x<-2\;\cup\;x>2` rows (both ways, fix ∨), 32 rows with spacing commands, 8 rows with K and k or A and a, and `\int x\,dx+x=3`.
- **Sweeps** (the generator gained x²°, 5°, cos(45), \|a\|b\|c\|, φ and ϕ, X, z^{*}, a⁺, ∬, ∮, `\text{or}`, `\displaystyle`, ℙ, `\left(x\right.` and >) found nine bugs, all fixed:
  - a function without its argument left its power unread, so the fix uncovered an error inside it;
  - removing `\,` from `\sin\,x` wrote `\sinx`;
  - removing text could leave a row that no longer reads (`\text{a b}'`);
  - "add the argument" before `!` gave f!(x);
  - in log₂ y(t) D, y was read without its brackets;
  - in a/b/c d, the (a/b/c)·d fix bracketed only b/c;
  - a lone + on a function asked the f² question;
  - a sequence took the index letters of its first term only, so `a` became a sequence in y beside the function y; it now gathers every term's letters and skips letters with another role (n, k, m, i, j, l first);
  - `\mathbb{R}'` dropped its prime.
- **Time** (native, optimised): two rows of every new notation, 61 KB to 488 KB, bind in 81 ms to 630 ms, linear; the name checks were quadratic (each rename scanned every occurrence) until they shared one index.

**Mutation checks** (each alone, then reverted; the first failing test shown):

| Mutation | Caught by |
| --- | --- |
| the radians chip never shows | `angle_rules` |
| ° on a power not asked | `group_8_meanings_and_angles` |
| the partial-degree hint on a sum all in degrees | `angle_rules` |
| ° on arcsin not reported | `group_8_meanings_and_angles` |
| a system brace warned | `structure_rules` |
| adjacent bars read two ways | `structure_rules` |
| commas in brackets read as decimal commas | `group_1_the_measured_table` |
| a run of digit groups read as a decimal comma | `structure_rules` |
| a chain pointing one way flagged | `group_8_meanings_and_angles` |
| Greek names compared by case | `name_checks` |
| i as an index hinted without the imaginary unit | `name_checks` |
| a sequence's own index counted as a free name | `problem_checks` |
| two meanings without a token | `group_3_scope` |
| the typo fix on any spelling | `name_checks` |
| duplicate rows not reported | `problem_checks` |
| a repeated guard not reported | `problem_checks` |
| a formatting removal joining tokens | `name_rules` |
| the index letter ignoring other roles | `problem_checks` |
| text fixes not checked by reading | `token_soup_never_panics` |
| primes on sets dropped | `last_forms` |

**Gates:** `npm run test:rust-core`, `test:file-sizes`, `test:ci-gate-alignment` and the memory validator, on Node 24.

## 14. Part 4c-1: the contract and the WebAssembly boundary

> **Version 2 (W0A-8 CONSTANT1, 2026-12-03):** declaration rows gain `meaning` (`constant` rows), a location's `field` may be `"meaning"`, and a third document, `rezanova-input/meanings` (`ri_meanings()`), lists the meaning registry for the page. Version 1 below is kept as the record of 4c-1; see the [W0A-8 specification](w0a8-constant1-spec.md).
>
> **Still version 2 (W0B-1 WIRING1 part 1b, 2026-12-06):**
> - A fourth document, `rezanova-input/rules` (`ri_rules()`), lists every rule with its level (`error`, `warning`, `hint`, or `reading` for the rules that give readings) and a plain-words title. The page's Settings and Problems panel use it.
> - Every message, reading text and fix title marks its maths as `\(…\)` (`crates/rezanova-input/src/text.rs`). The schema is unchanged.
>
> See the [W0B-1 specification](../equation/w0b1-wiring1-spec.md) §5 and §9.

**Decisions** (user, 2026-12-03): 4c ships in two pull requests (4c-1 here, 4c-2 the comparison), and seam 1 is run as §1 says. **Contract version 1 is approved with this pull request** (spec §11: "a contract extension, approved when built").

**Taken while building 4c-1** (for the user to confirm):
- **Positions are UTF-16 code units** of the row's field, as JavaScript strings and MathLive index them; the binder keeps UTF-8 byte ranges, converted once per field (a table only for a field that is not ASCII).
- **Two contracts, each named and versioned:** `rezanova-input/rows` in and `rezanova-input/bound-problem` out, both version 1. The rows reader is strict: unknown keys, duplicate keys, trailing data, nesting deeper than 16 levels, a wrong name or version (`1.0` is not `1`) are refused with a reason.
- **Keys are written in a fixed order,** so equal problems give equal bytes; that is how the WebAssembly check compares the module with native code.
- **Operators, kinds and origins are stable ids** (`eq`, `cdot`, `param`, `declared`), not LaTeX.
- **The boundary crate uses `std`,** like the other boundary crates; `rezanova-input` itself stays `no_std` and free of `unsafe`. It also exports `ri_max_depth`, so depth checks in JavaScript never use a literal.
- **The output is verbose:** about 50 times the size of its rows (every node carries its range). Compactness can come with W0B-1 if it matters.
- **The TypeScript type and decoder** come with 4c-2's tool and move into `src/` with W0B-1.

**In** (`rezanova-input/rows`, version 1):
```json
{"contract": "rezanova-input/rows", "version": 1,
 "rows": [{"math": "x+1=2"}, {"keyword": "param", "main": "a > 0", "where": null}]}
```

**Out** (`rezanova-input/bound-problem`, version 1), keys in this order:

| Key | Contents |
| --- | --- |
| `contract`, `version` | `"rezanova-input/bound-problem"`, `1` |
| `rows` | per row: `{"kind": "empty"}`, `{"kind": "unreadable"}`, `{"kind": "math", "tree": node}`, or `{"kind": "decl", "keyword", "symbols": [id], "value": node \| null, "conditions": [node]}` |
| `symbols` | `{"id", "key", "display", "kind": {"k", …}, "origin": {"k", …}, "target", "guards", "vars": [id], "uses"}`; kinds `var`, `param`, `index` (with `domain`), `let`, `function` and `field` (with `arity`), `sequence`, `matrix`, `builtin` and `constant` (with `id`), `local`, `independent`, `free`; origins `declared`, `inline`, `meaning` and `local` (with `row`), `default` and `inferred` (with `rule`), `builtin`, `undeclared`; guards `{"k": "in", "domain"}` or `{"k": "cmp", "op", "value": node}` |
| `free`, `targets`, `blocked` | the free names and the declared targets (ids), and whether an error blocks solving |
| `readings` | `{"rule", "at", "text", "switches": [fix]}` |
| `diagnostics` | `{"rule", "level": "error" \| "warning" \| "hint", "at", "message", "fixes": [fix]}` |

- **A location** is `{"row", "field": "main" | "where", "start", "end"}`.
- **A fix** is `{"title", "edits": [{"at", "text"}], "addRows": [row as in the rows contract], "removeRows": [n], "jump": location | null}`.
- **A node** is `{"k": kind, "at": [start, end], …}`:
  - `num` (`value`, as written), `dms` (`deg`, `min`, `sec`), `sym` (`id`), `unit` (`id`), `invalid`;
  - `apply` (`head`, `args`, `slots`: `[{"slot", "value"}]`), `entry` (`head`, `index`), `derivative` (`head`, `slots`, `order`, `args`), `diff` (`wrt`: `[{"var", "order"}]`, `body`), `differential` (`var`), `fracDeriv` (`convention`, `var`, `lower`, `order`, `body`), `nabla` (`power`, `body`);
  - `product` (`factors`), `power` (`base`, `exponent`), `infix` (`first`, `rest`: `[{"op", "operand"}]`, an uncertainty adding `unc`), `prefix` and `postfix` (`op`, `operand`), `frac` (`numerator`, `denominator`), `binom` (`top`, `bottom`), `root` (`index`, `radicand`);
  - `group` (`open`, `close`, `body`), `interval` (`openLeft`, `openRight`, `lo`, `hi`), `abs`, `norm` and `accent` (`body`), `oneSided` (`side`, `body`), `restricted` (`set`, `op`, `bound`);
  - `bigOp` (`op`, `locals`, `lower`, `upper`, `body`), `quant` (`op`, `local`, `condition`, `body`).

**The WebAssembly boundary** (`rezanova-input-wasm`, raw exports in W0A-1's style):
- `ri_alloc(len)` and `ri_free(ptr, len)` for the input;
- `ri_bind(ptr, len) → status`: 0 the bound problem is the output, 1 the input is not UTF-8, 2 the contract refused it (the reason is the output);
- `ri_out_ptr()` and `ri_out_len()`, `ri_version()` and `ri_max_depth()`.

It is listed with the policy's boundary crates, and built and checked with both WebAssembly builds.

**Evidence:**
- **Native** (`tests/contract.rs`):
  - pinned documents: a `where` field, positions with é and 😀, a fix adding a row, a jump;
  - the rows document round-trips, and nine kinds of bad document are refused with their reasons;
  - every corpus row's contract reads back with our reader and the tests' independent one, every position equals the binder's range in UTF-16, and the digest of all 1,540 contracts is pinned in `tests/data/corpus-contract.txt`;
  - the sweeps check every generated row's contract, and the nesting test writes the contract of a `MAX_DEPTH` tree on the small stacks.
- **In WebAssembly** (`tools/input-wasm-check.mjs`, plain and SIMD builds, Node 24, built-ins only):
  - all 1,540 corpus rows bind through the module with the native digest, byte for byte (1,486 read, 78 blocked), every position inside its row;
  - each of the eight nesting kinds binds at `ri_max_depth()` levels, one more is `too-deep`, and the next row binds;
  - malformed JSON, a wrong version and bytes that are not UTF-8 give their statuses, and the module goes on;
  - about 0.2 ms per corpus row, including JavaScript's own parse of the output.
- **Time** (native, optimised): writing the contract of two rows of every notation takes 13 ms at 62 KB and 136 ms at 500 KB, linear.

**Mutation checks** (each alone, then reverted):

| Mutation | Caught by |
| --- | --- |
| positions in bytes, not UTF-16 | `positions_are_utf16` |
| a quote not escaped | the JSON writer's test |
| the version unchecked | `rows_documents_are_read_strictly` |
| unknown keys accepted | `rows_documents_are_read_strictly` |
| duplicate keys accepted | the JSON reader's test |
| a power written without its exponent | the pinned corpus digest |
| the WebAssembly build writing differently from native | the module check (digest) |
| a refusal reported as success | the module check |

**Gates:** `npm run test:rust-core` (with the module check for both builds), `test:file-sizes`, `test:ci-gate-alignment` and the memory validator, on Node 24.

## 15. Part 4c-2: the seam-1 comparison

**Decisions** (user, 2026-12-03), as §1 says:
- the canonical exact form is the TypeScript Equation engine's expression store;
- a tool and a pinned report, run on every input-language pull request until W0B-1 retires the Compute Engine reading, with no CI job (recorded in `AGENTS.md`);
- "explained" is strict.

**The tool** (`tools/input-parity/`, tool code only: nothing in `src/` imports it):
- **`contract.ts`:** contract version 1 as TypeScript types, and a strict decoder. Every object must have exactly its keys in the writer's order, every value its type, every node a known kind, and every symbol id must exist. The decoder moves into `src/` with W0B-1.
- **`to-mathjson.ts`:** a bound tree as the MathJSON heads the engine reads, with the new language's meanings:
  - a plain log is `Ln`, log_b is `Log` with base b, and lg and lb are `Lg` and `Lb`;
  - x° is x·π/180, D°M′S″ is (D + M/60 + S/3600)·π/180, and x% is x/100;
  - e, i and π are the engine's constants;
  - names are spelled as Compute Engine spells them, so both readings meet in one store: x_1, alpha, and mass for `\mathrm{mass}`;
  - what the engine cannot hold is `unsupported` and names the kind: derivatives, Σ and ∫, sets and intervals, built-ins it lacks (Re, arg, max).
- **`compare.ts`:**
  - each corpus row is bound through the plain WebAssembly build;
  - both readings go into one store and are compared by relation keys (`readRelations`, or `readFormula` for rows with ∨, ¬, ∀ or ∃);
  - each row is put in a class, and the report is written or checked against the pinned one;
  - first, a self-check: seven corruptions of a real document must each be refused by the decoder's own check.
- **Running it:**
  - `npm run report:input-seam1` builds the module and checks the pinned report (`docs/architecture/input/seam1-report.md` and `tools/input-parity/report.json`);
  - `npm run update:input-seam1` writes both after a reviewed change.

**Classes:**
- **same:** equal relation keys.
- **unread:** neither side reads it as an Equation row. A rule whose fix makes both sides read it alike is recorded.
- **explained:** the rule's switches or fixes (grouped by rule and title) are applied to the row, both sides read the edited row again, and they agree.
- **new-only** and **today-only:** one side reads it.
  - A row only today's reader reads is named by the new reader's error on it.
  - Otherwise it is named by the rule behind the new reading, from a pinned table in the tool.
- **unexplained:** none of these; the tool fails.

**Result** (1,540 rows, about 2.5 s):

| Class | Rows | What |
| --- | ---: | --- |
| same | 1,397 | the new reading equals today's |
| unread | 110 | 18 read alike on both sides after the new reader's own fix: 9 `relation-both-ways` (∪ between relations written ∨) and 9 `text-in-math` (the text removed) |
| explained | 9 | 5 plain logs (`default-meaning`: the switch to log₁₀ is today's reading), 2 dy/dx (`leibniz`: the switch to a product is today's reading), 2 `\quad+\quad` (`formatting-only`: today reads the + between spaces as a product; with the spacing removed both read a sum) |
| new-only | 11 | `@name` (6, language spec §6), ω₁ as one name (3, §6), x ≠ 90° (1, §15), C = d/a (1, a lone d is a name, §11 here) |
| today-only | 13 | Re, Im and conj (6: the new reader reads the functions, which the engine lacks; today reads a name Re times its argument), `unknown-function` (4: cis, Cardano, Ferrari, ShouldNotBeParsed), `dangling-operator` (an ASCII `<=`), `no-such-slot` (`\ln_{3}`), `missing-argument` (`t = \sin`) |
| unexplained | 0 | |

**A binder bug found and fixed:**
- **The bug:** a power on a function's argument brackets went inside the function. `\sin(x)^2` bound as sin(x²), because the surface tree puts the power on the bracket group and the binder took the group with its power as the argument.
- **The fix:** it is now (sin x)², as sin² x is and as mathematics is read. The same holds for `\ln(b)^2`, for a declared f(t)² (no question asked, unlike f²(t)), and for sin⁻¹(y)³, whose reciprocal switch keeps the power outside.
- **Corpus:** six rows were affected.
- **Tests:** in `binding_rules.rs` and `binding.rs`, and the corpus contract digest is re-pinned.

**Where today's reading is wrong** (named in the report, for W0B-1 when the Compute Engine reading retires):
- `5x\quad+\quad 6` is read as 5·x·6;
- `\operatorname{Re}(z)` is read as a name Re times z;
- `\frac{d}{a}` is read as an unfinished derivative;
- ° and `@name` are not read at all.

**Taken while building 4c-2** (for the user to confirm):
- **"Explained" reads both sides again** after the rule's switch or fix. Two kinds of rule close a row this way: a switch to today's meaning (a plain log to log₁₀), and a rule naming what today misreads (spacing read as an operand). *Since W0B-1 1c (2026-12-06) spacing is no longer reported, so the comparison blanks spacing itself and names it "reading skips spacing".*
- **A row only the new reader reads is named by the rule behind its reading** (language spec §6, §8 and §15, and §11 here), not by the chips on the row. Those chips (π and i on the ω₁ rows) are not why today fails.
- **A row today reads into something the engine lacks** (Re, Im, conj) is named by the registry rule (language spec §8).
- **An ASCII `<=` stays a `dangling-operator` error** (4a: it is not LaTeX, and MathLive writes ≤), and `\ln_{3}` stays `no-such-slot`.
- **One row at a time:** the corpus has no declarations or `where` fields. Problems of several rows are compared when the page sends them (W0B-1).
- **The npm scripts build the plain module first,** so the comparison never runs a stale build.

**Mutation checks** (each alone, then reverted):

| Mutation | Caught by |
| --- | --- |
| the decoder not checking an object's keys | the self-check (an unknown key, reordered keys) |
| the decoder not checking node kinds | the self-check (an unknown kind) |
| the decoder not checking ranges | the self-check (a range ending before it starts) |
| a plain log converted as base 10 | the pinned report |
| degrees dropped in the conversion | the pinned report |
| relation sides swapped in the conversion | 177 unexplained rows |
| today's side not read again after a fix | 2 unexplained rows (the `\quad` rows) |
| the binder fix reverted | 6 unexplained rows |

**Gates:**
- `npm run test:rust-core` (the binder fix);
- `npm run report:input-seam1`;
- ESLint and TypeScript on the tool;
- `test:file-sizes`, `test:ci-gate-alignment` and the memory validator, on Node 24.
