import {demand, type ExecutionContext} from './execution';
import type {EvidenceCodec} from './decision-wire-algebra';
import type {recursiveArtifactGraphWriterWithin} from './recursive-artifact-graph';

type Direction = 'encode' | 'decode';
export interface CodecChild {readonly codec: EvidenceCodec<unknown>; readonly value: unknown}
export interface CodecStep {readonly children: readonly CodecChild[]; finish(values: readonly unknown[]): unknown}
interface Plan {readonly ctx: ExecutionContext; step(direction: Direction, value: unknown, graph: boolean): CodecStep}
const plans = new WeakMap<object, Plan>();
type GraphWriter = ReturnType<typeof recursiveArtifactGraphWriterWithin>;

/** A private codec continuation, not a mathematical representation. Existing
 * codec signatures and wire shapes are retained. */
export function stackCodec<T>(ctx: ExecutionContext, step: Plan['step']): EvidenceCodec<T> {
  const codec: EvidenceCodec<T> = {encode: value => execute(codec, value, 'encode'), decode: value => execute(codec, value, 'decode') as T};
  plans.set(codec, {ctx, step}); return codec;
}
export function codecChild<T>(codec: EvidenceCodec<T>, value: unknown): CodecChild {
  return {codec: codec as EvidenceCodec<unknown>, value};
}
/** Native wrappers retain their explicit ownership/canonicality checks. */
export function mappedCodec<A, B>(ctx: ExecutionContext, codec: EvidenceCodec<A>,
  encode: (value: B) => A, decode: (value: A) => B): EvidenceCodec<B> {
  return stackCodec(ctx, (direction, value) => ({children: [codecChild(codec, direction === 'encode' ? encode(value as B) : value)],
    finish: values => direction === 'encode' ? values[0] : decode(values[0] as A)}));
}
export function choiceCodec<T>(ctx: ExecutionContext, select: (direction: Direction, value: unknown) => EvidenceCodec<T>): EvidenceCodec<T> {
  return stackCodec(ctx, (direction, value) => ({children: [codecChild(select(direction, value), value)], finish: values => values[0]}));
}
export function optionalStackCodec<T>(codec: EvidenceCodec<T>): EvidenceCodec<T | null> | undefined {
  const plan = plans.get(codec); if (!plan) return undefined;
  return stackCodec(plan.ctx, (_direction, value) => value === null ? {children: [], finish: () => null}
    : {children: [codecChild(codec, value)], finish: values => values[0]});
}
export function memoStackCodec<T>(ctx: ExecutionContext, codec: EvidenceCodec<T>, cache: (direction: Direction) => WeakMap<object, unknown> | undefined): EvidenceCodec<T> {
  return stackCodec(ctx, (direction, value, graph) => {
    const object = !graph && value !== null && typeof value === 'object' && Object.isFrozen(value) ? value : null;
    const table = object ? cache(direction) : undefined;
    if (object && table?.has(object)) {ctx.tick(); return {children: [], finish: () => table.get(object)};}
    return {children: [codecChild(codec, value)], finish(values) {
      // Graph children are local handles, never reusable encoded values.
      if (object && table) {ctx.allocate(3); table.set(object, values[0]);} return values[0];
    }};
  });
}

/** Each invocation owns its successful reconstruction table. Codec identity
 * binds the exact expected owner and interpretation; failed frames never enter. */
function execute<T>(root: EvidenceCodec<T>, input: unknown, direction: Direction, graph?: GraphWriter): unknown {
  const rootPlan = plans.get(root); demand(rootPlan !== undefined, 'invalid-input', 'stack codec root');
  const ctx = rootPlan.ctx;
  type Frame = {codec: EvidenceCodec<unknown>; value: unknown; step: CodecStep; values: unknown[]; next: number};
  ctx.allocate(4); const frames: Frame[] = [], completed = new Map<object, WeakMap<object, unknown>>();
  const references = new WeakMap<object, number>();
  const handle = (id: number) => {ctx.allocate(2); const reference = Object.freeze({}); references.set(reference, id); return reference;};
  const enter = (codec: EvidenceCodec<unknown>, value: unknown): {ready: boolean; value?: unknown} => {
    ctx.tick();
    if (value !== null && typeof value === 'object') {
      const cache = completed.get(codec); if (cache?.has(value)) return {ready: true, value: cache.get(value)};
    }
    const plan = plans.get(codec);
    if (!plan) {
      const result = direction === 'encode' ? codec.encode(value) : codec.decode(value);
      return {ready: true, value: graph ? handle(graph.append(result)) : result};
    }
    demand(plan.ctx === ctx, 'domain-mismatch', 'codec execution context');
    const step = plan.step(direction, value, graph !== undefined); ctx.allocate(step.children.length + 7);
    frames.push({codec, value, step, values: [], next: 0}); return {ready: false};
  };
  let result = enter(root as EvidenceCodec<unknown>, input);
  while (frames.length) {
    ctx.tick(); const frame = frames[frames.length - 1];
    if (result.ready) {frame.values.push(result.value); result = {ready: false};}
    if (frame.next < frame.step.children.length) {
      const child = frame.step.children[frame.next++]; result = enter(child.codec, child.value); continue;
    }
    let value = frame.step.finish(frame.values);
    if (graph) value = handle(graph.append(value, references));
    if (frame.value !== null && typeof frame.value === 'object' && Object.isFrozen(frame.value)) {
      let cache = completed.get(frame.codec);
      if (!cache) {ctx.allocate(2); cache = new WeakMap(); completed.set(frame.codec, cache);}
      ctx.allocate(2); cache.set(frame.value, value);
    }
    frames.pop(); result = {ready: true, value};
  }
  return graph ? references.get(result.value as object)! : result.value;
}

export function encodeStackCodecGraph<T>(codec: EvidenceCodec<T>, value: T, writer: GraphWriter): number {
  if (!plans.has(codec)) return writer.append(codec.encode(value));
  return execute(codec, value, 'encode', writer) as number;
}
