// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// A bound problem as today's solver input (W0B-1 WIRING1, docs/architecture/equation/w0b1-wiring1-spec.md §3, user
// decision 2026-12-05 "map what the solver has"):
// - a math row is a relation row (or a logic formula with ∧, ∨, ¬, ∀, ∃);
// - `var` names are the automatic unknowns; their guards and `where` conditions are rows of the problem;
// - `param` names are parameters; their guards and `where` conditions are assumption rows;
// - a physical constant is a name kept in the answer, assumed positive; π, e and i are the core's constants;
// - `let` names are written out where they are used;
// - `function`, `sequence` and `index` rows are typed refusals naming the phase that brings them.
// Every refusal carries its place, so the page can point at it.
import { markMath } from '../../input-language/text';
import type { At, BoundProblem, Node, Row } from '../../input-language/contract';
import { autoTargets, logicLeaves, RowError, RELATIONS, type ParsedRow, type RelationSign } from '../rows';
import { convert, nameOf, newContext, RELATION_HEADS, Refusal, type ConvertContext, type LetDef, type Place } from './convert';

/** One solver row: a relation row, with the page row it came from. */
export type EquationRow = Extract<ParsedRow, { kind: 'relation' }> & {
  /** The page row (a declaration's rows point at the declaration). */
  readonly source: number;
  /** Written from a declaration (a guard, a `where` condition, a constant's sign), not typed as a row. */
  readonly declared?: true;
};

export interface BridgeRefusal { readonly at: At; readonly message: string }

export interface LoweredProblem {
  /** The solver's rows, in page order; complete only when `refusals` is empty. */
  readonly rows: readonly EquationRow[];
  readonly refusals: readonly BridgeRefusal[];
  /** The declared unknowns (`var`), as solver names. */
  readonly targets: readonly string[];
  /** Undeclared free names, the only ones the page may pick as unknowns automatically. */
  readonly candidates: readonly string[];
}

const LATER_ROWS: Readonly<Record<string, string>> = {
  function: '`function` rows are not solved yet: ODEs come in a later update.',
  sequence: '`sequence` rows are not solved yet: recurrences come in a later update.',
  index: '`index` rows are not solved yet: sums come with recurrences, in a later update.',
};
const SET_LATEX: Readonly<Record<string, string>> = { C: '\\mathbb{C}', Q: '\\mathbb{Q}', Z: '\\mathbb{Z}', N0: '\\mathbb{N}_0', N1: '\\mathbb{N}_{\\ge 1}' };

/** The parameters of each `let`: the row's first `arity` local symbols, which the binder creates in the head's order. */
function letDefs(p: BoundProblem): Map<number, LetDef> {
  const defs = new Map<number, LetDef>();
  p.rows.forEach((row, r) => {
    if (row.kind !== 'decl' || row.keyword !== 'let' || row.value === null) return;
    const id = row.symbols[0], s = p.symbols[id];
    if (s?.kind.k !== 'let') return;
    const arity = s.kind.arity;
    const params = p.symbols.filter(t => t.kind.k === 'local' && t.origin.k === 'local' && (t.origin as unknown as { row: number }).row === r).map(t => t.id).sort((a, b) => a - b).slice(0, arity);
    defs.set(id, { row: r, params, body: row.value });
  });
  return defs;
}

/** A converted relation's leaves, bound names and signs, as the old reader shaped them. */
function relationRow(json: unknown, names: Set<string>, tree: Node, place: Place, source: number, declared: boolean): EquationRow {
  let shaped: ReturnType<typeof logicLeaves>;
  try {
    shaped = logicLeaves(json);
  } catch (e) {
    if (e instanceof RowError) throw new Refusal(whole(tree, place), e.message);
    throw e;
  }
  const signs = shaped.leaves.map(l => (Array.isArray(l) && typeof l[0] === 'string' ? RELATIONS[l[0]] : undefined));
  if (signs.some(s => s === undefined)) throw new Refusal(whole(tree, place), 'Add a relation sign: =, ≠, <, ≤, > or ≥.');
  const symbols = [...names].filter(n => !shaped.bound.includes(n)).sort();
  const base = { kind: 'relation' as const, json, symbols, signs: signs as RelationSign[], source, ...(declared ? { declared: true as const } : {}) };
  return shaped.logic ? { ...base, logic: true, bound: shaped.bound } : base;
}

const whole = (tree: Node, place: Place): At => ({ row: place.row, field: place.field, start: tree.at[0], end: tree.at[1] });
const rowStart = (row: number): At => ({ row, field: 'main', start: 0, end: 0 });

/** Converts `tree` at `place`, collecting its names; refusals go to `refusals`. */
function lowerTree(ctx: ConvertContext, tree: Node, place: Place, source: number, declared: boolean, refusals: BridgeRefusal[]): EquationRow | undefined {
  ctx.names.clear();
  try {
    const json = convert(ctx, tree, place);
    return relationRow(json, new Set(ctx.names), tree, place, source, declared);
  } catch (e) {
    if (e instanceof Refusal) { refusals.push({ at: e.at, message: e.message }); return undefined; }
    throw e;
  }
}

/** A guard `name op value` as a relation tree's MathJSON row. */
function guardRows(ctx: ConvertContext, row: Extract<Row, { kind: 'decl' }>, r: number, refusals: BridgeRefusal[]): EquationRow[] {
  const out: EquationRow[] = [];
  for (const id of row.symbols) {
    const s = ctx.problem.symbols[id];
    if (!s) continue;
    for (const g of s.guards as readonly { k: string; op?: string; domain?: string; value?: Node }[]) {
      if (g.k === 'in') {
        if (g.domain !== 'R') refusals.push({ at: rowStart(r), message: `${markMath(`${s.display} \\in ${SET_LATEX[g.domain ?? ''] ?? g.domain}`)}: only real names (ℝ) can be solved yet.` });
        continue;
      }
      const head = RELATION_HEADS[g.op ?? ''], value = g.value;
      if (!head || !value) continue;
      ctx.names.clear();
      try {
        const place: Place = { row: r, field: 'main' };
        const name = nameOf(s, whole(value, place));
        const json = [head, name, convert(ctx, value, place)];
        ctx.names.add(name);
        out.push(relationRow(json, new Set(ctx.names), value, place, r, true));
      } catch (e) {
        if (e instanceof Refusal) refusals.push({ at: e.at, message: e.message });
        else throw e;
      }
    }
  }
  return out;
}

export function lowerProblem(p: BoundProblem): LoweredProblem {
  const ctx = newContext(p, letDefs(p));
  const rows: EquationRow[] = [], declaredRows: EquationRow[] = [], refusals: BridgeRefusal[] = [];
  p.rows.forEach((row, r) => {
    if (row.kind === 'math') {
      const lowered = lowerTree(ctx, row.tree, { row: r, field: 'main' }, r, false, refusals);
      if (lowered) rows.push(lowered);
      return;
    }
    if (row.kind !== 'decl') return; // empty rows; unreadable rows carry the binder's own error
    const later = LATER_ROWS[row.keyword];
    if (later) { refusals.push({ at: rowStart(r), message: later }); return; }
    if (row.keyword === 'var' || row.keyword === 'param') {
      declaredRows.push(...guardRows(ctx, row, r, refusals));
      for (const c of row.conditions) {
        const lowered = lowerTree(ctx, c, { row: r, field: 'where' }, r, true, refusals);
        if (lowered) declaredRows.push(lowered);
      }
    }
    // `constant` rows add their sign below, once the constant is known to be used; `let` rows are written out at use.
  });
  // The names the typed rows use; a declaration's rows join only when all their names are used there (an unused
  // declaration is the binder's warning, not a problem for the solver).
  const used = new Set(rows.flatMap(r => r.symbols));
  const kept = declaredRows.filter(d => d.symbols.every(n => used.has(n)));
  const constantRows: EquationRow[] = [];
  for (const [id, name] of ctx.constants) {
    if (!used.has(name)) continue;
    // The `constant` row that names it, else the first row that uses it (a meaning token).
    const declaredAt = p.rows.findIndex(row => row.kind === 'decl' && row.keyword === 'constant' && row.symbols.some(s => p.symbols[s]?.kind.k === 'constant' && (p.symbols[s].kind as { id: string }).id === id));
    const source = declaredAt >= 0 ? declaredAt : (rows.find(r => r.symbols.includes(name))?.source ?? 0);
    constantRows.push({ kind: 'relation', json: ['Greater', name, 0], symbols: [name], signs: ['order'], source, declared: true });
  }
  const named = (ids: readonly number[]) => ids.flatMap(id => {
    const s = p.symbols[id];
    if (!s || (s.kind.k !== 'var' && s.kind.k !== 'free')) return [];
    try { return [nameOf(s, rowStart(0))]; } catch { return []; }
  });
  return {
    rows: [...rows, ...kept, ...constantRows].sort((a, b) => a.source - b.source),
    refusals,
    targets: named(p.targets),
    candidates: named(p.free).sort(),
  };
}

/**
 * The automatic unknowns: the declared `var` names; without any, the old rule (one name per equation row, x, y, z, t
 * first) over the undeclared free names only, so parameters and constants are never picked (language spec §5).
 */
export function automaticTargets(l: LoweredProblem): string[] {
  if (l.targets.length > 0) return [...l.targets];
  const candidates = new Set(l.candidates);
  return autoTargets(l.rows.filter(r => !r.declared).map(r => ({ ...r, symbols: r.symbols.filter(s => candidates.has(s)) })));
}
