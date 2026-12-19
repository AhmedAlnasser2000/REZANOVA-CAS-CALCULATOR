// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The phone edit bar (OFFLINE1 decision 30, user 2026-12-19: "when we select and even drag we must see options like
 * copy, cut, and paste"; docs/architecture/app-shell/offline1-spec.md §14). After a long press on a math field a
 * small bar just above the field offers Cut, Copy, Paste and Select all; with nothing selected it offers Paste and
 * Select all. src/lib/virtual-keyboard/phone-field-swipe.ts shows it when the long press ends.
 *
 * Each button runs one of MathLive's documented commands, after the field has taken the focus inside the tap (a
 * clipboard command needs both). The bar counts as part of the keyboard for the opening rules
 * (phone-keyboard-open.ts), so a tap on it neither closes the keyboard nor takes the field's focus.
 */

const ACTIONS = [
  { id: 'cut', label: 'Cut', command: 'cutToClipboard' },
  { id: 'copy', label: 'Copy', command: 'copyToClipboard' },
  { id: 'paste', label: 'Paste', command: 'pasteFromClipboard' },
  { id: 'all', label: 'Select all', command: 'selectAll' },
] as const;
type ActionId = (typeof ACTIONS)[number]['id'];

/** The bar's class, which the keyboard's opening rules know. */
export const PHONE_EDIT_BAR_CLASS = 'rz-edit-bar';
/** The gap between the bar and the field, and between the bar and the screen's edges. */
const GAP_PX = 8;

export type EditBarField = HTMLElement & { selectionIsCollapsed?: boolean; value?: string; readOnly?: boolean };
/** MathLive types its commands as a closed list of names; the four used here are on it. */
type Commanded = { executeCommand?: (command: string) => unknown };

/** How a field pastes, when it reads pastes its own way (`MathEditor`). Without it MathLive's own paste command runs. */
export type EditBarOptions = { readonly paste?: () => void };

let bar: HTMLElement | null = null;
let shownFor: { field: EditBarField; x: number; options: EditBarOptions } | null = null;

/** What the field can be offered now. */
function offered(field: EditBarField): readonly ActionId[] {
  const selected = field.selectionIsCollapsed === false;
  const filled = (field.value ?? '') !== '';
  const changeable = !field.readOnly;
  return ACTIONS.map((action) => action.id).filter((id) => {
    if (id === 'cut') return selected && changeable;
    if (id === 'copy') return selected;
    if (id === 'paste') return changeable;
    return filled;
  });
}

function place() {
  if (!bar || !shownFor) return;
  const { field, x } = shownFor;
  if (!field.isConnected) { hidePhoneEditBar(); return; }
  const around = field.getBoundingClientRect();
  const { width, height } = bar.getBoundingClientRect();
  const above = around.top - height - GAP_PX;
  // Above the field; below it when the field is at the top of the screen.
  bar.style.top = `${Math.round(above >= GAP_PX ? above : around.bottom + GAP_PX)}px`;
  bar.style.left = `${Math.round(Math.max(GAP_PX, Math.min(x - width / 2, window.innerWidth - width - GAP_PX)))}px`;
}

function run(id: ActionId) {
  const current = shownFor;
  const action = ACTIONS.find((candidate) => candidate.id === id);
  if (!current || !action) return;
  const { field, x, options } = current;
  // Inside the tap: a clipboard command needs the browser's focus in the field and the user's gesture.
  field.focus();
  if (id === 'paste' && options.paste) options.paste();
  else (field as EditBarField & Commanded).executeCommand?.(action.command);
  // Select all leaves a selection to act on; every other action is finished.
  if (id === 'all') showPhoneEditBar(field, x, options);
  else hidePhoneEditBar();
}

function onPointerDownAnywhere(event: Event) {
  if (bar && !bar.hidden && !(event.target instanceof Node && bar.contains(event.target))) hidePhoneEditBar();
}

function build(): HTMLElement {
  const element = document.createElement('div');
  element.className = PHONE_EDIT_BAR_CLASS;
  element.dataset.testid = 'phone-edit-bar';
  element.setAttribute('role', 'toolbar');
  element.setAttribute('aria-label', 'Edit');
  element.hidden = true;
  for (const action of ACTIONS) {
    const button = document.createElement('button');
    button.type = 'button';
    button.dataset.action = action.id;
    button.textContent = action.label;
    button.addEventListener('click', () => run(action.id));
    element.append(button);
  }
  document.addEventListener('pointerdown', onPointerDownAnywhere, true);
  // The page may move under the bar (the keyboard opening scrolls the field into view).
  window.addEventListener('scroll', place, true);
  window.addEventListener('resize', hidePhoneEditBar);
  return element;
}

/** Shows the bar for a field, centred on `x` (where the finger lifted). It stays away when it has nothing to offer. */
export function showPhoneEditBar(field: EditBarField, x: number, options: EditBarOptions = {}): void {
  if (typeof document === 'undefined') return;
  bar ??= build();
  if (!bar.isConnected) document.body.append(bar);
  const offer = offered(field);
  for (const button of bar.querySelectorAll('button')) button.hidden = !offer.includes(button.dataset.action as ActionId);
  if (offer.length === 0) { hidePhoneEditBar(); return; }
  shownFor = { field, x, options };
  bar.hidden = false;
  place();
}

export function hidePhoneEditBar(): void {
  shownFor = null;
  if (bar) bar.hidden = true;
}
