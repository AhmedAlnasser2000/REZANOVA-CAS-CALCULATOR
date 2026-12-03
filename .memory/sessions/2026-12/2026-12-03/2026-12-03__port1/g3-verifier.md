# PORT1 G3: the verifier and Rust's proof format (results)

Built on 2026-12-03 in `crates/rezanova-integration`. Reported to the owner, then committed with the owner's OK.

## What G3 contains

- **`verify`:**
  - `certify_rational` computes each log term's certificate in Q(x)[a]/(q): the inverse of S (by unit analysis), h = w·S′·S⁻¹ and its trace. It then calls the check.
  - `check_rational` (`verify/check.rs`) checks by identities alone:
    - the candidate's integrand is the separately supplied target;
    - **canonical form:** the polynomial part has no constant term, every log argument is monic in x, and every weight is the residue a reduced mod q;
    - **each term:** the modulus is monic, nonconstant and square-free; the term is reduced; the norm is nonzero and equals res_a(q, S); S·S⁻¹ ≡ 1; h·S ≡ w·S′; the trace equals Newton's power sums;
    - **the whole answer:** rational part′ + Σ traces equals the certificate's derivative, which equals the target;
    - **the conditions:** the input denominator, the rational denominator and the log norms, in order.
- **`proof` (format v1, compact binary):**
  - the magic number `RZNI`, then the version and kind;
  - the target, the candidate and the certificate.
  - **Canonical:** minimal varints, minimal integers, reduced rationals, trimmed polynomials and canonical fractions. Anything else is rejected, and a decoded proof must re-encode to its own bytes.
  - **Bounded decoding:** 16 MiB, 100,000 values, depth 64.
  - **Replay:** normalize the supplied input, decode, require that the proof belongs to this integrand, then check. No producer runs, and a test reads the replay path's source to keep it that way.

**What the mutation tests found.** Three forms change the shown answer but not its derivative, so a derivative check alone accepted them:
- a constant added to the rational part;
- a log argument scaled by a constant;
- a modulus changed so that the weight still matched at the new roots.

The check now requires the canonical form, as the TypeScript kernel's Hermite and LRT checks do. Every corpus answer satisfies it, and every tampered value and byte is rejected.

## Gains over the TypeScript kernel

**Method:**
- **TypeScript:** New Integration's real service under the app's limits; its own `verification` and `export` timings and artifact size; mean of 3 runs per case.
- **Rust:** an optimized native build; `certify_rational`, `encode_rational` and `replay_rational`; mean of 5 runs.
- **The cases:** 111 corpus cases that both answer. Scratch scripts are in `.task_tmp/port1/`.

| | TypeScript | Rust native | Gain |
| --- | --- | --- | --- |
| Verification, all 111 cases | 62,316 ms | 833 ms | **75×** (per case: median 69×, from 24× to 132×) |
| Export (saving the proof) | 5,723 ms | 0.48 ms | about 12,000× |
| Saved size, all 111 cases | 14,475 KiB | 62.9 KiB | **230× smaller** (median 254×) |
| Largest case (`seeded-10`) | 291 KiB, verified in 7,847 ms | 1.5 KiB, verified in 128 ms | 194× smaller, 61× faster |

- **Reopening a saved problem** (Rust replay: decode plus identity checks, no producers): 324 ms in total for all 111 cases.
- **The cap cases:** TypeScript stops at its 2,048-bit cap during verification on three corpus cases. Rust verifies and replays all three:

| Case | Rust verify | Rust replay | Proof size |
| --- | --- | --- | --- |
| ∫1/(x⁷ − x − 1) | 120 ms | 88 ms | 1,817 bytes |
| `seeded-9` | 247 ms | 68 ms | 1,966 bytes |
| `seeded-16` | 149 ms | 40 ms | 1,532 bytes |

- **TypeScript's memory:** running the corpus in one process, TypeScript exhausted its 4 GB heap after about 90 cases, so the measurement had to be redone one process per case. Each case runs fine on its own, so the memory accumulates across integrations. Rust ran all 114 cases five times in one process.

**Read these numbers fairly:**
- **The saved contents differ.** TypeScript's artifact also holds the request, the normalization evidence and the correspondence. Rust's proof holds the answer and its certificate, and replay normalizes the supplied input again. The size gain is mostly the format, but not all of it.
- **TypeScript's export** also builds the whole envelope and checks its bounds.
- **These are native numbers.** The app will run WebAssembly, which G5 measures.
