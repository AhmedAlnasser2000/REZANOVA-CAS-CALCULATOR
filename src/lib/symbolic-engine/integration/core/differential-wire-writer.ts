// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {DifferentialElement as E, DifferentialField} from './differential-field';
import type {DerivativeEvidence} from './differential-derivative';
import type {FunctionAdmission} from './differential-admission';
import type {Polynomial} from './polynomial';
import type {SquareFreeDecomposition} from './polynomial-square-free';
import {differentialCoefficientOrder} from './differential-coefficient-order';
import {recursiveArtifactGraphWriterWithin} from './recursive-artifact-graph';

/** Direct native-to-graph codec. A logical tower never becomes a nested
 * temporary JSON value, and each immutable coefficient is emitted once. */
export function differentialWireWriter(ctx: ExecutionContext, owners: readonly DifferentialField[]) {
  const graph = recursiveArtifactGraphWriterWithin(ctx), elements = new WeakMap<E, number>();
  const number = (n: bigint) => {const bits = ctx.integer(n); ctx.allocate(bits + 1); return graph.atom(n.toString());};
  const element = (input: E): number => {
    const retained = elements.get(input); if (retained !== undefined) {ctx.tick(); return retained;}
    for (const value of differentialCoefficientOrder(ctx, input.owner, input)) {
      if (elements.has(value)) continue;
      demand(owners[value.owner.height] === value.owner, 'domain-mismatch', 'artifact element tower');
      let id: number;
      if (value.kind === 'scalar') id = graph.record([['level', graph.atom(0)],
        ['scalar', graph.list([number(value.value.numerator), number(value.value.denominator)])]]);
      else {
        const coefficients = (p: Polynomial<E>) => {ctx.allocate(p.coefficients.length); return graph.list(p.coefficients.map(c => elements.get(c)!));};
        id = graph.record([['level', graph.atom(value.owner.height)], ['numerator', coefficients(value.value.numerator)],
          ['denominator', coefficients(value.value.denominator)]]);
      }
      ctx.allocate(2); elements.set(value, id);
    }
    return elements.get(input)!;
  };
  const polynomial = (p: Polynomial<E>): number => {ctx.allocate(p.coefficients.length); return graph.list(p.coefficients.map(element));};
  const derivative = (d: DerivativeEvidence): number => graph.record([['input', element(d.input)], ['derivative', element(d.derivative)]]);
  const decomposition = (d: SquareFreeDecomposition<E>): number => {
    ctx.allocate(d.factors.length);
    return graph.record([['scalar', element(d.scalar)], ['factors', graph.list(d.factors.map(f =>
      graph.record([['factor', polynomial(f.factor)], ['multiplicity', graph.atom(f.multiplicity)]])))]]);
  };
  const admission = (a: FunctionAdmission): number => {
    ctx.allocate(a.conditions.length + 12);
    const common: [string, number][] = [['kind', graph.atom(a.kind)], ['argument', element(a.argument)], ['derivative', derivative(a.derivative)],
      ['denominator', decomposition(a.denominator)], ['conditions', graph.list(a.conditions.map(polynomial))]];
    if (a.kind === 'exponential') {
      ctx.allocate(a.arguments.length + a.exponents.length);
      return graph.record([...common, ['obstruction', graph.atom(a.obstruction)], ['arguments', graph.list(a.arguments.map(element))],
        ['exponents', graph.list(a.exponents.map(number))]]);
    }
    return graph.record([...common, ['semantics', graph.atom(a.semantics)], ['numerator', decomposition(a.numerator)],
      ['residueSide', graph.atom(a.residueSide)], ['residue', number(a.residue)]]);
  };
  const construction = () => {
    ctx.allocate(owners.length);
    return graph.list(owners.map(owner => !owner.parent ? graph.record([['kind', graph.atom('rational')]])
      : graph.record([['kind', graph.atom(owner.kind)], ['variable', graph.atom(owner.fractions!.ring.variable)],
        ['rule', polynomial(owner.rule!)], ['admission', owner.admission ? admission(owner.admission) : graph.atom(null)]])));
  };
  return {graph, element, derivative, construction};
}
