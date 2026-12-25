# Commit log: NUMERICS N0

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: one subagent per proof tool (same session, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-6
- committed_by_agent_family: opus-5.6
- attribution_basis: live

## Commits

On branch `claude/numerics-n0`, made from the records branch `claude/numerics-plan` at `1dbba05f` (pull request #163). The session commits and pushes to it freely and asks before its pull request (owner, 2026-12-24).

- Part B, the empty crate (2026-12-24): `rezanova-numerics`, `rezanova-numerics-check`, `tools/numerics-wasm-check.mjs`, `tools/proof-boundary-core.mjs` and the wiring.
- `main` merged at `93773591` (#163). Then the trials' results, with both sides' proofs as records (`trials/`).
- Part C, the proofs, their check and the CI job (2026-12-24), with the owner's decisions and the deadlines for bigint.
- Records only: BIGINT5 is closed without being built, so step B2 no longer waits and the Karatsuba request is sent.
- Records only: the answer to the bigint session about BIGINT8 (`bigint8-reply.md`), with the block study's script.
- Records only: the bigint session's further measurements; our estimate of the small type's gain corrected; shifts in bits; sizes by name.
- Records only: the small type's gain with shifts on both sides (5.1 times at 128 bits, 1.6 at 512).
- `main` merged (#164 to #167). **The meter is now bigint's shared one** (BIGINT8): `meter.rs` offers it under this crate's name. The proof tool reads bigint's methods through a small helper crate, `proofs/numerics/door`, and its three meters are proved. `proofs-check.mjs` translates its units side by side and never overwrites `proved.txt` when Lean refuses a proof.
- Graphing and Integration reviewed the meter: "fine", both (`review-request-graphing.md` and `integration-g2b.md` in the N1 dossier).
