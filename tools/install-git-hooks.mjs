// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Switches on the repository's git hooks (`.githooks/`: the memory check before every commit and push;
// AGENTS.md, Memory Policy) by setting core.hooksPath. npm runs it as the `prepare` step of an install.
// Skipped in CI and outside a git work tree; it never fails an install. A different hooks path already
// set is left alone, with a warning that the memory hooks are then off.

import { execFileSync } from 'node:child_process';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

export const HOOKS_PATH = '.githooks';

function runGit(args) {
  return execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
}

/** What to do, from the environment and the current setting: skip, keep, set, or warn. */
export function planHooks({ ci, insideWorkTree, current }) {
  if (ci) return { action: 'skip', message: 'git hooks: skipped in CI' };
  if (!insideWorkTree) return { action: 'skip', message: 'git hooks: skipped outside a git work tree' };
  if (current === HOOKS_PATH) return { action: 'keep', message: `git hooks: already on (${HOOKS_PATH})` };
  if (current) {
    return {
      action: 'warn',
      message: `git hooks: core.hooksPath is ${current}, so the memory hooks in ${HOOKS_PATH} are off; `
        + 'AGENTS.md (Memory Policy) needs them, so ask the owner before keeping another hooks path',
    };
  }
  return { action: 'set', message: `git hooks: on (core.hooksPath = ${HOOKS_PATH})` };
}

export function installHooks({ env = process.env, git = runGit, log = console.log } = {}) {
  let insideWorkTree = false;
  let current = '';
  try {
    insideWorkTree = git(['rev-parse', '--is-inside-work-tree']) === 'true';
    if (insideWorkTree) {
      try {
        current = git(['config', '--get', 'core.hooksPath']);
      } catch {
        current = '';
      }
    }
  } catch {
    insideWorkTree = false;
  }
  const plan = planHooks({ ci: Boolean(env.CI), insideWorkTree, current });
  if (plan.action === 'set') {
    try {
      git(['config', 'core.hooksPath', HOOKS_PATH]);
    } catch (error) {
      log(`git hooks: could not set core.hooksPath (${error.message}); run git config core.hooksPath ${HOOKS_PATH}`);
      return { action: 'failed' };
    }
  }
  log(plan.message);
  return plan;
}

const executedDirectly = process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (executedDirectly) installHooks();
