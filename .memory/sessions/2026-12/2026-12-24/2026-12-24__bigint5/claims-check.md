# Claims check: `rezanova-bigint` and the certified-numerics design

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

**Read this first.** Two points changed after this report was written:
- **The order in §5 is superseded.** The gates and their names are in `docs/architecture/bigint/bigint-roadmap.md`.
- **`divsteps`:** the 1.3–1.6× gain in §2 is native. In Chromium the prototype ran at 0.67–1.03× up to 48 digits, so it is not built.

Date: 2026-12-23 (UTC). Repository: `main` at `1ed5c0a8`. Scope: big integers and numerics. Number theory (`rezanova-primes`) is left out.

**Documents checked**

| Short name | File |
|---|---|
| Handoff A | `rezanova-bigint-capabilities-and-gaps.md` |
| Gemini A | Gemini's reply to handoff A |
| Handoff B | `certified-numerics-review-handoff.md` |
| Gemini B | Gemini's reply to handoff B |
| Handoff C | `bigint-agent-handoff.md` and its prototypes, from the primes session |

**How it was checked**
- Source, recorded tuning data and decision records in the repository.
- GMP 6.3 and FLINT 3.6 source, Johansson's FLINT 3.7 paper and Harvey's transform paper, for study only.
- New timings on one noisy 4-core Xeon VM: native, and Chromium 159 with the SIMD build. Trust the ratios, not the absolute times. Differences under about 10% are noise.
- Everything ran in a scratch folder. Nothing in the repository changed.

Words: *digit* = one internal digit (64 bits natively, 32 bits in WebAssembly).

## 1. Findings that are in none of the five documents

### 1.1 The add and subtract loops are slow, and fixing them speeds up almost everything
A plain add pass costs 1.15–1.24 ns per digit natively, more than a multiply-and-accumulate pass (1.01–1.08 ns). The loops in `nat/add.rs` (`add_in_place`) and `nat/karatsuba.rs` (`abs_diff_into`, `sub_in_place`) test an index and rebuild the carry on every digit. Karatsuba and every Toom tier are mostly made of these passes.

I rewrote those three functions in safe Rust, with no CPU-specific code. In the scratch copy, all of the crate's own tests pass (99 with 64-bit digits, 100 with 32-bit, long tests included).

| Chromium 159, SIMD build | Speedup |
|---|---|
| Multiplication, 64 to 3,700 digits (Karatsuba, Toom-3, Toom-4) | 1.18–1.30× |
| Division (Burnikel–Ziegler) | 1.09–1.10× |
| The transform itself, Lehmer GCD | no change (0.95–1.03×) |

Natively, multiplication gains 1.07–1.30× from 32 to 16,384 digits.

### 1.2 Half-GCD throws away work it has already done
`nat/hgcd.rs` calls itself on the top halves, gets back the reduced halves, discards them (`let (m1, _, _) = …`), and recomputes them with full-size products. Reusing them needs only the low halves.

With 1.1 and 1.2 together:
- **Chromium:** plain half-GCD 1.53× faster at 1,500 digits; extended GCD 1.37× at 1,000 and 1.51× at 3,000.
- **Natively:** plain half-GCD overtakes Lehmer at about 1,500 digits instead of about 6,000.

### 1.3 The app never runs the native build
The Rust core runs as WebAssembly on the web **and** on the desktop (`AGENTS.md`, Native core: "native desktop later"; `src-tauri/Cargo.toml` has no Rust-core dependency). So the native transform, which handoff A calls the largest gap, Gemini puts second, and handoff C puts in its second gate, would speed up nothing users run today. It also cannot help WebAssembly, which has no 64×64→128-bit product.

### 1.4 The certificates rest on a multiplication nobody has proved
Gemini A (§2.6) and handoff C (§5.10) say cheap checks such as q·d + r = n let a proof cover only the small primitives. But the check itself multiplies. In WebAssembly, products switch to Karatsuba at 31 digits, about 1,000 bits. That is inside the numerics crate's own 128–2,000-bit range. So "everything machine-checked before release" needs Karatsuba proved too, and Toom above 380 digits, or a stated limit. Checking a product modulo a random prime is only probabilistic.

### 1.5 The numerics crate's open question about 64-bit words in WebAssembly
Exact products of 64-bit words in Chromium, all three methods giving identical bits:

| Words | Rust's `u128` | Four 32-bit products | 32-bit digits inside |
|---|---|---|---|
| 2 | 18 ns | 9 ns | 11 ns |
| 4 | 80 ns | 44 ns | 48 ns |
| 8 | 320 ns | 176 ns | 192 ns |

So 64-bit logical words cost almost nothing extra in the browser, **if** the code never uses `u128` there. `u128` is about 1.8× slower.

### 1.6 Two mismatches to settle before the numerics crate is designed
- **Radius size:** Graphing's request (`x2-numerics-needs.md` §3) says 32-bit radius mantissas. The design says 30.
- **Accuracy near zeros:** Gemini B's convergence test (§4, item 4) requires an error near 2^(−2p) where f(x) is close to 0. Handoff B's contract promises only "an absolute term near zeros", with no size given. A correct `sin` near π with ordinary absolute error would fail Gemini's test. State the term for each function first.

## 2. Gemini A (big integers)

| Claim | Verdict | Evidence |
|---|---|---|
| 3–15× is being left on the table in safe Rust | **Wrong as a general claim** | GMP with hand-written assembly is only 2.2× faster at 256 words, 2.5× at 1,024 and 2.8× at 4,096. It is true for some functions (roots) and for 1–2 word numbers. |
| Toom is late because it allocates at every node | **Wrong** | One scratch buffer per product (`mul.rs`, `scratch_len`); 2 allocations at every size from 100 to 20,000 digits. |
| Toom is late because it divides by 3, 5, 15 the slow way | **Wrong** | `toom.rs`, `divexact_by_odd_in_place` already does exact 2-adic division. This is also Gemini's "immediate micro-win". |
| The 380-digit Toom-3 threshold is 3–4× too high | **Partly** | GMP's own values are 32–125 (median 66). But here Toom-3 only draws level at about 200–250 digits, and moving the threshold gains about 3%. The real cause is 1.1. |
| Three "26/27-bit primes" | **Wrong** | The primes are 31, 31 and 29 bits. 26 and 27 are the powers of two inside them. |
| A 62-bit transform would win natively from 1,000–2,000 words | **Right** | My prototype: 1.3× Toom-4 at 1,024 words, 1.8× at 2,048, 2.8× at 8,192, when it fills a power of two. Just past one it loses (0.61× at 1,025), so it needs the truncated version. Rebuilding its tables on every call moves the win to about 2,000. |
| 48- or 56-bit pieces make the transform 2–3× shorter | **Wrong arithmetic** | From 32-bit pieces that is 1.5× and 1.75×. With three such primes, 64-bit pieces fit. |
| Harvey's butterfly: one high and one low product, no branches | **Partly** | The paper's algorithm uses one high and **two** low products, plus one conditional subtraction. |
| A native transform "immediately wakes up" Newton division and half-GCD | **Wrong** | The SIMD browser build already has a winning transform, and both are still never chosen there (Newton 0.83× at 28,367 digits; half-GCD 0.91× at 3,391). |
| Plain half-GCD being `NEVER` is a bug, because it does less work | **Wrong diagnosis** | Plain Lehmer tracks no matrix; tracking one costs 1.5–2.4× more. GMP has the same order in 88 of the 98 tuning files that list both. There is an inefficiency, though: see 1.2. |
| Small numbers pay 10–30× for allocation | **Right only at 1–2 words** | About 20× or more at 1–2 words, 5–6× at 3–4, 2× at 8. |
| Safe SIMD needs no `unsafe` with a compile-time target | **Wrong for x86** | Compiler test: error E0133 even with `-C target-cpu=x86-64-v3`. True for WebAssembly. Moot after your decision against CPU-specific code. |
| Unrolled 1–8 word kernels reach `mulx`/`adcx`/`adox` | **Mostly wrong** | The default build has no `mulx`; no `adcx`/`adox` appears even when allowed. Fixed-size kernels still gain 2–3× up to 4 words and almost nothing from 8. FLINT's fast kernels are assembly. |
| `divsteps` should replace Lehmer | **Wrong above about 64 words** | My prototype: 1.3–1.6× faster at 4–32 words, equal at 48–64, half the speed at 1,024. It also cannot provide `ext_gcd_until`, which needs Euclid's own sequence. |
| `div_exact` runs a full division | **Right** | `division.rs`, `div_exact`. |
| Build Bernstein's scaled remainder tree | **Already tried** | Graphing measured it: it "lost at every size" (`x1-exact-spec.md`, measurement 4). |
| An exact `mul_shr_round` keeps results independent of digit size | **Right** | The exact fallback makes it safe. Exactness and ties can be read from trailing zeros first, which avoids needless fallbacks on short numbers. |
| Faster code does not change the work budgets | **Right** | `cost.rs` depends on operand sizes only. |
| `Hash` is safe if it hashes canonical 64-bit words | **Right, but nobody needs it yet** | Equation already shares equal expressions, and every map keyed by a `BigInt` today is an ordered one. |
| Wide arithmetic is at phase 3 | **Outdated** | Phase 4 on the official list. The proposal's own page still says 3. |
| Integration owns the numerics crate | **Outdated** | The numerics session has owned it since 2026-12-24. |

## 3. Gemini B (certified numerics)

The numerics session already checked this reply (`certified-numerics-findings-2026-12.md` §8). I agree with its corrections and re-checked these:

| Claim | Verdict |
|---|---|
| No retry loop for elementary-function midpoints; specify the arithmetic bit by bit | **Right** |
| Rounding away a digit-dependent product does not restore determinism | **Right.** It needs fixed 64-bit words or an exact fallback. |
| `i64` exponents are enough | **Right.** Graphing's largest gaps are about 10^12 bits. |
| 30-bit radius: a product of two fits 64 bits with 4 to spare | **Right** |
| Stored constants as floors nest exactly | **Right** (also Theorem 11.1 in the FLINT 3.7 paper) |
| Endpoint evaluation only where the function is monotone | **Right** |
| log 2, 3, 5 **and 7** from atanh(1/31), (1/49), (1/161) | **Wrong.** These give 16/15, 25/24 and 81/80, so 7 never appears. |
| Rectangles beat disks because disks wrap badly | **Right choice, wrong reason.** Rotation inflates rectangles, not disks. The good reason is branch cuts. |
| The allocation-free small path is mandatory | **Supported.** Graphing's big case spends 7.1 of 10.2 s in balls of 64–512 bits, exactly where allocation costs 2–20×. |
| The convergence test formula | **Conflicts with the contract**, see 1.6. |

## 4. The three handoffs

**Handoff A: accurate on facts.** The API list, line counts, primes, limits, thresholds and the 146,670 checks all match. Corrections:
- Newton division and half-GCD do **not** follow from a faster transform (table in §2).
- "Plain GCD never uses half-GCD" was measured only to 3,391 digits. Natively it wins from somewhere between 3,400 (handoff C's runs) and 6,000 (mine).
- It misses the slowest functions: the roots.
- Ownership and the G1/G2 triggers changed on 2026-12-24.

**Handoff B: accurate where I could check.** The paper confirms the switch points (3, 32, 600 and 65,536 words), the 523 KiB of tables, the 4–8 multiplications per exp and the speed ranges. FLINT's source confirms `double` in `mag_exp`, `mag_log` and `mag_sqrt`; `acb_get_mag` uses it only through `mag_sqrt`. I did not repeat its FLINT timings.

**Handoff C: reliable; its main numbers reproduce.**

| Claim | My result |
|---|---|
| `isqrt` is 17.5–72× slower than GMP; cube roots 9–67× | 18–71× and 9–76× |
| Its simple square-root rewrite gains up to 11× | 1.7× at 256 bits, 7.6× at 8,192, 11.5× at 128,000 (native) |
| Division makes 525 allocations at 1,000 digits, extended GCD 841 | identical counts |
| A new browser transform layout gains 1.33–1.42× (SIMD) | 1.30–1.47× |
| `MontgomeryCtx::mod_mul` is slower than multiply-then-divide | 1.8× at 4 digits, 3.7× at 64 |
| `lcm` is written privately 7 times | confirmed |

Corrections to handoff C:
- **The X1c division figure may not be wrong (its §5.8).** It read "one 63,000-bit division" as 126,000 ÷ 63,000 bits, which I measure at 2.70 products. A 63,000-bit number divided by 31,500 bits costs 0.92, much nearer the recorded 0.72. The note does not give the shape, so ask Graphing. Its Barrett result still holds: 1.1–1.2× faster on remainder trees.
- **It does not say the app ships no native build** (1.3), so its native transform should come later.
- **Its browser-transform crossover will move.** At 1,000 digits the new layout takes 0.222 ms; Toom with the add-loop fix should take about the same. Fix the loops first, then tune.
- `div_exact` is in `division.rs`, not `div.rs`.

## 5. Recommended order

1. **Add/subtract loops and half-GCD reuse** (1.1, 1.2). Small, internal, no interface change, helps the browser now. Then re-tune the thresholds. `carrying_add` needs Rust 1.91 and the published crate promises 1.88, so write it with `overflowing_add` or raise that promise.
2. **Square and k-th roots.** The biggest measured gap. Needs your decision, because `AGENTS.md` says existing public functions keep their bodies.
3. **The 1–8 word path,** designed once with the numerics session. Everything in the numerics crate stands on it.
4. **The browser transform layout.**
5. **Division scratch buffers, exact division, small GCD.**
6. **Native transform:** when a native desktop build is planned.

## 6. Not checked
- The Ahlbäck–Johansson paper itself (its site is not reachable from here).
- Handoff B's FLINT timings, Gemini B's lattice and proof-tool advice, and its effort estimates.
- My loop and half-GCD changes on the SPIKE1 cases, or against JavaScript's BigInt. Both are required before any merge.
- The faster square root in a browser.
