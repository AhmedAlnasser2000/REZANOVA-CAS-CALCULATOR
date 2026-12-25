// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// What the mouse, the trackpad and the keys do on a 3D graph (GRAPH-TRUTH1 T2). An input is a short text:
//   drag:0  Shift+drag:0   hold a mouse button and move (0 left, 1 middle, 2 right)
//   click:0  double:0      click, double-click
//   scroll  pinch          a wheel or two fingers, and a trackpad pinch
//   key:KeyF               a place on the keyboard, whatever its layout prints there
//   char:+                 a printed sign, wherever the layout puts it

export type ViewInputKind = 'drag' | 'click' | 'double' | 'scroll' | 'pinch' | 'key';
type ActionGroup = {
  name: string;
  /** Walking keys count only while walking, so W can walk there and do something else outside. */
  where: 'view' | 'walk';
  actions: ReadonlyArray<{ id: string; name: string; takes: readonly ViewInputKind[]; hint?: string }>;
};

export const VIEW_ACTION_GROUPS = [
  { name: 'Mouse and trackpad', where: 'view', actions: [
    { id: 'turn', name: 'Turn', takes: ['drag', 'scroll'] },
    { id: 'move', name: 'Move', takes: ['drag', 'scroll'] },
    { id: 'zoom', name: 'Zoom', takes: ['drag', 'scroll', 'pinch'] },
    { id: 'look', name: 'Look around', takes: ['drag'], hint: 'While you hold it, the walking keys work too.' },
    { id: 'pick', name: 'Read a point', takes: ['click'] },
    { id: 'centre', name: 'Bring a point to the middle', takes: ['double', 'key'] },
  ] },
  { name: 'Keys', where: 'view', actions: [
    { id: 'home', name: 'Back to the first view', takes: ['key'] },
    { id: 'zoomIn', name: 'Zoom in', takes: ['key'] }, { id: 'zoomOut', name: 'Zoom out', takes: ['key'] },
    { id: 'turnLeft', name: 'Turn left', takes: ['key'] }, { id: 'turnRight', name: 'Turn right', takes: ['key'] },
    { id: 'turnUp', name: 'Tip up', takes: ['key'] }, { id: 'turnDown', name: 'Tip down', takes: ['key'] },
    { id: 'moveLeft', name: 'Move left', takes: ['key'] }, { id: 'moveRight', name: 'Move right', takes: ['key'] },
    { id: 'moveUp', name: 'Move up', takes: ['key'] }, { id: 'moveDown', name: 'Move down', takes: ['key'] },
    { id: 'top', name: 'From the top', takes: ['key'] }, { id: 'front', name: 'From the front', takes: ['key'] },
    { id: 'right', name: 'From the right', takes: ['key'] },
    { id: 'lens', name: 'Perspective on or off', takes: ['key'] },
    { id: 'walk', name: 'Walk on or off', takes: ['key'] },
  ] },
  { name: 'Walking', where: 'walk', actions: [
    { id: 'walkForward', name: 'Forward', takes: ['key'] }, { id: 'walkBack', name: 'Back', takes: ['key'] },
    { id: 'walkLeft', name: 'Left', takes: ['key'] }, { id: 'walkRight', name: 'Right', takes: ['key'] },
    { id: 'walkUp', name: 'Rise', takes: ['key'] }, { id: 'walkDown', name: 'Sink', takes: ['key'] },
  ] },
] as const satisfies readonly ActionGroup[];

export type ViewActionId = (typeof VIEW_ACTION_GROUPS)[number]['actions'][number]['id'];
export type ViewAction = { id: ViewActionId; name: string; takes: readonly ViewInputKind[]; where: 'view' | 'walk'; hint?: string };
export const VIEW_ACTIONS: readonly ViewAction[] = VIEW_ACTION_GROUPS.flatMap((group) => group.actions.map((action) => ({ ...action, where: group.where })));
export const viewAction = (id: ViewActionId) => VIEW_ACTIONS.find((action) => action.id === id)!;
export type ViewBindings = Readonly<Record<ViewActionId, readonly string[]>>;

export type ViewFeel = {
  /** Dragging down tips the top toward you, or away from you. */
  tip: 'with' | 'against';
  /** Scrolling up comes closer, or goes away. */
  scroll: 'normal' | 'reversed';
  turnAbout: 'middle' | 'pointer';
  zoomToward: 'pointer' | 'middle';
  /** Goes on for a moment after letting go. */
  glide: boolean;
  /** The dot at the turning point. */
  dot: boolean;
  /** The arrow buttons on the graph. */
  pad: boolean;
  turnSpeed: number;
  zoomSpeed: number;
};
export const VIEW_SPEED = { minimum: 0.25, maximum: 4, step: 0.25 } as const;

const KEYS = {
  turnLeft: ['key:ArrowLeft'], turnRight: ['key:ArrowRight'], turnUp: ['key:ArrowUp'], turnDown: ['key:ArrowDown'],
  moveLeft: ['Shift+key:ArrowLeft'], moveRight: ['Shift+key:ArrowRight'], moveUp: ['Shift+key:ArrowUp'], moveDown: ['Shift+key:ArrowDown'],
  walkForward: ['key:KeyW'], walkBack: ['key:KeyS'], walkLeft: ['key:KeyA'], walkRight: ['key:KeyD'], walkUp: ['key:KeyE'], walkDown: ['key:KeyQ'],
  home: ['key:Home', 'key:Digit0'], zoomIn: ['char:+', 'char:='], zoomOut: ['char:-'],
  top: ['key:Digit1'], front: ['key:Digit2'], right: ['key:Digit3'], lens: ['key:KeyP'], walk: ['key:KeyG'],
  pick: ['click:0'], centre: ['double:0', 'key:KeyF'], look: [],
} as const;
const FEEL: ViewFeel = { tip: 'with', scroll: 'normal', turnAbout: 'middle', zoomToward: 'pointer', glide: false, dot: true, pad: false, turnSpeed: 1, zoomSpeed: 1 };

export type ViewSetId = 'suggested' | 'trackpad' | 'blender' | 'unity';
/** The ready sets of controls, to start from. */
export const VIEW_SETS: ReadonlyArray<{ id: ViewSetId; name: string; about: string; bindings: ViewBindings; feel: ViewFeel }> = [
  { id: 'suggested', name: 'Suggested', about: 'Drag to turn, right-drag to move, scroll to zoom.', feel: FEEL,
    bindings: { ...KEYS, turn: ['drag:0'], move: ['drag:2', 'drag:1', 'Shift+drag:0'], zoom: ['scroll', 'pinch'] } },
  { id: 'trackpad', name: 'Trackpad', about: 'Two fingers move, a pinch zooms, a drag turns.', feel: FEEL,
    bindings: { ...KEYS, turn: ['drag:0'], move: ['scroll', 'drag:2', 'Shift+drag:0'], zoom: ['pinch', 'Shift+scroll'] } },
  { id: 'blender', name: 'Like Blender', about: 'The middle button turns, Shift and the middle button move.', feel: { ...FEEL, dot: false },
    bindings: { ...KEYS, turn: ['drag:1'], move: ['Shift+drag:1'], zoom: ['scroll', 'Ctrl+drag:1', 'pinch'], centre: ['double:0', 'key:NumpadDecimal', 'key:KeyF'],
      top: ['key:Numpad7', 'key:Digit1'], front: ['key:Numpad1', 'key:Digit2'], right: ['key:Numpad3', 'key:Digit3'], lens: ['key:Numpad5', 'key:KeyP'] } },
  { id: 'unity', name: 'Like Unity', about: 'Alt and drag to turn, hold the right button to look around and walk.', feel: { ...FEEL, dot: false },
    bindings: { ...KEYS, turn: ['Alt+drag:0'], move: ['drag:1'], zoom: ['scroll', 'Alt+drag:2', 'pinch'], look: ['drag:2'] } },
];

type Modifiers = { ctrlKey?: boolean; altKey?: boolean; shiftKey?: boolean; metaKey?: boolean };
type Key = Modifiers & { code: string; key: string };
const MODIFIERS = [['Ctrl', 'ctrlKey'], ['Alt', 'altKey'], ['Shift', 'shiftKey'], ['Meta', 'metaKey']] as const;
const held = (event: Modifiers, without?: 'Ctrl' | 'Shift') => MODIFIERS.filter(([name, flag]) => event[flag] && name !== without).map(([name]) => `${name}+`).join('');

export const mouseInput = (kind: 'drag' | 'click' | 'double', event: Modifiers & { button: number }) => `${held(event)}${kind}:${event.button}`;
/** Browsers report a trackpad pinch as a scroll with Ctrl, so the two are one input. */
export const scrollInput = (event: Modifiers) => (event.ctrlKey ? `${held(event, 'Ctrl')}pinch` : `${held(event)}scroll`);
/** A key matches by its place or by the sign it prints. Shift is part of typing a sign, so it does not count there. */
export function keyInputs(event: Key) {
  const place = `${held(event)}key:${event.code}`;
  return event.key.length === 1 ? [place, `${held(event, 'Shift')}char:${event.key}`] : [place];
}

/**
 * What to keep of a key a person presses for an action: letters, digits and named keys by their place, so they work in
 * every layout; other signs by what they print. `wait` while only a modifier is down.
 */
export function keyToStore(event: Key): { input: string } | { refuse: string } | { wait: true } {
  if (['Control', 'Shift', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Dead', 'Process', 'Unidentified'].includes(event.key) || event.code === '') return { wait: true };
  if (event.key === 'Tab' || event.key === 'Escape') return { refuse: 'Tab and Esc keep their own job.' };
  if (event.ctrlKey || event.metaKey || event.altKey) return { refuse: 'Keys with Ctrl, Alt or ⌘ belong to the browser.' };
  if (/^F\d+$/u.test(event.key)) return { refuse: 'F1 to F12 belong to the browser.' };
  const sign = event.key.length === 1 && !/^(?:Key[A-Z]|Digit\d|Numpad.*|Space)$/u.test(event.code);
  return { input: sign ? `char:${event.key}` : `${event.shiftKey ? 'Shift+' : ''}key:${event.code}` };
}

const WRITTEN = /^(?<held>(?:Ctrl\+)?(?:Alt\+)?(?:Shift\+)?(?:Meta\+)?)(?:(?<mouse>drag|click|double):(?<button>[0-4])|(?<wheel>scroll|pinch)|key:(?<code>[A-Z][A-Za-z0-9]*)|char:(?<sign>[^\s\p{C}]))$/u;
/** The parts of a written input, or null when it is not one. */
export function readInput(input: string) {
  const parts = WRITTEN.exec(input)?.groups; if (!parts) return null;
  const { mouse, button, wheel, code, sign } = parts; const kind = (mouse ?? wheel ?? 'key') as ViewInputKind;
  // Browsers report a double-click of the left button only.
  if (kind === 'double' && button !== '0') return null;
  // The keys that never belong to the graph.
  if (kind === 'key' && (/Ctrl|Alt|Meta/u.test(parts.held!) || /^(?:Tab|Escape|F\d+)$/u.test(code ?? ''))) return null;
  return { kind, held: parts.held!.split('+').filter(Boolean), button: button === undefined ? undefined : Number(button), code, sign };
}

/**
 * The action an input does, or null. While walking, the walking keys win. A key that may be read two ways is its place
 * first: the 1 of a Czech keyboard prints +, and is the 1 all the same.
 */
export function viewActionFor(bindings: ViewBindings, inputs: string | readonly string[], walking = false): ViewActionId | null {
  const list = typeof inputs === 'string' ? [inputs] : inputs;
  for (const part of walking ? ['walk', 'view'] : ['view']) {
    for (const input of list) { const found = VIEW_ACTIONS.find(({ id, where }) => where === part && bindings[id].includes(input)); if (found) return found.id; }
  }
  return null;
}
/** The other action that uses an input already, where the two could meet. */
export function viewInputClash(bindings: ViewBindings, id: ViewActionId, input: string): ViewActionId | null {
  const { where } = viewAction(id);
  return VIEW_ACTIONS.find((other) => other.id !== id && other.where === where && bindings[other.id].includes(input))?.id ?? null;
}
/** Gives an input to an action, taking it from any other. */
export function giveViewInput(bindings: ViewBindings, id: ViewActionId, input: string): ViewBindings {
  const taken = viewInputClash(bindings, id, input);
  const next = taken ? { ...bindings, [taken]: bindings[taken].filter((entry) => entry !== input) } : bindings;
  return next[id].includes(input) ? next : { ...next, [id]: [...next[id], input] };
}

const BUTTONS = ['Left', 'Middle', 'Right', 'Back', 'Forward'];
const KEY_NAMES: Readonly<Record<string, string>> = { ArrowLeft: '←', ArrowRight: '→', ArrowUp: '↑', ArrowDown: '↓', NumpadAdd: 'Num +', NumpadSubtract: 'Num −', NumpadMultiply: 'Num ×',
  NumpadDivide: 'Num ÷', NumpadDecimal: 'Num .', NumpadEnter: 'Num Enter', PageUp: 'Page Up', PageDown: 'Page Down' };
/** The letters a keyboard layout prints at each place, where the browser tells. */
export type KeyboardLayout = { get(code: string): string | undefined };
/** An input in words: "Shift + left drag", "F", "Scroll". */
export function viewInputName(input: string, layout?: KeyboardLayout | null) {
  const parts = readInput(input); if (!parts) return input;
  const before = parts.held.map((name) => `${name === 'Meta' ? '⌘' : name} + `).join('');
  const written = (text: string) => (before ? before + text.toLowerCase() : text);
  const button = BUTTONS[parts.button ?? 0]!;
  if (parts.kind === 'scroll') return written('Scroll'); if (parts.kind === 'pinch') return written('Pinch');
  if (parts.kind === 'drag') return written(`${button} drag`); if (parts.kind === 'click') return written(`${button} click`);
  if (parts.kind === 'double') return written('Double-click');
  if (parts.sign !== undefined) return before + (parts.sign === '-' ? '−' : parts.sign);
  const code = parts.code!; const letter = code.startsWith('Key') ? layout?.get(code) : undefined;
  // A keyboard with a second script prints both, and its Latin letter names the place.
  return before + (KEY_NAMES[code] ?? (letter && /^[a-z]$/iu.test(letter) ? letter.toUpperCase() : code.replace(/^Key|^Digit/u, '').replace(/^Numpad/u, 'Num ')));
}
