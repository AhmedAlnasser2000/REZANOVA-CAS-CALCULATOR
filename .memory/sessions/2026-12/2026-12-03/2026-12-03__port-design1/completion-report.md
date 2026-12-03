# Completion report: PORT-DESIGN1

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
- Gate label: backend (design documents only; no code)

## Outcome

- **The design:** `docs/architecture/calculus/integration-port-design1-spec.md`, approved by the user (2026-12-03). It covers the inventory of `core/`, the crate and its layers, what comes from `rezanova-bigint`, parity and the referee, metering, the boundary, the test port, the slices as gates, and the risks.
- **User decisions (2026-12-03):**
  - no shared algebra layer;
  - identical answers with Rust's own proof formats;
  - work and allocation budgets only;
  - the PORT rows follow the measured slices.
- **The loader** is open until W0C-1.
- **Main findings:**
  - an import cycle of 36 files at the kernel's foundation, broken in Rust by generic algorithms over field traits and by keeping proof formats out of the mathematics;
  - the exponential path depends on recursive Risch-equation, limited-integration and logarithmic pieces, which therefore moved into PORT2.
- **`rezanova-input`** (INPUT1 part 4a, `f301f68f`) asks every crate that walks a user's tree to keep per-level stack use small and test depth against `MAX_DEPTH`. The design adopts both.

## Handoff

- **Approved;** the PORT-DESIGN1 row is marked done. Committed with CI-LANES2 in one pull request (user decision). Next on the port: PORT1's plan.
- **Durable memory updated:**
  - this dossier;
  - `.memory/decisions.md`, `.memory/open-questions.md`, `.memory/closed-questions.md`;
  - the 2026-12-03 journal and current-state;
  - the roadmap's PORT rows;
  - PR #47's commit logs.
