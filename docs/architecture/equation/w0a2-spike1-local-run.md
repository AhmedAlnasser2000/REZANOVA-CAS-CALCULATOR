# W0A-2 SPIKE1 — running the bench on your own computer (JavaScriptCore)

**Closed on 2026-12-24.** SPIKE1 was removed when the core benchmark replaced it (CORE-BENCH1, `benchmarks/core/README.md`), so this run can no longer be made.

Date: 2026-12-02. This covers the user's part of W0A-2 SPIKE1 (decision, 2026-12-02). The cloud machine has no WebKit, so the JavaScriptCore figures come from your own computer, in a local VS Code session. The other details are in the [spec](w0a2-spike1-spec.md) and the [report](w0a2-spike1-report.md).

## What you need

- This branch checked out, and `npm install` done (the bundle uses the repository's esbuild).
- The Rust toolchain from `crates/rust-toolchain.toml`. `rustup` installs it automatically on the first `cargo` command inside `crates/`.
- A WebKit browser. Any of these works:
  - Safari on macOS;
  - GNOME Web (Epiphany) or another WebKitGTK browser on Linux;
  - Playwright's WebKit: `npx playwright install webkit`.

## Steps

1. Build the page and its files:
   ```sh
   node tools/spike1/build.mjs --no-native
   ```
   This writes `benchmarks/spike1/build/` with these files:
   - `index.html`;
   - the worker;
   - the TypeScript bundle;
   - `rezanova_spike.wasm`;
   - the cases and expected outputs.
2. Serve it. Module workers can't load from a `file://` page.
   ```sh
   node tools/spike1/serve.mjs 8137
   ```
3. Open `http://localhost:8137/` in the WebKit browser and press **Run all cases**. Keep the tab in the foreground: background tabs are throttled.
   - Each case runs in a fresh worker.
   - Each case is checked against TypeScript's expected output before it is timed.
   - A full run takes several minutes.
   - The table fills in as cases finish. The checkpoint table shows the per-kernel verdict for this browser.
4. Press **Save results JSON**. Rename the file to `results-webkit.json` (or `results-safari.json`) and put it in `benchmarks/spike1/`.
5. Print the tables:
   ```sh
   node tools/spike1/report.mjs
   ```
   The report then has a JavaScriptCore column in the checkpoint table and its own per-case table. Add these to `docs/architecture/equation/w0a2-spike1-report.md` under "JavaScriptCore (local run)" and commit the results file with the report.

**Headless option** (Playwright's WebKit): you can also run the bench headless. Start from `tools/spike1/run-chromium.mjs`:
- change `playwright.chromium` to `playwright.webkit`;
- change the output name to `results-webkit.json`.

The page itself is the same.

## What to look for

- **The checkpoint row for each kernel:**
  - the speed-up with crossing (the gated figure);
  - the bare speed-up beside it.
- **Whether JavaScriptCore changes the verdict on any kernel.** The verdict here is from V8 (Node and Chromium).
- **Any failure message.** A failure means an engine's output differed from TypeScript's, which would be a bug to report, not a timing.
