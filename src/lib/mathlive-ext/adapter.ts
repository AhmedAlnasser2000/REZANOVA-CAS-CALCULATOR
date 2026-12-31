// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The package's only access to MathLive internals (math input language spec §10: internals sit in one adapter file
// with tests; MathLive is pinned exactly at 0.111.4). Checked by `prototypes/mathlive/tests/overlay.spec.ts` ("marks
// follow a field that moves"), which fails if MathLive renames what this reads.
//
// Stale boxes (found in W0A-8, 2026-12-03): `getElementInfo(offset).bounds` comes from a per-field cache that
// MathLive fills on first use and clears only when it renders. A field that moves without being rendered again (a
// row above grows, the layout reflows to one column) keeps answering with its old screen boxes, so the marks drew
// where the symbols used to be. Clearing the cache before the overlay reads the boxes makes them live.
import type { MathfieldElement } from 'mathlive';

interface WithInternals { _mathfield?: { atomBoundsCache?: Map<string, unknown> } }

/** Drops MathLive's cached atom boxes, so the next `getElementInfo` measures the field where it is now. */
export function forgetCachedBounds(field: MathfieldElement): void {
  (field as unknown as WithInternals)._mathfield?.atomBoundsCache?.clear();
}

// Late focus (found in W0B-1 WIRING1, 2026-12-05): on a press, MathLive prevents the browser's own focus, renders the
// field, and moves the DOM focus into its keyboard sink only inside a `setTimeout` (`onFocus`); its public `focus()`
// takes the same path. Until that timer runs (about 70 ms in Chromium, longer on a slow machine), keys go to whatever
// still has the focus: dropped on the page, or typed into the field before (after Shift+Enter, the first key of the
// new row landed at the end of the row above). Focusing the sink at once starts MathLive's own focus handling from
// the sink's focus event, and its timer then finds the focus already in place. Checked on the real page by
// `e2e/new-equation.spec.ts` ("keys typed at once land in the field they were meant for"), which fails if MathLive
// renames its sink.
const SINK = '[part="keyboard-sink"]';
const TOGGLES = new Set(['menu-toggle', 'virtual-keyboard-toggle']);

/**
 * Moves the DOM focus into the field's keyboard sink now, not after MathLive's timer. Never scrolls: bringing the field
 * into view is MathLive's `focus()`'s work. False if the field cannot take the focus.
 */
function focusKeyboardSinkNow(field: MathfieldElement): boolean {
  if (field.readOnly || field.hasAttribute('disabled')) return false;
  const sink = field.shadowRoot?.querySelector<HTMLElement>(SINK);
  if (!sink) return false;
  if (field.shadowRoot?.activeElement !== sink) sink.focus({ preventScroll: true });
  return true;
}

/**
 * Makes the field take the keyboard at once: on a mouse or pen press inside it (not on its menu or keyboard toggles;
 * touch keeps MathLive's timing, since an on-screen keyboard is opened first) and whenever code calls its `focus()`.
 * Returns the function that undoes it.
 */
export function takeFocusAtOnce(field: MathfieldElement): () => void {
  const press = (e: PointerEvent) => {
    if (e.button !== 0 || e.pointerType === 'touch') return;
    const onToggle = e.composedPath().some(n => n instanceof Element && TOGGLES.has(n.getAttribute('part') ?? ''));
    if (!onToggle) focusKeyboardSinkNow(field);
  };
  field.addEventListener('pointerdown', press, { capture: true });
  const ownFocus = Object.getOwnPropertyDescriptor(field, 'focus');
  // MathLive types `focus()` without arguments; at run time it reads `preventScroll` from its options.
  const focus = field.focus as (this: MathfieldElement, options?: FocusOptions) => void;
  // MathLive's own `focus()` first: it returns early while a focus is in progress, which would skip its scroll into view.
  field.focus = function focusAtOnce(options?: FocusOptions) {
    focus.call(field, options);
    focusKeyboardSinkNow(field);
  };
  return () => {
    field.removeEventListener('pointerdown', press, { capture: true });
    if (ownFocus) Object.defineProperty(field, 'focus', ownFocus);
    else delete (field as { focus?: unknown }).focus;
  };
}

// Keys with the same number (found in APP-FRAME1 F9, 2026-12-26): MathLive names each key of its on-screen keyboard by
// a random number out of 100,000 and does not look whether another key has it. Two keys with one name show and type the
// same symbol, for example 4 on the 7 key; with the phone's 117 keys that struck in 27 of 800 page openings. Counting
// the keys gives each its own name. Checked on the real keyboard by `keyboard-keys.ui.test.ts`, which fails if MathLive
// renames what this replaces.
interface WithKeyRegistry { keycapRegistry?: Record<string, unknown>; registerKeycap?: (this: WithKeyRegistry, key: unknown) => string }

/** Gives every key of MathLive's on-screen keyboard a name of its own; called once, before the keyboard is built. */
export function numberKeyboardKeys(board = globalThis.window?.mathVirtualKeyboard as WithKeyRegistry | null | undefined): void {
  // Inside a frame MathLive passes the keyboard's work on to the page around it, and there is nothing to name.
  if (typeof board?.registerKeycap !== 'function') return;
  let count = 0;
  board.registerKeycap = function registerKeycap(key) {
    count += 1; const id = `ML__k${count}`;
    (this.keycapRegistry ??= {})[id] = key;
    return id;
  };
}

// Half brackets (owner's report, 2026-12-30): Backspace at a finished bracket made `\left(x\right)` into
// `\left(x\right.`, or `\left.x\right)` from the inside, and on the second kind it did nothing more however often it was
// pressed. A bracket's `)` on the on-screen keyboard was typed inside the bracket the caret was in, because only a real
// key goes through MathLive's `smartFence`. Brackets are now one thing with two sides: Backspace steps into them from
// outside, and from the inside takes both sides away and keeps what they held. Checked on the real pages by
// `e2e/phone-brackets.spec.ts` and `e2e/brackets.spec.ts`, which fail if MathLive renames what this reads.
interface WithBrackets { _mathfield?: { model?: { at(offset: number): BracketAtom | undefined; offsetOf(atom: BracketAtom): number } } }
interface BracketAtom {
  type: string; parent?: BracketAtom; parentBranch?: unknown; leftDelim?: string; rightDelim?: string;
  isFirstSibling: boolean; isLastSibling: boolean; leftSibling?: BracketAtom; rightSibling?: BracketAtom; value?: string;
  hasEmptyBranch(name: 'body'): boolean;
}
const isBracket = (atom: BracketAtom | undefined): atom is BracketAtom => atom?.type === 'leftright';
/** MathLive's sign for a side that is missing: `?` while it waits to be typed, `.` once it is given up. */
const isOpenSide = (side: string | undefined) => side === undefined || side === '?' || side === '.';

/** Whether a `(` typed before the caret in the same row still waits for its `)`. */
function waitsForClosing(atom: BracketAtom | undefined): boolean {
  let open = 0;
  for (let at = atom; at; at = at.leftSibling) {
    if (at.type === 'mopen' && at.value === '(') open += 1;
    if (at.type === 'mclose' && at.value === ')') open -= 1;
    if (open > 0) return true;
  }
  return false;
}

/** The nearest bracket ending in `)` that the caret stands at the end of, past any other bracket it also ends. */
function endedBracket(caret: BracketAtom): BracketAtom | undefined {
  for (let at = caret; at.isLastSibling && isBracket(at.parent); at = at.parent) {
    if (waitsForClosing(at)) return undefined;
    if (at.parent.rightDelim === ')') return at.parent;
  }
  return undefined;
}

/**
 * Keeps the two sides of a bracket together while a field is edited, whatever keyboard is used. Returns the function
 * that undoes it.
 */
export function keepBracketsWhole(field: MathfieldElement): () => void {
  const guard = (event: Event) => {
    const { inputType, data } = event as InputEvent;
    const model = (field as unknown as WithBrackets)._mathfield?.model;
    if (!model || !field.selectionIsCollapsed) return;
    const caret = model.at(field.position);
    if (!caret) return;
    // MathLive announces an edit while it is making it, so the caret is moved once it has let go.
    const goTo = (position: number) => { event.preventDefault(); queueMicrotask(() => { field.position = position; }); };

    if (inputType === 'insertText' && data === ')') {
      const bracket = endedBracket(caret);
      if (bracket) goTo(model.offsetOf(bracket));
      return;
    }
    const backward = inputType === 'deleteContentBackward';
    if (!backward && inputType !== 'deleteContentForward') return;

    // From outside: into the bracket, or, when it holds nothing, the bracket goes (MathLive takes one with a missing
    // far side away and keeps what it held).
    const ahead = backward ? caret : caret.rightSibling;
    if (isBracket(ahead)) {
      if (isOpenSide(ahead.leftDelim) || isOpenSide(ahead.rightDelim)) return;
      if (!ahead.hasEmptyBranch('body')) goTo(field.position + (backward ? -1 : 1));
      else if (backward) ahead.leftDelim = '.';
      else ahead.rightDelim = '.';
      return;
    }
    // From the inside, at the side the key points to: both sides go.
    const around = caret.parent;
    if (!isBracket(around) || caret.parentBranch !== 'body') return;
    if (backward && caret.isFirstSibling) around.rightDelim = '.';
    if (!backward && caret.isLastSibling) around.leftDelim = '.';
  };
  field.addEventListener('beforeinput', guard);
  return () => field.removeEventListener('beforeinput', guard);
}
