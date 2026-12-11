# Completion report — W2b number fields

Date: 2026-12-11. Specification: `docs/architecture/equation/w2-spec.md` (§5, decisions 11–21).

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

W2's number-field gate (plan approved, user decisions 2026-12-11):
- Trager's method and Belabas's relative van Hoeij, both built and kept by measurement (decision 11);
- the library, plus Equation's zeros of polynomials with algebraic coefficients (decision 12); CAD's fibers stay for W2e or W3;
- a handoff to Gemini first (decision 13).

After the review the user chose: the primitive element as a tower (14), the modular gcd in K[y] measured first (15), polredbest-lite, the multimodular resultant and composed sums deferred unless measured (16), and the exact-count stop (17). After the measurement: the relative van Hoeij by default (18), a re-pin (19), two benchmark cases (20), and L² kept off (21).

## What was built

- **The handoff and the review:** `docs/architecture/equation/w2b-number-fields-handoff.md`; Gemini's reply and its evaluation (`gemini-review.md`, `review-evaluation.md`), with the papers the user brought read in full. The review's corrections C1–C3 are in the design; C1 (the multiplier M′(θ′)) proved load-bearing (below).
- **The profile** (`profile.md`, `profile-report.md`): the several-generator searches cost 154.7M units on the recorded runs, all of it in tensor-product norms larger than the true field's degree.
- **The library** (`crates/rezanova-equation/src/core/algebra/`): the number field K = ℚ[z]/(m), Trager's method, the relative van Hoeij (degree-one primes, CLDs times M′(r_a), W2a's lattice and cut, the rebuild against 𝔭^a's reduced basis, proof by exact division), and `factor_over_k` with the method in `Factoring.nf`.
- **The wiring** (`crates/rezanova-equation/src/core/decision/`): several algebraic coefficients go to one field through a primitive element built as a tower, every image checked exactly; the zeros are split there by the one-field splitter, with the exact-count stop.
- **Tests:** both methods compared on factorizations known by construction; the primitive element and the zeros compared with today's tensor norm and Liouville filter; the proof step offered every partition of a known case.
- **Measurement:** `tests/number_field_measure.rs` (`measurement.md`, `measure-report.md`).
- **Benchmark:** w2-numfield-004 and w2-numfield-005.

## Results

- **No recorded answer changed:** all 23,018 recorded vectors give byte-for-byte the same output as on main, with either method.
- **Speed:** the relative van Hoeij beat Trager on 24 of 31 stress polynomials, by up to 636 times. Trager wins on small polynomials over larger fields, as Belabas observed.
- **The several-generator searches** dropped from 154.7M to 34.9M units. The primitive element is now most of their cost.
- **The mutations** found two gaps in the tests and one test that ran out of memory; all three are fixed (`verification-summary.md`). Without M′(θ′) the relative van Hoeij calls Φ₁₅ irreducible over ℚ(1000·√5), so the review's C1 is a correctness fix, not only a speed one.

## Left open

See the specification's §5.5: route (b) for the zeros; two of the three assignment shortcuts; a cache of the primitive element per run; Belabas's Strategy B; CAD's fibers (W2e or W3). The parked slow run that ran by accident (`slow_response_outputs_are_the_same_everywhere`) fails on work because its pin predates W2a's cache; it stays parked for SLOWRUNS1.
