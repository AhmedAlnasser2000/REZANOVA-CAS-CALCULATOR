// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  addExactScalars,
  divideExactScalars,
  multiplyExactScalars,
  negateExactScalar,
  normalizeExactScalar,
  readExactScalarNode,
  subtractExactScalars,
  type ExactScalar,
} from '../../../../algebra/polynomial-core';
import { isArrayNode } from './math-json';
import {
  ONE_SCALAR,
  ZERO_SCALAR,
  type ExactComplexScalar,
} from './types';

export function exactScalarIsZero(value: ExactScalar) {
  return normalizeExactScalar(value).numerator === 0;
}

export function normalizeExactComplexScalar(value: ExactComplexScalar): ExactComplexScalar {
  return {
    re: normalizeExactScalar(value.re),
    im: normalizeExactScalar(value.im),
  };
}

export function addExactComplexScalars(left: ExactComplexScalar, right: ExactComplexScalar): ExactComplexScalar {
  return normalizeExactComplexScalar({
    re: addExactScalars(left.re, right.re),
    im: addExactScalars(left.im, right.im),
  });
}

export function negateExactComplexScalar(value: ExactComplexScalar): ExactComplexScalar {
  return normalizeExactComplexScalar({
    re: negateExactScalar(value.re),
    im: negateExactScalar(value.im),
  });
}

export function multiplyExactComplexScalars(left: ExactComplexScalar, right: ExactComplexScalar): ExactComplexScalar {
  return normalizeExactComplexScalar({
    re: subtractExactScalars(multiplyExactScalars(left.re, right.re), multiplyExactScalars(left.im, right.im)),
    im: addExactScalars(multiplyExactScalars(left.re, right.im), multiplyExactScalars(left.im, right.re)),
  });
}

export function divideExactComplexByScalar(value: ExactComplexScalar, scalar: ExactScalar) {
  const real = divideExactScalars(value.re, scalar);
  const imaginary = divideExactScalars(value.im, scalar);
  return real && imaginary ? normalizeExactComplexScalar({ re: real, im: imaginary }) : null;
}

export function nonnegativeIntegerExponent(node: unknown) {
  if (typeof node === 'number' && Number.isInteger(node) && node >= 0) {
    return node;
  }
  const scalar = readExactScalarNode(node);
  if (!scalar) {
    return null;
  }
  const normalized = normalizeExactScalar(scalar);
  return normalized.denominator === 1 && normalized.numerator >= 0
    ? normalized.numerator
    : null;
}

export function powExactComplexScalar(base: ExactComplexScalar, exponent: number): ExactComplexScalar {
  let result: ExactComplexScalar = { re: ONE_SCALAR, im: ZERO_SCALAR };
  for (let index = 0; index < exponent; index += 1) {
    result = multiplyExactComplexScalars(result, base);
  }
  return normalizeExactComplexScalar(result);
}

export function parseExactComplexConstantNode(node: unknown): ExactComplexScalar | null {
  const real = readExactScalarNode(node);
  if (real) {
    return { re: real, im: ZERO_SCALAR };
  }

  if (node === 'ImaginaryUnit') {
    return { re: ZERO_SCALAR, im: ONE_SCALAR };
  }

  if (!isArrayNode(node) || node.length === 0) {
    return null;
  }

  if (node[0] === 'Complex' && node.length === 3) {
    const re = readExactScalarNode(node[1]);
    const im = readExactScalarNode(node[2]);
    return re && im ? normalizeExactComplexScalar({ re, im }) : null;
  }

  if (node[0] === 'Negate' && node.length === 2) {
    const child = parseExactComplexConstantNode(node[1]);
    return child ? negateExactComplexScalar(child) : null;
  }

  if (node[0] === 'Add') {
    return node.slice(1).reduce<ExactComplexScalar | null>((sum, part) => {
      if (!sum) {
        return null;
      }
      const parsed = parseExactComplexConstantNode(part);
      return parsed ? addExactComplexScalars(sum, parsed) : null;
    }, { re: ZERO_SCALAR, im: ZERO_SCALAR });
  }

  if (node[0] === 'Subtract' && node.length === 3) {
    const left = parseExactComplexConstantNode(node[1]);
    const right = parseExactComplexConstantNode(node[2]);
    return left && right ? addExactComplexScalars(left, negateExactComplexScalar(right)) : null;
  }

  if (node[0] === 'Multiply') {
    return node.slice(1).reduce<ExactComplexScalar | null>((product, part) => {
      if (!product) {
        return null;
      }
      const parsed = parseExactComplexConstantNode(part);
      return parsed ? multiplyExactComplexScalars(product, parsed) : null;
    }, { re: ONE_SCALAR, im: ZERO_SCALAR });
  }

  if (node[0] === 'Divide' && node.length === 3) {
    const numerator = parseExactComplexConstantNode(node[1]);
    const denominator = readExactScalarNode(node[2]);
    return numerator && denominator ? divideExactComplexByScalar(numerator, denominator) : null;
  }

  if (node[0] === 'Square' && node.length === 2) {
    const base = parseExactComplexConstantNode(node[1]);
    return base ? powExactComplexScalar(base, 2) : null;
  }

  if (node[0] === 'Power' && node.length === 3) {
    const base = parseExactComplexConstantNode(node[1]);
    const exponent = nonnegativeIntegerExponent(node[2]);
    return base && exponent !== null ? powExactComplexScalar(base, exponent) : null;
  }

  return null;
}
