# Completion report — W0A-4 INPUT1 part 4b-1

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

- **Decisions (user, 2026-12-03):** part 4b ships as two pull requests, 4b-1 (the binding core) and 4b-2 (§7 inference, §8 superscripts on function heads, §15 angles, the rest of the checker catalogue); Equation keeps today's automatic pick for undeclared names, and the binder only reports declared targets and free names; fixes and switches are edits at byte ranges of the user's own LaTeX plus rows to add or remove; the meaning registry is the spec's set plus named constants without values (c, h, ħ, N_A, R, F exact; G, mₑ, ε₀, μ₀ measured).
- **Source positions on the surface tree:** `Node { kind, src }`; equality, printing and the s-expression ignore positions, so every 4a test passed unchanged; `tests/spans.rs` re-reads every node's range alone.
- **`crates/rezanova-input/src/bind/`:** the symbol table, the built-in and meaning registries, name keys and splitting, the bound tree, row and declaration binding, rules with readings, diagnostics and fixes, and a text dump.
- **Binding:** two passes (declarations in any order, then values, guards, `where` and math rows); explicit names, meanings in tokens, strong built-ins, then the visible defaults, each a reading with its switches; local variables of Σ, ∏, ∫, lim, ∀, ∃ and `let` parameters; redeclaration, collision, shadowing, guard, recursive-`let` and unused-declaration rules; constructs part 4b-2 reads give `read-in-4b-2`.
- **Taken while building, for the user to confirm** (spec §11): readings never depend on row order; one d⟨x⟩ is a product and two different ones a differential form; max, min, gcd and lcm take any number of arguments; sign subscripts are labels; a switch's declaration takes its parameters from the brackets; a redeclared name is registered once; replacements of brace-less arguments go in braces; function arguments and sequence indices are free names until 4b-2.
- **Findings fixed:** from the corpus, `\max(a,b)` was a wrong arity, F₊ and s_± were sequences, and the d in a x⁴ + … + d x + e was a differential; from the sweeps, a switch on `\sqrt\pi` gave LaTeX that did not read, and "make x a sequence" was offered beside a declared x; from timing, the brace check read the row again per switch (12.6 s for a 46 KB row; now one walk per row, 23 ms).
- **Records:** `docs/architecture/input/w0a4-input1-spec.md` (§1, §2, §9, §10 and the new §11), the roadmap row, and memory.
