// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { inspectExactArtifact as inspect } from './artifact-bounds';
import { demand, type ExecutionContext } from './execution';
import { DifferentialField, assertDifferentialFieldOwner, checkDifferentialBounds, type DifferentialBounds, type DifferentialElement as E } from './differential-field';
import { verifyComposedDifferentialDerivative as verifyDerivative, type DerivativeEvidence } from './differential-derivative';
import { requireRationalVariable, verifyAdmission, type FunctionAdmission } from './differential-admission';
import type { Polynomial } from './polynomial';
import type { SquareFreeDecomposition } from './polynomial-square-free';
import {differentialOwnerChain} from './differential-owner-chain';
import {differentialWireWriter} from './differential-wire-writer';
import {differentialWireElements} from './differential-wire-elements';
import {unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import * as checked from './decision-wire-algebra';

export interface DifferentialArtifactSelection {
  readonly elements: readonly E[];
  readonly derivatives: readonly DerivativeEvidence[];
}
export interface DifferentialArtifactReplay extends DifferentialArtifactSelection { readonly owner: DifferentialField }

function record(v: unknown, keys: readonly string[]): Record<string, unknown> {
  demand(v !== null && typeof v === 'object' && !Array.isArray(v), 'invalid-input', 'artifact record');
  demand(Object.keys(v).length === keys.length && keys.every(k => Object.hasOwn(v, k)), 'invalid-input', 'artifact record keys');
  return v as Record<string, unknown>;
}
function array(v: unknown): unknown[] { demand(Array.isArray(v), 'invalid-input', 'artifact array'); return v; }
function text(v: unknown): string { demand(typeof v === 'string', 'invalid-input', 'artifact string'); return v; }
function integer(ctx: ExecutionContext, v: unknown): bigint {
  const s = text(v); ctx.integerText(s);
  demand(/^(0|-?[1-9][0-9]*)$/.test(s), 'invalid-input', 'artifact integer');
  const n = BigInt(s); ctx.integer(n); return n;
}
function tower(ctx: ExecutionContext, owner: DifferentialField, bounds: DifferentialBounds): DifferentialField[] {
  checkDifferentialBounds(ctx,bounds);
  const chain = differentialOwnerChain(ctx, owner);

  ctx.allocate(chain.levels.length); return [...chain.levels];
}
function encode(ctx: ExecutionContext, owner: DifferentialField, selection: DifferentialArtifactSelection, bounds: DifferentialBounds): unknown {
  checkDifferentialBounds(ctx, bounds);
  const owners = tower(ctx, owner, bounds);
  for (const o of owners) if (o.admission) verifyAdmission(ctx, o, o.admission);
  const w = differentialWireWriter(ctx, owners);
  ctx.allocate(selection.elements.length + selection.derivatives.length + 5);
  for (const d of selection.derivatives) verifyDerivative(ctx, d.input.owner, d.input, d);
  const construction = w.construction(), elements = w.graph.list(selection.elements.map(e => w.element(e))),
    derivatives = w.graph.list(selection.derivatives.map(w.derivative));
  const payload = w.graph.finish(w.graph.record([['construction', construction], ['elements', elements], ['derivatives', derivatives]]));
  const result = Object.freeze({tag: 'differential-field-artifact', version: 2, payload});
  inspect(ctx, bounds, result); return result;
}
export function encodeDifferentialArtifact(ctx: ExecutionContext, owner: DifferentialField,
  selection: DifferentialArtifactSelection, bounds: DifferentialBounds): unknown {
  return ctx.operation(() => encode(ctx, owner, selection, bounds));
}

/** Rebuild owned values and replay claims. No differentiation or admission producers. */
function decode(ctx: ExecutionContext, expected: DifferentialField, data: unknown,
  bounds: DifferentialBounds, bindBase: boolean, bindOwner = false): DifferentialArtifactReplay {
  return ctx.operation(() => {
    checkDifferentialBounds(ctx, bounds); inspect(ctx, bounds, data);
    demand(data !== null && typeof data === 'object', 'invalid-input', 'differential artifact');
    const version = Object.getOwnPropertyDescriptor(data, 'version')?.value;
    const envelope = checked.record(ctx, data, version === 2 ? ['tag', 'version', 'payload'] : ['tag', 'version', 'construction', 'elements', 'derivatives']);
    demand(envelope.tag === 'differential-field-artifact' && (version === 1 || version === 2), 'invalid-input', 'differential artifact version');
    const root = version === 2 ? checked.record(ctx, unpackRecursiveArtifactGraph(ctx, envelope.payload, bounds), ['construction', 'elements', 'derivatives']) : envelope;
    const descriptors = array(root.construction), owners: DifferentialField[] = [];

    demand(descriptors.length > 0, 'invalid-input', 'empty field construction'); ctx.allocate(descriptors.length);
    if (bindBase) {
      assertDifferentialFieldOwner(ctx, expected); requireRationalVariable(ctx, expected);
      demand(descriptors.length === 3, 'domain-mismatch', 'one extension over Q(x) required');
    }
    let element = differentialWireElements(ctx, owners);
    const polynomial = (v: unknown, o: DifferentialField): Polynomial<E> => {
      const cs = array(v); ctx.degree(cs.length - 1); ctx.allocate(cs.length);
      const result = o.fractions!.ring.make(ctx, cs.map(c => element(c, o.height - 1)));
      demand(result.coefficients.length === cs.length, 'invalid-input', 'noncanonical polynomial'); return result;
    };
    const derivative = (v: unknown, level?: number): DerivativeEvidence => {
      const r = record(v, ['input', 'derivative']); ctx.allocate(2);
      return Object.freeze({ input: element(r.input, level), derivative: element(r.derivative, level) });
    };
    const decomposition = (v: unknown, o: DifferentialField): SquareFreeDecomposition<E> => {
      const r = record(v, ['scalar', 'factors']), factors = array(r.factors); ctx.allocate(2 + 3 * factors.length);
      return Object.freeze({ scalar: element(r.scalar, o.height - 1), factors: Object.freeze(factors.map(v => {
        const f = record(v, ['factor', 'multiplicity']);
        demand(typeof f.multiplicity === 'number' && Number.isSafeInteger(f.multiplicity) && f.multiplicity > 0,
          'invalid-input', 'factor multiplicity'); ctx.degree(f.multiplicity);
        return Object.freeze({ factor: polynomial(f.factor, o), multiplicity: f.multiplicity });
      })) });
    };
    const admission = (v: unknown, o: DifferentialField): FunctionAdmission => {
      demand(v !== null && typeof v === 'object' && 'kind' in v, 'invalid-input', 'admission record');
      const exponential = v.kind === 'exponential';
      const r = record(v, ['kind', 'argument', 'derivative', 'denominator', 'conditions', ...(exponential
        ? ['obstruction', 'arguments', 'exponents'] : ['semantics', 'numerator', 'residueSide', 'residue'])]);
      const cs = array(r.conditions); ctx.allocate(12 + cs.length);
      const common = { argument: element(r.argument, o.height), derivative: derivative(r.derivative, o.height),
        denominator: decomposition(r.denominator, o), conditions: Object.freeze(cs.map(c => polynomial(c, o))) };
      if (exponential) {
        demand(r.obstruction === 'finite-pole' || r.obstruction === 'polynomial-part', 'invalid-input', 'exponential obstruction');
        const args = array(r.arguments), ns = array(r.exponents); ctx.allocate(args.length + ns.length);
        return Object.freeze({ ...common, kind: 'exponential', obstruction: r.obstruction,
          arguments: Object.freeze(args.map(a => element(a, o.height))), exponents: Object.freeze(ns.map(n => integer(ctx, n))) });
      }
      demand(r.kind === 'logarithmic' && r.semantics === 'chosen-local-log'
        && (r.residueSide === 'numerator' || r.residueSide === 'denominator'), 'invalid-input', 'log admission');
      return Object.freeze({ ...common, kind: 'logarithmic', semantics: r.semantics, residueSide: r.residueSide,
        residue: integer(ctx, r.residue), numerator: decomposition(r.numerator, o) });
    };
    for (let i = 0; i < descriptors.length; i++) {
      ctx.tick();
      if (i === 0) {
        const r = record(descriptors[i], ['kind']); demand(r.kind === 'rational', 'invalid-input', 'base field descriptor');
        owners.push(bindBase ? expected.parent! : DifferentialField.rationals(ctx, bounds)); continue;
      }
      const r = record(descriptors[i], ['kind', 'variable', 'rule', 'admission']), parent = owners[i - 1];
      const cs = array(r.rule); ctx.degree(cs.length - 1); ctx.allocate(cs.length);
      const rule = cs.map(c => element(c, i - 1)), variable = text(r.variable);
      let field: DifferentialField;
      if (bindBase && i === 1) {
        demand(r.kind === 'variable' && r.admission === null && variable === expected.fractions!.ring.variable,
          'domain-mismatch', 'bound differential base');
        field = expected;
      } else if (r.kind === 'variable') {
        demand(r.admission === null, 'invalid-input', 'variable admission');
        field = DifferentialField.rationalFunctions(ctx, parent, variable, bounds);
      } else {
        demand(r.kind === 'formal', 'invalid-input', 'extension kind');
        field = r.admission === null ? DifferentialField.formal(ctx, parent, variable, rule, bounds)
          : DifferentialField.certified(ctx, parent, variable, rule, bounds, admission(r.admission, parent));
      }
      demand(field.rule!.coefficients.length === rule.length && field.fractions!.ring.equal(ctx, field.rule!, field.fractions!.ring.make(ctx, rule)),
        'verification-failed', 'derivation descriptor');
      owners.push(field);
    }
    // Compare the explicitly expected construction, never just printed names.
    const expectedWriter = differentialWireWriter(ctx, tower(ctx, expected, bounds));
    const expectedWire = expectedWriter.graph.finish(expectedWriter.construction());
    const expectedBytes = inspect(ctx, bounds, expectedWire);
    if (bindBase) ctx.allocate(2);
    const actualWriter = differentialWireWriter(ctx, bindBase ? owners.slice(0, 2) : owners);
    const actualWire = actualWriter.graph.finish(actualWriter.construction()), actualBytes = inspect(ctx, bounds, actualWire);
    ctx.allocate(expectedBytes + actualBytes);
    demand(JSON.stringify(expectedWire) === JSON.stringify(actualWire), 'domain-mismatch', 'unexpected differential construction');
    if (bindOwner) {
      // Only after full fresh construction replay and exact descriptor comparison.
      const bound = tower(ctx, expected, bounds);
      for (const field of bound) {
        assertDifferentialFieldOwner(ctx, field);
        if (field.admission) verifyAdmission(ctx, field, field.admission);
      }
      ctx.allocate(bound.length); owners.splice(0, owners.length, ...bound);
      element = differentialWireElements(ctx, owners);
    }
    const es = array(root.elements), ds = array(root.derivatives); ctx.allocate(es.length + ds.length + 3);
    const elements = Object.freeze(es.map(e => element(e))), derivatives = Object.freeze(ds.map(d => derivative(d)));
    for (const d of derivatives) verifyDerivative(ctx, d.input.owner, d.input, d);
    return Object.freeze({ owner: owners.at(-1)!, elements, derivatives });
  });
}

/** Existing decoder retains its fully fresh tower and expected-construction check. */
export function decodeDifferentialArtifact(ctx: ExecutionContext, expected: DifferentialField, data: unknown,
  bounds: DifferentialBounds): DifferentialArtifactReplay {
  return decode(ctx, expected, data, bounds, false);
}
/** Private composition boundary: replay one new extension over the supplied Q(x).
 * The calling decision verifier must bind that extension to its expected function. */
export function decodeDifferentialArtifactOverBase(ctx: ExecutionContext, base: DifferentialField, data: unknown,
  bounds: DifferentialBounds): DifferentialArtifactReplay {
  return decode(ctx, base, data, bounds, true);
}
/** Composition boundary: verify the entire saved construction before binding
 * selected values to the explicitly supplied owner. Existing decoders stay fresh. */
export function decodeDifferentialArtifactInOwner(ctx: ExecutionContext, expected: DifferentialField, data: unknown,
  bounds: DifferentialBounds): DifferentialArtifactReplay {
  assertDifferentialFieldOwner(ctx, expected);
  return decode(ctx, expected, data, bounds, false, true);
}
