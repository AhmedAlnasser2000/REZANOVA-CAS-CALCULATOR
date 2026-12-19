# TRUSTED-TYPES1 — the desktop check that only a person can do

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

**For:** the user, before the merge. **Time:** about five minutes. **Why:** the desktop app now runs under a security policy (spec §4.2). Scripts checked everything they can reach. Three things exist only inside the real desktop window: the command channel to the Rust side, Notebook's storage through it, and printing.

## What was already checked by script (2026-12-19)

- The built app under the desktop policy, in WebKitGTK 2.52.6 (the Linux app's engine) and Chromium 158: seven scenes, no policy report, no page error (`node tools/desktop-policy-check.mjs`).
- The real desktop app (debug build, web files embedded) starts under a virtual display, draws the Equation page and stays up for 30 seconds.
- `cargo check` on the desktop crate.

## What to do

Build and start the desktop app as usual (`npm run tauri:dev`, or install a build). Then:

| # | Do this | It works when |
|---|---|---|
| 1 | Open Equation, type `x^2=4`, press Solve | The answer card shows `x = -2` or `x = 2`, verified |
| 2 | Open Integration, integrate `1/(x^2+1)` | "Verified antiderivative" appears |
| 3 | Open Graphing, plot `x^2-4`, switch to 3D and back | The curve draws; 3D opens |
| 4 | Open a Notebook, type a line, close the app, open it again | The line is still there (storage through the command channel) |
| 5 | In the Notebook, insert an image from a file | The image shows (Notebook assets through the command channel) |
| 6 | In the Notebook, copy a formula and paste it into Equation | It pastes as a formula (the desktop clipboard) |
| 7 | Export the Notebook as PDF, or print it | The print window opens with the page laid out |
| 8 | Open Settings, change the theme, close and reopen the app | The theme is kept (settings storage) |

## If something fails

Tell me which row, and what you saw. If the window is blank or a part is missing, start the app from a terminal and send the lines that mention "Content Security Policy", "Refused" or "TrustedHTML". Nothing is merged until every row works.

## Not checkable by anyone here

Windows (WebView2) and macOS (WKWebView) builds: no machine in this session. Chromium stands in for WebView2 in the script check; WKWebView shares WebKit with the Linux engine but is not the same build.
