# Completion report — PRIMES1 (rezanova-primes P0 + P1)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: implementer and reviewer subagents of this session on claude-sonnet-5-6, claude-opus-5-5 and claude-fable-5-2 (claude)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live


Date: 2026-12-24. Branch: `claude/happy-gates-m65ahp`, delivered as two commits on `origin/main` `1aa2f50d` (`commit-log.md`). Spec: `docs/architecture/primes/primes1-spec.md`.

## 1. What was built

- **P0, foundations.** The crate and its test-only check crate (`rezanova-primes-check`), with CI and policy wiring; the answer types; the work meter on bigint's `Cost`, with `COST_MODEL_VERSION = 1`; ChaCha12 streams; golden cases run natively and in WebAssembly.
- **P1, machine words.**
  - Montgomery arithmetic to 128 bits.
  - Strengthened BPSW (2021) for u64 and u128.
  - A mod-30 segmented sieve, with next and previous prime.
  - The factoring cascade to 128 bits: trial division, perfect powers, rho, micro-ECM with Lucas chains, SQUFOF, Hart, and tiny ECM.
  - Pratt certificates, with a small independent checker.
  - The frozen PARI/FLINT data run in full (23,527 rows), a budget sweep, and measurements that fixed the method order.
- **Moved in from the roadmap's P2:** strengthened BPSW, Pratt certificates and the v1 checker. P2 is now the N±1/BLS provers, the forgery corpus, the export formats and the proof-tool study.

## 2. Targets against their references (native, one thread; spec §6.1)

| Function | Target | Result (median) | Reference |
| --- | --- | --- | --- |
| `is_prime_u64`, random odd | under 1 µs | **42 ns** ✅ | FLINT 0.10 µs, PARI 0.40 µs |
| `factor_u64`, 64-bit semiprime | about 40 µs | **39.6 µs** ✅ (accepted by you on this measure) | YAFU 32 µs (another CPU), FLINT 400 µs, PARI 275 µs |
| `factor_u64`, random 64-bit | under 20 µs | **14.3 µs** ✅ (p90 24.5 µs, was 3.38 ms) | FLINT 18 µs, PARI 63 µs |
| `prove_u64`, 64-bit prime | under 30 µs | **15.5 µs** ✅ | — |
| `factor_u128`, 128-bit semiprime | measured | 64.8 ms; all 1,000 frozen ones split | MPQS takes over from 100 bits in P4 |

**Honest caveat on 39.6 µs.** It is each input's fastest sample, on a quiet machine. This VM drifts by up to 1.7×. Three reruns gave 39.7, 39.4 and 47.9 µs, and the median-of-samples measure gives 62.6 µs. The spec says so, and a re-measure on quiet hardware is planned for a later gate.

**WebAssembly is 3–4× slower than native** on the 64-bit paths, with SIMD equal to plain. For example, a 64-bit semiprime takes 167 µs and a 64-bit prime proof 55.9 µs.

## 3. The method order and its evidence

Each method was measured alone, by bit band from 24 to 64 bits, on balanced and unbalanced semiprimes (spec §6.1 table). The resulting order:
1. trial division below 2^12;
2. rho first below 2^32;
3. micro-ECM from 2^32 to 2^64;
4. SQUFOF then Hart only as fallbacks below 2^62;
5. tiny ECM (384 curves) and rho to 128 bits.

Hart's 2^16-step limit was the cause of the old 3.4 ms tail. On unbalanced inputs from 36 to 56 bits, rho beats micro-ECM by 0.1–2.4 µs, but the order follows the balanced rows, since a semiprime is the target. The wasm32 order is inferred from the uniform slowdown, not measured band by band.

## 4. Identical results on four builds

All 286 golden cases (results, certificates and work counts) agree natively (64- and 32-bit digits) and in both WebAssembly builds (plain and SIMD). The final review compared 373 extra cases between native and both wasm builds.

## 5. Forgeries and the checker

- `check` is under 150 lines. It uses only bigint and its own trial division, and holds no tables.
- It rejects all 9 hand-built forgeries:
  - a wrong p − 1;
  - a missing factor;
  - a low-order witness;
  - a composite leaf;
  - both 2^16 borders;
  - a relabelled p + 2;
  - a self-reference;
  - out-of-order nodes;
  - a composite that only Fermat's condition catches (65537·65539), added after a review showed the checker would otherwise accept it.
- It also rejects 55 malformed texts, and huge exponents within milliseconds.
- PARI/GP independently agrees with every golden `prove` line.

## 6. Bugs the reviews caught before delivery

- **Browser sieve (Critical, final review).** `primes_in` listed some composites as prime in WebAssembly only, between about 4·10^10 and 2^40. A square overflowed the 32-bit index type. It is fixed and shown failing before the fix; five golden windows now cover the band.
- **Composite mislabel (Task 8).** A part whose prime test never finished was labelled "composite". It is now `Undecided`.
- **Unused Fermat test (Task 9).** Nothing tested the checker's Fermat condition; a forgery test now does.
- **Two-curve batching (Task 11).** One finished ECM curve could hide another's factor. Answers were not affected; it is fixed with a regression test.
- **"None" versus "stopped" (final review).** `next_prime`/`prev_prime` returned the same "none" for a missing prime and a budget stop. They now return `Result<Option<u64>, Stop>`.
- **Old scope-guard failure (from Task 4).** A repo scope-guard test had failed since Task 4. The cause was the golden files' include paths, now fixed.

## 7. Items settled at delivery, and what stays open

1. **A latent false answer: fixed before delivery, at the owner's word.** If BPSW's parameter search ever runs out (proved impossible for n ≡ 1 mod 8, otherwise expected for about 2^−107 numbers below 2^64), the answer is now decided exactly by strong tests to the prime bases 3 to 41, which with base 2 form the 13-base test proved exact below ψ13 ≈ 3.317·10^24 (Sorenson–Webster); above ψ13 a 128-bit answer stays honestly undecided.
2. **Spec §3 wording** of where `Ok(None)` starts: fixed with item 1.
3. **The interface section for the four sessions** (`interface-relay.md` in this dossier) goes to Equation, Integration, Graphing and the numerics session through the owner. The owner chose to deliver first and fold their answers in afterwards, on the same pull request. Open.
4. **CI:** the full Rust-core suite had not run on this branch; the scoped checks did (`verification-summary.md`). The pull request's CI is its first full run.
5. **The records check and the backup pushes.** The backup pushes during the build went up with the journal-coverage check red, because the git hooks were off in the container. The owner declined a retroactive approval; the journal entry was committed first, the hooks were switched on, and every later commit and push ran them green.

## 8. Delivery

Delivered on the owner's word ("Commit and PR now") as two commits on the latest `main`: P0 (Tasks 1–4, the policy and CI wiring, the approved spec and the scope-guard include fix, so that P0 passes alone) and P1 (Tasks 5–11, the final review's fixes, the latent fix and these records). The four sessions' answers on the interface are folded in later, as follow-up commits on the same pull request.

Every ruling I made on your behalf, and every deferred minor finding, is listed in `rulings-and-minors.md` in this dossier: 63 ledger lines of rulings and owner decisions, and 44 deferred minors.
