// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { giveViewInput, keyInputs, keyToStore, mouseInput, readInput, scrollInput, VIEW_ACTIONS, VIEW_SETS, viewActionFor, viewInputClash, viewInputName } from './bindings';
import { DEFAULT_GRAPH_THREE_CONTROLS, graphThreeControls, sanitizeGraphThreeControls, viewControlsChanged, withoutViewChanges, withViewBindings, withViewFeel } from './setting';

const { bindings } = graphThreeControls(DEFAULT_GRAPH_THREE_CONTROLS);
const key = (code: string, printed: string, more = {}) => ({ code, key: printed, ...more });

describe('what an input does', () => {
  it.each(VIEW_SETS)('$name has only inputs its actions can take, each once', (set) => {
    for (const { id, takes } of VIEW_ACTIONS) for (const input of set.bindings[id]) {
      expect(takes, `${id} ${input}`).toContain(readInput(input)?.kind);
      expect(viewInputClash(set.bindings, id, input), `${id} ${input}`).toBeNull();
    }
  });

  it('turns with the left button, moves with the right one, zooms by scrolling and pinching', () => {
    expect(viewActionFor(bindings, mouseInput('drag', { button: 0 }))).toBe('turn');
    expect(viewActionFor(bindings, mouseInput('drag', { button: 0, shiftKey: true }))).toBe('move');
    expect(viewActionFor(bindings, mouseInput('drag', { button: 2 }))).toBe('move');
    expect(viewActionFor(bindings, mouseInput('drag', { button: 0, ctrlKey: true }))).toBeNull();
    // A Czech keyboard prints + on its 1, which is the 1 all the same; its other + still zooms.
    expect(viewActionFor(bindings, keyInputs({ code: 'Digit1', key: '+' }))).toBe('top'); expect(viewActionFor(bindings, keyInputs({ code: 'NumpadAdd', key: '+' }))).toBe('zoomIn');
    expect(viewActionFor(bindings, scrollInput({}))).toBe('zoom'); expect(scrollInput({ ctrlKey: true })).toBe('pinch');
    expect(scrollInput({ shiftKey: true })).toBe('Shift+scroll');
  });

  it('takes letters by their place, signs by what they print, and walking keys only while walking', () => {
    expect(viewActionFor(bindings, keyInputs(key('KeyF', 'ب')))).toBe('centre');
    expect(viewActionFor(bindings, keyInputs(key('Equal', '+', { shiftKey: true })))).toBe('zoomIn');
    expect(viewActionFor(bindings, keyInputs(key('BracketRight', '+')))).toBe('zoomIn');
    expect(viewActionFor(bindings, keyInputs(key('NumpadSubtract', '-')))).toBe('zoomOut');
    expect(viewActionFor(bindings, keyInputs(key('ArrowUp', 'ArrowUp', { shiftKey: true })))).toBe('moveUp');
    expect(viewActionFor(bindings, keyInputs(key('KeyW', 'w')))).toBeNull();
    expect(viewActionFor(bindings, keyInputs(key('KeyW', 'w')), true)).toBe('walkForward');
    // While walking, a key both kinds use walks.
    expect(viewActionFor(giveViewInput(bindings, 'lens', 'key:KeyW'), 'key:KeyW', true)).toBe('walkForward');
  });

  it('keeps a pressed key by place or by sign, and refuses the browser’s own', () => {
    expect(keyToStore(key('KeyF', 'ب'))).toEqual({ input: 'key:KeyF' }); expect(keyToStore(key('Slash', '/'))).toEqual({ input: 'char:/' });
    expect(keyToStore(key('ArrowUp', 'ArrowUp', { shiftKey: true }))).toEqual({ input: 'Shift+key:ArrowUp' });
    for (const event of [key('Tab', 'Tab'), key('Escape', 'Escape'), key('KeyW', 'w', { ctrlKey: true }), key('F5', 'F5')]) expect(keyToStore(event)).toHaveProperty('refuse');
    expect(keyToStore(key('ShiftLeft', 'Shift'))).toEqual({ wait: true });
  });

  it('gives an input to one action at a time, walking keys aside', () => {
    const next = giveViewInput(bindings, 'look', 'drag:2');
    expect(next.look).toEqual(['drag:2']); expect(next.move).toEqual(['drag:1', 'Shift+drag:0']); expect(bindings.move).toContain('drag:2');
    expect(viewInputClash(bindings, 'lens', 'key:KeyW')).toBeNull(); expect(viewInputClash(bindings, 'look', 'drag:0')).toBe('turn');
  });

  it('names an input in plain words', () => {
    expect(['drag:0', 'Shift+drag:0', 'scroll', 'Shift+scroll', 'pinch', 'double:0', 'char:+', 'char:-', 'Shift+key:ArrowLeft', 'Shift+key:Insert', 'key:KeyF', 'key:Digit0', 'key:Numpad7'].map((input) => viewInputName(input)))
      .toEqual(['Left drag', 'Shift + left drag', 'Scroll', 'Shift + scroll', 'Pinch', 'Double-click', '+', '−', 'Shift + ←', 'Shift + Insert', 'F', '0', 'Num 7']);
    expect(viewInputName('key:KeyQ', new Map([['KeyQ', 'a']]))).toBe('A'); expect(viewInputName('key:KeyF', new Map([['KeyF', 'ب']]))).toBe('F');
  });
});

describe('the saved 3D controls', () => {
  it('start with the suggested set, no glide and no arrow buttons', () => {
    expect(graphThreeControls(DEFAULT_GRAPH_THREE_CONTROLS)).toMatchObject({ set: 'suggested', feel: { glide: false, pad: false, dot: true } });
    expect(viewControlsChanged(DEFAULT_GRAPH_THREE_CONTROLS)).toBe(false);
  });

  it('hold only what the person changed, for each set', () => {
    const changed = withViewBindings(DEFAULT_GRAPH_THREE_CONTROLS, giveViewInput(bindings, 'look', 'drag:2'));
    expect(changed.inputs).toEqual({ suggested: { look: ['drag:2'], move: ['drag:1', 'Shift+drag:0'] } });
    // Another set is as it comes, and the changes are there again on the way back.
    expect(graphThreeControls({ ...changed, set: 'trackpad' }).bindings.move).toContain('drag:2');
    expect(graphThreeControls({ ...changed, set: 'suggested' }).bindings.look).toEqual(['drag:2']);
    expect(withViewBindings(changed, bindings).inputs).toEqual({}); expect(withoutViewChanges(changed)).toEqual(DEFAULT_GRAPH_THREE_CONTROLS);
    // Undoing one set leaves the changes to the others alone.
    const both = { ...changed, inputs: { ...changed.inputs, trackpad: { look: ['drag:1'] } } }; expect(withoutViewChanges(both).inputs).toEqual({ trackpad: { look: ['drag:1'] } });
    const gliding = withViewFeel(changed, 'glide', true); expect(gliding.feel).toEqual({ glide: true }); expect(withViewFeel(gliding, 'glide', false).feel).toEqual({});
    expect(viewControlsChanged(gliding)).toBe(true);
  });

  it('never give one input to two actions when a set brings it anew', () => {
    // The person gave F to the lens and says nothing about the action that has it in the set.
    const own = graphThreeControls({ ...DEFAULT_GRAPH_THREE_CONTROLS, inputs: { suggested: { lens: ['key:KeyF'] } } }).bindings;
    expect(own.lens).toEqual(['key:KeyF']); expect(own.centre).toEqual(['double:0']);
  });

  it('are read back as they were, and leave out only what is damaged', () => {
    const own = withViewFeel(withViewBindings({ ...DEFAULT_GRAPH_THREE_CONTROLS, set: 'unity' }, giveViewInput(graphThreeControls({ ...DEFAULT_GRAPH_THREE_CONTROLS, set: 'unity' }).bindings, 'zoomIn', 'char:/')), 'turnSpeed', 1.5);
    expect(sanitizeGraphThreeControls(JSON.parse(JSON.stringify(own)))).toEqual(own);
    expect(sanitizeGraphThreeControls({ set: 'mine', feel: { glide: 'yes', turnSpeed: 99, zoomSpeed: 2, extra: 1 }, inputs: { suggested: {
      turn: ['drag:0', 'drag:0', 'drag:9', 7, 'key:KeyF'], move: ['drag:0', 'drag:1'], home: 'Home', lens: ['Ctrl+key:KeyW', 'key:Tab', 'key:F5', 'key:KeyL'], walk: [], fly: ['key:KeyF'] }, other: { turn: ['drag:0'] } } }))
      // `move` keeps what is left of its list; a list with nothing left would leave the graph without that action.
      .toEqual({ set: 'suggested', feel: { zoomSpeed: 2 }, inputs: { suggested: { turn: ['drag:0'], move: ['drag:1'], lens: ['key:KeyL'], walk: [] } } });
    const damaged = graphThreeControls(sanitizeGraphThreeControls({ inputs: { suggested: { turn: ['drag:9'], zoom: [null, 5], move: ['wheel:tilt'], centre: ['double:2'], pick: [] } } })).bindings;
    expect(damaged).toEqual({ ...bindings, pick: [] });
    for (const value of [null, undefined, 3, 'x', [], { set: null, feel: null, inputs: [] }]) expect(sanitizeGraphThreeControls(value)).toEqual(DEFAULT_GRAPH_THREE_CONTROLS);
  });
});
