# RELEASE4: what is built

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Design: `docs/architecture/app-shell/release4-updater-spec.md`. The owner's steps: `docs/release/update-signing.md` and `docs/release/release-process.md`.

- **Optional updates** in the desktop app: a bar, a card in Settings, four Rust commands (`src-tauri/src/updates/`), the version file `public/desktop/latest.json` with `tools/desktop-version-file.mjs`, and an optional signing job in the release workflow.
- **The packages** replace v0.3.0's, which had another name.
- **Closing the window** waits for the page to save (`src-tauri/src/closing.rs`, `src/app/runtime/desktop-close.ts`). Before, a closing WebKitGTK window lost what was typed last.
- **Settings:** the desktop app stores all 28; a test compares its list with the web side's.
- **Version 0.4.0,** changelog, release notes, README (with the note of 2026-12-21 removed at the owner's word), security policy.

## Open

- The owner's public key is not in `src-tauri/tauri.conf.json` yet. The release workflow refuses to build without it.
- The date of v0.4.0 in the changelog.
- The blank graph the owner reported on 2026-12-20 is still not reproduced. Graphing draws in the real desktop app and in the browser tests.
- The first real update is the version after 0.4.0.
- `CITATION.cff` follows after the release, with the new DOI.
