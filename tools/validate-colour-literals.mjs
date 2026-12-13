#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The colours-and-paint ratchet's runner (G2 THEME1; tools/colour-literals-core.mjs).
//   node tools/validate-colour-literals.mjs                  check (CI)
//   node tools/validate-colour-literals.mjs --update-baseline lower entries to today's counts (never raises)
import process from 'node:process';
import { lowerBaseline, summarize, validate } from './colour-literals-core.mjs';

const rootDir = process.cwd();
if (process.argv.includes('--update-baseline')) {
  const next = lowerBaseline({ rootDir });
  console.log(`Colour literal baseline lowered: ${Object.keys(next).length} files keep an entry.`);
} else {
  const { ok, errors, counts } = validate({ rootDir });
  const s = summarize(counts);
  if (!ok) {
    console.error(`Colour literal check FAILED:\n- ${errors.join('\n- ')}`);
    process.exitCode = 1;
  } else {
    console.log(`Colour literals within the baseline: ${s.colours} colours and ${s.paint} gradients, shadows or blurs in ${s.withColours} of ${s.files} files outside the theme files.`);
  }
}
