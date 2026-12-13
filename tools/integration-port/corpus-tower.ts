// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G6: the tower corpus (spec §4; owner decisions 2026-12-09), as data in the flat canonical form:
// - `g4b:n`: every decision of g4b.tsv (the decisions PORT3's 46 kernel test files make, and G4's generated integrals);
// - `family:…`: the structured families G4's set lacked: nested logarithms three deep, a logarithm over an exponential
//   and an exponential over an exponential, the recursive and primitive routes, and towers that admission must refuse;
// - `seed:n:…`: 100 random towers (seed 20261204), heights 2 to 4 by every admission route, half the integrands built
//   as derivatives (a known antiderivative, half of those with a logarithm added) and half random.
//   node_modules/.bin/vite-node tools/integration-port/corpus-tower.ts tools/integration-port/corpus-tower.json
// A case is its name, the integrand's height, the level tags and arguments as g4b.tsv writes them (`;`-separated, a
// first-level exponential's batch `&`-separated), and the integrand (`-` when admission refuses the tower first). A
// known-answer integrand is written `d:y` or `d:y&u&c` for y′ or y′ + c·u′/u: each engine forms it during its run, so
// building the corpus spends no TypeScript time on derivatives (owner decision, 2026-12-09).
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { flat } from './tower-cases';
import { limits, parse } from './g3b1-cases';
import { certifiedByRoute, type G4Level } from './g4-cases';

export interface TowerCase { name: string; h: number; tags: string; args: string; integrand: string }

const out = process.argv[2];
if (!out) throw new Error('usage: corpus-tower.ts <corpus-tower.json>');
const cases: TowerCase[] = [];

// G4b's decisions, already flat.
const g4b = readFileSync(path.join(path.dirname(out), '../../crates/rezanova-integration/tests/vectors/g4b.tsv'), 'utf8');
g4b.split('\n').filter(l => l.startsWith('tdec\t')).forEach((line, i) => {
  const f = line.split('\t');
  cases.push({ name: `g4b:${String(i + 1).padStart(2, '0')}`, h: Number(f[1]), tags: f[2], args: f[3], integrand: f[4] });
});

/** A case from nested text: each level's arguments read in the tower below it, the integrand in the top field. A
 * refused level ends the tower; its case has no integrand. */
function nested(name: string, levels: G4Level[], integrand: string, deriveIntegrand = false, logOf?: string, weight = '1'): TowerCase {
  const ctx = new ExecutionContext(limits);
  return ctx.operation(() => {
    const done: G4Level[] = [];
    for (const level of levels) {
      const P = certifiedByRoute(done, true).at(-1)!.owner, f = (t: string) => flat(ctx, P, parse(ctx, P, t, false));
      done.push(level.tag === 'fexp' ? { tag: 'fexp', arg: f(level.args![0]), args: level.args!.map(f) } : { tag: level.tag, arg: f(level.arg) });
      try { certifiedByRoute(done, true); } catch (e) {
        if (!(e instanceof Error && /not admitted/u.test(e.message))) throw e;
        return { name, h: done.length + 1, tags: done.map(l => l.tag).join(','), args: argsOf(done), integrand: '-' };
      }
    }
    const F = certifiedByRoute(done, true).at(-1)!.owner;
    if (integrand === '-') throw new Error(`${name}: admission accepted a tower meant to be refused`);
    const f = (text: string) => flat(ctx, F, parse(ctx, F, text, false));
    const e = !deriveIntegrand ? f(integrand) : logOf ? `d:${f(integrand)}&${f(logOf)}&${weight}` : `d:${f(integrand)}`;
    return { name, h: done.length + 1, tags: done.map(l => l.tag).join(',') || '-', args: argsOf(done), integrand: e };
  });
}
const argsOf = (levels: G4Level[]) => levels.map(l => (l.tag === 'fexp' ? l.args!.join('&') : l.arg)).join(';') || '-';

// The families (nested text; x = {0|1}/{1} over Q(x), t = {0|1}/{1} over the level below).
const x = '{0|1}/{1}', t = '{0|1}/{1}', overX = '{1}/{0|1}';
const L: G4Level = { tag: 'flog', arg: x }, E: G4Level = { tag: 'fexp', arg: x, args: [x] };
const LLL: G4Level[] = [L, { tag: 'slog', arg: t }, { tag: 'slog', arg: t }];
cases.push(
  // log log log x: (log log log x)′ = 1/(x·log x·log log x), and ∫ log log log x.
  nested('family:log-log-log:derivative', LLL, `{{1}/{0|{0|${x}}/{1}}}/{1}`),
  nested('family:log-log-log:itself', LLL, t),
  nested('family:log-log-log:quotient', LLL, `{{${overX}}/{0|1}}/{0|1}`),
  // log(1 + e^x): its own derivative e^x/(1 + e^x), ∫ log(1 + e^x) (dilogarithm), and log(1 + e^x)·e^x/(1 + e^x).
  nested('family:log-over-exp:derivative', [E, { tag: 'slog', arg: '{1|1}/{1}' }], '{{0|1}/{1|1}}/{1}'),
  nested('family:log-over-exp:itself', [E, { tag: 'slog', arg: '{1|1}/{1}' }], t),
  nested('family:log-over-exp:square', [E, { tag: 'slog', arg: '{1|1}/{1}' }], `{0|{0|1}/{1|1}}/{1}`),
  // exp(e^x): e^x·exp(e^x) (elementary) and exp(e^x) (not).
  nested('family:exp-over-exp:derivative', [E, { tag: 'sexp', arg: t }], `{0|${t}}/{1}`),
  nested('family:exp-over-exp:itself', [E, { tag: 'sexp', arg: t }], t),
  // exp((log x)²) over log x: 2·log(x)/x·exp((log x)²) (elementary) and exp((log x)²) (not).
  nested('family:exp-over-log:derivative', [L, { tag: 'sexp', arg: '{0|0|1}/{1}' }], `{0|{0|{2}/{0|1}}/{1}}/{1}`),
  nested('family:exp-over-log:itself', [L, { tag: 'sexp', arg: '{0|0|1}/{1}' }], t),
  // The recursive routes: log x and e^x admitted recursively, and log(x + 1) over them.
  nested('family:recursive-log', [{ tag: 'rlog', arg: x }], `{${overX}}/{0|1}`),
  nested('family:recursive-exp', [{ tag: 'rexp', arg: x }], `{0|${x}}/{1}`),
  nested('family:recursive-mixed', [{ tag: 'rexp', arg: x }, { tag: 'rlog', arg: '{1|1}/{1}' }], `{0|{0|1}/{1|1}}/{1}`),
  // A primitive level (arctan x as ∫ 1/(1 + x²)): admitted, but the decision takes logarithms and exponentials only.
  nested('family:primitive-level', [{ tag: 'prim', arg: '{1}/{1|0|1}' }], t),
  // Towers that admission must refuse: exp(log x) = x, log(e^x) = x, log((log x)²) = 2·log log x, log(2·log x) (a new
  // constant log 2), e^2 (a constant), and ∫ 1/x as a primitive over log x.
  nested('family:refused:exp-of-log', [L, { tag: 'sexp', arg: t }], '-'),
  nested('family:refused:log-of-exp', [E, { tag: 'slog', arg: t }], '-'),
  nested('family:refused:log-of-square', [L, { tag: 'slog', arg: t }, { tag: 'slog', arg: '{{0|0|1}/{1}}/{1}' }], '-'),
  nested('family:refused:log-of-double', [L, { tag: 'slog', arg: t }, { tag: 'slog', arg: '{{0|2}/{1}}/{1}' }], '-'),
  nested('family:refused:constant-exp', [{ tag: 'fexp', arg: '2', args: ['2'] }], '-'),
  nested('family:refused:primitive-of-log', [L, { tag: 'prim', arg: `{${overX}}/{1}` }], '-'),
);

// 100 seeded towers (mulberry32, seed 20261204).
let s = 20261204;
const next = () => { s = (s + 0x6d2b79f5) >>> 0; let r = s; r = Math.imul(r ^ (r >>> 15), r | 1); r ^= r + Math.imul(r ^ (r >>> 7), r | 61); return ((r ^ (r >>> 14)) >>> 0) / 4294967296; };
const pick = <T>(xs: readonly T[]): T => xs[Math.floor(next() * xs.length)];
const small = () => pick(['1', '2', '-1', '3', '-2', '1/2']);
/** A small random element of the field of height h (nested text) of degree at least `least` in the top variable;
 * `simple` keeps coefficients below constant or x. */
function element(h: number, degree: number, simple = false, least = 0): string {
  if (h === 0) return small();
  const d = least + Math.floor(next() * (degree - least + 1)), num: string[] = [];
  for (let i = 0; i <= d; i++) {
    const r = next();
    num.push(i === d ? (simple || h === 1 ? small() : element(h - 1, 1, true)) : r < 0.35 ? '0' : simple || h === 1 ? small() : element(h - 1, 1, true));
  }
  const r = next(), den = r < 0.6 ? ['1'] : r < 0.8 ? ['0', '1'] : [small(), '1'];
  return `{${num.join('|')}}/{${den.join('|')}}`;
}
/** A nonconstant argument (a polynomial in the top variable of degree 1 or 2 with small constant coefficients) and its
 * double, for a first-level exponential's batch. */
function argument(): [string, string] {
  const d = 1 + Math.floor(next() * 2), cs = [...Array.from({ length: d }, () => (next() < 0.4 ? '0' : small())), small()];
  const twice = (c: string) => { const [n, q] = c.split('/'); return q === '2' ? n : `${2 * Number(n)}`; };
  return [`{${cs.join('|')}}/{1}`, `{${cs.map(twice).join('|')}}/{1}`];
}
for (let i = 0; i < 100; i++) {
  const height = i < 40 ? 2 : i < 80 ? 3 : 4, levels: G4Level[] = [];
  for (let k = 1; k < height; k++) {
    const tag = pick(k === 1 ? ['flog', 'fexp', 'slog', 'sexp', 'rlog', 'rexp'] as const : ['slog', 'sexp', 'rlog', 'rexp'] as const);
    const [arg, twice] = argument();
    levels.push(tag === 'fexp' ? { tag, arg, args: next() < 0.3 ? [arg, twice] : [arg] } : { tag, arg });
  }
  const known = i % 2 === 0, name = `seed:${String(i + 1).padStart(3, '0')}:${known ? 'derivative' : 'random'}`;
  const top = height >= 3 ? 1 : 2;
  if (known) {
    const withLog = next() < 0.5;
    cases.push(nested(withLog ? `${name}+log` : name, levels, element(height, top, false, 1), true, withLog ? argument()[0] : undefined, small()));
  } else cases.push(nested(name, levels, element(height, top)));
}

writeFileSync(out, `${JSON.stringify(cases, null, 1)}\n`);
const refused = cases.filter(k => k.integrand === '-').length;
console.log(`${cases.length} tower cases written to ${out} (${cases.filter(k => k.name.startsWith('g4b:')).length} from g4b.tsv, ${cases.filter(k => k.name.startsWith('family:')).length} families, ${cases.filter(k => k.name.startsWith('seed:')).length} seeded; ${refused} refused by admission)`);
