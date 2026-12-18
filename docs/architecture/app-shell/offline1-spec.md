# OFFLINE1 — The Web App Works Offline and Installs Like an App

Date: 2026-12-18. Status: **in progress** (an app-shell gate taken before W3; user decision 2026-12-18).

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

**The rules** apply on a coarse primary pointer at the existing narrow breakpoint (`max-width: 640px`, as in `new-equation.css`). They use MathLive's public API and its documented `::part`s only:
- the keyboard policy is `manual` on phones;
- `::part(menu-toggle)` is hidden;
- `::part(virtual-keyboard-toggle)` is 36 px;
- `::part(content)` scrolls sideways;
- `::part(container)` allows panning.

**Not run:** WebKit iPhone emulation, because Playwright's WebKit is not installed in the cloud session. The user checks on a real phone.

**Left for the native editor:** the keyboard's layout, which is "too limited", goes in `docs/architecture/input/editor-pain-log.md` for E0.

## 7. Checks

- **Unit and UI tests:** the file-list generator, the install and update states, the Menu entry, the notice and the Settings row.
- **Playwright on the built app:**
  - open it offline after one visit, solving x² = 4 and opening every workspace;
  - the update notice;
  - the phone rules in emulation.
- **The size of the cache** is recorded.
- **The repository's ordinary checks** (`test:affected`, bundle size, the startup closure, lint, `tsc -b`, file sizes, memory protocol, `cargo check` of `src-tauri`).
