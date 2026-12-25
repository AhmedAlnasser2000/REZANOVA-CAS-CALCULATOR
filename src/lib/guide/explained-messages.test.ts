// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { HISTORY_CANONICAL_CLEANUP_NOTICE } from '../app-state/result-cleanup-notice';
import { EXPLAINED_MESSAGES } from './coverage';

/** Messages built at run time, which no source file holds whole: what their builder makes. */
const BUILT_AT_RUN_TIME = [HISTORY_CANONICAL_CLEANUP_NOTICE(1), HISTORY_CANONICAL_CLEANUP_NOTICE(3)];

it('explains only messages that the app still shows', () => {
  const sources = execFileSync('git', ['ls-files', 'src', 'crates'], { encoding: 'utf8' }).trim().split('\n')
    .filter(file => /\.(ts|tsx|rs)$/u.test(file) && !/\.test\.|_tests\.rs$|\/tests\/|vectors\.rs$|^src\/lib\/guide\//u.test(file))
    .map(file => readFileSync(file, 'utf8'));
  const gone = EXPLAINED_MESSAGES.map(([message]) => message)
    .filter(message => ![...sources, ...BUILT_AT_RUN_TIME].some(text => text.includes(message)));
  expect(gone).toEqual([]);
});
