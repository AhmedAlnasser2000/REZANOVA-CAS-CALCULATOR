# W0A-4 INPUT1 — The Input Language in Rust

Date: 2026-12-03. **Part 4a built; parts 4b and 4c planned.**

This gate builds the [math input language specification](math-input-language-spec.md) in Rust as `rezanova-input`, compiled to WebAssembly, together with the reserved parts of the [units and dimensions specification](units-dimensions-spec.md) (§3, §5, §7, §13 and §16). It is part of the [Phase 2 roadmap](../equation/equation-phase2-roadmap.md)'s Wave 0, on the critical path W0A-4 → W0B-2 → W0C-1.

## 1. Decisions

**For this gate** (user, 2026-12-03):
- **INPUT1 proves the reading only.** For every §12 case it shows the tree, the bound symbols and their origins, the chips and notes, the diagnostics with fixes, and the LaTeX round trip.
  - Editor behaviour (§12 group 7) goes to W0A-5 MATHLIVE1 and W0B-1 WIRING1.
  - Solved answers (much of group 8) go to W0C and later.
  - Each such case is listed with the gate that owns it (§9).
- **Three parts, one pull request each:**
  - **4a** (this part): the lexer, the lossless surface tree, the round trip, and the reserved unit and uncertainty tokens and record formats;
  - **4b**: the binder;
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
| `crates/rezanova-input/tests/` | the §12 trees, declarations, the corpus, sweeps |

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
| 1. the measured table | trees and round trips, typed and template-inserted | 4b: symbols, origins, chips and switches |
| 2. shadowing | trees; declarations read | 4b: products, Bessel J₀ from the template, the collision error |
| 3. scope | trees; declarations read | 4b: order independence, the local index, the recursive-`let` and conflict errors |
| 4. superscripts and inference | trees | 4b: parameter slot, derivative, the f²(x) question, the switch, sequences |
| 5. Phase 3 forms | trees; `matrix` reads | 4b: the comma fix and the convention question; typed refusals: W0C (the workspace's capability check) |
| 6. `where` | trees; declarations read | 4b: the lowering and the relation-between-names hint |
| 7. editor | — | W0A-5 MATHLIVE1 and W0B-1 WIRING1 |
| 8. meanings and angles | trees, markers in tokens | 4b: defaults, chips, hints, the degree checker rules; W0C and later: the solved answers |

## 10. Parts 4b and 4c (outline; each planned in its own round)

**4b, the binder:**
- the two passes and the symbol table (kinds, guards, `where` lowering, collisions, shadowing, local binders, the recursive-`let` check, solve-for defaults, unused declarations);
- the built-in registry (strength, slots, arity, signature collisions);
- the defaults and the inference of §7, with chips and switches;
- meanings and angles (§15);
- the binder-level diagnostics with fixes;
- the reading-level §12 cases.

**4c, contract and comparison:**
- the bound-problem contract (versioned JSON);
- a WebAssembly boundary crate (`rezanova-input-wasm`, listed with the other boundary crates);
- a Node harness;
- both readings lowered to the canonical exact form, and the corpus comparison report with every difference explained by a named rule;
- the remaining §12 cases tagged with their owning gates.
