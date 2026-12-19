// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The dead-code check (DEAD-CODE-REMOVAL1 G5, owner 2026-12-20): `src/` must not hold code nothing uses.
 *
 * The import graph covers the app, its tests and every tool: static, dynamic and re-exports, `export *`, workers and
 * WebAssembly through `new URL(..., import.meta.url)` and Vite's `?worker&url` / `?url`, `import.meta.glob`, and CSS
 * `@import`. It fails only on dead code: a `src/` file nothing reaches, and an export that nothing imports and its own
 * file does not use (a function that only calls itself is unused). Re-exports hold no code and test-only code is
 * staged work (the project builds and tests a backend before the app uses it): both are reported and never fail. The
 * allow-list holds on-purpose cases, each with a reason.
 */

import fs from 'node:fs';
import path from 'node:path';

import { ast, withSourceFile } from './typescript-native.mjs';

export const SCANNED_DIRS = ['src', 'e2e', 'tools', 'tests', 'playground', 'prototypes', 'benchmarks', 'website/src', 'website/scripts', 'fuzz'];
export const APP_ENTRY = 'src/main.tsx';
const SOURCE = /\.(?:tsx?|mts|mjs|js|jsx|css|astro)$/u;
const RESOLVE_EXTENSIONS = ['.ts', '.tsx', '.mts', '.mjs', '.js', '.jsx'];
const SKIPPED_DIRS = new Set(['node_modules', 'dist', 'target', 'generated']);

/** A test, browser-test or test-support file: never product code, so never checked itself. */
export function isTestFile(file) {
  return /\.(?:test|spec)\.(?:tsx?|mjs|js)$/u.test(file)
    || file.startsWith('e2e/')
    || /(?:^|\/)(?:test|tests|test-support|test-utils|__golden__|__tests__|testing)\//u.test(file)
    || /(?:^|\/)[^/]*(?:test-helpers|fixtures?)[^/]*\.tsx?$/u.test(file);
}

const slash = (value) => value.split(path.sep).join('/');

/** Every scanned file, repository-relative, sorted. */
export function listFiles(rootDir) {
  const out = [];
  const walk = (dir) => {
    if (!fs.existsSync(dir)) return;
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      if (entry.name.startsWith('.') || SKIPPED_DIRS.has(entry.name)) continue;
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (SOURCE.test(entry.name) && !entry.name.endsWith('.d.ts')) out.push(slash(path.relative(rootDir, full)));
    }
  };
  for (const dir of SCANNED_DIRS) walk(path.join(rootDir, dir));
  for (const name of fs.readdirSync(rootDir)) {
    if (/\.config\.(?:ts|mts|mjs|js)$/u.test(name) || /^vitest\..*\.ts$/u.test(name)) out.push(name);
  }
  return out.sort();
}

/** A relative specifier resolved to a scanned file (bundler resolution, queries dropped), else undefined. */
export function resolveLocal(spec, fromFile, files) {
  if (!spec.startsWith('.')) return undefined;
  const base = slash(path.normalize(path.join(path.dirname(fromFile), spec.replace(/\?.*$/u, ''))));
  const stem = base.replace(/\.(?:js|jsx|mjs)$/u, '');
  const candidates = [base, ...RESOLVE_EXTENSIONS.map((ext) => stem + ext), ...RESOLVE_EXTENSIONS.map((ext) => `${base}/index${ext}`)];
  return candidates.find((candidate) => files.has(candidate));
}

/** `import.meta.glob` patterns as regular expressions over repository paths. */
function globToRegExp(pattern, fromFile) {
  const absolute = slash(path.normalize(path.join(path.dirname(fromFile), pattern)));
  const source = absolute.replace(/[.+^${}()|[\]\\]/gu, '\\$&').replace(/\*\*\//gu, '(?:.*/)?').replace(/\*/gu, '[^/]*');
  return new RegExp(`^${source}$`, 'u');
}

const stringValue = (node) => (node && (ast.isStringLiteral(node) || ast.isNoSubstitutionTemplateLiteral(node)) ? node.text : undefined);
const hasModifier = (node, kind) => (node.modifiers ?? []).some((modifier) => modifier.kind === kind);

/**
 * One file's imports (`uses`: target -> names or '*'), exports (name -> { line, local, type, selfUses }), `export *`
 * targets, and named re-exports (`forwards`), which pass a use on only when someone asks this file for the name.
 */
export function analyzeFile(file, text, files) {
  const uses = new Map();
  const exports = new Map();
  const starFrom = [];
  const forwards = [];
  const use = (target, name) => {
    if (!target) return;
    if (!uses.has(target)) uses.set(target, new Set());
    uses.get(target).add(name);
  };
  if (file.endsWith('.css')) {
    for (const match of text.matchAll(/@import\s+(?:url\()?['"]([^'"]+)['"]/gu)) use(resolveLocal(match[1], file, files), '*');
    return { uses, exports, starFrom, forwards };
  }
  if (file.endsWith('.astro')) {
    for (const match of text.matchAll(/(?:from|import)\s*\(?\s*['"](\.[^'"]+)['"]/gu)) use(resolveLocal(match[1], file, files), '*');
    return { uses, exports, starFrom, forwards };
  }
  return withSourceFile(file, text, undefined, (sourceFile) => {
    const line = (node) => sourceFile.getLineAndCharacterOfPosition(node.getStart(sourceFile)).line + 1;
    const declarations = new Map(); // local name -> [start, end] of its top-level declaration
    for (const statement of sourceFile.statements) {
      const exported = hasModifier(statement, ast.SyntaxKind.ExportKeyword);
      const isDefault = hasModifier(statement, ast.SyntaxKind.DefaultKeyword);
      if (ast.isVariableStatement(statement)) {
        for (const declaration of statement.declarationList.declarations) {
          if (!ast.isIdentifier(declaration.name)) continue;
          declarations.set(declaration.name.text, [declaration.pos, declaration.end]);
          if (exported) exports.set(declaration.name.text, { line: line(declaration), local: declaration.name.text, type: false });
        }
      } else if (statement.name && ast.isIdentifier(statement.name)) {
        declarations.set(statement.name.text, [statement.pos, statement.end]);
        const type = ast.isInterfaceDeclaration(statement) || ast.isTypeAliasDeclaration(statement);
        if (exported) exports.set(isDefault ? 'default' : statement.name.text, { line: line(statement), local: statement.name.text, type });
      } else if (exported && isDefault) {
        exports.set('default', { line: line(statement), local: null, type: false });
      }
    }
    const visit = (node) => {
      if (ast.isImportDeclaration(node)) {
        const target = resolveLocal(stringValue(node.moduleSpecifier) ?? '', file, files);
        const clause = node.importClause;
        if (!clause || (!clause.name && !clause.namedBindings)) use(target, '*');
        else {
          if (clause.name) use(target, 'default');
          const bindings = clause.namedBindings;
          if (bindings && ast.isNamespaceImport(bindings)) use(target, '*');
          if (bindings && ast.isNamedImports(bindings)) for (const element of bindings.elements) use(target, (element.propertyName ?? element.name).text);
        }
      } else if (ast.isExportDeclaration(node)) {
        const spec = stringValue(node.moduleSpecifier);
        const target = spec === undefined ? undefined : resolveLocal(spec, file, files);
        if (spec !== undefined && !node.exportClause) { if (target) starFrom.push(target); }
        else if (node.exportClause && ast.isNamedExports(node.exportClause)) {
          for (const element of node.exportClause.elements) {
            const local = (element.propertyName ?? element.name).text;
            if (spec !== undefined) {
              if (target) forwards.push({ target, local, exported: element.name.text });
              exports.set(element.name.text, { line: line(element), local: null, type: false, reexport: true });
            }
            else exports.set(element.name.text, { line: line(element), local, type: false, fromList: true });
          }
        } else if (spec !== undefined) use(target, '*');
      } else if (ast.isExportAssignment(node)) {
        exports.set('default', { line: line(node), local: null, type: false });
      } else if (ast.isCallExpression(node)) {
        const callee = node.expression;
        const first = stringValue(node.arguments[0]);
        if (callee.kind === ast.SyntaxKind.ImportKeyword && first !== undefined) use(resolveLocal(first, file, files), '*');
        if (ast.isIdentifier(callee) && callee.text === 'require' && first !== undefined) use(resolveLocal(first, file, files), '*');
        if (ast.isPropertyAccessExpression(callee) && callee.name.text === 'glob' && callee.expression.getText(sourceFile) === 'import.meta') {
          const arg = node.arguments[0];
          const patterns = arg && ast.isArrayLiteralExpression(arg) ? arg.elements.map(stringValue) : [first];
          for (const pattern of patterns.filter(Boolean)) {
            const re = globToRegExp(pattern, file);
            for (const candidate of files) if (re.test(candidate)) use(candidate, '*');
          }
        }
      } else if (ast.isNewExpression(node) && ast.isIdentifier(node.expression) && node.expression.text === 'URL'
        && node.arguments?.[1]?.getText(sourceFile) === 'import.meta.url') {
        use(resolveLocal(stringValue(node.arguments[0]) ?? '', file, files), '*');
      }
      node.forEachChild(visit);
    };
    visit(sourceFile);
    // Uses of each exported local name in its own file, outside its own declaration (so recursion is not a use).
    const counts = new Map();
    const count = (node) => {
      if (ast.isIdentifier(node)) {
        const range = declarations.get(node.text);
        if (!range || node.pos < range[0] || node.end > range[1]) counts.set(node.text, (counts.get(node.text) ?? 0) + 1);
      }
      node.forEachChild(count);
    };
    count(sourceFile);
    // A name exported through `export { a }` appears once more in that list; that mention is not a use.
    for (const entry of exports.values()) {
      if (entry.local) entry.selfUses = Math.max(0, (counts.get(entry.local) ?? 0) - (entry.fromList ? 1 : 0));
    }
    return { uses, exports, starFrom, forwards };
  });
}

/** The whole analysis: dead files, dead exports and test-only exports of `src/` product files. */
export function analyzeRepository(rootDir) {
  const fileList = listFiles(rootDir);
  const files = new Set(fileList);
  const info = new Map(fileList.map((file) => [file, analyzeFile(file, fs.readFileSync(path.join(rootDir, file), 'utf8'), files)]));
  const edges = (file) => [
    ...(info.get(file)?.uses.keys() ?? []),
    ...(info.get(file)?.starFrom ?? []),
    ...(info.get(file)?.forwards.map((entry) => entry.target) ?? []),
  ];
  const reach = (starts) => {
    const seen = new Set();
    const stack = [...starts];
    while (stack.length > 0) {
      const file = stack.pop();
      if (seen.has(file) || !files.has(file)) continue;
      seen.add(file);
      stack.push(...edges(file));
    }
    return seen;
  };
  const app = reach([APP_ENTRY]);
  const all = reach([APP_ENTRY, ...fileList.filter((file) => !file.startsWith('src/') || isTestFile(file))]);
  const product = fileList.filter((file) => file.startsWith('src/') && !isTestFile(file) && !file.endsWith('.css'));

  // Names asked of each file, by the app or by anything else (tests, tools), with `export *` forwarding.
  const demand = { app: new Map(), other: new Map() };
  const ask = (group, target, name) => {
    if (!demand[group].has(target)) demand[group].set(target, new Set());
    const names = demand[group].get(target);
    if (names.has(name)) return false;
    names.add(name);
    return true;
  };
  for (const [file, { uses }] of info) {
    const group = app.has(file) && !isTestFile(file) ? 'app' : 'other';
    for (const [target, names] of uses) for (const name of names) ask(group, target, name);
  }
  for (let changed = true; changed;) {
    changed = false;
    for (const group of ['app', 'other']) {
      for (const [file, names] of [...demand[group]]) {
        const own = info.get(file);
        for (const target of own?.starFrom ?? []) {
          for (const name of names) if (name === '*' || !own.exports.has(name)) changed = ask(group, target, name) || changed;
        }
        for (const entry of own?.forwards ?? []) {
          if (names.has('*') || names.has(entry.exported)) changed = ask(group, entry.target, entry.local) || changed;
        }
      }
    }
  }
  const wanted = (group, file, name) => demand[group].get(file)?.has('*') || demand[group].get(file)?.has(name) || false;

  const deadFiles = product.filter((file) => !all.has(file));
  const deadExports = [];
  const testOnly = [];
  const unusedReexports = [];
  for (const file of product.filter((f) => all.has(f))) {
    for (const [name, entry] of info.get(file).exports) {
      if (wanted('app', file, name)) continue;
      const usedHere = (entry.selfUses ?? 0) > 0;
      if (wanted('other', file, name)) { if (!usedHere) testOnly.push({ file, name, line: entry.line }); }
      else if (entry.reexport) unusedReexports.push({ file, name, line: entry.line });
      else if (!usedHere) deadExports.push({ file, name, line: entry.line, type: entry.type });
    }
  }
  return {
    files: fileList.length,
    appFiles: product.filter((file) => app.has(file)).length,
    deadFiles,
    deadExports,
    testOnly,
    unusedReexports,
    testOnlyFiles: product.filter((file) => all.has(file) && !app.has(file)),
  };
}

/** Findings minus the allow-list; allow-list entries that match nothing are findings too. */
export function applyAllowList(report, allowList) {
  const matches = (entry, file, name) => entry.path === file && (entry.name === undefined || entry.name === name);
  const used = new Set();
  const keep = (file, name) => {
    const index = allowList.findIndex((entry) => matches(entry, file, name));
    if (index < 0) return true;
    used.add(index);
    return false;
  };
  const deadFiles = report.deadFiles.filter((file) => keep(file, undefined));
  const deadExports = report.deadExports.filter((entry) => keep(entry.file, entry.name));
  const stale = allowList.filter((_, index) => !used.has(index));
  const errors = [
    ...deadFiles.map((file) => `dead file (nothing reaches it): ${file}`),
    ...deadExports.map((entry) => `dead export (nothing imports it, its file does not use it): ${entry.file}:${entry.line} ${entry.name}`),
    ...stale.map((entry) => `allow-list entry matches nothing (remove it): ${entry.path}${entry.name ? ` ${entry.name}` : ''}`),
  ];
  return { ok: errors.length === 0, errors };
}

/** The allow-list: `[{ path, name?, reason }]`, each with a reason. */
export function readAllowList(file) {
  const list = JSON.parse(fs.readFileSync(file, 'utf8'));
  for (const entry of list) {
    if (typeof entry.path !== 'string' || typeof entry.reason !== 'string' || !entry.reason.trim()) {
      throw new Error(`dead-code allow-list entries need a path and a reason: ${JSON.stringify(entry)}`);
    }
  }
  return list;
}
