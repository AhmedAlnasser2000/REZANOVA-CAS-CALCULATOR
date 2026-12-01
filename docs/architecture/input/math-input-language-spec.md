# Math Input Language: Names, Declarations and Binding — Adopted Specification

Date: 2026-12-01. Status: **adopted by the user as the design; not built.**

Sources:
- the [names and declarations handoff](../equation/equation-names-declarations-handoff.md);
- an outside review with one amendment (Gemini, 2026-12-01);
- the user's changes and decisions.

The parser and binder are built in Rust, compiled to WebAssembly, as the first module of the native core (user decision, 2026-12-01).

## 1. Decisions

1. **Two layers.** Math rows stay natural typeset mathematics; declaration rows state what names are.
2. **The binder is shared language infrastructure (user decision).** This covers the declaration grammar, the typed symbol table, the built-in function registry and the binding rules, so one input means the same in every workspace.
   - It never evaluates, simplifies or solves.
   - Each workspace only checks whether it can solve the bound problem's kinds, and gives a typed refusal if not (e.g. a `field` in Phase 2 Equation).
3. **Compute Engine leaves Equation (user decision).**
   - Equation's input is parsed from MathLive's LaTeX by our own lossless parser. Compute Engine reorders letters even in raw mode (mass → a·m·s·s, yx → x·y, Heat → e·H·a·t), so a declared name cannot be recovered from its output.
   - Equation's temporary complex-sampling module, which also imports it, goes when C5 replaces it.
   - Compute Engine in other workspaces is a separate, later discussion.
4. **No silent guessing.** Every inference is a *visible default*: shown on a chip, switchable, and recorded. Ambiguities that have no safe default ask, with one-click fixes.
5. **Completion is lookup, never AI.** Suggestions come only from:
   - names declared in the problem;
   - the declaration keywords;
   - the built-in function registry.

   It matches by prefix, after two or more letters, and inserts only what the user picks.

## 2. Pipeline

```
MathLive LaTeX (rows)  ->  lossless surface tree  ->  binding (two passes)  ->  bound problem  ->  workspace
                            (shared parser)          (shared binder: declarations,               (capability check,
                                                      registry, inference, defaults)              then its own solver)
```

## 3. Kinds of symbol (simple sorts with guards; no dependent types)

| Kind | Examples | Allows |
| --- | --- | --- |
| Scalar unknown (`var`) | x ∈ ℝ, z ∈ ℂ, mass | arithmetic, relations; x(…) is a product |
| Parameter (`param`) | a, τ > 0 | like a scalar; never a solve target; induces cases |
| Index (`index`) | n ∈ ℕ₀, k ∈ ℤ | integer index for sequences, sums and products |
| Known definition (`let`) | let c = 3, let V(x, y) = x² + y² | substitution; never an unknown; never recursive |
| Unknown function (`function`) | y(t), u(x, t): ℝ² → ℝ | application only: y(t − τ) is evaluation |
| Sequence (`sequence`) | F(n), n ∈ ℕ₀ | F_n ≡ F(n); constant subscripts are initial values |
| Matrix, vector, tensor (`matrix`; Phase 3) | A ∈ ℝ^{2×2} | comma indexing A_{i,j} |
| Field (`field`; Phase 3) | E(x, y, z): ℝ³ → ℝ³ | vector calculus, PDEs |
| Built-in | log_b, W_k, J_ν, ₚF_q, Γ, ζ | application by registered signature (§8) |

Matrix shapes stay syntactic in the symbol table; equality of symbolic dimensions is checked by the solver.

## 4. Grammar (canonical text: keywords plus LaTeX math)

```ebnf
problem      := row*
row          := decl_row | math_row
decl_row     := let_decl | var_decl | param_decl | func_decl | seq_decl | index_decl | matrix_decl | field_decl

let_decl     := "let" name ( "(" name_list ")" )? "=" math_expr
var_decl     := "var"   name_list guard* where_clause?
param_decl   := "param" name_list guard* where_clause?
func_decl    := "function" name "(" name_list ")" ( ":" domain "->" domain )?
seq_decl     := "sequence" name "(" name ( "in" int_domain )? ")" ( ":" "->" domain )?
index_decl   := "index" name_list ( "in" int_domain )?
matrix_decl  := "matrix" name_list "in" scalar_domain "^(" dim "×" dim ")"
field_decl   := "field" name "(" name_list ")" ":" domain "->" domain

name_list    := name ( "," name )*
guard        := "in" domain | ( ">" | ">=" | "<" | "<=" | "!=" ) const_expr
where_clause := "where" relation ( "," relation )*
scalar_domain:= "R" | "C" | "Q" | "Z" | "N0" | "N1"
int_domain   := "Z" | "N0" | "N1"
domain       := scalar_domain ( "^" dim )?
name         := a base letter or Greek letter, optional primes, optional upright text,
                optional subscript parts (labels or expressions, comma-separated)
                e.g. x, x₁, v_{\mathrm{max}}, \alpha_1, \Delta t (when declared), x'
```

Displayed as ∈, →, ≥, ≤, ≠, ℝ, ℂ, ℚ, ℤ, ℕ₀, ℕ≥1 and ×. ISO 80000-2 defines ℕ = {0, 1, 2, …}, and other conventions start at 1, so a bare ℕ is never stored: always ℕ₀ or ℕ≥1, also shown on chips.

## 5. Declaration semantics

- **Two passes, order-independent.** Pass 1 registers every declared name, the heads of `let`, `function` and `sequence`, and the guards. Pass 2 binds `let` bodies (checked acyclic), `where` clauses and math rows. A declaration in row 5 binds row 1.
- **Guards distribute:** `param mass, k > 0` puts the guard on both names. Relations between names in the header (`param a, b < c`) are rejected, with a hint to use `where` or a math row.
- **`where`:** `param a, b, c where a < c, b < c`; `var x, y in R where x^2 + y^2 <= 1`. The right side is bound in pass 2 like a math row and lowered to exactly the same conditions. It never declares anything implicitly.
- **No redeclaration:** `param k` and `var k` in one problem is an error pointing to both rows.
- **Local binders:** the variables of Σ, ∏, ∫ … d, lim, ∀, ∃ and of `let` parameters are local to their subtree and never collide with top-level names.
- **No recursive `let`:** `let f(x) = f(x − 1) + 1` is rejected with "declare `sequence f(n)` or `function f(x)` and write an equation row".
- **Solve-for defaults:** `var`, `function`, `sequence`, `matrix` and `field` are automatic targets, editable on chips. `param`, `let` and `index` never are.
- **Name collisions:**
  - a declared multi-letter name that splits into other declared names (mass with m, a and s) is an error;
  - shadowing a constant or built-in (e, π, i, sin) warns before binding.
- **Unused declarations** are dimmed with an "Unused" badge and a remove button, never deleted silently.

## 6. Binding order

1. **Explicit:** declaration rows and inline `@name`. They always shadow weak built-ins.
2. **Strong built-ins and operators:** log_b, Li_s, Γ, ζ, ₚF_q, sin/cos/tan/exp/ln, ∂, ′, upright d, Σ, ∏, lim, ∫ … dx.
3. **Inference across all rows** (§7), always recorded and shown on a chip.
4. **Weak built-ins** (W, J, Y, I, K, P, H, L, …): bound only when undeclared and the call matches the registered signature, with a chip.
5. **Defaults (visible, switchable):**
   - upright or constant subscripts on an undeclared base are part of a name (x₁, v_max);
   - commas separate multiple indices;
   - **adjacent undeclared letters are a product**, shown on the chip as "H·e·a·t (product)" with a one-click "make Heat one name". There is no "looks like a word" hint, because that would be a dictionary;
   - **an undeclared letter before brackets is a product** (a(x + 1) = 3), shown on a chip with a one-click switch to a function. A declared function is always applied.

## 7. Inference: visible defaults, never certainties

Each rule is a documented default with a chip, because real notation has counterexamples.

| Notation | Default | Known counterexample handled by the chip |
| --- | --- | --- |
| y′(t), y″, or y′ beside y | derivative; y is a function. With no argument (y′ = y), the independent variable is shown on a chip | x′ = x cos θ − y sin θ, where x′ is a rotated coordinate: one click makes it the name x′ |
| An operation in a subscript (a_{n+1}), or one base indexed by a Σ/∏ variable and another index | a sequence; constant subscripts are initial values; a bare base beside it is a conflict | never overrides an explicit `var n in R` |
| A letter bound by Σ/∏ | a local index | an outer `param k` is untouched |
| ∂u/∂x, ∂²u/∂x∂y, ∂_x u | partial derivatives | a standalone ∂Ω (a boundary) stays distinct |
| Italic dy/dx with d undeclared and used only in that pattern | a derivative | (d·y)/(d·x) by one click; `var d` overrides |
| Italic M dx + N dy = 0, a sum of terms times d⟨variable⟩ equal to 0, with at least two different differentials and d undeclared and unused elsewhere | a differential form | ax + by + dx = 0, where d is a coefficient: by one click |

## 8. Subscripts, compound symbols and the built-in registry

**Subscripts (ISO 80000-2):** upright subscripts are labels, italic subscripts are indices.
- **Italic v_{max} on an undeclared base,** with no spaces, operators or commas, reads as the name v_max, shown upright, with a chip ("split into m·a·x"). If any of m, a or x is declared in the problem, the reader asks instead.
- **Single-letter italic subscripts** (x_n, x_i) on an undeclared base are names, with a chip offering "make x a sequence".
- **Commas are the only multi-index form:**
  - A_{ij} on a declared matrix is an error with a fix to A_{i,j};
  - x_{1,2} on an undeclared base is a structured name.

**Δt:** Δ·t by default, with a chip "treat Δt as one variable" that writes `var \Delta t`.

**The registry** gives each built-in function:
- a strength (strong or weak);
- slot rules for pre-subscript, subscript and superscript;
- an arity.

**Initial entries:**
- log_b, Li_s, Γ, ζ (bound only before brackets), ₚF_q (a pre-subscript and a subscript);
- weak: W_k (branch), Bessel J/Y/I/K_ν, Legendre Pₙ and Pₙ^m, Hermite Hₙ, generalised Laguerre Lₙ^{(α)}.

**Collisions to register with signature matching:**
- harmonic numbers Hₙ (no argument) vs Hermite Hₙ(x);
- complete elliptic K(k) vs Bessel K_ν(x);
- elliptic E(k) vs a field E;
- Bernoulli Bₙ, Chebyshev Tₙ and Uₙ, Airy Ai and Bi.

**Superscripts and primes on function heads:**
- primes bind to the head before application (J_ν′(x) = d/dx J_ν(x));
- f^{(k)}(x) is the k-th derivative, except where the registry declares a parameter slot (Lₙ^{(α)}(x), shown on a chip);
- sin²(x) = (sin x)²;
- sin⁻¹(x) is arcsin, with a chip "switch to 1/sin";
- f²(x) on a declared function asks: (f(x))² or f(f(x))?

## 9. Differentials

- **Upright** d/dx, d²/dx², ∂/∂x and the editor's templates bind directly. Italic forms follow §7.
- **d/dx binds as a unary prefix**, tighter than relations and sums. This fixes today's "d/dx(x²) = 2" error.
- **Differential forms** (M dx + N dy = 0) are their own node and are never divided by dx while reading. Dividing loses solution curves such as vertical lines x = c along which N vanishes, which would be a partial answer.
- **Fractional derivatives (Phase 3)** name their convention:
  - Caputo, `{}_a^{C}D_t^{α}`;
  - Riemann–Liouville, `{}_a^{RL}D_t^{α}`;
  - the lower limit is shown on a chip;
  - a bare D^α y(t) asks which (Podlubny 1999).
- **Delay equations (Phase 3)** need no new syntax. With `function y(t)` and `param τ > 0`, y′(t) = −2y(t − τ) is evaluation at a shifted argument. History conditions use ∀t ∈ [−τ, 0]: y(t) = 1.

## 10. Editor

- **Declaration rows:** a keyword picker (let, var, param, function, sequence, index; field and matrix in Phase 3) followed by a MathLive field.
  - Slash commands (`/param`), or a keyword and a space at the start of an empty row, switch the row kind.
  - `param` and `var` rows have a `[+ where]` slot. Typing `where ` opens it.
- **MathLive stays the input box:**
  - its word-guessing smart mode stays off (the default);
  - its shortcut hook snaps a declared name into one token when the typed letters exactly equal a declared name;
  - bound multi-letter names render as a visible single token (upright or underlined);
  - templates cover upright derivatives, ∂, W_k, J_ν, Lₙ^{(α)}, ₚF_q and fractional derivatives.
- **Completion** (decision 5): prefix lookup in declared names, keywords and the registry; it appears after two or more letters, never for single letters, and closes with Escape.
- **The lightbulb (user decision, 2026-12-01):** readings are not printed under rows, so the page stays quiet.
  - A **yellow bulb** appears only on the row being edited, when that row contains a reading with an alternative.
  - A **blue bulb with a red wavy underline** under the exact symbol marks a problem that blocks solving. It shows on any row until fixed, and Solve waits.
  - Clicking the bulb, or Ctrl+., opens a menu with four kinds of line:
    - **reading** (✓, information: what was understood and the rule);
    - **switch** (⇄, the alternative reading, saved as a declaration and undoable);
    - **fix** (✎, problems only: rewrites the row so it has one reading);
    - **explain** (?, a card with the reason and the rule; changes nothing).
  - The menu holds only these fixed, deterministic actions; never AI. The Names chips remain the overview of every reading.
- **Lightbulb refinements (user decision, 2026-12-01, after an outside review of the mockups):**
  - **Distinct shapes for the two states.** Blocking problems use a red error badge, a different shape from the bulb so colour is not needed to tell them apart. Optional readings use the amber bulb. Both open the same menu.
  - **No layout shift.** A fixed-width gutter slot beside each row number holds the icon, so nothing moves when it appears.
  - **Keys:** Ctrl+. (Cmd+. on macOS) and Alt+Enter both open the menu. Ctrl+. alone is taken by the system emoji picker on GNOME/IBus Linux desktops.
  - **Clicking the underlined symbol** opens the menu too.
  - **Switches state their reach** ("adds `var xy`; affects rows 1 and 2"), and warn when the new name splits into names already in use.
  - **A switch's title matches its structure** (v_{m·a·x}, not v·m·a·x).
  - **Chips are strict:** what is in "Solve for" is an unknown; every other free name is a parameter.
- **Our own MathLive extension package (user decision, 2026-12-01):**
  - It is built on MathLive's public API first: shortcuts, keybindings, macros, the shortcut hook, layouts and element positions.
  - Underlines, bulbs and suggestion popups are drawn in our own overlay layer above the field, which is prototyped in Wave 0a before the page wiring.
  - Where internals are truly needed, all access sits in one small adapter file.
  - The MathLive version is pinned and upgraded deliberately, with tests that exercise every internal we touch. Missing hooks are requested upstream.
  - MathLive's source is never edited directly.
- **The problem checker (a linter):** binding-level diagnostics (errors, warnings, hints) are part of this shared layer, and Equation adds its own math-level diagnostics; see the [page features plan](../equation/equation-page-features.md).
- **Guards keep their constants as typed** (`param a > 1/2` is stored raw). The binder never reduces fractions, because fractions belong to each workspace.
- **Pasting LaTeX from papers** shows one review banner listing every inferred or ambiguous reading.

## 11. Representation and contract

- **Surface tree (lossless):** atoms keep their base, glyph style (italic, upright, text, Greek, blackboard bold), primes, pre-subscript, comma-separated subscript parts (labels or expressions) and superscript. Adjacent items keep their order in a juxtaposition node, and `@name` is its own node.
- **Bound problem:** symbols are interned ids with a display form (for lossless LaTeX: α₁, v_{\mathrm{max}}, θ), a kind, guards and an origin. The origin is one of: explicit declaration (row), inline `@name`, built-in, inferred (rule), or default (rule).
- **Result contract:** a `problemContext` with the canonical declarations, the bound symbols with their origins, and the binding notes recorded at solve time, for exact replay. This is a contract extension, approved when built.

## 12. Acceptance cases

1. **Every input in the handoff's measured table** gives the expected tree, symbols, origins and LaTeX round trip:
   - x_1 + x_2 = 3, v_{max}, T_{\text{room}}, θ² = 4, α_1 + 1 = 3;
   - a_{n+1} = 2a_n, F_{n+1} = F_n + F_{n−1}, Σ_{k=0}^n a_k, x_{1,2} = 0;
   - Heat = 2, \mathrm{Heat} = 2, Δt = 2;
   - M(a² + b²), f(x) = x², W_0(x) = 1, W_{−1}(x) = 1, J_ν(x) = 0, log₂(x) = 3;
   - dy/dx = y, upright d, d/dx(x²) = 2, ∂u/∂x = 0, M dx + N dy = 0, y′ = y, ∫ x dx.
2. **Shadowing:**
   - `param W_0; W_0(x − 1) = 0` is a product;
   - `param J; J_0(x) = 1` versus an undeclared J_0(x) = 1;
   - `param mass` with mass·x″(t) + k·x(t) = 0;
   - `param mass, m, a, s` is a collision error.
3. **Scope:**
   - a declaration in row 5 binding row 1;
   - an outer `param k > 0` with Σ_{k=0}^n a_k;
   - a recursive `let` rejected;
   - `param k` plus `var k` as a conflict naming both rows.
4. **Superscripts and inference:**
   - Lₙ^{(α)}(x) as a parameter;
   - J_ν′(x) as a derivative;
   - f²(x) on a declared function asks;
   - x′ = x cos θ − y sin θ switchable to a name;
   - a_n = 2b_n, b_n = a_n + 1 with and without `sequence` declarations.
5. **Phase 3 forward compatibility:**
   - `matrix A in R^(2×2)` with A_{i,j}, a typed refusal in Phase 2 Equation, while A_{ij} gets the comma fix;
   - the delay equation, a typed refusal in Phase 2;
   - a bare D^α y(t) asks for the convention.
6. **`where`:**
   - `param a, b, c where a < c, b < c` lowers like two math rows;
   - `param a, b where 0 < a < b` lowers to two conditions;
   - `param a, b < c` is rejected with the hint.
7. **Editor:**
   - smart mode off;
   - typing "Heat" undeclared never turns into text;
   - after `param mass > 0`, typing mass snaps to one token bound to the declared name.

## 13. Placement

Early in Phase 2's input work, before recurrences and ODEs need it. The surface tree and symbol model are fixed before any native-core design.

## 14. Prior art

- **Modelica:** typed parameters separate from equations.
- **Lean 4:** explicit `variable` scoping.
- **OpenMath 2.0, MathML 4:** presentation separate from content, explicit binders.
- **Mathematica:** a clear split between application and product.
- **Maple:** `PDEtools[declare]`, `assume`; we avoid its tilde-renamed symbols.
- **SymPy:** `Symbol`, `Function`, `IndexedBase`; we avoid flat names such as `x_1`.
- **Maxima:** `depends`, `declare`; we avoid global session state.

References:
- ISO 80000-2:2019;
- the OpenMath Standard 2.0 (2004);
- W3C MathML 4;
- the Modelica Language Specification 3.6 (2023);
- de Moura and Ullrich, CADE 28 (2021);
- Corless, Gonnet, Hare, Jeffrey and Knuth, Adv. Comput. Math. 5 (1996);
- the NIST Digital Library of Mathematical Functions;
- Podlubny, *Fractional Differential Equations* (1999).
