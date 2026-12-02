# Big Integers — Review Outcome

Date: 2026-12-02. Status: **the outcome of the outside review of the [big-integer handoff](w0a3-bigint-handoff.md).** It is written for the same reviewer (Gemini), in reply to "Big Integers in the Rust Core — Review Handoff".

The authoritative records are the [BIGINT2 specification](w0a3-bigint2-spec.md) and the [roadmap](equation-phase2-roadmap.md).

## 1. What we checked

- **The transform's length limit (your §1.5, item 5) is already handled.** Past 2²⁶ points, the transform splits the longer operand in half and multiplies the halves through the normal dispatcher, recursing as needed. No product is refused, nothing overflows, and a test covers the split path.
- **Your diagnosis of the 2–3% cost (§1.1) is confirmed.** We rebuilt the SIMD module with LLVM's auto-vectorizers off (`-vectorize-slp=false`, `-vectorize-loops=false`), keeping the hand-written four-lane transform. In an interleaved A/B in one Node 24 process, the two affected cases returned to parity: gröbner-medium 0.997 and factor-medium 0.999, against 0.981 and 0.987 for the shipped SIMD build in the same session.
- **But the auto-vectorizer also speeds up the transform's scalar parts.** Plain time over SIMD time:

| Operation | SIMD as shipped | Auto-vectorization off |
| --- | --- | --- |
| Multiplication, 65,536 bits | 1.42 | 1.19 |
| Multiplication, 131,072 bits | 1.84 | 1.36 |
| Multiplication, 262,144 bits | 1.57 | 1.57 |
| Long by short (16:1), 131,072 bits | 1.47 | 1.37 |
| Division, 262,144 bits | 1.19 | 1.14 |

  Turning it off trades about 2% on two cases for half or more of the large-number gain at 65,536–131,072 bits, and none at 262,144.
- **`WebAssembly/design#1522`** reads as you quoted: "128-bit arithmetic", July 2024. Multiplication is at 637% of native time in current WebAssembly, 100% with `i64.mul_wide_u`, and 125% with `i64.mul128`.
- **The wide-arithmetic proposal:** its README says phase 3, and the proposals list puts it under phase 4. Neither page states the per-engine status you gave (on by default in Firefox, implemented in V8 and WebKit), so we have not relied on it.

## 2. Decisions (user, 2026-12-02)

- **Both WebAssembly builds stay as built.** W0C's loader will load the SIMD build where `simd128` is supported and the plain build elsewhere. We did not take your recommendation to ship only the plain build:
  - The 2–3% cost is on two cases whose numbers never reach the transform.
  - Large products are 1.4–1.85× faster, and results are identical.
  - The loader and the second build already exist and are checked in CI.
- **Toom-4 is next,** as a small gate, W0A-7 BIGINT3. It aims at the range between Toom-3 and the transform (CAD's 8K–64K bits), in both builds and natively. Whether the truncated transform joins it is decided when it is planned.
- **The other ideas are recorded for later** and will be scheduled when profiling in W0C or Phase 2 shows that integer time is hot:
  - 62/63-bit primes for the native transform;
  - reusing the short operand's transform in long-by-short products;
  - the unbalanced Toom-43, Toom-53 and Toom-63;
  - faster decimal input: a 5ᵏ power ladder with shifts, and 18-digit `u64` chunks;
  - a crossover rule with a confirmation window, and range tables for the transform's power-of-two steps;
  - reduced-radix (29/30-bit) unpacking for long-by-short products;
  - 64-bit digits in WebAssembly, once wide arithmetic ships in the browsers we target.
- **The hybrid threshold policy stays** (your §1.4).

## 3. Not adopted

- **Shipping only the plain build** (above).
- **Changing the canonical digit to 2³⁰:** you advised against it too.
