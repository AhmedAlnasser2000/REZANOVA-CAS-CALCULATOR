// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4): the one place the app's
// Content-Security-Policy is written down. The web app's response header (public/_headers) is written
// from here, and `--check` fails when the file differs, so the policy cannot drift by a hand edit.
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
  // MathLive and React set inline style attributes.
  ['style-src', ["'self'", "'unsafe-inline'"]],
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

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const headers = fileURLToPath(new URL('../public/_headers', import.meta.url));
  const mode = process.argv[2];
  if (mode === '--write') {
    writeHeadersFile(headers);
  } else if (mode === '--check') {
    const verdict = checkHeadersFile(readFileSync(headers, 'utf8'));
    if (!verdict.ok) {
      process.stderr.write(`public/_headers: ${verdict.reason}\n`);
      process.exitCode = 1;
    }
  } else {
    process.stderr.write('usage: node tools/security-policy.mjs --write | --check\n');
    process.exitCode = 2;
  }
}
