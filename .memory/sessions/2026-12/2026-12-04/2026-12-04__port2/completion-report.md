# Completion report: PORT2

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
- attribution_basis: live
- Gate labels: G0–G5 backend
- Plan: `docs/architecture/calculus/integration-port2-spec.md` (approved 2026-12-04)

## Gates

- **G0, scope by execution: done (2026-12-04).** See [g0-scope.md](g0-scope.md).
  - 89 exponential cases ran through New Integration's service: 51 antiderivatives, 29 non-elementarity proofs, 3 rational, 5 unsupported and 1 invalid. All 79 artifacts replay.
  - **The scope to port:** 30 kernel files (2,016 code lines), plus the exponential branches of files PORT1 ported.
  - **Moved to PORT3:** 38 never-run files (3,513 code lines): the recursive RDE, limited integration and the logarithmic decision.
  - **Not ported:** TypeScript's 11 saved-format files.
- **G1, the exponential field and normalization: done (2026-12-04), reported before the commit.** See [g1-exponential-field.md](g1-exponential-field.md).
  - The `Differential` trait (the owner's design), Q(x)(t), its admission, the generalized normalization and the execution input.
  - All 86 corpus vectors and 34 law vectors match TypeScript byte for byte, natively and in both WebAssembly builds. PORT1's records are unchanged where compared.
  - Rust is 53× faster on normalization, admission and input, and 2,415× faster on derivatives in Q(x)(t).
- **G2a, Hermite reduction in t and the residues: done (2026-12-04), committed without a report by the owner's decision for this gate only.** See [g2a-hermite-residues.md](g2a-hermite-residues.md). All 80 vectors match TypeScript byte for byte, natively and in both WebAssembly builds.
- **G2b, the Laurent part through the Risch equation, and the candidate: done (2026-12-04), reported before the commit and committed with the owner's OK.** See [g2b-laurent-candidate.md](g2b-laurent-candidate.md).
  - The rational Risch equation, the Laurent part term by term, and the candidate with its conditions.
  - All 80 vectors (now with the candidate) match TypeScript byte for byte, natively and in both WebAssembly builds. The outcomes are G0's: 51 elementary, 24 nonconstant-residue, 5 Laurent.
  - Rust runs the whole decision 119× faster (per-case median 56×).
- **G3a, verification and proof kind 2 for exponential answers: done (2026-12-04), committed without a report by the owner's decision.** See [g3a-exponential-answers.md](g3a-exponential-answers.md).
  - All 51 corpus answers certify, export, replay and re-encode identically.
  - Every tampered value and byte is rejected, and so are correct but non-canonical answers.
- **G3b, non-elementarity proofs: done (2026-12-04), reported with G3's gains before the commit, and committed with the owner's OK.** See [g3b-nonelementary-proofs.md](g3b-nonelementary-proofs.md).
  - All 29 corpus proofs round-trip, and every tampered value and byte is rejected.
  - **G3's gains:** verification 54× faster, export about 36,000×, proofs 524× smaller; Rust saves the 4 proofs TypeScript cannot.
- **G4, the readability algebra for exponential answers: done (2026-12-04), reported before the commit and committed with the owner's OK.** See [g4-readable.md](g4-readable.md).
  - All 51 answers pass the derivative check, and every answer with logs (19) reads fully familiar.
  - 70 of 86 conditions are proved always true.
- **G5a, the contract, records and parity for exponential results: done (2026-12-04), committed without a report by the owner's decision.** See [g5a-contract-records.md](g5a-contract-records.md).
  - All 83 exponential records round-trip into today's documents, and all 86 are identical to TypeScript's.
  - PORT1's records are unchanged, except its 2 exponential cases, which are now answered.
- **G5b, the widened corpus, budgets, timings and the parity report: done (2026-12-04), reported before the commit and committed with the owner's OK.** See [g5-parity.md](g5-parity.md).
  - The corpus has 111 cases, and all 108 exponential records are identical to TypeScript's everywhere.
  - Plain WebAssembly is 113× faster (median 20×).
  - The budgets are unchanged.
- **PORT2 is complete with G5b.** The pull request is held by the owner's decision until they explain the repository's changes elsewhere.
