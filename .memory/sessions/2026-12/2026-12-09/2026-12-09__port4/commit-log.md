# Commit log — Integration PORT4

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

## Commits

- **Base:** `main` at `1435dbdb` (PORT3, PR #88), in the worktree `~/.cache/rezanova-worktrees/port4` on branch `claude/port4`, with `node_modules` linked from the main folder.
- **G0, scope by execution and the capture (committed once verified, owner decisions of 2026-12-09):** the spec, the measured scope and its gates (`g0-scope.md`), the owner's decisions, the capture run's counts, and the roadmap and records updates. The coverage scripts, the capture tooling and the captured cases stay outside git (`.task_tmp/port4-g0/`).
- **G1, the switch-over (reported before its pull request, owner decisions of 2026-12-09):** New Integration's page answers with Rust through W0C-1's shared loader. Rust: the `page` module of `rezanova-integration-wasm` (reading the parsed integral, the documents, saved files version 3, the page vectors), the kernel's answer hook and `verify_problem`, the failure reason after `usage`, the module on the loader's convention. The page: the loader configuration, the engine, the runtime, Rust's two limits, drafts version 2, the build step; TypeScript's old worker deleted. Evidence: the referee (`page-one.ts`, `page-cases.ts`, `corpus-page.json`) and `tests/vectors/page.tsv`; WebAssembly kind 21; the page-isolation test; the updated Playwright specs.
- **G2a, number fields: towers, the one-extension ring and the GCD (committed once verified, owner decisions of 2026-12-09):** Rust's `algebraic`, `nf_prime` and `nf_gcd` modules and MQRR in `modular`; the G2a vectors from G0's capture (`port4-g2a.jsonl` and its writer), their native test and WebAssembly kind 22, the pinned counts; the spec's G2 plan and G2a result, the literature notes' conclusions, the decisions. Committed on `claude/port4-g2`, branched from `main` at `af038d6f` (#90, merged by the owner; `main` fetched with the owner's permission), together with the G2b decisions.
- **G2b, number fields: Kronecker products, resultants, norms, Trager's factorization, matrices, the Hermite form, derivatives (committed once verified, owner decisions of 2026-12-09):** the Rust modules, the G2b vectors from G0's capture (`port4-g2b.jsonl` and its writer), their native test and WebAssembly kind 23, the pinned counts (G2a's re-pinned: no deferred vectors left), and the spec's G2b decisions and result.
- **G3, curves over finite fields: fields, factoring, lattices, Hess's reduction, orders, ideals, maximality, places, the model, divisors, Riemann–Roch, classes (committed once verified and reported, owner decisions of 2026-12-09):** the Rust modules (`fq_poly`, `fq`, `fq_factor`, `fq_lattice`, `fq_hess`, `reduced_curve`, `reduced_normality`, `reduced_place`, `reduced_model`, `reduced_divisor`, `reduced_rr`, `reduced_class`) and `Code::Rejected`; the vectors from G0's capture (`port4-g3.jsonl`) and from TypeScript's recorded solves of G0's 47 saved problems (`port4-g3r.jsonl`), their writers, native tests and WebAssembly kinds 24 and 25, the pinned counts; the spec's G3 plan, outside review, decisions and result. The recorder, the literature notes and the review handoffs stay in `.task_tmp/port4-g3/`.
- **G4, number-field presentations, embeddings and splitting (committed once verified and reported, owner decisions of 2026-12-10):** the Rust modules (`alg_embed`, `nf_present`, `nf_relative`, `nf_reduce`, `nf_split`), the `Presented` level and tensor coordinates in `algebraic`, the one-pass inverse in `alg_matrix`; the vectors from G0's capture and the G4 referee (`port4-g4.jsonl`) and from TypeScript's second recorded solve of G0's 47 saved problems, which recorded every boundary of G4–G12 (`port4-g4r.jsonl`), their writer, native tests and WebAssembly kinds 26 and 27, the pinned counts; the spec's G4 plan, decisions, outside review and result. The recorder and its 5.9 MB of G4–G12 records, the referee, the papers and literature notes, the benchmarks and Gemini's review (handoff, reply and check) stay in `.task_tmp/port4-g4/`.
- **G4b1, factoring at scale (committed once verified and reported, owner decisions of 2026-12-10):** the Rust module `knapsack` (van Hoeij's recombination fed gradually, the chain of steps as evidence) and its tests; `univariate` delegating to it; `square_free`'s prime-image test over Q, used by the ordered factorization and TypeScript's point choice; `alg_factor`'s norm square-freeness by the modular GCD's witness and the shift-0 skip; `nf_split`'s known roots (route `Deflated` in `nf_proof`, checked in `alg_factor`), `nf_present::characteristic_polynomial`, `mv_factor::rational_leaf_order`; the proof format's chain item; saved files version 4 (Rust and `runtime.test.ts`); the spec's G4b section, decisions and result. The literature notes 14–25, the papers (the owner's uploads included) and the benchmarks stay in `.task_tmp/port4-g4/`.
