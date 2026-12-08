# Verification summary — GRAPH-KERNEL1 K1, the specification

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## Gate (`backend`): records

| Check | Result |
| --- | --- |
| `npm run test:memory-protocol` | pass |
| `git diff --check` | clean |
| Relative links in the specification and the roadmap resolve | all resolve (scripted check, 0 missing) |
| Only documents and memory changed | confirmed: 9 files under `docs/architecture/graphing/` and `.memory/` |

## What was not run, and why

No test suite: no code changed. The toolchain facts in the specification (§3, G3) were checked by compiling one-line `no_std` libraries with the pinned `rustc 1.100.1` for `wasm32-unknown-unknown`; those throwaway files are outside the repository.

## Amendment of 2026-12-05

| Check | Result |
| --- | --- |
| `npm run test:memory-protocol` | pass |
| `git diff --check` | clean |
| Relative links in the specification and both roadmaps resolve | all resolve |
| Only documents and memory changed | confirmed |

Facts behind the amendment, each checked with throwaway files outside the repository, on the pinned `rustc 1.100.1`:

- `f64::sqrt` fails to compile under `#![no_std]`; `core::f64::math::sqrt` (`core_float_math`) and `core::arch::wasm32::f64_sqrt` (`wasm_numeric_instr`) are unstable.
- With `#![no_std]` plus `extern crate std;`, `sqrt` and `floor` compile to `f64.sqrt` and `f64.floor`; the stripped module is 68 bytes. With the standard library, `ceil`, `trunc` and `round_ties_even` compile to `f64.ceil`, `f64.trunc` and `f64.nearest`, and `mul_add` to a call of `fma`.
- Clippy's `disallowed_methods` in a `clippy.toml` flags `x.sin()`, `f64::sin(x)` and `x.mul_add(..)` and passes `x.sqrt()`, `x.floor()` and `x % y`.
- Square root, 20 million inputs with a fixed seed, native and both WebAssembly builds: 0 differing results between the platform's and a digit-by-digit integer square root; per call about 70 ns (native) and 160 ns (WebAssembly) for the integer one, under 2 ns for the platform's (Node 24.19.0).
- The `mod` and `round` rules of the other tools were read in their documentation or source on 2026-12-05; Desmos's `mod` was typed by the user. Desmos's help pages refuse automated readers and were not read.
