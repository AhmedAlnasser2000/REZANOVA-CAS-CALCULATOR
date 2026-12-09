// W0C-1 PORT2b: TypeScript's Equation printer outputs, the fixture of rezanova-display's printer tests. Run with
//   vite-node tools/equation-port/printer-cases.ts
// It writes crates/rezanova-display/src/printer/equation_cases.json (the frozen referee's answers for each case).
import { writeFileSync } from 'node:fs';
import { chainRelations, printEquationMath, printRelation, printSigned, type RelationOperator } from '../../src/lib/display/printer/equation';
type J = unknown;
const opts = (o: Record<string, unknown> = {}) => ({
  ...(o.names ? { names: new Map(Object.entries(o.names as Record<string, { latex: string; text: string }>)) } : {}),
  ...(o.descendingIn ? { descendingIn: o.descendingIn } : {}),
  ...(o.constants ? { constants: new Set(o.constants as string[]) } : {}),
  ...(o.isolate ? { isolate: o.isolate } : {}),
});
const math: [J, Record<string, unknown>?][] = [
  [['Add', 'x', 1]], [['Add', -1, 'ExponentialE']], [['Add', ['Negate', 'x'], ['Multiply', -2, 'y'], 3]],
  [['Multiply', 2, 'x']], [['Multiply', 'x', 2]], [['Multiply', 2, ['Power', 3, 'x']]], [['Multiply', 'Pi', 'k']], [['Multiply', 'k', 'Pi']],
  [['Multiply', 'ImaginaryUnit', 'x', 'Pi', 2]], [['Multiply', 'b', 'a', 'B', 'A', 'x_1']], [['Divide', 'x', 2]], [['Rational', 3, 4]], [['Rational', -3, 4]], [['Rational', 3, -4]],
  [['Power', 'x', 2]], [['Power', 'x', -2]], [['Power', 'x', -1]], [['Power', 'x', ['Rational', 1, 2]]], [['Power', 'x', ['Rational', 1, 3]]], [['Power', 'x', ['Rational', 1, 4]]],
  [['Power', 'x', ['Rational', 1, 5]]], [['Power', 'x', ['Rational', 2, 3]]], [['Power', 'x', ['Rational', -1, 2]]], [['Power', 'x', ['Rational', -3, 2]]], [['Power', -2, 'x']], [['Power', ['Add', 'x', 1], 2]],
  [['Sqrt', 2]], [['Multiply', 2, ['Sqrt', 3]]], [['Root', 'x', 3]], [['Root', 'x', 'n']], [['Exp', 1]], [['Exp', 'x']], [['Exp', ['Add', 'x', 1]]], [['Ln', 'x']], [['Log', 'x', 2]], [['Log', 'x', ['Add', 'b', 1]]],
  [['Abs', ['Add', 'x', -1]]], [['LambertW', 'x']], [['LambertW', 'x', -1]], [['Sin', ['Multiply', 2, 'x']]], [['Arctan', 'x']],
  [['Negate', ['Add', 1, ['Negate', 'z']]]], [['Multiply', -1, ['Add', 1, ['Negate', 'z']], ['Rational', 1, 2]]], [['Multiply', ['Rational', -1, 2], ['Add', 'c', 'a']]],
  [['Multiply', ['Rational', 1, 14], ['Add', 6, ['Multiply', -2, ['Sqrt', 2]]]]], [['Multiply', ['Add', 'x', 1], ['Power', ['Add', 'x', 2], -1]]],
  [{ num: '123456789012345678901234567890' }], [{ num: '-5' }], [-7], ['r_1'], ['r_12'], ['alpha'], ['xy'], ['Pi'], ['ImaginaryUnit'],
  [['Add', ['Power', 'x', 2], ['Multiply', 3, 'x'], ['Power', 'x', 3], 1], { descendingIn: 'x' }], [['Multiply', 'r_1', 'Pi'], { names: { r_1: { latex: 'r_{1}', text: 'r₁' } } }],
  [['Multiply', 'Pi', 'r']], [['Multiply', 'Pi', 'ExponentialE', 'x']], [['Multiply', 2, 'Pi']], [['Multiply', 'x', ['Add', 'y', 1]]], [['Multiply', 'x', ['Multiply', -1, 'y']]],
  [['Unknown', 'x']], [2.5], [{ num: 'abc' }], [['Add']], [null], [true],
];
const relations: [J, RelationOperator, J, Record<string, unknown>?][] = [
  [['Add', 'x', -1], 'eq', 0], [0, 'gt', 'x'], [['Add', 1, ['Negate', 'a']], 'ge', 0], [['Negate', 'x'], 'gt', 0], [['Add', ['Negate', ['Power', 'c', 2]], ['Negate', ['Multiply', 'c', 'I']]], 'ge', 0],
  [['Add', ['Sqrt', 'a'], 'b'], 'gt', 0, { isolate: ['b'] }], [['Add', ['Multiply', 2, 'b'], ['Negate', 'a']], 'gt', 0, { isolate: ['b'] }], [['Add', ['Multiply', 2, 'd'], ['Multiply', -2, 'c']], 'eq', 0, { isolate: ['c', 'd'] }],
  [['Add', 'x', 'r_1'], 'lt', 0, { constants: ['r_1'] }], [['Add', ['Negate', 'x'], 'r_1'], 'lt', 0, { constants: ['r_1'] }], [['Add', 'x', 'y'], 'le', 2], [['Add', 'x', 'y'], 'ne', 0],
];
const out: unknown[] = [];
for (const [v, o] of math) out.push({ f: 'math', v, o: o ?? {}, want: printEquationMath(v as never, opts(o)) ?? null });
for (const [v, op, other, o] of relations) { const r = printRelation(v as never, op, other as never, opts(o)); out.push({ f: 'relation', v, op, other, o: o ?? {}, want: r ? { latex: r.latex, text: r.text, op: r.op, left: JSON.stringify(r.leftJson), right: JSON.stringify(r.rightJson) } : null }); }
for (const v of [['Negate', 'x'], ['Add', 'x', 1], -3, ['Multiply', -2, 'x'], ['Unknown']] as J[]) { const s = printSigned(v as never); out.push({ f: 'signed', v, want: s ? { negative: s.negative, latex: s.magnitude.latex, text: s.magnitude.text } : null }); }
const lo = printRelation('x' as never, 'ge', 1 as never)!, hi = printRelation('x' as never, 'lt', 3 as never)!, other = printRelation('y' as never, 'lt', 3 as never)!;
out.push({ f: 'chain', want: [chainRelations(lo, hi) ?? null, chainRelations(lo, other) ?? null, chainRelations(hi, lo) ?? null] });
writeFileSync('crates/rezanova-display/src/printer/equation_cases.json', `${JSON.stringify(out, null, 0)}\n`);
