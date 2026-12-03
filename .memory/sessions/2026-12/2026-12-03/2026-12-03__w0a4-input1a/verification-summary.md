# Verification summary — W0A-4 INPUT1 part 4a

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

- **Unit tests:** 11 in the crate (lexer, markers, precedence, bars, scripts, typed errors, canonical spellings, exact decimals, record checks, the kind table).
- **§12 trees** (`tests/acceptance.rs`): every math input of groups 1–6 and 8, and unit and uncertainty inputs from the units spec, give the expected tree and round trip; marker errors are typed.
- **Declarations** (`tests/declarations.rs`): the §12 rows, every form of the grammar, annotations, and 33 typed errors with the part of the row they come from; every row round-trips through its text and its fields.
- **Corpus** (`tests/corpus.rs`): 1,486 of 1,540 rows read and round-trip; 54 typed errors pinned by class (36 expected-operand, 13 unknown-command, 2 missing-argument, 2 unexpected, 1 unclosed).
- **Sweeps** (`tests/sweeps.rs`, fixed xorshift seeds): 20,000 token-soup rows, 6,000 grammar rows and 15,000 declaration rows; no panic, valid spans, round trips. Eight kinds of nesting read, print and drop at 32 levels on a 1 MiB stack unoptimised, and give `too-deep` at 33.
- **Mutation checks** (each alone, then reverted): `+` bound like `·` (2 failing tests), a dropped prime (7), comma parts merged when printed (6), D°M′S″ not merged (2), a bar never opening where a term must start (2), the uncertainty token read as ± (2), annotations dropped (2), decimals losing their fraction (5), adjacent numbers not separated (2), no nesting bound (1).
- **Gates:** `cargo fmt`; clippy for 64-bit, 32-bit, wasm32 and wasm32 SIMD; `npm run test:rust-core` (both digit sizes; the existing WebAssembly checks still pass); `test:file-sizes`; `test:ci-gate-alignment`; the memory validator. All on Node 24, which npm requires.
- **WebAssembly probe** (outside the repository, Node 24): without a bound, 411 nested fractions on 1 MiB, then `memory access out of bounds` and every later row failing; with the bound, `too-deep` and later rows reading; 882 fractions with an 8 MiB stack, then the engine's `Maximum call stack size exceeded` near 1,000.
- **Integration:** no Integration test files were run (none are touched or affected).
