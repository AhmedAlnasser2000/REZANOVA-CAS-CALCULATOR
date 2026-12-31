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

## Before the tag (2026-12-31)

- Seen failing on the old code first: the four tests of the owner's report on the phone keyboard, 13 cases of the SVG check, and both tests of Notebook's new formula in the text.
- Random typing and deleting for 40 seconds each: Graphing twice, Equation and Integration with the phone keys, Notebook twice with a real keyboard. No freeze and no error.
- The freeze notice was seen in Chromium on a phone's size, and its test freezes the page for real. On the real desktop app, with a page made to hang: the window came, Wait asked again after eight seconds, and Reload ended the frozen app and started a new one.
- WebKit 27.2 shows nothing during a freeze; measured, as are Chromium 159 and Firefox 159.
- On the final code: 118 browser tests in Chromium (phone and real keyboard, freeze, Equation, Integration, Notebook, open tabs, Guide's control list, offline app, security policy), 392 unit and 188 interface tests of the touched parts, 98 desktop Rust tests, the type check, lint and 20 of the repository's own checks. The full suites run in the pull request's CI.
- Failing on `main` already and not part of CI: `test:bundle-size` (2,647 kB of start-up code against a limit of 2,148; this work adds 6), and clippy on `src-tauri` (14 remarks, none in the new file).

## The first rehearsal (2026-12-31, on `53c71329f`)

- On GitHub it stopped at Graphing's list of formulas, so nothing after that step ran, there or in `ci-linux`. After the correction those steps were run here: 1,930 unit tests, 573 interface tests with GitHub's settings, the canaries, `cargo check`, and the packages.
- One interface test of Graphing's 3D view failed once while three heavy jobs ran beside it. It passed six times alone and in the full run without them: it waits one second for a turn of the picture.
- The AppImage built here, on a hidden screen with an empty data folder: Equation solves x²−5x+6=0 (verified exactly), Integration answers ∫ 1/(x²+1) dx (verified), Graphing draws sin x, and a new Notebook formula keeps x+cos(y).
- The deb names `rezanova-cas` 0.4.0 and replaces v0.3.0's package. `sha256sum -c SHA256SUMS` passes for the three packages and both bills of materials.
- Not tried: the attestation and the upload, which only GitHub can do. The rpm was built, not opened.

## The release (2026-12-31, on `42122f34b`)

- All checks on `main` passed, and so did the second rehearsal (run 52920140288) and the tag's run (52926844649).
- The tag is signed, and GitHub shows it as verified.
- The published files, downloaded signed out: `sha256sum -c SHA256SUMS` passes; `gh attestation verify` names `refs/tags/v0.4.0`; `LICENSE` and `NOTICE` are in all three packages; a search found no key of the owner's, no private address and no path of the owner's computer.
- The AppImage, on a hidden screen: Equation, Integration, Graphing and Notebook work.
- Zenodo's MD5 sums of the source zip, AppImage, deb and rpm equal those of GitHub's files.
- Not tried: installing the published deb and rpm; they were opened and read.
