// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';

// Caps count code lines only (FILESIZE-CODELINES1, user decisions 2026-12-02 and 2026-12-03): comments and blank lines
// never count, and a line holding code plus a trailing comment counts once.
export const DEFAULT_MAX_LINES = 1300;
export const TEST_MAX_LINES = 1500;
export const BASELINE_REPO_PATH = 'tools/file-size-baseline.json';

/**
 * Oversized files whose caps stay as they are until the owner discusses them (user decision 2026-12-02).
 * `--update-baseline` never lowers or removes these entries while their files exist. G1 STRIP1 (2026-12-04) deleted
 * src/AppMain.ui.test.tsx and src/app/logic/appFlowHandlers.ts, so their entries left with them.
 */
export const FROZEN_BASELINE_ENTRIES = new Set([
  'src/AppMain.tsx',
  'src/lib/guide/content/selectors.ts',
]);

const SCAN_ROOT = 'src';
const SCAN_EXTENSIONS = /\.(?:ts|tsx)$/u;
// The Rust core (W0A-1 BIGINT1): the same rule; integration tests under `tests/` get the test cap.
const RUST_SCAN_ROOT = 'crates';
const RUST_EXTENSIONS = /\.rs$/u;
const RUST_EXCLUDED_SEGMENTS = ['crates/target/'];

const EXCLUDED_PATH_SEGMENTS = [
  'src/lib/__golden__/',
];

const EXCLUDED_FILES = new Set([]);

const require = createRequire(import.meta.url);
let typescriptModule = null;

function typescript() {
  typescriptModule ??= require('typescript');
  return typescriptModule;
}

function normalizeRepoPath(filePath) {
  return filePath.replace(/\\/g, '/').replace(/^\.\//u, '');
}

export function defaultMaxLinesForPath(repoPath) {
  const normalized = normalizeRepoPath(repoPath);
  return /(?:^|\/)(?:__tests__\/|[^/]+\.(?:test|spec)\.tsx?$)/u.test(normalized)
    || /^crates\/[^/]+\/tests\//u.test(normalized)
    ? TEST_MAX_LINES
    : DEFAULT_MAX_LINES;
}

function walkFiles(rootDir, predicate, baseDir = rootDir) {
  if (!existsSync(rootDir)) {
    return [];
  }

  const files = [];
  for (const dirent of readdirSync(rootDir, { withFileTypes: true })) {
    const fullPath = path.join(rootDir, dirent.name);
    if (dirent.isDirectory()) {
      files.push(...walkFiles(fullPath, predicate, baseDir));
    } else if (predicate(fullPath)) {
      files.push(normalizeRepoPath(path.relative(baseDir, fullPath)));
    }
  }

  return files;
}

function isExcluded(repoPath) {
  if (EXCLUDED_FILES.has(repoPath)) {
    return true;
  }

  return EXCLUDED_PATH_SEGMENTS.some((segment) => repoPath.includes(segment));
}

export function listSourceFiles(rootDir = process.cwd()) {
  const typescriptFiles = walkFiles(
    path.join(rootDir, SCAN_ROOT),
    (filePath) => SCAN_EXTENSIONS.test(filePath),
    rootDir,
  );
  const rust = walkFiles(
    path.join(rootDir, RUST_SCAN_ROOT),
    (filePath) => RUST_EXTENSIONS.test(filePath),
    rootDir,
  ).filter((repoPath) => !RUST_EXCLUDED_SEGMENTS.some((segment) => repoPath.startsWith(segment)));
  return [...typescriptFiles, ...rust]
    .filter((repoPath) => !isExcluded(repoPath))
    .sort();
}

function totalLines(text) {
  if (text.length === 0) {
    return 0;
  }

  const lines = text.split('\n').length;
  return text.endsWith('\n') ? lines - 1 : lines;
}

/** Every line of the file, comments and blank lines included. */
export function countFileLines(rootDir, repoPath) {
  return totalLines(readFileSync(path.join(rootDir, repoPath), 'utf8'));
}

/** Lines holding at least one TypeScript token. Comments, JSDoc, empty JSX expressions and blank lines never count. */
function typeScriptCodeLines(text, fileName) {
  const ts = typescript();
  const kind = fileName.endsWith('.tsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const sourceFile = ts.createSourceFile(fileName, text, ts.ScriptTarget.Latest, true, kind);
  const lines = new Set();
  const mark = (start, end) => {
    const first = sourceFile.getLineAndCharacterOfPosition(start).line;
    const last = sourceFile.getLineAndCharacterOfPosition(Math.max(start, end - 1)).line;
    for (let line = first; line <= last; line += 1) {
      lines.add(line);
    }
  };
  const visit = (node) => {
    if (node.kind >= ts.SyntaxKind.FirstJSDocNode && node.kind <= ts.SyntaxKind.LastJSDocNode) {
      return; // JSDoc is a comment, though the parser exposes it as nodes.
    }
    if (node.kind === ts.SyntaxKind.JsxExpression && !node.expression) {
      return; // {/* a JSX comment */}
    }
    const children = node.getChildren(sourceFile);
    if (children.length > 0) {
      for (const child of children) {
        visit(child);
      }
      return;
    }
    if (node.kind === ts.SyntaxKind.EndOfFileToken) {
      return;
    }
    const start = node.getStart(sourceFile);
    if (node.kind === ts.SyntaxKind.JsxText) {
      let offset = start;
      for (const segment of node.getText(sourceFile).split('\n')) {
        if (segment.trim()) {
          mark(offset, offset + segment.length);
        }
        offset += segment.length + 1;
      }
      return;
    }
    if (node.end > start) {
      mark(start, node.end);
    }
  };
  visit(sourceFile);
  return lines.size;
}

const IDENTIFIER_CHARACTER = /[A-Za-z0-9_]/u;
const RAW_STRING_START = /^(b?r)(#*)"/u;
const CHAR_LITERAL = /^'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^\\'])'/u;

/** Lines holding Rust code. Line, doc and nested block comments and blank lines never count; string contents do. */
function rustCodeLines(text) {
  const lines = new Set();
  let line = 0;
  let index = 0;
  const code = () => lines.add(line);
  const previousIsIdentifier = () => index > 0 && IDENTIFIER_CHARACTER.test(text[index - 1]);
  while (index < text.length) {
    const character = text[index];
    const next = text[index + 1];
    if (character === '\n') {
      line += 1;
      index += 1;
    } else if (character === ' ' || character === '\t' || character === '\r') {
      index += 1;
    } else if (character === '/' && next === '/') {
      while (index < text.length && text[index] !== '\n') {
        index += 1;
      }
    } else if (character === '/' && next === '*') {
      let depth = 1;
      index += 2;
      while (index < text.length && depth > 0) {
        if (text[index] === '\n') {
          line += 1;
        }
        if (text[index] === '/' && text[index + 1] === '*') {
          depth += 1;
          index += 2;
        } else if (text[index] === '*' && text[index + 1] === '/') {
          depth -= 1;
          index += 2;
        } else {
          index += 1;
        }
      }
    } else {
      const raw = previousIsIdentifier() ? null : RAW_STRING_START.exec(text.slice(index, index + 260));
      if (raw) {
        const close = `"${raw[2]}`;
        index += raw[0].length;
        code();
        while (index < text.length && !text.startsWith(close, index)) {
          if (text[index] === '\n') {
            line += 1;
          }
          code();
          index += 1;
        }
        index += close.length;
        code();
      } else if (character === '"' || (character === 'b' && next === '"' && !previousIsIdentifier())) {
        index += character === 'b' ? 2 : 1;
        code();
        while (index < text.length && text[index] !== '"') {
          if (text[index] === '\\') {
            index += 1;
          }
          if (text[index] === '\n') {
            line += 1;
          }
          code();
          index += 1;
        }
        index += 1;
        code();
      } else if (character === "'") {
        const literal = CHAR_LITERAL.exec(text.slice(index, index + 16));
        code();
        index += literal ? literal[0].length : 1; // otherwise a lifetime or label
      } else {
        code();
        index += 1;
      }
    }
  }
  return lines.size;
}

/** Code lines of a TypeScript or Rust source text; `fileName` selects the language. */
export function countCodeLinesInText(text, fileName) {
  return RUST_EXTENSIONS.test(fileName) ? rustCodeLines(text) : typeScriptCodeLines(text, fileName);
}

/** Code lines of a repository file: the measure every cap applies to. */
export function countCodeLines(rootDir, repoPath) {
  return countCodeLinesInText(readFileSync(path.join(rootDir, repoPath), 'utf8'), repoPath);
}

export function loadBaseline(rootDir = process.cwd()) {
  const baselinePath = path.join(rootDir, BASELINE_REPO_PATH);
  if (!existsSync(baselinePath)) {
    return {};
  }

  const parsed = JSON.parse(readFileSync(baselinePath, 'utf8'));
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
    throw new Error(`${BASELINE_REPO_PATH} must contain a JSON object of repo paths to line caps`);
  }

  for (const [repoPath, cap] of Object.entries(parsed)) {
    const defaultCap = defaultMaxLinesForPath(repoPath);
    if (!Number.isInteger(cap) || cap <= defaultCap) {
      throw new Error(
        `${BASELINE_REPO_PATH} entry "${repoPath}" must be an integer above the default cap of ${defaultCap}`,
      );
    }
  }

  return parsed;
}

export function baselineCapForLines(lines) {
  return lines;
}

export function validateFileSizes(options = {}) {
  const rootDir = options.rootDir ?? process.cwd();
  const baseline = options.baseline ?? loadBaseline(rootDir);
  const files = listSourceFiles(rootDir);
  const fileSet = new Set(files);
  const errors = [];

  for (const repoPath of Object.keys(baseline)) {
    if (!fileSet.has(repoPath)) {
      errors.push(
        `${BASELINE_REPO_PATH} lists "${repoPath}" but that file does not exist; remove the stale entry`,
      );
    }
  }

  for (const repoPath of files) {
    const cap = baseline[repoPath] ?? defaultMaxLinesForPath(repoPath);
    const text = readFileSync(path.join(rootDir, repoPath), 'utf8');
    const total = totalLines(text);
    if (total <= cap) {
      continue; // code lines never exceed total lines
    }
    const code = countCodeLinesInText(text, repoPath);
    if (code > cap) {
      errors.push(
        `${repoPath} has ${code} code lines (${total} lines in total), exceeding its cap of ${cap}; `
        + 'extract a module instead of appending (see .memory/research/roadmaps/appmain-slim-roadmap.md). '
        + 'Comments and blank lines do not count, and parking code in comments to get under the cap is not allowed. '
        + `Raising a cap requires a deliberate, reviewed edit to ${BASELINE_REPO_PATH}.`,
      );
    }
  }

  if (errors.length > 0) {
    throw new Error(errors.join('\n'));
  }

  return {
    files: files.length,
    baselineEntries: Object.keys(baseline).length,
  };
}

export function buildBaseline(rootDir = process.cwd()) {
  const baseline = {};
  for (const repoPath of listSourceFiles(rootDir)) {
    const lines = countCodeLines(rootDir, repoPath);
    if (lines > defaultMaxLinesForPath(repoPath)) {
      baseline[repoPath] = baselineCapForLines(lines);
    }
  }

  return baseline;
}

export function updateBaseline(options = {}) {
  const rootDir = options.rootDir ?? process.cwd();
  const previous = options.baseline ?? loadBaseline(rootDir);
  const fileSet = new Set(listSourceFiles(rootDir));
  const next = {};
  let lowered = 0;
  let removed = 0;

  for (const [repoPath, previousCap] of Object.entries(previous)) {
    if (!fileSet.has(repoPath)) {
      removed += 1;
      continue;
    }

    if (FROZEN_BASELINE_ENTRIES.has(repoPath)) {
      next[repoPath] = previousCap;
      continue;
    }

    const lines = countCodeLines(rootDir, repoPath);
    if (lines <= defaultMaxLinesForPath(repoPath)) {
      removed += 1;
      continue;
    }

    const candidate = baselineCapForLines(lines);
    const nextCap = Math.min(previousCap, candidate);
    if (nextCap < previousCap) {
      lowered += 1;
    }

    next[repoPath] = nextCap;
  }

  if (options.write !== false) {
    writeBaseline(rootDir, next);
  }

  return { baseline: next, lowered, removed };
}

export function writeBaseline(rootDir, baseline) {
  const sorted = Object.fromEntries(
    Object.entries(baseline).sort(([a], [b]) => a.localeCompare(b)),
  );
  writeFileSync(
    path.join(rootDir, BASELINE_REPO_PATH),
    `${JSON.stringify(sorted, null, 2)}\n`,
  );
}
