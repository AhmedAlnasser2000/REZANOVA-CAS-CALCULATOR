# Release Process

This process is for early Linux-first REZANOVA CAS preview releases. The current release target is `v0.4.0`.

REZANOVA CAS preview releases are draft/prerelease by default. They are not production-stable and do not claim full CAS parity.

## Required Gates

Before creating the release tag, confirm that the exact commit intended for release is the newest one on `main` and that all its checks are green, `ci-linux` and `e2e-linux` among them. Do not create or push `v0.4.0` while a check is pending or failing.

The author signs and pushes the tag and publishes the release. Agents only prepare files.

For local release preparation, confirm:

```bash
npm ci
npm run test:memory-protocol
npm run test:unit
npm run test:ui
npm run lint
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
npm run test:launch-preflight
```

For local bundle proof, also run:

```bash
npm run tauri:build
```

## Rehearsal: Artifact-Only Workflow

This runs the release workflow without a tag and without a GitHub Release. Do it before the tag when the workflow, the packaging or the dependencies changed since the last release build: CI does not build the packages, so only this run shows that they build. It leaves a public build attestation for its test files.

1. Open GitHub Actions.
2. Select `Release Linux`.
3. Run workflow.
4. Keep `release_tag` at `v0.4.0`.
5. Leave `create_github_release` unchecked.
6. Download artifacts from the completed workflow run and try the AppImage.

## Draft Prerelease Workflow

Use this only after the release commit is on `main` and its checks are green. The tag is signed and annotated:

```bash
git switch main
git pull --ff-only
git log --oneline -1      # must show the release commit
git tag -s v0.4.0 -m "REZANOVA CAS v0.4.0"
git push origin v0.4.0
```

Then:

1. Wait for the tag-triggered `Release Linux` workflow.
2. Confirm it created an unpublished draft prerelease.
3. Give the draft its release notes. The workflow writes only a short general text:

   ```bash
   gh release edit v0.4.0 --notes-file docs/release/v0.4.0-release-notes.md
   ```

4. Download the files into an empty folder and check them:

   ```bash
   mkdir -p ~/rezanova-v0.4.0 && cd ~/rezanova-v0.4.0
   gh release download v0.4.0 --repo AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR
   sha256sum -c SHA256SUMS
   gh attestation verify *.AppImage --repo AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR
   ```

   `gh attestation` needs GitHub CLI 2.49 or newer. Ubuntu 24.04's own package is older (2.45); install it from [cli.github.com](https://cli.github.com/).
5. Smoke-test the AppImage, Debian and RPM files: notebooks and settings are kept, and Equation, Integration, Graphing, bold and colour in Notebook, and Word export work.
6. The owner signs the AppImage for updates ([update-signing.md](update-signing.md)), unless the workflow's `sign-update` job did. v0.4.0 does not need this: v0.3.0 has no updater, so no installed copy could take it as an update.
7. Publish only after the separate manual publication decision. The release stays marked as a prerelease:

   ```bash
   gh release edit v0.4.0 --draft=false --repo AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR
   ```

8. Offer the version to installed copies with a small pull request that changes `public/desktop/latest.json` ([how](update-signing.md#offer-the-update)). Until it is merged, no installed copy hears of the release. This starts with the version after v0.4.0.
9. Archive the release ([provenance checklist](provenance-checklist.md)).

Manual `workflow_dispatch` with `create_github_release` checked may also create a draft prerelease from the selected commit.

## Release Wording

Use honest preview wording:

- early Linux-first preview
- Apache-2.0-licensed (v0.3.0 and earlier stay MIT)
- not full CAS parity
- verify important mathematical results independently
- Playground and external-compute experiments are not public release features

## Rollback

If artifacts are broken, do not publish the draft release.

If a broken release was published:

1. Mark it as prerelease and add a visible warning.
2. Delete or replace broken assets.
3. If the tag is wrong:

   ```bash
   git tag -d v0.4.0
   git push origin :refs/tags/v0.4.0
   ```

4. Fix in a new PR or commit.
5. Recreate the preview after CI is green.
