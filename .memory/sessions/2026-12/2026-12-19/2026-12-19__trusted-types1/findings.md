# TRUSTED-TYPES1 findings before the design

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live

## The report-only run (2026-12-19, the merged build, Chromium)

Every response carried `Content-Security-Policy-Report-Only` with `require-trusted-types-for 'script'` and a style policy without inline styles. The run opened every workspace, solved, integrated, plotted in 2D and 3D, and opened MathLive's keyboard. All of it worked; 650 reports came back.

| Reports | Rule | Source |
|---|---|---|
| 332 | `style-src-attr` | React |
| 161 | `style-src-attr` | MathLive |
| 53 | Trusted Types, `Element innerHTML` | MathLive |
| 34 | Trusted Types, `Element innerHTML` | React (our `dangerouslySetInnerHTML` sites) |
| 27 | Trusted Types, `Function` | zod's probe |
| 27 | `script-src` | the same probe |
| 7 | `style-src-elem` | `NotebookPage` |
| 6 | Trusted Types, `Worker constructor` | our worker sites |
| 1 | Trusted Types, `ServiceWorkerContainer register` | our registration |
| 1 | Trusted Types, `Element innerHTML` | the Notebook editor |
| 1 | `style-src-elem` | the Notebook editor |

## Read in the code

- **MathLive 0.111.4:** 25 `innerHTML` assignments, 11 through `MathfieldElement.createHTML`. The 14 plain ones include `toolbar.innerHTML = makeEditToolbar(...)`, `this.shadowRoot.innerHTML = "<style>" + ...`, `template.innerHTML = markup`, `span.innerHTML = this.label` and several `= ""`.
- **React 19.2.4:** `domElement.innerHTML = value.__html`, with no conversion to a string, so a trusted value passes through.
- **ProseMirror:** `maybeWrapTrusted` uses the page's default policy when there is one, else creates `ProseMirrorClipboard`.
- **zod 4.6.7:** a `jitless` setting.
- **Our sinks:** two `dangerouslySetInnerHTML` sites, one `DOMParser` (clipboard), five `new Worker(...)`, one service-worker registration.

## Read from GitHub

- **Browser support** (MDN's compatibility data): `require-trusted-types-for` and `trusted-types` in Chrome 83, Firefox 148, Safari 26; `style-src-elem` in Chrome 75, Firefox 108, Safari 26.2.
- **The `MAIN` ruleset:** a pull request with one approving review and a code-owner review; required checks `canonical-result-v2-enforcement`, `ci-linux`, `e2e-linux`, `rust-core`; linear history. The owner role and one integration may bypass "always".
- **The release workflow:** no attestation, checksum file or bill of materials.

## Not read

- Branch protection's classic settings and the repository's security features (403 for this session).
- The live site's headers (the host is not reachable from the session).
