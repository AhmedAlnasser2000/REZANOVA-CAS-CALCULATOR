# Verification summary — BIGINT11 part A (residues in Montgomery form)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: Fable 5.2 (independent review, allowed by the owner); the numerics session (proof check); the primes session (its slow tests named)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

The work before 11:00 UTC was served by claude-opus-5-6, as the earlier records say; the session now runs on claude-opus-5-5.

## Gate

- **Tests:** `cargo test -p rezanova-bigint` 198 passed with 64-bit digits, 199 with 32-bit (`limb32`), on `d4a61176` (part A merged with `main` `2597695d`). Clippy (64-bit and wasm32, `-D warnings`) and rustfmt clean.
- **JavaScript check** (`tools/bigint-wasm-check.mjs`, residues against JavaScript's BigInt): 315,666 checks plain, 315,971 SIMD, passed.
- **Proofs:** the numerics session's full check passes on `d4a61176` from a clean checkout: 208 theorems, all 98 public functions. The translation half here writes the stored `Generated/` files byte for byte.
- **Primes' slow tests, optimized:** `main`'s rezanova-primes 136 passed with each digit size; the PRIMES2 branch (`11a2bdca`) with this rezanova-bigint 191 passed with each, and its 286 WebAssembly golden cases match, plain and SIMD.
- **Memory protocol** and journal coverage pass in the hooks.

## Speed and size

- The Lucas ladder: 5.6–8.7× faster natively, 5.9–7.1× in Chromium (128 to 3,300 bits); `mod_mul` about 2× faster natively, 2–3× in Chromium; `mod_pow` faster or equal at every length. The preparation of a context is slower below 3,300 bits (1.6× at 128 bits, +0.14 µs), accepted by the owner. Details: `measurements-part-a.md`.
- No memory asked for in 2,000 ladder steps at 128, 1,000 and 3,300 bits; a test now checks that a chain keeps its buffers.
- Engines: identical answers and executed instructions on all 617 counted problems. Equation's module +144 bytes, Integration's unchanged.
- **Core benchmark** (`benchmarks/core/results-bigint11a-2026-12.json`): every group 0.999× to 1.055×. Three single problems were flagged; they execute identical instructions, a second run flagged six others, and the noise check of the same code against itself flagged four. So: noise, and the run reads FAILED for that reason.

## Reviews

- Interface: primes, numerics, Equation, Graphing and Integration, all fine (`review-request-part-a.md`).
- Gemini's review checked point by point (`gemini-review-check.md`).
- **Fable 5.2's independent review** (`independent-review-part-a.md`) found one defect, now repaired: the mark against mixed-up moduli could be fooled on purpose. Its gaps each have a test; of its planted mistakes 11 of 12 are caught, the twelfth only weakens the guard.

## Not done

- No new crates.io version: the owner publishes when he decides.
