import { rInverse, rSign } from '../algebra/rational';
import type { ExpressionStore } from '../representation/expression';
import { conditionNegation, type Condition } from '../representation/relation';
import { constantValue, fractionOf, isZero, monomialContent, negate, positiveLead, scale, timesMonomial, toExpression, type MPoly } from './mpoly';

/**
 * Factors whose sign is known, dropped from case conditions (TIDY1 step 2; docs/architecture/equation/tidy1-spec.md §3).
 *
 * A condition on a polynomial E over ℚ in the parameters (`positive`, `nonnegative`, `nonzero`, `equal 0`,
 * `not-equal 0`) is split as E = k · ∏ pᵢ^eᵢ · R (rational content k > 0, monomial content, rest). A factor pᵢ whose
 * strict sign the known conditions on pᵢ alone prove (the opposite cannot hold) is dropped; a negative one raised to an
 * odd power flips `positive` and `nonnegative`. So c·I + c² > 0 with c > 0 becomes I + c > 0.
 *
 * Every rewrite is certified before it is used: with K the known conditions on the parameters of C and C′, both
 * K ∧ C ∧ ¬C′ and K ∧ C′ ∧ ¬C must be unsatisfiable (fewer hypotheses make the claim stronger). Anything undecided
 * keeps C. The verifier (`verifyAssumedOutcome`) repeats that check itself and never calls this module.
 */

/** Whether conditions can hold together: true, false, or undefined when not decidable (the assumption module's own procedure). */
export type Satisfiable = (conditions: readonly Condition[]) => boolean | undefined;

const exprOf = (store: ExpressionStore, c: Condition) => ('other' in c ? store.sub(c.expr, c.other) : c.expr);

/** The strict sign of parameter p, when the known conditions on p alone prove it. */
function strictSign(store: ExpressionStore, p: string, known: readonly Condition[], decide: Satisfiable): 1 | -1 | undefined {
  const own = known.filter(k => { const f = store.freeSymbols(exprOf(store, k)); return f.length === 1 && f[0] === p; });
  if (own.length === 0) return undefined;
  const x = store.symbol(p);
  if (decide([...own, { kind: 'nonnegative', expr: store.neg(x) }]) === false) return 1;
  if (decide([...own, { kind: 'nonnegative', expr: x }]) === false) return -1;
  return undefined;
}

/** E as a polynomial over ℚ in its own symbols, or undefined (a denominator with a symbol, a function, π, …). */
function polynomialOf(store: ExpressionStore, e: ReturnType<typeof exprOf>): MPoly | undefined {
  const vars = store.freeSymbols(e).sort();
  if (vars.length === 0) return undefined;
  const f = fractionOf(store, e, vars);
  if (!f || [...f.den.terms.keys()].some(k => k.split(',').some(x => x !== '0'))) return undefined;
  return scale(store.ctx, f.num, rInverse(store.ctx, constantValue(store.ctx, f.den)));
}

/** C with the factors of known strict sign dropped, certified equivalent under the known conditions; undefined when unchanged. */
export function tidyCondition(store: ExpressionStore, c: Condition, known: readonly Condition[], decide: Satisfiable): Condition | undefined {
  if (c.kind === 'in-domain' || ('other' in c && store.numberValue(c.other)?.numerator !== 0n)) return undefined;
  const ctx = store.ctx, poly = polynomialOf(store, c.expr);
  const split = poly && monomialContent(ctx, poly);
  if (!poly || !split) return undefined;
  let sign = 1, dropped = false;
  const kept = split.exponents.map((e, i) => {
    if (e === 0) return 0;
    const s = strictSign(store, poly.vars[i], known, decide);
    if (s === undefined) return e;
    dropped = true;
    if (s < 0 && e % 2 === 1) sign = -sign;
    return 0;
  });
  const unit = split.k.numerator === split.k.denominator;
  if (!dropped && unit) return undefined;
  const rest = timesMonomial(ctx, split.rest, kept);
  if (isZero(rest) || [...rest.terms.keys()].every(k => k.split(',').every(x => x === '0'))) return undefined;
  const oriented = c.kind === 'positive' || c.kind === 'nonnegative' ? (sign < 0 ? negate(ctx, rest) : rest) : positiveLead(ctx, rest);
  const expr = toExpression(store, oriented);
  const next: Condition = c.kind === 'equal' || c.kind === 'not-equal' ? { kind: c.kind, expr, other: store.integer(0) } : { kind: c.kind, expr };
  // The certificate: equivalent under the known conditions on the same parameters, both ways.
  const params = new Set([...store.freeSymbols(exprOf(store, c)), ...store.freeSymbols(expr)]);
  const facts = known.filter(k => { const f = store.freeSymbols(exprOf(store, k)); return f.length > 0 && f.every(s => params.has(s)); });
  const notNext = conditionNegation(store, next), notC = conditionNegation(store, c);
  if (!notNext || !notC || rSign(ctx, split.k) <= 0) return undefined;
  if (decide([...facts, c, notNext]) !== false || decide([...facts, next, notC]) !== false) return undefined;
  return next;
}

/** A case's conditions tidied in order, each against the assumptions and the case's other conditions. */
export function tidyConditions(store: ExpressionStore, conditions: readonly Condition[], assumptions: readonly Condition[], decide: Satisfiable): Condition[] {
  const out = [...conditions];
  for (let i = 0; i < out.length; i++) {
    store.ctx.tick();
    const next = tidyCondition(store, out[i], [...assumptions, ...out.filter((_, j) => j !== i)], decide);
    if (next) out[i] = next;
  }
  return out;
}
