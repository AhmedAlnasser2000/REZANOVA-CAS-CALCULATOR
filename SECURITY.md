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
- **The web app** is served with a Content Security Policy that allows only its own scripts and no framing.
- **Imported files are checked** before use: Notebook packages (paths, sizes, entry kinds), SVG images and text colours.
- **Dependencies** are pinned by lock files with integrity hashes, and audited.

The current review and its fixes are recorded in `docs/architecture/app-shell/offline1-spec.md` (sections 9 and 11).

## Preview Software Notice

REZANOVA CAS is not yet production-stable. Verify important results independently, keep your local data backed up, and keep secrets out of issue reports, screenshots and shared logs.
