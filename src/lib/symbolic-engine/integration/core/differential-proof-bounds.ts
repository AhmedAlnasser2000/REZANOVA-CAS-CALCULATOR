// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {ExecutionContext} from './execution';
import type {DifferentialBounds} from './differential-field';
const scopes=new WeakMap<object,Map<string,object>>();
/** Exact bound values, interned only inside the current checked operation.
 * Callers validate the bounds first. This is a reuse key, never proof. */
export function differentialProofBounds(ctx:ExecutionContext,bounds:DifferentialBounds):object{
  const token=ctx.operationToken!;
  const key=`${bounds.artifactDepth}:${bounds.artifactNodes}:${bounds.artifactBytes}`;ctx.allocate(key.length+1);
  let table=scopes.get(token);if(!table){ctx.allocate(2);table=new Map();scopes.set(token,table);ctx.onOperationEnd(()=>scopes.delete(token));}
  let value=table.get(key);if(!value){ctx.allocate(7);value=Object.freeze({...bounds});table.set(key,value);}return value;
}
