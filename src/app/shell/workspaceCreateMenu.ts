// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The Menu: the tab strip's "+" New workspace menu. Ctrl+K (Cmd+K on macOS) opens it from anywhere, including inside
 * a focused math field, and other surfaces can ask it to open (Notebook's "Open in tool" for an Equation target).
 * G1 STRIP1 (2026-12-04, user decision); the full keyboard map is designed with W0B-1.
 */
export const OPEN_WORKSPACE_CREATE_MENU_EVENT = 'rezanova:open-workspace-create-menu';

/** Asks the tab strip to open the Menu. */
export function requestWorkspaceCreateMenu() {
  window.dispatchEvent(new Event(OPEN_WORKSPACE_CREATE_MENU_EVENT));
}

/** Ctrl+K or Cmd+K, with no other modifier. */
export function isWorkspaceCreateMenuShortcut(
  event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>,
) {
  return (event.ctrlKey || event.metaKey)
    && !event.altKey
    && !event.shiftKey
    && event.key.toLowerCase() === 'k';
}
