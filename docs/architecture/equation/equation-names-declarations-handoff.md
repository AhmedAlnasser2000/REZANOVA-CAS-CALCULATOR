# Names, Subscripts, Functions and Declarations — Design Handoff for Review

Date: 2026-12-01. Status: **a proposal for review; nothing here is decided.**

**Outcome (2026-12-01):** adopted after an outside review, with changes; the result is the [math input language specification](../input/math-input-language-spec.md). Written for outside reviewers (another AI or a person) who have **not** seen the repository. A mockup image of the proposed page is shared alongside this document.

We ask for an assessment of the proposal in §7, answers to the questions in §8, and alternatives where you know better ones, with real, checked citations.

## 1. Context

REZANOVA is an open-source mathematics workbench (TypeScript and React; browser, and Linux desktop through Tauri). Its **Equation** workspace is meant to be a universal solver. Phase 1 (done) covers:
- equations, inequalities and systems over ℝ and ℂ;
- parameters as exact case trees;
- ∧ ∨ ¬ and ∀/∃;
- answers exact and independently verified.

Later work adds many more kinds of object, **often in one problem**:

| When | Additions |
| --- | --- |
| Phase 2 | sequences and recurrences, linear ODEs, complex-valued functions, floors |
| Phase 3 | PDEs, delay, fractional, integral and functional equations, matrices, special functions |

**How input works today:**
1. The user types rows in a math editor (MathLive, LaTeX).
2. A **shared row reader** (Compute Engine) turns each row into a MathJSON tree.
3. Equation's core decides the problem.

Input reading is shared app infrastructure; mathematical meaning and logic belong to each workspace.

**Timing:** a native Rust core is under consideration, so the symbol model chosen here must be settled before that design.

## 2. Ground rules that apply

1. **Exact and verified answers.**
2. **No partial answers.**
3. **No silent guessing.** The reader never picks a meaning a notation could not certainly have. An ambiguity is shown to the user and resolved explicitly (part of the project's "no heuristics without approval" rule).
4. **No shared math logic between workspaces, and no copying.** Syntax may be shared; meaning is decided by each workspace's own code.
5. **New result structures need an approved contract extension.**

## 3. The problem, with evidence

Measured on the current reader and engine (2026-11-30):

| Typed | Read today as | Verdict |
| --- | --- | --- |
| x_1 + x_2 = 3, x_1 − x_2 = 1 | names x₁, x₂ | correct |
| x_{12}, x_n, x_i | one name each | correct |
| v_{max}, T_{\text{room}} | names, displayed as `\mathrm{v_max}` | display bug |
| θ² = 4 | the name θ, displayed as `\mathrm{theta}` | display bug |
| α_1 + 1 = 3 | the subscript is lost | wrong, refused |
| a_{n+1} = 2a_n | three unrelated names: a, a_n, n | wrong, refused |
| F_{n+1} = F_n + F_{n−1} | F, F_n, n | wrong, refused |
| Σ_{k=0}^{n} a_k | a_k as one name, k a separate name | wrong |
| x_{1,2} = 0 | a sequence | wrong error message |
| Heat = 2 | e·H·a·t (e read as the constant e) | silently a product |
| \mathrm{Heat} = 2 | the name Heat | correct |
| Δt = 2 | Δ·t | physics means one name |
| M(a² + b²) | the function M applied to an argument | wrong; must be typed M·(…) |
| f(x) = x² | the function f applied to x | correct only by luck |
| W_0(x) = 1 | an unknown function named `W_0` | wrong (Lambert W) |
| W_{−1}(x) = 1 | x · W₋₁, a product | wrong |
| J_ν(x) = 0 | an unknown function `J_nu` | wrong (Bessel) |
| log₂(x) = 3 | Log(x, 2) | correct |
| dy/dx = y | (d·y)/(d·x), with d a variable | wrong |
| \frac{\mathrm{d}y}{\mathrm{d}x} | a variable `d_upright` | wrong |
| d/dx (x²) = 2 | the relation swallowed inside the derivative | wrong, row error |
| ∂u/∂x = 0 | an error node | broken |
| M dx + N dy = 0 | an error node | broken |
| y′ = y | Prime(y) | correct |
| ∫ x dx | an integral with x bound | correct |
| {1, 2} | a set | correct |

## 4. Why notation alone cannot settle meaning

- **A subscript can mean four things:**
  1. part of a name (x₁, v_max);
  2. an index of a sequence (a_n, a_{n+1});
  3. a matrix or tensor entry (A_{i,j});
  4. a partial derivative in PDE notation (u_x).
- **Subscripted built-in functions:** the subscript may be a function's parameter or branch (log_b, W_k, J_ν, Pₙ, Li_s, ₚF_q).
- **f(x) versus M(x + 1):** a letter before parentheses may be an application or a product.
- **Differentials:** dy/dx, d²y/dx², ∂u/∂x, d/dx(…), ∫ … dx, M dx + N dy = 0, y′, ẏ.
- **Multi-letter names** (mass, Heat), **Greek letters**, and compound symbols (Δt).
- **Within Equation, one problem can mix all of these.** A delay equation y′(t) = −2·y(t − τ) needs y read as a function and τ as a parameter in the same row.

## 5. History

The previous engine (May 2026) had explicit named variables:
- `@name` or `var(name)`;
- a variables panel that inserted `@name`;
- adjacent letters stayed a product, with a hint ("did you mean @mass?");
- multi-letter names were never promoted silently.

## 6. The discussion so far

1. **A first proposal of notation rules:**
   - names by default;
   - sequences only when a subscript contains an operation;
   - derivatives never inferred from subscripts;
   - multi-letter names only by an explicit act;
   - Greek letters as names;
   - commas for multiple indices;
   - readings shown on editable chips.
2. **A reviewer raised five traps:**
   - subscripted built-in functions must bind before name rules;
   - labels versus expressions inside subscripts collide (v_{max} versus a_{2n} versus A_{ij});
   - sequences also arise from Σ/∏ binders, initial values and unshifted systems;
   - shared syntax versus workspace meaning;
   - declarations should override defaults.

   All five are confirmed by §3.
3. **The owner's correction:** "one binder per workspace" does not solve it. Equation is universal (functions, fields, linear algebra, delays, fractional operators, sequences, integration, differentials and inequalities can share one problem), so Equation needs **one universal binder**, which means **a type system**, and the owner proposed **our own syntax** for declarations.
4. **Brackets with special meanings were considered and rejected.** Every bracket already has mathematical meanings: ( ) for grouping, application and open intervals; [ ] for closed intervals and matrices; { } for sets, set-builder notation and cases; ⟨ ⟩ for inner products; | | for absolute values and determinants. Nested forms such as ([a, b]) occur naturally, and typeset math hides which bracket was typed.

## 7. The proposal

### 7.1 Two layers

1. **Math rows** stay natural typeset mathematics.
2. **Declaration rows** are a small typed language that states what names are. The binder reads math rows using those types.

The tradition is Lean's `variable (f : ℝ → ℝ)`, Modelica's typed declarations, SymPy's `Function('f')` and `Symbol('x', real=True)`, SageMath's `var` and `function`, Maxima's `depends` and `declare`, Maple's `assume`, and Mathematica's assumptions with `f[x]`.

### 7.2 The type system

| Type | Examples | Allows |
| --- | --- | --- |
| Scalar with a domain | x ∈ ℝ, z ∈ ℂ, k ∈ ℤ | arithmetic and relations |
| Parameter | a, τ | like a scalar; never an unknown |
| Index | n ∈ ℕ | subscripts, sums, products |
| Function (arity → result) | y: ℝ → ℝ, V: ℝ² → ℝ | **application only**: y(t − τ) is evaluation, never a product |
| Sequence | F: ℕ → ℝ | F_n ≡ F(n); constant subscripts are initial values |
| Vector, field, matrix | E: ℝ³ → ℝ³, A ∈ ℝ^{2×2} | components and indexing (A_{i,j}) |
| Name or label | mass, v_max, x₁ | a scalar with a longer name |

**Functions are first-class:** known functions (definitions), unknown functions (what ODE, PDE, delay, integral and functional equations solve for), and built-ins (including subscripted ones).

### 7.3 Declaration syntax (draft)

```
let V(x, y) = x² + y²          known function (a definition); also let c = 3
function y(t)                  unknown function of t (optionally y: ℝ → ℂ)
sequence F(n), n ∈ ℕ           F_n and F(n) both mean F at n
param τ > 0                    parameter with an assumption (replaces today's assumption rows)
index k ∈ ℤ                    integer index
name mass, g, v_max            names; afterwards "mass" typed as letters binds to the name
var x ∈ ℂ                      optional: an unknown with a domain (normally inferred)
field E(x, y, z): ℝ³ → ℝ³      Phase 3
matrix A ∈ ℝ^{2×2}             Phase 3
```

Examples:

```
param mass, k > 0
function x(t)
mass·x″(t) + k·x(t) = 0
x(0) = 1
x′(0) = 0
```

```
function y(t)
param τ > 0
y′(t) = −2·y(t − τ)            (Phase 3: a delay equation)
```

```
sequence F(n), n ∈ ℕ
F_{n+1} = F_n + F_{n−1}
F_0 = 0
F_1 = 1
```

### 7.4 Binding order (Equation's binder)

1. **Explicit:**
   - declaration rows;
   - `@name` inline (kept from the old engine);
   - definition rows (F(n) = …).
2. **Known operators and functions:** subscripted built-ins (log_b, W_k, J_ν, Pₙ, Li_s, ₚF_q), ∂, ′, d/dx, and the binders Σ, ∏, lim and ∫ … dx.
3. **Inference across all rows of the problem**, only from notation that has a single meaning:
   - y′ or y″ makes y a function of its variable;
   - an operation in a subscript (a_{n+1}) makes a sequence, and the same base's constant subscripts become initial values;
   - a letter bound by Σ/∏ is an index;
   - ∂ makes a partial derivative.
4. **Defaults:**
   - upright subscripts are labels, italic subscripts are indices (ISO 80000-2);
   - constant subscripts are names;
   - commas separate multiple indices (A_{i,j});
   - adjacent letters are a product, with a hint;
   - a letter before (…) is a product unless steps 1–3 made it a function.
5. **Every reading shown** on a chip, switchable. A switch writes a declaration, so History and replay reproduce it.

**Ambiguity is an error with a question** ("is M a function or a number?"), never a guess.

### 7.5 Differentials

| Notation | Proposed reading |
| --- | --- |
| y′, y″, y⁽ⁿ⁾ | Derivatives |
| dy/dx, d²y/dx² | A derivative when the d is upright, comes from the editor's derivative template, or the problem uses d only in that pattern; shown on a chip. A `d` declared as a variable overrides it |
| d/dx (…) | The operator applies to the bracket only |
| ∂u/∂x | Always a partial derivative |
| ∫ … dx | dx bound by the integral |
| M dx + N dy = 0 | Differentials (an ODE in differential form), by the same rule, with a chip |
| u_x as ∂u/∂x | Never by default; an explicit opt-in for PDEs |

### 7.6 Editor and interface

- **Declaration rows are a separate row kind**, not words typed into the math editor (words there become italic products).
  - Proposed form: a **keyword picker** (let, function, sequence, param, index, name; field and matrix later) followed by a math field.
  - It is stored as the canonical text of §7.3, so it can be copied, saved and replayed.
  - The variables panel and the chips edit the same declarations.
- **Once declared, names are typed naturally** ("mass" binds to the declared name).
- **Keywords are English**, as in programming languages, also in the Arabic interface.
- **Chips show each name's type** (for example "x: function of t", "mass: parameter > 0").

### 7.7 Architecture

- **Shared:** the row reader and the declaration grammar (syntax only). They produce a neutral tree with structured names: base, subscript parts, and style (italic, upright, Greek, text).
- **Equation's own:** the binder and type checker, complete for everything Equation handles. Other workspaces bind the subset they need.
- **Contract:** declarations are recorded with the problem in the result contract (an extension needing approval) and in History.
- **Phasing:** early in Phase 2's input work, before sequences (recurrences) and ODEs need it, and before a Rust core's symbol model is designed.

## 8. Questions for reviewers

1. **The foundation.** Is a type system with a declaration layer the right foundation for a universal solver's input? What would you change, and are there better models (sorts, dependent types, schemas)?
2. **The syntax.** Keywords, grammar and domain notation (ℝ², ℕ, function signatures), definitions versus unknowns, scope across rows, shadowing, order independence. Please propose a concrete grammar if you would change ours.
3. **Inference.** Which inferences are safe, meaning certain from notation alone? Please challenge each one in §7.4 step 3 and §7.5.
4. **Subscripts.** Is ISO 80000-2 (upright labels, italic indices) the right default? What should an italic multi-letter subscript (v_{max}) mean by default? Are commas acceptable as the only multi-index form?
5. **Subscripted built-in functions.** How should a registry and its precedence work (log_b, W_k, J_ν, Pₙ, Lₙ^{(α)}, Li_s, ₚF_q), including functions with both subscripts and superscripts?
6. **Differentials.** Upright d only, or the structural rule with a chip? Differential forms (M dx + N dy = 0)? Notation for fractional derivatives (D^α, Caputo versus Riemann–Liouville) and for delays?
7. **Editor UX.** A keyword picker plus math field, or free-text declaration rows with autocomplete? How should errors teach the language?
8. **Representation.** Structured names and their mapping to MathJSON (whose convention spells some subscripted names as one symbol, such as `x_1`), and to LaTeX output.
9. **Prior art.** How do Lean/Mathlib, Modelica, Mathematica, Maple (including `PDEtools[declare]`), SymPy, SageMath, Maxima and Compute Engine handle these cases, and what did they get wrong?
10. **Risks.** Where will this fail users, and how can each failure be kept visible rather than silent?

## 9. Please do not propose

- silent guessing of meaning, including dictionaries of words;
- shared or copied math logic between workspaces;
- partial answers;
- bracket meta-meanings (considered and rejected in §6; argue against that if you disagree, but say why).
