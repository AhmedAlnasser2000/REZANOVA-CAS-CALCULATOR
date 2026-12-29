# Signing updates of the desktop app

Installed copies of the desktop app accept an update only if it is signed with the owner's key. Only the owner runs these steps. **Never send the secret key or its password to an agent, and never put them in a chat, an email or the repository.**

The design is in [release4-updater-spec.md](../architecture/app-shell/release4-updater-spec.md).

## Make the key (once)

```bash
npx @tauri-apps/cli@2.13.0 signer generate -w "$HOME/rezanova-update-key/rezanova-update.key"
```

| File | |
|---|---|
| `rezanova-update.key` | Secret. Keep a copy in the password manager and one on a USB stick, with the password |
| `rezanova-update.key.pub` | Public. Its one line goes into `src-tauri/tauri.conf.json` as `plugins.updater.pubkey` |

A release is not built while the public key is missing.

## Sign a version at home

1. Download the AppImage from the draft release.
2. Check that GitHub built it: `gh attestation verify <the AppImage> --repo AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR`
3. Sign it for its version number (here 0.5.0):

   ```bash
   npx @tauri-apps/cli@2.13.0 signer sign -f "$HOME/rezanova-update-key/rezanova-update.key" --app-version 0.5.0 <the AppImage>
   ```

4. The new `.sig` file beside it is public. It goes into the version file (below).

## Let GitHub sign (optional)

This can be turned on and off at any time. While the key is on GitHub, whoever takes over the GitHub account could sign an update.

1. Repository **Settings → Environments → New environment**, named `update-signing`. Under **Required reviewers** add yourself. Under **Deployment branches and tags** allow the tags `v*` only.
2. In that environment, under **Environment secrets**, add `TAURI_SIGNING_PRIVATE_KEY` (the text of `rezanova-update.key`) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
3. **Settings → Secrets and variables → Actions → Variables**: add `SIGN_UPDATES_ON_GITHUB` with the value `true`.

The release workflow then waits for your approval before its `sign-update` job, and keeps the signature as the file `update-signature`.

To turn it off, delete the variable and both secrets. GitHub never shows a stored key again, so it is not a backup.

## Offer the update

People are offered a version only when `public/desktop/latest.json` on `main` names it. After the release is published:

```bash
node tools/desktop-version-file.mjs --write 0.5.0 <the .sig file>
```

This downloads the published file, checks the signature over all of it and writes the version file. It goes in as a small pull request, and the owner's merge offers the update.

## If something goes wrong

- **The update is bad:** set `latest.json` back to the version before. Nobody else is offered it. Copies that already updated get the next version.
- **The key is lost:** make a new one and publish a version with its public key. People download that version by hand once.
- **The key may be stolen:** remove it from GitHub, set `latest.json` back, make a new key and publish a version by hand in the same way.
