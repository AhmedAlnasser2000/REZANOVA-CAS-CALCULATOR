// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// LICENSE-APACHE1 (owner decisions, 2026-12-13): REZANOVA is licensed under the Apache License 2.0, and every code
// file starts with its two header lines (AGENTS.md, "License Header Policy"):
//
//   // SPDX-License-Identifier: Apache-2.0
//   // Copyright (c) 2026 Ahmed Faisal Alnasser
//
// in the file's comment style (`#` for Python), below a shebang line or a first-line `@vitest-environment` comment.
// The check fails on an MIT header anywhere, on a missing header, and on a header that is not at the top.
// Third-party files keep their own license and header; each one is listed in THIRD_PARTY_FILES with the owner's
// approval (none are code files today: ITF1788's test file is `.itl`).
//
// A crate published to crates.io (CRATES-BIGINT1, owner decisions, 2026-12-14) ships its own `LICENSE` and `NOTICE`,
// because cargo packs only the files inside the crate's folder. Its `LICENSE` is a copy of the root one, and the check
// fails when a copy differs from it (line endings aside) or when a published crate lacks either file.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';

export const CODE_FILE = /\.(?:ts|tsx|mts|cts|rs|js|mjs|cjs|jsx|py)$/u;
export const SKIPPED_PREFIXES = ['.memory/', 'playground/', 'prototypes/'];
export const THIRD_PARTY_FILES = new Set([]);

const SHEBANG = /^#!(?!\[)/u;
const ENVIRONMENT_COMMENT = /@(?:vitest|jest)-environment\b/u;
const SPDX = /SPDX-License-Identifier:/u;

function marker(repoPath) {
  return repoPath.endsWith('.py') ? '#' : '//';
}

/** Escapes every character that has a meaning in a regular expression. */
function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\/]/gu, '\\$&');
}

/** The two header lines for a file, in its comment style. */
export function headerLines(repoPath, year = 2026) {
  const mark = marker(repoPath);
  return [`${mark} SPDX-License-Identifier: Apache-2.0`, `${mark} Copyright (c) ${year} Ahmed Faisal Alnasser`];
}

/** Whether a tracked file must carry the header. */
export function requiresHeader(repoPath) {
  return CODE_FILE.test(repoPath)
    && !SKIPPED_PREFIXES.some((prefix) => repoPath.startsWith(prefix))
    && !THIRD_PARTY_FILES.has(repoPath);
}

/** The problems with one file's text (empty when it is fine). */
export function checkFileText(repoPath, text) {
  if (!CODE_FILE.test(repoPath) || THIRD_PARTY_FILES.has(repoPath)) return [];
  const lines = text.split('\n');
  const errors = [];
  const mitLine = lines.findIndex((line) => /SPDX-License-Identifier:\s*MIT\b/u.test(line));
  if (mitLine >= 0) {
    errors.push(`${repoPath}:${mitLine + 1} has an MIT license header; REZANOVA is licensed under Apache-2.0`);
  }
  if (!requiresHeader(repoPath)) return errors;

  let top = 0;
  if (SHEBANG.test(lines[0] ?? '')) top += 1;
  if (ENVIRONMENT_COMMENT.test(lines[top] ?? '')) top += 1;
  const mark = escapeRegExp(marker(repoPath));
  const spdx = new RegExp(`^${mark} SPDX-License-Identifier: Apache-2\\.0$`, 'u');
  const copyright = new RegExp(`^${mark} Copyright \\(c\\) \\d{4} Ahmed Faisal Alnasser$`, 'u');
  if (spdx.test(lines[top] ?? '') && copyright.test(lines[top + 1] ?? '')) return errors;
  if (mitLine >= 0) return errors;

  const elsewhere = lines.findIndex((line) => SPDX.test(line));
  const expected = headerLines(repoPath).join(' / ');
  if (elsewhere >= 0 && elsewhere !== top) {
    errors.push(`${repoPath}:${elsewhere + 1} has its license header below the top; move it to line ${top + 1}`);
  } else if (elsewhere === top) {
    errors.push(`${repoPath}:${top + 1} has a license header that is not exactly: ${expected}`);
  } else {
    errors.push(`${repoPath} has no license header; start it with: ${expected}`);
  }
  return errors;
}

/** Text with CR LF read as LF, so a Windows checkout compares as a Linux one does. */
function lf(text) {
  return text.replace(/\r\n/gu, '\n');
}

/** Whether a crate manifest's text publishes the crate (a `publish` key that is neither false nor inherited). */
export function publishesCrate(manifestText) {
  const line = manifestText.split('\n').find((l) => /^publish\s*[.=]/u.test(l.trim()));
  if (line === undefined) return false;
  const value = line.trim();
  return !/^publish\s*=\s*false\b/u.test(value) && !/^publish\.workspace\b/u.test(value);
}

/** The problems with the crates' license files (empty when they are fine). */
export function checkCrateLicenseFiles(files, readText) {
  const errors = [];
  const root = readText('LICENSE');
  for (const repoPath of files) {
    if (/^crates\/[^/]+\/LICENSE$/u.test(repoPath) && lf(readText(repoPath)) !== lf(root)) {
      errors.push(`${repoPath} differs from the root LICENSE; copy it again from the root`);
    }
  }
  const tracked = new Set(files);
  for (const manifest of files) {
    const crate = /^crates\/([^/]+)\/Cargo\.toml$/u.exec(manifest)?.[1];
    if (crate === undefined || !publishesCrate(readText(manifest))) continue;
    for (const name of ['LICENSE', 'NOTICE']) {
      if (!tracked.has(`crates/${crate}/${name}`)) {
        errors.push(`crates/${crate} is published to crates.io but has no ${name}; add crates/${crate}/${name}`);
      }
    }
  }
  return errors;
}

/** The tracked files, as git lists them. */
export function trackedFiles(rootDir) {
  return execFileSync('git', ['ls-files', '-z'], { cwd: rootDir, maxBuffer: 64 * 1024 * 1024 })
    .toString('utf8')
    .split('\0')
    .filter(Boolean);
}

/** Checks every tracked code file; throws with every problem listed. */
export function validateLicenseHeaders({ rootDir = process.cwd(), files = trackedFiles(rootDir) } = {}) {
  const errors = [];
  let checked = 0;
  const readText = (repoPath) => {
    const file = path.join(rootDir, repoPath);
    return existsSync(file) ? readFileSync(file, 'utf8') : '';
  };
  errors.push(...checkCrateLicenseFiles(files, readText));
  for (const repoPath of files) {
    if (!CODE_FILE.test(repoPath)) continue;
    checked += 1;
    errors.push(...checkFileText(repoPath, readFileSync(path.join(rootDir, repoPath), 'utf8')));
  }
  if (errors.length > 0) {
    throw new Error(`License headers (${errors.length} problem(s)):\n${errors.map((e) => `- ${e}`).join('\n')}`);
  }
  return { checked, thirdParty: THIRD_PARTY_FILES.size };
}
