// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateSerializableMathJson } from '../../display/printer/math-json';
import type { SerializableMathJson } from '../../../types/calculator/math-payload-types';
import type {
  GraphComplexLocusClauseIR,
  GraphConditionIR,
  GraphExpressionIR,
  GraphInequalityComparator,
  GraphPiecewiseSpecV1,
  GraphRelationIR,
} from '../contracts';
import {
  GRAPH_COMPLEX_LOCUS_MAX_CLAUSES,
  validateGraphPiecewise,
  validateGraphRelation,
} from '../contracts';
import { isComplexRealValued, isNonRealConstant } from './complex-relation';
import { parseGraphComparatorChain, parseGraphConditionMathJson } from './conditions';
import {
  adaptGraphExpressionMathJson,
  GRAPH_PARSER_MAX_MATHJSON_BYTES,
  GRAPH_PARSER_MAX_MATHJSON_DEPTH,
  GRAPH_PARSER_MAX_MATHJSON_NODES,
} from './mathjson';
import {
  graphFunctionCall,
  graphNodeOperands,
  graphNodeOperator,
  graphSetOperands,
  graphSymbolName,
  graphTupleOperands,
} from './structure';
import {
  graphParserFailure,
  type GraphParserFailure,
  type GraphSourceClassificationV1,
} from './types';

const CARTESIAN_COORDINATES = new Set(['x', 'y']);
const POLAR_COORDINATES = new Set(['r', 'theta']);
const ALL_COORDINATES = new Set([...CARTESIAN_COORDINATES, ...POLAR_COORDINATES, 'z']);
const COMPLEX_VARIABLE = new Set(['z']);
const NON_COMPLEX_COORDINATES = new Set(['x', 'y', 'r', 'theta', 'w']);
const PARAMETRIC_SHORTHAND_SYMBOLS = ['t', 'u', 's'] as const;
const COMPARISON_OPERATORS = new Set(['Equal', 'Greater', 'GreaterEqual', 'Less', 'LessEqual']);
const UNSAFE_TOP_LEVEL_OPERATORS = new Set([
  'Assign', 'Declare', 'Evaluate', 'Function', 'Integrate', 'Lambda', 'Limit',
  'Product', 'Random', 'SetDelayed', 'Sum',
]);

function expressionUsesAny(expression: GraphExpressionIR, symbols: ReadonlySet<string>) {
  return expression.freeSymbols.some((symbol) => symbols.has(symbol));
}

function expressionsUseAny(
  expressions: readonly GraphExpressionIR[],
  symbols: ReadonlySet<string>,
) {
  return expressions.some((expression) => expressionUsesAny(expression, symbols));
}

function conditionExpressions(condition: GraphConditionIR): GraphExpressionIR[] {
  if (condition.kind === 'constant') return [];
  if (condition.kind === 'comparison' || condition.kind === 'not-equal') return [condition.left, condition.right];
  if (condition.kind === 'chain') return condition.operands;
  if (condition.kind === 'interval-membership') {
    return [
      condition.value,
      ...(condition.minimum ? [condition.minimum] : []),
      ...(condition.maximum ? [condition.maximum] : []),
    ];
  }
  return condition.clauses.flatMap(conditionExpressions);
}

function validatedRelation(
  relation: GraphRelationIR,
): { ok: true; relation: GraphRelationIR } | GraphParserFailure {
  const validation = validateGraphRelation(relation);
  if (!validation.ok) {
    return graphParserFailure(
      'unsupported-relation',
      validation.failure.reason,
      validation.failure.path,
    );
  }
  return { ok: true, relation: validation.validated.value };
}

function relationForTarget(
  target: 'x' | 'y' | 'r',
  rhs: GraphExpressionIR,
  origin: 'authored-relation' | 'bare-expression',
  path: string,
): { ok: true; relation: GraphRelationIR } | GraphParserFailure {
  if (target === 'y') {
    if (expressionUsesAny(rhs, new Set(['y', 'r', 'theta']))) {
      return graphParserFailure('coordinate-parameter-conflict', 'explicit-y-coordinate-conflict', path);
    }
    return validatedRelation({ kind: 'explicit-y', rhs, origin });
  }
  if (target === 'x') {
    if (expressionUsesAny(rhs, new Set(['x', 'r', 'theta']))) {
      return graphParserFailure('coordinate-parameter-conflict', 'explicit-x-coordinate-conflict', path);
    }
    return validatedRelation({ kind: 'explicit-x', rhs });
  }
  if (expressionUsesAny(rhs, new Set(['x', 'y', 'r']))) {
    return graphParserFailure('coordinate-parameter-conflict', 'polar-coordinate-conflict', path);
  }
  return validatedRelation({ kind: 'polar-radius', radius: rhs, angleSymbol: 'theta' });
}

function splitDomainRestriction(input: unknown) {
  if (graphNodeOperator(input) !== 'InvisibleOperator') return null;
  const operands = graphNodeOperands(input);
  if (operands.length < 2) return null;
  const conditionSet = graphSetOperands(operands.at(-1));
  if (!conditionSet || conditionSet.length !== 1) return null;
  const expressionOperands = operands.slice(0, -1);
  return {
    expressionNode: expressionOperands.length === 1
      ? expressionOperands[0]
      : ['InvisibleOperator', ...expressionOperands],
    conditionNode: conditionSet[0],
  };
}

function attachPolarDomain(
  relation: GraphRelationIR,
  conditionNode: unknown,
  path: string,
): { ok: true; relation: GraphRelationIR } | GraphParserFailure {
  if (relation.kind !== 'polar-radius') {
    return graphParserFailure('unsupported-relation', 'domain-restriction-route', path);
  }
  const condition = parseGraphConditionMathJson(conditionNode, `${path}.domain`);
  if (!condition.ok) return condition;
  if (!conditionAllowedForTarget('r', condition.condition)) {
    return graphParserFailure('coordinate-parameter-conflict', 'polar-domain-coordinate-conflict', path);
  }
  return validatedRelation({ ...relation, domain: condition.condition });
}

/**
 * A restriction brace on a curve, f(x)\{x>0\} or x = g(y)\{…\}: a y = f(x) or
 * x = f(y) curve becomes a one-branch piecewise (drawn only where the condition
 * holds, with exact endpoint circles); a polar curve keeps it as its domain.
 */
function restrictClassification(
  base: GraphSourceClassificationV1,
  conditionNode: unknown,
  path: string,
): GraphSourceClassificationV1 {
  if (!base.ok || base.itemKind !== 'relation') return base;
  const relation = base.relation;
  if (relation.kind === 'polar-radius') {
    const restricted = attachPolarDomain(relation, conditionNode, path);
    return restricted.ok ? { ok: true, itemKind: 'relation', relation: restricted.relation } : restricted;
  }
  if (relation.kind !== 'explicit-y' && relation.kind !== 'explicit-x') {
    return graphParserFailure('unsupported-relation', 'domain-restriction-route', path);
  }
  const condition = parseGraphConditionMathJson(conditionNode, `${path}.domain`);
  if (!condition.ok) return condition;
  if (!conditionAllowedForTarget(relation.kind === 'explicit-y' ? 'y' : 'x', condition.condition)) {
    return graphParserFailure('coordinate-parameter-conflict', 'piecewise-condition-coordinate-conflict', path);
  }
  const validation = validateGraphPiecewise({
    version: 1, branches: [{ branchId: 'branch.1', relation, condition: condition.condition }],
  });
  if (!validation.ok) return graphParserFailure('invalid-condition', validation.failure.reason, path);
  return { ok: true, itemKind: 'piecewise', piecewise: validation.validated.value };
}

function conditionAllowedForTarget(
  target: 'x' | 'y' | 'r',
  condition: GraphConditionIR,
) {
  const expressions = conditionExpressions(condition);
  if (target === 'y') return !expressionsUseAny(expressions, new Set(['y', 'r', 'theta']));
  if (target === 'x') return !expressionsUseAny(expressions, new Set(['x', 'r', 'theta']));
  return !expressionsUseAny(expressions, new Set(['x', 'y', 'r']));
}

function classifyPiecewise(
  node: unknown,
  target: 'x' | 'y' | 'r',
  origin: 'authored-relation' | 'bare-expression',
  path: string,
): GraphSourceClassificationV1 {
  const operands = graphNodeOperands(node);
  if (operands.length < 2 || operands.length % 2 !== 0 || operands.length > 64) {
    return graphParserFailure('unsupported-relation', 'piecewise-shape', path);
  }
  const branches: GraphPiecewiseSpecV1['branches'] = [];
  let otherwise: GraphRelationIR | undefined;

  for (let index = 0; index < operands.length; index += 2) {
    const conditionNode = operands[index];
    const valueNode = operands[index + 1];
    const branchNumber = index / 2 + 1;
    if (graphTupleOperands(valueNode)) {
      return graphParserFailure('unsupported-relation', 'piecewise-parametric-branch', `${path}.values[${branchNumber - 1}]`);
    }
    const expression = adaptGraphExpressionMathJson(valueNode, `${path}.values[${branchNumber - 1}]`);
    if (!expression.ok) return expression;
    const relation = relationForTarget(
      target,
      expression.expression,
      origin,
      `${path}.values[${branchNumber - 1}]`,
    );
    if (!relation.ok) return relation;
    const condition = parseGraphConditionMathJson(
      conditionNode,
      `${path}.conditions[${branchNumber - 1}]`,
    );
    if (!condition.ok) return condition;

    if (condition.condition.kind === 'constant' && condition.condition.value) {
      if (index !== operands.length - 2) {
        return graphParserFailure('invalid-condition', 'piecewise-otherwise-must-be-last', path);
      }
      otherwise = relation.relation;
      continue;
    }
    if (!conditionAllowedForTarget(target, condition.condition)) {
      return graphParserFailure(
        'coordinate-parameter-conflict',
        'piecewise-condition-coordinate-conflict',
        `${path}.conditions[${branchNumber - 1}]`,
      );
    }
    branches.push({
      branchId: `branch.${branchNumber}`,
      relation: relation.relation,
      condition: condition.condition,
    });
  }

  const piecewise: GraphPiecewiseSpecV1 = {
    version: 1,
    branches,
    ...(otherwise ? { otherwise } : {}),
  };
  const validation = validateGraphPiecewise(piecewise);
  if (!validation.ok) {
    return graphParserFailure(
      validation.failure.reason.startsWith('condition-')
        ? 'condition-budget-exceeded'
        : 'unsupported-relation',
      validation.failure.reason,
      validation.failure.path ?? path,
    );
  }
  return { ok: true, itemKind: 'piecewise', piecewise: validation.validated.value };
}

function explicitParametricSignature(
  input: unknown,
): { parameterSymbol: string } | null {
  const tuple = graphTupleOperands(input);
  if (!tuple || tuple.length !== 2) return null;
  const xCall = graphFunctionCall(tuple[0]);
  const yCall = graphFunctionCall(tuple[1]);
  if (!xCall || !yCall || xCall.name !== 'x' || yCall.name !== 'y') return null;
  if (xCall.arguments.length !== 1 || yCall.arguments.length !== 1) return null;
  const xParameter = graphSymbolName(xCall.arguments[0]);
  const yParameter = graphSymbolName(yCall.arguments[0]);
  if (!xParameter || xParameter !== yParameter || ALL_COORDINATES.has(xParameter)) return null;
  return { parameterSymbol: xParameter };
}

function buildParametricRelation(
  parameterSymbol: string,
  coordinateNodes: readonly unknown[],
  path: string,
  conditionNode?: unknown,
): GraphSourceClassificationV1 {
  if (coordinateNodes.length !== 2 || ALL_COORDINATES.has(parameterSymbol)) {
    return graphParserFailure('unsupported-relation', 'parametric-shape', path);
  }
  const x = adaptGraphExpressionMathJson(coordinateNodes[0], `${path}.x`);
  if (!x.ok) return x;
  const y = adaptGraphExpressionMathJson(coordinateNodes[1], `${path}.y`);
  if (!y.ok) return y;
  if (expressionsUseAny([x.expression, y.expression], ALL_COORDINATES)) {
    return graphParserFailure('coordinate-parameter-conflict', 'parametric-coordinate-conflict', path);
  }
  const condition = conditionNode === undefined
    ? null
    : parseGraphConditionMathJson(conditionNode, `${path}.domain`);
  if (condition && !condition.ok) return condition;
  if (condition && expressionsUseAny(conditionExpressions(condition.condition), ALL_COORDINATES)) {
    return graphParserFailure('coordinate-parameter-conflict', 'parametric-domain-coordinate-conflict', path);
  }
  const relation = validatedRelation({
    kind: 'parametric-curve',
    parameterSymbol,
    x: x.expression,
    y: y.expression,
    ...(condition ? { domain: condition.condition } : {}),
  });
  return relation.ok
    ? { ok: true, itemKind: 'relation', relation: relation.relation }
    : relation;
}

function classifyPointCoordinates(
  tuples: readonly unknown[][],
  path: string,
): GraphSourceClassificationV1 {
  if (tuples.length > 512) {
    return graphParserFailure('expression-budget-exceeded', 'point-count', path);
  }
  const points: Array<{ x: SerializableMathJson; y: SerializableMathJson }> = [];
  for (let index = 0; index < tuples.length; index += 1) {
    const tuple = tuples[index];
    if (tuple.length !== 2) {
      return graphParserFailure('unsupported-relation', 'point-arity', `${path}[${index}]`);
    }
    const x = adaptGraphExpressionMathJson(tuple[0], `${path}[${index}].x`);
    if (!x.ok) return x;
    const y = adaptGraphExpressionMathJson(tuple[1], `${path}[${index}].y`);
    if (!y.ok) return y;
    if (expressionsUseAny([x.expression, y.expression], ALL_COORDINATES)) {
      return graphParserFailure('coordinate-parameter-conflict', 'point-coordinate-conflict', `${path}[${index}]`);
    }
    points.push({ x: x.expression.mathJson, y: y.expression.mathJson });
  }
  return { ok: true, itemKind: 'point-set', points };
}

function classifyTuple(
  input: unknown,
  path: string,
  conditionNode?: unknown,
): GraphSourceClassificationV1 {
  const tuple = graphTupleOperands(input);
  if (!tuple || tuple.length !== 2) {
    return graphParserFailure('unsupported-relation', 'tuple-arity', path);
  }
  const adapted = tuple.map((node, index) =>
    adaptGraphExpressionMathJson(node, `${path}[${index}]`));
  const failure = adapted.find((entry) => !entry.ok);
  if (failure && !failure.ok) return failure;
  const expressions = adapted.map((entry) => {
    if (!entry.ok) throw new Error('Unreachable failed Graph tuple expression.');
    return entry.expression;
  });
  const shorthandParameters = PARAMETRIC_SHORTHAND_SYMBOLS.filter((symbol) =>
    expressions.some((expression) => expression.freeSymbols.includes(symbol)));
  if (shorthandParameters.length > 1) {
    return graphParserFailure('invalid-parameter', 'ambiguous-parametric-symbol', path);
  }
  if (shorthandParameters.length === 1) {
    return buildParametricRelation(shorthandParameters[0], tuple, path, conditionNode);
  }
  if (conditionNode !== undefined) {
    return graphParserFailure('unsupported-relation', 'point-domain-restriction', path);
  }
  return classifyPointCoordinates([tuple], path);
}

function classifySet(input: unknown, path: string): GraphSourceClassificationV1 {
  const set = graphSetOperands(input);
  if (!set || set.length === 0) {
    return graphParserFailure('unsupported-relation', 'empty-point-set', path);
  }
  const tuples: unknown[][] = [];
  for (let index = 0; index < set.length; index += 1) {
    const tuple = graphTupleOperands(set[index]);
    if (!tuple) {
      return graphParserFailure('unsupported-relation', 'point-set-member-not-point', `${path}[${index}]`);
    }
    tuples.push(tuple);
  }
  return classifyPointCoordinates(tuples, path);
}

function classifyImplicitEquality(
  left: GraphExpressionIR,
  right: GraphExpressionIR,
  path: string,
): GraphSourceClassificationV1 {
  const expressions = [left, right];
  if (expressionsUseAny(expressions, POLAR_COORDINATES)) {
    return graphParserFailure('coordinate-parameter-conflict', 'implicit-polar-mix', path);
  }
  if (!expressionsUseAny(expressions, CARTESIAN_COORDINATES)) {
    return graphParserFailure('unsupported-relation', 'scalar-equality', path);
  }
  const relation = validatedRelation({ kind: 'implicit-equality', left, right });
  return relation.ok
    ? { ok: true, itemKind: 'relation', relation: relation.relation }
    : relation;
}

function classifyEquality(input: unknown, path: string): GraphSourceClassificationV1 {
  const operands = graphNodeOperands(input);
  if (operands.length !== 2) {
    return graphParserFailure('unsupported-relation', 'equality-chain', path);
  }
  const [leftNode, authoredRightNode] = operands;
  const restrictedRight = splitDomainRestriction(authoredRightNode);
  const rightNode = restrictedRight?.expressionNode ?? authoredRightNode;
  const restrictedTarget = graphSymbolName(leftNode);
  if (restrictedRight && (restrictedTarget === 'y' || restrictedTarget === 'x')) {
    return restrictClassification(classifyEquality(['Equal', leftNode, rightNode], path), restrictedRight.conditionNode, path);
  }
  if (COMPARISON_OPERATORS.has(graphNodeOperator(leftNode) ?? '')
    || COMPARISON_OPERATORS.has(graphNodeOperator(rightNode) ?? '')) {
    return graphParserFailure('unsupported-relation', 'equality-chain', path);
  }
  const parametric = explicitParametricSignature(leftNode);
  const rightTuple = graphTupleOperands(rightNode);
  if (parametric && rightTuple) {
    return buildParametricRelation(
      parametric.parameterSymbol,
      rightTuple,
      path,
      restrictedRight?.conditionNode,
    );
  }

  const complexCall = graphFunctionCall(leftNode);
  if (complexCall && (complexCall.name === 'f' || complexCall.name === 'w')
    && complexCall.arguments.length === 1) {
    const inputSymbol = graphSymbolName(complexCall.arguments[0]);
    const value = adaptGraphExpressionMathJson(rightNode, `${path}.right`);
    if (!value.ok) return value;
    if (!inputSymbol || ['x', 'y', 'r', 'theta'].includes(inputSymbol)
      || expressionUsesAny(value.expression, new Set(['x', 'y', 'r', 'theta', 'w']))) {
      return graphParserFailure('coordinate-parameter-conflict', 'complex-mapping-coordinate-conflict', path);
    }
    const relation = inputSymbol === 'z'
      ? validatedRelation({ kind: 'complex-mapping', inputSymbol: 'z', outputSymbol: complexCall.name,
        expression: value.expression, authoredForm: 'function' })
      : validatedRelation({ kind: 'complex-trajectory', parameterSymbol: inputSymbol,
        value: value.expression });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }

  const target = graphSymbolName(leftNode);
  if ((target === 'x' || target === 'y' || target === 'r')
    && graphNodeOperator(rightNode) === 'Which') {
    return classifyPiecewise(rightNode, target, 'authored-relation', `${path}.piecewise`);
  }
  const left = adaptGraphExpressionMathJson(leftNode, `${path}.left`);
  if (!left.ok) return left;
  const right = adaptGraphExpressionMathJson(rightNode, `${path}.right`);
  if (!right.ok) return right;

  if (target === 'w') {
    if (expressionUsesAny(right.expression, new Set(['x', 'y', 'r', 'theta', 'w']))) {
      return graphParserFailure('coordinate-parameter-conflict', 'complex-mapping-coordinate-conflict', path);
    }
    const relation = validatedRelation({ kind: 'complex-mapping', inputSymbol: 'z', outputSymbol: 'w',
      expression: right.expression, authoredForm: 'output-relation' });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }

  if (target
    && !ALL_COORDINATES.has(target)
    && left.expression.freeSymbols.length === 1
    && left.expression.freeSymbols[0] === target) {
    if (right.expression.freeSymbols.length > 0) {
      return graphParserFailure('unsupported-relation', 'dependent-parameter-definition', path);
    }
    return {
      ok: true,
      itemKind: 'parameter-definition',
      symbol: target,
      value: right.expression,
    };
  }

  // z is the complex variable. Beside x or y it is never a slider parameter;
  // the only real use is the surface form z = f(x, y). In z alone, an equation
  // is a locus (real sides) or roots (complex sides), and z = 1 + i is a point.
  if (expressionsUseAny([left.expression, right.expression], COMPLEX_VARIABLE)) {
    const zOnly = !expressionsUseAny([left.expression, right.expression], NON_COMPLEX_COORDINATES);
    const surfaceForm = target === 'z' && !right.expression.freeSymbols.includes('z');
    if (surfaceForm && zOnly && isNonRealConstant(right.expression.mathJson)) {
      return complexRootsRelation(left.expression, right.expression);
    }
    if (!surfaceForm) {
      if (!zOnly) return graphParserFailure('coordinate-parameter-conflict', 'complex-mapping-coordinate-conflict', path);
      return classifyComplexEquation(left.expression, right.expression, path);
    }
  }
  if (target === 'y' && !right.expression.freeSymbols.includes('y')) {
    if (expressionUsesAny(right.expression, POLAR_COORDINATES)) {
      return graphParserFailure('coordinate-parameter-conflict', 'explicit-y-coordinate-conflict', path);
    }
    const relation = validatedRelation({
      kind: 'explicit-y', rhs: right.expression, origin: 'authored-relation',
    });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }
  if (target === 'x' && !right.expression.freeSymbols.includes('x')) {
    if (expressionUsesAny(right.expression, POLAR_COORDINATES)) {
      return graphParserFailure('coordinate-parameter-conflict', 'explicit-x-coordinate-conflict', path);
    }
    const relation = validatedRelation({ kind: 'explicit-x', rhs: right.expression });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }
  if (target === 'r') {
    const relation = relationForTarget('r', right.expression, 'authored-relation', path);
    if (!relation.ok) return relation;
    const restricted = restrictedRight
      ? attachPolarDomain(relation.relation, restrictedRight.conditionNode, path)
      : relation;
    return restricted.ok
      ? { ok: true, itemKind: 'relation', relation: restricted.relation }
      : restricted;
  }
  if (target === 'z' && !right.expression.freeSymbols.includes('z')) {
    if (expressionUsesAny(right.expression, new Set(['r', 'theta']))) {
      return graphParserFailure('coordinate-parameter-conflict', 'real-surface-coordinate-conflict', path);
    }
    const relation = validatedRelation({ kind: 'real-surface', z: right.expression });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }
  if (restrictedRight) {
    return graphParserFailure('unsupported-relation', 'domain-restriction-route', path);
  }
  return classifyImplicitEquality(left.expression, right.expression, path);
}

function complexRootsRelation(left: GraphExpressionIR, right: GraphExpressionIR): GraphSourceClassificationV1 {
  const relation = validatedRelation({ kind: 'complex-roots', left, right });
  return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
}

function complexLocusRelation(clauses: GraphComplexLocusClauseIR[], path: string): GraphSourceClassificationV1 {
  if (clauses.length > GRAPH_COMPLEX_LOCUS_MAX_CLAUSES) {
    return graphParserFailure('unsupported-relation', 'complex-locus-too-many-clauses', path);
  }
  const relation = validatedRelation({ kind: 'complex-locus', clauses });
  return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
}

/**
 * An equation in z alone: sides that are real functions of z (|z-1|, Re z)
 * draw a locus, complex ones (z^2 + z) draw roots. A side without z is just a
 * number and fits either; a real function of z against a complex one is mixed.
 */
function classifyComplexEquation(left: GraphExpressionIR, right: GraphExpressionIR, path: string) {
  const sides = [left, right].map((side) => (!side.freeSymbols.includes('z') ? 'number'
    : isComplexRealValued(side.mathJson) ? 'real' : 'complex'));
  if (!sides.includes('complex')) return complexLocusRelation([{ left, operator: '=', right }], path);
  if (!sides.includes('real')) return complexRootsRelation(left, right);
  return graphParserFailure('unsupported-relation', 'complex-mixed-sides', path);
}

function classifyComparison(input: unknown, path: string): GraphSourceClassificationV1 {
  if (graphNodeOperator(input) === 'Equal') return classifyEquality(input, path);
  const parsed = parseGraphComparatorChain(input, path);
  if (!parsed.ok) return parsed;
  if (expressionsUseAny(parsed.chain.operands, POLAR_COORDINATES)) {
    return graphParserFailure('coordinate-parameter-conflict', 'inequality-polar-mix', path);
  }
  if (expressionsUseAny(parsed.chain.operands, COMPLEX_VARIABLE)) {
    if (expressionsUseAny(parsed.chain.operands, NON_COMPLEX_COORDINATES)) {
      return graphParserFailure('coordinate-parameter-conflict', 'complex-mapping-coordinate-conflict', path);
    }
    // Complex numbers have no order: only real quantities such as |z| or Re(z) compare.
    if (!parsed.chain.operands.every((operand) => isComplexRealValued(operand.mathJson))) {
      return graphParserFailure('unsupported-relation', 'complex-inequality-not-real', path);
    }
    return complexLocusRelation(parsed.chain.operators.map((operator, index) => ({
      left: parsed.chain.operands[index]!, operator, right: parsed.chain.operands[index + 1]!,
    })), path);
  }
  if (!expressionsUseAny(parsed.chain.operands, CARTESIAN_COORDINATES)) {
    return graphParserFailure('unsupported-relation', 'scalar-inequality', path);
  }
  if (parsed.chain.operators.length === 1) {
    const relation = validatedRelation({
      kind: 'inequality',
      left: parsed.chain.operands[0],
      operator: parsed.chain.operators[0] as GraphInequalityComparator,
      right: parsed.chain.operands[1],
    });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }
  const relation = validatedRelation({
    kind: 'chained-inequality',
    operands: parsed.chain.operands,
    operators: parsed.chain.operators as GraphInequalityComparator[],
  });
  return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
}

function classifyBareExpression(input: unknown, path: string): GraphSourceClassificationV1 {
  const expression = adaptGraphExpressionMathJson(input, path);
  if (!expression.ok) return expression;
  const symbols = new Set(expression.expression.freeSymbols);
  if (symbols.has('z')) {
    if (['x', 'y', 'r', 'theta', 'w'].some((symbol) => symbols.has(symbol))) {
      return graphParserFailure('coordinate-parameter-conflict', 'complex-mapping-coordinate-conflict', path);
    }
    const relation = validatedRelation({ kind: 'complex-mapping', inputSymbol: 'z', outputSymbol: 'f',
      expression: expression.expression, authoredForm: 'bare-expression' });
    return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
  }
  if (symbols.has('y') || symbols.has('r') || symbols.has('theta')) {
    return graphParserFailure(
      'ambiguous-bare-expression',
      symbols.has('y') ? 'bare-y-or-mixed-cartesian' : 'bare-polar-coordinate',
      path,
    );
  }
  const relation = validatedRelation({
    kind: 'explicit-y',
    rhs: expression.expression,
    origin: 'bare-expression',
  });
  return relation.ok ? { ok: true, itemKind: 'relation', relation: relation.relation } : relation;
}

export function classifyGraphMathJson(input: unknown): GraphSourceClassificationV1 {
  const bounded = validateSerializableMathJson(input, {
    maxNodes: GRAPH_PARSER_MAX_MATHJSON_NODES,
    maxDepth: GRAPH_PARSER_MAX_MATHJSON_DEPTH,
    maxBytes: GRAPH_PARSER_MAX_MATHJSON_BYTES,
  });
  if (!bounded.ok) {
    const budgetFailure = ['node-limit', 'depth-limit', 'byte-limit'].includes(bounded.failure.reason);
    return graphParserFailure(
      budgetFailure ? 'expression-budget-exceeded' : 'unsafe-expression',
      bounded.failure.reason,
    );
  }
  const node = bounded.validated.value;
  const operator = graphNodeOperator(node);
  if (operator && UNSAFE_TOP_LEVEL_OPERATORS.has(operator)) {
    return graphParserFailure('unsafe-expression', operator);
  }
  if (operator === 'Error') {
    return graphParserFailure('unsupported-relation', 'incomplete-or-invalid-source');
  }
  const restricted = splitDomainRestriction(node);
  if (restricted) {
    return graphTupleOperands(restricted.expressionNode)
      ? classifyTuple(restricted.expressionNode, '$.tuple', restricted.conditionNode)
      : restrictClassification(classifyBareExpression(restricted.expressionNode, '$'), restricted.conditionNode, '$');
  }
  if (operator === 'Which') return classifyPiecewise(node, 'y', 'bare-expression', '$.piecewise');
  if (graphTupleOperands(node)) return classifyTuple(node, '$.tuple');
  if (graphSetOperands(node)) return classifySet(node, '$.points');
  if (operator && COMPARISON_OPERATORS.has(operator)) return classifyComparison(node, '$');
  if (operator === 'And' || operator === 'Or' || operator === 'NotEqual' || operator === 'Approx') {
    return graphParserFailure('unsupported-relation', `unsupported-top-level-${operator}`);
  }
  return classifyBareExpression(node, '$');
}
