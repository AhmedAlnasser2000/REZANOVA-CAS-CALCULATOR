#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The core benchmark (CORE-BENCH1; benchmarks/core/README.md): is this tree's Rust core faster or slower than a base
// commit's on real problems, with the same answers? It builds the SIMD WebAssembly modules of both, loads both into
// one Chromium page, and runs every problem on both in turn. Equation and Integration run through the modules the app
// ships; rezanova-bench holds the rest. Never run in CI: timing needs a quiet machine.
//
// Usage: node tools/core-bench.mjs [--base <commit>] [--same] [--group <name>]… [--record <name>] [--scan]
//   --base    the commit to compare with (default: the merge base with origin/main)
//   --same    this tree against itself: the noise check, which must pass
//   --group   only this group (repeatable)
//   --record  also write benchmarks/core/results-<name>.json
//   --scan    time every problem once, the left-out ones too, and list those over the limit
import { execFileSync, execSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { loadProblems, median, verdict } from './core-bench-core.mjs';
import { buildEnv, requireTimingNode, root } from './wasm-builds.mjs';

const CRATES = { equation: 'rezanova-equation-wasm', integration: 'rezanova-integration-wasm', bench: 'rezanova-bench' };
const WORK = path.join(root, '.task_tmp', 'core-bench');
const git = (...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();

function options(argv) {
  const o = { groups: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--same') o.same = true;
    else if (a === '--scan') o.scan = true;
    else if (['--base', '--group', '--record'].includes(a) && argv[i + 1] && !argv[i + 1].startsWith('--')) {
      if (a === '--group') o.groups.push(argv[++i]); else o[a.slice(2)] = argv[++i];
    } else throw new Error(`core-bench: I do not know "${a}" (usage: the top of tools/core-bench.mjs)`);
  }
  if (o.same && o.base) throw new Error('core-bench: --same and --base exclude each other');
  if (o.record && !/^[\w.-]+$/u.test(o.record)) throw new Error('core-bench: --record takes letters, digits, ".", "-" and "_"');
  return o;
}

/**
 * The modules of the crates in `tree`, built into `target` from nothing: a target folder that is copied or left over
 * can hold old code that cargo takes for new. A crate the tree does not have yet gives no module.
 */
function build(tree, target, label) {
  const crates = path.join(tree, 'crates');
  const names = Object.values(CRATES).filter((c) => existsSync(path.join(crates, c, 'Cargo.toml')));
  console.log(`building ${label} (a few minutes)…`);
  rmSync(target, { recursive: true, force: true });
  execFileSync('cargo', ['build', '--quiet', '--release', '--target', 'wasm32-unknown-unknown', '--lib', ...names.flatMap((n) => ['-p', n])],
    { cwd: crates, env: { ...buildEnv('simd'), CARGO_TARGET_DIR: target }, stdio: 'inherit' });
  return Object.fromEntries(Object.entries(CRATES).filter(([, c]) => names.includes(c))
    .map(([key, c]) => [key, readFileSync(path.join(target, 'wasm32-unknown-unknown', 'release', `${c.replaceAll('-', '_')}.wasm`))]));
}

/** The base commit's modules; a finished build of that commit is kept and used again. */
function buildBase(commit) {
  const target = path.join(WORK, `target-${commit.slice(0, 12)}`), done = path.join(target, 'finished'), tree = path.join(WORK, 'base');
  if (existsSync(done)) {
    return Object.fromEntries(JSON.parse(readFileSync(done, 'utf8')).map((key) =>
      [key, readFileSync(path.join(target, 'wasm32-unknown-unknown', 'release', `${CRATES[key].replaceAll('-', '_')}.wasm`))]));
  }
  if (existsSync(tree)) git('worktree', 'remove', '--force', tree);
  git('worktree', 'prune');
  git('worktree', 'add', '--detach', tree, commit);
  try {
    const modules = build(tree, target, `the base, ${commit.slice(0, 8)}`);
    writeFileSync(done, JSON.stringify(Object.keys(modules)));
    return modules;
  } finally {
    git('worktree', 'remove', '--force', tree);
  }
}

/** Loads both builds' modules into the page as `globalThis.sides`, each with one `run(problem)`. */
async function install(sides) {
  const PREFIX = { equation: 'req', integration: 'rint' };
  const instance = async (base64) => {
    const module = await WebAssembly.compile(Uint8Array.from(atob(base64), (c) => c.charCodeAt(0)));
    const imports = {};
    let memory;
    for (const i of WebAssembly.Module.imports(module)) {
      const value = i.kind === 'memory' ? (memory = new WebAssembly.Memory({ initial: 256, maximum: 65536 })) : () => 0;
      (imports[i.module] ??= {})[i.name] = value;
    }
    const { exports } = await WebAssembly.instantiate(module, imports);
    return { exports, memory: memory ?? exports.memory };
  };
  const enc = new TextEncoder();
  globalThis.sides = [];
  for (const modules of sides) {
    const loaded = {};
    for (const [key, base64] of Object.entries(modules)) loaded[key] = await instance(base64);
    globalThis.sides.push({
      /** Makes `problem` ready: a function that runs it once, and one that reads its answer. */
      prepare({ module, input }) {
        const { exports: x, memory } = loaded[module], bytes = enc.encode(input);
        const write = (alloc) => { const p = alloc(bytes.length); new Uint8Array(memory.buffer, p, bytes.length).set(bytes); return p; };
        if (module === 'bench') {
          const p = write(x.bn_alloc), status = x.bn_load(p, bytes.length);
          x.bn_free(p, bytes.length);
          if (status !== 0) throw new Error(`the case does not load (status ${status})`);
          return { run: () => x.bn_run(), answer: () => new Uint8Array(memory.buffer, x.bn_out_ptr(), x.bn_out_len()).slice() };
        }
        const n = PREFIX[module];
        return {
          run: () => { const p = write(x[`${n}_alloc`]), status = x[`${n}_solve`](p, bytes.length); x[`${n}_free`](p, bytes.length); return status; },
          answer: () => new Uint8Array(memory.buffer, x[`${n}_out_ptr`](), x[`${n}_out_len`]()).slice(),
        };
      },
    });
  }
}

/** Runs one problem on both builds for `rounds` rounds, swapping who goes first: times, ratios, same answer or not. */
function race({ problem, rounds }) {
  const pair = globalThis.sides.map((s) => s.prepare(problem));
  const time = (run, reps) => { const t = performance.now(); for (let i = 0; i < reps; i++) run(); return (performance.now() - t) / reps; };
  const status = pair.map((p) => p.run()), answers = pair.map((p) => p.answer());
  const same = status[0] === status[1] && answers[0].length === answers[1].length && answers[0].every((b, i) => b === answers[1][i]);
  // Enough repeats for one sample to take 4 ms: the browser's clock is coarse.
  let reps = 1;
  while (reps < 512 && time(pair[0].run, reps) * reps < 4) reps *= 2;
  const base = [], next = [];
  for (let r = 0; r < rounds; r++) {
    if (r % 2) { next.push(time(pair[1].run, reps)); base.push(time(pair[0].run, reps)); }
    else { base.push(time(pair[0].run, reps)); next.push(time(pair[1].run, reps)); }
  }
  return { same, status: status[0], base, next };
}

async function openPage(sides) {
  const require = createRequire(import.meta.url);
  let playwright;
  try { playwright = require('playwright'); } catch { playwright = require(path.join(execSync('npm root -g').toString().trim(), 'playwright')); }
  const browser = await playwright.chromium.launch(process.env.SPIKE_CHROMIUM ? { executablePath: process.env.SPIKE_CHROMIUM } : {});
  const page = await browser.newPage();
  await page.evaluate(install, sides.map((m) => Object.fromEntries(Object.entries(m).map(([k, b]) => [k, b.toString('base64')]))));
  return { browser, page };
}

async function main() {
  const o = options(process.argv.slice(2));
  requireTimingNode();
  mkdirSync(WORK, { recursive: true });
  const list = JSON.parse(readFileSync(path.join(root, 'benchmarks/core/problems.json'), 'utf8'));
  let { problems } = loadProblems(root, o.scan ? { ...list, tooSlow: [] } : list);
  const known = [...new Set(problems.map((p) => p.group))];
  for (const g of o.groups) if (!known.includes(g)) throw new Error(`core-bench: no group ${g} (there are ${known.join(', ')})`);
  if (o.groups.length) problems = problems.filter((p) => o.groups.includes(p.group));

  const head = git('rev-parse', 'HEAD'), alone = o.same || o.scan;
  const commit = alone ? head : git('rev-parse', `${o.base ?? git('merge-base', 'origin/main', 'HEAD')}^{commit}`);
  const here = build(root, path.join(WORK, 'target-here'), 'this tree');
  const there = alone ? here : buildBase(commit);
  if (!alone) {
    const equal = Object.keys(here).filter((k) => there[k]?.equals(here[k]));
    if (equal.length) console.log(`note: ${equal.join(', ')}: the same module in both builds`);
    const missing = Object.keys(here).filter((k) => !there[k]);
    if (missing.length) console.log(`note: the base has no ${missing.map((k) => CRATES[k]).join(', ')}; its problems are skipped`);
    problems = problems.filter((p) => there[p.module]);
  }

  if (o.scan) return scan([there, here], problems, list.limitMs);
  const { browser, page } = await openPage([there, here]);
  const environment = { date: new Date().toISOString(), cpu: os.cpus()[0]?.model ?? 'unknown', node: process.version, browser: `Chromium ${browser.version()}` };
  const started = Date.now();
  try {
    const rows = [];
    for (const [group, inGroup] of Map.groupBy(problems, (p) => p.group)) {
      const from = Date.now();
      for (const problem of inGroup) {
        const r = await page.evaluate(race, { problem, rounds: 5 });
        rows.push({ group, id: problem.id, baseMs: median(r.base), newMs: median(r.next), ratios: r.base.map((b, i) => b / r.next[i]), same: r.same });
      }
      console.log(`${group}: ${inGroup.length} problems in ${Math.round((Date.now() - from) / 1000)} s`);
    }
    const again = verdict(rows).rerun;
    if (again.length) console.log(`${again.length} looked slower; running them again, 21 rounds each`);
    for (const id of again) {
      const r = await page.evaluate(race, { problem: problems.find((p) => p.id === id), rounds: 21 });
      Object.assign(rows.find((x) => x.id === id), { second: r.base.map((b, i) => b / r.next[i]) });
    }
    report(rows, { ...environment, base: commit, head, dirty: git('status', '--porcelain', '--', 'crates') !== '', same: Boolean(o.same) }, o, Date.now() - started);
  } finally {
    await browser.close();
  }
}

function report(rows, environment, o, ms) {
  const { failures, groups } = verdict(rows);
  const sum = (list, key) => list.reduce((a, r) => a + r[key], 0);
  console.log(`\n${'group'.padEnd(20)}problems     base      new   faster by (mean of problems)`);
  for (const g of groups) {
    const list = rows.filter((r) => r.group === g.group);
    console.log(`${g.group.padEnd(20)}${String(g.problems).padStart(8)}${`${sum(list, 'baseMs').toFixed(0)} ms`.padStart(10)}${`${sum(list, 'newMs').toFixed(0)} ms`.padStart(9)}   ${g.mean.toFixed(3)}×`);
  }
  for (const f of failures) console.log(`FAIL ${f.group}${f.id ? ` ${f.id}` : ''}: ${f.why} (${f.ratio}×)`);
  console.log(failures.length ? `\nFAILED: ${failures.length}` : `\nPASSED (${Math.round(ms / 60000)} min of timing)`);
  if (o.record) {
    const file = path.join(root, 'benchmarks', 'core', `results-${o.record}.json`), r3 = (x) => Math.round(x * 1000) / 1000;
    const out = rows.map((r) => ({ group: r.group, id: r.id, baseMs: r3(r.baseMs), newMs: r3(r.newMs), ratio: r3(median(r.second ?? r.ratios)), ...(r.second ? { rounds: 21 } : {}) }));
    writeFileSync(file, `{\n "version": 1,\n "environment": ${JSON.stringify(environment)},\n "groups": ${JSON.stringify(groups)},\n "failures": ${JSON.stringify(failures)},\n "problems": [\n${out.map((x) => `  ${JSON.stringify(x)}`).join(',\n')}\n ]\n}\n`);
    console.log(`written: ${path.relative(root, file)}`);
  }
  if (failures.length) process.exitCode = 1;
}

/** Times each problem once; one that passes three times the limit is given up and the browser started again. */
async function scan(sides, problems, limitMs) {
  const over = [];
  let { browser, page } = await openPage(sides);
  for (const problem of problems) {
    const run = page.evaluate((p) => { const one = globalThis.sides[0].prepare(p), t = performance.now(); one.run(); return performance.now() - t; }, problem);
    run.catch(() => {});
    let timer;
    const ms = await Promise.race([run, new Promise((r) => { timer = setTimeout(r, limitMs * 3, null); })]);
    clearTimeout(timer);
    if (ms === null || ms > limitMs) {
      over.push({ id: problem.id, ms: ms === null ? null : Math.round(ms) });
      console.log(`${problem.id}: ${ms === null ? `more than ${(limitMs * 3) / 1000} s` : `${(ms / 1000).toFixed(1)} s`}`);
    }
    if (ms === null) { await browser.close(); ({ browser, page } = await openPage(sides)); }
  }
  await browser.close();
  console.log(`\n${problems.length} problems, ${over.length} over ${limitMs / 1000} s:\n${JSON.stringify(over)}`);
}

main().catch((e) => { console.error(e.message); process.exit(1); });
