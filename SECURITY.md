# Security Policy

REZANOVA CAS is preview software. Please report security issues privately, and keep exploit details, secrets and private environment data out of public issues.

## Supported Versions

| Version | Supported |
| --- | --- |
| The web app at [rezanova-cas.com](https://rezanova-cas.com) (built from `main`) | Yes |
| Latest `main` | Yes, for development reports |
| Latest desktop preview release | Yes |
| Older desktop preview releases | Best effort |

## Reporting A Vulnerability

Use GitHub's private vulnerability reporting for this repository:

https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/security/advisories/new

If private reporting is not available to you, open a public issue with a one-line summary only and ask for a private contact path. Do not put secrets, exploit payloads or private machine details in the public issue.

A useful report says:

- which part is affected (the web app, the desktop app, a release package, the repository or its workflows);
- the version, or the commit and browser;
- the steps, or a file, that show the problem;
- what an attacker gains.

## Scope

In scope:

- **The web app:** script injection, a way around its Content Security Policy, a file or stored value that hangs or blanks the app, and anything that sends your data off your device (the app is designed to make no request outside its own origin).
- **The offline service worker:** a stale or wrong file served from its cache, or a way to make it keep one.
- **Imports and exports:** a Notebook package, image or pasted content that runs code, reads other data, or escapes its storage folder.
- **The desktop app:** unsafe file, network or command behaviour, and anything that reaches outside the app's own data folder.
- **Releases and the repository:** installer or release-artifact integrity, dependency problems, and CI or release workflow weaknesses.
- **Accidental exposure** of private paths, tokens or environment data.

Out of scope:

- ordinary mathematical correctness bugs, unless they create a security issue (report those as normal issues);
- your own input that only slows your own session, with no file or link involved;
- third-party packaging not produced by this repository;
- problems that need access to your unlocked device or browser profile.

## How REZANOVA Protects You

- **Your work stays on your device.** The mathematics runs locally in WebAssembly; settings, history and notebooks are stored locally.
- **The web app and the desktop app** run under a Content Security Policy that allows only their own scripts and no framing.
- **Text cannot become code.** With Trusted Types enforced, a string becomes HTML or a script address only through the app's own guarded policies, so text from an import, the clipboard, storage or a dependency is not run. `eval` is refused.
- **Markup cannot restyle the app:** only the app's own stylesheet files may create style elements.
- **Built-in objects are frozen,** so hostile data cannot plant a property on every object (prototype pollution).
- **Imported files are checked** before use: Notebook packages (paths, sizes, entry kinds), SVG images and text colours.
- **Dependencies** are pinned by lock files with integrity hashes and audited weekly, including the registry's signatures on every installed package. Packages younger than seven days are not installed.
- **Updates of the desktop app are optional and signed.** The app asks rezanova-cas.com for the newest version number, sends nothing about you or your work, and installs a file only after a click and only if it carries the author's signature for that version. The key is not in this repository.
- **The workflows that build the app** pin every action by commit, and are checked for unsafe patterns on every pull request.

The reviews and their fixes are recorded in `docs/architecture/app-shell/offline1-spec.md` (sections 9 and 11) and `docs/architecture/app-shell/trusted-types1-spec.md`.

## Verifying A Download

Every desktop release carries, beside the installers:

- `SHA256SUMS`: the SHA-256 of each release file;
- `sbom-npm.cdx.json` and `sbom-rust.cdx.json`: the bills of materials, listing every npm and Rust package inside (CycloneDX 1.5).

Download `SHA256SUMS` into the folder that holds the installer, then run:

```bash
sha256sum -c --ignore-missing SHA256SUMS
```

Each file you downloaded must be reported as `OK`. This catches a damaged or swapped file. It does not prove who built the file, since the checksums come from the same page.

**Who built it.** Releases built from 2026-12-19 on also have a signed build attestation, kept by GitHub: a statement that this repository's release workflow, at a named commit, built that exact file. With the [GitHub CLI](https://cli.github.com/) installed, check a download against it:

```bash
gh attestation verify REZANOVA-file.AppImage --repo AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR
```

Use the name of the file you downloaded. The command fails for a file that no workflow of this repository built. Releases made before that date have checksums only.

## Preview Software Notice

REZANOVA CAS is not yet production-stable. Verify important results independently, keep your local data backed up, and keep secrets out of issue reports, screenshots and shared logs.
