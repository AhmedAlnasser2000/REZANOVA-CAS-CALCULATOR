// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { raiseLayer, useAnchoredLayer } from './anchored-layer';

/** How long the mouse rests on a control before its tip shows; less than the browser waits for its own. */
const REST_MS = 400;
/** Right after one tip, the next one shows at once. */
const NEXT_MS = 300;

type Shown = { readonly owner: HTMLElement; readonly text: string };

/**
 * The app's own tips (APP-FRAME1). A control says its tip in `title`, as always; this layer shows it in the app's look
 * instead of the browser's, also for a control reached with the keyboard. While a tip shows, the `title` is off its
 * control, so the browser does not show a second one. A press, a key, scrolling or leaving the control ends it.
 */
export function Tips() {
  const [shown, setShown] = useState<Shown | null>(null);
  useEffect(() => {
    let timer = 0; let owner: HTMLElement | null = null; let kept: string | null = null; let ended = -Infinity;
    // Where the last press was: a control that comes under a mouse that has not moved since says nothing.
    let pressed: readonly [number, number] | null = null;
    const watch = new MutationObserver(() => { // The control changed its tip while it shows.
      if (!owner) return; const text = owner.getAttribute('title'); if (text === '') return;
      kept = text; if (text === null) { setShown(null); return; }
      owner.title = ''; setShown({ owner, text });
    });
    const end = () => {
      window.clearTimeout(timer); watch.disconnect();
      if (owner && kept !== null) { if (owner.getAttribute('title') === '') owner.title = kept; ended = performance.now(); setShown(null); }
      owner = null; kept = null;
    };
    const start = (target: EventTarget | null, wait: number) => {
      const next = target instanceof Element ? target.closest<HTMLElement>('[title]') : null;
      if (owner && target instanceof Node && owner.contains(target) && (!next || next.contains(owner))) return;
      end(); if (!(next instanceof HTMLElement) || !next.title) return;
      owner = next;
      timer = window.setTimeout(() => {
        const text = next.getAttribute('title');
        if (!text || !next.isConnected || next.getAttribute('aria-expanded') === 'true') { owner = null; return; }
        // Empty, not removed: so it is seen when the control itself takes its tip away.
        kept = text; next.title = ''; setShown({ owner: next, text });
        watch.observe(next, { attributeFilter: ['title'] });
      }, performance.now() - ended < NEXT_MS ? 0 : wait);
    };
    const onOver = (event: PointerEvent) => {
      if (event.pointerType === 'touch' || event.buttons !== 0 || (pressed && pressed[0] === event.clientX && pressed[1] === event.clientY)) return;
      pressed = null; start(event.target, REST_MS);
    };
    const onDown = (event: PointerEvent) => { pressed = [event.clientX, event.clientY]; };
    const onLeave = (event: PointerEvent) => { if (event.relatedTarget === null) end(); };
    const onFocus = (event: FocusEvent) => { if (event.target instanceof Element && event.target.matches(':focus-visible')) start(event.target, REST_MS); };
    const root = document; const listen = { capture: true, passive: true };
    root.addEventListener('pointerover', onOver, listen); root.addEventListener('pointerdown', onDown, listen); root.addEventListener('pointerout', onLeave, listen); root.addEventListener('focusin', onFocus, listen);
    for (const name of ['pointerdown', 'keydown', 'wheel', 'focusout'] as const) root.addEventListener(name, end, listen);
    window.addEventListener('blur', end);
    return () => {
      end();
      root.removeEventListener('pointerover', onOver, listen); root.removeEventListener('pointerdown', onDown, listen); root.removeEventListener('pointerout', onLeave, listen); root.removeEventListener('focusin', onFocus, listen);
      for (const name of ['pointerdown', 'keydown', 'wheel', 'focusout'] as const) root.removeEventListener(name, end, listen);
      window.removeEventListener('blur', end);
    };
  }, []);
  return shown ? createPortal(<Tip key={shown.text} {...shown} />, document.body) : null;
}

function Tip({ owner, text }: Shown) {
  const layerRef = useRef<HTMLDivElement | null>(null);
  useLayoutEffect(() => raiseLayer(layerRef.current), []);
  useAnchoredLayer({ align: 'middle', findButton: () => owner, gap: 6, layerRef });
  return <div className="anchored-layer tip" ref={layerRef} role="tooltip" style={{ left: 0, top: 0, visibility: 'hidden' }}>{text}</div>;
}
