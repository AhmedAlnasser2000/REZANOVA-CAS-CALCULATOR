// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  readInput,
  VIEW_ACTIONS,
  VIEW_SETS,
  VIEW_SPEED,
  viewAction,
  viewInputClash,
  type ViewActionId,
  type ViewBindings,
  type ViewFeel,
  type ViewSetId,
} from './bindings';

/**
 * The saved 3D controls of a person: the set they started from and only what they changed, so an improved set reaches
 * everyone who left it as it was. Each set keeps its own changed inputs; how it feels goes with the person.
 */
export type GraphThreeControlsSetting = {
  set: ViewSetId;
  feel: Partial<ViewFeel>;
  inputs: Partial<Record<ViewSetId, Partial<Record<ViewActionId, string[]>>>>;
};
export type GraphThreeControls = { set: ViewSetId; bindings: ViewBindings; feel: ViewFeel };

export const DEFAULT_GRAPH_THREE_CONTROLS: GraphThreeControlsSetting = { set: 'suggested', feel: {}, inputs: {} };

const setOf = (id: ViewSetId) => VIEW_SETS.find((set) => set.id === id)!;
/** A copy without one entry. */
function without<T extends object, K extends keyof T>(record: T, key: K): Omit<T, K> { const { ...rest } = record; delete (rest as Partial<T>)[key]; return rest; }
const same = (left: readonly string[], right: readonly string[]) => left.length === right.length && left.every((entry, index) => entry === right[index]);

/** The controls in use: the set with the person's changes on it. An input the person gave away is not given back by the set. */
export function graphThreeControls(setting: GraphThreeControlsSetting): GraphThreeControls {
  const set = setOf(setting.set); const changed = setting.inputs[setting.set] ?? {};
  const taken = (id: ViewActionId, input: string) => VIEW_ACTIONS.some((other) => other.id !== id && other.where === viewAction(id).where && changed[other.id]?.includes(input));
  const bindings = Object.fromEntries(VIEW_ACTIONS.map(({ id }) => [id, changed[id] ?? set.bindings[id].filter((input) => !taken(id, input))])) as unknown as ViewBindings;
  return { set: set.id, bindings, feel: { ...set.feel, ...setting.feel } };
}

/** The setting after the inputs changed. */
export function withViewBindings(setting: GraphThreeControlsSetting, bindings: ViewBindings): GraphThreeControlsSetting {
  const own = setOf(setting.set).bindings;
  const changed = Object.fromEntries(VIEW_ACTIONS.filter(({ id }) => !same(bindings[id], own[id])).map(({ id }) => [id, [...bindings[id]]]));
  const others = without(setting.inputs, setting.set);
  return { ...setting, inputs: Object.keys(changed).length ? { ...others, [setting.set]: changed } : others };
}
/** The setting after one thing about how it feels changed. */
export function withViewFeel<K extends keyof ViewFeel>(setting: GraphThreeControlsSetting, name: K, value: ViewFeel[K]): GraphThreeControlsSetting {
  const others: Partial<ViewFeel> = without(setting.feel, name);
  return { ...setting, feel: setOf(setting.set).feel[name] === value ? others : { ...others, [name]: value } };
}
export const viewControlsChanged = (setting: GraphThreeControlsSetting) => Object.keys(setting.feel).length > 0 || setting.inputs[setting.set] !== undefined;
/** The chosen set as it comes. */
export function withoutViewChanges(setting: GraphThreeControlsSetting): GraphThreeControlsSetting {
  return { set: setting.set, feel: {}, inputs: without(setting.inputs, setting.set) };
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value);
const CHOICES: { [K in keyof ViewFeel]: (value: unknown) => boolean } = {
  tip: (value) => value === 'with' || value === 'against', scroll: (value) => value === 'normal' || value === 'reversed',
  turnAbout: (value) => value === 'middle' || value === 'pointer', zoomToward: (value) => value === 'pointer' || value === 'middle',
  glide: (value) => typeof value === 'boolean', dot: (value) => typeof value === 'boolean', pad: (value) => typeof value === 'boolean',
  turnSpeed: speed, zoomSpeed: speed,
};
function speed(value: unknown) { return typeof value === 'number' && value >= VIEW_SPEED.minimum && value <= VIEW_SPEED.maximum; }

/** Reads a saved setting. Anything damaged or unknown is left out by itself; the rest is kept. */
export function sanitizeGraphThreeControls(value: unknown): GraphThreeControlsSetting {
  if (!isRecord(value)) return DEFAULT_GRAPH_THREE_CONTROLS;
  const set = VIEW_SETS.find(({ id }) => id === value.set)?.id ?? DEFAULT_GRAPH_THREE_CONTROLS.set;
  const saved = isRecord(value.feel) ? value.feel : {}; const byset = isRecord(value.inputs) ? value.inputs : {};
  const feel = Object.fromEntries(Object.entries(CHOICES).filter(([name, fits]) => Object.hasOwn(saved, name) && fits(saved[name])).map(([name]) => [name, saved[name]]));
  const inputs: GraphThreeControlsSetting['inputs'] = {};
  for (const { id: owner } of VIEW_SETS) {
    const lists = byset[owner]; if (!isRecord(lists)) continue;
    let kept: Partial<Record<ViewActionId, string[]>> = {};
    for (const { id, takes } of VIEW_ACTIONS) {
      const list = Object.hasOwn(lists, id) ? lists[id] : undefined; if (!Array.isArray(list)) continue;
      const fits = (input: unknown): input is string => { const read = typeof input === 'string' ? readInput(input) : null; return read !== null && takes.includes(read.kind); };
      // One input never does two things: the first action to name it keeps it.
      const free = [...new Set(list.filter(fits))].filter((input) => !viewInputClash({ ...EMPTY, ...kept }, id, input));
      // A list that says nothing any more was not meant as "none": the set's own inputs stay.
      if (list.length > 0 && free.length === 0) continue;
      kept = { ...kept, [id]: free };
    }
    if (Object.keys(kept).length) inputs[owner] = kept;
  }
  return { set, feel: feel as Partial<ViewFeel>, inputs };
}
const EMPTY = Object.fromEntries(VIEW_ACTIONS.map(({ id }) => [id, []])) as unknown as ViewBindings;
