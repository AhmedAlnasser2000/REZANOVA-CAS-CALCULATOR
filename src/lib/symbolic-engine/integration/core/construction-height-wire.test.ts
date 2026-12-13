// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it, vi} from 'vitest';
import {bounds, setup} from './differential-test-support';
import {fresh, quadratic} from './__tests__/algebraic-support';
import {differentiate} from './differential-derivative';
import {decodeDifferentialArtifact, encodeDifferentialArtifact} from './differential-wire';
import {decodeAlgebraicDerivative, decodeAlgebraicExtension, decodeAlgebraicValue, encodeAlgebraicDerivative, encodeAlgebraicExtension, encodeAlgebraicValue} from './algebraic-wire';
import {differentiateAlgebraic} from './algebraic-derivative';
import {packRecursiveArtifactGraph, unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import * as derivatives from './differential-derivative';
import * as algebraicDerivative from './algebraic-derivative';
import * as factorization from './algebraic-factorization';

type Envelope = {tag: string; version: number; payload: unknown};
// Mutable adversarial fixtures only; no production record is weakened.
type Data = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const body = (wire: unknown): Data => JSON.parse(JSON.stringify(unpackRecursiveArtifactGraph(fresh(), (wire as Envelope).payload, bounds)));
const altered = (wire: unknown, change: (data: Data) => void) => {
  const data = body(wire); change(data); return {...wire as Envelope, payload: packRecursiveArtifactGraph(fresh(), data, bounds)};
};

describe('version-2 foundation envelopes retain mathematical authority', () => {
  it('checks differential graph semantics and original version-1 replay independently of producers', () => {
    const s = setup(), input = s.p([1, 0, 1], [1, 1]), proof = differentiate(s.ctx, s.f, input), wire = encodeDifferentialArtifact(s.ctx, s.f, {elements: [input], derivatives: [proof]}, bounds);
    expect(wire).toMatchObject({tag: 'differential-field-artifact', version: 2});
    const disabled = vi.spyOn(derivatives, 'differentiate').mockImplementation(() => {throw Error('producer disabled');});
    try {
      for (const data of [wire, {tag: 'differential-field-artifact', version: 1, ...body(wire)}])
        expect(decodeDifferentialArtifact(fresh(), s.f, data, bounds).derivatives).toHaveLength(1);
      expect(() => decodeDifferentialArtifact(fresh(), s.f, altered(wire, data => {data.derivatives[0].derivative = data.derivatives[0].input;}), bounds)).toThrow('verification-failed');
      expect(() => decodeDifferentialArtifact(fresh(), s.f, altered(wire, data => {data.construction[1].rule = [];}), bounds)).toThrow('verification-failed');
      expect(() => decodeDifferentialArtifact(fresh(), s.f, altered(wire, data => {data.elements[0].denominator[0].scalar = ['2', '2'];}), bounds)).toThrow('invalid-input');
    } finally {disabled.mockRestore();}
  });
  it('binds algebraic construction, values, derivatives and condition coverage in both envelope versions', () => {
    const s = quadratic(), proof = differentiateAlgebraic(s.ctx, s.owner, s.a, bounds);
    const artifacts = [
      [encodeAlgebraicExtension(s.ctx, s.owner.ring, s.relation, s.owner, bounds), (data: unknown) => decodeAlgebraicExtension(fresh(), s.owner.ring, s.relation, data, bounds)],
      [encodeAlgebraicValue(s.ctx, s.owner, s.a, bounds), (data: unknown) => decodeAlgebraicValue(fresh(), s.owner, data, bounds)],
      [encodeAlgebraicDerivative(s.ctx, s.owner, s.a, proof.derivative, proof, bounds), (data: unknown) => decodeAlgebraicDerivative(fresh(), s.owner, s.a, proof.derivative, data, bounds)],
    ] as const;
    const spies = [vi.spyOn(algebraicDerivative, 'differentiateAlgebraicWithin'), vi.spyOn(factorization, 'factorAlgebraicPolynomialWithin')];
    for (const spy of spies) spy.mockImplementation(() => {throw Error('producer disabled');});
    try {
      for (const [wire, decode] of artifacts) {
        expect(wire).toMatchObject({version: 2}); expect(() => decode(wire)).not.toThrow();
        expect(() => decode({tag: (wire as Envelope).tag, version: 1, ...body(wire)})).not.toThrow();
        expect(() => decode(altered(wire, data => {data.conditions.pop();}))).toThrow('verification-failed');
        expect(() => decode(altered(wire, data => {data.trusted = true;}))).toThrow('invalid-input');
        expect(() => decode({...wire as Envelope, trusted: true})).toThrow('invalid-input');
      }
      const [wire, decode] = artifacts[2];
      expect(() => decode(altered(wire, data => {data.evidence.derivative = data.evidence.input;}))).toThrow('verification-failed');
      for (const limit of [{artifactDepth: 1}, {artifactNodes: 1}, {artifactBytes: 1}])
        expect(() => decodeAlgebraicValue(fresh(), s.owner, artifacts[1][0], {...bounds, ...limit})).toThrow('resource-limit');
    } finally {vi.restoreAllMocks();}
  });
});
