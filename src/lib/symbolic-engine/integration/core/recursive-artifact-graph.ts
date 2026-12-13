// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Exact data sharing for the new recursive tags; references carry no proof authority. */
import { demand, type ExecutionContext } from './execution';
import { checkArtifactBounds, inspectExactArtifact, type ExactArtifactBounds } from './artifact-bounds';
import * as w from './decision-wire-algebra';
import {exactDataEntries} from './exact-data-entries';

type Atom = null | string | number | boolean;
export type RecursiveArtifactNode = readonly ['atom', Atom] | readonly ['list', readonly number[]] | readonly ['record', readonly string[], readonly number[]];
export interface RecursiveArtifactGraph { readonly root: number; readonly nodes: readonly RecursiveArtifactNode[] }
function signature(ctx: ExecutionContext, node: RecursiveArtifactNode): string {
  let capacity = 32;
  if (node[0] === 'atom') capacity += typeof node[1] === 'string' ? node[1].length * 6 : 24;
  else if (node[0] === 'list') capacity += node[1].length * 20;
  else { capacity += node[2].length * 20; for (const key of node[1]) capacity += key.length * 6 + 4; }
  ctx.allocate(capacity); const key = JSON.stringify(node); ctx.allocate(key.length); return key;
}
/** The existing postorder graph builder also accepts direct codec emissions.
 * Handles are local transport indices and carry no mathematical authority. */
export function recursiveArtifactGraphWriterWithin(ctx: ExecutionContext) {
  let finished = false;
  const nodes: RecursiveArtifactNode[] = [], ids = new Map<string, number>(), active = new Set<object>();
  const completed = new WeakMap<object, number>();
  type Frame = {value: object; entries: ReturnType<typeof exactDataEntries>; keys: string[]; refs: number[]; array: boolean};
  ctx.allocate(4); const frames: Frame[] = [];
  function intern(node: RecursiveArtifactNode): number {
    demand(!finished, 'invalid-input', 'finished recursive graph writer');
    const key = signature(ctx, node), previous = ids.get(key); if (previous !== undefined) return previous;
    ctx.allocate(3 + key.length); const id = nodes.length; demand(Number.isSafeInteger(id), 'invalid-input', 'recursive graph index');
    nodes.push(Object.freeze(node)); ids.set(key, id); return id;
  }
  let suppliedReferences: WeakMap<object, number> | undefined;
  function enter(value: unknown): number | undefined {
    ctx.tick();
    if (value !== null && typeof value === 'object') {
      const supplied = suppliedReferences?.get(value);
      if (supplied !== undefined) {reference(supplied); return supplied;}
    }
    if (value === null || typeof value === 'string' || typeof value === 'boolean' || typeof value === 'number') {
      demand(typeof value !== 'number' || Number.isSafeInteger(value), 'invalid-input', 'recursive graph atom'); ctx.allocate(2); return intern(['atom', value]);
    }
    demand(typeof value === 'object' && value !== null && !active.has(value), 'invalid-input', 'recursive graph data/cycle');
    const previous = completed.get(value); if (previous !== undefined) return previous;
    ctx.allocate(9); active.add(value);
    frames.push({value, entries: exactDataEntries(ctx, value), keys: [], refs: [], array: Array.isArray(value)});
    return undefined;
  }
  function append(input: unknown, references?: WeakMap<object, number>): number {
  suppliedReferences = references;
  let result = enter(input);
  while (frames.length) {
    ctx.tick(); const frame = frames[frames.length - 1];
    if (result !== undefined) {ctx.allocate(1); frame.refs.push(result); result = undefined;}
    const next = frame.entries.next();
    if (next.done) {
      result = intern(frame.array ? ['list', Object.freeze(frame.refs)]
        : ['record', Object.freeze(frame.keys), Object.freeze(frame.refs)]);
      ctx.allocate(2); completed.set(frame.value, result); active.delete(frame.value); frames.pop();
    } else {
      const [key, child] = next.value;
      if (!frame.array) {ctx.allocate(key.length + 1); frame.keys.push(key);}
      result = enter(child);
    }
  }
  suppliedReferences = undefined; return result!;
  }
  const reference = (id: number) => demand(Number.isSafeInteger(id) && id >= 0 && id < nodes.length,
    'invalid-input', 'recursive graph writer reference');
  const atom = (value: Atom) => {
    demand(value === null || typeof value === 'string' || typeof value === 'boolean' || typeof value === 'number' && Number.isSafeInteger(value),
      'invalid-input', 'recursive graph writer atom'); ctx.allocate(2); return intern(['atom', value]);
  };
  const list = (refs: readonly number[]) => {
    ctx.allocate(refs.length + 2); for (const id of refs) {ctx.tick(); reference(id);}
    return intern(['list', Object.freeze([...refs])]);
  };
  const record = (entries: readonly (readonly [string, number])[]) => {
    ctx.allocate(entries.length * 3 + 3); const keys: string[] = [], refs: number[] = [], names = new Set<string>();
    for (const [key, id] of entries) {
      ctx.tick(); demand(typeof key === 'string' && !names.has(key), 'invalid-input', 'recursive graph writer keys');
      reference(id); ctx.allocate(key.length + 1); names.add(key); keys.push(key); refs.push(id);
    }
    return intern(['record', Object.freeze(keys), Object.freeze(refs)]);
  };
  const finish = (root: number): RecursiveArtifactGraph => {
    demand(!finished, 'invalid-input', 'finished recursive graph writer');
    reference(root); demand(root === nodes.length - 1, 'invalid-input', 'recursive graph writer complete root');
    ctx.allocate(3); const seen = new Set<number>(), pending = [root];
    while (pending.length) {
      ctx.tick(); const id = pending.pop()!; if (seen.has(id)) continue;
      ctx.allocate(1); seen.add(id); const node = nodes[id];
      if (node[0] !== 'atom') {const edges = node[0] === 'list' ? node[1] : node[2]; ctx.allocate(edges.length); for (const edge of edges) pending.push(edge);}
    }
    demand(seen.size === nodes.length, 'invalid-input', 'unreachable recursive graph writer data');
    ctx.allocate(2); finished = true; return Object.freeze({root, nodes: Object.freeze(nodes)});
  };
  return {atom, list, record, append, finish};
}
export function buildRecursiveArtifactGraphWithin(ctx: ExecutionContext, input: unknown): RecursiveArtifactGraph {
  const writer = recursiveArtifactGraphWriterWithin(ctx); return writer.finish(writer.append(input));
}
/** Compose one additional transport field after an evidence recording scope.
 * Re-intern existing postorder nodes without materializing logical data. */
export function extendRecursiveArtifactRecordGraphWithin(ctx:ExecutionContext,graph:RecursiveArtifactGraph,name:string,input:unknown):RecursiveArtifactGraph{
  const root=graph.nodes[graph.root];demand(root?.[0]==='record'&&!root[1].includes(name),'invalid-input','extend exact graph record');
  const writer=recursiveArtifactGraphWriterWithin(ctx);ctx.allocate(graph.nodes.length);const ids:number[]=[];
  for(let i=0;i<graph.root;i++){
    ctx.tick();const node=graph.nodes[i];if(node[0]==='atom')ids.push(writer.atom(node[1]));
    else if(node[0]==='list'){ctx.allocate(node[1].length);ids.push(writer.list(node[1].map(id=>ids[id])));}
    else{ctx.allocate(node[1].length*2);ids.push(writer.record(node[1].map((key,j)=>[key,ids[node[2][j]]] as const)));}
  }
  ctx.allocate(root[1].length*2+2);const entries=root[1].map((key,i)=>[key,ids[root[2][i]]] as const);
  return writer.finish(writer.record([...entries,[name,writer.append(input)]]));
}
export function packRecursiveArtifactGraph(ctx: ExecutionContext, input: unknown, bounds: ExactArtifactBounds): RecursiveArtifactGraph {
  checkArtifactBounds(ctx, bounds); const graph=buildRecursiveArtifactGraphWithin(ctx,input);inspectExactArtifact(ctx,bounds,graph);return graph;
}
/** Topological order, exact shapes, uniqueness and reachability are all checked. */
export function replayRecursiveArtifactGraphWithin(ctx: ExecutionContext, data: unknown): unknown {
  const raw = w.record(ctx, data, ['root', 'nodes']), nodes = w.array(ctx, raw.nodes), root = w.integer(ctx).decode(raw.root);
  demand(nodes.length > 0 && root === nodes.length - 1, 'invalid-input', 'recursive graph complete root');
  ctx.allocate(nodes.length * 3); const values: unknown[] = [], edges: (readonly number[])[] = [], signatures = new Set<string>();
  function references(value: unknown, index: number): readonly number[] {
    const source = w.array(ctx, value); ctx.allocate(source.length);
    return Object.freeze(source.map(ref => { const n = w.integer(ctx).decode(ref); demand(n < index, 'invalid-input', 'recursive graph forward/cyclic reference'); return n; }));
  }
  for (let i = 0; i < nodes.length; i++) {
    ctx.tick(); const n = w.array(ctx, nodes[i]); let node: RecursiveArtifactNode, value: unknown, children: readonly number[];
    if (n[0] === 'atom') {
      demand(n.length === 2 && (n[1] === null || typeof n[1] === 'string' || typeof n[1] === 'boolean' || typeof n[1] === 'number' && Number.isSafeInteger(n[1])), 'invalid-input', 'recursive graph atom shape');
      node = ['atom', n[1] as Atom]; value = n[1]; children = Object.freeze([]);
    } else if (n[0] === 'list') {
      demand(n.length === 2, 'invalid-input', 'recursive graph list shape'); children = references(n[1], i); ctx.allocate(children.length);
      value = Object.freeze(children.map(ref => values[ref])); node = ['list', children];
    } else {
      demand(n[0] === 'record' && n.length === 3, 'invalid-input', 'recursive graph record shape');
      const keys = w.array(ctx, n[1]); children = references(n[2], i);
      demand(keys.length === children.length, 'invalid-input', 'recursive graph property coverage'); ctx.allocate(keys.length * 2);
      const names = new Set<string>(), record: Record<string, unknown> = Object.create(null);
      for (let j = 0; j < keys.length; j++) {
        const key = keys[j]; demand(typeof key === 'string' && !names.has(key), 'invalid-input', 'recursive graph record key'); ctx.allocate(key.length + 1);
        names.add(key); record[key] = values[children[j]];
      }
      value = Object.freeze(record); node = ['record', keys as readonly string[], children];
    }
    const key = signature(ctx, node); demand(!signatures.has(key), 'invalid-input', 'duplicate recursive graph node'); ctx.allocate(key.length + 2); signatures.add(key);
    values.push(value); edges.push(children);
  }
  ctx.allocate(nodes.length); const reached = new Set<number>(), pending = [root];
  while (pending.length) {
    ctx.tick(); const id = pending.pop()!; if (reached.has(id)) continue;
    ctx.allocate(edges[id].length + 1); reached.add(id); for (const child of edges[id]) pending.push(child);
  }
  demand(reached.size === nodes.length, 'invalid-input', 'unreachable recursive graph evidence'); return values[root];
}

/** Existing tags retain their complete physical-data bound and format. New
 * private edge codecs must bound their whole stored data before composing the
 * same strict graph verifier; temporary decoded edges stay cumulatively charged. */
export function unpackRecursiveArtifactGraph(ctx: ExecutionContext, data: unknown, bounds: ExactArtifactBounds): unknown {
  checkArtifactBounds(ctx,bounds);inspectExactArtifact(ctx,bounds,data);
  const format=data!==null&&typeof data==='object'?Object.getOwnPropertyDescriptor(data,'format'):undefined;
  if(format&&'value' in format&&format.value===recursiveArtifactGraphBlockFormat)return unpackGraphBlocksWithin(ctx,data);
  return replayRecursiveArtifactGraphWithin(ctx,data);
}

export function encodeRecursiveArtifactEdgesWithin(ctx:ExecutionContext,edges:readonly number[]):string{ctx.allocate(edges.length*18+1);for(const edge of edges){ctx.tick();demand(Number.isSafeInteger(edge)&&edge>=0,'invalid-input','artifact edge index');}return edges.join(',');}
export function decodeRecursiveArtifactEdgesWithin(ctx:ExecutionContext,value:unknown,index:number,maximum:number):readonly number[]{
 demand(typeof value==='string','invalid-input','artifact decimal edges');ctx.allocate(value.length+1);const edges:number[]=[];let number=0,digits=0,zero=false;
 for(let i=0;i<=value.length;i++){ctx.tick();const code=i===value.length?44:value.charCodeAt(i);if(code===44){if(value.length===0)return Object.freeze([]);demand(digits>0&&number<index,'invalid-input','artifact backward edge coverage');if(edges.length+2>maximum)ctx.exhaust('differential-artifact-nodes');ctx.allocate(1);edges.push(number);number=0;digits=0;zero=false;continue;}
  demand(code>=48&&code<=57&&(!zero||digits===0),'invalid-input','canonical artifact decimal index');zero=digits===0&&code===48;number=number*10+code-48;digits++;demand(Number.isSafeInteger(number),'invalid-input','safe artifact edge index');
 }
 return Object.freeze(edges);
}
export const recursiveArtifactGraphBlockFormat='canonical-decimal-edge-blocks-v1';
/** Direct native graphs use flat atom/schema blocks and string adjacency. This
 * removes per-node container overhead without changing a logical graph node,
 * reference, atom or mathematical codec. Original edge readers stay intact. */
export function packRecursiveArtifactGraphBlocksWithin(ctx:ExecutionContext,graph:RecursiveArtifactGraph,bounds:ExactArtifactBounds):unknown{
 checkArtifactBounds(ctx,bounds);ctx.allocate(graph.nodes.length*2+7);
 const atoms:unknown[]=[],records:(readonly string[])[]=[],schemas=new Map<string,number>(),nodes:string[]=[];
 for(const node of graph.nodes){
  ctx.tick();if(node[0]==='atom'){ctx.allocate(4);nodes.push(`a:${atoms.length}`);atoms.push(node[1]);continue;}
  if(node[0]==='list'){const edges=encodeRecursiveArtifactEdgesWithin(ctx,node[1]);ctx.allocate(edges.length+3);nodes.push(`l:${edges}`);continue;}
  let size=2;for(const name of node[1])size+=name.length*6+3;ctx.allocate(size);const signature=JSON.stringify(node[1]);let index=schemas.get(signature);
  if(index===undefined){index=records.length;ctx.allocate(signature.length+node[1].length+3);schemas.set(signature,index);records.push(node[1]);}
  const edges=encodeRecursiveArtifactEdgesWithin(ctx,node[2]);ctx.allocate(edges.length+30);nodes.push(`r:${index}:${edges}`);
 }
 const data=Object.freeze({format:recursiveArtifactGraphBlockFormat,root:graph.root,atoms:Object.freeze(atoms),records:Object.freeze(records),nodes:Object.freeze(nodes)});
 inspectExactArtifact(ctx,bounds,data);return data;
}
function blockIndex(ctx:ExecutionContext,value:string):number{
 demand(value.length>0&&(value.length===1||value[0]!=='0'),'invalid-input','canonical graph block index');let n=0;
 for(let i=0;i<value.length;i++){ctx.tick();const digit=value.charCodeAt(i)-48;demand(digit>=0&&digit<=9,'invalid-input','graph block index');n=n*10+digit;demand(Number.isSafeInteger(n),'invalid-input','safe graph block index');}return n;
}
function unpackGraphBlocksWithin(ctx:ExecutionContext,data:unknown):unknown{
 const raw=w.record(ctx,data,['format','root','atoms','records','nodes']),atoms=w.array(ctx,raw.atoms),schemas=w.array(ctx,raw.records),source=w.array(ctx,raw.nodes);
 ctx.allocate(source.length+schemas.length+3);const records:(readonly string[])[]=[],namesSeen=new Set<string>();
 for(const entry of schemas){
  const names=w.array(ctx,entry);demand(names.every(name=>typeof name==='string'),'invalid-input','graph block record names');let size=2;for(const name of names)size+=(name as string).length*6+3;
  ctx.allocate(size);const key=JSON.stringify(names);demand(!namesSeen.has(key),'invalid-input','duplicate graph block schema');ctx.allocate(key.length+1);namesSeen.add(key);records.push(names as readonly string[]);
 }
 let atomIndex=0;const usedSchemas=new Set<number>(),nodes:RecursiveArtifactNode[]=[];
 for(let i=0;i<source.length;i++){
  ctx.tick();const line=source[i];demand(typeof line==='string'&&line.length>=2&&line[1]===':','invalid-input','graph block node');ctx.allocate(line.length+2);
  if(line[0]==='a'){
   const index=blockIndex(ctx,line.slice(2));demand(index===atomIndex&&index<atoms.length,'invalid-input','complete graph block atoms');atomIndex++;
   nodes.push(Object.freeze(['atom',atoms[index]]) as RecursiveArtifactNode);continue;
  }
  if(line[0]==='l'){nodes.push(Object.freeze(['list',decodeRecursiveArtifactEdgesWithin(ctx,line.slice(2),i,Number.MAX_SAFE_INTEGER)]));continue;}
  demand(line[0]==='r','invalid-input','graph block kind');const separator=line.indexOf(':',2);demand(separator!==-1,'invalid-input','graph block record separator');
  const index=blockIndex(ctx,line.slice(2,separator));demand(index<records.length,'invalid-input','graph block schema coverage');
  if(!usedSchemas.has(index)){demand(index===usedSchemas.size,'invalid-input','canonical graph block schema order');ctx.allocate(1);usedSchemas.add(index);}
  nodes.push(Object.freeze(['record',records[index],decodeRecursiveArtifactEdgesWithin(ctx,line.slice(separator+1),i,Number.MAX_SAFE_INTEGER)]));
 }
 demand(atomIndex===atoms.length&&usedSchemas.size===records.length,'invalid-input','unused graph block data');
 // The existing complete graph verifier checks every atom, exact shape,
 // backward edge, unique node and full reachability after physical bounding.
 return replayRecursiveArtifactGraphWithin(ctx,Object.freeze({root:raw.root,nodes:Object.freeze(nodes)}));
}
