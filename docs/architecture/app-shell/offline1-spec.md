# OFFLINE1 — The Web App Works Offline and Installs Like an App

Date: 2026-12-18. Status: **merged 2026-12-19 (#121)** (an app-shell gate taken before W3; user decision 2026-12-18). Its two deferred items, Trusted Types and the desktop app's policy, are the next gate ([TRUSTED-TYPES1](trusted-types1-spec.md)).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. Why

The desktop app works offline, but the web version (rezanova-cas.com, Cloudflare Workers static assets from `dist/`) needs the network on every load.

The user compared it with Construct 3's web editor, which offers "Install as app" and then runs offline. That editor is a Progressive Web App: a service worker caches its files, and a web app manifest makes it installable.

REZANOVA suits this unusually well:
- **All its mathematics already runs on the device:** the Equation, Integration, input and Graphing WebAssembly modules run in workers.
- **No request leaves the origin at run time:** no external host appears in `src/` or `index.html`.
- **Its data is already local:** settings and History are in `localStorage`, Notebook documents in IndexedDB.

Only the delivery of the files needs the network.

Phone use is also hard (user, 2026-12-18):
- tapping a field opens MathLive's keyboard over a third of the screen;
- its keyboard and menu icons crowd every field;
- a long input cannot be scrolled.

## 2. Decisions (user, 2026-12-18)

| # | Topic | Decision |
| --- | --- | --- |
| 1 | When | Its own gate now, before W3 |
| 2 | Service worker | Ours, hand-written (not Workbox or `vite-plugin-pwa`) |
| 3 | What is cached | Every workspace, but only the WebAssembly build this browser runs (SIMD or plain) and only `.woff2` fonts |
| 4 | Updates | Download in the background, then an "Update ready — Reload" notice. If ignored, the new version starts at the next launch. Never reloads by itself |
| 5 | Install entry | "Install as app" in the Menu (the tab strip's "+" menu, Ctrl+K), shown only where the browser offers installing. Safari gets the Add to Dock / Add to Home Screen steps |
| 6 | Icon | The R logo (`website/source-assets/logo-transparent.png`) for the web app's tab and install icons and for the desktop app (`src-tauri/icons`, until now Tauri's default logo). Filled icons put the R on `#10191a`, Instrument's page colour |
| 7 | Keeping data | Ask the browser to keep data only when running installed. Settings shows whether data is protected |
| 8 | Phone input | A narrow exception to the MathLive freeze, in this gate: the keyboard no longer opens by itself, the menu icon is hidden, and long inputs scroll |
| 9 | Typing on phones | MathLive's keyboard on demand, from a smaller keyboard icon (not the phone's own keyboard: MathLive hard-codes `inputmode=none` on its typing element, `mathlive.mjs` line 39432) |
| 10 | Phone pass | "A phone user must never be annoyed": the whole app gets a phone pass in this gate, not only the inputs (§7) |
| 11 | Supported phones | Screens from 360 px wide (Android; Samsung's Galaxy S base models). iPhones from the iPhone X's 375 × 812; smaller iPhone screens (the iPhone 8 and SE size and below) are not supported |
| 12 | Graphing touch | One finger pans, two fingers pan and pinch-zoom, a finger pressed on a curve traces it, and the 3D view orbits under one finger (§7) |
| 13 | Security fixes in this gate | After the review (§9), four fixes go into this pull request: the web app's security headers, the Notebook colour check, the desktop app's Rust updates, and the tooling and website dependencies with the release actions pinned (user, 2026-12-19) |
| 14 | Desktop CSP | The desktop app's Content Security Policy (`csp: null` in `src-tauri/tauri.conf.json`) gets its own gate, with a check in WebKitGTK (user, 2026-12-19: "Own gate with a check") |
| 15 | Test run | "All tests" for this pull request means everything CI runs (the crusher cases and parked slow runs stay out), run only after the user approves, once a point the user raised is discussed (user, 2026-12-19) |
| 16 | TypeScript 7 | TypeScript 7.1.2, the stable release, joins this gate (user, 2026-12-19: "since we are updating dependencies"; then "Side by side + port our 4"): it does all type-checking, and the repository's four users of TypeScript's API move to TypeScript 7's API. TypeScript 6 stays only for typescript-eslint and the website (§10) |
| 17 | Hardening in this gate | After the testing of §11 (user, 2026-12-19): CI and supply-chain locks, a crash screen, and a service worker that verifies each file before caching it (§12). npm refuses package versions younger than 7 days ("7 days") |
| 18 | Trusted Types | Its own gate, together with the desktop policy of decision 14 (user, 2026-12-19: "Own gate, with desktop CSP") |
| 19 | HSTS | Not added now (user, 2026-12-19: "Skip HSTS for now") |
| 20 | Phone fixes after the austere review | In this gate (user, 2026-12-19; §13): the Equation field takes the full width with its controls on a line above ("Field full width, controls above"); Graphing opens ready to type; a slim header; clearer tabs; the small things; Integration gets the Instrument look and scrolls to its answer, its wording changed only after the user sees proposals ("Look + scroll now, wording later") |
| 21 | Phone keyboard | A wider freeze exception (user, 2026-12-19: "option 1 but also ... it needs a redesign"; then "One full equation page"): on phones the keys fill the width and the first page holds a whole equation (8 keys across, 5 rows), through MathLive's documented `layouts` setting and CSS only |
| 22 | Functions and operators on the phone keyboard | One `f(x)` page beside `123`, 8 keys across, built from the keys of the workspace the field is in; the tabs become `123`, `f(x)`, `abc`, `αβγ` (user, 2026-12-19: "dont forget that we need to include functoons and other operators in the keyboard"; then "One f(x) page") |
| 23 | More functions | Behind a long press on sin, cos, tan and ln, each tested first; a workspace gets only the names it reads (user, 2026-12-19: "option 1", Add more by long-press) |
| 24 | More symbols | Behind a long press on the key each belongs with, tested the same way (user, 2026-12-19: "what about relations and other symbols?"; then "Add by long-press") |
| 25 | Showing that a key hides more | Its first hidden symbol, small, in its corner, and a first-time line above the keys that goes for good after the first long press (user, 2026-12-19: "how can we let users know that a long press hides other options?"; then "Corner symbol + first-time tip") |
| 26 | Opening the phone keyboard | Touching a field opens it (user, 2026-12-19, found on an iPhone 15 Pro in Chrome: "the keyboard doesnt show up when touching a field ... we must fix such inputiing bugs"). This replaces decision 9's icon-only rule; §14 |
| 27 | Closing the phone keyboard | A tap elsewhere, Enter, or the keyboard icon; scrolling the page does not close it (user, 2026-12-19: "Tap outside, Enter or icon") |
| 28 | Confirming on the iPhone | A test branch first, with a temporary on-screen log shown only with `#kbd-debug` in the address, removed before the merge (user, 2026-12-19: "Push a test branch first"; "Yes, removed before merge"). Removed on 2026-12-19 after the iPhone confirmed the fixes |
| 29 | A sweep across a field | It only scrolls the field; selecting takes a long press, then a drag (user, 2026-12-19, after the iPhone confirmed decisions 26–27: "the input is highlighted and scrolled while being highlighted which is annyoing and awkward, what should happen for selecting is when a long press and then scrolling while just sweeping normally just scroll horizontally") |
| 30 | Cut, Copy and Paste on a phone | When a long press ends, a small bar just above the field offers Cut, Copy, Paste and Select all; with nothing selected it offers Paste and Select all (user, 2026-12-19, after the iPhone confirmed decision 29: "when we select and even drag we must see options like copy, cut, and paste"; then "Bar above the field"; "Paste and Select all") |
| 31 | How long a long press is | 0.7 s of rest before a drag selects, and the edit bar comes up at that moment, while the finger is still down, as the sign that selecting has begun (user, 2026-12-19, after a pause before a sweep selected on the iPhone: "scrolling now in the filed doesnt work properky ... when scrolling it drags selection highlight instead"; then "0.7 second") |
| 32 | Dependabot's first run | Tidy it up: fix its settings and redo the worthwhile updates in one pull request (user, 2026-12-19, on seeing ten update pull requests at once: "what is this!!!! what should i merge! it is very chaotic"; then "Tidy up updates") |
| 33 | The Node rule in the lock file | CI reads the Node rule from `package.json` only; the lock file is taken as npm writes it (user, 2026-12-19: "Check package.json only (Recommended)") |
| 34 | Node 26 | Its own pull request, next; this tidy-up stays on Node 24 (user, 2026-12-19: "why node 24 not node 26? tell me"; then "Own pull request, next (Recommended)") |
| 35 | How a session gets Node 26 | A script in the repository downloads the exact pinned version, checks its SHA-256 and unpacks it outside the repository (user, 2026-12-19: "A script in the repo (Recommended)") |
| 36 | When Node 26 is built | Now, before TRUSTED-TYPES1 (user, 2026-12-19: "Merged let's plan and decide for node26"; then "Build it now (Recommended)") |

## 3. The service worker

- **`tools/build-service-worker.mjs` runs after `vite build`.**
  - It reads `dist/.vite/manifest.json` and lists `dist/`.
  - It writes `dist/sw.js` with a version (a hash of every cached file's name and bytes) and three file lists: common, plain-only and SIMD-only.
  - Fonts: `.woff` is left out wherever a `.woff2` of the same name exists.
- **Install is atomic.** The worker picks the build with the loader's own probe (`SIMD_PROBE` in `src/lib/wasm-engine/module.ts`). It fetches every listed file into `rezanova-<version>` with `cache: 'reload'`. One failure fails the install, and the previous version stays.
- **Fetch:**
  - navigations get the cached `index.html`;
  - listed files come from the cache;
  - anything else goes to the network.

  Vite's hashed file names mean a page only asks for its own version's files, so the binder's and the solver's builds never mix (W0B-2's build identity).
- **Update:** a new worker waits until the page asks it to take over (the Reload button) or until no page of the old version is open. Taking over deletes older `rezanova-*` caches.
- **Never registered** in development or inside Tauri. Registration uses `updateViaCache: 'none'`, so Cloudflare's cache headers do not matter.

## 4. The page side

- **`src/lib/pwa/`** holds registration, the install state, the update state and the storage request (when installed).
- **The Menu** gains "Install as app".
- **The shell** shows the update notice.
- **Settings → General** gains an "Offline" row: the version cached, whether the app is ready offline, and whether data is protected.

## 5. Manifest and icons

- **`public/manifest.webmanifest`:**
  - "REZANOVA CAS", short name "REZANOVA";
  - `display: standalone`;
  - colours `#10191a`;
  - icons: 192 and 512 `any` (the transparent R), and 192 and 512 `maskable` (the R in the safe zone on `#10191a`).
- **`index.html`** links the manifest, the R favicon (replacing Vite's default `vite.svg`), and a 180-pixel Apple touch icon.
- **Generation:** `tools/app-icons.mjs` renders them from the R in Chromium, and `tauri icon` regenerates the desktop set.
- **AGENTS.md's image rule:** these are platform icons derived from the existing raster R (AGENTS.md: platform app icons stay raster; existing raster files stay until redrawn).

## 6. Phone input (decisions 8–9)

**Measured** in Chromium's Pixel 7 emulation (412 × 839), on the Equation page, 2026-12-18:

| | Before | With the phone rules |
| --- | --- | --- |
| A row's field | 195 px wide | 195 px wide |
| The two icons | 60 × 60 px each (MathLive's `pointer: coarse` minimum) | The keyboard icon 36 × 36 px, the menu icon hidden |
| Room for the math | 37 px | 129 px |
| Tapping the field | Opens MathLive's keyboard, 306 px tall | Places the cursor only |
| Tapping the keyboard icon | — | Opens the keyboard |
| An 857-px expression | Cannot be scrolled: the content part is `overflow: hidden` and the container `touch-action: none` | A sideways swipe scrolls it (276 px in the test) |
| A tall input | The field grows; vertical swipes on a focused field did not scroll the page | Vertical swipes scroll the page (`pan-y`) |

**The rules** apply on a phone: a coarse primary pointer with the screen's shorter side at most 640 px (`src/lib/device/phone.ts`), so a phone turned sideways is still a phone (the plan said "at most 640 px wide"; a landscape phone is wider and needs the rules most). They use MathLive's public API and its documented `::part`s only:
- the keyboard policy is `manual` on phones;
- `::part(menu-toggle)` is hidden;
- `::part(virtual-keyboard-toggle)` is 36 px;
- `::part(content)` scrolls sideways;
- `::part(container)` allows panning.

**Rechecked** with the shipped code on the Galaxy S8 (360 px) and iPhone X (375 px) presets: tapping a field leaves the keyboard closed (policy `manual`), the menu icon is hidden, the keyboard icon is 36 px and opens the keyboard, and one swipe scrolls a long equation (94 and 136 px).

**Not run:** WebKit iPhone emulation, because Playwright's WebKit is not installed in the cloud session (its download hosts are not allowed). The user checks on a real phone.

**Left for the native editor:** the keyboard's layout, which is "too limited", goes in `docs/architecture/input/editor-pain-log.md` for E0.

## 7. The phone pass (decisions 10–12)

**Found** by measuring every workspace at 360 × 740 (Galaxy S8), 375 × 812 (iPhone X) and 412 × 839 (Pixel 7) in Chromium:
- **The tab strip** grew wider than the screen with three tabs, so a phone zoomed the whole app out, and its + and Menu buttons scrolled out of reach: with four tabs nothing could be opened.
- **The 2D graph** had no pinch: only a mouse wheel zoomed. A second finger restarted the drag from its own place, so the view jumped. A finger could not trace (tracing followed the hover).
- **The 3D graph** could not be moved by a finger at all: orbit was Alt and drag, pan the middle button, zoom Alt and the right button.
- **Graphing's layout:** the expression list, opened, covered the whole graph and sat under the 2D/3D switch; the Real/Complex/Both switch ran off the screen; the status bar's texts overlapped; its hints said "click" and "scroll".
- **iOS zoom:** fields with text under 16 px (a row's key on the Equation page, History's search) make iOS Safari zoom the page in on focus.
- **Small targets:** a tab's Menu and Close buttons (28–30 px wide), Equation's remove button (29 × 32), its row key (28 tall), Graphing's 2D/3D and pane switches (28–30), the Settings switches and History's select-all box (13 px), the "Advanced" summaries (22 tall).
- **Guide** ran 4 px past the right edge at 360 px (a card title and its tag that could not wrap).

**Fixed:**
- **Shell** (`src/styles/app/phone.css`): the page is never wider than the screen; the strip scrolls inside itself, its + and Menu buttons stay pinned at its right end, and the open tab is scrolled into view clear of them (`WorkspaceTabs.tsx`). Under 640 px only the open tab carries its Menu and Close buttons (40 px each). On touch screens Menu entries are 44 px tall, switches and check boxes get a finger-sized target around them, and a quick second tap never zooms (`touch-action: manipulation`).
- **iOS zoom:** on iPhone and iPad only, the viewport gains `maximum-scale=1` (`src/lib/device/apple.ts`). iOS then stops zooming into fields, and people can still pinch-zoom the page; Android keeps its plain viewport, where the limit would block pinch zoom.
- **Graph gestures** (`src/app/graphing/graph-pointer-gesture.ts`, used by the 2D, complex and 3D views): one finger pans; two fingers pan by the point between them and pinch-zoom about it; adding or lifting a finger starts a new segment from the current view, so it never jumps; only a still, single press taps. A finger pressed on a curve traces it. In 3D a finger orbits and a tap picks; two fingers pan and pinch-zoom. The mouse keeps its buttons and keys. Measured: a 100 px drag moved the view 100 px; a pinch from 40 to 160 px zoomed 4× about the fingers; lifting one finger mid-pinch did not move the view; in 3D a 4× pinch brought the camera 4× closer.
- **Graphing layout** (under 600 px, Graphing's compact size class): the page's own header gives its height to the graph (the tab names the page); the toolbar takes two rows, its buttons and then the Real/Complex/Both switch across the width; an open expression list takes the top 44 % and the graph the rest, so the curve being typed stays in view above MathLive's keyboard; the status bar keeps one line and says "tap", "drag" and "pinch" on a touch screen.
- **Equation:** the row key and remove button are 40 px on touch screens; the hint names the keyboard icon instead of Shift+Enter on a touch screen.
- **Guide:** less nested padding under 640 px, and a card's title and tag wrap.

**Left as is:** the Notebook's ribbon (34 px buttons, a group cut at the right edge at 360 px) and its editor. Its suites are not run in this gate, so it is not changed here; it is recorded for a Notebook phone pass.

## 8. Checks

- **Unit and UI tests:** the file-list generator, the install and update states, the Menu entry, the notice and the Settings row.
- **Playwright on the built app:**
  - open it offline after one visit, solving x² = 4 and opening every workspace;
  - the update notice;
  - the phone rules in emulation.
- **The size of the cache** is recorded.
- **The repository's ordinary checks** (`test:affected`, bundle size, the startup closure, lint, `tsc -b`, file sizes, memory protocol, `cargo check` of `src-tauri`).
- **The security fixes (§9):**
  - `test:app-identity` reads `public/_headers` and checks its policy;
  - `test:offline-app` checks that the worker never caches `_headers` or `_redirects`;
  - `mark-color.test.ts` checks the colour rule, the editor's round trip and the web export's `styles.css`;
  - `cargo audit` of both Rust lock files; `npm audit` of the app and the website;
  - the desktop crate's storage tests (the SVG checker);
  - the website's check, build and tests.

## 9. Security review (2026-12-18 to 2026-12-19)

The user asked for a review of the whole app once the gate was built. It covered:
- the web app, its service worker and its hosting;
- the desktop app;
- the Notebook's import and export;
- the CI and release workflows;
- every dependency lock file.

**Fine as is:**
- **MathLive escapes hostile LaTeX.** 13 payloads were tried. `\href{javascript:…}` throws rather than making a link.
- **The Notebook's web export escapes its text.**
- **The zip import is hardened:**
  - paths are checked;
  - links are refused;
  - only stored entries are accepted;
  - sizes and counts are bounded;
  - duplicates are refused.
- **The service worker** answers only same-origin GET requests and activates only on the page's message.
- **No `eval` or `new Function`** in the built JavaScript, except zod's probe (below).
- **No `message` listener on the window.**
- **The desktop app's Tauri permissions are minimal.**
- **The CI workflows cannot be injected into**, and `checkout` and `setup-node` are pinned by commit.

**Fixed in this gate (decision 13):**

1. **The web app's security headers** (`public/_headers`, read by Cloudflare's static assets):
   - **The policy:** a Content Security Policy with `default-src 'self'` and `script-src 'self' 'wasm-unsafe-eval'` (the engines' WebAssembly). Also `object-src 'none'`, `base-uri 'none'` and `frame-ancestors 'none'`; `connect-src`, `worker-src` and `manifest-src` are `'self'`.
   - **The other headers:** `nosniff`, `X-Frame-Options: DENY`, a strict referrer policy, a Permissions-Policy that turns off camera, microphone, location, payment and USB, and `Cross-Origin-Opener-Policy: same-origin`.
   - **`/sw.js`** is served `no-cache`.

   In Chromium, with this exact policy on the production build, every workspace works: solve, integrate, plot in 2D and 3D, the service worker, every page and the keyboard. The one violation reported is zod's `new Function` probe. zod catches it and falls back, so it is left as is.

   The service worker never caches `_headers` or `_redirects`.

   Not verified here:
   - Cloudflare's documentation for `_headers` (the documentation service's quota was spent);
   - the live site's headers (`rezanova-cas.com` is not reachable from the cloud session).

   Both are to be checked on the first deploy.
2. **The Notebook colour check** (`src/lib/notebook/document/mark-color.ts`):
   - **The risk:** a saved or imported document could carry any string as a highlight or text colour. That string reached CSS in the web export's `styles.css`, the editor's inline style and the print view. A value such as `red;} * { background: url(…) }` ended its rule and loaded a remote file.
   - **The rule:** only hex, `rgb()`/`hsl()` with numbers, and colour names pass, at every place a mark colour is used. Word gets six hex digits.
   - **What survives:** the app's own palettes and the colours a paste brings (`rgb(…)`) pass. Anything else is dropped, so the mark keeps its default colour and the document still opens.
3. **The desktop app's Rust dependencies** (`src-tauri/Cargo.lock`):
   - **quick-xml 0.39 → 0.41.** The SVG checker in `src-tauri/src/notebook_storage/assets.rs` reads attributes with quick-xml's duplicate check. Before 0.41 that check ran in quadratic time (RUSTSEC-2026-0194), so a crafted SVG in an imported notebook could hang the app. The checker now calls the non-deprecated `decoded_and_normalized_value`, which is the same call.
   - **plist 1.8 → 1.10** (through tauri; it brings quick-xml 0.41).
   - **serde_json 1.0.157, url 2.5.9, tokio 1.53.3, anyhow, rustix**, and the yanked clipboard-win and pin-project-lite replaced.
   - **Result:** `cargo audit` finds no vulnerabilities. It still warns that chrono and pin-utils are unmaintained; neither has a replacement.
4. **Tooling and website dependencies:**
   - **The app:** `npm audit fix` gives 0 vulnerabilities. It moved only development packages (Babel, cross-spawn, semver, undici); the lock file's `devEngines` block, which npm dropped, was put back.
   - **The website:** astro goes to 7.5.2 and sharp to 0.35.6 (pins raised, minor versions), with the other fixes npm makes without a major change. 13 findings become 3 moderate ones, in one chain: astro → svgo → css-select → css-what. No fixed css-what exists, and npm's only remedy is astro two major versions back. svgo runs only at build time on the website's own SVG files, so the chain is accepted until upstream ships a fix.
   - **The release workflows:** `actions/upload-artifact` and `softprops/action-gh-release` are pinned to the commits their tags name today (v4.6.2, v2.6.2), like the other actions.

**Deferred (decision 14):** the desktop app has no Content Security Policy (`csp: null`). Setting one needs a check that every workspace still works in WebKitGTK, so it is its own gate.

**Not reachable from the cloud session:** GitHub's Dependabot alerts (the API answered 403). On 2026-12-18 GitHub reported 62 alerts on main. This review's audits stand in for them, and the alerts are to be re-read after the merge.

## 10. TypeScript 7.1.2 (TS7, inside this gate; decision 16)

TypeScript 7.1.2 was published on 2026-12-17. It is the stable 7.1 release that TS7 waited for (user, 2026-12-10).

**Checked before installing it**, because the user had heard of a worm (Shai-Hulud) aimed at npm and GitHub:
- **Publisher:** `microsoft1es`, the same account that published 7.0.2 and 7.1.1-rc.
- **Package:** the same layout as those releases, with no install scripts.
- **Download:** both tarballs match the hashes npm publishes for them.

npm's signature check could not run here: the session cannot reach Sigstore.

**Measured:**
- TypeScript 7.1.2 type-checks every project in the repository with no errors in 2.6 s, against 21.9 s for TypeScript 6.0.3 (`tsc -b --force`).
- `npm run build` takes 6 s with it, once the WebAssembly builds are cached.

**Why side by side:**
- typescript-eslint 8.76.0 still requires TypeScript below 6.1. It reads TypeScript 7 only as an optional extra, under the name `@typescript/native`.
- The website's `@astrojs/check` accepts only TypeScript 5 or 6.

So TypeScript 7.1.2 is installed as `@typescript/native` (`npm:typescript@7.1.2`, exact), and `typescript` stays at 6.0.3. The `build` script names TypeScript 7's compiler (`node node_modules/@typescript/native/bin/tsc -b`), because both packages offer a `tsc` command and npm picks one of them by link order.

**Our four users of TypeScript's API now use TypeScript 7's API** (`tools/typescript-native.mjs` shares one compiler process per run):
- **`tools/file-sizes-core.mjs`:** the code-line count behind the 1,300-line cap. Same count on all 949 TypeScript files in the repository. Removing its JSDoc rule changes 317 counts, so the comparison catches a difference.
- **`tools/result-intent-ratchet-core.mjs`:** identical reports on the repository and on a copy of `src` with 589 planted violations.
- **`tools/printer-migration-ratchet-core.mjs`:** this one uses the type checker. TypeScript 7 gives declarations as handles, keyed by file and node index; options come from `parseConfigFile`, since raw tsconfig strings crash the compiler's API process.
  - Identical reports on the repository and on a stressed copy (662 result paths), with every candidate's origin and resolved text equal: 83 resolved through a declaration.
  - With declaration lookup broken on purpose, 48 origins change.
- **`src/lib/new-equation/page-isolation.test.ts`:** TypeScript 7's module resolver (containing directory, not file). An `import type` is now `phaseModifier === TypeKeyword`.
  - The same 132 files are reached.
  - Two stressed runs, which point "core" at folders the page does reach, find the same files.

Names that changed in TypeScript 7's AST: `EndOfFileToken` is `EndOfFile`; `isTypeAssertionExpression` is `isTypeAssertion`; `isStringLiteralLike` is `isStringLiteralLikeNode`, with the same two kinds.

**Left as is:**
- typescript-eslint keeps TypeScript 6. It moves when its own TypeScript 7 support is stable.
- The website keeps TypeScript 6.0.3 until Astro's checker accepts TypeScript 7.

## 11. Security testing (2026-12-19, by Claude Fable 5.2 after the user switched models)

The user asked for intensive testing of the app and the repository before the pull request is pushed. Every test ran locally against our own build. Sections 1–10 were written by Claude Opus 5.5 and stand as they are; the handoff is recorded in the dossier (`handoff-2026-12-19.md`).

**Found and fixed:**

1. **The colour check of §9 could be made to hang.** Its pattern let adjacent digits split into components in many ways: a 400-digit value took it 7.4 s, and 800 digits more than two minutes, on the main thread, each time the document opened. The pattern now requires a separator between components and refuses anything over 64 characters. Values of 200,000 characters are refused at once, and the app's palettes and pasted colours still pass. The fault was in a commit that had not been pushed.
2. **One stored value could blank the whole app.** MathLive refuses a link with a `javascript:` address by throwing. The shared static renderer (`src/lib/display/math-static-markup-cache.ts`) did not catch that, and the app has no error boundary, so one such History entry unmounted everything, tab strip included, whenever History drew it as rendered mathematics. The renderer now shows the source as escaped text. No code ran in either state.
3. **`SECURITY.md` was out of date** (user): the old name, and a private-reporting link to a repository name no longer in use. It is rewritten, with the web app and its offline worker in scope.

**Tested and found sound:**

- **Stored data.** Everything in `localStorage` was poisoned six ways (HTML and hostile LaTeX appended to or replacing every string, prototype keys on every object, non-JSON), injected before the app's own scripts so the app could not overwrite it. Forged History entries that pass the schema were drawn in both display modes, and 120 elements were hovered and clicked. Nothing executed; no event-handler attribute, `javascript:` link or outside request appeared; no prototype was polluted.
- **HTML sinks.** Three exist: two take MathLive's markup, one parses the clipboard's HTML inertly and reads one size-capped attribute.
- **Regular expressions.** All 282 literals in `src` were scanned for a repeated group holding a repeat. The four hits are unambiguous, since each repeat needs a separator its body cannot match. One dynamic pattern (the Equation row's `where` detection) is quadratic, 2.1 s on 32,000 spaces, but runs only on what the user types into their own row.
- **The engine,** through the real Equation page, with 13 hostile inputs:
  - deep nesting and a 100,000-digit number are refused by resource limits;
  - an exponent tower and `(x+1)^100000` are stopped by the memory limit;
  - unbalanced and odd-Unicode input gets a clear error;
  - the page never froze (at most 1 s of lag), and a normal problem solved afterwards every time.

  `x^999999999 = 1` was still running at 60 s, in its worker, with Stop available: a limits question for the Equation track.
- **The repository:**
  - no secret or key file in 1,901 commits;
  - every npm package comes from the npm registry with a sha512 hash, and every crate from crates.io;
  - the Rust core has no outside dependency.
- **The desktop app:**
  - its capabilities are minimal;
  - record ids are hashed before they name files, and asset ids must be SHA-256;
  - the media server listens on 127.0.0.1 behind a random token;
  - an export's path comes only from the system's save dialog.

**Measured for the user's decision** (report-only, the whole app exercised):
- **Trusted Types** would report about 110 writes: MathLive and React writing HTML, the workers and the service worker being started, and zod's probe. Enforcing it needs a policy loaded before every other script.
- **A style policy without inline styles** is not feasible: React and MathLive set inline styles 493 times.

**Weaknesses noted, not yet changed:**
- no checkout sets `persist-credentials: false`, so the token stays on disk while `npm ci` runs install scripts;
- Dependabot watches only the GitHub Actions;
- npm's `min-release-age` is unset;
- the headers have no `Strict-Transport-Security`;
- the service worker does not verify the bytes it caches;
- the app has no error boundary;
- the desktop policy of decision 14 is still to come.

## 12. Hardening (2026-12-19, decision 17; by Claude Fable 5.2)

Three of §11's weaknesses are closed here. Trusted Types and the desktop policy have their own gate (decisions 14 and 18), and HSTS is left out for now (decision 19).

**The service worker verifies every file.**

- The build step writes a SHA-256 hash for each listed file into `sw.js` (`hashesOf` in `tools/service-worker-plan.mjs`). The build stops if a listed file has no hash.
- At install the worker hashes each response's bytes and compares before it stores anything. One mismatch fails the whole install: nothing is cached, and the version already running stays in place.
- **What this defends:** a half-finished deploy, a cache or proxy that returns another version's file, and a file altered on the way. A file is used offline only if it is byte-for-byte the one this `sw.js` was built with.
- **What it cannot defend:** an attacker who can replace `sw.js` itself, since the hashes live there. That is the server's and TLS's job.
- **Checked:**
  - `tools/service-worker-plan.test.mjs`: the hash list, and the build stopping on a missing hash;
  - `e2e/offline-app.spec.ts`: one byte appended to `manifest.webmanifest` leaves no worker and no cache, and the restored file installs;
  - **mutation:** with the `verify` call removed from the built `sw.js`, that test fails.

**A crash screen replaces the blank page.**

- `AppCrashBoundary` (`src/app/shell/AppCrashBoundary.tsx`) sits above every provider in `src/main.tsx`. When rendering throws, it shows "Something went wrong", says the saved work is still on the device, and offers Reload, Try again and the error's message.
- It uses the English strings directly, because it must work when the language provider is what failed.
- **Checked:** three UI tests; in the browser, on desktop and phone sizes, with a renderer made to throw (the Reload button is 84 × 44 px and reloads).

**CI and supply-chain locks.**

- **No checkout keeps the workflow's token:** `persist-credentials: false` on all 8 checkout steps. No later step uses git credentials.
- **npm refuses versions younger than 7 days** (`min-release-age=7` in `.npmrc` and `website/.npmrc`). Most hijacked releases are found and pulled within days, so the wait keeps them out.
  - **The one exception:** `typescript` and `@typescript/*`, for TypeScript 7.1.2 (published 2026-12-17, its publisher and hashes checked by hand, §10).
  - **Checked:** in an empty project the rule refuses `typescript@7.1.2` ("No matching version found ... with a date before 12/12/2026") and accepts it with the exclusion; `npm ci` and `npm install` accept both committed lock files.
- **Dependabot watches npm** (the app and the website) **and cargo** (`crates` and `src-tauri`) as well as the actions, weekly, each proposing a version only once it is 7 days old. Security updates are not delayed. Minor and patch updates arrive as one grouped pull request per ecosystem. TypeScript 6's major and minor updates are ignored while typescript-eslint needs it below 6.1.
- **A weekly audit** (`dependency-audit` in the weekly workflow): `npm audit --audit-level=high` for the app and the website, and `cargo audit` for both Rust lock files. It is weekly and not per pull request, so a new advisory does not block unrelated work.
  - **Today:** the app has 0 findings; the website has 4 moderate ones (build time only, accepted in §9, now counted as 4); both Rust locks have 0 vulnerabilities (two unmaintained-crate warnings in the desktop lock).
- **These locks are held by `test:ci-gate-alignment`:** it fails if a checkout drops `persist-credentials: false`, if Dependabot loses npm, cargo or the 7-day wait, if either `.npmrc` loses the rule or widens its exceptions, or if an audit command is removed (one new test, 8 removals each refused).

**Not checkable from here:** `npm audit signatures` (its key server is blocked in this environment) and the live site's headers.

## 13. Phone fixes and the phone keyboard (2026-12-19, decisions 20–25; by Claude Fable 5.2)

The austere review found the phone experience usable but not good. These are the fixes the user chose. Notebook keeps its own pass.

**Layout (decision 20).**

- **A, the Equation row:** the field takes the row's full width, with its number, kind key and remove button on a line above. The field's share of a 375 px screen went from about 42% to 82% (309 px).
- **B, Graphing:** an empty graph opens with its expression list showing, ready to type. With the list closed, the empty graph's prompt is a button that opens it.
- **D, the header:** on phones the Equation and Integration pages drop their own title, subtitle and "New tab" button. The tab names the page and the strip's + opens a tab. The first field moved from about 230 px down to 117 px.
- **E, Integration:** the Instrument look of the Equation page (panels, the maths on LCD fields, recessed controls, Integrate as the one bright control), at every width. On a phone the answer is brought into view once per run. Its wording is unchanged; proposals go to the user first.
- **F, the tabs:** a tab that is not open keeps its whole name (the strip scrolls), the open tab is as wide as its name needs, and the app's Menu button has three lines, so it is not mistaken for the open tab's "…" beside it (at every width).
- **G, small things:** every control is 40 px or more in both directions on touch screens, no label is under 12 px on phones (outside Notebook), and an axis number at the graph's left or right edge is drawn inside it. The Equation hint on touch screens is now "Tap the keyboard icon in a row for the maths keys" (it named `/param`, which a phone has no key for).

**The keyboard (decisions 21–25).** On a phone it is MathLive's on-screen keyboard with our own pages, the only way to type maths there (§6).

- **It fills the width:** 8 keys across at 375 px are 43 × 44 px each (41 px at 360), and the letters page has 10 across.
- **`123`** holds a whole equation, with no page switch for `x² − 5x + 6 = 0`:

  ```
  x  y  (  )  =  <  >  ⌫
  7  8  9  ÷  a/b xⁿ x² √
  4  5  6  ×  π  e  |x| ,
  1  2  3  −  ←  →  [ Enter ]
  0  .  Ans +  [ space ] ∞  abc
  ```

- **`f(x)`** holds the functions and operators of the workspace the field is in, in place of seven small tabs. On Equation:

  ```
  sin  cos  tan  log₁₀ logₐ ln   d/dx d/dx|
  ∫    ∫ab  lim  ∑    ∏    !    nCr  nPr
  ≠    ≤    ≥    ⁿ√   xₙ   x³   ( )ⁿ x⁻¹
  [ ]  { }  ∧    ∨    ¬    ∀    ∃
  123  ←    →    ⌫    [ Enter ]
  ```

  It is built from the field's own pages, so each workspace keeps its keys (Equation's log₁₀ and logic symbols). Integration and Graphing bring no pages of their own and get a shared set.
- **`abc`** has every letter, Shift for capitals, and a space key. A keyword and a space starts a declaration row, as from a real keyboard.
- **`αβγ`** is the field's Greek page.
- **A long press** (hold, slide, lift; MathLive's variants panel) reaches what a key hides:
  - x → a b c n t; y → z; = → ≠; < → ≤; > → ≥; √ → ⁿ√;
  - sin → sin⁻¹, sinh, csc; cos → cos⁻¹, cosh, sec; tan → tan⁻¹, tanh, cot; ln → eˣ;
  - × → ·; e → i; π → °;
  - on Graphing, a ⌊x⌋ key → ⌈x⌉, min, max, sgn.
- **A workspace gets only the names it reads**, each tested on the real page (2026-12-19):

  | Workspace | Added | Left off, and why |
  |---|---|---|
  | Equation | inverse, hyperbolic and reciprocal trig; eˣ; ·; i; ° (each solved and verified) | ±, ≈, ≡, ⇒, ⇔, ∈, ∉, ∪, ∩, ⊂, ⊆, ∅, a prime, floor, ceil, min, max, gcd, lcm, sgn: the page answers "not supported by the solver yet" or "not solved yet" |
  | Graphing | the same trig families; eˣ; ·; floor, ceil, min, max, sgn (each drawn) | gcd, lcm, ±, °, i: "not supported by the current real-function plotter" |
  | Integration | none | it integrates rational and exponential expressions only |

  ≈ was in the first design of decision 21 behind `=`; Equation does not solve it, so it is left off.
- **A key that hides more** shows its first hidden symbol in its corner. The first time the keyboard opens, a line above the keys says "Hold a key with a corner symbol for more"; it goes for good after the first long press.
- **Enter** on the keyboard submits (Solve, Integrate) and closes the keyboard, so the answer is in view.
- **A phone on its side** gets shorter keys (36 px).

**How it is built.** Only what MathLive documents: the `layouts` setting (layers with ids, keycap labels, variants, widths, shortcuts, the `switchKeyboardLayer` command), the public `--keycap-*` variables, the `beforeinput` event of type `insertLineBreak`, and `geometrychange`, `visible` and `boundingRect`. A layer `container` is not used, because MathLive makes the keyboard's background transparent for one. The desktop keyboard is unchanged. AGENTS.md names the exception.

**Checked.**

- **Unit:** `phone-layout.test.ts` (6): the pages' rows, the hidden keys per workspace, no row wider than the screen for any mode's pages, nothing on `f(x)` that `123` has.
- **UI:** Enter on phones and not on the desktop, one submit for a real Enter key, the phone pages on focus (4); the tip (3); the answer reveal (4).
- **End to end** (`e2e/phone-keyboard.spec.ts`, 4): a whole equation typed, solved and verified from the first page; hold-and-slide to ≠ and to sin⁻¹, and the tip gone after a reload; `param` and a space into a declaration row; an empty graph ready to type and Integration's answer in view.
- **Measured at 375 and 360 px** on every page but Notebook: no control under 40 px, no label under 12 px, nothing past the screen's edge.
- **Mutations:** seven deliberate breaks, each failing its test (Enter not limited to phones, a double submit, the keyboard left open, a reveal every time, the tip learning from any key, extras ignored, the first page repeated on `f(x)`).
- **Not checkable here:** a real phone, and iPhone Safari (its emulation is blocked in this environment). The user's check on a real phone is the acceptance.

## 14. PHONE-KEYBOARD-FIX (2026-12-19, decisions 26–28; by Claude Fable 5.2)

Found by the user on an iPhone 15 Pro in Chrome, on the merged build (`d3796724`):

- touching a field showed no keyboard;
- in Equation the keyboard icon of the first rows never opened the keyboard;
- after Add row the new row's icon did open it, but the keyboard was "unresponsive".

### What was found

- **Touching a field showing nothing was the rule we shipped** (decision 9, policy `manual`). The user now wants the opposite (decision 26).
- **MathLive ignores touches on an unfocused field's icon.** On a touch screen its style sheet gives the whole field `pointer-events: none` until the browser's focus is inside it (`mathlive.mjs`, `:host(:not(:focus)) .ML__container` under `(hover: none) and (pointer: coarse)`). The first tap on an icon therefore only focuses the field.
- **MathLive focuses a touched field from a timer**, 60 ms after the touch begins (`onFocus`). iOS ignores a `focus()` call that is not made inside a touch, click or key event. The field then never has the browser's focus, so its icon never answers. Chrome on an iPhone uses Apple's WebKit, so it behaves as Safari does.
- **Add row worked** because `MathEditor` already focuses at once when code calls `focus()` (`takeFocusAtOnce`, W0A-8), and that call runs inside the tap's click event.
- **Reproduced** in Chromium by making `focus()` do nothing outside a user event: the same three results as on the iPhone (no keyboard from the field, none from the first rows' icons, one from a new row's icon). Without that change, Chromium's phone emulation passes every one of these steps, which is why the earlier tests did not see it. The earlier tests also opened the keyboard by script, never by a tap.
- **Not reproduced:** the "unresponsive" keyboard after a new row's icon. MathLive's keys reach only the field it counts as focused, so a field that loses focus after a tap leaves the keyboard open and dead. The fix covers that case, but only the iPhone can confirm it.
- **Graphing and Notebook hide the keyboard icon**, so on a phone their fields had no way to open the keyboard at all.
- **A field low on the screen stayed behind the opened keyboard.** MathLive scrolls the whole document only when its own icon opens the keyboard.
- **Setting the keyboard's pages rebuilds the keyboard**, and we set them on every focus.
- Ruled out by test: the web security headers, slow taps, and WebKit's handling of `:focus` on a shadow host (WebKitGTK 2.52.6 matches it).

### The rules (`src/lib/virtual-keyboard/phone-keyboard-open.ts`, phones only)

The rules rest on what the user touched, not on which element the browser says is focused.

- **Opening:** the end of a tap on a field opens the keyboard. A touch that becomes a scroll does not.
- **The icon** keeps MathLive's own answer: it opens a closed keyboard and closes an open one. A tap on the icon of an unfocused field lands on the field, so it opens the keyboard too.
- **Focus:** the tap itself gives the field the browser's focus, inside the touch event where iOS allows it.
- **Keys:** they type into the field touched last. If MathLive no longer counts it as focused when a key is pressed, or it loses focus right after a tap on it or on the keyboard, it gets the focus back, once per touch.
- **The browser's own focus change** on the mouse event that follows a tap is prevented on fields and on the keyboard.
- **Closing:** a tap elsewhere closes the keyboard 350 ms later, unless a field takes the focus in that time (Add row). Enter and the icon close it as before.
- **In view:** the touched field is scrolled above the keys. A page area that cannot scroll far enough gets room below it while the keyboard is open.
- **Pages:** they are set only when they differ from the ones the keyboard has.

Only documented MathLive API is used: `show`, `hide`, `visible`, `boundingRect` and `virtual-keyboard-toggle` on the keyboard, and a field's `focus`, `hasFocus` and focus events. MathLive's policy stays `manual`. Tablets and the desktop are unchanged.

### A sweep only scrolls (decision 29; `src/lib/virtual-keyboard/phone-field-swipe.ts`)

The user confirmed on the iPhone that decisions 26–27 work, and reported one more thing: sweeping a long input highlighted it while it scrolled.

- **Cause:** MathLive extends a selection on every finger movement it hears, and it hears the first ones before the browser's own scrolling takes the touch over. Reproduced in Chromium's phone emulation: a sweep left three characters selected.
- **The rule:** the movements of a touch are stopped on their way down to MathLive's content until the finger has rested 0.7 s (decision 31; 0.45 s at first). A sweep that became a scroll puts the caret or selection back where it was, because MathLive moves the caret to the finger as the touch begins.
- **After a long press** the movements pass, so MathLive selects under the finger, and the page is kept from scrolling.
- **Holding the page still needed one more step.** MathLive redraws its content as a touch begins, which takes the element under the finger out of the page. A touch keeps reporting to the element it began on, so the rest of that touch is heard only by listening on that element.
- **An unfocused field did not scroll under a sweep at all.** MathLive turns touches away from an unfocused field's inside, so the browser had nothing to scroll. On phones the documented `container` part now takes touches (`src/styles/app/phone.css`). The keyboard icon of an unfocused field then answers the first tap by MathLive's own handler.
- **Checks:** 8 UI tests, 1 end-to-end test with real touch drags (sweep, sweep back, long press then drag), 11 mutations, each failing a test. The end-to-end test passes under the iOS focus rule as well.
- **Known:** a sweep on a field other than the one being typed in still makes that field the one the keys type into (MathLive focuses a field as a touch begins).
- **Not checkable here:** a real iPhone.

### The edit bar (decision 30; `src/lib/virtual-keyboard/phone-edit-bar.ts`)

The user confirmed the sweep rule on the iPhone, and asked for Cut, Copy and Paste to show when something is selected.

- **When:** the moment a long press is recognised, while the finger is still down (decision 31); it then follows what the drag selects, and is set again 60 ms after the finger lifts, once the keyboard has opened and the page has settled. A tap or a sweep does not bring it up.
- **What it offers:** Cut, Copy, Paste and Select all for a selection; Paste and Select all with nothing selected; Paste alone in an empty field. A field that cannot be changed gets Copy and Select all only.
- **Where:** just above the field, centred on where the finger lifted and kept on screen; below the field when the field is at the top of the screen. It follows the page when the page scrolls.
- **It goes away** after an action, on a touch anywhere else, and when the screen turns. After Select all it stays, now offering what a selection offers.
- **Each button** gives the field the focus inside the tap, then runs MathLive's documented command (`cutToClipboard`, `copyToClipboard`, `selectAll`).
- **Paste reads the clipboard itself.** MathLive's `pasteFromClipboard` inserts clipboard text as it is wherever the browser has no scripted paste, so a formula MathLive copied arrived wrapped in its own `$$ … $$` marks. The bar's Paste reads through the app's clipboard library (`readMathClipboard`; the clipboard audit allows no other way), takes such marks off plain text (`pasted-math-text.ts`) and inserts it the way `MathEditor` reads any pasted text. The app's own rich copy is inserted as it is.
- **The bar counts as part of the keyboard** for the opening rules, so a tap on it neither closes the keyboard nor takes the field's focus.
- **On an iPhone** the system asks before a page reads the clipboard (its own small Paste button), which cannot be skipped.

A fault the bar's own commit brought, reported from the iPhone (decision 31): **a sweep that began after a pause selected instead of scrolling.** The long press was 0.45 s, shorter than an ordinary pause before a sweep, and nothing showed that selecting had begun. Before that commit a pause did not hold the page still reliably, so such a sweep still scrolled; once the hold worked, it selected. Reproduced in emulation (a rest of half a second, then a sweep). The rest is now 0.7 s, and the bar comes up when it is reached.

Two faults found while building it, both in what was pushed before:

- **The keyboard's own edit icons were missing** (undo, redo, cut, copy, paste, top right) whenever our rule opened the keyboard more than 60 ms after the touch began. MathLive fills them when its own icon opens the keyboard or the field changes. The opening rule now tells the keyboard what the field holds, through the documented `updateToolbar`.
- **A long press as the very first touch on a field scrolled instead of selecting.** That touch also focuses the field, and MathLive then redraws at once, before the touch's own events, so the element under the finger was gone before it could be listened to. It is now taken from the pointer event that begins the touch, which runs before MathLive's handling.

Checks: 8 UI tests of the bar, 3 unit tests of the pasted text, 1 end-to-end test (select, copy, paste into another row, select all, cut), and the sweep test now starts with a long press as the first touch. 15 mutations, each failing a test. Not checkable here: the iPhone's clipboard prompt.

### The temporary log (decision 28)

`src/lib/virtual-keyboard/phone-keyboard-debug.ts`, shown only when the address holds `kbd-debug`. It lists touches, focus changes, keyboard changes and the rules' own decisions, with the browser's focus and MathLive's focus side by side. It was deleted on 2026-12-19, with its call in `MathEditor.tsx` and the trace hook, once the user had confirmed every fix on the iPhone ("og great, done. lets close this and push it"). Nothing of it remains in the code.

### Checks

- 12 UI tests of the rules, 2 new `MathEditor` tests, and 3 new end-to-end tests with real taps. One of them runs under the iOS focus rule.
- The 4 earlier keyboard end-to-end tests now open the keyboard by touching the field.
- 12 mutations, each failing a test.
- By eye at 393 × 760: Equation, Integration and Graphing open on a touch and close on Solve, Integrate or a tap elsewhere.
- **Not checkable here:** a real iPhone. The user tests the branch's preview.
- **Found on the way:** `e2e/new-equation.spec.ts` still expected a declaration's key beside its field at phone width, which decision 20 (A) changed; CI does not run that file. Corrected. `npm run test:bundle-size` fails on main too (eager JavaScript 2385 kB against a 2148 kB limit); CI does not run it either. Not changed here.

## 15. DEPS-TIDY (2026-12-19, decisions 32–34; by Claude Fable 5.2)

### What happened

OFFLINE1 (§12) switched Dependabot on for npm and cargo. Its first run opened ten pull requests at once (122 to 131). The user merged one (125, three Rust patch updates). Of the other nine:

- **Two were wrong for this repository:** `@types/node` 24 to 26 (the app runs on Node 24), and a "minor and patch" group that moved `@cortex-js/compute-engine` from 0.54 to 0.217, which does not build.
- **Three did not compile or pass the gate as they stood:** `quick-xml` 0.42 and `sha2` 0.11 changed their APIs; `setup-node` 7.2 needed the gate's reviewed pin moved with it.
- **Every npm one failed one check for the same reason:** the gate asked for a `devEngines` block in the lock file's root, and npm drops that block whenever it rewrites `package-lock.json`. The repository's own npm 11.19 does this too (measured: `npm install` on an unchanged tree removes the 7 lines), so no npm update from Dependabot could ever pass.

### The Node rule is read from `package.json` (decision 33)

- **The attack the rule stops:** none in the lock file. npm enforces `devEngines` from `package.json`; the lock's copy is a mirror that no npm version writes back.
- **What it blocked:** every automated npm update, a legitimate use.
- **The change:** `tools/ci-gate-alignment-core.mjs` checks `engines` and the fail-closed `devEngines` in `package.json` only. A new gate test accepts a lock without the block and still rejects a `package.json` whose rule is removed or softened to a warning. The lock file now is exactly what npm writes.

### Dependabot's settings (`.github/dependabot.yml`)

- **At most three open version updates** each for npm and cargo.
- **The npm group** takes minor and patch updates, except packages that come alone: the 0.x ones (`three`, `@types/three`, `katex`, `esbuild`, `sharp`, `@astrojs/check`, `eslint-plugin-react-refresh`), whose "minor" updates can break, and `@playwright/test`, whose version must match its browser.
- **Not proposed at all:** MathLive (frozen, AGENTS.md); compute-engine minor and major updates (raised by hand); `@types/node` major updates (they follow the Node version); jsdom major updates (see below); TypeScript as before (§10).
- The 7-day wait and the watched directories are unchanged, and the gate still holds them.

### The updates redone in this pull request

- **Actions** (Dependabot's 122, 123, 124): `setup-node` 7.2.0 with the gate's pin, `upload-artifact` 7.0.2, `action-gh-release` 3.0.5, each at the commit Dependabot resolved for the tag. The two major updates move to the Node 24 runtime and change none of the inputs used here. **Not run:** the release and weekly workflows.
- **npm inside the existing ranges** (from Dependabot's 128): React 19.3.1, Vite 8.4.2, ESLint 10.17.0, typescript-eslint 8.75.0, `docx` 9.16.2, `jszip` 3.10.2, `lucide-react` 1.91.0, `@types/node` 24.19.5 and patch updates. `package.json` is unchanged. One code change: `docx` 9.16 types a table cell's children as `Paragraph | Table`, so Notebook's Word export names its rendered blocks that way (`DocxBlock`); nothing changes at run time.
- **`@testing-library/jest-dom` 8.0.0** (Dependabot's 130), test-only.
- **`quick-xml` 0.42.0 and `sha2` 0.11.3** (Dependabot's 126, 127), both used only in Notebook's asset storage (`src-tauri/src/notebook_storage/assets.rs`): the SHA-256 names of stored files and the SVG safety check.
  - **Tests first, on the old crates:** `assets_tests.rs` pins the hash format with known SHA-256 values and the SVG check's verdict for about 35 cases. They passed before the update and pass unchanged after it.
  - **The port:** `hex_lower()` writes the hash as before (the new array type has no hex formatting); names and text are read as the UTF-8 text the new reader hands over; attribute values go through `normalized_value()`, which is what the removed call already did.

### Not taken, and why

- **jsdom 31** (Dependabot's 129): Notebook's "persists page setup, running matter, explicit breaks, and per-tab view mode" test fails on it every time ("Page 1 of 2" is never found). It needs its own look in Notebook's page-layout tests.
- **`@types/node` 26** (131): it follows Node 26 (decision 34).
- **compute-engine 0.217, Playwright 1.66 and the exactly pinned packages** (Tiptap, three, the website's): each is its own decision; Dependabot now proposes the allowed ones singly.

### Checks

- Gate: 18 gate tests (1 new); `test:workspace-freshness` 5.
- npm: build, `tsc -b`, lint with 0 errors, 49 unit tests around the Word export, offline code and clipboard, 243 UI tests of the components, the shell, the Equation page and the phone keyboard.
- Rust: 83 desktop tests (79 before, 4 new), `cargo fmt` clean; six mutations of the ported code each fail a test.
- **Run by mistake, and what it showed:** `npm run test:gate` is not only the static gates; it goes on to the whole unit suite, the whole UI suite and every end-to-end file, which the user had said not to run locally without approval. It was cut off by a time limit during the end-to-end files. Before that: 1456 unit tests and 349 UI tests passed on the updated packages. Of the 92 end-to-end tests it reached (of 220), three Graphing ones failed: `graphing-gpu-complex.spec.ts:21`, `graphing-minimum-visible.spec.ts:74` (expects the selection colour as `rgba(85, 152, 255, .38)`; the build writes `#5598ff61`) and `graphing-ptx2.spec.ts:76` (no dots drawn). All three fail the same way on main's packages in this container, and CI runs none of those files, so they are not from this work. They are left as found.
- **Not run here:** the release and weekly workflows; the desktop clipboard test, which needs a display and is not in CI's set; the end-to-end files after the cut-off.

## 16. NODE26 (2026-12-19, decisions 34–36; by Claude Fable 5.2)

### Why

Node builds and tests the app; users never run it. The repository was pinned to Node 24 in August 2026, when that was the newest long-term-support line. Node 26 became one on 2026-10-28 and is supported a year longer (to April 2029; Node 24 to April 2028).

### The change

- **The rule:** `package.json`'s `engines` and fail-closed `devEngines` say `26.x`; the CI gate's policy constant and its tests follow. CI reads the version from `package.json`, so no workflow changes.
- **The types:** `@types/node` 26.6.12. Dependabot still does not propose its major updates; they move by hand with the rule.
- **README** names Node 26.

### A session's Node (decision 35; `tools/install-node.mjs`, `tools/node-toolchain.json`)

npm refuses any Node but 26, and the cloud containers agents work in ship Node 22 and 24. So:

- `export PATH="$(node tools/install-node.mjs):$PATH"`, once per session. It runs on whatever Node the machine has.
- It downloads the exact version in `tools/node-toolchain.json` from nodejs.org and **checks the archive against the SHA-256 pinned in that file before unpacking anything**. The attack this stops: a tampered or swapped download. A hash fetched from the same server would not stop it; a hash in the repository does.
- It unpacks beside the final place and moves the result in whole, under `~/.cache/rezanova-node`, outside the repository. A second run downloads nothing.
- **Pinned now:** Node 26.15.0 (released 2026-12-07, so older than the 7 days the repository asks of npm packages), for `linux-x64` and `linux-arm64`. Other machines are told to install Node themselves.
- **Held by the gate:** `test:ci-gate-alignment` fails if the pinned version leaves the Node rule or loses a hash, and it now runs the script's own tests.

### Checks

- **The script:** 9 tests, written first; six mutations each fail one (hash never checked, hash compared loosely, missing `bin/node` accepted, always downloading again, any machine accepted, uppercase hash accepted). Run for real on the container's Node 22 and Node 24: about 3 seconds, and the second run reuses the first.
- **The gate:** 28 tests in `test:ci-gate-alignment` (19 gate tests, 1 new; 9 of the script).
- **On Node 26.15.0:** build, `tsc -b`, lint with 0 errors; 14 named static gates; 72 focused unit tests, 243 focused UI tests, 83 desktop Rust tests; 12 end-to-end tests (phone keyboard and offline app); the website's check, build and 5 tests.
- **Not run here:** the full unit, UI and end-to-end suites (CI runs its set).

### The hosting build (found on the pull request)

- **What happened:** Cloudflare's preview build failed in 3 seconds. Its log (from the user, 2026-12-19): "Detected the following tools from environment: npm@10.9.2, nodejs@24.22.1", then `npm error EBADDEVENGINES ... "26.x" does not match "v24.22.1"`. The project's build variables hold no `NODE_VERSION`, so the build image chose its own Node, and the rule refused it, as intended.
- **The fix:** `.node-version` at the repository's root names 26.15.0. It travels with the branch, so main keeps building on Node 24 until this merges and nothing has to be timed against the dashboard. `test:ci-gate-alignment` holds it equal to `tools/node-toolchain.json` (one new gate test).
- **Not checkable here:** that Cloudflare reads the file; the next preview build on the pull request shows it.
