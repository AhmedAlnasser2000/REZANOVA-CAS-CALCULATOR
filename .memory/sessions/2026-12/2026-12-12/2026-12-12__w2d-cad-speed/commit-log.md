# W2d commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Commits (branch `claude/w2-next-gate`)

0. `c589034b` 0/n: the profile meters (inclusive work by section, feature `profile` only) and the systems-and-CAD measurement, taken to choose the next gate.
1. `00d672d0` 1/n: records (W2c's close-out; decisions 33–37; the gates renamed, W2d CAD speed and W2e F4; virtual substitution to W3) and the dossier's profile; the sign and fibre meters.
2. `667a0da5` 2/n: the eight CAD stress cases in the benchmark (decision 37; `w2-cadspeed-001`–`008`, weekly lane: six gaps, two finished at rung 3 for review), QEPCAD B cross-checks with verdicts read by hand (agreement checked algebraically and at sample points), and the Gemini handoff (`docs/architecture/equation/w2d-cad-speed-handoff.md`).
3. `42f2fef0` 3/n: review A of the handoff (`review-a.md`, verbatim) and its evaluation (`review-evaluation.md`); case 8's equality point corrected; the unconfirmed "Strzeboński exact zero test" attribution annotated in the spec and roadmaps. Review B still to come.
4. `460082f6` 4/n: review B of the handoff (`review-b.md`, verbatim) and the evaluation of both reviews (`review-evaluation.md`), with a correction of mine: the verifier checks samples, it does not prove set equality.
5. `96157e38` 5/n: decisions 38–45 and spec §7 (W2d's design); the papers the user brought, read and recorded in the evaluation; the reviewers named; roadmaps (W2, W3, Now).
6. `540f6402` 6/n: Gate 0 instrumentation (feature `profile` only): exclusive sections, sign kinds and precisions, fibre captures with replay and W2b's field build, homogeneity flags, the verifier-order experiment; `tests/cad_measure.rs`.
7. `58b66183` 7/n: budget-stopped signs labelled; the Gate 0 report (`gate0.md`, raw reports).
8. `525b4d58` 8/n: decisions 46–48 and spec §7.2.6 (the tower).
9. `ecef11c7` 9/n: the verifier's ranked legal orders (sotd), its own refinement cache, `CadSettings`, bound-variable orders within quantifier blocks (`cad_problem_in`); decisions 49–50; the responses' work pin re-pinned (`pins.md`).
10. `f3ef2f5b` 10/n: known zeros (sections' own basis elements and nullified ones), `CadSettings::known_zeros`, a unit test against the setting off; the responses' work pin re-pinned.
11. `b90103d7` 11/n: clippy's argument limit on `sector` (10/n was committed with a clippy failure the chained command did not stop on): the parent cell's sample, signs and nullified basis elements travel as one `Parent`. No behaviour change.
12. `7695da84` 12/n: sectors first and sectors only at bound levels (`CadSettings::sectors_first`, `sectors_only`), with unit tests against both off; pins unchanged.
13. `42949609` 13/n: direct isolation over ℚ(θ) for sectors-only stacks (`cad/field_roots.rs`, `CadSettings::field_sectors`), gcds by specialized subresultants (`recursive::subresultant_prs`); decision 51, the verifier lifting sectors only where the solver does (`CadSettings::verifier_sectors`); unit tests; case 8 solves and verifies; pins unchanged.
14. `cfbe563b` 14/n: the homogeneity split (`cad/homogeneous.rs`, `CadSettings::homogeneity`), off by default (decision 52) after case 8 measured worse with it; unit tests with it on; pins unchanged.
15. `5ca09a7b` 15/n: the norm over the sample's tower of section polynomials (`fiber.rs::tower_norm`, `CadSettings::tower`), threaded through lifting and the region builder's merge checks; profile sections for describing regions; unit tests; the responses' work pin re-pinned; the case-4 finding in spec §7.4.
16. `cafd4b69` 16/n: decisions 53–54; exact zero decisions (`sign::sign_within`, `fiber::vanishes_exactly`, `CadSettings::exact_zeros`), the tower passed to signs; unit tests; the responses' work pin re-pinned.
17. `982b4288` 17/n: the remaining CAD zero tests (nullified coefficients, region leading coefficients) through the exact test (`fiber::sign_exact`); Liouville's bound only in the fibre filter, counted; the responses' work pin re-pinned.
18. `74b8b908` 18/n: decision 55 (the sweep and the signed-resultant/Sturm–Tarski queries not built, by measurement); decision 54 reconfirmed.
19. `7bf51f33` 19/n: mutation checks (ten of ten caught), the zero test's missing case, `verification.md`.
20. `b50b6945` 20/n: the eight stress cases after the build (`stress-final.md`).
21. `cab3a633` 21/n: Playwright evidence on the real Equation page (`verification.md`, `screenshots/`).
22. `4af33333` 22/n: open questions (describing CAD answers, case 7's verifier, the homogeneity split).
23. `8a02530a` 23/n: decision 56 (the stress cases' grades re-pinned), `grades.tsv` and `report.md` from the weekly lane, spec §7.6–7.7, the gates in `verification.md`.
24. `156d99b6`: `main` merged in (Integration's PORT4 G9–G10, #109); `.memory/decisions.md` kept both sides' entries.

**Merged** as #110 (merge commit `8f0ff82e`, 2026-12-12). Close-out records are in W2e's first commit.
