# Verification summary — W0A-4 INPUT1 part 4c-1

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

- **Native contract tests** (`tests/contract.rs`): four pinned documents (a `where` field; é and 😀 positions; a fix adding a row; a jump), the rows document read strictly (nine refusals), every corpus row's contract read back by two readers with every position equal to the binder's range in UTF-16, and the corpus digest pinned.
- **Sweeps:** every generated row's contract reads back; the contract of a `MAX_DEPTH` tree is written on the small stacks.
- **WebAssembly** (`tools/input-wasm-check.mjs`, plain and SIMD): 1,540 corpus rows bind with the native digest (1,486 read, 78 blocked), positions inside their rows; nesting at the bound binds, one more level is `too-deep`, the next row binds; the three refusals are typed; about 0.2 ms per row.
- **Time** (native, optimised): the contract of two long rows, 13 ms at 62 KB to 136 ms at 500 KB, linear.
- **Mutation checks:** 8, each caught (spec §14).
- **Gates:** `npm run test:rust-core`, `test:file-sizes`, `test:ci-gate-alignment`, the memory validator (Node 24).
- **Integration:** no Integration test files were run (none are touched or affected).
