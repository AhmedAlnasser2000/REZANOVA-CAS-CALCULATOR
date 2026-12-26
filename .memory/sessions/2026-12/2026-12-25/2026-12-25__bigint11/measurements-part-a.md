# BIGINT11 part A: measurements

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Natively, first build (2026-12-25)

Release build, 64-bit digits, best of 5, against `rezanova-bigint` 0.1.1 from crates.io in the same program. The ladder: per step 2 squares and 1 product; at every second step 2 small products, 2 halvings and 2 additions (the primes session's yardstick). Microseconds per step or per call; three runs, the last two shown for 1,000 and 3,300 bits.

| Bits | Ladder 0.1.1 / new | Faster | `mod_mul` 0.1.1 / new | `mod_pow` 0.1.1 / new |
|---|---|---|---|---|
| 128 | 1.80 / 0.21 | 8.7× | 0.34 / 0.14 | 12.9 / 7.6 |
| 256 | 1.60 / 0.24 | 6.5× | 0.33 / 0.15 | 20.8 / 18.1 |
| 700 | 4.44 / 0.67 | 6.6× | 1.11 / 0.56 | 203 / 166 |
| 1,000 | 9.10 / 1.37 | 6.7× | 2.17 / 0.91 | 587 / 511 |
| 3,300 | 85.2 / 15.2 | 5.6× | 21.6 / 10.4 | 20,092 / 19,223 |

- **The first version made `mod_pow` 5 to 10% slower from 700 bits.** The product loop was unchanged; its working memory came in as a `&mut Vec`, and the loop looked at the vector's length on every step. With plain slices of known length it is faster than 0.1.1 at every length.
- One run in between showed the ladder at 3.7× at 3,300 bits, with the old `mod_mul` 1.7× slower than in the runs before and after: the machine, not the code.
- `mod_mul` is about twice as fast because it no longer brings both numbers into the form: a·b·R⁻¹, then times R²·R⁻¹.


## In Chromium (SIMD build)

With the fine clock (the page isolated from other origins; without it Chromium rounds to 0.1 ms, which gave wrong numbers in a first run). Best of 7, microseconds; 0.1.1 / new.

| Bits | Ladder step | Faster | `mod_mul` | `mod_pow`, full exponent | `BigInt::mod_pow`, 8-bit exponent, with its context |
|---|---|---|---|---|---|
| 128 | 2.26 / 0.32 | 7.1× | 0.48 / 0.25 | 17.4 / 13.1 | 1.86 / 1.51 |
| 256 | 3.12 / 0.51 | 6.1× | 0.69 / 0.33 | 51.7 / 45.7 | 3.08 / 2.53 |
| 700 | 24.8 / 3.81 | 6.5× | 6.24 / 1.97 | 761 / 763 | 16.5 / 12.3 |
| 1,000 | 52.3 / 8.89 | 5.9× | 12.8 / 5.62 | 3,893 / 3,291 | 38.2 / 30.7 |
| 3,300 | 513 / 85.8 | 6.0× | 133 / 59.0 | 121,900 / 106,910 | 535 / 364 |

**Small operations,** as a share of one product in the form:

| Bits | Product | Add | Subtract | Negate | Double | Halve | Small product |
|---|---|---|---|---|---|---|---|
| 128 | 0.13 µs | 22% | 17% | 16% | 16% | 18% | 76% |
| 1,000 | 1.96 µs | 3.3% | 3.9% | 1.2% | 1.7% | 1.7% | 7.0% |
| 3,300 | 22.9 µs | 1.0% | 1.1% | 0.4% | 0.6% | 0.4% | 1.7% |

**The check against mix-ups** at 128 bits, a product with and without it, three runs: +1.9%, +2.0%, −0.2%.

## Preparing a context: slower below 3,300 bits

A context now also prepares 1 in the form and the mark. Three ways were measured:

| Bits | 0.1.1 | R² by division, then 1 by a product | 1 by a short division, then R² from it by a product | **1 by a short division, R² from it by a shift (kept)** |
|---|---|---|---|---|
| 128 | 0.24 | 0.33 | 0.63 to 0.78 | **0.38, 0.39** |
| 1,000 | 4.4 | 7.8 (old 4.6) | 3.4 to 4.0 (old 2.5 to 3.0) | **5.0 to 5.2** |
| 3,300 | 22 to 37 | 68 (old 38) | 27 to 39 | **22 to 38, equal** |
| 33,000 | 1,121 to 1,151 | — | — | **1,137 to 1,155, equal** |

So it is 1.6× slower at 128 bits (0.14 µs more), 1.1 to 1.2× at 700 and 1,000 bits, and equal from 3,300 bits. Every use measured is faster all the same: `BigInt::mod_pow`, which prepares a context for each call, is 1.2 to 1.5× faster; a context with one `mod_mul` at 128 bits takes 0.63 µs instead of 0.72. **The owner accepted it** (2026-12-25, "Yes, accept it").

## Memory of a chain

Native, a counting allocator in a program outside the repository (the crate may contain no `unsafe`): 2,000 steps of the ladder, with subtract, negate, double and small products of both sizes, after every path was used once. **0 requests for memory** at 128, 1,000 and 3,300 bits.

- The first count found 2 or 3: the small product used the buffer that products swap with the residues, and needed one digit more than a residue has. It has buffers of its own now.

## Deliberate mistakes

27 planted in the new code: 24 noticed by a test, 1 by running for ever. Two change no result: the length in the mark (no mix-up became likelier), and one bit more in the first step of `pow2` (the number is reduced when it enters; it costs time only).

- A first round found a real gap: negating 0 could leave the modulus itself, which leaves the form as 0. Every result is now also compared digit by digit with the residue of the right number.
- The carry test in `is_minus_one` was removed: it can never be 1 there.

## The engines and the core benchmark

- **Executed WebAssembly instructions** on all 617 counted problems: the same to four places in every group (Equation, Integration, typed and heavy), every answer identical. Neither engine uses the residues; only Integration calls `mod_pow`, and no counted problem reaches it. The modules: Equation +144 bytes, Integration unchanged.
- **The core benchmark against `0b119bd0`,** Chromium, all 630 problems (`benchmarks/core/results-bigint11a-2026-12.json`): equation typed 0.999×, heavy 1.004×; integration typed 1.009×, heavy 1.055×; graphing 1.018×. Three single problems were flagged as slower (`p1-rad-001` 0.958×, `w3-par-006` 0.95×, an integral 0.98×), so the run reads FAILED.
- **That is the machine,** checked three ways:
  - those three problems execute exactly the same instructions before and after (8,745,831; 18,453,694; 18,168,991);
  - a second run of the two groups flagged six other problems and none of the first three, with the whole machine 20% slower than in the first run;
  - the benchmark's own noise check, the same code against itself (`--same`, equation typed), flagged four problems, down to 0.945×.
- A first run was stopped, because six endless test programs left from the independent review's planted mistakes were still running (load 14 on 4 cores). They were stopped by their process ids.
