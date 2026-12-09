# Completion report — W0C-1 PORT3

Date: 2026-12-08. Specification: `docs/architecture/equation/w0c1-port-spec.md` (§9 findings, §10 results, §13 PORT3).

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## What was asked

Port the closed-form and constants routes with the certified numerics they use, the third of W0C-1's four parts. The user decided (2026-12-08): one pull request on a new branch `claude/w0c1-port3` from `main`; the runs over 1 s in TypeScript go to a file of their own; the real restriction stays in PORT4. On 2026-12-09 the user decided those 13 slow runs run in no lane until their gate, to be discussed after PORT3 (a slow run may come from a poor optimisation, missing machinery or broken logic), with their times recorded once. Where TypeScript stopped on its work limit, a verified Rust answer is "better" and a Rust stop equal (2026-12-07); wrong answers found in TypeScript are brought to the user first.

## What was built

1. **Certified numerics:** `numeric/isolated` and `cover` (isolated real zeros, the exclusion cover), with `composition/derivative` and `range`. The Krawczyk test moved to PORT4: only certified system points use it.
2. **The leaf modules** of `composition/`, `constraints/`, `generators/` and `periodic/`, checked against TypeScript on the same calls with node counts (`core/leaf_cases.rs`, 47 cases).
3. **The closed-form cycle** (eleven files that call one another), the verifiers, the rest of `parameters/constants` and `parameters/specialize`; the router answers the closed-form and constants routes.
4. **Isolated roots** in the document and read back through `certifyIsolated`.
5. **The vectors:** the referee's share gains the two routes (686 ordinary runs, 13 slow); the harness gains the "better" tally; the slow file was checked once in release (64-bit and 32-bit digits, both WebAssembly harness builds) and now runs in no lane, the referee keeping its recorded lines; the Node and Chromium engine checks; a PORT3 benchmark set.
6. **TypeScript's own suites** for these modules, ported with their cases and expected answers (103 tests, about 220 decided problems), and `core/test_support.rs` (TypeScript's `describe`).
7. **Records:** spec §9, §10 and §13, the roadmap row, current state, the journal and this dossier.

## Results

- All 699 PORT3 runs match TypeScript byte for byte, the 16 isolated-root answers included; with PORT2b's, 1,739 response vectors: 1,738 byte for byte, 1 by meaning (L1257/complex). All equal by meaning in the product mode.
- The same work and digests natively with 64-bit and 32-bit digits and in both WebAssembly builds; PORT1's, PORT2a's and PORT2b's vectors unchanged.
- No run stops where TypeScript answered; the 5 TypeScript stops stop in Rust too ("better": 0).
- Every Rust document passes the schema-7 validator in Node (both builds; 1,739 on 2026-12-08, the ordinary 1,726 since) and Chromium (1,726).
- Speed (best of 3): PORT3's 686 ordinary runs take TypeScript 16.9 s, native 5.1 s, WebAssembly 7.9 s (median 2.88× faster in WebAssembly); the 13 slow runs TypeScript 44.6 s, native 25.8 s, WebAssembly 65.0 s, L430 over ℂ alone 56.1 s in WebAssembly against 29.5 s in TypeScript (spec §10).
- 8 of 8 mutation checks caught.

## Fixed while porting (Rust only)

- `iroot` built 2^k to check a root for a huge k (a 16 GiB allocation); it now returns early, as TypeScript does.
- `ipow` charged 1 or −1 raised to a huge power as a huge number, so `2ˣ + 3ˣ = 6` and run L76 stopped where TypeScript answered; 0, 1 and −1 are one word now (charged as e = 1, so every pinned work count stays).

## Found in TypeScript (spec §9)

- The closed-form verifier's guard for single-point intervals compares objects, not values, so it never skips (no answer reaches it; W1).
- As in PORT2a, the verifier's leaf-level checks run after the set comparison and cannot fail without a wrong decision (W1).

## What is next

The slow runs' gate, discussed with the user after PORT3 (open questions, 2026-12-09). PORT4 on a new branch from `main` after this merges: CAD, systems, parameters, formulas, the real restriction and the router.
