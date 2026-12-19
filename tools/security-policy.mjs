// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4): the one place the app's
// Content-Security-Policy is written down. The web app's response header (public/_headers) and the desktop
// app's setting (src-tauri/tauri.conf.json) are written from here, and `--check` fails when either differs,
// so the policy cannot drift by a hand edit.
//
// Usage: node tools/security-policy.mjs --write | --check
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** The Trusted Types policies the app creates (src/lib/security/trusted-types.ts), the catch-all first. */
export const TRUSTED_TYPE_POLICIES = ['default', 'rezanova-html', 'rezanova-script-url', 'rezanova-inert'];

/** The web app's policy, one `[directive, values]` pair each, in the order they are sent. */
export const WEB_DIRECTIVES = [
  ['default-src', ["'self'"]],
  // WebAssembly needs 'wasm-unsafe-eval'; no inline script and no eval.
  ['script-src', ["'self'", "'wasm-unsafe-eval'"]],
  // The general rule, for browsers that do not know the two finer ones below (Safari before 26.2).
  ['style-src', ["'self'", "'unsafe-inline'"]],
  // The style lock (spec §4.3): only our own stylesheet files may make style elements, so markup that reaches
  // the page cannot bring a <style> of its own. The app's run-time CSS uses script-made stylesheets
  // (src/lib/security/sheet.ts), which this rule does not govern.
  ['style-src-elem', ["'self'"]],
  // MathLive and React set inline style attributes.
  ['style-src-attr', ["'unsafe-inline'"]],
  // Notebook images are data: and blob: URLs.
  ['img-src', ["'self'", 'data:', 'blob:']],
  ['font-src', ["'self'", 'data:']],
  ['connect-src', ["'self'"]],
  ['worker-src', ["'self'"]],
  ['media-src', ["'self'", 'data:']],
  ['object-src', ["'none'"]],
  ['base-uri', ["'none'"]],
  ['form-action', ["'self'"]],
  ['frame-ancestors', ["'none'"]],
  ['manifest-src', ["'self'"]],
  // A string becomes HTML or a script address only through one of the named policies.
  ['require-trusted-types-for', ["'script'"]],
  ['trusted-types', TRUSTED_TYPE_POLICIES],
];

/**
 * The desktop app's policy: the web policy plus only what the desktop app itself needs. A fresh copy each call.
 * - `connect-src`: Tauri's command channel (`ipc:` on Linux and macOS, `http://ipc.localhost` on Windows).
 * - `media-src`: Notebook's media server (src-tauri/src/notebook_storage/server.rs), on 127.0.0.1 at a port
 *   chosen at start, behind a token in the address.
 * Tauri's asset protocol is switched off, so nothing is allowed for it. Tauri sends the policy as a response
 * header and adds hashes only for inline scripts in index.html, of which there are none.
 */
export function desktopDirectives() {
  const added = { 'connect-src': ['ipc:', 'http://ipc.localhost'], 'media-src': ['http://127.0.0.1:*'] };
  return WEB_DIRECTIVES.map(([name, values]) => [name, [...values, ...(added[name] ?? [])]]);
}

export function policyText(directives) {
  return directives.map(([name, values]) => `${name} ${values.join(' ')}`).join('; ');
}

const POLICY_LINE = /^(\s*Content-Security-Policy:\s*)(.*)$/mu;

/** Whether a `_headers` file carries exactly the web policy. */
export function checkHeadersFile(text) {
  const line = POLICY_LINE.exec(text);
  if (!line) return { ok: false, reason: 'the file has no Content-Security-Policy line' };
  if (line[2] !== policyText(WEB_DIRECTIVES)) {
    return { ok: false, reason: 'its Content-Security-Policy line differs from tools/security-policy.mjs; run it with --write' };
  }
  return { ok: true };
}

/** Rewrites the policy line of a `_headers` file and leaves every other line as it is. */
export function writeHeadersFile(path) {
  const text = readFileSync(path, 'utf8');
  if (!POLICY_LINE.test(text)) throw new Error(`${path} has no Content-Security-Policy line to rewrite`);
  writeFileSync(path, text.replace(POLICY_LINE, (_line, lead) => `${lead}${policyText(WEB_DIRECTIVES)}`));
}

/**
 * Whether a `tauri.conf.json` carries exactly the desktop policy and leaves Tauri's `freezePrototype` off.
 * That setting is a plain `Object.freeze(Object.prototype)`, which stops the app from starting; the app freezes
 * the object itself, in a way its libraries survive (src/lib/security/freeze-prototype.ts).
 */
export function checkTauriConfig(text) {
  const security = JSON.parse(text).app?.security ?? {};
  if (security.csp !== policyText(desktopDirectives())) {
    return { ok: false, reason: 'its app.security.csp differs from tools/security-policy.mjs; run it with --write' };
  }
  if (security.freezePrototype !== undefined) {
    return { ok: false, reason: 'its app.security.freezePrototype is set, and Tauri\'s plain freeze stops the app from starting; run tools/security-policy.mjs --write' };
  }
  return { ok: true };
}

/** Sets the policy and removes `freezePrototype` in a `tauri.conf.json`; every other setting stays as it is. */
export function writeTauriConfig(path) {
  const config = JSON.parse(readFileSync(path, 'utf8'));
  config.app.security = { ...config.app.security, csp: policyText(desktopDirectives()) };
  delete config.app.security.freezePrototype;
  writeFileSync(path, `${JSON.stringify(config, null, 2)}\n`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const headers = fileURLToPath(new URL('../public/_headers', import.meta.url));
  const tauriConfig = fileURLToPath(new URL('../src-tauri/tauri.conf.json', import.meta.url));
  const mode = process.argv[2];
  if (mode === '--write') {
    writeHeadersFile(headers);
    writeTauriConfig(tauriConfig);
  } else if (mode === '--check') {
    for (const [name, verdict] of [
      ['public/_headers', checkHeadersFile(readFileSync(headers, 'utf8'))],
      ['src-tauri/tauri.conf.json', checkTauriConfig(readFileSync(tauriConfig, 'utf8'))],
    ]) {
      if (verdict.ok) continue;
      process.stderr.write(`${name}: ${verdict.reason}\n`);
      process.exitCode = 1;
    }
  } else {
    process.stderr.write('usage: node tools/security-policy.mjs --write | --check\n');
    process.exitCode = 2;
  }
}
