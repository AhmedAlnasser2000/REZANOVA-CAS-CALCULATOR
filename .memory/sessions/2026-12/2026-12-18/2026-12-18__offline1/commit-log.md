# OFFLINE1 commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Commits (branch `claude/offline1`, from `main` at `81b9a271`)

1. 1/n: the specification (`docs/architecture/app-shell/offline1-spec.md`, decisions 1–9), the roadmap's "Next" (OFFLINE1 before W3), AGENTS.md (the MathLive freeze's phone exception, the web icons as platform icons from the R), the phone probe (`phone-probe.md`).
2. 2/n: the R logo as every app icon. `tools/app-icons.mjs` renders the six web icons (`public/icons/`, `--check` compares a fresh render) from `website/source-assets/logo-transparent.png`; filled icons sit on `#10191a`. `public/manifest.webmanifest`; `index.html` links the icons, manifest and theme colour (`public/vite.svg` removed); `src-tauri/icons` regenerated with `tauri icon` (same file set as before); `test:app-identity` checks the manifest.
3. 3/n: the service worker. `tools/service-worker-plan.mjs` (pure: the file plan, the version hash, the SIMD probe, the template fill), `tools/service-worker.template.js`, `tools/build-service-worker.mjs` (runs after `vite build` in `npm run build`, so Cloudflare, CI and release builds all get it), `test:offline-app` in `test:gate`, CI and release (gate alignment updated). First real build: version `ec476a743c969039`, 134 common files plus one engine build, 17.4 MB cached per browser (SIMD) or 17.5 MB (plain); rebuilding the same tree gave the same version. Not in this commit: `test:bundle-size` fails on the committed tree before this gate (eager JS 2377.60 kB over the 2148.44 kB budget; this gate's page side adds 5.39 kB); the check is not in CI.
4. 4/n: the page side. `src/lib/pwa/offline-app.ts` (registration after load with `updateViaCache: 'none'`; install state from `beforeinstallprompt`, standalone and Safari; `navigator.storage.persist()` only when installed; the update notice's state, and a reload only after Reload is clicked), `useOfflineApp`; started from `src/main.tsx` in production builds only, and never inside Tauri. Menu → Install as app (`WorkspaceTabs.tsx`, the browser's prompt or `InstallStepsDialog` with Safari's steps); the update notice (`OfflineUpdateNotice`, under the tab strip); Settings → General → Offline (`OfflineStatusPanel`: ready offline, the cached version, whether data is protected; the desktop app always offline). Strings in the English catalog; styles in `src/styles/app/offline.css` (theme tokens only). Tests: 14 unit (`offline-app.test.ts`), 8 UI (`OfflineApp.ui.test.tsx`), with a shared fake browser (`offline-app.test-support.ts`); `test:affected` 26 files, 197 tests passed. On the production preview: the worker controlled the page after 2.3 s, cache 136 entries, 17.4 MB.
