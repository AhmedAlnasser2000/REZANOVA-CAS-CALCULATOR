# Completion report — W0A-4 INPUT1 part 4a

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

- **Decisions (user, 2026-12-03):** INPUT1 proves the reading only; three parts, one pull request each; seam 1 is a structural comparison with every difference explained by a named rule.
- **`crates/rezanova-input`** (new workspace member; `no_std`, no `unsafe`, depends only on `rezanova-bigint`):
  - `lex.rs`: LaTeX tokens on demand with byte spans and TeX's argument rules;
  - `tree.rs`, `math.rs`, `atoms.rs`: the lossless surface tree and its reader (precedence climbing; juxtaposition kept for the binder; bars; D°M′S″ as one number; degrees, primes and pre-scripts);
  - `print.rs`: canonical LaTeX, round trip for every tree the reader produces; `sexp.rs`: a text form for tests and reports;
  - `decl.rs`: declaration rows (names, guards, sets, annotations, `where`, signatures) with canonical text;
  - `tokens.rs`: the meaning, unit and uncertainty markers; `units.rs`: the unit-record and kind formats over an exact rational on `BigInt`;
  - `error.rs`: typed errors with byte spans.
- **Finding:** deep nesting overflowed the stack (about 130 brackets optimised, 25 unoptimised, on 1 MiB). Precedence climbing roughly tripled the headroom; nesting is now bounded at 32 levels with the typed error `too-deep`.
- **Decision (user, after WebAssembly measurements):** 256 levels with an 8 MiB stack for every WebAssembly module, at Phase 2's close-out, tested once then; until then 32, and every tree walker writes its depth tests against `MAX_DEPTH`.
- **Merged `main`** (CI-LANES1, FILESIZE-CODELINES1, the Graphing and Integration Rust decisions).
- **Wiring:** the workspace members; the 32-bit-digit test line of `tools/run-rust-core.mjs`.
- **Records:** `docs/architecture/input/w0a4-input1-spec.md`, the roadmap (4a done), `AGENTS.md` (the input crate under the Rust core rule), and memory.
- **Next:** plan part 4b, the binder.
