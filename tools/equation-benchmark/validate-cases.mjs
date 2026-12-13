// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
// W1b: checks the Equation benchmark's files (docs/architecture/equation/w1-spec.md §4).
//
//   node tools/equation-benchmark/validate-cases.mjs
//
// benchmarks/equation/cases.jsonl: every field present and typed, ids unique, the rung between 1 and 5, the answer
// written as the rung says (rung 2 is "No solution", rung 4 an approximate value), a schema-7 case with its expected
// text, a pending case with its written answer, a solution count (W2e, w2-spec.md §8.2) of whole numbers; requests.jsonl
// and grades.tsv list the same cases in the same order.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const dir = path.join(root, 'benchmarks/equation');
const WAVES = new Set(['phase1', 'W2', 'W3', 'W4', 'W5', 'W6']);
const GROUPS = new Set(['A', 'parked']);
const FIELDS = new Set(['id', 'rows', 'domain', 'targets', 'family', 'wave', 'rung', 'form', 'expected', 'answer',
  'alternatives', 'weaker', 'wrong', 'derivation', 'source', 'group', 'parked', 'crosscheck', 'proposed', 'lane', 'count']);

export function validate(casesText, requestsText, gradesText) {
  const problems = [];
  const ids = [];
  const strings = v => Array.isArray(v) && v.every(s => typeof s === 'string' && s.length > 0);
  casesText.split('\n').filter(Boolean).forEach((line, n) => {
    let c;
    try { c = JSON.parse(line); } catch { problems.push(`line ${n + 1}: not JSON`); return; }
    const at = `${c.id ?? `line ${n + 1}`}`;
    const bad = message => problems.push(`${at}: ${message}`);
    for (const k of Object.keys(c)) if (!FIELDS.has(k)) bad(`unknown field ${k}`);
    if (typeof c.id !== 'string' || !/^[a-z0-9][a-z0-9-]*[a-z0-9]$/i.test(c.id)) bad('an id of letters, digits and dashes');
    if (ids.includes(c.id)) bad('a duplicate id');
    ids.push(c.id);
    if (!strings(c.rows)) bad('rows: a list of LaTeX rows');
    if (c.domain !== 'real' && c.domain !== 'complex') bad('domain: real or complex');
    if (c.targets !== undefined && !strings(c.targets)) bad('targets: a list of names');
    if (typeof c.family !== 'string' || !c.family) bad('a family');
    if (!WAVES.has(c.wave)) bad(`wave: one of ${[...WAVES].join(', ')}`);
    if (!Number.isInteger(c.rung) || c.rung < 1 || c.rung > 5) bad('rung: 1 to 5 (6 is never a reference)');
    for (const k of ['alternatives', 'weaker', 'wrong']) if (!Array.isArray(c[k]) || !c[k].every(s => typeof s === 'string')) bad(`${k}: a list of texts`);
    if (typeof c.derivation !== 'string' || c.derivation.length < 8) bad('a derivation');
    if (c.group !== undefined && !GROUPS.has(c.group)) bad('group: A or parked');
    if ((c.group === 'parked') !== (c.parked !== undefined)) bad('a parked case has group "parked" and its recorded vector');
    if (c.parked !== undefined && typeof c.parked?.vector !== 'string') bad('parked: {vector}');
    if (c.lane !== undefined && c.lane !== 'weekly') bad('lane: weekly, or absent (every pull request)');
    if (c.proposed !== undefined && (typeof c.proposed !== 'string' || !c.proposed)) bad('proposed: a note');
    if (c.count !== undefined) {
      const whole = v => Number.isInteger(v) && v >= 0;
      if (typeof c.count !== 'object' || c.count === null || !whole(c.count.complex)) bad('count: {complex, real?}, whole numbers');
      else if (c.count.real !== undefined && (!whole(c.count.real) || c.count.real > c.count.complex)) bad('count.real: a whole number, at most count.complex');
      else if (c.domain === 'real' && c.count.real === undefined) bad('a real case with a count gives count.real');
      for (const k of Object.keys(c.count ?? {})) if (k !== 'complex' && k !== 'real') bad(`count: unknown field ${k}`);
    }
    if (c.group === 'parked') {
      if (c.form !== 'pending' || typeof c.answer !== 'string') bad('a parked case carries its written answer until it first runs');
      if (typeof c.parked?.recorded !== 'string') bad('a parked case carries its recorded answer');
    } else if (c.form === 'schema7') {
      if (typeof c.expected !== 'string' || !c.expected) bad('a schema-7 case has its expected text');
      if (c.answer !== undefined) bad('a schema-7 case has no written answer');
      if (c.rung === 2 && c.expected !== 'No solution') bad('rung 2 is "No solution"');
      if (c.expected === 'No solution' && c.rung !== 2) bad('"No solution" is rung 2');
      if (c.rung === 4 && !c.expected.includes('≈')) bad('rung 4 is an approximate value (≈)');
    } else if (c.form === 'pending') {
      if (typeof c.answer !== 'string' || !c.answer) bad('a pending case has its written answer');
      if (c.expected !== undefined) bad('a pending case has no expected text');
    } else bad('form: schema7 or pending');
  });
  const requestIds = requestsText.split('\n').filter(Boolean).map(l => JSON.parse(l).id);
  if (requestIds.join() !== ids.join()) problems.push('requests.jsonl does not list the cases in order (run tools/equation-benchmark/requests.ts)');
  const gradeIds = gradesText.split('\n').filter(Boolean).map(l => l.split('\t')[0]);
  if (gradeIds.join() !== ids.join()) problems.push('grades.tsv does not list the cases in order');
  return { cases: ids.length, problems };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const read = f => readFileSync(path.join(dir, f), 'utf8');
  const { cases, problems } = validate(read('cases.jsonl'), read('requests.jsonl'), read('grades.tsv'));
  if (problems.length) {
    process.stderr.write(`benchmark files: ${problems.length} problems\n${problems.join('\n')}\n`);
    process.exit(1);
  }
  process.stdout.write(`benchmark files: ${cases} cases valid\n`);
}
