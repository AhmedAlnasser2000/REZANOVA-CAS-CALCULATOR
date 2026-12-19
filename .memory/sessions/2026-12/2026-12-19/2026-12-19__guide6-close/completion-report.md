# GUIDE6 close · 2026-12-19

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

## Handoff received
- 2026-12-19: the owner switched this session's model from Claude Fable 5.2 to Claude Opus 5.5 and asked it to read what had been done, pull `codex/guide-reference1` and finish working in it, discussing first and starting only on his word. GUIDE-REFERENCE1 to 3 are Codex's; GUIDE6 is Fable 5.2's, from another session (its dossier: `../2026-12-19__guide6/`). Their records are kept as written; this dossier adds to them.

## Owner decisions (dialog answers, 2026-12-19)
- Scope: "Close GUIDE6 only (Recommended)". Not chosen: GUIDE6 and GUIDE7 together; planning GUIDE7 first.
- Recorded defects: "Data-loss one + 3 small (Recommended)": fix defects 9, 7, 5 and 6; the other eight stay recorded. Not chosen: leave all twelve; fix all twelve here.
- Saving: "Push after each step (Recommended)". No pull request until the owner says.
- A defect the first browser run found (Settings clipped choice labels on phones): "Fix it here (Recommended)". Not chosen: record it for later.

## Scope
- Brought main's latest changes into the branch by a merge commit: TRUSTED-TYPES1, NODE26, DEPS-TIDY, PHONE-KEYBOARD-FIX and a cargo bump. No conflict.
- Ran `e2e/guide6.spec.ts` for the first time, with `guide-page` and `guide-reference3`, in Chromium. Fixed four faults in the spec itself.
- Fixed a thirteenth defect the run found: Settings' choice rows clipped their labels on a 360 px phone.
- Updated the Guide's phone-input section to the keyboard on main, with a test tying it to the keyboard's code.
- Fixed defects 9 (History's Delete Selected deleted ticked rows a filter hid), 7 (Calcwiz in Notebook's messages and exports), 5 (a Settings hint naming a removed button) and 6 (Calculate offered live in Open in Tool), and the Guide sections that describe them.
- Inventory: 67 reviewed, 5 partial, none missing.

## Handoff
- Outstanding for the owner: the desktop-app checklist in `manual-checklist.md` (three inventory rows wait on it) and a physical phone.
- Next by owner decision: GUIDE7, then GUIDE8 (still waiting on the open question about an isolated temporary workspace) and GUIDE9.
- The pull request for `codex/guide-reference1` is opened only on the owner's word.
