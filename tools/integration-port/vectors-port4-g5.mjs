// PORT4 G5 differential vectors: TypeScript's own answers for Cantor's and the balanced divisor arithmetic over Q and
// number fields, from two sources (no TypeScript runs here): G0's capture of the frozen kernel's tests (answers kept
// there) and the G5 referee (TypeScript answering once each case built from the kernel's tests, the papers read for
// G5 and Gemini's review, with every proof object, its steps included, and its function factors).
// crates/rezanova-integration/tests/vectors_port4_g5.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g5.mjs .task_tmp/port4-g0/capture/by-gate/G5.jsonl \
//     .task_tmp/port4-g5/referee crates/rezanova-integration/tests/vectors
// writes port4-g5.jsonl. One JSON object per line, distinct lines only:
// - k: the call (cantordomain, cantorpair, cantoradd, cantormultiple, balanceddomain, balanceddivisor, balancedadd,
//   balancedinverse, balancedmultiple), or adapter (TypeScript's closure table over a polynomial ring, which Rust's
//   generic arithmetic replaces);
// - a tower is {base: Q, levels: [{v, rel}]}, bottom first; a value at height 0 is "n/d", above it the array of its
//   representative's coefficients one height below; a polynomial is an array of values, constant first;
// - the curve is y² = h in the variable var; root is the supplied square root of a balanced model's leading
//   coefficient; a Cantor pair is [u, v], a balanced divisor [u, v, n]; e is a multiple's coefficient;
// - limits: [work, allocation]; out: {ok: …} or {err: [code, reason]}, the answer in the shape the referee writes it
//   (pairs {u, v, q}, Bézout identities {g, s, t}, function factors [p | y, polynomial, exponent]).
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';

const [captured, refereeDir, outDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g5.mjs <G5.jsonl> <referee dir> <out dir>');

const KIND = {
  'hyperelliptic-cantor:constructCantorDomain': 'cantordomain',
  'hyperelliptic-balanced:constructBalancedDomain': 'balanceddomain',
  'hyperelliptic-balanced:constructBalancedDomainWithin': 'balanceddomain',
  'hyperelliptic-cantor:cantorPolynomialArithmetic': 'adapter',
};
const rationalText = (q) => (q[1] === '1' ? q[0] : `${q[0]}/${q[1]}`);

// One captured call in the simple format.
function fromCapture(r) {
  const k = KIND[r.fn];
  if (!k) return null;
  const ctx = r.args.find((a) => a?.$ctx)?.$ctx;
  const limits = ctx ? [Number(ctx.work), Number(ctx.allocation)] : null;
  if (k === 'adapter') return { k, fn: r.fn, limits };
  const fields = r.fields;
  // The height of a field index, and the tower under a polynomial ring.
  const height = (i) => (fields[i].k === 'alg' ? height(fields[i].p) + 1 : 0);
  const value = (v, h) => (h === 0 ? rationalText(v.$q) : v.r.c.map((x) => value(x, h - 1)));
  const levels = (i) => {
    const f = fields[i];
    if (f.k === 'Q') return [];
    if (f.k !== 'alg') throw new Error(`field ${f.k}`);
    return [...levels(f.p), { v: fields[f.r].v, rel: f.rel.c.map((x) => value(x, height(f.p))) }];
  };
  const ringIndex = r.args[1].$f;
  const ring = fields[ringIndex];
  const H = height(ring.d);
  const poly = (p) => p.c.map((x) => value(x, H));
  const v = { k, tower: { base: 'Q', levels: levels(ring.d) }, var: ring.v, h: poly(r.args[2]), limits };
  if (k === 'balanceddomain') v.root = value(r.args[3], H);
  if (r.out.err) return { ...v, out: { err: Array.isArray(r.out.err) ? r.out.err : [r.out.err.code ?? r.out.err.name, r.out.err.reason] } };
  const d = r.out.ok.$o;
  const bez = (b) => ({ g: poly(b.$o.gcd), s: poly(b.$o.s), t: poly(b.$o.t) });
  const ok =
    k === 'cantordomain'
      ? { genus: d.genus, squareFree: bez(d.squareFree) }
      : { genus: d.genus, plus: poly(d.plus), minus: poly(d.minus), infinityRemainder: poly(d.infinityRemainder), squareFree: bez(d.squareFree) };
  return { ...v, out: { ok } };
}

const lines = new Map();
const counts = {};
function keep(vec, source) {
  if (!vec) return;
  const text = JSON.stringify(vec);
  const key = createHash('sha1').update(text).digest('base64');
  if (!lines.has(key)) lines.set(key, text);
  counts[`${vec.k}:${source}`] = (counts[`${vec.k}:${source}`] ?? 0) + 1;
}
for (const l of readFileSync(captured, 'utf8').split('\n').filter(Boolean)) keep(fromCapture(JSON.parse(l)), 'capture');
const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
const answers = new Map(readFileSync(`${refereeDir}/answers.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)).map((a) => [a.i, a]));
cases.forEach((c, i) => {
  const a = answers.get(i);
  if (!a) throw new Error(`referee case ${i} has no answer`);
  const { k, tower, var: x, h, ...rest } = c;
  keep({ k, tower, var: x, h, ...rest, limits: [20000000000, 1000000000000], out: a.out ?? { err: ['resource-limit', a.stop] } }, 'referee');
});
writeFileSync(`${outDir}/port4-g5.jsonl`, [...lines.values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g5', lines.size);
