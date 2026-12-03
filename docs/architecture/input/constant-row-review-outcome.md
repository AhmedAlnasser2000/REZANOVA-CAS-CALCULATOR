# The `constant` Declaration Row — Review Outcome

Date: 2026-12-03. Status: **the outcome of the outside review (Gemini)** of the [handoff](constant-row-handoff.md), as decided by the user. The authoritative records are the [math input language specification](math-input-language-spec.md) §15 and the [W0A-8 specification](w0a8-constant1-spec.md).

## 1. Adopted (user, 2026-12-03)

- **Option C:** any name may take any mathematical or physical constant.
  - The constant's conventional symbols come first in the suggestions.
  - A quiet note (a hint) marks a name that is not one of them (`constant x: pi`).
- **Conventional symbols per constant,** used only for ordering and for the note: i and j (ISO 80000-2), q and q_e, k and k_B, N_A and L, c and c₀.
- **One constant under two names** is a warning with one-click fixes, never an error. This covers two rows, a row and a token, and `constant j: imaginary-i` beside a plain i; for the last, the fixes also offer `var i` or `param i`.
- **Answers print the declared name** (q, j). Two meanings of one glyph still never print alike. This is recorded for W0C.
- **One validity rule** for tokens and rows; the meaning menu lists a glyph's conventional constants, then "More constants…".
- **`constant` takes constants only:** never a plain name (that is `var` or `param`), and never a number set.
- **The saved form is the stable id** (`constant e: elementary-charge`). Ids are permanent: they are only ever added.
- **Conflicts:**
  - a different meaning for a name, or `constant` beside `var`, `param` or `let`, is the "declared twice" error;
  - the same row twice is a warning that removes the duplicate.
- **Never a Solve-for target**, and the row may be written anywhere (pass 1).
- **The grammar** is `constant name: meaning_id`, with `constant name = expr` reserved for valued constants in the units work.

## 2. Changed

- **The e-power warning fires only when the exponent holds a letter** (e^{eV/(kT)}, e^{−t}), never for a number (e², e^{−1}). The review's rule would warn on Coulomb's law (k·e²/r²) and on an eccentricity's 1 − e², both common and correct.
  - The declared constant always shows on its chip and in its meaning menu, so an e² that was meant as Euler's number is still visible.
  - The units work's dimension check will catch a charge raised to a symbolic power.
- **Infinity is not a `constant`:** it is not a number to compute with. It stays available in limits, sums and intervals.
- **Our ids:** the review's `molar-gas` and `plain-name` are `gas-constant` and `name`.
- **Levels:** the review's quiet "Info" notes are hints, the reader's quietest level.
- **R_m** as a conventional symbol of the gas constant is left out until a source confirms it.
- **The rename fix's symbol** is the constant's next free conventional symbol, rewriting the row and every other plain e it reads.

## 3. Deferred

- **History** (user, 2026-12-03): nothing is wired into History storage or History replay. History is being rebuilt and will have its own design discussion. Replay as such is fine. The saved form (the id) is ready for it.

## 4. Found while building

- **A plain-name switch does not work on a declared constant:** a plain-name token on a letter that a `constant` row declares still finds the row. The menu offers the glyph's other constants there, not a plain name. A plain name means using another letter or removing the row.
- **MathLive caches element boxes** until it renders again, so a field that moved without being rendered drew stale marks. The package's adapter clears the cache before reading (W0A-8 spec §4).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
