// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {setup,bounds} from '../differential-test-support';
import {ExecutionContext} from '../execution';
import {DifferentialField,type DifferentialBounds} from '../differential-field';
import {CertifiedTowerView} from '../recursive-certified-tower';
import {certifyStructuredDifferentialExtensionWithin} from '../structured-differential-admission';
import {differentiateWithin} from '../differential-derivative';

export type DeepTowerKind='exponential'|'logarithm'|'mixed-exp-first'|'mixed-log-first';
/** Explicit fixture height is independent of the execution/resource profile. */
export function deepCertifiedTower(height:number,kind:DeepTowerKind,ctx?:ExecutionContext){
  const s=setup(ctx),deep:DifferentialBounds={...bounds};
  const view=s.ctx.operation(()=>{
    let view=CertifiedTowerView.rationalFunctions(s.ctx,s.f,deep);
    for(let level=2;level<=height;level++){
      const logarithm=kind==='logarithm'||(kind==='mixed-exp-first'&&level%2===1)||(kind==='mixed-log-first'&&level%2===0);
      let argument;
      if(logarithm)argument=kind==='logarithm'?view.owner.generator(s.ctx):view.owner.embed(s.ctx,s.p([level,1]));
      else{
        s.ctx.allocate(level);const coefficients=Array(level).fill(s.q.fromInteger(s.ctx,0n));coefficients[level-1]=s.q.fromInteger(s.ctx,1n);
        argument=view.owner.embed(s.ctx,s.f.make(s.ctx,coefficients));
      }
      const construction=Object.freeze({kind:logarithm?'logarithm' as const:'exponential' as const,argument});
      const derivative=differentiateWithin(s.ctx,view.owner,argument).derivative;
      const rate=logarithm?view.owner.exactDivide(s.ctx,derivative,argument):derivative;
      const owner=DifferentialField.formal(s.ctx,view.owner,`t${level}`,logarithm?[rate]:[view.owner.fromInteger(s.ctx,0n),rate],deep);
      const decision=certifyStructuredDifferentialExtensionWithin(s.ctx,view,owner,construction,deep);
      if(decision.kind!=='admitted')throw Error('independently known deep exp/log construction');view=decision.view;
    }
    return view;
  });
  return {...s,view,owner:view.owner,bounds:deep};
}

/** A nonzero primitive using the base, a middle generator and the top one. */
export function deepCrossLevelPrimitive(s:ReturnType<typeof deepCertifiedTower>){
  let middle=s.view;const target=Math.floor(s.owner.height/2);
  while(middle.owner.height>target)middle=middle.parent!;
  const f=s.owner,c=s.ctx;
  return f.add(c,f.embed(c,s.x),f.add(c,f.embed(c,middle.owner.generator(c)),f.generator(c)));
}
