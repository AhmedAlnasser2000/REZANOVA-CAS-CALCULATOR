# Completion report — CORE-ALLOC1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Outcome

Equation and Integration are faster, with every answer unchanged. Specification: `docs/architecture/engine/core-alloc1-spec.md`.

- **A small-block allocator** (`crates/rezanova-alloc`), used by both engines in WebAssembly: typed Equation problems 1.39×, heavy ones 1.22×, Integration 1.21–1.22×.
- **A warm first solve:** after a page opens, the engine solves one small practice problem in the background. The first solve after that is about 2× faster for Equation and 3× for Integration.
- **Later visits:** the browser can keep the compiled code, so a first solve there took about 20 ms in place of 60.
- **Integration's engine loads when its tab opens,** not at the first solve.
- **A bug in the engine loader is fixed:** two solves that began while the engine was loading shared one worker, and the later one never answered. Equation has this on `main` today.

Every target of the plan is met.

## Differences from the approved plan

- **The first chunk is 16 KiB,** not 4: faster and less memory (measured).
- **The practice problem for Equation is ln x = 2:** it left the shortest first solves.
- **The loader bug** was not in the plan. This gate would have spread it to Integration.
- **The crate's guard against threads** does not fire on stable Rust, which hides that setting from the code. Stable cannot link a threaded module either, so there is no way to build one by accident.

## Limits

- Speed was measured in Chromium only, on one machine. Firefox, Safari and phones were not measured.
- Each page opening costs one small background solve.
- Memory per problem grows by 0.04 MiB on average.

## Next

BIGINT5: every part is measured again on top of this allocator, and only the parts that still pay are kept.

## Durable memory files updated

`AGENTS.md` (**Sharing**, the policy's list), `.memory/decisions.md`, `.memory/approvals.md`, `.memory/current-state.md`, `.memory/journal/2026-12/2026-12-24.md`, `docs/architecture/bigint/bigint-roadmap.md`, this dossier and BIGINT5's.
