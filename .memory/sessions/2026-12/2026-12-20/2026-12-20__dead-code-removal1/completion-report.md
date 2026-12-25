# DEAD-CODE-REMOVAL1 completion · 2026-12-20

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Complete and merged as #142 (`e4a8bceea`, 2026-12-20); this report was written on 2026-12-23. Spec:
`docs/architecture/app-shell/dead-code-removal1-spec.md`.
- **Removed:** dead files and names and what only they used (G1), test-only leftovers with their tests (G2), the export
  clutter outside Graphing (G3), two unused packages (G4).
- **Added:** `npm run test:dead-code` (G5), in the gate list, CI and the release workflow, with AGENTS.md's Dead-Code
  Policy.
- **Kept:** Notebook's unwired picture toolbar, staged test-only code, the on-purpose code, Graphing's export clutter.
- **Left to others:** Notebook's "Starting page number" box loses typed text if the toolbar is rebuilt mid-edit; two
  Graphing browser tests that fail on the owner's machine only.
