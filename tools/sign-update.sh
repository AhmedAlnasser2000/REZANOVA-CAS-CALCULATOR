#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026 Ahmed Faisal Alnasser

# RELEASE4: signs the one AppImage under <built> for the version in package.json, checks the signature against the public
# key the app carries, and leaves the .sig file in <signed>. The secret key comes from TAURI_SIGNING_PRIVATE_KEY.
#   bash tools/sign-update.sh <built> <signed>
set -euo pipefail
built=$1 signed=$2
: "${TAURI_SIGNING_PRIVATE_KEY:?the update-signing environment holds no key}"
version=$(node -p "require('./package.json').version")
mapfile -d '' files < <(find "$built" -name '*.AppImage' -print0)
if [ "${#files[@]}" -ne 1 ]; then
  echo "expected one AppImage under $built, found ${#files[@]}" >&2
  exit 1
fi
node_modules/.bin/tauri signer sign --app-version "$version" "${files[0]}" > /dev/null
mkdir -p "$signed"
mv "${files[0]}.sig" "$signed/"
node tools/desktop-version-file.mjs --verify "$version" "$signed/$(basename "${files[0]}").sig" "${files[0]}"
echo "signed $(basename "${files[0]}") for version $version"
