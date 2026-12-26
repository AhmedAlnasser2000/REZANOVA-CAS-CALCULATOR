# RELEASE4: checks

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

## On the real desktop app (AppImages with a throwaway key, a local server, a virtual screen)

| Check | Result |
|---|---|
| v0.3.0 (the published file) makes a notebook, a History entry and settings; 0.4.0 opens them | Notebook and settings kept; History cleared with its notice, as decided on 2026-10-14 |
| deb and rpm of 0.4.0 over the published v0.3.0 | Replaced; without the new lines `dpkg` refuses |
| The check at the start | One request for `latest.json` with the name `tauri-plugin-updater/2.14.1`; nothing else is sent |
| Update with one byte of the file changed | Refused with the reason; the app's file is unchanged |
| Update, Cancel at about 40% | Back to the offer; the app's file is unchanged |
| Update to the end, Restart now | The new version runs, the tabs are back, the words typed just before are there |
| Close a fifth of a second after typing, in Notebook and Equation | Everything on the screen is saved; the window goes at once, the process after 0.8 s |
| Close while the page is frozen | Gone after 3.0 s |
| Equation, Notebook and Graphing on 0.4.0 | Work |

## Tests

- Desktop Rust: 95 passed. Planted faults (a signature without a version, Cancel that stops nothing, downgrades allowed, an empty key) are each caught.
- Web: 628 unit and 185 interface tests, and the checks of the repository. Browser: offline app, security policy, open tabs, Guide, control list and notebook library, 36 tests.
- `main` was red on one browser test since #192: a new switch was missing from the Guide's control list. Added here.
- Not tried: the release workflow on GitHub with its signing job, and an update from rezanova-cas.com.
