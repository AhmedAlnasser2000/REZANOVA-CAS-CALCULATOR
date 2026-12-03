# Completion report: RENAME-CAS1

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
- Gate label: ui (app titles, brand blocks and Guide text), plus the web state key's migration

## Outcome

- **Why:** ClassWiz is Casio's trademark. The owner dropped it from the protected names (AUTHORSHIP1), and the app was still called "REZANOVA CLASSWIZ CALCULATOR".
- **The name:** "REZANOVA CAS" in:
  - `index.html`;
  - `src-tauri/tauri.conf.json` (product name and window title; the identifier is unchanged);
  - the identity check;
  - the Guide, Settings and History brand blocks (REZANOVA / CAS) and Notebook's (REZANOVA / NOTEBOOK);
  - three Guide sentences;
  - the README heading and name line, `docs/README.md`, the app summary and the current launch copy;
  - the release workflow and its name policy, with tests.
- **The statement:** `TRADEMARK.md` gains "Former name": the early previews' name was a mistake, is abandoned, and no rights are claimed; ClassWiz is CASIO COMPUTER CO., LTD.'s trademark; there is no affiliation with Casio. The README links to it.
- **The storage key:** `WEB_PREVIEW_APP_STATE_STORAGE_KEY` becomes `rezanova-cas:app-state:v1`, and `LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY` keeps the old key.
  - **Reading:** the old key is read while the new one is missing; corrupt data is removed from the key it came from.
  - **Saving:** a save writes the new key, then removes the old one, so a failed write keeps the old data.
- **Unchanged (history):**
  - the launch copy's 0.2.0 section;
  - `docs/release/v0.3.0-linux-prerelease-checklist.md`;
  - `docs/architecture/*`;
  - `.memory`.

## Handoff

- **The next Linux release** gets new package and file names, so an installed v0.3.0 package is not upgraded in place; its notes must say to remove the old package. Desktop data is unaffected.
- **The past GitHub releases** are renamed and their notes corrected with the owner's approval of this plan; the download file names stay.
