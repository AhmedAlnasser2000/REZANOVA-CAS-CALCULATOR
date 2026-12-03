# Completion report — W0A-4 INPUT1 part 4b-2a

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

- **Decisions (user, 2026-12-03):** 4b-2 ships as two pull requests (4b-2a here, 4b-2b angles and the checker); a derivative's variable comes from a declaration, else the argument written in another row, else x; the radians chip only on bare-number trigonometric arguments (4b-2b); the lone-name rule kept as a typo catch, its old wording being Claude's (4b-2b; the catalogue line reworded now).
- **Refactor (moves only):** `rows.rs` split into `walk.rs`, `consts.rs`, `heads.rs`, `scopes.rs` and `rows.rs`.
- **New:** `infer.rs` (cross-row inference: functions from primes and dots, sequences from subscripts and Σ indices, differential forms, every derivative variable registered before binding) and `calculus.rs` (Leibniz and partial derivatives, d/dx and ∂_x as prefixes, differentials, ∂Ω, ∇, fractional derivatives, primes and dots on names and brackets).
- **Function heads:** primes and f^{(k)} as derivatives, sin² as a power, sin⁻¹ as arcsin on a chip, registry parameter slots, the f² question, sin x y; the registry gains inverses and signature matching.
- **Rules:** 7 readings and 15 diagnostics with their fixes (INPUT1 spec §12).
- **Taken while building, for the user to confirm** (spec §12): order-independent registration; declared functions' arguments and sequences' indices not free; the default variable never the function's own name; a bare function beside its derivative is the function; index letters plain; sin 2x is sin(2x); an erroring subscript still read; a blocked sequence's fix uses the blocking letter.
- **Records:** the INPUT1 spec (§1, §2, §9, §10, new §12), the page features plan's lone-name line, the roadmap, memory.
