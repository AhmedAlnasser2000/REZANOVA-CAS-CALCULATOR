// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// A bound tree (contract version 1) as the MathJSON the Equation core reads (readRelations, readFormula), for the
// seam-1 comparison (W0A-4 INPUT1 part 4c-2). Each node maps to the heads the core knows, with the new language's
// meanings: a plain log is the natural log, log₁₀ is Log with base 10, lg and lb are Lg and Lb, x° is x·π/180 and
// D°M′S″ is a rational times π. Kinds the core cannot hold are `unsupported`, naming the kind; nothing is guessed.
import type { BoundProblem, Node } from '../../src/lib/input-language/contract';

export type Converted = { readonly kind: 'ok'; readonly json: unknown } | { readonly kind: 'unsupported'; readonly what: string } | { readonly kind: 'invalid'; readonly what: string };

class Stop extends Error {
  readonly result: Exclude<Converted, { kind: 'ok' }>;
  constructor(result: Exclude<Converted, { kind: 'ok' }>) { super(result.what); this.result = result; }
}
const unsupported = (what: string): never => { throw new Stop({ kind: 'unsupported', what }); };
const invalid = (what: string): never => { throw new Stop({ kind: 'invalid', what }); };

const CONSTANTS: Readonly<Record<string, string>> = { pi: 'Pi', 'euler-e': 'ExponentialE', 'imaginary-i': 'ImaginaryUnit' };
/** Built-ins of one argument whose MathJSON head the core reads. */
const FUNCTIONS: Readonly<Record<string, string>> = {
  sin: 'Sin', cos: 'Cos', tan: 'Tan', cot: 'Cot', sec: 'Sec', csc: 'Csc', arcsin: 'Arcsin', arccos: 'Arccos', arctan: 'Arctan',
  sinh: 'Sinh', cosh: 'Cosh', tanh: 'Tanh', exp: 'Exp', ln: 'Ln', lg: 'Lg', lb: 'Lb',
};
const RELATIONS: Readonly<Record<string, string>> = { eq: 'Equal', ne: 'NotEqual', lt: 'Less', le: 'LessEqual', gt: 'Greater', ge: 'GreaterEqual' };
const SYMBOL = /^[A-Za-z][A-Za-z0-9_]{0,63}$/;

/**
 * A name's MathJSON symbol, spelled as Compute Engine spells it so both readings meet in one store: x, x_1, alpha,
 * theta_0. Names Compute Engine does not spell as one symbol (styled, primed, several parts) are unsupported.
 */
export function symbolName(key: string): string {
  // A name of several letters (mass, from \mathrm{mass} or a declaration) is one symbol, as Compute Engine spells
  // \mathrm{mass}.
  if (key.includes(' ')) return /^[A-Za-z]( [A-Za-z])+$/.test(key) ? key.replace(/ /g, '') : unsupported('a name of several parts');
  if (/^(bf|cal|sf):/.test(key)) return unsupported('a styled name');
  if (key.includes("'")) return unsupported('a primed name');
  const m = /^(\\?[A-Za-z]+)(?:_\{(.*)\})?$/.exec(key);
  if (!m) return unsupported(`the name ${key}`);
  const sub = m[2] === undefined ? '' : `_${m[2].replace(/\\|\s/g, '')}`;
  const name = `${m[1].replace('\\', '')}${sub}`;
  return SYMBOL.test(name) ? name : unsupported(`the name ${key}`);
}

const number = (text: string): unknown => ({ num: text });
const degrees = (x: unknown): unknown => ['Multiply', x, ['Divide', 'Pi', 180]];

function symbol(p: BoundProblem, id: number): unknown {
  const s = p.symbols[id] ?? invalid(`no symbol ${id}`);
  switch (s.kind.k) {
    case 'constant': return CONSTANTS[s.kind.id] ?? unsupported(`the constant ${s.kind.id}`);
    case 'var': case 'param': case 'free': case 'independent': case 'local': case 'index': return symbolName(s.key);
    case 'builtin': return unsupported(`${s.kind.id} without an argument`);
    default: return unsupported(`a ${s.kind.k} symbol`);
  }
}

type Slot = { readonly slot: string; readonly value: Node };

function apply(p: BoundProblem, node: Node, go: (n: Node) => unknown): unknown {
  const head = p.symbols[node.head as number] ?? invalid('no head symbol');
  if (head.kind.k !== 'builtin') return unsupported(`a ${head.kind.k} applied`);
  const id = head.kind.id, args = node.args as Node[], slots = node.slots as Slot[];
  if (args.length !== 1) return unsupported(`${id} of ${args.length} arguments`);
  const arg = go(args[0]);
  const base = slots.find(s => s.slot === 'base'), branch = slots.find(s => s.slot === 'branch');
  if (slots.some(s => s !== base && s !== branch)) return unsupported(`${id} with a ${slots[0].slot}`);
  if (id === 'log') return base ? ['Log', arg, go(base.value)] : ['Ln', arg];
  if (id === 'lambert-w') return branch ? ['LambertW', arg, go(branch.value)] : ['LambertW', arg];
  if (base || branch) return unsupported(`${id} with a slot`);
  const name = FUNCTIONS[id];
  return name ? [name, arg] : unsupported(`the function ${id}`);
}

type Operand = { readonly op: string; readonly operand: Node };

function infix(node: Node, go: (n: Node) => unknown): unknown {
  const first = go(node.first as Node), rest = node.rest as Operand[];
  const ops = rest.map(r => r.op);
  if (ops.every(op => op in RELATIONS)) {
    const sides = [first, ...rest.map(r => go(r.operand))];
    if (ops.every(op => op === ops[0])) return [RELATIONS[ops[0]], ...sides];
    return ['And', ...ops.map((op, i) => [RELATIONS[op], sides[i], sides[i + 1]])];
  }
  if (ops.every(op => op === 'add' || op === 'sub')) return ['Add', first, ...rest.map(r => (r.op === 'add' ? go(r.operand) : ['Negate', go(r.operand)]))];
  if (ops.every(op => ['cdot', 'times', 'star', 'slash', 'div'].includes(op))) {
    return rest.reduce<unknown>((acc, r) => [r.op === 'slash' || r.op === 'div' ? 'Divide' : 'Multiply', acc, go(r.operand)], first);
  }
  if (ops.every(op => op === 'and')) return ['And', first, ...rest.map(r => go(r.operand))];
  if (ops.every(op => op === 'or')) return ['Or', first, ...rest.map(r => go(r.operand))];
  return unsupported(`the operator ${ops.find(op => !['add', 'sub', 'cdot', 'times', 'star', 'slash', 'div', 'and', 'or'].includes(op) && !(op in RELATIONS)) ?? 'mix'}`);
}

/** ∀x and ∃x, with a condition x ∈ ℝ at most (the core's quantifiers range over ℝ). */
function quant(p: BoundProblem, node: Node, go: (n: Node) => unknown): unknown {
  const name = symbolName(p.symbols[node.local as number]?.key ?? invalid('no local'));
  const head = node.op === 'forall' ? 'ForAll' : 'Exists';
  const c = node.condition as Node | null;
  if (c === null) return [head, name, go(node.body as Node)];
  const rest = c.k === 'infix' ? (c.rest as Operand[]) : [];
  const set = rest.length === 1 && rest[0].op === 'in' ? rest[0].operand : undefined;
  const reals = set?.k === 'sym' && p.symbols[set.id as number]?.kind.k === 'constant' && (p.symbols[set.id as number].kind as { id: string }).id === 'reals';
  return reals ? [head, ['Element', name, 'RealNumbers'], go(node.body as Node)] : unsupported('a quantifier condition other than ∈ ℝ');
}

/** A tree as MathJSON (recursive: bound trees nest at most the binder's MAX_DEPTH plus its wrappers). */
export function toMathJson(p: BoundProblem, root: Node): Converted {
  const go = (node: Node): unknown => {
    switch (node.k) {
      case 'num': return number(node.value as string);
      case 'dms': {
        const part = (key: string, scale: number) => (node[key] === null ? [] : [['Divide', number(node[key] as string), scale]]);
        return degrees(['Add', ...part('deg', 1), ...part('min', 60), ...part('sec', 3600)]);
      }
      case 'sym': return symbol(p, node.id as number);
      case 'apply': return apply(p, node, go);
      case 'product': return ['Multiply', ...(node.factors as Node[]).map(go)];
      case 'power': return ['Power', go(node.base as Node), go(node.exponent as Node)];
      case 'infix': return infix(node, go);
      case 'prefix':
        switch (node.op) {
          case 'neg': return ['Negate', go(node.operand as Node)];
          case 'plus': return go(node.operand as Node);
          case 'not': return ['Not', go(node.operand as Node)];
          default: return unsupported(`the prefix ${String(node.op)}`);
        }
      case 'postfix':
        switch (node.op) {
          case 'degree': return degrees(go(node.operand as Node));
          case 'percent': return ['Divide', go(node.operand as Node), 100];
          default: return unsupported(`the postfix ${String(node.op)}`);
        }
      case 'frac': return ['Divide', go(node.numerator as Node), go(node.denominator as Node)];
      case 'root': return node.index === null ? ['Sqrt', go(node.radicand as Node)] : ['Root', go(node.radicand as Node), go(node.index as Node)];
      case 'group':
        if (['paren', 'bracket', 'brace', 'invisible'].includes(node.open as string)) return go(node.body as Node);
        return unsupported(`a group in ${String(node.open)}`);
      case 'abs': return ['Abs', go(node.body as Node)];
      case 'quant': return quant(p, node, go);
      case 'invalid': return invalid('an invalid node');
      default: return unsupported(node.k);
    }
  };
  try {
    return { kind: 'ok', json: go(root) };
  } catch (e) {
    if (e instanceof Stop) return e.result;
    throw e;
  }
}
