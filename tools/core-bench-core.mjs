// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The core benchmark's rules (CORE-BENCH1, owner 2026-12-24): which problems it runs, and when a change passes.
// Nothing here times anything; tools/core-bench.mjs does.
import { readFileSync } from 'node:fs';
import path from 'node:path';

/** A problem may get at most 2% slower, a whole group at most 1%; shorter problems count in their group only. */
export const PROBLEM_FLOOR = 0.98, GROUP_FLOOR = 0.99, SHORT_MS = 1;
/** How many more times a problem that looks slower runs, each time in a new browser, before it fails. */
export const AGAIN = 2;
/** By chance about one problem in twelve looks slower. More than this share of a group of at least 20 is no chance. */
const CLEAR_SHARE = 0.25, CLEAR_SIZE = 20;

/**
 * How long one side takes: its fastest run over all its copies and rounds. Everything that disturbs a run only makes it
 * slower, and a loaded copy can stay up to 25% slower than an identical one because of where its memory lies. Measured
 * on 45 problems with the same build on both sides: the fastest runs stay within 1.5%, medians wander by 4% and more.
 */
export const fastest = (copies) => Math.min(...copies.flat());
/**
 * The same module as another file: an empty custom section is added. The browser compiles identical files once and shares
 * the code, so a module compared with itself would warm up twice as fast as two different builds do.
 */
export const marked = (module) => Buffer.concat([module, Buffer.from([0, 5, 4]), Buffer.from('twin')]);
const round3 = (x) => Math.round(x * 1000) / 1000;
/** Base time over new time in the problem's last run. Above 1: the change is faster. */
export const ratio = (r) => { const { baseMs, newMs } = r.again?.at(-1) ?? r; return baseMs / newMs; };

/**
 * Judges `rows` of `{ group, id, baseMs, newMs, same, again? }`, where `again` holds the times of each repeated run.
 * Returns the ids to run once more (`rerun`), the failures, and each group's geometric mean.
 */
export function verdict(rows) {
  const rerun = [], failures = [];
  const groups = [...Map.groupBy(rows, (r) => r.group)].map(([group, list]) => {
    let logs = 0;
    const suspects = [];
    for (const r of list) {
      const x = ratio(r);
      logs += Math.log(x);
      if (!r.same) failures.push({ group, id: r.id, why: 'the answers differ', ratio: round3(x) });
      else if (r.baseMs >= SHORT_MS && x < PROBLEM_FLOOR) {
        if ((r.again?.length ?? 0) >= AGAIN) failures.push({ group, id: r.id, why: 'slower', ratio: round3(x) });
        else suspects.push(r.id);
      }
    }
    const mean = round3(Math.exp(logs / list.length));
    if (list.length >= CLEAR_SIZE && suspects.length > CLEAR_SHARE * list.length) {
      failures.push({ group, id: null, why: `${suspects.length} of ${list.length} problems look slower`, ratio: mean });
    } else rerun.push(...suspects);
    return { group, problems: list.length, mean };
  });
  for (const g of groups) {
    if (g.mean < GROUP_FLOOR && !rerun.length && !failures.some((f) => f.group === g.group)) {
      failures.push({ group: g.group, id: null, why: 'group slower', ratio: g.mean });
    }
  }
  return { rerun, failures, groups };
}

const lines = (root, file) => readFileSync(path.join(root, file), 'utf8').split('\n').filter(Boolean);

/** Equation's page requests (`{ id, request }` a line), without the cases the benchmark's own grading parks. */
function equation(root, group, file, parked = new Set()) {
  return lines(root, file).map((l) => JSON.parse(l)).filter((r) => r.request && !parked.has(r.id))
    .map((r) => ({ group, id: r.id, module: 'equation', input: JSON.stringify(r.request) }));
}

/** Integration's recorded page problems that end in an answer; `seeded…` ones are generated to be heavy. */
function integration(root, limits) {
  return lines(root, 'crates/rezanova-integration/tests/vectors/page.tsv').map((l) => l.split('\t'))
    .filter((c) => c[4] === 'success')
    .map(([id, source, own, tree]) => {
      const [work, allocation] = own === '-' ? limits : own.split(',').map(Number);
      const request = { action: 'solve', source: JSON.parse(source), limits: { work, allocation }, tree };
      return { group: id.startsWith('seeded') ? 'integration-heavy' : 'integration-typed', id, module: 'integration', input: JSON.stringify(request) };
    });
}

/** The limits Integration's page sends, read from the kernel's own constant. */
function integrationLimits(root) {
  const text = readFileSync(path.join(root, 'crates/rezanova-integration/src/contract.rs'), 'utf8');
  const m = /DEFAULT_LIMITS: Limits = Limits \{\s*work: ([\d_]+),\s*allocation: ([\d_]+),/u.exec(text);
  if (!m) throw new Error('core-bench: DEFAULT_LIMITS is not where it was in rezanova-integration/src/contract.rs');
  return [m[1], m[2]].map((n) => Number(n.replaceAll('_', '')));
}

/**
 * Every problem, `{ group, id, module, input }`, in group order. `list` is `benchmarks/core/problems.json`:
 * `{ limitMs, tooSlow: [{ id, ms }] }`, the problems left out because one run passes the limit in Chromium.
 */
export function loadProblems(root, list = JSON.parse(readFileSync(path.join(root, 'benchmarks/core/problems.json'), 'utf8'))) {
  const parked = new Set(lines(root, 'benchmarks/equation/cases.jsonl').map((l) => JSON.parse(l)).filter((c) => c.parked).map((c) => c.id));
  const own = JSON.parse(readFileSync(path.join(root, 'benchmarks/core/cases.json'), 'utf8')).cases
    .map((c) => ({ group: c.kernel.startsWith('graph-') ? 'graph-heavy' : 'equation-heavy', id: c.id, module: 'bench', input: JSON.stringify(c) }));
  const page = integration(root, integrationLimits(root));
  const all = [
    ...equation(root, 'equation-typed', 'benchmarks/equation/requests.jsonl', parked),
    ...equation(root, 'equation-heavy', 'benchmarks/equation/w2e-stress-requests.jsonl'),
    ...own.filter((p) => p.group === 'equation-heavy'),
    ...page.filter((p) => p.group === 'integration-typed'),
    ...page.filter((p) => p.group === 'integration-heavy'),
    ...own.filter((p) => p.group === 'graph-heavy'),
  ];
  const known = new Set(all.map((p) => p.id));
  for (const { id } of list.tooSlow) if (!known.has(id)) throw new Error(`core-bench: problems.json leaves out ${id}, which no source holds`);
  const slow = new Set(list.tooSlow.map((t) => t.id));
  return { problems: all.filter((p) => !slow.has(p.id)), tooSlow: list.tooSlow };
}
