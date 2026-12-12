# Commit log — W2c several variables

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## Commits

Branch `claude/w2c-several-variables`, made from `main` at `803b5f73` (W2b, #107).

1. `8caebc68` 1/n: W2b marked merged; W2c's plan and the user's decisions recorded (`docs/architecture/equation/w2-spec.md` decisions 22–25).
2. `3f382a00` 2/n: test-only `profile` hooks at the three wiring points and `tests/profile.rs::profile_multivariate_shapes`.
3. `c4b73c8b` 3/n: the profile's report and analysis (`profile.md`, `profile-report.md`) and the handoff for the outside review (`docs/architecture/equation/w2c-several-variables-handoff.md`).
4. `3cc0d05a` 4/n: notes on the first batch of papers the user brought (`literature-notes.md`).
5. `2c46b8a1` 5/n: notes on the second batch (Lecerf 2010, 2007 and 2006; Wang 1978), two first-batch conclusions corrected, and the handoff revised against all nine papers.
6. `379eebb1` 6/n: notes on the third batch (BHKS 2009, Mignotte 1974, Javadi–Monagan 2009) and the handoff refined with them.
7. `e3ad1c32` 7/n: Gemini's review (`gemini-review.md`), its evaluation (`review-evaluation.md`) and the user's decisions 26–28.
8. `1068a9ea` 8/n: notes on Lee's thesis, the evaluation updated with them, and the spec's W2c section (§6).
9. `65f713e4` 9/n: the recursive type moved to the algebra layer (CAD re-exports it); helpers for several variables; series arithmetic over F_p and ℚ; Lecerf 2010's bivariate factorization modulo a word prime, with BHKS's Newton-polygon equations and the exact rebuild over ℚ; their tests.
10. `f95c38b9` 10/n: multivariate Hensel lifting modulo p^k with known leading coefficients (`mv_hensel.rs`); Wang's EEZ with his leading-coefficient distribution (`wang_eez.rs`); Lee's hybrid with Kaltofen's leading coefficients (`hybrid.rs`); the subset fallback (`mv_recombine.rs`); Lecerf 2007's Algorithm 1 modulo a word prime (`lecerf2007.rs`); the dispatcher `factor_zx` with its exact shortcuts and a square-free image certificate before Yun (`factor_multivariate.rs`); `Factoring.mv2` and `Factoring.mvn`; `Ctx::capped`; their tests.
11. `daa73f4e` 11/n: the lifting's residuals by convolution with the Diophantine data kept per stage (speed only); the wiring at CAD's projection, the cells and the product split under `Factoring.mv_cap` (provisional 10⁸); `tests/multivariate_measure.rs`; the text parser moved to `multivariate_text.rs` (tests and `profile` only). The recorded vectors are not re-recorded yet: their changed outputs await the user's approval.
12. `e44b5ca6` 12/n: the multivariate helpers walk the recursive tree and charge per node; the changed outputs listed (`changed-vectors.md`).
13. `690c22da` 13/n: W2c's code rebuilds polynomials with `build` and `reorder` (sorted terms) instead of CAD's `from_terms` and `permute`; `main_variable` reads the leading coefficient directly; `recursive::add` borrows coefficients (same charges). Speed only.
14. `193be4aa` 14/n: the measurement (`measurement.md`) and the user's decisions 29–32: EEZ for two variables, the hybrid for more, the cap at 10⁸ work units, the changed runs approved; the defaults set.
15. `c0a3f3d3` 15/n: the 72 approved response vectors re-recorded from Rust's referee-mode output and the responses' work pin re-pinned (decision 32).
16. `c29c8057` 16/n: records (journal, current state) and the work-budget test.
17. `0ea9b959` 17/n: the mutations (11 of 12 caught; `verification.md`) with four targeted tests; `kaltofen` opened to the crate for its test; the budget test's clippy finding fixed.
18. `b246907e` 18/n: six W2c benchmark cases (five pass, one weaker form; proposed for approval with the pull request), the page checked with Playwright (`screenshots/`), the bad-prime test and mutations 13–14, the npm Equation checks; spec §6.6 (results) and §6.7 (open); the roadmaps (the multivariate gap closed); records.
19. `23a25812` 19/n: the page evidence redone full page with "Verified exactly" and "Conditions used" open (AGENTS.md's visual rule asks for the detail cards); `verification.md`.
20. 20/n: the scoped Rust gate on 18/n recorded (passed); then the pull request.
