#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  buildWorkspaceFreshnessReport,
  formatWorkspaceFreshnessHuman,
  parseWorkspaceFreshnessArgs,
} from './workspace-freshness-core.mjs';

try {
  const options = parseWorkspaceFreshnessArgs(process.argv.slice(2));
  const report = buildWorkspaceFreshnessReport(process.cwd(), options.asOf);
  process.stdout.write(options.json
    ? `${JSON.stringify(report, null, 2)}\n`
    : formatWorkspaceFreshnessHuman(report));
} catch (error) {
  process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
  process.exitCode = 1;
}
