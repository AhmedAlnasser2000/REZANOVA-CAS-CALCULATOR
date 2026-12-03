# Verification summary — W0A-4 INPUT1 part 4b-1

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

## Checks

- **Binding cases** (`tests/binding.rs`, 20 tests, 36 cases): §12 groups 1, 2, 3 and 6 at reading level, the units spec's tokens, the §15 defaults, local variables, built-ins, sets and every rule; each pins the dump (symbols, bound rows, readings with switches, diagnostics with fixes), and every fix and switch, applied, gives rows that read and bind with fewer occurrences of its rule. Also: `where` lowers exactly like math rows; targets, free names and blocking.
- **Corpus** (`tests/corpus.rs`): all 1,486 rows that read bind with ranges and fixes checked; 1,242 clean, 41 blocked (32 `read-in-4b-2`, 8 `unknown-function`, 1 `missing-argument`); the rows per rule pinned.
- **Sweeps** (`tests/sweeps.rs`): token-soup rows, 2,000 generated rows under six sets of declarations, every third of 15,000 declaration rows; eight kinds of nesting at `MAX_DEPTH` bind and dump on the 1 MiB (optimised) and 2 MiB (unoptimised) stack.
- **Source ranges** (`tests/spans.rs`): every node of the corpus and the sweeps, re-read alone, gives itself.
- **Time** (native, optimised): a 46 KB row with 7,000 readings binds in 23 ms; a 44 KB row with 5,000 different names in 10 ms.
- **Mutation checks** (each alone, then reverted): letters ignoring declared names (6 failing tests), Σ's index not local (3), weak built-ins binding by hand (2), guards never checked (1), recursive `let` never found (1), the product switch declaring the wrong name (4), replacements never braced (1), readings depending on row order (2), one d⟨x⟩ as a differential form (1), `where` chains not lowered (2).
- **Gates:** `npm run test:rust-core` (policy, formatting, clippy for 64-bit, 32-bit, wasm32 and wasm32 SIMD, tests with both digit sizes, the WebAssembly checks); `test:file-sizes`; `test:ci-gate-alignment`; the memory validator. All on Node 24.
- **Integration:** no Integration test files were run (none are touched or affected).
