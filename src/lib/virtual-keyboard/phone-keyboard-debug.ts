// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { PHONE_MEDIA_QUERY } from '../device/phone';

/**
 * TEMPORARY, test build only (PHONE-KEYBOARD-FIX; the user chose it on 2026-12-19): an on-screen log of touches, focus
 * and keyboard events, shown only when the address holds `kbd-debug` (…/#kbd-debug or …/?kbd-debug). A screenshot of
 * it from the iPhone shows which step iOS takes differently. This file, its call in MathEditor.tsx and the trace
 * hook in phone-keyboard-open.ts are deleted before the pull request merges.
 */
const LINES = 16;

function nameOf(node: EventTarget | null | undefined): string {
  if (!(node instanceof Element)) return node === window ? 'window' : node === document ? 'document' : '?';
  const part = node.getAttribute('part');
  const id = node.getAttribute('data-testid');
  const cls = typeof node.className === 'string' && node.className ? `.${node.className.split(' ')[0]}` : '';
  return `${node.tagName.toLowerCase()}${part ? `[${part}]` : ''}${id ? `#${id.slice(-12)}` : cls}`.slice(0, 34);
}

let installed = false;

export function installPhoneKeyboardDebug(hear: (listener: (text: string) => void) => void): void {
  if (installed || typeof window === 'undefined' || !/kbd-debug/u.test(window.location.hash + window.location.search)) return;
  installed = true;
  const panel = document.createElement('pre');
  panel.dataset.testid = 'phone-keyboard-debug';
  panel.style.cssText = 'position:fixed;z-index:200;top:0;left:0;right:0;margin:0;padding:2px 4px;font:9px/1.25 ui-monospace,monospace;'
    + 'background:var(--surface-popover);color:var(--ink-primary);opacity:.88;pointer-events:none;white-space:pre-wrap;max-height:46vh;overflow:hidden';
  document.body.append(panel);
  const start = performance.now();
  const lines: string[] = [];
  const media = (query: string) => (window.matchMedia(query).matches ? 'y' : 'n');
  const head = () => {
    let inner: Element | null | undefined = document.activeElement;
    const host = inner;
    while (inner?.shadowRoot?.activeElement) inner = inner.shadowRoot.activeElement;
    const counted = [...document.querySelectorAll<HTMLElement & { hasFocus?: () => boolean }>('math-field')].filter((f) => f.hasFocus?.()).map(nameOf).join(',');
    return `phone=${media(PHONE_MEDIA_QUERY)} coarse=${media('(pointer: coarse)')} hoverNone=${media('(hover: none)')} kb=${window.mathVirtualKeyboard?.visible ? 'open' : 'closed'}\n`
      + `browserFocus=${nameOf(host)}>${nameOf(inner)} mathliveFocus=${counted || '-'}\n${navigator.userAgent.replace(/^Mozilla\/5\.0 /u, '').slice(0, 96)}`;
  };
  const draw = () => { panel.textContent = `${head()}\n${lines.join('\n')}`; };
  const add = (text: string) => {
    lines.push(`${String(Math.round(performance.now() - start)).padStart(6)} ${text}`);
    while (lines.length > LINES) lines.shift();
    draw();
  };
  for (const type of ['pointerdown', 'pointerup', 'pointercancel', 'touchstart', 'touchend', 'mousedown', 'click', 'focusin', 'focusout']) {
    window.addEventListener(type, (event) => add(`${type} ${nameOf(event.composedPath()[0])}`), true);
  }
  window.mathVirtualKeyboard?.addEventListener('virtual-keyboard-toggle', () => add(`KEYBOARD ${window.mathVirtualKeyboard.visible ? 'open' : 'closed'}`));
  hear((text) => add(`>> ${text}`));
  setInterval(draw, 500);
  add('debug log on');
}
