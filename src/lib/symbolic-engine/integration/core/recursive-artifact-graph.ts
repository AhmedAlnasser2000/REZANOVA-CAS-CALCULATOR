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
  checkArtifactBounds(ctx,bounds);inspectExactArtifact(ctx,bounds,data);return replayRecursiveArtifactGraphWithin(ctx,data);
}
