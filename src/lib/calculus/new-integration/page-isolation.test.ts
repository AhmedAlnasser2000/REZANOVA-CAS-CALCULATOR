// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Integration PORT4 G1: New Integration's page answers with Rust, so nothing it loads reaches Integration's TypeScript
// kernel (src/lib/symbolic-engine/integration/core/). The page's code is followed from its entry points through every
// import that ships (type-only imports are erased), with TypeScript's own module resolution.
import { readFileSync } from 'node:fs';
import { dirname, resolve, sep } from 'node:path';
import ts from 'typescript';
import { expect, it } from 'vitest';

const ROOTS = ['src/app/new-integration/NewIntegrationPage.tsx', 'src/app/runtime/useNewIntegrationRuntime.ts',
  'src/lib/calculus/new-integration/engine-pool.ts', 'src/lib/wasm-engine/engine.worker.ts'];

it('loads no file of the TypeScript kernel from New Integration\'s page', () => {
  const core = resolve('src/lib/symbolic-engine/integration/core') + sep, src = resolve('src') + sep;
  const options: ts.CompilerOptions = { moduleResolution: ts.ModuleResolutionKind.Bundler, module: ts.ModuleKind.ESNext, allowImportingTsExtensions: true };
  const cache = ts.createModuleResolutionCache(process.cwd(), x => x, options);
  const seen = new Set<string>(), reached: string[] = [], pending = ROOTS.map(f => resolve(f));
  while (pending.length > 0) {
    const file = pending.pop()!;
    if (seen.has(file)) continue;
    seen.add(file);
    if (file.startsWith(core)) { reached.push(file); continue; }
    const source = ts.createSourceFile(file, readFileSync(file, 'utf8'), ts.ScriptTarget.Latest, true);
    const visit = (node: ts.Node): void => {
      let spec: ts.Expression | undefined;
      if (ts.isImportDeclaration(node) && !node.importClause?.isTypeOnly) spec = node.moduleSpecifier;
      if (ts.isExportDeclaration(node) && !node.isTypeOnly) spec = node.moduleSpecifier;
      if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) spec = node.arguments[0];
      if (spec && ts.isStringLiteralLike(spec) && !spec.text.includes('?')) {
        const target = ts.resolveModuleName(spec.text, file, options, ts.sys, cache).resolvedModule?.resolvedFileName;
        const destination = target ? resolve(target) : resolve(dirname(file), spec.text);
        if (destination.startsWith(src) && /\.tsx?$/.test(destination) && !destination.endsWith('.d.ts')) pending.push(destination);
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
  }
  expect(seen.size).toBeGreaterThan(ROOTS.length);
  expect(reached).toEqual([]);
});
