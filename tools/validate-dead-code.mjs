#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The dead-code check (DEAD-CODE-REMOVAL1 G5): fails on a src/ file nothing reaches and on an export nothing imports
// that its own file does not use, outside tools/dead-code-allowlist.json. Test-only code is reported, never failing.
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { analyzeRepository, applyAllowList, readAllowList } from './dead-code-core.mjs';
import { closeTypeScript } from './typescript-native.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
try {
  const report = analyzeRepository(root);
  const result = applyAllowList(report, readAllowList(path.join(root, 'tools/dead-code-allowlist.json')));
  console.log(`Dead code: ${report.files} files scanned, ${report.appFiles} src/ files reached by the app.`);
  console.log(`  Reported, not failing: ${report.testOnlyFiles.length} src/ files and ${report.testOnly.length} exports only tests or tools use; ${report.unusedReexports.length} re-exports nothing imports.`);
  if (result.ok) console.log('Dead code: none outside the allow-list.');
  else {
    for (const error of result.errors) console.error(`  ${error}`);
    console.error(`Dead code: ${result.errors.length} finding(s). Remove the code, or allow-list it in tools/dead-code-allowlist.json with its reason.`);
    process.exitCode = 1;
  }
} finally {
  closeTypeScript();
}
