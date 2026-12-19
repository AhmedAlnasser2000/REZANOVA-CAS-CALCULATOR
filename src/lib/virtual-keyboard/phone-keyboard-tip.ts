// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The phone keyboard's first-time tip (OFFLINE1 decision 25): one line above the keys saying that a key with a corner
 * symbol hides more. It shows while the keyboard is open, and goes away for good after the first long press that
 * opens MathLive's variants panel. Uses MathLive's documented `geometrychange` event, `visible` and `boundingRect`.
 */
export const PHONE_KEYBOARD_TIP = 'Hold a key with a corner symbol for more';
const SEEN_KEY = 'rezanova.phone-keyboard-tip.v1';
/** While a marked key is held, how often to look for MathLive's variants panel. */
const LOOK_MS = 120;

function storage(): Storage | null {
  try { return typeof window === 'undefined' ? null : window.localStorage; } catch { return null; }
}

function seen(): boolean {
  try { return storage()?.getItem(SEEN_KEY) === 'seen'; } catch { return false; }
}

let installed = false;

/** Call when a phone's field sets up the keyboard; it installs once, and not at all once the tip has been learned. */
export function installPhoneKeyboardTip(): void {
  if (installed || typeof window === 'undefined' || typeof document === 'undefined' || !window.mathVirtualKeyboard) return;
  installed = true;
  if (seen()) return;
  const keyboard = window.mathVirtualKeyboard;
  const tip = document.createElement('div');
  tip.className = 'rz-keyboard-tip';
  tip.setAttribute('role', 'status');
  tip.dataset.testid = 'phone-keyboard-tip';
  tip.textContent = PHONE_KEYBOARD_TIP;
  tip.hidden = true;
  document.body.append(tip);

  const place = () => {
    const height = keyboard.visible ? keyboard.boundingRect.height : 0;
    tip.hidden = height <= 0;
    tip.style.setProperty('--rz-keyboard-height', `${Math.round(height)}px`);
  };
  let watching: ReturnType<typeof setInterval> | undefined;
  const stop = () => { clearInterval(watching); watching = undefined; };
  // The long press has happened once MathLive's variants panel is on screen.
  const look = () => {
    if (!document.querySelector('.MLK__variant-panel')) return;
    stop();
    try { storage()?.setItem(SEEN_KEY, 'seen'); } catch { /* the tip then returns next time */ }
    keyboard.removeEventListener('geometrychange', place);
    document.removeEventListener('pointerdown', press, true);
    document.removeEventListener('pointerup', release, true);
    document.removeEventListener('pointercancel', release, true);
    tip.remove();
  };
  function press(event: PointerEvent) {
    const key = event.target instanceof Element ? event.target.closest('.ML__keyboard .MLK__row > div') : null;
    if (!key?.querySelector('.rz-more')) return;
    stop();
    watching = setInterval(look, LOOK_MS);
  }
  function release() {
    if (watching === undefined) return;
    look();
    stop();
  }
  keyboard.addEventListener('geometrychange', place);
  document.addEventListener('pointerdown', press, true);
  document.addEventListener('pointerup', release, true);
  document.addEventListener('pointercancel', release, true);
  place();
}
