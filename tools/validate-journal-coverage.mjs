// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Journal coverage (AGENTS.md, Memory Policy; .memory/PROTOCOL.md, Journal Coverage): every day with a
// commit on this branch, compared with the merge base with origin/main, needs a journal entry that the
// branch adds to that day's file. The day is the commit's author date in its own time zone, so rebases
// and cherry-picks keep it. Merge commits and bots' commits are not counted.
//
//   node tools/validate-journal-coverage.mjs [--base <ref>] [--head <ref>] [--pending-commit]
//
// Without --head the working tree counts too, so an entry not yet committed is seen. --pending-commit
// is for the pre-commit hook (.githooks/): the commit being made counts as one of today's (the local
// date), and only staged entries count, so a day's first commit carries its entry. Without an
// origin/main to compare with, the check is skipped with a note, except in a pull request's CI.

import { execFileSync } from 'node:child_process';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

const DEFAULT_BASE = 'origin/main';
const ADDED_ENTRY = /^\+- \[agent:/;
const BOT = /\[bot\]/;
const SHOWN_COMMITS = 3;

function runGit(root, args) {
  return execFileSync('git', args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

export function parseArgs(argv) {
  const options = {};
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--base' && argv[i + 1]) options.base = argv[++i];
    else if (argv[i] === '--head' && argv[i + 1]) options.head = argv[++i];
    else if (argv[i] === '--pending-commit') options.pendingDay = localDay();
    else throw new Error(`unknown option ${argv[i]} (use --base <ref>, --head <ref> or --pending-commit)`);
  }
  return options;
}

/** A date's day in the local time zone, as git writes a new commit's author date. */
export function localDay(date = new Date()) {
  const pad = (n) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function journalPath(day) {
  return `.memory/journal/${day.slice(0, 7)}/${day}.md`;
}

/** The branch's commits by author day, merges and bots' commits left out. */
export function commitsByDay(logText) {
  const days = new Map();
  for (const line of logText.split('\n')) {
    if (!line.trim()) continue;
    const [hash, day, name, email, ...subject] = line.split('\t');
    if (BOT.test(name) || BOT.test(email)) continue;
    if (!days.has(day)) days.set(day, []);
    days.get(day).push(`${hash} ${subject.join('\t')}`);
  }
  return days;
}

/** Whether a diff of one journal file adds an entry (a top-level line with its agent prefix). */
export function addsEntry(diffText) {
  return diffText.split('\n').some((line) => ADDED_ENTRY.test(line));
}

export function checkJournalCoverage({ root = process.cwd(), base, head, pendingDay, env = process.env, git = runGit } = {}) {
  if (head && pendingDay) throw new Error('journal coverage: --pending-commit checks the commit being made, not --head');
  const ref = base ?? DEFAULT_BASE;
  const tip = head ?? 'HEAD';
  let mergeBase;
  try {
    mergeBase = git(root, ['merge-base', tip, ref]).trim();
  } catch {
    if (base || env.GITHUB_EVENT_NAME === 'pull_request') {
      throw new Error(`journal coverage: no ${ref} to compare with (fetch it, or pass --base <ref>)`);
    }
    return { skipped: `no ${ref} to compare with` };
  }
  const log = git(root, ['log', '--no-merges', '--date=short', '--format=%h%x09%ad%x09%an%x09%ae%x09%s', `${mergeBase}..${tip}`]);
  const days = commitsByDay(log);
  if (pendingDay) {
    if (!days.has(pendingDay)) days.set(pendingDay, []);
    days.get(pendingDay).unshift('(the commit being made)');
  }
  const compared = head ? [mergeBase, head] : pendingDay ? ['--cached', mergeBase] : [mergeBase];
  const missing = [];
  for (const [day, commits] of [...days].sort(([a], [b]) => a.localeCompare(b))) {
    const diff = git(root, ['diff', '--unified=0', '--no-color', ...compared, '--', journalPath(day)]);
    if (!addsEntry(diff)) missing.push({ day, commits });
  }
  return { mergeBase, days: days.size, missing };
}

export function describeMissing(missing) {
  const lines = [`journal coverage: ${missing.length} day(s) with commits on this branch have no journal entry added by it:`];
  for (const { day, commits } of missing) {
    const more = commits.length > SHOWN_COMMITS ? `, and ${commits.length - SHOWN_COMMITS} more` : '';
    lines.push(`  ${day} (${journalPath(day)}): ${commits.slice(0, SHOWN_COMMITS).join('; ')}${more}`);
  }
  lines.push(
    'Write each day\'s entry in that day\'s journal (AGENTS.md, Memory Policy). An entry written after its day is drafted from the records, '
      + 'shown to the owner and committed only after his approval, with `attribution_basis: historical-user-confirmed` '
      + '(.memory/PROTOCOL.md, Journal Coverage).',
  );
  return lines.join('\n');
}

const executedDirectly = process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (executedDirectly) {
  try {
    const result = checkJournalCoverage(parseArgs(process.argv.slice(2)));
    if (result.skipped) {
      console.log(`journal coverage skipped: ${result.skipped}`);
    } else if (result.missing.length) {
      console.error(describeMissing(result.missing));
      process.exit(1);
    } else {
      console.log(`journal coverage passed (${result.days} day(s) with commits on this branch, each with an entry)`);
    }
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
