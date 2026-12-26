# RELEASE4: optional updates in the desktop app

Date: 2026-12-26. Status: **approved by the owner on 2026-12-26, with the answers in section 8. The owner gave the go the same day, with the README note's removal; being built on `claude/release4`.** The owner's steps are in [update-signing.md](../../release/update-signing.md).

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live

## 1. Why

The owner (2026-12-26): people must not need to go back to GitHub for every new version, and an update is optional, never mandatory.

| App | Today |
|---|---|
| Web app, also when installed | Updates already: "A new version of REZANOVA is ready." with Reload |
| Desktop app (Linux) | No update check at all |

**Not in this step:** Windows and macOS packages, updates without a click, a beta channel, going back to an older version.

## 2. What people see

A bar in the style of the web app's update notice, never a window that blocks work:

    REZANOVA 0.5.0 is available. You have 0.4.0.   [Update] [What's new] [Skip this version] [Later]

| Button | What it does |
|---|---|
| Update | AppImage: downloads and installs, with progress and Cancel. deb and rpm: opens the download page |
| What's new | Opens the releases page on GitHub |
| Skip this version | Never mentions this version again; the next one is shown |
| Later | Hides the bar until the next start |

- **After an install:** "REZANOVA 0.5.0 is installed. It opens at the next start." with **Restart now** and **Later**. Tabs and typed text are saved before the restart, and when the window is closed: the window waits for the page, at most three seconds.
- **When something fails:** one sentence with the reason and a button to the download page. The installed version keeps working.
- **No internet at start:** nothing is shown.

**Settings → General → Updates** (desktop app only): **Check for updates now** with its result, and the switch **Check for updates when REZANOVA starts**. Under the switch: "A check asks rezanova-cas.com for the newest version number. The server sees your internet address, as with any website. No formulas, files or personal data are sent."

"Check for updates now" also shows a version that was skipped.

## 3. The three Linux packages

| Package | Update |
|---|---|
| AppImage | Replaces its own file. No password |
| deb, rpm | The bar opens the download page. The system's package manager owns these files, and replacing them needs an administrator's password; the app never asks for one |

An AppImage in a folder where the person may not write cannot replace itself. It says so and offers the download page.

**Fault found while preparing this design:** 0.4.0 cannot be installed over v0.3.0's deb. The product name changed, so the packages have different names (`rezanova-classwiz-calculator`, `rezanova-cas`) but both hold `/usr/bin/calcwiz_desktop`, and `dpkg` refuses. Tried with the real v0.3.0 package. The new package must name the old one under `Conflicts` and `Replaces` (tried: the old one is then removed and the new one installs), and the rpm needs `Obsoletes` (not tried yet). This is fixed in RELEASE4 with or without the updater.

## 4. How it works

1. At start, once, the app reads `https://rezanova-cas.com/desktop/latest.json`: the newest version number, the file's address on GitHub and its signature.
2. If the version is newer and was not skipped, the bar appears.
3. On **Update**, the file is downloaded and its signature is checked against the public key inside the app. Only then is the old file replaced.

**Why the version file is on our site:** GitHub's "latest release" address leaves out prereleases. The file is also the owner's switch: a published release is offered to nobody until the owner merges the small pull request that changes this file.

**Parts:** Tauri's own updater plugin (2.14.1), called only from our Rust code through four commands: check, install, cancel, restart. The plugin adds 24 packages to `src-tauri/Cargo.lock` (517 today); 35 more than today are compiled into the Linux app, mostly for the secure connection.

## 5. Security

| Attack | What stops it |
|---|---|
| Someone takes over the website or GitHub and offers their own file | The file must carry a signature by the owner's key. The app refuses all others |
| Someone offers an old, faulty version as new | The signature also covers the version number (`requireSignedVersion`), and the app never installs a lower version |
| Harmful content in the page starts an update or picks a file | The page can only call the four commands. It cannot give an address, a file or a key |
| A fake "What's new" address | The address is fixed in the app and never read from the version file. The permission for opening links gains this one address |

What this does not stop: whoever controls the website can hide a new version. They cannot install anything.

### The signing key

The owner makes the key and keeps it. No agent sees it, and it is never pasted in a chat, an email or the repository. Only the public half goes into the app.

**The key is made on the owner's computer and can also be put in GitHub's secrets (owner's decision).** It is the same key, and the app cannot tell where a file was signed. The owner can add it to GitHub or remove it there at any time; the app does not change.

| Where the key is | How a release is signed | What an attacker with the GitHub account could do |
|---|---|---|
| Only on the owner's computer | The owner runs one command | Nothing with updates: the app refuses files without the signature |
| Also in GitHub | GitHub signs the draft by itself | Sign their own program and send it to every user |

- The release workflow signs when it finds the key and otherwise leaves the file unsigned for the owner. Both ways are built and tested.
- In GitHub the key belongs to a protected environment (`update-signing`) that only the signing step can use, after the owner's click. The build itself, with all its packages, never sees the key. This does not help when the whole account is taken over.
- Removing the key from GitHub ends the risk from that moment. If the account was taken over while the key was there, it counts as stolen and is replaced.
- **Advice:** begin with the computer only. The key can be added to GitHub later, when signing by hand becomes a burden.

The command was tried with a throwaway key.

| Event | What happens |
|---|---|
| The key is lost | The app, its data and the website are not affected. Installed copies cannot accept updates signed with a new key, so people download one version by hand. It carries the new key, and updates work again |
| The key is stolen | The thief also needs the website or GitHub to reach anyone. We make a new key and publish a version by hand in the same way |

Keep the key and its password in the password manager, and a copy on a USB stick.

## 6. A release from now on

| Step | Who |
|---|---|
| Version number, changelog, pull request | Agent |
| Merge, sign and push the tag | Owner |
| The packages are built as a draft release | GitHub |
| Check the draft; sign the AppImage with one command, unless GitHub signed it | Owner |
| Publish the release | Owner |
| Small pull request with the new version file and the signature | Agent |
| Merge it: from now on people are offered the update | Owner |

A check in CI refuses a version file whose address, version number or signature does not fit the published file.

v0.3.0 has no updater, so its users install 0.4.0 by hand once. (Its packages were downloaded 4 times in all.)

## 7. Build and tests

1. **Package names:** `Conflicts`, `Replaces`, `Obsoletes`; install over the real v0.3.0 deb and rpm, and check that saved data is kept.
2. **Updater in Rust:** the four commands, the setting and the skipped version. Tests: newer, same, older and skipped version; no internet; a web page instead of the version file; a changed file, a wrong key, and an old file under a new number are refused.
3. **The bar and Settings,** with the Guide's text and its control list, the README and the release documents.
4. **One real update:** a test AppImage with a test key updates itself from a local server to a newer one, restarts, and keeps its tabs and data. Then the same with a file changed after signing: refused, and the old app still starts.
5. **Signing both ways:** the release workflow with the key and without it, tried with a test key.
6. **The version file on the site:** never stored by the browser's offline copy, never cached, and checked in CI.

The first update that real users receive is the version after 0.4.0. It can only be tried when that version exists.

## 8. The owner's decisions (2026-12-26)

| # | Question | Decision |
|---|---|---|
| 1 | Where the signing key lives | Both are possible: on the owner's computer, and in GitHub's secrets as long as the owner wants it there |
| 2 | The check at start | On, with the switch in Settings |
| 3 | deb and rpm | The bar opens the download page |
| 4 | The design | Approved. The go to build came the same day |
