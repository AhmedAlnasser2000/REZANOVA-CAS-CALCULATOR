# SPONSOR1: support REZANOVA on Patreon, from GitHub, the README and the app

**Status (2026-12-20):** built on `claude/sponsor1`. It merges only after the owner publishes the Patreon page
(patreon.com/REZANOVACAS); the pull request is opened on the owner's word, and only the owner merges. Dossier:
`.memory/sessions/2026-12/2026-12-20/2026-12-20__sponsor1/`.

## 1. Decisions (owner, 2026-12-20)

1. **Where people can support REZANOVA:** the Sponsor button on the repository page (`.github/FUNDING.yml`), the
   README and inside the app. Not the website.
2. **Platforms:** Patreon now; GitHub Sponsors once GitHub approves the owner's profile. Until then its `github:` line
   in `FUNDING.yml` stays a comment. The owner briefly set Patreon aside for its tax setup, then withdrew that: "setup
   both now".
3. **The Patreon page:** an earlier, unpublished page repurposed, named REZANOVA CAS, at patreon.com/REZANOVACAS. One
   tier, Supporter. Its perks are a name in the supporters list, development updates and early previews, and a vote in
   polls on what comes next, whenever one is open. Its texts are in English and Arabic, and a message for free members
   asks for support without promising anything. Its cover is the parabola family y = x² + ax + 1 with the tagline
   "Every answer, checked before it is shown." These are set on Patreon by the owner, not in the repository.
4. **In the app:** a "Support REZANOVA" item in the Menu, next to "Install as app".
5. **On the desktop:** the page opens in the system browser through Tauri's official opener plugin, allowed to open
   only the Patreon page and the GitHub Sponsors page. The owner kept the plugin after hearing it adds 35 Rust crates
   on Linux (mostly a system-bus library for its "show in folder" feature, never called here); not chosen: a
   30-line command of our own with no new crates.
6. **The README:** a Patreon badge among the existing badges, and a Support REZANOVA section before Authorship with a
   supporters list that starts empty.

## 2. What it does

- **Web:** `openSupportPage()` (`src/lib/support/support-link.ts`) opens `https://www.patreon.com/REZANOVACAS` with
  `window.open(url, '_blank', 'noopener,noreferrer')`. The new tab gets no handle on the app and no referrer. Nothing
  loads from Patreon until the item is chosen, so the content security policy is unchanged.
- **Desktop:** the same function loads `@tauri-apps/plugin-opener` on demand and calls `openUrl`. If the desktop app
  refuses or fails, the Menu has already closed and nothing else happens.
- **The Menu:** the item closes the Menu, then opens the page. It is a `menuitem` like its neighbours, so the
  keyboard rules (arrows, Enter, Escape) apply.
- **Guide:** "Choose a workspace" (`welcome/tabs`) names the item, and the GUIDE7 control census lists it.

## 3. Security

The desktop permission is `opener:allow-open-url`, scoped to exactly two addresses:
`https://www.patreon.com/REZANOVACAS` and `https://github.com/sponsors/AhmedAlnasser2000`. The plugin's default set,
which allows any `http`, `https`, `mailto` or `tel` address and revealing files, is not granted, and neither are its
path commands. Its scope check also refuses a chosen program (`openWith`).

**The attack it stops:** a script injected into the desktop app using the opener to launch arbitrary addresses, files
or protocol handlers. `src/lib/support/support-link.test.ts` fails if the capability gains any other opener entry or
address.

## 4. Dependencies

- npm: `@tauri-apps/plugin-opener` 2.7.3 (locked), loaded only in the desktop app. It lands in the existing
  desktop-only `vendor-tauri` chunk.
- Rust: `tauri-plugin-opener` 2.7.3, adding 35 crates to `src-tauri/Cargo.lock`: the `zbus` system-bus stack and the
  `open` crate with their async helpers. The npm and Rust versions were both published on 2026-11-10.

## 5. Checks

- `support-link.test.ts`: the address, both hosts, a quiet failure, and the permission pinned to two addresses.
- `WorkspaceTabs.ui.test.tsx`: the item opens the page in a separate tab and closes the Menu.
- The Guide's control census (`e2e/guide7-census.spec.ts`) and source scan; `e2e/security-policy.spec.ts` and
  `e2e/offline-app.spec.ts`; `cargo check` of the desktop app; the clipboard capability audit.

## 6. Left to the owner

- Publish the Patreon page (upload the cover, finish the tier, then publish). Then merge this branch.
- Turn on Settings → General → Features → Sponsorships for the repository, or the Sponsor button stays hidden.
- Apply to GitHub Sponsors. Once approved, uncomment the `github:` line, and add the GitHub Sponsors link to the
  README and, if wanted, the Menu.
