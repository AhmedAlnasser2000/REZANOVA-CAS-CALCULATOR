# Completion report — W0A-4 INPUT1 part 4b-2b

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## Outcome

- **Decision (user, 2026-12-03):** the lone-name typo catch is a fix on the "unused" warning, not a rule of its own ("make it mass" when a run of letters is one letter from an unused declared name). The user asked whether a near-name rule could work at all, then for mock-ups of no rule and of this fix, and chose the fix.
- **New:** `bind/angles.rs` (° as π/180 with `Postfix(Degree)` and `Dms` documented, the radians chip on bare-number trigonometric arguments, the degree rules) and `bind/checks.rs` (structure, names, the problem as a whole, pasted LaTeX; occurrences and binders recorded while binding, one index for the name checks).
- **Read or named:** part 4a's typed errors become the checker's rules where one fits (unclosed, empty slot, dangling operator, unknown command); text, empty slots, unknown sets, primes on symbols, malformed Σ, lim and ∀ variables, integrals without differentials, lone script signs; ∬, ∭ and ∮ bind their variables; `read-in-4b-2` is deleted and `Pending` renamed `Invalid`.
- **Fixes to earlier parts found by the extended sweeps:** a missing argument's power left unread; in log₂ y(t) D the first unit took no brackets; the a/b/c d fix; a lone sign on a function head; a sequence's index from every term, skipping letters with other roles.
- **Taken while building, for the user to confirm** (spec §13): ° keeps its node; a system brace is intended; when a comma between digits reads two ways; i as an index only beside the imaginary unit; a function's argument and a sequence's index are their own bound names; two meanings need a token; deleting fixes write a space and are checked by reading; a row of spacing only is blank; ∨ for ∪ in the app's output rows; a⁺ one-sided and z^{*} an error; primes on constants and symbols errors; `Pending` renamed.
- **Records:** the INPUT1 spec (§1, §2, §9, §10, §12, new §13), the page features plan's unused line, the roadmap, memory.
