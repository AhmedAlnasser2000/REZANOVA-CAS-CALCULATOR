#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// RELEASE4 (docs/architecture/app-shell/release4-updater-spec.md): the file the desktop app asks for its newest
// version, public/desktop/latest.json. Changing it on `main` is what offers an update to people, so a wrong one must
// not get there: the address is the release's own on GitHub, and the signature is the owner's and for that version.
//
//   node tools/desktop-version-file.mjs --check
//       what CI runs, without the network
//   node tools/desktop-version-file.mjs --write 0.5.0 <the .sig file>
//       downloads the published AppImage, checks the signature over all of it, and writes the version file
//   node tools/desktop-version-file.mjs --verify 0.5.0 <the .sig file> <the AppImage>
//       the same check on a file at hand
//   node tools/desktop-version-file.mjs --release
//       before a release is built: the app must carry the owner's public key
import { createHash, createPublicKey, verify } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const DOWNLOADS = 'https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/releases/download';
export const TARGET = 'linux-x86_64';
const VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/u;
/** Before the 32 bytes of an Ed25519 public key in the form Node reads. */
const ED25519_HEAD = Buffer.from('302a300506032b6570032100', 'hex');

/** GitHub writes the spaces of a file's name as dots. */
export const downloadUrl = version => `${DOWNLOADS}/v${version}/REZANOVA.CAS_${version}_amd64.AppImage`;

const lines = base64 => Buffer.from(base64, 'base64').toString('utf8').split(/\r?\n/u);

/** Tauri's one-line public key: minisign's file in base64. */
function readKey(pubkey) {
  const bytes = Buffer.from(lines(pubkey)[1] ?? '', 'base64');
  if (bytes.length !== 42 || bytes.toString('latin1', 0, 2) !== 'Ed') throw new Error('the public key is not a minisign key');
  const key = createPublicKey({ key: Buffer.concat([ED25519_HEAD, bytes.subarray(10)]), format: 'der', type: 'spki' });
  return { id: bytes.subarray(2, 10), key };
}

/**
 * Checks a signature as far as it can be without the signed file: the owner's key made it, and it names `version`.
 * With the file's bytes it checks those too. Throws with the reason.
 */
export function checkSignature({ signature, pubkey, version, file }) {
  if (!pubkey) throw new Error('the app has no public key (plugins.updater.pubkey in src-tauri/tauri.conf.json)');
  const { id, key } = readKey(pubkey);
  const [, signed = '', comment = '', overall = ''] = lines(signature);
  const bytes = Buffer.from(signed, 'base64');
  if (bytes.length !== 74 || bytes.toString('latin1', 0, 2) !== 'ED') throw new Error('the signature is not one of Tauri\'s');
  if (!bytes.subarray(2, 10).equals(id)) throw new Error('the signature was made with another key');
  const trusted = comment.replace(/^trusted comment: /u, '');
  const seal = bytes.subarray(10);
  if (!verify(null, Buffer.concat([seal, Buffer.from(trusted)]), key, Buffer.from(overall, 'base64'))) {
    throw new Error('the signature or its comment was changed');
  }
  const named = trusted.split('\t').find(part => part.startsWith('version:'))?.slice('version:'.length);
  if (named !== version) throw new Error(`the signature is for version ${named ?? '(none)'}, not ${version}; sign with --app-version ${version}`);
  if (file && !verify(null, createHash('blake2b512').update(file).digest(), key, seal)) {
    throw new Error('the published file is not the one that was signed');
  }
}

const parts = version => version.split('-')[0].split('.').map(Number);
const isAfter = (a, b) => { const [x, y] = [parts(a), parts(b)]; const at = x.findIndex((part, i) => part !== y[i]); return at >= 0 && x[at] > y[at]; };

/** What is wrong with the version file, or null. */
export function versionFileProblem(text, { pubkey, appVersion }) {
  let file;
  try { file = JSON.parse(text); } catch { return 'it is not JSON'; }
  const extra = Object.keys(file).filter(name => name !== 'version' && name !== 'platforms');
  if (extra.length > 0) return `it has an entry the app does not read: ${extra.join(', ')}`;
  if (!VERSION.test(file.version ?? '')) return 'it names no version';
  if (isAfter(file.version, appVersion)) return `it offers ${file.version}, but the source is at ${appVersion}`;
  const targets = Object.keys(file.platforms ?? { missing: 1 });
  // v0.3.0 has no updater and was never signed; it stands here until the first version that is.
  if (targets.length === 0) return file.version === '0.3.0' ? null : 'it offers no file';
  if (targets.join() !== TARGET) return `it must offer ${TARGET} only`;
  const { url, signature } = file.platforms[TARGET];
  if (url !== downloadUrl(file.version)) return `its address must be ${downloadUrl(file.version)}`;
  try { checkSignature({ signature: signature ?? '', pubkey, version: file.version }); } catch (error) { return error.message; }
  return null;
}

export const versionFileText = (version, signature) =>
  `${JSON.stringify({ version, platforms: { [TARGET]: { url: downloadUrl(version), signature } } }, null, 2)}\n`;

async function main([mode, version, signatureFile, signedFile]) {
  const at = name => fileURLToPath(new URL(`../${name}`, import.meta.url));
  const target = at('public/desktop/latest.json');
  const { pubkey } = JSON.parse(readFileSync(at('src-tauri/tauri.conf.json'), 'utf8')).plugins.updater;
  const appVersion = JSON.parse(readFileSync(at('package.json'), 'utf8')).version;
  if (mode === '--check') {
    const problem = versionFileProblem(readFileSync(target, 'utf8'), { pubkey, appVersion });
    if (problem) throw new Error(`public/desktop/latest.json: ${problem}`);
  } else if (mode === '--release') {
    if (!pubkey) throw new Error('the app has no public key, so no released copy could ever update itself');
    readKey(pubkey);
  } else if (mode === '--verify' && version && signatureFile && signedFile) {
    checkSignature({ signature: readFileSync(signatureFile, 'utf8').trim(), pubkey, version, file: readFileSync(signedFile) });
  } else if (mode === '--write' && VERSION.test(version ?? '') && signatureFile) {
    const signature = readFileSync(signatureFile, 'utf8').trim();
    checkSignature({ signature, pubkey, version });
    const response = await fetch(downloadUrl(version));
    if (!response.ok) throw new Error(`${downloadUrl(version)} answered ${response.status}; is the release published?`);
    checkSignature({ signature, pubkey, version, file: Buffer.from(await response.arrayBuffer()) });
    writeFileSync(target, versionFileText(version, signature));
  } else {
    throw new Error('usage: node tools/desktop-version-file.mjs --check | --release | --write <version> <.sig> | --verify <version> <.sig> <AppImage>');
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await main(process.argv.slice(2)).catch(error => {
    process.stderr.write(`${error.message}\n`);
    process.exitCode = 1;
  });
}
