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
   - **Narrowed (user decision, 2026-12-03; §16.1):** declared input means the same everywhere. Undeclared input is read by the workspace's default profile, and each such reading stays a visible, switchable default.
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
              | constant_decl

let_decl     := "let" name ( "(" name_list ")" )? "=" math_expr
var_decl     := "var"   name_list guard* where_clause?
param_decl   := "param" name_list guard* where_clause?
func_decl    := "function" name "(" name_list ")" ( ":" domain "->" domain )?
seq_decl     := "sequence" name "(" name ( "in" int_domain )? ")" ( ":" "->" domain )?
index_decl   := "index" name_list ( "in" int_domain )?
matrix_decl  := "matrix" name_list "in" scalar_domain "^(" dim "×" dim ")"
field_decl   := "field" name "(" name_list ")" ":" domain "->" domain
constant_decl:= "constant" name ":" meaning_id          (W0A-8; "constant" name "=" expr is reserved for the units work)
meaning_id   := an id of the meaning registry: a mathematical or physical constant (§15)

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
- **Solve-for defaults:** `var`, `function`, `sequence`, `matrix` and `field` are automatic targets, editable on chips. `param`, `let`, `index` and `constant` never are.
- **`constant` rows (W0A-8, 2026-12-03):** `constant q: elementary-charge` names a constant of the meaning registry in the whole problem (§15). Any name may take any mathematical or physical constant, never infinity, a number set or a plain name; the name is another name of the constant's one symbol, so a token for the same constant is the same object. The row holds one name, with no guards, primes or `where`.
- **Name collisions:**
  - a declared multi-letter name that splits into other declared names (mass with m, a and s) is an error;
  - shadowing a constant or built-in (e, π, i, sin) warns before binding.
- **Unused declarations** are dimmed with an "Unused" badge and a remove button, never deleted silently.

## 6. Binding order

1. **Explicit:** declaration rows (`constant` rows included) and inline `@name`. They always shadow weak built-ins. A meaning token on one occurrence beats a `constant` row, and an upright `\mathrm{e}` is always Euler's number.
2. **Strong built-ins and operators:** log_b, Li_s, Γ, ζ, ₚF_q, sin/cos/tan/exp/ln, a plain log (natural, §15), lg and lb, ∂, ′, upright d, Σ, ∏, lim, ∫ … dx.
3. **Inference across all rows** (§7), always recorded and shown on a chip.
4. **Weak built-ins** (W, J, Y, I, K, P, H, L, …): bound only when inserted from the palette or a template, declared, or chosen with the switch on a product's chip (user decision, 2026-12-01, after an outside review). Typed by hand and undeclared, they follow the defaults below, so a physics formula such as I = I₀(e^{eV/(kT)} − 1) or L = L₀(1 + αΔT) reads correctly.
5. **Defaults (visible, switchable):**
   - upright or constant subscripts on an undeclared base are part of a name (x₁, v_max);
   - commas separate multiple indices;
   - **adjacent undeclared letters are a product**, shown on the chip as "H·e·a·t (product)" with a one-click "make Heat one name". There is no "looks like a word" hint, because that would be a dictionary;
   - **an undeclared letter before brackets is a product** (a(x + 1) = 3), shown on a chip with a one-click switch to a function. A declared function is always applied.
   - **the same holds with a subscript:** an undeclared I₀(…), J₀(…), P₀(…), K_p(…), H₀(…), L₀(…), Y₀(…) or W₀(…) is a product, with a one-click switch such as "read as Bessel I₀". This applies uniformly, W included.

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
- **Italic v_{max} on an undeclared base,** with no spaces, operators or commas, reads as the name v_max, shown with an italic base and an upright label (v_{\mathrm{max}}), with a chip ("split into m·a·x"). If any of m, a or x is declared in the problem, the reader asks instead.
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
- the logarithms: ln; a plain log, which is the natural logarithm by default (§15); ISO 80000-2's lg (base 10) and lb (base 2);
- weak: W_k (branch), Bessel J/Y/I/K_ν, Legendre Pₙ and Pₙ^m, Hermite Hₙ, generalised Laguerre Lₙ^{(α)}. They bind through the palette, templates, declarations or the switch (§6).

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
  - bound multi-letter names render as one joined **italic** token (mass), never upright: upright is reserved for constants, operators, subscript labels and future units (user decision, 2026-12-01; §15);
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
- **The meaning menu** (§15): clicking a letter, or Ctrl+. on it, shows its meaning and offers others, with a scope.
- **The keypad's log key** is relabelled log₁₀ and inserts `\log_{10}`, because a plain log means the natural logarithm (§15). Planned for Wave 0b (`src/lib/virtual-keyboard/catalog.ts`).
- **Guards keep their constants as typed** (`param a > 1/2` is stored raw). The binder never reduces fractions, because fractions belong to each workspace.
- **Pasting LaTeX from papers** shows one review banner listing every inferred or ambiguous reading.

## 11. Representation and contract

- **Surface tree (lossless):** atoms keep their base, glyph style (italic, upright, text, Greek, blackboard bold), primes, pre-subscript, comma-separated subscript parts (labels or expressions) and superscript. Adjacent items keep their order in a juxtaposition node, and `@name` is its own node.
- **Meanings stored inside the symbol (user decision, 2026-12-01):** a meaning chosen for one occurrence is stored in that token's own LaTeX, never as a position such as "row 2, 2nd e":
  - Euler's number is `\mathrm{e}`;
  - another meaning is `\htmlData{sym=<id>}{e}`, which MathLive 0.108.3 supports;
  - a function inserted from the palette or a template uses the same mechanism.

  This survives editing, moving, copy and paste, undo and LaTeX round trips. Retyping a letter returns it to its default.
- **`constant` rows store the meaning's id** (`constant e: elementary-charge`), the same id tokens store, never its displayed name. Ids are permanent: new ones are added, none is renamed (W0A-8, after the outside review).
- **Bound problem:** symbols are interned ids with a display form (for lossless LaTeX: α₁, v_{\mathrm{max}}, θ), a kind, guards and an origin. The origin is one of: explicit declaration (row), inline `@name`, built-in, inferred (rule), or default (rule).
- **Result contract:** a `problemContext` with the canonical declarations, the bound symbols with their origins, and the binding notes recorded at solve time, for exact replay. This is a contract extension, approved when built.

## 12. Acceptance cases

1. **Every input in the handoff's measured table** gives the expected tree, symbols, origins and LaTeX round trip:
   - x_1 + x_2 = 3, v_{max}, T_{\text{room}}, θ² = 4, α_1 + 1 = 3;
   - a_{n+1} = 2a_n, F_{n+1} = F_n + F_{n−1}, Σ_{k=0}^n a_k, x_{1,2} = 0;
   - Heat = 2, \mathrm{Heat} = 2, Δt = 2;
   - M(a² + b²), f(x) = x², W_0(x) = 1, W_{−1}(x) = 1, J_ν(x) = 0, log₂(x) = 3;
   - dy/dx = y, upright d, d/dx(x²) = 2, ∂u/∂x = 0, M dx + N dy = 0, y′ = y, ∫ x dx.
   - **Amended 2026-12-01 (§6, §15):**
     - W_0(x) = 1, W_{−1}(x) = 1 and J_ν(x) = 0 typed by hand are products with a switch; inserted from a template they are Lambert W and Bessel J;
     - \mathrm{Heat} = 2 reads as the one name Heat, shown italic, with a chip.
2. **Shadowing:**
   - `param W_0; W_0(x − 1) = 0` is a product;
   - `param J; J_0(x) = 1`, an undeclared J_0(x) = 1 typed by hand (both products), and J_0(x) = 1 from a template (Bessel J₀);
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
8. **Symbol meanings and angles (§15):**
   - F·r² = k·e²: e is Euler's number on a dashed chip, shown upright; its menu offers the elementary charge and a plain name.
   - `param I_0, k, T > 0` with I = I₀(e^{eV/(kT)} − 1), the 2nd e set to the elementary charge for that occurrence:
     - Euler's e is upright and the charge italic, with the two-meanings hint;
     - V = (kT/e)·ln(I/I₀ + 1) when I > −I₀, and no solution when I ≤ −I₀.
   - The same row without `param I_0`: I₀(…) is a product with a switch.
   - ½·k·x² = ½·k·T with the 2nd k set to Boltzmann's constant: the menu's top action rewrites it as k_B; kept bare, it gets a marker, and the answer still prints x = ±√(k_B·T/k) with a footnote.
   - E = m·c², solve for m: c is a plain parameter; m = E/c² when c ≠ 0, with the c = 0 cases.
   - log x = 2: x = e² (natural log), printed as ln in the answer; log₁₀ x = 2 and lg x = 2: x = 100; lb x = 3: x = 8.
   - sin 30° + cos(π/3) = 1 exactly.
   - sin((x + 5)°) = ½: x = 25 + 360k or x = 145 + 360k, k ∈ ℤ. Showing x in degrees is allowed, with a hint.
   - (2x + 10)° + (3x − 20)° = 180°: x = 38.
   - sin(x + 5°) = ½: the partial-degree hint; as written, x = 5π/36 + 2πk or x = 29π/36 + 2πk.
   - sin θ = ½ and 0° ≤ θ < 360°, θ answered in degrees: θ = 30° or θ = 150°.
   - sin θ = 1/3 and 0° ≤ θ ≤ 90°, answered in degrees: θ = ((180/π)·arcsin(1/3))°, shown with ≈ 19.47°.
   - x²°: an error with two fixes; 1/2°: a hint with two fixes; (arcsin x)°: a hint.
   - 30°15′ = 121π/720, and −30°15′ = −121π/720 (one number, not (−30°) + 15′).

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

## 15. Symbol meanings and angles (user decisions, 2026-12-01)

Sources:
- the [symbol meanings handoff](symbol-meanings-handoff.md);
- an outside review (Gemini, 2026-12-01);
- the user's decisions.

The same letter means different things across subjects (e: Euler's number or the elementary charge; k: an index, Boltzmann's constant, a spring constant). It can mean both inside one expression: the diode equation I = I₀(e^{eV/(kT)} − 1).

**No subject mode.**
- There is no Mathematics/Physics/Chemistry switch. Meanings live inside each problem, so the same rows give the same answer for everyone, in History and in replay.
- Chemistry notation (formulas, reactions) is not part of Equation.

**Fixed, quiet defaults:**
- e is Euler's number, i is the imaginary unit, and π is pi;
- a plain log is the natural logarithm;
- trigonometric arguments are in radians;
- every other letter is a plain name.

Defaults never raise the amber bulb. Each default that occurs is listed as a dashed Names chip (for example "log · natural log · default"). Answers always print ln, log₁₀ or log₂, never a bare log.

**Meanings belong to occurrences.** Clicking a letter, or Ctrl+. on it, opens its meaning menu. A meaning is applied to one of three scopes:
- this occurrence;
- every occurrence in this row, as a one-time action that marks the occurrences present at that moment (no row rule is stored, so splitting or merging rows breaks nothing);
- the whole problem, which writes a `constant` declaration row (`constant e: elementary-charge`; W0A-8, user decision 2026-12-03).

The narrowest scope wins: occurrence, then problem, then default. There is no limit on how many meanings one letter has in a problem, and no remembered choices across problems. Meanings are stored inside the token (§11).

**`constant` rows** (W0A-8; user decisions 2026-12-03 after an outside review, [review outcome](constant-row-review-outcome.md)):
- **Any name may take any constant.** Conventional symbols (ISO 80000-2's i and j, CODATA's c and c₀, N_A and L, common q for the elementary charge, k_B) only order the suggestions and decide a quiet note (a hint) on an unusual pair such as `constant x: pi`.
- **The meaning slot** is typed with IDE-style suggestions or picked from a ▾ list; it shows the name and stores the id. An unknown meaning is an error with the closest constants as fixes.
- **Not constants:** infinity, the number sets and a plain name (that is `var` or `param`).
- **Checks:**
  - one constant under two names (two rows; a row and a token; `constant j: imaginary-i` beside a plain i): a warning, with fixes that write the declared name or make the other one a plain name;
  - a plain e declared as something else (`constant`, `var`, `param`) raised to a power whose exponent holds a letter (e^{eV/(kT)}): a warning, with "make this e Euler's number" and, for a `constant` row, "rename the constant to q". e² never warns (Coulomb's law, 1 − e²);
  - a `constant` row giving e, i or π another meaning: a hint, not the shadowing warning, since the choice is deliberate.
- **Answers** (W0C): they print the declared name (q, j), with its meaning on the chip; two meanings of one glyph still never print alike.
- **History** is not wired yet: it is being rebuilt and designed separately (user, 2026-12-03). The saved form (the id) is ready for it.

**Telling meanings apart:**
- **Upright and italic.** Euler's e is always shown upright, as typed and in answers (ISO 80000-2 prints mathematical constants upright). Other meanings stay italic, and copied LaTeX keeps the difference.
- **Two meanings of one italic letter** (k and k):
  - the menu's top action is "write it as k_B", which rewrites that occurrence;
  - a bare letter with an underline marker, a hover label and its own chip remains possible;
  - answers never print two different objects that look the same: they use the constant's own symbol (k_B) or k₁ and k₂, with a one-line footnote, and copied LaTeX is disambiguated the same way.
- **A hint** reports "e has two meanings in this problem"; it never blocks.
- A meaning chosen from the menu is deliberate, so the shadowing warning becomes a quiet note on its declaration row.

**Named constants:**
- Constants stay symbols in answers, and their known sign (e > 0) removes impossible cases.
- Numeric values are not substituted until the units infrastructure exists. It is specified in the [units and dimensions specification](units-dimensions-spec.md) (decided 2026-12-01):
  - "Substitute values" alone decides whether constants become numbers;
  - Exact, Decimal and Both only change how numbers are written (two independent controls, revised 2026-12-02).
- Exact values follow the 2019 SI definitions. Measured values follow CODATA 2022 (Mohr, Newell, Taylor and Tiesinga, *Rev. Mod. Phys.* 97, 025002, 2025), with the edition stamped in the result so replay never changes.

**Single letters before brackets.** An undeclared single letter, with or without a subscript, before brackets is a product with a switch (§6). Special functions bind through the palette, templates, declarations or that switch.

**Upright is reserved** for constants, operators, subscript labels and future units. Declared multi-letter names are italic (§10).

**Angles:**
- **° means "multiply by π/180"** (SI Brochure, 9th edition, Table 8). It applies to whatever it is attached to: a number (30°), a letter (x°) or a bracket ((x + 5)°). Degrees and radians mix freely in one problem and in one row.
- **A trigonometric argument with no ° is in radians.** Clicking a bare number inside sin offers "make it 30°" for that number only.
- **D°M′S″ is one number:** −30°15′ = −30.25°. ′ and ″ after a number are arcminutes and arcseconds; ′ after a letter is a derivative.
- **The answer unit is chosen per unknown,** on its Solve-for chip: radians by default, never switched automatically because the problem uses °.
  - Exact degree answers keep ° in the mathematics, so they verify by substitution: θ = ((180/π)·arcsin(1/3))°.
  - An unknown that already counts degrees (x in (x + 5)°) may still be shown in degrees, with a hint.
- **No grads.** The app's global degrees/radians/grads setting never affects Equation.

**Problem-checker rules** (see the [page features plan](../equation/equation-page-features.md) §1):
- two meanings of one letter (hint);
- ° covering only part of a sum inside a trigonometric argument (hint, with the fix (x + 5)°);
- ° on a power (error, two fixes);
- a slash fraction before ° (hint, two fixes);
- ° on an inverse-trigonometric result (hint);
- degrees chosen for an unknown that already counts degrees (hint).

**Placement:**
- The meaning menu, the in-token storage and the rules come with the input language (Wave 0a–0b).
- The Wave 0a MathLive prototype checks that Backspace deletes a marked letter cleanly and that typing just after one does not enter the marker.
- Wave 0 also reserves unit tokens in the parser and the surface tree, and fixes the unit registry's format ([units and dimensions specification](units-dimensions-spec.md) §13).

## 16. Graphing's requirements (recorded 2026-12-03)

Status: **requirements only; not designed, not built, and not part of W0A-4.** The user approved recording them here (2026-12-03). They say what Graphing needs from the shared reader and binder. Nothing in §1–§15 changes for Equation. Each item gets its own design, and the user's approval, when its turn comes.

Sources:
- the user's Graphing decisions of 2026-12-02 and 2026-12-03 (`.memory/decisions.md`);
- the [Graphing research handoff](../graphing/graphing-research-handoff.md);
- Desmos's input conventions, which Graphing follows as a strong default that may be broken where there is a reason (user decision, 2026-12-02).

### 16.1 Default profiles (user decision, 2026-12-03)

- **One grammar, one binder, one contract.** A *default profile* is a named, versioned table that picks one reading for each default rule of §6 (item 5), §7 and §15.
- **A profile is data, not a second language.** It cannot add a rule, a keyword or a grammar form. It never overrides a declaration row, an inline `@name` or a chosen meaning.
- **One profile per workspace:** `equation` (today's defaults, unchanged) and `graphing` (§16.2).
- **Every reading a profile makes is still a visible default:** it has a chip and a switch, and its origin is `default` with its rule.
- **Replay stays exact:** the bound problem records the profile's name and version.
- **Moving rows between workspaces** first writes the applied defaults out as declaration rows, so a row never changes meaning in transit.
- **Contract:** `bind` takes no options today, and version 1 of the rows contract refuses unknown keys. A profile therefore arrives with a new version of both contracts.
- **Open (not decided): how a profile is customised.** The proposal under discussion: by occurrence, by row and by graph, stored inside the saved graph, and never by user account or app setting (§15 already rules out choices remembered across problems).

### 16.2 The `graphing` profile: where it differs from `equation`

| Input (names undeclared) | `equation` | `graphing` |
| --- | --- | --- |
| `f(x) = x²`: one letter, then bracketed plain letters, then `=` | the product f·x, with a switch to a function | defines the function f, as `let f(x) = x²` would; a switch reads it as a relation instead |
| `a = 2`: one name on the left, no coordinate letter on the right | an equation in a | defines a, as `let a = 2` would; a literal number gets a slider |
| x, y; r, θ; t | plain names | the plot's coordinates: x and y Cartesian, r and θ polar, t a curve's parameter. A declaration overrides this. |
| z | a plain name | set by the graph's mode (complex variable, or third coordinate in 3D); to be designed |
| any other free letter | a parameter, on a chip | an undefined name: the row waits and offers "add slider", which writes a definition |
| the angle unit inside sin, cos, … | radians, fixed | open: Desmos has a per-graph radians/degrees setting |
| a plain `log` | the natural logarithm | open: Desmos reads `log` as base 10, which conflicts with §15 |

### 16.3 Kinds and forms Graphing needs (grammar and kinds, the same in every profile)

Written in Desmos's forms where it has one; the exact forms are decided at design time.

- **Lists:**
  - literals `[1, 2, 3]` and ranges `[1...10]`, `[0, 0.5...3]`;
  - indexing `L[2]`, slices `L[2...4]`, filters `L[L > 0]`, and length;
  - comprehensions `[n² for n = [1...5]]`;
  - scalar operations and functions applied element by element;
  - a list where a number is expected plots one curve or point per element.
- **Points and tuples:**
  - `(a, b)` and `(a, b, c)`, components `P.x` and `P.y`, and arithmetic on points;
  - a point whose components use the curve parameter is a parametric curve;
  - it must be told apart from grouping and from the open interval `(a, b)`, which the reader already has as a node.
- **Conditions in braces:**
  - a restriction, `y = x² {0 < x < 1}`;
  - a piecewise value, `{x < 0: −x, x}`, beside the `cases` environment;
  - both lower to the same conditions as `where` and the existing `restricted` node.
- **Ranges for parameters:** bounds and a step for a slider or a curve parameter, such as `param a in [0, 10]` and `0 ≤ t ≤ 2π`. Today a guard's domain is a number set only.
- **Relations as rows:** an equation in x and y (an implicit curve), an inequality (a region), and chains such as `0 < y < x²`.
- **Coordinate systems:** polar `r = f(θ)`, parametric curves, complex maps `w = f(z)`, and 3D surfaces `z = f(x, y)` with triples.
- **Data:** a subscripted name bound to a list (`x₁ = [1, 2, 3]`), and a table as lists by column.
- **Slope fields:** `y′ = f(x, y)` is already a derivative by §7; plotting it as a slope field is Graphing's own step.
- **Statistics:** probability distributions enter through the built-in registry (§8). Whether data statistics and regression (Desmos's `y₁ ~ m·x₁ + b`) are included is open.
- **Time:** a reserved name for a graph-wide time variable, for animation; to be designed.

### 16.4 Consequences

- **Graphing reads through this parser.** Its kernel moves to Rust and takes the bound problem (`AGENTS.md`, Native core). Compute Engine then leaves Graphing as it leaves Equation (decision 3 left the other workspaces open); the user confirms this when it is designed.
- **Refusals stay with the workspace** (decision 2): Graphing gives a typed refusal for a kind it cannot plot, and Equation for a list or a point it cannot solve with.
- **The syntax principle** (user, 2026-12-02): the simple case is as easy as in Desmos, declaration rows are the path for power users, and an advanced form never makes the simple case harder.
- **Order by prerequisite:** the profile mechanism and its contract version come first; lists and points next; the other forms after them.
