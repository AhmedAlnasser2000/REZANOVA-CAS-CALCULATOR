# Handoff: extending `rezanova-bigint` (for the bigint agent)

Date: 2026-12-24. Written by the Claude session that reviewed the crate and will own number theory, for the agent the owner assigns to `rezanova-bigint`. Repository state checked: `main` at `1ed5c0a8` (crate unchanged since `c1a251b0`).

The owner has read the reviews summarized here. Nothing in this handoff is approved for building: every change below is a planned gate that the owner approves first (`AGENTS.md`, **Changing `rezanova-bigint`**).

## 0. Start here

1. Read `AGENTS.md`, `.memory/PROTOCOL.md`, `.memory/current-state.md`, then `.memory/decisions.md` from 2026-12-02 onward (search for `bigint`, `BIGINT`, `X1c`, `numerics`).
2. Read the crate's own specs: `docs/architecture/equation/w0a3-bigint2-spec.md`, `w0a3-bigint-review-outcome.md`, `w0a7-bigint3-spec.md`, and the tuning evidence in `benchmarks/bigint2/` and `benchmarks/bigint3/`.
3. Read `.memory/research/architecture/certified-numerics-findings-2026-12.md` §5. It lists what the numerics crate will ask from you.
4. Two earlier review files exist: a Claude handoff, "`rezanova-bigint`: what it has, what it lacks", and Gemini's reply to it. The owner can give them to you. Use them only together with §4 of this handoff, which says which of their claims are wrong.

## 1. Your scope

**Yours:** everything inside `crates/rezanova-bigint`, which means:
- speed (multiplication, division, GCD, roots, conversions, modular powers);
- the standard integer interface (`lcm`, bit operations, other bases, compound assignment, conversions, `Hash` if approved);
- integer building blocks other crates will ask for (product and remainder trees, Montgomery residues, a fixed-size small-number path, high, low and middle products);
- runtime self-checks and certificates for big operations.

**Not yours:**
- **Number theory** goes to a new shared crate, `rezanova-primes`, owned by another session. Its scope is primality tests and proofs, factoring, Jacobi symbols, modular roots, CRT reconstruction, batch GCD, factorials, binomials, Fibonacci and Lucas numbers, prime sieves and counting, quadratic forms, and Diophantine helpers. From the earlier handoff's lists, these are C2–C7, D2, D3, D5 and D6.
  - The owner decided on 2026-12-24 that the bigint agent does not do number theory (`AGENTS.md`, **Sharing**; `decisions.md`, 2026-12-24, the number-theory exception). That entry revises "number theory first" in the same day's entry on the numerics session.
- **The certified-numerics crate** (balls, floats, π, elementary functions) is built and owned by the numerics session. You build what it asks for in writing, and nothing of its own design.
- **The workspaces** (Equation, Graphing, Integration). They switch their own code to new bigint functions.

## 2. Owner decisions to ask for before your first gate

| # | Question | Why it blocks you | My recommendation |
|---|---|---|---|
| 1 | May a public function's **body** change if its results stay identical on every input? | `AGENTS.md` says existing public functions keep their "signatures, meaning and bodies". Internal kernels and thresholds may change (with the SPIKE1 cases and tier sweeps re-run), but `isqrt`, `nth_root`, `div_exact`, `MontgomeryCtx::mod_mul` and `mod_pow` keep their algorithms in their public bodies (`root.rs`, `div.rs`, `montgomery.rs`). The biggest wins in §5 need this. | Allow it, with a proof that results are identical: the BigInt checks in both wasm builds and natively on both digit sizes, plus exhaustive small cases. |
| 2 | Are new kernels inside the existing WebAssembly **SIMD build** "CPU-specific code"? | The owner ruled out hand-tuned CPU-specific code on 2026-12-24. The SIMD build itself exists by policy. The transform layout change in §5.3 touches only that build's existing kernels and the plain build. | Treat the existing plain and SIMD builds as platforms, not as CPU-specific code. |
| 3 | Revisit **rule 11** (no public Barrett / fixed divisor)? | It rests on the X1c measurement (`decisions.md`, X1c entry) that a 126,000 ÷ 63,000-bit division costs 0.076 ms against 0.105 ms for one product. That does not reproduce (§5.8). | Re-measure with the Graphing session, then decide. |
| 4 | Who **reviews** bigint interfaces now? | Today only Equation and Graphing do. The numerics crate and `rezanova-primes` will both stand on bigint. | Add the numerics session and the `rezanova-primes` owner as reviewers. |
| 5 | Who **machine-checks** bigint's primitives? | The numerics crate must machine-check everything before release, including "the integer primitives they rely on" (findings §6.1). No one is assigned. | Ask the owner. Runtime certificates (§5.10) cover the large algorithms; the proof covers only add, subtract, schoolbook product, Knuth division, shifts and comparison. |
| 6 | **`Hash` for `BigInt`?** | The determinism rule prefers ordered maps. | Allow it if it hashes the sign and canonical 64-bit words, never raw 32-bit digits. |
| 7 | Is Graphing's trigger for **faster WebAssembly multiplication** met? | X1c (2026-12-15) said it returns "as its own milestone" if X2's curves show big-integer time matters. X2's benchmark (merged in #155) shows its big inputs spend their time on 66,000- to 120,000-bit numbers. Typed inputs are tiny. | Show the owner the X2 numbers (`.memory/sessions/2026-12/2026-12-24/2026-12-24__graph-x2/`) and let them decide. |

## 3. Rules that bind you, in short

Read them in `AGENTS.md`; this list is a reminder, not a replacement.
- Additive changes only (question 1 above).
- No slowdown on existing paths: re-run the SPIKE1 cases and the tier sweeps after any change to kernels, thresholds or representation.
- `cost.rs` figures change only with Equation's review. Its own doc says algorithm or threshold changes leave them alone.
- Prove every change with checks against JavaScript's BigInt, in both WebAssembly builds (plain and `simd128`) and natively on both digit sizes (`limb32` feature).
- No result may depend on the digit size, so no truncated high-half product appears in any result.
- `#![forbid(unsafe_code)]`, `no_std` plus `alloc`, and no outside crates, not even in tests.
- No hand-tuned CPU-specific code and no per-machine tuning (owner, 2026-12-24).
- Switch points are measured once per platform (native, Node, Chromium) with `tools/bigint-tune.mjs` and fixed in the source. A tier never ahead in the measured range is `NEVER`.
- Timing never runs in CI, and the timing tools refuse any Node but `package.json`'s `engines` version.
- File caps: 1,300 code lines, 1,500 for tests.
- The crate is published on crates.io (CRATES-BIGINT1), so a release needs a version decision.
- Every crate that depends on bigint must still pass its checks: `rezanova-equation`, `rezanova-graph`, `rezanova-integration`, `rezanova-input`, `rezanova-display`, `rezanova-bigint-check`, `rezanova-integration-wasm` and `rezanova-spike`. The earlier handoff's rule 8 forgot `display` and `input`.

## 4. The two earlier files: what to trust

**The Claude handoff is accurate on facts.** That covers version, line counts, the API, the 16 cost functions, thresholds, primes and limits, the 146,670 checks, the rules as recorded and the "decided not to build" list. Correct it on these points:
- "Half-GCD is `NEVER` for plain GCD" holds only up to 3,391 digits, where the old sweep stopped. Natively, Lehmer time divided by half-GCD time is 1.01 at 3,391 digits, 1.12 at 5,000, 1.25 at 8,000, 1.63 at 12,000 and 1.46 at 20,000.
- "A faster native transform unlocks Newton division" is only half true.
  - In the SIMD browser build, where the transform starts at 1,922 digits, Newton still takes 0.83× of Burnikel–Ziegler's speed at 28,367 digits (0.44× natively).
  - `newton.rs` does about six full products with no transform reuse and no wraparound, so it needs its own rework.
- B1 (per-CPU kernels), B2 (per-machine tuning) and D14 (floating-point FFT) are closed by the owner's decision of 2026-12-24.
- B6 (fast square root) is listed as minor, but it is the biggest gap measured (§5.1).

**Gemini's reply:** keep its goals, not its diagnoses.

| Gemini's claim | Verdict |
|---|---|
| Toom allocates per node and divides by 3, 5 and 15 with general division | **False.** Multiplication makes 2 allocations at every size from 100 to 20,000 digits, and `toom.rs::divexact_by_odd_in_place` already does Hensel exact division. Allocation is a real problem in division (525 at 1,000 digits, 8,880 at 20,000) and extended GCD (841 and 17,952). Plain Lehmer GCD makes 9. |
| Toom crossovers at 380 and 781 digits cost 3–15× | **False.** Toom-3 is within ±5% of Karatsuba from 128 to 984 digits, and Toom-4 within about 8% of Toom-3. Retuning gains at most about 5%. |
| The native transform is slow because of 26/27-bit primes | **Wrong reason.** The primes are 31, 31 and 29 bits; 2^26 is the point limit. The fix it proposes (62-bit primes) is right; see §5.2. |
| Plain half-GCD never winning is a bug | **False.** Plain Lehmer tracks no matrix and half-GCD always does (spec §8 note 3), and GMP has the same order in 99 of 109 CPU files. But see the 3,391-digit point above. |
| Public Barrett lost because it used two full products | **Wrong reason, right direction.** See §5.8. |
| Small values pay 10–30× | **Only at the smallest sizes.** Multiplication is 14.4× a stack kernel at 64 bits, 12.5× at 128, 6.7× at 192, 4.1× at 256 and 1.8× at 512; addition is about 10× up to 256 bits. |
| Safe SIMD needs no `unsafe` when the target is fixed at compile time | **True for wasm, false for x86** (moot now, after the owner's decision). An ordinary function calling an x86 intrinsic still needs `unsafe`, even with `-C target-cpu=x86-64-v3` (E0133). |
| Unrolled 1×1 to 8×8 kernels | **Real but small.** Safe fixed-size Rust beats the slice kernel 4.3× at 1–2 digits, 2.6× at 3, 1.7× at 4, 1.2–1.6× at 6–12, and not at all from 16. The Ahlbäck–Johansson gains are with assembly. LLVM emits `mulx` only with x86-64-v3 and never `adcx`/`adox`. |
| Divsteps replace Lehmer | **For small numbers only.** My variable-time prototype is 1.9–2.1× faster than Lehmer up to 16 digits, 1.58× at 64, 1.10× at 256 and slower (0.85×) at 1,000. It is 2-adic, so it cannot serve `ext_gcd_until`, and `ext_gcd` must still return Euclid's pair. |
| Hensel exact division | **Right.** `div_exact` costs the same as a full division (441 against 444 µs at 984 digits) and is 3.3–3.8× GMP's `divexact`. |
| Wide arithmetic is at phase 3 | **Outdated:** phase 4 on the official proposals list. Firefox 155 ships it; Chrome does not; Safari only in preview. Don't plan around it yet (A6 waits). |
| Certificates for division, roots, ext_gcd | **Right for division and roots.** For `ext_gcd` the check proves the gcd, but not that (s, t) is Euclid's unique pair; check the bound on \|s\| too. |
| Integration owns the numerics crate; add Integration as reviewer | **Outdated.** The numerics session owns it since 2026-12-24. |
| `rezanova-nt` split | **Superseded** by `rezanova-primes` (§1). |

## 5. Measured opportunities, ranked

All numbers come from my prototypes on one noisy 4-core Xeon VM (Rust 1.100.1, Node 22.24, Chromium 159). Treat the ratios as solid and the absolute times as loose: they moved about 1.5× between runs, and ratios come from interleaved medians. GMP 6.3.0 was linked only in the throwaway benchmarks, outside the repository. Every prototype asserted exact equality with the crate's results. The prototypes are not in git (they link GMP); the owner holds them as `bigint-prototypes.tar.gz` (§10).

### 5.1 Square and k-th roots (B6): the biggest gap
- `isqrt` is 17.5× slower than GMP at 4-digit roots (8-digit input), 18× at 16, 50× at 64, 68× at 256 and 72× at 1,000. Cube roots are 9–67× slower.
- **Cause:** full-precision Newton steps from a power of two (`root.rs`).
- **Prototype** (`prototypes/bench/src/bin/isqrt.rs`): the adaptive-precision recursion of CPython's `math.isqrt`, where each step doubles the precision, on public operations only. It is exact on every random, square, square−1 and square+1 case for 1–59 digits. It is 1.7× faster at 256–512 bits, 3.9× at 2,048, 7.2× at 8,192, 10.6× at 32,768 and 11.2× at 128,000.
- A Karatsuba square root (Zimmermann) inside the crate would go further. `nth_root` and `perfect_power` need the same treatment.
- **Users:** `isqrt` has 4 call sites in Equation, 3 in Graphing and 6 in Integration, and `rezanova-primes` will lean on roots and perfect powers.
- **Needs owner decision 1.**

### 5.2 Native transform with 62-bit primes (A1)
- The current native transform takes 0.06–0.32× of Toom's speed, so natively Toom-4 is the top tier at every size.
- **Prototype** (`ntt62.rs`): the two largest primes k·2^40 + 1 below 2^62, 50-bit pieces, Harvey's lazy butterflies in [0, 4p) with Shoup twiddles, radix 4, and twiddles built per call in bit-reversed order, as the crate does. Safe Rust with `u128` products.

| digits per operand | 800 | 1,600 | 3,200 | 6,400 | 12,800 | 25,600 | 51,200 |
|---|---|---|---|---|---|---|---|
| speed against today's dispatcher | 1.15× | 1.48× | 1.85× | 2.46× | 2.98× | 3.73× | 4.47× |
| time against GMP | 1.99× | 1.62× | 1.34× | 1.09× | 1.12× | 1.12× | 1.15× |

- It loses just past a power of two (830 digits: 0.54×; 1,660: 0.73×; 3,300: 0.96×) because it pads. **It needs the truncated transform,** which the crate already has for the old primes. The crossover is about 800–2,000 digits, depending on fill.
- It is about 15× faster than today's native transform at 6,400 digits. Fewer points explain only about 2.3× of that; the layout, radix 4 and twiddle generation explain the rest.
- **Limit:** two primes with 50-bit pieces cap the transform at 2^24 points (n·2^100 < p₁p₂). That is products up to about 840 million bits; keep the existing path or a third prime beyond.
- Two primes with 50-bit pieces need about 25% fewer prime-points per bit than Gemini's three primes with 56-bit pieces.
- Goldilocks (2^64 − 2^32 + 1) exceeds 2^62, so it cannot share the lazy [0, 4p) code.
- Results stay digit-size independent: the transform works on 64-bit logical pieces on every build. On wasm32 the `u128` product is slow, so this is a native tier, not a browser one.

### 5.3 Browser transform layout
- **Prototype** (`prototypes/wasm/lib.rs`): the crate's own three primes and 32-bit pieces. The twiddles are bit-reversed and constant per block instead of strided ones gathered lane by lane. Still radix 2 with no lazy reduction.
  - Chromium 159, 1,000–32,000 digits: 1.33–1.42× faster in the SIMD build and 1.07–1.43× in the plain build.
  - At 1,000 digits it already beats the dispatcher 1.28× (the SIMD threshold today is 1,922 digits), so the crossover would fall.
- **Caveat:** tested only at sizes that nearly fill a power of two, against the padded transform. Lazy reduction and radix 4 are the next steps.
- **Needs owner decision 2.**

### 5.4 Division
- **Allocations:** 525 at 1,000 digits and 8,880 at 20,000, in Burnikel–Ziegler's recursion. Thread scratch buffers.
- **Hensel exact division (B5)** for `div_exact` and internal exact quotients.
- **Newton** (`newton.rs`): rework it after §5.2, using the middle product (B8), wraparound products modulo B^n ± 1 (B4) and transform reuse.

### 5.5 GCD
- Extend the plain-GCD sweep past 3,391 digits and set `GCD_HGCD` from it (§4).
- Extended GCD allocations: 841 at 1,000 digits and 17,952 at 20,000. Thread scratch.
- GCD is 1.6–4.8× GMP's time and extended GCD 2.3–4.5×. GMP's Lehmer step is about 2× faster than ours.
- For small sizes, a better Lehmer step or divsteps (§4) helps `gcd` and `mod_inverse`, which ECM and the quadratic sieve in `rezanova-primes` call constantly.

### 5.6 Montgomery and modular powers
- `MontgomeryCtx::mod_mul` is slower than a plain product and remainder (0.590 against 0.246 µs at 4 digits; 46.3 against 12.5 at 64). It enters and leaves Montgomery form on every call.
- `mod_pow` is 1.9–2.9× GMP's time. A sliding window (B9) and a squaring kernel inside CIOS would help.
- `rezanova-primes` will ask for residues that **stay** in Montgomery form (§7).

### 5.7 Small numbers
- Allocation dominates below about 256 bits (§4).
- The numerics crate will ask for an allocation-free fixed-size path for 1–8 words (findings §5). Design it once, for both the numerics crate and `rezanova-primes`, after their written requests.

### 5.8 Barrett and rule 11
- I measured a 984-digit division at 2.46 products; the repo's own `benchmarks/bigint2/tuning-2b-native.json` gives about 3.0 at 981 digits. That conflicts with the X1c note's 0.72.
- A plain truncated Barrett step, built only on public operations (`prototypes/bench/src/bin/barrett.rs` and `prototypes/wasm/lib.rs`), beat division on remainder-tree shapes:

| integers, primes | native: division / Barrett (µs) | Node 22, plain and SIMD builds (ms) | Chromium 159, plain and SIMD builds (ms) |
|---|---|---|---|
| 122,880 bits, 2,048 | 1495 / 1234 | 4.22/2.81, 3.63/2.71 | 3.37/2.65, 3.56/2.57 |
| 65,536 bits, 2,048 | 866 / 758 | 2.22/1.74, 2.24/1.73 | 2.20/1.79, 2.23/1.83 |
| 32,768 bits, 1,024 | 201 / 187 | 0.457/0.377, 0.456/0.370 | 0.500/0.417, 0.642/0.508 |

- Division still wins for short quotients (65,536 by 63,488 bits: 48 against 74 µs).
- **Caveats:** one random input, three tree levels, a different machine and Chromium version from X1c. X1c's prototype is not in git, so I can't say what differed.
- Product and remainder trees (D1, D4) belong in bigint. Graphing's remainder tree, the numerics crate's binary splitting and `rezanova-primes`' batch trial division all want them.
- **Needs owner decision 3.**

### 5.9 Other gaps against GMP (time ratios)
- Squaring: 2.3–4.1×.
- `mod_inverse`: 2.8–4.6×.
- `rem_euclid_u64`: 1.3–6.1×. It is heavily used, with 13 call sites in Equation, 9 in Graphing and 11 in Integration.
- Decimal output: 2.2–2.5×; decimal input: 2.5–3.2× (A4).
- Small division: 2.0–4.1×.
- Overall multiplication: 1.8–2.6× up to 8,000 digits, 3.1× at 16,000 and 4.5× at 32,000.

### 5.10 Certificates and self-checks (D7)
- Cheap runtime checks for big operations: q·d + r = n with 0 ≤ r < d; s² ≤ n < (s+1)²; products modulo a seeded prime.
- They let a machine-checked proof cover only the small primitives (owner decision 5).
- A check that fails needs a defined response, decided with the owner.

### 5.11 The cheap standard interface
- `lcm` (C1): it is written privately 7 times today, 3 times in Equation and 4 in Integration.
- Bit operations with two's-complement semantics (C8).
- Bases 2–36 and `Binary`, `Octal`, `LowerHex` and `UpperHex` formatting (C9).
- Compound assignment, `Sum` and `Product` (C11).
- `TryFrom` and the missing `From` conversions (C12).
- A seeded random integer below a bound (C13), consuming 64-bit words so results don't depend on the digit size.
- `Hash`, if the owner approves (decision 6).

## 6. Do not build

- CPU-specific kernels (x86 intrinsics, AVX, NEON, assembly) or per-machine tuning: closed by the owner, 2026-12-24.
- Threads inside the crate (D11), GPU (D12), out-of-core (D13), floating-point FFT (D14), Harvey–van der Hoeven (D15).
- Number theory (§1).
- Any public interface the numerics crate or `rezanova-primes` will ask for, before their written request: the fixed-size path, high, low and middle products, transform reuse, Montgomery residues.
  - Internal speed work toward the same ends is fine.
  - High and low products face a rule conflict. Today's rule forbids truncated high products in results. Both numerics reviews agree they are deterministic only on a fixed 64-bit logical word, or with an exact fallback when the error band straddles a rounding point. The owner must settle that when the request arrives.

## 7. Requests you should expect (designed once, for all users)

- **From the numerics session** (findings §5, X2's needs in `.memory/sessions/2026-12/2026-12-24/2026-12-24__graph-x2/x2-numerics-needs.md`):
  - the allocation-free 1–8 word path;
  - high, low and middle products with proved one-sided bounds;
  - unbalanced products and transform reuse;
  - product trees for binary splitting;
  - possibly a 64-bit logical word on every target.
  - Their findings call integer roots "already present"; tell them how slow they are (§5.1).
- **From `rezanova-primes`** (to come in writing, from its spec):
  - Montgomery residues that stay in form (to and from form, multiply, square, add, subtract, ideally allocation-free for a fixed width);
  - product and remainder trees;
  - faster small `gcd` and `mod_inverse`;
  - fast `isqrt`, `nth_root` and `perfect_power`;
  - the seeded random integer (C13).
  - Until then that crate uses only bigint's public operations and machine words.
- One home for word-level fixed-width kernels: bigint. Neither crate should grow its own.

## 8. Suggested gate order (a recommendation; the owner decides)

1. **Roots and the cheap interface:** §5.1 and §5.11, `Hash` if approved. Needs decision 1.
2. **Transforms:** the browser layout (§5.3), then lazy radix 4 there, then the native 62-bit transform with truncation (§5.2). Re-tune every threshold.
3. **Division and GCD:** scratch buffers, Hensel exact division, the plain-GCD sweep, a faster small GCD, and the Newton rework.
4. **Trees and Barrett:** re-measure rule 11 with Graphing (decision 3), then product and remainder trees.
5. **Requested interfaces,** in the order the numerics session and `rezanova-primes` ask.

Each gate: plan, owner approval, build, the full proof (both wasm builds, both digit sizes, BigInt checks, SPIKE1, tier sweeps), Equation and Graphing review of any interface, a report, then commit on the owner's word.

## 9. References

- P. Zimmermann, "Karatsuba Square Root", INRIA Research Report RR-3805, 1999.
- D. Harvey, "Faster arithmetic for number-theoretic transforms", J. Symbolic Comput. 60, 2014.
- R. Brent, P. Zimmermann, *Modern Computer Arithmetic*, CUP 2010 (arXiv 1004.4710).
- D. J. Bernstein, B.-Y. Yang, "Fast constant-time gcd computation and modular inversion", TCHES 2019(3).
- A. Mahboubi, G. Melquiond, P.-Y. Strub, D. Vallejos Parada, ITP 2026 (Rocq proof around Bernstein–Yang; the original iteration argument was found wrong): https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ITP.2026.9
- A. Ahlbäck, F. Johansson, "Fast basecases for arbitrary-size multiplication", ARITH 2025: https://arith2025.org/proceedings/215900a053.pdf (also https://hal.science/hal-04861755v1).
- Safe `target_feature` (Rust 1.87): https://blog.rust-lang.org/2025/05/15/Rust-1.87.0/ and https://releases.rs/docs/1.87.0/
- WebAssembly proposals list (wide arithmetic): https://github.com/WebAssembly/proposals ; Firefox 155: https://developer.mozilla.org/en-US/docs/Mozilla/Firefox/Releases/155

## 10. The prototypes

The owner holds the prototypes as `bigint-prototypes.tar.gz`; they never enter the repository. `prototypes/bench/` is a throwaway Cargo crate (outside the repo's workspace). It depends on the crate by path; edit the path in `Cargo.toml`. It links the system libgmp through `lib.rs` for comparison, so it needs `unsafe` and libgmp; that is why it must never enter the repository. `prototypes/wasm/` holds the browser layout and Barrett prototype, with the Node and Chromium runners. Every binary asserts equality with the crate before timing.
