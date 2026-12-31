# Changelog

All notable user-facing and release-facing changes should be recorded here.

Calcwiz is in early preview. This changelog is intentionally concise and should not imply full CAS parity.

## Unreleased

## v0.4.0 - 2026-12-31

A rebuilt REZANOVA CAS. Equation and Integration run on new engines in Rust that check their own answers, and the app works in the browser and on phones as well as on the Linux desktop.

### Not in this version

- **Calculate, Table, Matrix, Vector, Trigonometry, Geometry and Statistics are being rebuilt and are not available.** Integration replaces Calculus and finds indefinite integrals; derivatives, limits, series, definite integrals and differential equations are not available yet. Keep v0.3.0 if you need them.
- History from v0.3.0 is cleared at the first start, because its entries belong to the old engines. New work is not written to History yet.

### Added

- **Equation, rebuilt:** systems, inequalities, parameters with every case listed, quantifiers (∀ and ∃) and regions, over the real or complex numbers. Every answer says whether it was verified exactly.
- **Integration, rebuilt:** verified antiderivatives, or a checked proof that no elementary one exists, for rational functions and one exponential family. Derivations can be saved and checked again.
- **Graphing:** 3D surfaces to turn and walk around in four spaces, controls you can change, and sharper pictures of complex functions.
- **Browser and phone:** the app runs at rezanova-cas.com, can be installed, works offline and has its own maths keyboard on phones.
- **Guide:** a searchable manual with worked examples that open in the workspaces.
- **Open tabs come back** after the app was closed, with their formulas and views.
- **Optional updates in the desktop app:** a bar says when a newer version is available. Nothing is downloaded or installed until you choose Update, and the check at the start can be switched off in Settings. The AppImage updates itself; the deb and rpm packages open the download page. Updates are signed.
- **When REZANOVA stops answering for about eight seconds, it says so.** The desktop app asks whether to reload or wait. Chrome, Edge and Firefox show a notice over the page that says what to do. Safari and iPhones cannot show anything while a page is frozen.

### Fixed

- Desktop: the last words typed before the window was closed are saved.
- Desktop: the History page's notation, the Notebook preferences and the horizon line of 3D graphs are remembered also when calculator memory is off.
- On-screen keyboard: a function key, such as sin, no longer takes in what stands before the caret. It starts with empty brackets, and a selection still goes inside them.
- On-screen keyboard: the `)` key moves out of the bracket you are in, instead of typing a second one inside it.
- Backspace and Delete no longer leave half a bracket that cannot be deleted.
- Unfinished formulas with several open brackets no longer freeze the app. Graphing asks you to finish the expression instead.
- Notebook: a new formula in the text keeps everything you type. Before, it lost the caret after the first key.
- Notebook in the browser checks SVG pictures more strictly, and a damaged picture can no longer freeze the page.
- The checksum file lists the release's files by the names they are downloaded with.

### Changed

- The product is named **REZANOVA CAS**. The new deb and rpm packages replace the ones with the old name.
- The desktop packages contain the licence and the notices.

### Changed — License

- REZANOVA is now licensed under the **Apache License 2.0** instead of the MIT License. `LICENSE` holds the official text, and the new `NOTICE` file lists the notices every redistribution must carry, including ITF1788's for its test cases.
- Every code file starts with an Apache-2.0 header naming Ahmed Faisal Alnasser, and `npm run test:license-headers` checks it in CI.
- `CITATION.cff` gives the author's ORCID iD, and `TRADEMARK.md` states that the R logo and the coast backgrounds were made with AI image tools, with no copyright claimed in them and their use governed by the trademark policy.
- Versions up to and including v0.3.0 were released under the MIT License, and those releases stay under it.

### Changed — Faster integrals and equations

- Integrals are solved about 2.8 times faster on typical problems and 1.8 times on heavy ones; equations 1.13 and 1.06 times (measured in Chromium). Most of the numbers are small whole numbers, and the engines no longer do the full work of fractions for them. Answers are unchanged.

### Added — the standard functions of integers in rezanova-bigint 0.1.1

- `rezanova-bigint` gains what Rust programs expect of an integer: `+=` and its relatives in place, `Sum` and `Product`, `& | ^ !` and shift operators, conversions from and to every integer type and bytes, text in every base from 2 to 36, `Hash`, `lcm`, and random numbers from the caller's own source. Everything that used version 0.1.0 works unchanged.
- After 0.1.1: `fixed::Fixed::from_abs` reads the size of a number whatever its sign.
- After 0.1.1: `Residue` and `MontScratch`, numbers modulo an odd number that stay in Montgomery form, for the primes crate. A chain of products is about 6 times faster than with `mod_mul`, which itself became 2 to 3 times faster; `mod_pow` is faster too.
- After 0.1.1: `checked_div_trunc_cmp`, the quotient rounded toward zero and how the exact quotient compares with it, without building the remainder, for the numerics crate. Long divisions are faster, in the browser by up to 1.2 times, and the numerics crate proves the basic division for both digit sizes.

### Added — rezanova-bigint on crates.io

- The `rezanova-bigint` crate (REZANOVA's arbitrary-precision integers) is ready to publish to crates.io as version 0.1.0, with its own README, `LICENSE` and `NOTICE`, and a minimum supported Rust version of 1.88 that CI tests. It is the only crate of the workspace that is published.
- `rezanova-bigint` gains `fixed::Fixed`, numbers of 1 to 25 words that never allocate, and `cost::Meter`, a shared work meter. In WebAssembly, shifts by 2^37 bits or more no longer give a wrong answer: right shifts are correct, and a left shift that cannot fit in memory stops.

## v0.3.0 - 2026-09-07

A large release covering roughly a month of continuous work across nearly every workspace. Entries below are grouped by product area rather than by commit; internal-only architecture and refactor work (canonical result/MathJSON producer migration, display-contract consolidation, regression-corpus tooling) is omitted except where it changed user-visible behavior.

**Two workspaces are genuinely new** in this release — Graphing and Notebook did not exist at `v0.2.0` (0 files in `src/lib/graphing` and `src/lib/notebook`, and no workspace-host component under `src/app/workspaces`). Everything else below (Equation, Calculus, Linear Algebra, Statistics) was already a working workspace at `v0.2.0` and was substantially expanded, not newly added. Approximate file-count growth in the underlying `src/lib/*` modules, `v0.2.0` → this tag:

| Area | v0.2.0 | Now | Status |
|---|---|---|---|
| Graphing | 0 files | 82 files | New workspace |
| Notebook | 0 files | 88 files | New workspace |
| Equation | 194 files | 321 files | Existing, expanded |
| Calculus | 36 files | 81 files | Existing, expanded |
| Symbolic integration | 6 files | 129 files | Existing, substantially expanded |
| Linear algebra (Matrix/Vector) | 12 files | 90 files | Existing, substantially expanded |
| Statistics | 17 files | 35 files | Existing, expanded |

### Added — Graphing (new workspace)

- Relation-first plotting: explicit `y=f(x)`/`x=g(y)`, implicit equalities, strict/inclusive inequality regions, chained conditions, and structured piecewise relations.
- Document-local symbolic parameters and sliders, per-item visibility controls, and adaptive Cartesian/polar grids.
- Parametric/polar sampling routes and bounded real surfaces.
- A floating Analyze overlay with Graph-owned evidence for roots, intercepts, extrema, intersections, domain features, and asymptotic behavior.
- Real, Complex, and Both view policies, including Argand-plane trajectories, continuous complex domain colouring, and synchronised Re/Im/magnitude/phase component views.
- Graph-local assumptions, principal branch/cut evidence, and bounded exact/numeric complex zero/pole evidence with explicit non-completeness.
- A renderer-neutral scene/render-governor boundary, with exact SVG output for 2D and a private on-demand Three.js/WebGL2 adapter for supported 3D views.

### Enhanced — Equation (existing workspace, expanded)

- Case-sensitive and named-target selection (`@mass`, `var(mass)`), preserving non-target symbols as parameters.
- Guarded direct Cardano/Ferrari cubic and quartic routes, bounded higher-degree symbolic polynomial handling, and periodic trigonometric families.
- Real inequalities, bounded periodic-inequality routes, and 2×2/3×3 systems with broader structured system/readback work.
- Candidate validation with visible exclusions, conditions, domain facts, and branch facts.
- Exact Complex families, bounded complex-region numeric solving (residual, contour, root-count, cluster, derivative, pole-aware, local-box evidence), and branch-safe complex pullbacks that fail closed when principal-branch safety can't be established.

### Enhanced — Calculus (existing workspace, expanded)

- Derivatives (including at a point), partial derivatives, indefinite/definite integral workflows, finite/infinite limits, Taylor/Maclaurin tools, and bounded differential-equation workflows.
- Piecewise/absolute-value limit handling, asymptotic leading-term analysis, and MRV-lite/controlled Gruntz-style limit routes.
- A substantially expanded symbolic-integration subsystem: bounded Risch–Norman ansatz/correction/Hermite-reduction work, bounded Lazard–Rioboo–Trager/Rothstein–Trager-family rational integration, algebraic genus-0/selected genus-1 reductions, elliptic `F`/`E`/`Π`-family output, named special-function output, and proof-backed non-elementary certificates.
- Structural antiderivative verification before a result is accepted, backed by source-tracked integration/limit corpora.

### Enhanced — Linear algebra (Matrix and Vector) (existing workspaces, substantially expanded)

- Numeric/symbolic matrix expressions, exact arithmetic, and bounded conditional symbolic elimination.
- Systems, RREF, rank, nullity, pivots, kernel, image, row/column spaces, and linear-map profiles.
- Determinants, inverses, LU, QR, and multi-right-hand-side solving; coordinates and change of basis.
- Characteristic polynomials, eigenvalues, eigenspaces, diagonalisation, and spectral powers within bounded proof-gated families; definiteness via exact principal-minor analysis.
- Numerical SVD, pseudoinverse, 2-norm condition number, and numerical rank.
- Vector work: Hermitian dot products, norms/units/angles/projections, 3D cross and scalar triple products, Gram–Schmidt orthogonalisation, span/independence classification, and basis selection.

### Enhanced — Statistics (existing workspace, expanded)

- Raw datasets and frequency tables with descriptive statistics and frequency summaries.
- Probability tools with binomial, normal, and Poisson distributions.
- One-sample mean inference, regression/correlation, and relationship-quality summaries.
- Structured answer rows, canonical result documents, and visualization contracts/payloads for result surfaces.

### Added — Notebook (new workspace)

- Rich Tiptap-based authoring: headings, paragraphs, lists, sections, dividers, callouts, and mathematical blocks.
- Page setup, margins, orientation, page breaks, Print Layout, Draft view, headers/footers, and page-number fields.
- Safe local image ingestion with captions, alt text, intrinsic metadata, crop/rotation/size controls, and floating/in-flow placement.
- Outline and Objects & Layers surfaces, templates, persistent preferences, local document library, autosave, revisions, recovery, and Trash flows.
- Lossless `.cwiznb` document packages, export-only PDF/DOCX, offline Web publication projections, and schema-compatible durable document generations.
- Video support was removed after the earlier implementation proved unreliable; image/object interaction is mid-migration to a single object-frame authority.

### Changed — App shell and platform (internal architecture)

- Honest lazy-loading boundaries between eager and lazy app surfaces.
- Order of Execution (OOE) governance extended across the new Graph sampling/analysis workloads.
- Canonical Result V2 and MathJSON-based result authority adopted across Calculate, Equation, guided domains, symbolic calculus, and linear algebra result paths (internal, but underlies the evidence/branch/condition surfacing described above).

### Verification

- Preview releases should pass memory protocol, unit tests, UI tests, lint, frontend build, Rust `cargo check`, launch preflight, and Tauri bundle build before publication.

### Known Limitations

- Early public preview, not production-stable software.
- Linux-first packaging path; Windows and macOS remain architectural targets, not first-preview artifact requirements.
- Symbolic behavior is intentionally bounded and should not be described as full Mathematica/Maple-style CAS parity.
- Graphing's Riemann-sheet/surface work, presentation/export closeout, durable graph-project persistence, and cross-workspace "Open in Graph" flows remain pending.
- Notebook video is not supported; the object-frame migration is not complete.
- Statistics remains a desktop/PC-oriented experience.
- Playground and external-compute experiments are not public release features.

## v0.2.0 - 2026-06-22

### Added

- Linux-first preview release path through GitHub Actions.
- MIT license metadata for npm and Tauri package metadata.
- Public repository guardrails including CI, CODEOWNERS, PR templates, issue templates, CONTRIBUTING, and SECURITY.
- First public preview checklist and release process docs.

### Verification

- Preview releases should pass memory protocol, unit tests, UI tests, lint, frontend build, Rust `cargo check`, launch preflight, and Tauri bundle build before publication.

### Known Limitations

- Early public preview, not production-stable software.
- Linux-first packaging path; Windows and macOS remain architectural targets, not first-preview artifact requirements.
- Symbolic behavior is intentionally bounded and should not be described as full Mathematica/Maple-style CAS parity.
- Playground and external-compute experiments are not public release features.
