import fs from 'node:fs';
import path from 'node:path';

/**
 * Startup-closure ratchet (W0-PREP, user decision 2026-12-02).
 *
 * The locked workspaces ("Unavailable: being rebuilt") keep their code but must not load at startup: AppMain runs
 * inert stand-ins from `src/app/runtime/dormant/` instead of their runtime hooks. This walks the static imports from
 * the app entry (dynamic `import()` is not followed; `import type` and `export type` are erased and not followed) and
 * fails when a listed module is reachable. The walk is conservative: an import whose specifiers are all
 * `type`-qualified still counts, because `verbatimModuleSyntax` keeps it as a side-effect import.
 *
 * When a workspace is rebuilt and its new runtime is hooked in, remove its entries here in the same change.
 */
export const STARTUP_ENTRY = 'src/main.tsx';

export const DORMANT_STARTUP_MODULES = [
  'src/app/runtime/useCalculusRuntime.ts',
  'src/app/runtime/useCalculateRuntime.ts',
  'src/app/runtime/useTrigonometryRuntime.ts',
  'src/app/runtime/useStatisticsRuntime.ts',
  'src/app/runtime/useGeometryRuntime.ts',
  'src/app/runtime/useLinearAlgebraTableShellRuntime.ts',
  'src/app/runtime/useLinearAlgebraRuntime.ts',
  'src/app/runtime/useTableRuntime.ts',
  'src/app/workspaces/CalculateWorkspace.tsx',
  'src/lib/geometry/parser.ts',
  'src/lib/geometry/serializer.ts',
  'src/lib/statistics/parser.ts',
  'src/lib/statistics/serializer.ts',
  'src/lib/trigonometry/parser.ts',
  'src/lib/trigonometry/serializer.ts',
  'src/lib/calculus/workspace/examples.ts',
  'src/lib/calculus/calculus-workbench.ts',
];

const RESOLVE_SUFFIXES = ['', '.ts', '.tsx', '.js', '.mjs', '/index.ts', '/index.tsx', '/index.js'];
const SOURCE_FILE = /\.(?:tsx?|m?js)$/;
const STATIC_IMPORT = /(?:^|\n)[ \t]*(?:import|export)[ \t\n]+(?!type\b)(?:[^'";]*?[ \t\n]from[ \t\n]*)?['"]([^'"\n]+)['"]/g;

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:'"\\])\/\/[^\n]*/g, '$1');
}

function resolveRelative(fromFile, specifier) {
  if (!specifier.startsWith('.')) return null;
  const base = path.resolve(path.dirname(fromFile), specifier);
  for (const suffix of RESOLVE_SUFFIXES) {
    const candidate = base + suffix;
    if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) return candidate;
  }
  return null;
}

/** Returns the repository-relative files reachable from the entry, each with the file that first imported it. */
export function collectStartupClosure({ rootDir, entry = STARTUP_ENTRY }) {
  const entryPath = path.resolve(rootDir, entry);
  if (!fs.existsSync(entryPath)) throw new Error(`Startup entry is missing: ${entry}`);
  const firstImporter = new Map([[entryPath, null]]);
  const queue = [entryPath];
  while (queue.length > 0) {
    const file = queue.shift();
    if (!SOURCE_FILE.test(file)) continue;
    const text = stripComments(fs.readFileSync(file, 'utf8'));
    STATIC_IMPORT.lastIndex = 0;
    let match;
    while ((match = STATIC_IMPORT.exec(text)) !== null) {
      const resolved = resolveRelative(file, match[1]);
      if (resolved && !firstImporter.has(resolved)) {
        firstImporter.set(resolved, file);
        queue.push(resolved);
      }
    }
  }
  const relative = (absolute) => path.relative(rootDir, absolute).split(path.sep).join('/');
  return new Map([...firstImporter].map(([file, importer]) => [relative(file), importer && relative(importer)]));
}

/** The import chain from the entry to a reachable file, for a readable failure. */
export function importChain(closure, file) {
  const chain = [file];
  let current = closure.get(file);
  while (current) {
    chain.unshift(current);
    current = closure.get(current);
  }
  return chain;
}

export function checkStartupClosure({ rootDir, entry = STARTUP_ENTRY, forbidden = DORMANT_STARTUP_MODULES }) {
  const missing = forbidden.filter((file) => !fs.existsSync(path.resolve(rootDir, file)));
  const closure = collectStartupClosure({ rootDir, entry });
  const violations = forbidden
    .filter((file) => closure.has(file))
    .map((file) => ({ file, chain: importChain(closure, file) }));
  return { ok: missing.length === 0 && violations.length === 0, missing, violations, reachableCount: closure.size };
}

export function formatStartupClosureReport(result) {
  const lines = [];
  if (result.ok) {
    lines.push(`Startup closure is clean: ${result.reachableCount} modules reachable, none of the dormant list.`);
    return lines.join('\n');
  }
  for (const file of result.missing) {
    lines.push(`Listed dormant module no longer exists: ${file} (update DORMANT_STARTUP_MODULES in tools/startup-closure-core.mjs).`);
  }
  for (const { file, chain } of result.violations) {
    lines.push(`Dormant module reachable at startup: ${file}`);
    lines.push(`  via ${chain.join(' -> ')}`);
  }
  return lines.join('\n');
}
