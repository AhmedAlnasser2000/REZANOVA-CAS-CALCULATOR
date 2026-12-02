# Completion report — W0-PREP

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

## Outcome

- PR #38 squash-merged first (`b54cad55`); the branch continues from it with merge commit `a83d9cf4` (a force-push restart was refused by the environment).
- W0-PREP built (`docs/architecture/equation/w0-prep-unhook-spec.md`): six typed dormant stand-ins in `src/app/runtime/dormant/` replace the locked workspaces' runtime hooks in `AppMain`; `CalculateWorkspace` is lazy; plain defaults moved unchanged into `defaults.ts` files; `npm run test:startup-closure` is a static gate in `ci-linux`, the release workflow and `test:gate`.
- Kept at startup by design: two dependency-free helpers, `namedVariableEditorLatex` (open Variables panel), and the four locked navigation modules AppMain imports directly (about 64 KB; outside this gate).
