#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.6): runs the fuzz targets of `fuzz/`.
//
//   node tools/fuzz-replay.mjs                      replay: every saved input once, nothing random (pull requests)
//   node tools/fuzz-replay.mjs --sample 8           replay, with every 8th recorded Equation request only
//   node tools/fuzz-replay.mjs --fuzz 1800          a random run of 1800 seconds per target (the weekly job)
//   node tools/fuzz-replay.mjs --only input_parse   one target
//
// Four folders, one per target in each:
//   fuzz/seeds/      written from the repository's own data on every run (the Equation corpus rows, the recorded
//                    Equation requests); not committed
//   fuzz/findings/   committed: an input that once crashed, hung or blew up memory, kept after its fix, and any
//                    input a review chose to keep; replayed on every run
//   fuzz/corpus/     what a fuzzing run discovers while it works; not committed (the weekly job uploads it)
//   fuzz/artifacts/  a crash, hang or memory blow-up is written here and fails the run; not committed
//
// Needs the nightly compiler pinned in fuzz/rust-toolchain.toml and cargo-fuzz; neither is installed by this tool.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const TARGETS = ['input_parse', 'input_bind', 'equation_solve'];
/** Per input: a hang past 10 seconds or memory past 2 GB is reported as a finding and does not stall the job. */
export const LIMITS = ['-timeout=10', '-rss_limit_mb=2048'];
/**
 * The address sanitizer keeps freed memory aside for a while to catch use after free; by default 256 MB of it.
 * With the engine target that put the process at 1.2 GB after 717 inputs (the engine itself stays at 15 MB over
 * the same inputs in an ordinary build). 64 MB keeps the check and leaves room under the 2 GB limit.
 */
export const SANITIZER_OPTIONS = 'quarantine_size_mb=64';

/** The row that still runs past a minute at the page's own limits (spec §4.6). */
const LONG_POWER = 'x^{999999999}=1';
const rowsDocument = (rows) => JSON.stringify({ contract: 'rezanova-input/rows', version: 2, rows });

/** The seed inputs of one target, as texts, from the corpus file's and the vectors file's contents. */
export function seedsFor(target, { corpus, vectors, step = 1 }) {
  const rows = [...new Set([...JSON.parse(corpus).cases.map((entry) => entry.latex), LONG_POWER])];
  if (target === 'input_parse') return rows;
  if (target === 'input_bind') {
    return [
      ...rows.map((math) => rowsDocument([{ math }])),
      rowsDocument([{ math: 'x^2=k' }, { keyword: 'param', main: 'k' }]),
      rowsDocument([{ math: 'E=mc^2' }, { keyword: 'constant', main: 'c', meaning: 'speed-of-light' }, { keyword: 'var', main: 'm', where: 'm>0' }]),
      rowsDocument([]),
      '{',
      '[]',
      '{"contract":"rezanova-input/rows","version":1,"rows":[]}',
    ];
  }
  if (target === 'equation_solve') {
    const requests = vectors.split('\n').filter((line) => line.trim() !== '')
      .filter((_line, index) => index % step === 0)
      .map((line) => JSON.stringify(JSON.parse(line.split('\t')[2]).request));
    return [...new Set(requests), '[]', '{', '{}'];
  }
  throw new Error(`no such fuzz target: ${target}`);
}

/** The pinned compiler's name, from fuzz/rust-toolchain.toml. */
export function toolchainChannel(toolchainFile) {
  const channel = /^channel = "([^"]+)"$/mu.exec(toolchainFile)?.[1] ?? '';
  if (!/^nightly-\d{4}-\d{2}-\d{2}$/u.test(channel)) throw new Error('fuzz/rust-toolchain.toml must pin one dated nightly (nightly-YYYY-MM-DD)');
  return channel;
}

/** cargo's arguments for one target: a replay, or a random run of `seconds`. */
export function fuzzArguments({ channel, target, fuzzDir, seconds }) {
  return [
    `+${channel}`, 'fuzz', 'run', '-a', '--fuzz-dir', fuzzDir, target,
    // The first folder is where a fuzzing run saves what it discovers; the other two are only read.
    path.join(fuzzDir, 'corpus', target), path.join(fuzzDir, 'findings', target), path.join(fuzzDir, 'seeds', target),
    '--', seconds ? `-max_total_time=${seconds}` : '-runs=0', ...LIMITS, `-artifact_prefix=${path.join(fuzzDir, 'artifacts', target)}/`,
  ];
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
  const fuzzDir = path.join(root, 'fuzz');
  const args = process.argv.slice(2);
  const option = (flag) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : undefined);
  const seconds = option('--fuzz') ? Number(option('--fuzz')) : undefined;
  const step = option('--sample') ? Number(option('--sample')) : 1;
  const targets = option('--only') ? [option('--only')] : TARGETS;
  if ((seconds !== undefined && !(seconds > 0)) || !(step >= 1) || targets.some((target) => !TARGETS.includes(target))) {
    process.stderr.write('usage: node tools/fuzz-replay.mjs [--fuzz <seconds>] [--sample <every nth request>] [--only <target>]\n');
    process.exit(2);
  }

  const channel = toolchainChannel(readFileSync(path.join(fuzzDir, 'rust-toolchain.toml'), 'utf8'));
  const data = {
    corpus: readFileSync(path.join(root, 'tools/equation-parity/corpus.json'), 'utf8'),
    vectors: readFileSync(path.join(root, 'crates/rezanova-equation/tests/vectors/responses.tsv'), 'utf8'),
    step,
  };
  let failed = false;
  for (const target of targets) {
    const seedDir = path.join(fuzzDir, 'seeds', target);
    rmSync(seedDir, { recursive: true, force: true });
    for (const folder of ['corpus', 'findings', 'artifacts']) mkdirSync(path.join(fuzzDir, folder, target), { recursive: true });
    mkdirSync(seedDir, { recursive: true });
    const seeds = seedsFor(target, data);
    for (const seed of seeds) writeFileSync(path.join(seedDir, createHash('sha1').update(seed).digest('hex')), seed);
    process.stdout.write(`${target}: ${seeds.length} seeds, ${seconds ? `fuzzing for ${seconds} s` : 'replay'}\n`);
    // cargo-fuzz looks for a cargo project above where it is started; the core's workspace is one.
    const result = spawnSync('cargo', fuzzArguments({ channel, target, fuzzDir, seconds }), {
      cwd: path.join(root, 'crates'), stdio: 'inherit', env: { ASAN_OPTIONS: SANITIZER_OPTIONS, ...process.env },
    });
    if (result.status !== 0) {
      failed = true;
      process.stdout.write(`${target}: FAILED (exit ${result.status}); see fuzz/artifacts/${target}/\n`);
    }
  }
  if (failed) process.exitCode = 1;
}
