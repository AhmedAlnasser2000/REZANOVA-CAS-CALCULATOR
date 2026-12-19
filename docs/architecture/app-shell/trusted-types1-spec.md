# TRUSTED-TYPES1 — Trusted Types on the Web, a Policy for the Desktop App, and Supply-Chain Proof

Date: 2026-12-19. Status: **design approved by the user (2026-12-19, "Approve the design"); in progress** (an app-shell gate after OFFLINE1, before W3; user decisions 14 and 18 of OFFLINE1, and the decisions below).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live

## 0. What "security" means here (user, 2026-12-19)

- **Security means keeping attackers' code and tampered builds out, and keeping the app available. It does not mean limiting what people do with the app or its source.**
- **Every measure names the attack it stops.** A measure that also blocks a legitimate use needs the user's decision and a planned way to allow that use.
- **Measures in this gate that touch a legitimate use,** each decided by the user:
  - embedding the full app is blocked (`frame-ancestors 'none'`); the EMBED gate opens a dedicated `/embed` page for chosen sites (decision 4);
  - code may not add its own property to `Object.prototype` (decision 7); an integrated app runs in its own frame or through an interface;
  - a `<style>` element or a script from another address is refused; an integration's address is added to the policy when it is needed.
- **Follows from it:** the source stays Apache-2.0 with nothing in the repository limiting reuse; desktop installers are not code-signed, which is a separate later decision.

## 1. Why

OFFLINE1 gave the web app a strict Content-Security-Policy, and its testing found the app sound. Two gaps were left for their own gate (OFFLINE1 decisions 14 and 18):

- **The desktop app has no policy at all** (`src-tauri/tauri.conf.json`: `"csp": null`). Its page can call native commands, so an injected script there could do more than in a browser. This is the larger gap.
- **Nothing stops text from becoming page structure or code at the browser's own API** (`innerHTML`, `eval`, a worker's address). The web policy already refuses inline and foreign scripts; Trusted Types adds a second, independent lock at the point where a string is turned into HTML or code.

The user also asked what other advanced measures are missing. Four are taken into this gate (decision 3).

**The aim:** no text that arrives from storage, an import, the clipboard or a dependency can become running code or script-bearing HTML, on the web or on the desktop, and a download of the desktop app can be proven genuine.

## 2. Decisions (user, 2026-12-19)

| # | Decision | Choice |
|---|---|---|
| 1 | How strict | **Enforce now, guarded** ("Enforce now, guarded (Recommended)"): Trusted Types is enforced on web and desktop. Our own code uses small named policies. Library strings pass through one guarded catch-all policy that refuses anything script-like, and all text-to-code is refused. It tightens to named policies only when the native editor replaces MathLive (E0–E3). |
| 2 | Web headers | **Style lock only** ("Style lock only (Recommended)"): only our own stylesheets may create `<style>` elements. The cross-origin isolation headers are left out, because the user plans embedding ("later we want users to embed app to their sites") and they would get in its way. |
| 3 | Also in this gate | **Release provenance, fuzzing the Rust reader, CI supply-chain extras** (the user's selection). |
| 4 | Embedding | **Its own later gate, EMBED:** a dedicated `/embed` page that chosen sites may frame. The full app stays unframeable (`frame-ancestors 'none'`), so nobody can trick clicks on a user's saved History and Notebook. |
| 5 | The fuzzing tool | **`cargo-fuzz`** (user: "option 1 welcomed"): a separate fuzz crate outside the core's workspace, with a nightly compiler in its CI jobs only. A named exception to the core's "no outside libraries" and pinned-compiler rules: the package is for development only, is not a math library and never ships, and the product still builds only with the pinned compiler. Every finding becomes an ordinary test on the pinned compiler. |
| 6 | When fuzzing runs | **Weekly deep, replay on pull requests** (user asked "what happens if we make it for every pull request? longwer?"; then "Weekly deep + replay per PR (Recommended)"): weekly, a long random run, about 30 minutes per target. On pull requests that change the reader or the engine, only the saved inputs are replayed, with no randomness, in about a minute, so a pull request fails only when it breaks an input that worked before. |
| 7 | Freezing built-in objects | **Our own safe freeze, on web and desktop** ("Our own safe freeze (Recommended)", asked during the build): Tauri's `freezePrototype` setting stops the app from starting, so the app freezes `Object.prototype` itself in a way its libraries survive. Tauri's setting stays off. See §4.2. |

**Already decided in OFFLINE1 and unchanged:** HSTS is not added now (decision 19); the desktop policy is checked on WebKitGTK (decision 14).

## 3. What was measured (2026-12-19, on the merged build)

- **Browser support:** Trusted Types is in Chrome 83, Firefox 148 and Safari 26 (MDN's compatibility data). Older browsers ignore the rule, and nothing breaks for them.
- **A report-only run** of the whole app (every workspace, the keyboard) gave 122 Trusted Types reports from six sources:

  | Source | Reports | How it is handled |
  |---|---|---|
  | MathLive writing HTML | 53 | Its documented hook (`MathfieldElement.createHTML`) covers 11 of its 25 writes. The other 14 are plain strings, so they need the catch-all policy. |
  | React writing HTML | 34 | Our own two sites (`MathStatic.tsx`, `NotebookPrintProjection.tsx`). React passes a trusted value through unchanged. |
  | zod's `new Function` probe | 27 | Its documented `jitless` setting turns the probe off. |
  | Workers | 6 | Our five `new Worker(...)` sites take a trusted address. |
  | The service worker's registration | 1 | Our one `register(...)` call takes a trusted address. |
  | The Notebook editor (ProseMirror) | 1 | It uses the page's catch-all policy when there is one. |

- **Why not named policies only:** MathLive's 14 plain writes cannot be routed without patching MathLive, which the freeze forbids (AGENTS.md).
- **Styles:** 493 inline style attributes (React, MathLive), which stay allowed. Only Notebook creates `<style>` elements (8 times).
- **The repository's main branch:** its ruleset requires a pull request, a review and four CI checks, and the owner role may bypass all of it. **This stays as it is, by the user's decision** (2026-12-19: "dont change this, i am the one who merges freely whenver i wants"). It is recorded here as a fact of the repository, not as a gap to close.

## 4. Design

### 4.1 Trusted Types on the web

**One module creates the policies before any other script runs** (`src/lib/security/trusted-types.ts`, the first import of `src/main.tsx`). Where the browser has no Trusted Types, its functions return their input unchanged.

| Policy | What it may create | Rule |
|---|---|---|
| `rezanova-html` | HTML from our math renderer, and from MathLive's hook | The guard below; anything unsafe is refused |
| `rezanova-script-url` | A worker's or the service worker's address | Only this origin, and only `/assets/...` or `/sw.js` |
| `default` (the catch-all) | HTML from library strings | The guard below; unsafe parts are removed |
| | Code from text (`eval`, `new Function`) | Always refused |
| | A script address | The same rule as `rezanova-script-url` |

**The guard** parses the string in a document that cannot run or load anything (`document.implementation.createHTMLDocument`), walks the result, and looks for:

- a `script`, `iframe`, `object`, `embed`, `base`, `meta` or `link` element;
- any attribute whose name starts with `on`;
- a `javascript:` address in a link or source attribute, or a `srcdoc`.

It parses and never matches patterns in the text, so a formula such as "once = 2" is not mistaken for an attribute, and an attribute value holding `>` cannot hide one.

**What happens on a find differs by policy** (settled while planning; it keeps pasting working):

- `rezanova-html` **refuses** (throws): our own renderer never produces such markup, so a find there is a fault. The editor's containment and the crash screen (OFFLINE1 §12) show what a user sees then.
- `default` **removes** the unsafe parts and lets the rest through. HTML pasted from Word or a browser carries `<meta>`, `<link>` and sometimes `<script>`, and the Notebook editor reads it through the catch-all; refusing would break every such paste. A string with nothing unsafe passes unchanged.

A fourth, private policy, `rezanova-inert`, only feeds the guard's own inert parse and the math clipboard reader's; it is never used on the live page.

**The header** gains `require-trusted-types-for 'script'; trusted-types default rezanova-html rezanova-script-url rezanova-inert`.

**Small changes in our code:**

- `MathStatic.tsx` and `NotebookPrintProjection.tsx` pass `rezanova-html` values;
- `MathfieldElement.createHTML` is set to the `rezanova-html` policy (a documented MathLive setting; a named addition to the freeze's exceptions);
- the five worker sites and the service worker's registration pass `rezanova-script-url` values;
- zod runs with `jitless`.

**When the native editor replaces MathLive** (E0–E3), the catch-all is removed and only named policies remain. This is recorded as an acceptance item of E3.

### 4.2 The desktop app's policy

- `src-tauri/tauri.conf.json` gets the web policy, plus only what the desktop app needs:
  - its command channel in `connect-src` (`ipc:` on Linux and macOS, `http://ipc.localhost` on Windows);
  - Notebook's local media server (127.0.0.1 on a port chosen at start, behind a token in the address) in `media-src`.
  - **Nothing for Tauri's asset protocol:** it is switched off in the app, so there is nothing to allow (found during the build; the design had listed it).
- Tauri sends the policy as a response header. It adds hashes only for inline scripts in `index.html`, and there are none, so the policy the app runs under is exactly the one written here.
- **Built-in objects are frozen by the app itself, on web and desktop** (decision 7; `src/lib/security/freeze-prototype.ts`, called first by `src/lib/security/install.ts`).
  - **The attack it stops:** prototype pollution. Hostile data that reaches a careless merge plants a property on `Object.prototype`, and every object in the page then seems to have it.
  - **Why not Tauri's `freezePrototype` setting:** it is a plain `Object.freeze(Object.prototype)`. JavaScript then also refuses `mine.toString = …` on any object that merely inherits `toString`. The number library inside Compute Engine does that at start-up, so the app did not start, in Chromium and in WebKitGTK (measured). `tools/security-policy.mjs --check` now fails if that setting is turned on.
  - **How ours differs:** each method of `Object.prototype` is first turned into a getter and setter. Reading gives the same function as before; assigning through an object of your own gives that object an ordinary property of its own. Then the object is frozen. Nothing can be added to it, replaced on it or removed from it.
  - **The legitimate use it blocks:** code that adds its own property to `Object.prototype` (an old polyfill, a plug-in doing so on purpose). None of ours does. A known limit for the EMBED gate and for integrated apps, which run in their own frame or through an interface (the security definition, §1).
  - **Not covered:** the workers. Each has built-in objects of its own, never touches the page, and Tauri's setting would not have reached them either.
  - **Cost, measured in Chromium:** about 1 to 3 nanoseconds a call on `hasOwnProperty`, `toString` and `valueOf` (5 million calls: 58, 62 and 58 ms frozen; 54, 57 and 42 ms not).
- **One source for both policies:** `tools/security-policy.mjs` holds the directives and writes the web header and the desktop setting. `test:ci-gate-alignment` fails if either drifts from it.
- **Checked on WebKitGTK,** the engine the Linux desktop app runs on, with `node tools/desktop-policy-check.mjs` (it serves the built app with the desktop policy and runs seven scenes; Chromium stands in for the Windows app's engine). Result on WebKitGTK 2.52.6 and Chromium 158: Trusted Types is enforced in both, and every scene passes with no policy report and no page error (solve, integrate, plot, Notebook, the three pages, MathLive's keyboard, the hostile probes). A WebKitGTK older than Trusted Types ignores that part. The tool is run by hand: CI has no WebKitGTK.
- **The real desktop app** (a debug build with the web files embedded) starts under a virtual display, draws the Equation page and stays up (30 seconds, checked by a picture of the window).
- **What a script cannot see inside the real desktop window** (the command channel and the media server under the policy) is checked by the user from a five-minute list before the merge: `.memory/sessions/2026-12/2026-12-19/2026-12-19__trusted-types1/desktop-check.md`.

### 4.3 The style lock

- `style-src-elem 'self'` and `style-src-attr 'unsafe-inline'` are added. `style-src 'self' 'unsafe-inline'` stays as the fallback for browsers that do not know the two finer rules (Safari before 26.2).
- **The attack it stops:** markup that reaches the page, from an import or a dependency, bringing a `<style>` of its own to cover or restyle the app (a fake button over a real one, hidden text).
- **Proven first, in both engines** (Chromium 158, WebKitGTK 2.52.6): a stylesheet made by script (`new CSSStyleSheet()`, adopted by the document) applies with no report; a `<style>` element is refused with one `style-src-elem` report; style attributes still work.
- **What moved.** The design counted 8 `<style>` elements in Notebook; they came from three sources:

  | Source | Before | Now |
  |---|---|---|
  | The printed page's size (`NotebookPdfExportDialog.tsx`) | a `<style media="print">` added for the print | a script-made stylesheet for print, removed after |
  | The page layout's rules (`useNotebookPagination.tsx`) | a `<style>` in the page stage, rewritten on every layout | one script-made stylesheet, its rules replaced on every layout |
  | The editor's base rules (Tiptap, twice: the document and the header and footer editor) | a `<style>` Tiptap adds to the page | Tiptap's documented `injectCSS: false`; the rules are in our own file, `src/styles/app/notebook-editor-base.css` |

- **The helper:** `adoptSheet(target, css, media)` in `src/lib/security/sheet.ts` returns a handle with `replace(css)` and `remove()`. Where the browser has no script-made stylesheets (the test environment; no supported browser) it falls back to a `<style>` element.
- **Unchanged for the user:** the editor's computed styles were recorded before and after and are identical. One deliberate difference: the cursor ProseMirror draws in a gap between blocks takes the text colour instead of black, which did not show on the dark page.
- **Kept honest by** the enforced-policy test: Notebook types, lays out a page and opens its print preview with no report and no `<style>` element left on the page; a hostile `<style>` is refused while a script-made stylesheet applies.

### 4.4 A test that keeps the policy honest

- `e2e/security-policy.spec.ts` serves the built app with the real policy **enforced**, opens every workspace, types on the keyboard, pastes, solves, integrates and plots, and fails on any policy report or page error.
- It also feeds hostile strings to each policy (a script element, an `onerror` attribute, a `javascript:` link, a foreign worker address, `eval`) and expects each to be refused.
- It runs in CI's end-to-end job on every pull request, and in the release workflow.

### 4.5 Release provenance (desktop)

In `release-linux.yml`, for each release file:

- **a build attestation** signed by GitHub (`actions/attest-build-provenance`, pinned by commit): proof that the file was built by this workflow from this commit;
- **a `SHA256SUMS` file;**
- **a software bill of materials** for the npm and Rust packages inside.

The release job alone gets the two extra permissions it needs. `SECURITY.md` gains the two commands a user runs to verify a download.

**Built (2026-12-19):**

- **Checksums:** `tools/release-checksums.mjs` writes `release-evidence/SHA256SUMS` over every `.AppImage`, `.deb` and `.rpm` and both bills of materials, each listed by its name alone. Rehearsed on stand-in files: `sha256sum -c` passes, and fails on a changed file.
- **Bills of materials:** `npm sbom --sbom-format cyclonedx --omit dev` (78 packages today), and `tools/rust-sbom.mjs`, which shapes `cargo metadata --locked` and the lock files' checksums into CycloneDX 1.5 with no new package (342 Rust packages today: 328 from the registry with their SHA-256, 14 of our own). It lists what the desktop crate and the core workspace reach through normal and build dependencies; the core's two check crates are listed too, though they do not ship.
- **The evidence files** are uploaded with the workflow run and attached to the release.
- **Permissions:** the workflow itself holds `contents: read`; only the release job holds `contents: write`.
- **No cache in a release build** (`package-manager-cache: false`): zizmor reported that a poisoned cache could end up in the shipped files.
- **Kept honest by** `tools/ci-supply-chain-core.mjs`, part of `npm run test:ci-gate-alignment`.
- **The build attestation** (built later the same day, after the user allowed the action's repository to be read: "Let me read that repo"): `actions/attest-build-provenance` v4.2.2, pinned by its commit `4d101475…`, signs a statement that this workflow run built the files `SHA256SUMS` lists (`subject-checksums`). The release job gains `id-token: write` (to sign as this run) and `attestations: write` (to store the statement), each with its reason, and the alignment check allows it exactly those and `contents: write`. `SECURITY.md` gives the `gh attestation verify` command. Since version 4 the action is a thin wrapper around `actions/attest`, which it pins by commit itself.
- **Provable only by a release run:** the whole release workflow. No release was made in this gate.

### 4.6 Fuzzing the Rust reader

Random-input testing of the input reader (`rezanova-input`) and the engine's entry points, weekly, looking for crashes, hangs and runaway memory. Each finding becomes a fixed test case. It starts from the existing input corpus, and from `x^999999999 = 1`, which still runs past 60 seconds.

**Tool and timing (decisions 5 and 6):**

- **The tool** is `cargo-fuzz`, in a fuzz crate outside the core's workspace (its own lock file). The nightly compiler is pinned to one dated version and used only by the fuzzing jobs.
- **Weekly:** a random run of about 30 minutes per target. New inputs that reach new code are saved to the corpus by a pull request, after review.
- **On pull requests** that change the reader's or the engine's crates: the saved corpus is replayed, with no randomness.
- **Limits per input:** a time limit and a memory limit, so a hang or runaway memory is reported as a finding and does not stall the job.

**Built (2026-12-19):**

- **The crate** is `fuzz/`: its own workspace, lock file, target folder and compiler (`nightly-2026-12-10`). One outside library is named (`libfuzzer-sys` 0.4.13, exact), with the 9 packages it needs itself, all pinned with checksums in `fuzz/Cargo.lock`. The core's lock file and rules are untouched; `npm run test:ci-gate-alignment` holds the crate outside the core.
- **Three targets:**

  | Target | What receives the random bytes | What must hold |
  |---|---|---|
  | `input_parse` | the reader, `parse_math`, on any UTF-8 text | no crash, hang or memory fault |
  | `input_bind` | the binder's boundary, `bind_bytes`, on any bytes | the same, and the status is one of the three known ones with UTF-8 output |
  | `equation_solve` | the engine's boundary, `solve_bytes`, on a request | the same, with UTF-8 output |

- **Limits (measured, not guessed):**
  - per input, 10 seconds and 2 GB; past either is a finding;
  - inside `equation_solve` the request's own limits are replaced by work 200,000 and allocation 100,000,000. The instrumented build is about 24 times slower than an ordinary one: a recorded request that takes 0.85 s natively took 20 s at work 20,000,000. This tests that the engine stops at its limit; it does not shorten what the app allows;
  - the memory checker's set-aside of freed memory is 64 MB (its default 256 MB put the process at 1.2 GB after 717 inputs, while the engine itself stays at 15 MB over the same inputs in an ordinary build).
- **Seeds come from the repository's own data**, written on every run by `tools/fuzz-replay.mjs` and not committed: the 1,540 rows of the Equation corpus plus `x^{999999999}=1` for the reader and the binder, and the recorded Equation requests for the engine.
- **Four folders** (a change from the design's single "corpus"): `fuzz/seeds/` (written each run), `fuzz/findings/` (committed: fixed findings and inputs a review chose to keep; replayed on every run), `fuzz/corpus/` (what a run discovers: thousands of files, uploaded by the weekly job, not committed), `fuzz/artifacts/` (a finding; fails the run).
- **The jobs:**
  - **pull requests** (`fuzz-replay` in `ci.yml`): when the change touches `crates/`, `fuzz/`, the replay tool or the corpus file, every seed and kept input runs once, with every 8th recorded request for the engine. Otherwise the job passes without building.
  - **weekly** (`fuzz-weekly`): 30 minutes of random inputs per target, then the corpus and any finding are uploaded.
- **A finding** is made as small as it will go, kept in `fuzz/findings/`, and gets an ordinary test in the crate that owned the fault, on the pinned stable compiler.

**Results in this gate:**

| Target | Replay | First random run (10 minutes) | Findings |
|---|---|---|---|
| `input_parse` | 1,541 inputs, under 1 s | 5,636,950 inputs (9,379 a second) | none |
| `input_bind` | 1,547 inputs, 1 s | 1,494,726 inputs (2,487 a second) | none |
| `equation_solve` | 717 inputs, about 60 s | 178,817 inputs (297 a second) | none |

- **`x^{999999999}=1` is not a finding.** The engine stops at its work limit: 66 ms at work 1,000,000, 5.5 s at 100,000,000 (ordinary build). At the page's default limit of 20,000,000,000 that is about 17 minutes by proportion (not run). The limit works; what a sensible default is, as a time bound, belongs to the Equation track and is not changed here.
- **Provable only on GitHub:** both jobs. The fuzzing build takes 3 min 37 s here; the first runs there will show the jobs' real times.

### 4.7 CI supply-chain extras

In the weekly `dependency-audit` job:

- `npm audit signatures` for the app and the website (registry signatures and provenance on every installed package);
- a static check of our workflows for unsafe patterns (zizmor, pinned to one version), also run when a workflow file changes.

**Built (2026-12-19):**

- **Signatures:** the weekly job installs the app's and the website's packages without running their scripts, then runs `npm audit signatures` for each. Not checkable in this session (the signature service is not reachable from it); its first proof is the weekly run.
- **The workflow checker:** `tools/run-zizmor.sh` installs zizmor 1.33.1 into a throwaway environment from `tools/zizmor-requirements.txt`, which pins the version and the SHA-256 of its files (pip refuses a file whose hash differs; checked with a wrong hash). The design said "pinned to one version"; the hash goes further.
  - **Every pull request** (job `workflow-lint`, not only when a workflow changes: it takes seconds): offline, reading only our own files.
  - **Weekly:** online as well, which asks GitHub about the actions we pin.
- **What it found, and what was done:**

  | Finding | Level | Done |
  |---|---|---|
  | The release build restored an npm cache | high | Fixed: no cache in the release workflow |
  | `contents: write` held by the whole release workflow | high (shown only in its stricter mode) | Fixed: only the release job holds it |
  | The runner's own `gh release` could replace `softprops/action-gh-release` | informational | Accepted for now, recorded in `.github/zizmor.yml`: the action is pinned by commit, and changing how a release is published can only be proven by a release run |
  | No limit on concurrent runs | low (stricter mode only) | Accepted: it is about runner time, not safety |

- **Checked:** the checker passes on the three workflows, and fails (exit 14) on a step added on purpose that puts a pull request's title into a shell command.

## 5. Approaches considered for decision 1

| Approach | Today | Cost | Verdict |
|---|---|---|---|
| **Enforce now, guarded** | Enforced; a guarded catch-all for library strings | The catch-all is weaker than named policies | **Chosen** |
| Report only until MathLive leaves | Nothing is refused; CI keeps the list from growing | No protection until E3 | Not chosen |
| Patch MathLive for strict now | Named policies only | A second freeze exception, and a patch to re-verify on every MathLive update | Not chosen |

## 6. Not in this gate

- **EMBED** (decision 4), and with it the cross-origin isolation headers.
- **HSTS** (OFFLINE1 decision 19).
- **A reporting endpoint** for policy violations: it needs a collector, and sends data from users' browsers.
- **Tauri's isolation pattern** for commands: a larger change; reconsidered if the desktop app gains commands that touch more than its own storage.
- **The `MAIN` ruleset is not changed** (user, 2026-12-19): the owner merges when he chooses, and no later gate should propose otherwise.

## 7. Commits (branch `claude/trusted-types1`)

1. This specification, decisions, roadmap and state records.
2. `tools/security-policy.mjs`; the policies module; zod's setting; our seven call sites; the header. The end-to-end test.
3. The desktop policy, the app's own freeze of built-in objects, the WebKitGTK check.
4. The style lock; Notebook's style elements.
5. Release provenance; the CI extras.
6. Fuzzing: the fuzz crate, its targets, the weekly run and the replay on pull requests; AGENTS.md (the freeze's named addition, the fuzz crate's exceptions, the security rules for new code).
7. The guard refuses elements whose content is read differently by context; evidence and records. The pull request is opened only on the user's word.

## 8. Checks

- Unit tests of the guard and the address rule: each hostile string refused, each kind of real MathLive markup accepted (the keyboard, the menu, a matrix, text mode).
- The guard's cost on MathLive's busiest write, measured; a cache by string if it shows.
- The end-to-end test of §4.4, with mutations: the guard removed, a policy name dropped from the header, a foreign worker address allowed.
- The desktop app on WebKitGTK.
- The repository's checks, the bundle report and the startup-closure ratchet (the policies module is in the startup path).
- Notebook's focused tests for the style change. Its full suites, and the full CI set, run in the pull request's CI.

## 9. What was built and measured (2026-12-19)

**The policy in force:**

| Measure | Before | After |
|---|---|---|
| Trusted Types reports over every workspace and the keyboard | 122 (report-only run, §3) | 0, with the policy enforced |
| HTML the catch-all had to change among what the app and its libraries write themselves | not known | none (the enforced-policy test fails if it changes any) |
| `<style>` elements made by script | 8 | 0 |
| Eager JavaScript, raw | 2,416.78 kB (main at `18f07d78`) | 2,419.89 kB (+3.11 kB) |
| Eager JavaScript, gzip | 676.49 kB | 677.65 kB (+1.16 kB) |

- **The guard's cost** (Chromium, the built app, the policy enforced):
  - the keyboard's first write, 85,009 characters: 9.6 ms, once;
  - typing `x^2+3x-4=0`: 380 writes through the named policy in 19.1 ms altogether, 290 through the catch-all in 0.7 ms;
  - a repeated write is a lookup among the last 64 verdicts: 200 repeats of a 35,173-character write take 3 ms (a browser test keeps this true).
- **The freeze's cost:** 5 million method calls take 58 ms frozen and 54 ms unfrozen (three runs each: 58, 62, 58 against 54, 57, 42).
- **Both desktop engines** (WebKitGTK 2.52.6, Chromium 158): all seven scenes of `tools/desktop-policy-check.mjs` pass under the desktop policy. The real debug desktop app starts and draws the Equation page.
- **Fuzzing:** no finding (§4.6).
- **Found by the final review and fixed:** the guard judged a string by one reading, in a template with scripting off. Elements whose content is read differently elsewhere (`style`, `noscript`, `textarea`, `title`, `xmp`, `noembed`, `noframes`, `plaintext`) are now refused whole, with nine tests of such strings. Nothing the app or MathLive writes uses one.
- **A second layer under the guard:** the policy's `script-src 'self'` already refuses inline handlers and `javascript:` addresses, so a string the guard misjudged still could not run.

**Checks run for the whole branch:**

| Check | Result |
|---|---|
| The 21 static gates CI runs, one at a time | each passes |
| `eslint .` and stylelint; `tsc -b` | pass |
| The build | passes |
| Focused unit tests around the changed code | 103 pass (17 files) |
| Focused UI tests | 94 pass (9 files) |
| Browser tests on the built app: the enforced policy (3), offline (4), the phone keyboard (9) | 16 pass |
| Tool tests: policy source (15), alignment and supply chain (62) | pass |
| Desktop: `cargo check`, 83 desktop tests, the engine check in both engines | pass |
| Mutations: the guard removed, a policy name dropped, a foreign address allowed, a renderer skipping its policy, Tiptap injecting styles, a style element put back, the style lock dropped, the freeze call removed | each caught |

**Not run, and why:**

- The full unit, UI and browser suites, Notebook's and Integration's full suites: they run in the pull request's CI.
- The release workflow, the weekly jobs (`fuzz-weekly`, signatures, the online workflow check): they need a release or a scheduled run on GitHub.
- `npm audit signatures`: its signature service cannot be reached from the build session.
- The headers as the real host sends them, and the service worker script under them: the branch preview could show it; it cannot be reached from the build session.
- The real desktop window's storage, printing and command channel, and the Windows and macOS apps: the user's five-minute list in the dossier (`desktop-check.md`).

**Open:**

- **The signed build attestation** (§4.5) is built, and only a release run can prove it.
- **`softprops/action-gh-release`** could be replaced by the runner's own `gh release` at the next change to the release workflow.
- **The page's default work limit as a time bound** (`x^{999999999}=1`, §4.6): an Equation-track question.
- **`npm run test:bundle-size` fails on main already** (eager JavaScript over its 2,200 kB cap since before this gate; not in CI). This gate adds 3.11 kB to it.

## 10. The 13 open GitHub alerts (user, 2026-12-19: "Fix all in this branch")

The user asked for the repository's open alerts (10 from code scanning, 3 from Dependabot) to be dealt with in this branch.

| Alert | Where | What it is | Done |
|---|---|---|---|
| #5, #10 | Graphing's complex evaluators (`complex-plan.ts`, `complex-interval.ts`) | A function was looked up by an operator name in a plain object, which also finds what every object inherits (`constructor`, `toString`) and would call it | The tables are Maps; such a name is an operator the evaluator does not cover |
| #6 to #9 | Graphing's condition solver (`condition-intervals.ts`) | The same, for a comparison operator read from a stored document | A Map; an unknown operator leaves the condition unresolved |
| #4 | Notebook's library session | Without `randomUUID`, a document's identity came from `Math.random` | `src/lib/notebook/random-token.ts`: `randomUUID`, or 16 bytes of `getRandomValues`. The export job's identity uses it too |
| #20 | The phone keyboard's key labels (`plainLabel`) | Markup taken out in one pass; a scanner cannot see that one pass is enough here | Repeated until nothing changes. No behaviour changed: the labels are our own constants |
| #1 | The math clipboard reader (`envelope.ts`) | Pasted HTML parsed with `DOMParser` | Already replaced in this gate by `parseInert` (§4.1): a template in a document with no window, where nothing runs or loads |
| #17 | A Rust test helper (`crates/rezanova-graph/tests/support/small.rs`) | "Cleartext logging": an assertion message prints a small test number | A false positive, left as it is. For the user to dismiss in GitHub |
| Dependabot ×3 | `css-what` 7.0.0 in the website's lock file, through `svgo`, from Astro | Three advisories about untrusted CSS selectors; the website only optimises our own SVG files at build time | `overrides` pins `css-what` 8.1.0 (the fixed release) in `website/package.json`. `npm audit` reports 0; the site's check, 5 tests and build pass; svgo's selector plugins were run by hand on a sample |

- **Not flagged, left as they are:** two Notebook node identities (`selection.ts`, `NotebookRichCanvas.tsx`) still take a short suffix from `Math.random`. They name nodes inside one document, not documents, and other code reads their format.
- **Four new alerts on the pull request itself** (CodeQL, on `src/lib/security/`):

  | Alert | What it is | Done |
  |---|---|---|
  | Incomplete URL scheme check (`html-guard.ts`) | The guard refused `javascript:` addresses but not `vbscript:` or `data:` | **Fixed.** `vbscript:` is refused. `data:` is refused except a picture that is merely drawn (`data:image/…` on anything but SVG's `use`), which is what the policy's `img-src` allows. Thirteen tests |
  | Cross-site scripting, the inert parse (`parseInert`) | A string is written into a template | **False positive, dismissed by the user** (decision below). The template belongs to a document with no window: nothing in it runs or loads. It is how the guard reads a string |
  | Cross-site scripting, `rezanova-html`'s `createHTML` | A policy returns a string | **False positive, dismissed by the user.** The string is returned only when the guard found nothing unsafe in it; otherwise the policy throws |
  | Cross-site scripting, the catch-all's `createHTML` | The same | **False positive, dismissed by the user.** The string is returned unchanged only when the guard found nothing unsafe; otherwise its cleaned form is returned |

- **Why a scanner flags the last three:** it recognises a known cleaning library, not a cleaner written here. **User decision, 2026-12-19:** "You dismiss them (Recommended)". Not chosen: replacing the guard with DOMPurify in this pull request; planning that as a later gate. A second layer stands under the guard either way: `script-src 'self'` refuses inline handlers and `javascript:` addresses by itself.
- **Provable only on GitHub:** that the alerts close. Code scanning closes its alerts when the fixed code reaches `main`; Dependabot when the lock file does.

