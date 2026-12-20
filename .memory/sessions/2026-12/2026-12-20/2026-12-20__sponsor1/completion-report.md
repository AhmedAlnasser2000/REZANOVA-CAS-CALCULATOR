# SPONSOR1 — 2026-12-20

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

## What was built (ui, backend)

- `.github/FUNDING.yml`: `patreon: REZANOVACAS`, with the GitHub Sponsors line as a comment until GitHub approves the owner.
- README: a Patreon badge among the badges, and a Support REZANOVA section before Authorship with an empty supporters list.
- The Menu: a Support REZANOVA item after Install as app (`src/app/shell/WorkspaceTabs.tsx`), backed by `src/lib/support/support-link.ts`. The web app opens the page in a separate tab with no opener and no referrer; the desktop app hands it to the system browser through Tauri's opener plugin.
- The desktop app: `tauri-plugin-opener` 2.7.3 registered in `src-tauri/src/lib.rs`; `opener:allow-open-url` scoped to the Patreon page and the GitHub Sponsors page in `src-tauri/capabilities/default.json`. npm: `@tauri-apps/plugin-opener` 2.7.3.
- Guide: "Choose a workspace" names the item; the control census lists it.

## Outside the repository

- The Patreon page's About, tier, welcome notes (paid and free) and the cover banner were drafted for the owner and set up by the owner on Patreon.

## Records

- Spec `docs/architecture/app-shell/sponsor1-spec.md`; decisions (SPONSOR1, and the Guide roadmap's pause); current state; the 2026-12-20 journal; this dossier.

## Left to the owner

- Publish the Patreon page, then merge. Enable the repository's Sponsorships setting. Apply to GitHub Sponsors; once approved, uncomment the `github:` line and add its link to the README.
