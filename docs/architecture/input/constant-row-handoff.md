# The `constant` Declaration Row — Handoff for Review

Date: 2026-12-03. Status: **proposed, and stopped for this outside review on one question (§5).** Not built.

This handoff is written for an outside reviewer. It follows the [symbol meanings handoff](symbol-meanings-handoff.md) of 2026-12-01, whose outcome is recorded in the [math input language specification](math-input-language-spec.md) §15. §1 recalls the context, §2 says what has been built since, §3 lists today's decisions, §4 the proposed row, and §5 the question we stopped on. We ask for a recommendation with reasons, the risks, and real, checked citations.

## 1. Context (recap)

REZANOVA is an open-source mathematics workbench (React and TypeScript in the browser and in a Tauri desktop shell). **Equation** is its universal solver: exact answers, each verified independently, or a typed refusal, never a partial answer.

Problems are typed in MathLive as rows of typeset math. A shared **math input language** gives every row one reading:
- **Declaration rows:** `let`, `var`, `param`, `function`, `sequence`, `index` (and `matrix`, `field` reserved for Phase 3), with guards and `where` clauses.
- **Explicit beats implicit:** declarations first, then built-ins, visible inference and visible defaults.
- **Display:** every reading is shown on "Names" chips. A lightbulb menu offers switches and fixes, and a problem checker (a linter) reports errors, warnings and hints.

**Ground rules:**
- **No silent guessing.** Every default is visible and switchable, with no heuristics.
- **No hidden modes.** The same rows give the same answer for everyone, in History and in replay.
- **No AI in the editor.** Every action is a fixed, deterministic menu item.

**Meanings (decided 2026-12-01, after your review):**
- **Defaults:** e is Euler's number, i the imaginary unit, π pi, and every other letter a plain name.
- **Meanings belong to occurrences** and are stored inside the token's own LaTeX: Euler's e is `\mathrm{e}`; another meaning is `\htmlData{sym=<meaning id>}{e}`.
- **Three scopes:** this occurrence, every occurrence in this row (a one-time action), and the whole problem, "which writes a declaration row". The narrowest scope wins: occurrence, then problem, then default.
- **Answers never print look-alikes:** they use the constant's own symbol (k_B) or k₁ and k₂.

## 2. What has been built since (2026-12-01 to 2026-12-03)

- **The reader** (Rust, `rezanova-input`, compiled to WebAssembly):
  - a lossless surface tree and canonical LaTeX; 1,486 of the 1,540 rows of our input corpus read and round-trip, and the other 54 are pinned typed errors;
  - a two-pass binder: symbols with kinds, origins (declared, built-in, inferred, default, or chosen by a token) and guards; the defaults as readings with switches; the checker's rules with one-click fixes;
  - the meaning tokens and a **meaning registry**:
    - mathematical constants: Euler's number, the imaginary unit, pi, infinity;
    - physical constants:
      - exact by the 2019 SI: the elementary charge, Boltzmann's, the speed of light, Planck's, the reduced Planck, Avogadro's, the molar gas constant, Faraday's;
      - measured (CODATA): the gravitational constant, the electron mass, the vacuum permittivity and permeability;
    - number sets, and "a plain name".
- **The contract:** versioned JSON with positions in UTF-16, so the editor and the reader agree on every character.
- **A comparison** with today's reader (Compute Engine) on the whole corpus: 1,397 rows read the same, 110 neither, 9 differ by a rule whose switch or fix closes the difference, and 24 are read by one side only. Each is named, none is unexplained, and the comparison found one bug, now fixed.
- **MathLive** was upgraded to 0.111.4, pinned exactly. The upgrade also fixed a phantom-bracket bug.
- **Our MathLive extension:**
  - the caret is kept outside meaning tokens, so typing beside one never enters it and Backspace removes it whole;
  - declared multi-letter names snap to one token;
  - an overlay prototype: underlines under the exact symbol, the lightbulb and meaning menus applying the reader's own switches and fixes, completion, and the Names and Problems side panel.
- **Profiles** (decided for Graphing): each workspace has a named profile that picks a reading for each default rule. **A profile cannot add a keyword or a grammar form**, so the grammar is shared by every workspace.

## 3. Decisions today (user, 2026-12-03)

1. **The problem scope writes a declaration row,** as §15 says. This is built before the overlay is wired into the real page. The prototype had marked every occurrence present instead, so an e typed later went back to Euler's number.
2. **The keyword is `constant`.** It reads naturally, and the units work can extend it later.
3. **The meaning is typed with IDE-style suggestions:**
   - typing in the row's meaning slot opens a list that filters as you type, the arrows choose, and Tab or Enter accepts;
   - a ▾ button opens the same list without typing;
   - an unknown name is underlined, and the lightbulb offers the closest names as fixes.
4. **A click opens a menu only on an underlined symbol,** since a click also places the caret. Ctrl+. or Alt+Enter, and the gutter bulb, open it on any symbol.
5. **Titles that contain LaTeX** (`\sin(x)·…`) are rendered as math on the real page.

## 4. The proposed row

```text
constant e: elementary-charge          shown as   constant  e : the elementary charge ▾
```

- **Scope:** the whole problem. Every e without a token of its own means the elementary charge, including e's typed later.
- **Precedence:** a token on one occurrence still wins. An upright `\mathrm{e}` is Euler's number's own token, so in the diode equation the row makes every plain e the elementary charge, and the exponential's e must be marked Euler's number (upright), which its meaning menu offers.
- **Conflicts:** `constant e` with `param e` or `var e` is the existing "declared twice" error. Two `constant e` rows with different meanings are an error too.
- **The shadowing warning** ("e is no longer Euler's number") becomes a quiet note on the row, because the choice is deliberate (§15).
- **Values:** none yet. Constants stay symbols until the units infrastructure exists.
- **Grammar:** `constant_decl := "constant" name ":" meaning`, with `name` as in the other rows (a letter or Greek letter, with an optional subscript).

## 5. The question we stopped on

**May any name be declared as any constant, or only a letter's usual meanings?**

| Option | What it allows | What it refuses |
| --- | --- | --- |
| **A. Any name, any constant;** the suggestion list shows the letter's usual meanings first | `constant q: elementary-charge`, `constant j: imaginary-i`, `constant k_B: boltzmann`, `constant L: avogadro` | nothing |
| **B. Only the letter's usual meanings**, from a fixed table (e: Euler's number, the elementary charge; k: Boltzmann's; c, h, G, R, F) | `constant e: elementary-charge`, `constant k: boltzmann` | `constant q: elementary-charge`, `constant j: imaginary-i`, `constant k_B: …` |
| **C. A middle way** you may propose: for example A, with a hint when the name is not one of the constant's conventional symbols | — | — |

**Why we think it matters:**
1. **Real notation varies:**
   - q or q_e for the elementary charge;
   - j for √−1 in electrical engineering;
   - k_B or k;
   - N_A or L (chemistry) for Avogadro's constant;
   - c or c₀;
   - R or R_m.

   Option B refuses much of this.
2. **One constant under two names:**
   - `constant q: elementary-charge` in one row, and an e token meaning the elementary charge in another, are the same object under two symbols;
   - should that be allowed, warned about or refused?
   - how do answers print it?
3. **Answers:**
   - §15 says answers use the constant's own symbol to avoid look-alikes;
   - with `constant q: elementary-charge`, does the answer print q (what the user wrote) or e (the constant's symbol)?
   - and with a footnote?
4. **Odd pairings:** `constant x: pi` is legal under option A. Is that harmless, worth a hint, or worth refusing?
5. **Which meanings `constant` covers:** mathematical constants (`constant j: imaginary-i`), physical constants, number sets (`constant K: reals`?), and "a plain name". The last is already `param e` or `var e`, so we lean towards constants only.
6. **Tokens already allow any pairing:** a token can put any meaning on any glyph (`\htmlData{sym=elementary-charge}{q}`), although the menu only offers each letter's usual alternatives. Should the same rule bind tokens and rows?
7. **A row flips a default for every plain e:**
   - with `constant e: elementary-charge`, an exponential written with a plain e (e^{x}) becomes a power of the charge;
   - the chip and the two-meanings hint show it, but is that enough, or should e^{…} under such a row be flagged?
   - option A widens this to any letter.
8. **The units work later:** user-defined constants with values and units (`constant g = 9.81 m/s²`?) may want the same keyword. Is `constant name: meaning` forward-compatible with that, or should the grammar leave room now?

**Secondary question:**
- **The saved form:** the saved text could hold the meaning's stable id (`elementary-charge`, shown as "the elementary charge") or its words. We lean towards the id, which the tokens already use, so that a later change of wording breaks no saved problem.

## 6. Questions for the reviewer

1. **Recommend A, B or C**, with reasons, covering the eight points in §5.
2. **Prior art,** with real citations:
   - how ISO 80000-1 and 80000-2, the SI Brochure (9th edition) and CODATA or NIST name and symbolise these constants, and how strict they are about symbols;
   - how CAS and modelling tools let users bind a name to a physical or mathematical constant (for example SymPy's physics constants, Mathematica's `Quantity` and `PhysicalConstant` entities, Maple's ScientificConstants package, Modelica's `Modelica.Constants`) and what they allow or refuse.
3. **Pitfalls:**
   - in precedence (occurrence, then problem, then default) once names other than the usual letter can carry a constant;
   - in replay and History;
   - in the lint rules (two meanings of one letter, shadowing, one constant under two names).
4. **Grammar:** is `constant name: meaning` the right shape, given points 5 and 8?

## 7. Please do not propose

- a global subject mode, hidden preferences or remembered choices;
- AI suggestions, heuristics or silent guessing;
- outside math libraries or CAS, at runtime or in tests;
- shared or copied math logic between workspaces (the input language is the shared exception);
- time caps.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
