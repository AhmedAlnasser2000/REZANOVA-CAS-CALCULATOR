// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** How long after a button is let go its menu may still come. */
const COMES_WITHIN_MS = 300;

/**
 * Keeps the browser's own menu from opening once the right button is let go: Windows opens it then, over whatever the
 * pointer is above by that time, and not when the button goes down.
 */
export function swallowNextMenu(near: Element) {
  const page = near.ownerDocument.defaultView; if (!page) return;
  const swallow = (event: Event) => { event.preventDefault(); page.removeEventListener('contextmenu', swallow, true); };
  page.addEventListener('contextmenu', swallow, true); page.setTimeout(() => page.removeEventListener('contextmenu', swallow, true), COMES_WITHIN_MS);
}
