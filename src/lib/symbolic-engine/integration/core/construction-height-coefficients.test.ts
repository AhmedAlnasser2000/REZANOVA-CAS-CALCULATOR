// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it, vi} from 'vitest';
import {bounds, setup} from './differential-test-support';
import {rational} from './rational';
import {rationalField, type ExactField} from './field';
import {RationalFunctionField} from './rational-function';
import {PolynomialRing} from './polynomial';
import {factorCoefficientDomain} from './factorization-domain';
import {encodeStackCodecGraph} from './stack-codec';
import {packRecursiveArtifactGraph, recursiveArtifactGraphWriterWithin, unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import {inspectExactArtifact} from './artifact-bounds';
import {PositivePrimeField, type FiniteField} from './positive-field';
import {PositiveFiniteExtension, finiteIrreducibility} from './positive-extension';
import {PositivePolynomialRing} from './positive-polynomial';
import {PositiveWireContext} from './positive-wire';
import {encodeFiniteFieldSnapshot, verifyFiniteFieldSnapshot} from './positive-field-wire';
import {verifyFiniteFieldConstructionWithin} from './positive-field-evidence';
import * as positive from './positive-extension';

describe('deep abstract coefficient and finite-field foundations', () => {
  it.each([16, 32])('constructs and converts an abstract rational-function coefficient field of height %i', height => {
    const s = setup(); let field: ExactField<unknown> = rationalField;
    s.ctx.operation(() => {
      for (let level = 1; level <= height; level++) field = new RationalFunctionField(new PolynomialRing(field, `c${level}`));
      const view = factorCoefficientDomain(s.ctx, field), value = view.fromRational(s.ctx, rational(s.ctx, 7n, 3n));
      expect(view.height).toBe(height); expect(view.rational(s.ctx, value)).toEqual(rational(s.ctx, 7n, 3n));
      const codec = view.codec(s.ctx), writer = recursiveArtifactGraphWriterWithin(s.ctx), data = writer.finish(encodeStackCodecGraph(codec, value, writer));
      inspectExactArtifact(s.ctx, bounds, data);
      const replay = codec.decode(unpackRecursiveArtifactGraph(s.ctx, data, bounds));
      expect(field.equal(s.ctx, value, replay)).toBe(true);
      expect(() => codec.decode({trusted: true})).toThrow('invalid-input');
    });
  });
  it.each([16, 32])('checks a height-%i finite construction with a genuine quadratic residue extension', height => {
    const s = setup(), deep = {...bounds};
    const {field, data} = s.ctx.operation(() => {
      let field: FiniteField<unknown> = new PositivePrimeField(s.ctx, 3n);
      for (let level = 2; level <= height; level++) {
        const ring = new PositivePolynomialRing(field, `r${level}`), one = field.fromInteger(s.ctx, 1n), zero = field.fromInteger(s.ctx, 0n);
        const modulus = level === 2 ? ring.make(s.ctx, [one, zero, one]) : ring.make(s.ctx, [field.negate(s.ctx, field.element(s.ctx, 3n)), one]);
        const proof = finiteIrreducibility(s.ctx, ring, modulus, field.size);
        field = new PositiveFiniteExtension(s.ctx, field, ring, modulus, proof);
      }
      verifyFiniteFieldConstructionWithin(s.ctx, field, deep);
      const scope = new PositiveWireContext(s.ctx, deep), data = packRecursiveArtifactGraph(s.ctx, encodeFiniteFieldSnapshot(scope, field), bounds);
      expect(field.size).toBe(9n); return {field, data};
    });
    const disabled = vi.spyOn(positive, 'finiteIrreducibility').mockImplementation(() => {throw Error('producer disabled');});
    try {
      s.ctx.operation(() => {
        const scope = new PositiveWireContext(s.ctx, deep);
        verifyFiniteFieldSnapshot(scope, field, unpackRecursiveArtifactGraph(s.ctx, JSON.parse(JSON.stringify(data)), bounds));
        verifyFiniteFieldConstructionWithin(s.ctx, field, deep);
      });
    } finally {disabled.mockRestore();}
  }, 300_000);
});
