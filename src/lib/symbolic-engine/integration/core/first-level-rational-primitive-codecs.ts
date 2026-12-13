// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { type ArithmeticRationalDomain } from './transcendental-domain';
import { demand, type ExecutionContext } from './execution';
import type { DifferentialField, DifferentialElement as E } from './differential-field';
import { verifyFirstLevelLogTerm, type FirstLevelLogTerm, type FirstLevelPrimitive, type FirstLevelPrimitiveDerivative } from './first-level-rational-primitive';
import type { FirstLevelCondition } from './first-level-rational-conditions';
import { SquareFreeQuotientAlgebra } from './quotient-algebra';
import {differentialOwnerChain} from './differential-owner-chain';
import * as w from './decision-wire-algebra';
import {stackCodec,codecChild} from './stack-codec';
/** Fixed owner chain, never inference from variable names or an untrusted level. */
export function differentialValueCodec(ctx: ExecutionContext, owner: DifferentialField): w.EvidenceCodec<E> {
  const levels = differentialOwnerChain(ctx, owner).levels, base = levels[0];
  demand(base.kind === 'rational', 'domain-mismatch', 'wire rational coefficient base');
  let codec: w.EvidenceCodec<E> = w.mappedCodec(ctx, w.scalar(ctx), v => {
    base.assert(ctx, v); demand(v.kind === 'scalar', 'domain-mismatch', 'wire rational'); return v.value;
  }, v => base.scalar(ctx, v));
  for (let i = 1; i < levels.length; i++) {
    ctx.tick(); const field = levels[i], fraction = w.fraction(ctx, field.fractions!, codec);
    codec = w.mappedCodec(ctx, fraction, v => {
      field.assert(ctx, v); demand(v.kind === 'fraction', 'domain-mismatch', 'wire fraction'); return v.value;
    }, v => field.fraction(ctx, v));
  }
  return codec;
}
export function firstLevelPrimitiveCodecs<D extends ArithmeticRationalDomain>(ctx: ExecutionContext, d: D) {
  const e = differentialValueCodec(ctx, d.field), p = w.polynomial(ctx, d.fz, e), q = w.polynomial(ctx, d.z, w.scalar(ctx));
  const derivative = w.structure(ctx, { input: e, derivative: e });
  const termParts=(algebra:SquareFreeQuotientAlgebra<E>)=>w.structure(ctx,{modulus:q,weight:q,argument:p,
    inverse:w.unitEvidence(ctx,algebra,p),norm:e,normEvidence:w.prsEvidence(ctx,p,e)});
  const term: w.EvidenceCodec<FirstLevelLogTerm<D>> =stackCodec(ctx,(direction,value)=>{
    if(direction==='encode'){
      const t=value as FirstLevelLogTerm<D>;
      verifyFirstLevelLogTerm(ctx, d, t);
      return {children:[codecChild(termParts(t.algebra),t)],finish:values=>values[0]};
    }else{
      const raw = w.record(ctx, value, ['modulus', 'weight', 'argument', 'inverse', 'norm', 'normEvidence']);
      const modulus = q.decode(raw.modulus), algebra = new SquareFreeQuotientAlgebra(ctx, d.fz, d.lift(ctx, modulus));
      const parts=termParts(algebra);
      return {children:[codecChild(parts,raw)],finish:values=>{
        const result=Object.freeze({domain:d,algebra,...values[0] as ReturnType<typeof parts.decode>});
        verifyFirstLevelLogTerm(ctx,d,result);return result;
      }};
    }
  });
  const primitive: w.EvidenceCodec<FirstLevelPrimitive<D>> = w.mappedCodec(ctx,w.structure(ctx,{fieldPart:e,terms:w.list(ctx,term)}),
    v=>{demand(v.domain===d,'domain-mismatch','primitive wire owner');return v;},v=>Object.freeze({domain:d,...v}));
  const proof: w.EvidenceCodec<FirstLevelPrimitiveDerivative> = w.structure(ctx, {
    field: derivative, terms: w.list(ctx, w.structure(ctx, { coefficients: w.list(ctx, derivative), logarithmicDerivative: p,
      trace: w.structure(ctx, { columns: w.list(ctx, p), trace: e }) })), derivative: e,
  });
  const path: w.EvidenceCodec<string> = { encode: v => v, decode(v) { ctx.tick(); demand(typeof v === 'string', 'invalid-input', 'condition path'); ctx.allocate(v.length); return v; } };
  const condition: w.EvidenceCodec<FirstLevelCondition> = w.structure(ctx, {
    category: w.literal(ctx, 'construction', 'outer-denominator', 'coefficient-denominator', 'log-norm'), path, value: e,
  });
  return { e, p, q, derivative, primitive, proof, term, conditions: w.list(ctx, condition) };
}
