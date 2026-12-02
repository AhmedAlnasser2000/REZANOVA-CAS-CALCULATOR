# W0A-1 BIGINT1 — `rezanova-bigint`, Step 1

Date: 2026-12-02. Status: **built** (the first Rust gate of the [Phase 2 roadmap](equation-phase2-roadmap.md)).

## 1. Decisions

**Earlier decisions** (the main roadmap's "Native core", 2026-12-01):
- big integers are the only math shared between workspaces;
- they are our own code, with no outside crate, even in tests;
- 32-bit digits in WebAssembly, 64-bit natively;
- tested against JavaScript's BigInt.

**For this gate** (user, 2026-12-02):
- **Toolchain:** pinned to Rust **1.100.1** (`crates/rust-toolchain.toml`, with the WebAssembly target, rustfmt and clippy). The same version is used locally and in CI; raising the pin is a deliberate change in its own pull request.
- **Location:** a separate Cargo workspace in `crates/`; `src-tauri` is untouched.
- **Testing:**
  - native tests, built with 64-bit digits and again with forced 32-bit digits (the `limb32` feature);
  - the real WebAssembly build compared with JavaScript's BigInt by a Node harness.
- **JavaScript glue:** our own thin interface of plain exported functions and bytes in WebAssembly memory. No binding generator.
- **Work counting:** size-based cost functions (§4).
- **CI:** a new `rust-core` job.
- **Extras in step 1:** float conversion with exact rounding, and the modular inverse for big moduli.

## 2. Layout

| Path | Contents |
| --- | --- |
| `crates/Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml` | workspace (edition 2024), pinned toolchain, 120-column formatting; release profile with LTO and `panic = "abort"` |
| `crates/rezanova-bigint/` | the library: `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, zero dependencies |
| `crates/rezanova-bigint-check/` | raw WebAssembly exports, used only by the harness (the one crate allowed `unsafe`, at the memory boundary) |
| `tools/bigint-wasm-check.mjs` | the Node harness: the WebAssembly build against JavaScript BigInt |
| `tools/rust-core-policy*.mjs` | policy: only `rezanova-*` packages in `Cargo.lock`, path dependencies only, exact toolchain pin, `forbid(unsafe_code)` in libraries |
| `tools/run-rust-core.mjs` | `npm run test:rust-core`: every check in order |

## 3. The library

**Representation:**
- `BigInt` is `Small(i64)` for every value that fits, and otherwise `Large { neg, mag }` with no zero digit on top.
- The form is canonical: structural equality is numeric equality, and there is no negative zero.
- `i64::MIN` negation, absolute value and division by −1 promote correctly.

**The library's modules** (all under 400 lines each):

| Module | What |
| --- | --- |
| `limb` | digit type per build; widening multiply, carries; Möller–Granlund reciprocals and 2/1 and 3/2 divisions (IEEE TC 2011, Algorithms 4–6) |
| `nat/*` | magnitude kernels: add/sub, schoolbook multiply and square, shifts, one-digit division with a reciprocal, Knuth Algorithm D with the 3/2 quotient estimate |
| `ops`, `division` | operators; truncated (= BigInt), floor and Euclidean division; exact division; word remainders |
| `gcd` | binary GCD on words; Lehmer (Knuth Algorithm L, finished by Euclid, checked for overflow); extended GCD; modular inverse |
| `root` | `isqrt`, `nth_root` (Newton from above); `perfect_power` (prime exponents, exact residue filters for squares only reject) |
| `montgomery` | odd moduli: Hensel-lifted `−m⁻¹`, CIOS products, fixed-window exponentiation; even moduli use plain products |
| `radix` | decimal text by power-of-ten chunks (strict: optional sign, ASCII digits only) |
| `float` | `to_f64` ties-to-even, overflowing to ±∞ like `Number(bigint)`; `from_f64` exact for integral values; built from bits, with no floating-point operation |
| `cost` | the cost model (§4) |

**Errors:**
- `/` and `%` panic on a zero divisor, like Rust's integers; the `checked_*` forms return `None`.
- Roots, the inverse and `mod_pow` return `None` for invalid inputs.
- Running out of memory aborts the worker, which reports it as the typed memory stop (W0C).

## 4. Cost model, version 1

- **Units.** Every figure comes from the operands' bit lengths in 64-bit words, `w(x) = max(1, ⌈bits/64⌉)`. So 32-bit and 64-bit builds charge the same and stop at the same point.
- **Figures:**
  - addition: `max(wa, wb)`;
  - multiplication: `wa·wb`;
  - division: `(wa − wb + 1)·wb`;
  - GCD: `max(wa, wb)²`;
  - plus roots, perfect powers, `mod_pow`, conversions and shifts as written in `cost.rs`.
- **Saturation.** All figures saturate at `u64::MAX`.
- **Usage.** Callers charge a figure before the operation, so an unaffordable operation never starts.
- **Stability.** The figures are estimates of effort, never a count of internal digit steps, so an algorithm or threshold change (step 2) does not change them. Changing a formula raises `MODEL_VERSION`.

## 5. Evidence

- **Native tests, run for 64-bit and for 32-bit digits:**
  - Rust's `i128` as an independent oracle where values fit;
  - ring, division, GCD, Bézout, root and `mod_pow` identities on random values up to 4,096 bits, from fixed-seed SplitMix64;
  - the pitfall list:
    - leading zeros;
    - negative zero;
    - `i64::MIN`;
    - a carry through every digit;
    - unbalanced operands;
    - a divisor larger than the dividend;
    - the single-digit/multi-digit divisor boundary;
    - modulus 1, exponent 0, an even modulus, a non-invertible element;
    - the float ties at 2^53+1 and 2^54+2, the largest finite value, and ∞;
    - strict decimal input.
  - **Knuth's add-back and the q̂ = B − 1 branch** are crafted, and test-only counters prove both paths ran.
- **WebAssembly against BigInt:** 145,791 checks across all 27 exported operations, on boundary values and fixed-seed random inputs.
- **Mutation checks:**
  - removing a 3/2 correction fails the native tests;
  - rounding float ties away from zero fails the harness.
- **CI:** the `rust-core` job runs `npm run test:rust-core`, which covers the policy, formatting, clippy (64-bit, 32-bit, wasm32), both test builds, the WebAssembly build and the harness. The file-size rule (1,000 lines; 1,500 for tests) now covers `crates/**/*.rs`.

## 6. Not in this gate

- Timing, which belongs to the W0A-2 speed spike.
- The fast tiers: Karatsuba, Toom-3, the NTT, Burnikel–Ziegler, half-GCD and divide-and-conquer conversion (W0A-3).
- A Lehmer-accelerated extended GCD.
- Wiring into the engine or the app (W0C).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
