// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import test from 'node:test';
import assert from 'node:assert/strict';

import {
  addsEntry,
  checkJournalCoverage,
  commitsByDay,
  describeMissing,
  journalPath,
  localDay,
  parseArgs,
} from './validate-journal-coverage.mjs';

const PREFIX = '[agent: claude | model: claude-opus-5-5 | agent_family: opus-5.5 | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | attribution_basis: live]';

function logLine(hash, day, subject, name = 'Ahmed Faisal Alnasser', email = 'owner@example.com') {
  return [hash, day, name, email, subject].join('\t');
}

function entryDiff(day, line) {
  return [
    `diff --git a/${journalPath(day)} b/${journalPath(day)}`,
    `--- a/${journalPath(day)}`,
    `+++ b/${journalPath(day)}`,
    '@@ -3,0 +4 @@',
    line,
  ].join('\n');
}

// A stand-in for git: merge-base, log and one diff per journal file, recording the calls.
function fakeGit({ mergeBase = 'base0', log = [], diffs = {}, noBase = false } = {}) {
  const calls = [];
  const git = (_root, args) => {
    calls.push(args);
    if (args[0] === 'merge-base') {
      if (noBase) throw new Error('fatal: Not a valid object name origin/main');
      return `${mergeBase}\n`;
    }
    if (args[0] === 'log') return `${log.join('\n')}\n`;
    if (args[0] === 'diff') return diffs[args[args.length - 1]] ?? '';
    throw new Error(`unexpected git ${args.join(' ')}`);
  };
  return { git, calls };
}

test('the journal path follows the protocol layout', () => {
  assert.equal(journalPath('2026-12-15'), '.memory/journal/2026-12/2026-12-15.md');
});

test('commits group by author day; bots are left out', () => {
  const days = commitsByDay([
    logLine('a1', '2026-12-13', 'G14'),
    logLine('a2', '2026-12-13', 'G15a'),
    logLine('a3', '2026-12-14', 'Bump an action', 'dependabot[bot]', '49699333+dependabot[bot]@users.noreply.github.com'),
    logLine('a4', '2026-12-15', 'G15e: tabs\tin the subject'),
    '',
  ].join('\n'));
  assert.deepEqual([...days.keys()], ['2026-12-13', '2026-12-15']);
  assert.deepEqual(days.get('2026-12-13'), ['a1 G14', 'a2 G15a']);
  assert.deepEqual(days.get('2026-12-15'), ['a4 G15e: tabs\tin the subject']);
});

test('only an added top-level line with its agent prefix counts as an entry', () => {
  assert.equal(addsEntry(entryDiff('2026-12-15', `+- ${PREFIX} G15e committed.`)), true);
  assert.equal(addsEntry(entryDiff('2026-12-15', '+  - **A sub-bullet** under an older entry')), false);
  assert.equal(addsEntry(entryDiff('2026-12-15', '+- A line without the agent prefix')), false);
  assert.equal(addsEntry(entryDiff('2026-12-15', `-- ${PREFIX} An entry removed`)), false);
  assert.equal(addsEntry(''), false);
});

test('a branch whose every commit day gains an entry passes', () => {
  const { git, calls } = fakeGit({
    log: [logLine('a1', '2026-12-14', 'G15c'), logLine('a2', '2026-12-15', 'G15e')],
    diffs: {
      [journalPath('2026-12-14')]: entryDiff('2026-12-14', `+- ${PREFIX} G15c committed.`),
      [journalPath('2026-12-15')]: entryDiff('2026-12-15', `+- ${PREFIX} G15e committed.`),
    },
  });
  const result = checkJournalCoverage({ root: '.', git, env: {} });
  assert.deepEqual(result, { mergeBase: 'base0', days: 2, missing: [] });
  assert.deepEqual(calls[0], ['merge-base', 'HEAD', 'origin/main']);
  assert.ok(calls[1].includes('--no-merges') && calls[1].includes('base0..HEAD'));
  // Without --head the diff runs against the working tree (one revision only).
  assert.deepEqual(calls[2], ['diff', '--unified=0', '--no-color', 'base0', '--', journalPath('2026-12-14')]);
});

test('a day without an added entry is reported with its commits, in day order', () => {
  const { git } = fakeGit({
    log: [
      logLine('b5', '2026-12-15', 'G15e'),
      logLine('b4', '2026-12-14', 'G15c'),
      logLine('b3', '2026-12-14', 'G15b'),
      logLine('b2', '2026-12-13', 'G15a'),
      logLine('b1', '2026-12-13', 'G14'),
    ],
    diffs: { [journalPath('2026-12-15')]: entryDiff('2026-12-15', `+- ${PREFIX} G15e committed.`) },
  });
  const result = checkJournalCoverage({ root: '.', git, env: {} });
  assert.deepEqual(result.missing, [
    { day: '2026-12-13', commits: ['b2 G15a', 'b1 G14'] },
    { day: '2026-12-14', commits: ['b4 G15c', 'b3 G15b'] },
  ]);
  const text = describeMissing(result.missing);
  assert.match(text, /2 day\(s\) with commits/);
  assert.match(text, /2026-12-13 \(\.memory\/journal\/2026-12\/2026-12-13\.md\): b2 G15a; b1 G14/);
  assert.match(text, /historical-user-confirmed/);
});

test('long days list three commits and count the rest', () => {
  const commits = ['c1 a', 'c2 b', 'c3 c', 'c4 d', 'c5 e'];
  const text = describeMissing([{ day: '2026-12-12', commits }]);
  assert.match(text, /c1 a; c2 b; c3 c, and 2 more$/m);
});

test('--head compares two revisions, not the working tree', () => {
  const { git, calls } = fakeGit({ log: [logLine('d1', '2026-12-15', 'records')] });
  const result = checkJournalCoverage({ root: '.', head: 'e4b3f27f', git, env: {} });
  assert.equal(result.missing.length, 1);
  assert.deepEqual(calls[0], ['merge-base', 'e4b3f27f', 'origin/main']);
  assert.ok(calls[1].includes('base0..e4b3f27f'));
  assert.deepEqual(calls[2], ['diff', '--unified=0', '--no-color', 'base0', 'e4b3f27f', '--', journalPath('2026-12-15')]);
});

test('a branch with no commits of its own passes', () => {
  const { git } = fakeGit({ log: [] });
  assert.deepEqual(checkJournalCoverage({ root: '.', git, env: {} }), { mergeBase: 'base0', days: 0, missing: [] });
});

test('without origin/main the check is skipped, except in a pull request or with --base', () => {
  const { git } = fakeGit({ noBase: true });
  assert.deepEqual(checkJournalCoverage({ root: '.', git, env: {} }), { skipped: 'no origin/main to compare with' });
  assert.throws(
    () => checkJournalCoverage({ root: '.', git, env: { GITHUB_EVENT_NAME: 'pull_request' } }),
    /no origin\/main to compare with/,
  );
  assert.throws(() => checkJournalCoverage({ root: '.', base: 'upstream/main', git, env: {} }), /no upstream\/main/);
});

test('the commit being made counts as today\'s, and only staged entries count', () => {
  const today = '2026-12-16';
  const staged = fakeGit({
    log: [logLine('e1', '2026-12-15', 'G16 planned')],
    diffs: {
      [journalPath('2026-12-15')]: entryDiff('2026-12-15', `+- ${PREFIX} G16 planned.`),
      [journalPath(today)]: entryDiff(today, `+- ${PREFIX} G16a built.`),
    },
  });
  assert.deepEqual(checkJournalCoverage({ root: '.', pendingDay: today, git: staged.git, env: {} }).missing, []);
  assert.deepEqual(staged.calls[2], ['diff', '--unified=0', '--no-color', '--cached', 'base0', '--', journalPath('2026-12-15')]);

  const none = fakeGit({ log: [] });
  const result = checkJournalCoverage({ root: '.', pendingDay: today, git: none.git, env: {} });
  assert.deepEqual(result.missing, [{ day: today, commits: ['(the commit being made)'] }]);
  assert.match(describeMissing(result.missing), /2026-12-16 \(\.memory\/journal\/2026-12\/2026-12-16\.md\): \(the commit being made\)/);

  const sameDay = fakeGit({ log: [logLine('e2', today, 'G16a')] });
  assert.deepEqual(
    checkJournalCoverage({ root: '.', pendingDay: today, git: sameDay.git, env: {} }).missing,
    [{ day: today, commits: ['(the commit being made)', 'e2 G16a'] }],
  );
  assert.throws(() => checkJournalCoverage({ root: '.', head: 'abc', pendingDay: today, git: none.git, env: {} }), /not --head/);
});

test('the local day pads months and days', () => {
  assert.equal(localDay(new Date(2026, 0, 5, 23, 59)), '2026-01-05');
  assert.equal(localDay(new Date(2026, 11, 15, 0, 1)), '2026-12-15');
});

test('options', () => {
  assert.deepEqual(parseArgs([]), {});
  assert.deepEqual(Object.keys(parseArgs(['--pending-commit'])), ['pendingDay']);
  assert.match(parseArgs(['--pending-commit']).pendingDay, /^\d{4}-\d{2}-\d{2}$/);
  assert.deepEqual(parseArgs(['--base', 'origin/release', '--head', 'abc']), { base: 'origin/release', head: 'abc' });
  assert.throws(() => parseArgs(['--all']), /unknown option --all/);
  assert.throws(() => parseArgs(['--base']), /unknown option --base/);
});
