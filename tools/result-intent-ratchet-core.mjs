// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import fs from 'node:fs';
import path from 'node:path';

import { ast, withSourceFile } from './typescript-native.mjs';

function propertyName(node) {
  if (!node?.name) return undefined;
  if (ast.isIdentifier(node.name) || ast.isStringLiteral(node.name)) return node.name.text;
  return undefined;
}

function sourceFiles(rootDir) {
  const result = [];
  const visit = (directory) => {
    for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
      const absolute = path.join(directory, entry.name);
      if (entry.isDirectory()) {
        visit(absolute);
      } else if (
        /\.(?:ts|tsx)$/u.test(entry.name)
        && !/\.(?:test|spec)\.(?:ts|tsx)$/u.test(entry.name)
        && !entry.name.endsWith('.d.ts')
      ) {
        result.push(absolute);
      }
    }
  };
  visit(path.join(rootDir, 'src'));
  return result.sort();
}

function lineOf(sourceFile, node) {
  return sourceFile.getLineAndCharacterOfPosition(node.getStart(sourceFile)).line + 1;
}

export function scanResultIntent({ rootDir = process.cwd() } = {}) {
  const violations = [];
  let directSummaryAssignments = 0;

  for (const absolute of sourceFiles(rootDir)) {
    const file = path.relative(rootDir, absolute).replaceAll('\\', '/');
    const kind = absolute.endsWith('.tsx') ? ast.ScriptKind.TSX : ast.ScriptKind.TS;
    withSourceFile(absolute, fs.readFileSync(absolute, 'utf8'), kind, (sourceFile) => {
      const visit = (node) => {
        if (ast.isObjectLiteralExpression(node)) {
          const properties = new Set(node.properties
            .filter((property) =>
              ast.isPropertyAssignment(property) || ast.isShorthandPropertyAssignment(property))
            .map(propertyName));
          if (properties.has('solveSummaryText')) {
            directSummaryAssignments += 1;
            violations.push({
              file,
              line: lineOf(sourceFile, node),
              message: 'Direct solveSummaryText assignment is forbidden; use typed solveSummaryParts.',
            });
          }
        }
        node.forEachChild(visit);
      };
      visit(sourceFile);
    });
  }

  return {
    summary: {
      directSummaryAssignments,
      violationCount: violations.length,
    },
    violations,
  };
}
