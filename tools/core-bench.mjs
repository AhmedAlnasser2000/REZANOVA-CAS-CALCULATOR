#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The core benchmark (CORE-BENCH1; benchmarks/core/README.md): is this tree's Rust core faster or slower than a base
// commit's on real problems, with the same answers? It builds the SIMD WebAssembly modules of both, loads three copies
// of each into one Chromium page, and runs every problem on all of them in turn. Equation and Integration run through the modules the app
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
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fastest, loadProblems, marked, ratio, verdict } from './core-bench-core.mjs';
import { buildEnv, requireTimingNode, root } from './wasm-builds.mjs';

const CRATES = { equation: 'rezanova-equation-wasm', integration: 'rezanova-integration-wasm', bench: 'rezanova-bench' };
const WORK = path.join(root, '.task_tmp', 'core-bench');
/** Copies of each build in the page, rounds over all of them, and when a problem is long and gets a third of them. */
const COPIES = 3, ROUNDS = 3, AGAIN_ROUNDS = 12, LONG_MS = 500;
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

/** Where a module of a build in `target` lies. */
const moduleFile = (target, key) => path.join(target, 'wasm32-unknown-unknown', 'release', `${CRATES[key].replaceAll('-', '_')}.wasm`);

/**
 * The modules of the crates in `tree`, built into `target` from nothing: a target folder that is copied or left over
 * can hold old code that cargo takes for new. A crate the tree does not have yet gives no module.
 */
function build(tree, target, label) {
  const crates = path.join(tree, 'crates');
  const keys = Object.keys(CRATES).filter((k) => existsSync(path.join(crates, CRATES[k], 'Cargo.toml')));
  console.log(`building ${label} (a few minutes)…`);
  rmSync(target, { recursive: true, force: true });
  execFileSync('cargo', ['build', '--quiet', '--release', '--target', 'wasm32-unknown-unknown', '--lib', ...keys.flatMap((k) => ['-p', CRATES[k]])],
    { cwd: crates, env: { ...buildEnv('simd'), CARGO_TARGET_DIR: target }, stdio: 'inherit' });
  return Object.fromEntries(keys.map((k) => [k, readFileSync(moduleFile(target, k))]));
}

/** The target folder of a commit's crates, named by their git tree, so a finished build serves every commit with them. */
const targetOf = (commit) => path.join(WORK, `target-${git('rev-parse', `${commit}:crates`).slice(0, 16)}`);

/** The modules of committed crates: a finished build of the same crates is used again. */
function buildCommitted(commit, tree, label) {
  const target = targetOf(commit), done = path.join(target, 'finished');
  if (existsSync(done)) return Object.fromEntries(JSON.parse(readFileSync(done, 'utf8')).map((k) => [k, readFileSync(moduleFile(target, k))]));
  const modules = build(tree, target, label);
  writeFileSync(done, JSON.stringify(Object.keys(modules)));
  return modules;
}

/** The base commit's modules, built in a git worktree of their own. */
function buildBase(commit) {
  const tree = path.join(WORK, 'base');
  if (existsSync(path.join(targetOf(commit), 'finished'))) return buildCommitted(commit, tree);
  if (existsSync(tree)) git('worktree', 'remove', '--force', tree);
  git('worktree', 'prune');
  git('worktree', 'add', '--detach', tree, commit);
  try {
    return buildCommitted(commit, tree, `the base, ${commit.slice(0, 8)}`);
  } finally {
    git('worktree', 'remove', '--force', tree);
  }
}

/** Loads `COPIES` copies of both builds into the page, as `globalThis.sides[side][copy]`, each with `prepare(problem)`. */
async function install({ sides, copies }) {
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
  globalThis.sides = [[], []];
  // Neither side is always loaded first: base, new, new, base, base, new.
  for (const side of Array.from({ length: copies }, (_, c) => (c % 2 ? [1, 0] : [0, 1])).flat()) {
    const loaded = {};
    for (const [key, base64] of Object.entries(sides[side])) loaded[key] = await instance(base64);
    globalThis.sides[side].push({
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

/** Runs one problem on every copy, round by round in a changing order: each copy's times, and whether all answers agree. */
function race({ problem, rounds, longMs }) {
  const all = globalThis.sides.flatMap((copies, side) => copies.map((c) => ({ side, times: [], ...c.prepare(problem) })));
  const time = (run, reps) => { const t = performance.now(); for (let i = 0; i < reps; i++) run(); return (performance.now() - t) / reps; };
  const status = [], first = all.map((c) => time(() => status.push(c.run()), 1)), answers = all.map((c) => c.answer());
  const same = answers.every((a, i) => status[i] === status[0] && a.length === answers[0].length && a.every((b, k) => b === answers[0][k]));
  // Enough repeats for one sample to take 4 ms. Every copy runs equally often, so none is better warmed up.
  let reps = 1;
  if (Math.min(...first) < 4) while (reps < 512 && Math.min(...all.map((c) => time(c.run, reps) * reps)) < 4) reps *= 2;
  const long = Math.min(...first) > longMs;
  if (long) all.forEach((c, i) => c.times.push(first[i]));
  for (let r = 0; r < (long ? rounds / 3 : rounds); r++) {
    for (let k = 0; k < all.length; k++) {
      const c = all[((r % 2 ? all.length - 1 - k : k) + r) % all.length];
      c.times.push(time(c.run, reps));
    }
  }
  return { same, times: [0, 1].map((side) => all.filter((c) => c.side === side).map((c) => c.times)) };
}

/** Chromium: Playwright's own, or the one `SPIKE_CHROMIUM` names (as for tools/bigint-tune.mjs). */
async function launch() {
  const require = createRequire(import.meta.url);
  let playwright;
  try { playwright = require('playwright'); } catch { playwright = require(path.join(execSync('npm root -g').toString().trim(), 'playwright')); }
  try {
    return await playwright.chromium.launch(process.env.SPIKE_CHROMIUM ? { executablePath: process.env.SPIKE_CHROMIUM } : {});
  } catch (e) {
    throw new Error(`core-bench: no Chromium to run in. Run "npx playwright install chromium", or set SPIKE_CHROMIUM to one.\n${String(e.message).split('\n')[0]}`, { cause: e });
  }
}

async function openPage(sides) {
  const browser = await launch();
  const page = await browser.newPage();
  // An isolated page has a clock of 5 µs. The ordinary one ticks every 100 µs, 2.5% of a 4 ms sample.
  // Isolation needs response headers, so this machine serves the empty page itself; nothing leaves it.
  const server = createServer((_, response) => {
    response.writeHead(200, { 'Content-Type': 'text/html', 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' });
    response.end('<!doctype html><title>core-bench</title>');
  });
  await new Promise((ready) => { server.listen(0, '127.0.0.1', ready); });
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  server.closeAllConnections();
  server.close();
  if (!await page.evaluate(() => globalThis.crossOriginIsolated)) throw new Error('core-bench: the page is not isolated, so its clock is too coarse');
  await page.evaluate(install, { copies: COPIES, sides: sides.map((m) => Object.fromEntries(Object.entries(m).map(([k, b]) => [k, b.toString('base64')]))) });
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

  // Before the builds, which take minutes: is there a browser at all?
  await (await launch()).close();
  const head = git('rev-parse', 'HEAD'), alone = o.same || o.scan;
  const commit = alone ? head : git('rev-parse', `${o.base ?? git('merge-base', 'origin/main', 'HEAD')}^{commit}`);
  const dirty = git('status', '--porcelain', '--', 'crates') !== '';
  const here = dirty ? build(root, path.join(WORK, 'target-here'), 'this tree') : buildCommitted('HEAD', root, 'this tree');
  const there = alone ? Object.fromEntries(Object.entries(here).map(([k, m]) => [k, marked(m)])) : buildBase(commit);
  if (!alone) {
    const equal = Object.keys(here).filter((k) => there[k]?.equals(here[k]));
    if (equal.length) console.log(`note: ${equal.join(', ')}: the same module in both builds`);
    const missing = Object.keys(here).filter((k) => !there[k]);
    if (missing.length) console.log(`note: the base has no ${missing.map((k) => CRATES[k]).join(', ')}; its problems are skipped`);
    problems = problems.filter((p) => there[p.module]);
  }

  if (o.scan) return scan([there, here], problems, list.limitMs);
  const started = Date.now(), rows = [];
  let { browser, page } = await openPage([there, here]);
  const environment = { date: new Date().toISOString(), cpu: os.cpus()[0]?.model ?? 'unknown', node: process.version, browser: `Chromium ${browser.version()}`, base: commit, head, dirty, same: Boolean(o.same) };
  const measure = async (problem, rounds) => {
    const r = await page.evaluate(race, { problem, rounds, longMs: LONG_MS });
    return { baseMs: fastest(r.times[0]), newMs: fastest(r.times[1]), same: r.same };
  };
  try {
    for (const [group, inGroup] of Map.groupBy(problems, (p) => p.group)) {
      const from = Date.now();
      for (const problem of inGroup) {
        rows.push({ group, id: problem.id, ...await measure(problem, ROUNDS) });
      }
      console.log(`${group}: ${inGroup.length} problems in ${Math.round((Date.now() - from) / 1000)} s`);
    }
    for (let ids; (ids = verdict(rows).rerun).length;) {
      console.log(`${ids.length} looked slower; running ${ids.length === 1 ? 'it' : 'them'} again in a new browser, ${AGAIN_ROUNDS} rounds each`);
      await browser.close();
      ({ browser, page } = await openPage([there, here]));
      for (const id of ids) {
        const { same, ...times } = await measure(problems.find((p) => p.id === id), AGAIN_ROUNDS);
        const row = rows.find((x) => x.id === id);
        (row.again ??= []).push(times);
        row.same &&= same;
      }
    }
  } finally {
    await browser.close();
  }
  report(rows, environment, o, Date.now() - started);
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
    const out = rows.map((r) => ({ group: r.group, id: r.id, baseMs: r3(r.baseMs), newMs: r3(r.newMs), ratio: r3(ratio(r)), ...(r.again ? { again: r.again.length } : {}) }));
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
    const run = page.evaluate((p) => { const one = globalThis.sides[0][0].prepare(p), t = performance.now(); one.run(); return performance.now() - t; }, problem);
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
