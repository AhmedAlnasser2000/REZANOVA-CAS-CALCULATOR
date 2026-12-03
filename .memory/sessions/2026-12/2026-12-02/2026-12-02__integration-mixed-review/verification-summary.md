# Verification summary: Integration mixed-decision and readability review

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
- Repository baseline: `cd42645f` (main, W0A-3 BIGINT2 part 2c)

## Exact computations

The scripts use Python 3 with sympy 1.14.0 in a scratch virtual environment. They are research evidence, not app code or repo tests, and they are kept out of git, in the ignored `.task_tmp/2026-12-02__integration-mixed-review/checks/` folder, because no milestone has been launched. All four were rerun on 2026-12-02 with the same output:

| Script | Result |
|---|---|
| `fixtures.py` | The printed map does not land on E_x; the corrected map does. Φ(P0±) = (±2, −6x / −10x); Φ(R+) = (4x + 22, 30x + 120). Δ(0) = 921600, Δ(1) = −2476800. j is non-constant. **P9: D(ln g) = f exactly.** |
| `n8.py` | At x = 0: Q1, Q2, Q3 have order 2; U(2Q_R) = 17/4. At x = 1: U(4Q1) = 513/49, U(4Q2) = −47/9. Q1 + Q2 = Q3 and Φ(R−) = Q3 − Q_R at both points; symbolic U(Q1 + Q2) = x² − 8. |
| `manin.py` | Gauss–Manin matrix over Q(x). Each combination that should vanish lands exactly in the image of ∇: Q1 + Q2 − Q3 (c = −x/2), doubling (c = (2x² − 5)/(3x)), negation (c = 0). |
| `manin_decide.py` | δ squarefree, trace 0, nilpotent residues, residue at infinity with eigenvalues ±1/2. The only relations are multiples of (1, 1, −1, 0), both under the proved bound (degree ≤ 1, no poles) and in the wider search (degree ≤ 14 over δ²). |

## Code reading (not run)

- **The one-exponential path picks one generator** from the least common multiple of the rate denominators: `src/lib/symbolic-engine/integration/core/exponential-normalization-classification.ts`, lines 28–42.
- **The tower admission records a dependent exponential's least radical index:** `core/structured-differential-admission.ts`, line 31.
- **The schema-7 integration validator accepts exact field lists:** `src/lib/result-contract/current/integration-schema.ts`, lines 122–146.

## Literature checks (live search, 2026-12-02)

- **Verified:**
  - Blake Part III p. 6, from the downloaded full text: 14 changed answers, 7 false certificates.
  - Bronstein 1992 abstract ("algebraic and primitive adjunctions"; pp. 413–440).
  - Shioda 1990 citation; Schütt–Shioda 2019, Ergebnisse vol. 70.
  - Manin's theorem of the kernel (Bertrand, *Revisiting Manin's theorem of the kernel*, AFST 2020; Bertrand–Pillay, arXiv 1502.02012).
  - Miller 2012 thesis record and abstract.
- **Not verified:**
  - arXiv 2512.25009 (not found);
  - arXiv 2603.24666 (a different paper);
  - Bronstein ISSAC '91 pages;
  - any published algorithm that uses the Manin map to decide span membership (none found; the amendment agrees).

## Not run

- **No app, unit, UI or Playwright checks.** Nothing app-visible changed.
- **Memory validation:** `node tools/validate-memory-protocol.mjs` passed on the committed tree (2026-12-03).
