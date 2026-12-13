// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// A bound tree as the MathJSON the Equation core reads (`readRelations`, `readFormula`), W0B-1 WIRING1
// (docs/architecture/equation/w0b1-wiring1-spec.md §3); grown from the seam-1 converter (W0A-4 part 4c-2). Each node
// maps to a head the core knows, with the input language's meanings: a plain log is the natural log, log₁₀ is Log with
// base 10, lg and lb are Lg and Lb, x° is x·π/180, D°M′S″ is a rational times π. `let` names are written out where
// they are used. What the core cannot hold is a refusal at the node that needs it; nothing is guessed or dropped.
import { markMath } from '../../input-language/text';
import type { At, BoundProblem, Node, Symbol } from '../../input-language/contract';
import { symbolName, Unnamable } from './names';

/** Where a tree's positions point: its row and field. */
export interface Place { readonly row: number; readonly field: At['field'] }

/** A node the solver cannot take, with its place and a sentence for the user. */
export class Refusal extends Error {
  readonly at: At;
  constructor(at: At, message: string) { super(message); this.at = at; }
}

/** `let name(params) = body`, as the binder bound it. */
export interface LetDef { readonly row: number; readonly params: readonly number[]; readonly body: Node }

/** Mathematical constants with a head of their own in the core. */
const MATH_CONSTANTS: Readonly<Record<string, string>> = { pi: 'Pi', 'euler-e': 'ExponentialE', 'imaginary-i': 'ImaginaryUnit' };
/**
 * Physical constants, kept as a name in the answer with the assumption name > 0 (user decision, 2026-12-05). Every one
 * is positive; a constant added to the registry must be classified here before the page will solve with it (a test
 * checks the registry against this list).
 */
export const POSITIVE_CONSTANTS: ReadonlySet<string> = new Set([
  'elementary-charge', 'boltzmann', 'speed-of-light', 'planck', 'reduced-planck', 'avogadro', 'gas-constant', 'faraday',
  'gravitational', 'electron-mass', 'vacuum-permittivity', 'vacuum-permeability',
]);
/** Built-ins of one argument whose MathJSON head the core reads. */
const FUNCTIONS: Readonly<Record<string, string>> = {
  sin: 'Sin', cos: 'Cos', tan: 'Tan', cot: 'Cot', sec: 'Sec', csc: 'Csc', arcsin: 'Arcsin', arccos: 'Arccos', arctan: 'Arctan',
  sinh: 'Sinh', cosh: 'Cosh', tanh: 'Tanh', exp: 'Exp', ln: 'Ln', lg: 'Lg', lb: 'Lb',
};
export const RELATION_HEADS: Readonly<Record<string, string>> = { eq: 'Equal', ne: 'NotEqual', lt: 'Less', le: 'LessEqual', gt: 'Greater', ge: 'GreaterEqual' };
/** Built-ins the solver lacks, named for the user (their LaTeX display would read badly in a sentence). */
const BUILTIN_NAMES: Readonly<Record<string, string>> = {
  re: 'Re (the real part)', im: 'Im (the imaginary part)', conj: 'conj (the conjugate)', arg: 'arg (the argument)',
};
const builtinName = (id: string) => BUILTIN_NAMES[id] ?? id;
/** Kinds the page cannot solve yet, in plain words (no phase or gate names: PAGE-FIX). */
const LATER: Readonly<Record<string, string>> = {
  function: 'Functions (ODEs) are not solved yet: they come in a later update.',
  sequence: 'Sequences (recurrences) are not solved yet: they come in a later update.',
  matrix: 'Matrices are not solved yet: they come in a later version.',
  field: 'Fields are not solved yet: they come in a later version.',
};
/** Nodes a written-out problem may hold at most (nested `let`s can multiply). */
const MAX_NODES = 200_000;

export interface ConvertContext {
  readonly problem: BoundProblem;
  readonly lets: ReadonlyMap<number, LetDef>;
  /** Solver names met while converting (free names, quantified names and physical constants). */
  readonly names: Set<string>;
  /** Physical constants met (by meaning id), with their solver names. */
  readonly constants: Map<string, string>;
  nodes: number;
}

export function newContext(problem: BoundProblem, lets: ReadonlyMap<number, LetDef>): ConvertContext {
  return { problem, lets, names: new Set(), constants: new Map(), nodes: 0 };
}

type Slot = { readonly slot: string; readonly value: Node };
type Operand = { readonly op: string; readonly operand: Node };
const number = (text: string): unknown => ({ num: text });
const degrees = (x: unknown): unknown => ['Multiply', x, ['Divide', 'Pi', 180]];

/** The solver name of a symbol, or a refusal at `at`. */
export function nameOf(s: Symbol, at: At): string {
  try {
    return symbolName(s.key);
  } catch (e) {
    if (e instanceof Unnamable) throw new Refusal(at, `${markMath(s.display)} cannot be solved for yet (${e.message}).`);
    throw e;
  }
}

/** The solver name of a physical constant: the name the problem gave it (q for the elementary charge). */
export function constantName(s: Symbol, at: At): string {
  try {
    return symbolName(s.display);
  } catch (e) {
    if (e instanceof Unnamable) throw new Refusal(at, `${markMath(s.display)} cannot be used as a name for a constant yet (${e.message}).`);
    throw e;
  }
}

/** One tree at `place`, with `env` holding the values of a `let`'s parameters. Recursive: bound trees nest at most the binder's MAX_DEPTH per `let`. */
export function convert(ctx: ConvertContext, root: Node, place: Place, env: ReadonlyMap<number, unknown> = new Map(), expanding: ReadonlySet<number> = new Set()): unknown {
  const p = ctx.problem;
  const at = (node: Node): At => ({ row: place.row, field: place.field, start: node.at[0], end: node.at[1] });
  const refuse = (node: Node, message: string): never => { throw new Refusal(at(node), message); };

  const expand = (node: Node, id: number, args: readonly unknown[]): unknown => {
    const def = ctx.lets.get(id) ?? refuse(node, 'This let has no definition.');
    if (expanding.has(id)) refuse(node, 'A let cannot use itself.');
    if (args.length !== def.params.length) refuse(node, `${markMath(p.symbols[id]?.display ?? '') || 'This let'} takes ${def.params.length} argument${def.params.length === 1 ? '' : 's'}.`);
    const inner = new Map(def.params.map((param, i) => [param, args[i]] as const));
    return convert(ctx, def.body, { row: def.row, field: 'main' }, inner, new Set([...expanding, id]));
  };

  const symbol = (node: Node): unknown => {
    const id = node.id as number;
    if (env.has(id)) return env.get(id);
    const s = p.symbols[id] ?? refuse(node, 'This name is not bound.');
    switch (s.kind.k) {
      case 'constant': {
        const head = MATH_CONSTANTS[s.kind.id];
        if (head) return head;
        if (!POSITIVE_CONSTANTS.has(s.kind.id)) return refuse(node, `${markMath(s.display)} (${s.kind.id}) is not a constant the solver can use yet.`);
        const name = constantName(s, at(node));
        ctx.names.add(name);
        ctx.constants.set(s.kind.id, name);
        return name;
      }
      case 'var': case 'param': case 'free': case 'independent': case 'local': case 'index': {
        const name = nameOf(s, at(node));
        ctx.names.add(name);
        return name;
      }
      case 'let':
        if (s.kind.arity !== 0) return refuse(node, `${markMath(s.display)} needs its arguments.`);
        return expand(node, id, []);
      case 'builtin': return refuse(node, `${builtinName(s.kind.id)} needs an argument.`);
      default: return refuse(node, LATER[s.kind.k] ?? `A ${s.kind.k} cannot be solved yet.`);
    }
  };

  const apply = (node: Node): unknown => {
    const head = p.symbols[node.head as number] ?? refuse(node, 'This function is not bound.');
    const args = node.args as Node[], slots = node.slots as Slot[];
    if (head.kind.k === 'let') {
      if (slots.length) refuse(node, `${markMath(head.display)} takes no ${slots[0].slot}.`);
      return expand(node, node.head as number, args.map(go));
    }
    if (head.kind.k !== 'builtin') return refuse(node, LATER[head.kind.k] ?? `${markMath(head.display)} cannot be applied here.`);
    const id = head.kind.id;
    if (args.length !== 1) return refuse(node, `${builtinName(id)} of ${args.length} arguments is not solved yet.`);
    const arg = go(args[0]);
    const base = slots.find(s => s.slot === 'base'), branch = slots.find(s => s.slot === 'branch');
    if (slots.some(s => s !== base && s !== branch)) return refuse(node, `${builtinName(id)} with a ${slots[0].slot} is not solved yet.`);
    if (id === 'log') return base ? ['Log', arg, go(base.value)] : ['Ln', arg];
    if (id === 'lambert-w') return branch ? ['LambertW', arg, go(branch.value)] : ['LambertW', arg];
    if (base || branch) return refuse(node, `${builtinName(id)} with a slot is not solved yet.`);
    const name = FUNCTIONS[id];
    return name ? [name, arg] : refuse(node, `${builtinName(id)} is not solved yet.`);
  };

  const infix = (node: Node): unknown => {
    const first = go(node.first as Node), rest = node.rest as Operand[];
    const ops = rest.map(r => r.op);
    if (ops.every(op => op in RELATION_HEADS)) {
      const sides = [first, ...rest.map(r => go(r.operand))];
      if (ops.every(op => op === ops[0])) return [RELATION_HEADS[ops[0]], ...sides];
      return ['And', ...ops.map((op, i) => [RELATION_HEADS[op], sides[i], sides[i + 1]])];
    }
    if (ops.every(op => op === 'add' || op === 'sub')) return ['Add', first, ...rest.map(r => (r.op === 'add' ? go(r.operand) : ['Negate', go(r.operand)]))];
    if (ops.every(op => ['cdot', 'times', 'star', 'slash', 'div'].includes(op))) {
      return rest.reduce<unknown>((acc, r) => [r.op === 'slash' || r.op === 'div' ? 'Divide' : 'Multiply', acc, go(r.operand)], first);
    }
    if (ops.every(op => op === 'and')) return ['And', first, ...rest.map(r => go(r.operand))];
    if (ops.every(op => op === 'or')) return ['Or', first, ...rest.map(r => go(r.operand))];
    const other = ops.find(op => !['add', 'sub', 'cdot', 'times', 'star', 'slash', 'div', 'and', 'or'].includes(op) && !(op in RELATION_HEADS));
    if (other === 'unc') return refuse(node, 'Uncertainties are read from the units wave (U1) on.');
    return refuse(node, other ? `The operator ${other} is not supported by the solver yet.` : 'These operators cannot be mixed in one expression; add brackets.');
  };

  /** ∀x and ∃x, with a condition x ∈ ℝ at most (the core's quantifiers range over ℝ). */
  const quant = (node: Node): unknown => {
    const local = p.symbols[node.local as number] ?? refuse(node, 'This quantifier has no variable.');
    const name = nameOf(local, at(node));
    ctx.names.add(name);
    const head = node.op === 'forall' ? 'ForAll' : 'Exists';
    const c = node.condition as Node | null;
    if (c === null) return [head, name, go(node.body as Node)];
    const rest = c.k === 'infix' ? (c.rest as Operand[]) : [];
    const set = rest.length === 1 && rest[0].op === 'in' ? rest[0].operand : undefined;
    const reals = set?.k === 'sym' && p.symbols[set.id as number]?.kind.k === 'constant' && (p.symbols[set.id as number].kind as { id: string }).id === 'reals';
    return reals ? [head, ['Element', name, 'RealNumbers'], go(node.body as Node)] : refuse(c, 'A quantifier can range over ℝ only.');
  };

  const go = (node: Node): unknown => {
    if (++ctx.nodes > MAX_NODES) refuse(node, 'This problem is too large once its let rows are written out.');
    switch (node.k) {
      case 'num': return number(node.value as string);
      case 'dms': {
        const part = (key: string, scale: number) => (node[key] === null ? [] : [['Divide', number(node[key] as string), scale]]);
        return degrees(['Add', ...part('deg', 1), ...part('min', 60), ...part('sec', 3600)]);
      }
      case 'sym': return symbol(node);
      case 'apply': return apply(node);
      case 'product': return ['Multiply', ...(node.factors as Node[]).map(go)];
      case 'power': return ['Power', go(node.base as Node), go(node.exponent as Node)];
      case 'infix': return infix(node);
      case 'prefix':
        switch (node.op) {
          case 'neg': return ['Negate', go(node.operand as Node)];
          case 'plus': return go(node.operand as Node);
          case 'not': return ['Not', go(node.operand as Node)];
          default: return refuse(node, `The sign ${String(node.op)} is not supported by the solver yet.`);
        }
      case 'postfix':
        switch (node.op) {
          case 'degree': return degrees(go(node.operand as Node));
          case 'percent': return ['Divide', go(node.operand as Node), 100];
          default: return refuse(node, `${String(node.op)} is not supported by the solver yet.`);
        }
      case 'frac': return ['Divide', go(node.numerator as Node), go(node.denominator as Node)];
      case 'root': return node.index === null ? ['Sqrt', go(node.radicand as Node)] : ['Root', go(node.radicand as Node), go(node.index as Node)];
      case 'group':
        if (['paren', 'bracket', 'brace', 'invisible'].includes(node.open as string)) return go(node.body as Node);
        return refuse(node, 'This kind of bracket is not supported by the solver yet.');
      case 'abs': return ['Abs', go(node.body as Node)];
      case 'quant': return quant(node);
      case 'unit': return refuse(node, 'Units are read from the units wave (U1) on.');
      case 'invalid': return refuse(node, 'This part could not be read.');
      default: return refuse(node, `${describe(node.k)} cannot be solved yet.`);
    }
  };
  return go(root);
}

const KIND_NAMES: Readonly<Record<string, string>> = {
  bigOp: 'A sum, product or integral', derivative: 'A derivative', diff: 'A derivative', differential: 'A differential',
  fracDeriv: 'A fractional derivative', nabla: 'The nabla operator', binom: 'A binomial coefficient', interval: 'An interval',
  norm: 'A norm', accent: 'An accented expression', oneSided: 'A one-sided limit', restricted: 'A restriction', entry: 'A matrix entry',
};
const describe = (k: string) => KIND_NAMES[k] ?? `This construct (${k})`;
