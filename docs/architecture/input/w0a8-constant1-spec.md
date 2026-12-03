# W0A-8 CONSTANT1 — The `constant` Declaration Row

Date: 2026-12-03. **Built.**

This gate adds the `constant` declaration row to the [math input language](math-input-language-spec.md) (§4, §5, §6, §11, §15) before W0B-1 wires the overlay into the Equation page.

It came out of W0A-5 part 5b. The meaning menu's "every e in the problem" wrote a token into each e present at that moment, while §15 says the problem scope writes a declaration row, and the language had none for a letter's meaning. The design went to an outside review (Gemini; [handoff](constant-row-handoff.md), [outcome](constant-row-review-outcome.md)).

## 1. Decisions (user, 2026-12-03)

- **The problem scope writes a declaration row,** as §15 says, built before W0B-1.
- **The keyword is `constant`.** One pull request covers the reader, the binder, the contract and the prototype.
- **The meaning slot** is typed with IDE-style suggestions, plus a ▾ list.
- **Adopted from the review:**
  - any name may take any constant (option C), the conventional symbols listed first, with a quiet note on an unusual pair;
  - one validity rule for tokens and rows;
  - constants only;
  - the stable id saved;
  - the conflict rules, and the j and i warning;
  - answers print the declared name (W0C);
  - the grammar `constant name: id`, with `=` reserved for the units work.
- **Changed from the review:**
  - the e-power warning fires only when the exponent holds a letter (never for e², as in Coulomb's law or 1 − e²);
  - infinity is left out;
  - our own ids (`gas-constant`, `name`);
  - quiet notes are hints, since the reader has no "info" level.
- **History is deferred:** nothing is wired into History storage or replay. History is being rebuilt with its own design discussion; the saved form (the id) is ready for it. Replay is fine.
- **5b's other two choices:** a click opens a menu only on an underlined symbol; titles holding LaTeX are rendered as math by W0B-1.

## 2. The language

```text
constant_decl := "constant" name ":" meaning_id
               | "constant" name "=" expr            (reserved for the units work: a typed error today)
```

- **One name per row:** a letter or Greek letter with an optional subscript, or a multi-letter name. Several names, guards, primes and `where` are refused.
- **The meaning field** is read as written; whether it names a constant is the binder's. The canonical text is `constant e: elementary-charge`.
- **What it takes:** mathematical constants (Euler's number, the imaginary unit, pi) and the 12 physical constants. It refuses infinity, the number sets and "a plain name" (that is `var` or `param`).
- **Meaning:**
  - problem scope, registered in pass 1, so the row may sit anywhere;
  - never a Solve-for target;
  - the name is another key of the constant's one symbol, so a token for the same constant is the same object, and the symbol shows the declared name.
- **Precedence:** a token on one occurrence, then the row, then the default. An upright `\mathrm{e}` is always Euler's number.
- **Conventional symbols** (`crates/rezanova-input/src/bind/meanings.rs`):

| Constant | Symbols |
| --- | --- |
| Euler's number | e |
| the imaginary unit | i, j |
| pi | π |
| the elementary charge | e, q, q_e |
| Boltzmann's constant | k, k_B |
| the speed of light | c, c₀ |
| Planck's constant | h |
| the reduced Planck constant | ħ |
| Avogadro's constant | N_A, L |
| the molar gas constant | R |
| Faraday's constant | F |
| the gravitational constant | G |
| the electron mass | m_e |
| the vacuum permittivity | ε₀ |
| the vacuum permeability | μ₀ |

- **The review's R_m** for the gas constant is left out until a source confirms it.
- **The table also gives the meaning menu its alternatives,** so j offers the imaginary unit and q the elementary charge.

**Rules:**

| Rule (id) | Level | Fixes |
| --- | --- | --- |
| `unknown-meaning`, on the meaning field | error | up to three closest constants (exact name or id, then every word written, then two edits away) |
| `not-a-constant` | error | for a plain name: `var` or `param` |
| `redeclared` (a different meaning, or `constant` beside `var`, `param` or `let`) | error | go to the first |
| `duplicate-constant` | warning | remove the duplicate |
| `constant-two-names` | warning | write the declared name (every occurrence of the other); for a default letter, also `var` or `param` it |
| `e-power` | warning | make this e Euler's number; for a `constant` row, rename the constant to its next free conventional symbol (q), rewriting its other plain e's |
| `constant-shadows` | hint | — |
| `unusual-symbol` | hint | — |

**The meaning menu:**
- **A declared constant:** each occurrence has a `declared-meaning` reading ("e · the elementary charge · row 1"), with "this occurrence" switches to the glyph's other constants.
  - There is no plain-name switch there: a plain-name token on a letter that a `constant` row declares still finds the row.
- **A default (e, i, π):** each constant alternative gains "… (every e in the problem)", which adds the `constant` row.

## 3. Contract version 2

- **Rows in:** a declaration row gains `meaning`, accepted on `constant` rows only. A location's `field` may be `"meaning"`.
- **Positions:** UTF-16 positions are kept per row and field, three fields.
- **Rows written in fixes** always carry `where` and `meaning` (`null` when absent).
- **A third document,** `rezanova-input/meanings`, comes from the new export `ri_meanings()`. For every meaning it gives the id, kind, name, own symbol, conventional symbols, and whether `constant` takes it. The page builds its suggestions from it, so the registry has no TypeScript copy.
- **The version moves to 2 everywhere:**
  - the Rust reader and writer;
  - `ri_version()`;
  - `tools/input-wasm-check.mjs`;
  - the TypeScript decoder (`tools/input-parity/contract.ts`, with `decodeMeanings`);
  - the seam-1 tool and the prototype.
- **The pinned corpus digest** changed with the version and the new switch. The row, read and blocked counts are unchanged, and so are seam 1's classes (1,397 same, 0 unexplained).

## 4. The package and the prototype

- **`src/lib/mathlive-ext/overlay/meaning-search.ts`** (product code for W0B-1):
  - constants only;
  - the symbol's conventional ones first;
  - with text, every word must begin a word of the name or id, and an exact name or id comes first.
- **`src/lib/mathlive-ext/adapter.ts`**, the package's one access to MathLive internals (§10):
  - MathLive caches `getElementInfo` boxes until it renders again, so a field that moved without a new render (a row above grew; the layout went to one column) drew its marks where the symbols used to be;
  - the overlay now clears that cache before it reads the boxes;
  - a Playwright check fails without it.
- **The prototype** (`prototypes/mathlive/`):
  - a `constant` row has a name field and a meaning slot (`meaning-slot.ts`): a combobox showing the name and storing the id, with Tab or Enter, the arrows, Escape, the ▾ list, and the wavy underline for a problem in the slot;
  - the Names panel gains Constants chips ("q · the elementary charge");
  - the meaning menu's problem scope is the binder's own switch;
  - "More constants…" writes a token with any constant for one occurrence;
  - new samples: j for the imaginary unit, the diode with q and k, the diode with constant e (the trap), Coulomb with constant e, an unusual pair;
  - the private link is updated in place.

## 5. Evidence

- **Rust** (`npm run test:rust-core`):
  - `tests/declarations.rs` covers the parser: the forms, the canonical text, the refusals;
  - `tests/constants.rs` (9 tests), with every fix and switch checked by binding its rows again:
    - the review's fixtures with our ids;
    - Coulomb's e² clean;
    - infinity, sets and a plain name refused;
    - both orders of `param` with `constant`;
    - unknown meanings;
    - the menu's problem scope;
  - `tests/contract.rs`: the meaning field's UTF-16 positions and the added row's shape;
  - the sweeps gain `constant` rows;
  - the WebAssembly check runs both builds, the meanings document included.
- **Seam 1** (`npm run report:input-seam1`): 0 unexplained, the counts unchanged.
- **Unit tests** (`src/lib/mathlive-ext`, 15).
- **Playwright** (`npm run test:mathlive-ext`, 31 checks), including 7 new ones:
  - the slot suggesting and storing the id;
  - ▾;
  - an unknown meaning and its fix;
  - the menu's problem scope with Undo;
  - j beside i;
  - the e-power fix and Coulomb clean;
  - the Constants chips;
  - plus marks following a moved field, and a model check for the meaning field.
- **The published page** binds the `constant` samples in claude.ai's viewer.
- **Mutation checks**, each caught:

| Mutation | Caught by |
| --- | --- |
| the declared constant ignored (the default wins) | 6 Rust tests |
| a number exponent counted as a letter (Coulomb warns) | 2 Rust tests |
| meaning-field positions written in UTF-8 | 1 contract test |
| the two-names rule skipping defaults | 1 Rust test |
| the slot storing the name instead of the id | 1 Playwright check |
| the adapter not clearing MathLive's cache | 1 Playwright check |

## 6. Next

W0B-1 WIRING1 puts the overlay, the side panel and `constant` rows on the Equation page.
