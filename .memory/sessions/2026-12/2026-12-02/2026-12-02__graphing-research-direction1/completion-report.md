# GRAPHING-RESEARCH-DIRECTION1: literature survey, outside review and the Graphing direction

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## Authority and outcome

- Route: DIRECT. Gate type: backend (research, documents and memory; no product code).
- **Survey:** 25 live searches and 16 primary pages on certified graphing (proved drawing, complete root isolation, curve intersections, complex roots, interval standards, correctly rounded functions, ball arithmetic). Result and the three areas with no certified method found are in `docs/architecture/graphing/graphing-research-handoff.md`.
- **Outside review:** Gemini's review and its Amendment 1 were checked against the repository and by live search. Corrected: a wrong citation (arXiv 2611.30886), the WebAssembly rounding argument (WebAssembly has no directed rounding), a non-square tangency system, the scope of Rump–Graillat, and the claim that a perturbation interval excluding zero proves "no root" (it proves no touching root; the sign of the extremum decides zero or two roots).
- **Code findings:** the complete isolator is used only for piecewise conditions; other finders search 400 samples; the explicit sampler's enclosure check skips stretches that are partly undefined or discontinuous without marking them; slider play runs on an 80 ms timer in whole steps; a false intersection is reported at the open end of a piecewise branch (reproduced in `.task_tmp/piecewise-intersection-bug/`).
- **User decisions recorded** (`decisions.md`, 2026-12-02): the kernel moves to Rust; a Graphing workload for the speed spike (not yet run); the machinery direction; the scope until 2026-12-13; the syntax principle; slope fields and statistics included, other new kernel mathematics left to be decided; Desmos compatibility as a strong default; build order by prerequisite.
- **Agent family:** the user approved `fable-5.2`; `AGENTS.md`, `PROTOCOL.md` and the validator (with one test) were updated.
- **Not done:** no Graphing spike was run. An unbuilt draft of one is in the ignored `.task_tmp/graph-spike/`; the user stopped it for discussion.

## Open

- Whether Graphing uses per-workspace default profiles on the shared input grammar; whether Graphing's requirements go into the input-language specification now; what "statistics" covers.

## Verification

- `npm run test:memory-protocol`: pass.

## Durable memory updated

- `.memory/journal/2026-12/2026-12-02.md`, `.memory/decisions.md`, `.memory/open-questions.md`, `.memory/current-state.md`, this dossier.

## Continued 2026-12-03

- **Committed earlier:** the records above, as `1066a26e`.
- **Graphing input (user decisions):** default profiles are approved; Graphing's requirements are written into `docs/architecture/input/math-input-language-spec.md` as §16 (requirements only, not built). Still open: how profiles are customised, a plain `log`, the angle unit, and what "statistics" covers.
- **Dependency security (planning only):** 112 Dependabot alerts and four open pull requests read against the code. The user set milestone `DEPS-SECURITY1`: one pull request, one commit per gate (Tiptap with ProseMirror, then `zip`, then `zod`), latest release in each major, MathLive excluded, the rest in a later pull request. Not started; it waits for the user's go on the `CRITICAL` route.
- **Model:** this continuation was recorded by `claude-opus-5-5` (`opus-5.5`) after the user switched models; the earlier work was `claude-fable-5-2` (`fable-5.2`).
- **Verification:** `npm run test:memory-protocol` passes.
- **Durable memory updated:** `.memory/decisions.md`, `.memory/open-questions.md`, `.memory/journal/2026-12/2026-12-03.md`, this dossier.
