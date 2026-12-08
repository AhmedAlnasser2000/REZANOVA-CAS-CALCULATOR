# CSS engine probe

Date: 2026-12-04. Part of G2 THEME1 ([pause roadmap](strip-theme-pause-roadmap.md), [theme token contract](theme-token-contract.md) §5).

**What it is:**
- The app runs in two engines: Chromium for the web build and the tests, and the system WebKitGTK 4.1 for the Linux desktop app.
- `npm run probe:css-engines` (`tools/css-engine-probe/`) runs every check in both. It uses `CSS.supports`, plus computed values or CSSOM rule types where parsing alone proves nothing.
- It then says whether the public web build's target (`package.json`'s `browserslist`) supports the feature, using the bundled caniuse-lite data where that data has the feature.

**The rule (user decisions 2026-12-04):** G2 uses a feature only if:
- both engines pass it;
- it sits inside the web target, so no visitor of the public web app loses anything.

The target stays as TOOLCHAIN1 set it.

**What G2 uses:**
- custom properties;
- `color-mix()` (srgb, with `var()` and with `transparent`);
- `-webkit-mask-image` for the MathLive squiggle; Lightning CSS writes it from `mask-image` for the target.
- `color-mix()` is missing from the bundled caniuse-lite data. MDN gives Chrome 111, Firefox 113 and Safari 16.2, so it is inside the target.

**Raising the target later:** change `browserslist`, then run this probe again. Everything else in the table already passes in both engines, so the web target is the only limit.

**On your own machine:**
- It needs `python3-gi`, `gir1.2-webkit2-4.1` and `xvfb` (apt).
- Run `npm run probe:css-engines -- --print-only`. It prints your WebKitGTK version and the table without touching this file.

<!-- probe:start -->
Measured 2026-12-04: Chromium 158.0.8127.36; WebKitGTK 2.52.6; web target `chrome >= 111, edge >= 111, firefox >= 114, safari >= 16.4, ios_saf >= 16.4` (caniuse-lite 1.0.30001830).

| Feature | Chromium | WebKitGTK | Web target | Used by G2 |
| --- | --- | --- | --- | --- |
| Custom properties and var() | yes | yes | yes | **yes** |
| color-mix() in srgb | yes | yes | not in the data | **yes** |
| color-mix() with var(), computed | yes (color(srgb 0.5 0 0.5)) | yes (color(srgb 0.5 0 0.5)) | not in the data | **yes** |
| color-mix() with transparent, computed | yes (color(srgb 1 0 0 / 0.2)) | yes (color(srgb 1 0 0 / 0.2)) | not in the data | **yes** |
| color-mix() in oklab | yes | yes | not in the data |  |
| oklch() | yes | yes | yes |  |
| Relative colour (rgb(from …)) | yes | yes | no |  |
| light-dark() | yes | yes | not in the data |  |
| contrast-color() | yes | yes | not in the data |  |
| @layer | yes | yes | yes |  |
| Nesting (&) | yes | yes | no |  |
| @scope | yes | yes | no |  |
| @property | yes | yes | not in the data |  |
| :has() | yes | yes | no |  |
| @container (size) | yes | yes | yes |  |
| @starting-style | yes | yes | not in the data |  |
| text-wrap: balance | yes | yes | no |  |
| text-wrap: pretty | yes | yes | not in the data |  |
| field-sizing: content | yes | yes | not in the data |  |
| Anchor positioning | yes | yes | no |  |
| mask-image (unprefixed) | yes | yes | partial |  |
| -webkit-mask-image | yes | yes | not in the data | **yes** |
| backdrop-filter (unprefixed) | yes | yes | partial |  |
| scrollbar-width / scrollbar-color | yes | yes | no |  |
| @media (prefers-contrast) | yes | yes | not in the data |  |
| @media (prefers-reduced-transparency) | yes | yes | not in the data |  |
| @media (forced-colors) | yes | yes | not in the data |  |
<!-- probe:end -->

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
