// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// W0C-2 PARITY1: New Equation's page answers with Rust, so nothing it loads reaches the TypeScript Equation engine
// (src/lib/symbolic-engine/equation/). The page's code is followed from its entry points through every import that ships
// (type-only imports are erased), with TypeScript's own module resolution (TypeScript 7's API since TS7, in OFFLINE1).
import { readFileSync } from 'node:fs';
import { dirname, resolve, sep } from 'node:path';
import {
  isCallExpression, isExportDeclaration, isImportDeclaration, isStringLiteralLikeNode, SyntaxKind,
  type Expression, type Node,
} from '@typescript/native/ast';
import { API, ModuleKind, ModuleResolutionKind } from '@typescript/native/sync';
import { afterAll, expect, it } from 'vitest';

const ROOTS = ['src/app/new-equation/NewEquationPage.tsx', 'src/app/runtime/useNewEquationRuntime.ts',
  'src/lib/new-equation/engine-pool.ts', 'src/lib/wasm-engine/engine.worker.ts'];

const api = new API({ cwd: process.cwd() });
afterAll(() => api.close());

it('loads no file of the TypeScript Equation engine from New Equation\'s page', () => {
  const core = resolve('src/lib/symbolic-engine/equation') + sep, src = resolve('src') + sep;
  const resolver = api.createModuleResolver({
    moduleResolution: ModuleResolutionKind.Bundler, module: ModuleKind.ESNext, allowImportingTsExtensions: true,
  });
  const seen = new Set<string>(), reached: string[] = [], pending = ROOTS.map(f => resolve(f));
  while (pending.length > 0) {
    const file = pending.pop()!;
    if (seen.has(file)) continue;
    seen.add(file);
    if (file.startsWith(core)) { reached.push(file); continue; }
    const retained = api.createSourceFile(file, readFileSync(file, 'utf8'));
    const visit = (node: Node): void => {
      let spec: Expression | undefined;
      if (isImportDeclaration(node) && node.importClause?.phaseModifier !== SyntaxKind.TypeKeyword) spec = node.moduleSpecifier;
      if (isExportDeclaration(node) && !node.isTypeOnly) spec = node.moduleSpecifier;
      if (isCallExpression(node) && node.expression.kind === SyntaxKind.ImportKeyword) spec = node.arguments[0];
      if (spec && isStringLiteralLikeNode(spec) && !spec.text.includes('?')) {
        const target = resolver.resolveModuleName(spec.text, dirname(file)).resolvedModule?.resolvedFileName;
        const destination = target ? resolve(target) : resolve(dirname(file), spec.text);
        if (destination.startsWith(src) && /\.tsx?$/.test(destination) && !destination.endsWith('.d.ts')) pending.push(destination);
      }
      node.forEachChild(visit);
    };
    visit(retained.sourceFile);
    retained.dispose();
  }
  expect(seen.size).toBeGreaterThan(ROOTS.length);
  expect(reached).toEqual([]);
});
