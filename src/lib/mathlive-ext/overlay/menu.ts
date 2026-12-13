// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The lightbulb menu (W0A-5 MATHLIVE1 part 5b; math input language spec §10). It holds four kinds of line:
// - reading (✓): what was understood, and by which rule;
// - switch (⇄): the alternative reading, stating its reach;
// - fix (✎): problems only, rewriting the row so it has one reading;
// - explain (?): the reason and the rule; it changes nothing.
// Only these fixed, deterministic actions. It is a real menu: arrow keys, Home/End, Enter, Escape, and the focus
// goes back to where it came from.
import type { Rect } from './positions';

export type MenuLineKind = 'reading' | 'switch' | 'fix' | 'explain';

export interface MenuLine {
  readonly kind: MenuLineKind;
  readonly label: string;
  /** A second line: a switch's reach, an explanation's text. */
  readonly detail?: string;
  /** What choosing the line does (a switch or a fix); readings and explanations only show their text. */
  readonly run?: () => void;
}

const ICON: Readonly<Record<MenuLineKind, string>> = { reading: '✓', switch: '⇄', fix: '✎', explain: '?' };

/** An open menu: close it, or read its element (for tests). */
export interface OpenMenu { readonly element: HTMLElement; close(): void }

let current: OpenMenu | undefined;

/** Opens the menu under `anchor` (viewport coordinates), closing any other; returns it. */
export function openMenu(options: { anchor: Rect; title: string; lines: readonly MenuLine[]; returnFocus?: HTMLElement | null }): OpenMenu {
  current?.close();
  const menu = document.createElement('div');
  menu.className = 'mle-menu';
  menu.setAttribute('role', 'menu');
  menu.setAttribute('aria-label', options.title);
  const heading = document.createElement('div');
  heading.className = 'mle-menu-title';
  heading.textContent = options.title;
  menu.appendChild(heading);
  const items: HTMLButtonElement[] = [];
  for (const line of options.lines) {
    const item = document.createElement('button');
    item.type = 'button';
    item.className = `mle-menu-line mle-menu-line--${line.kind}`;
    item.setAttribute('role', 'menuitem');
    item.dataset.kind = line.kind;
    const icon = document.createElement('span');
    icon.className = 'mle-menu-icon';
    icon.textContent = ICON[line.kind];
    icon.setAttribute('aria-hidden', 'true');
    const text = document.createElement('span');
    text.className = 'mle-menu-text';
    text.textContent = line.label;
    item.append(icon, text);
    if (line.detail) {
      const detail = document.createElement('span');
      detail.className = 'mle-menu-detail';
      detail.textContent = line.detail;
      item.append(detail);
    }
    if (!line.run) item.setAttribute('aria-disabled', 'true');
    item.addEventListener('click', () => {
      if (line.kind === 'explain') { item.classList.toggle('mle-menu-line--open'); return; }
      if (!line.run) return;
      close();
      line.run();
    });
    items.push(item);
    menu.appendChild(item);
  }
  document.body.appendChild(menu);
  // Below the anchor, kept inside the viewport.
  const width = menu.offsetWidth, height = menu.offsetHeight;
  const left = Math.max(8, Math.min(options.anchor.left, window.innerWidth - width - 8));
  const below = options.anchor.bottom + 6;
  const top = below + height > window.innerHeight - 8 ? Math.max(8, options.anchor.top - height - 6) : below;
  menu.style.left = `${left}px`;
  menu.style.top = `${top}px`;

  const focusAt = (k: number) => items[(k + items.length) % items.length]?.focus();
  const onKey = (e: KeyboardEvent) => {
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'ArrowDown') focusAt(at + 1);
    else if (e.key === 'ArrowUp') focusAt(at - 1);
    else if (e.key === 'Home') focusAt(0);
    else if (e.key === 'End') focusAt(items.length - 1);
    else if (e.key === 'Escape' || e.key === 'Tab') close();
    else return;
    e.preventDefault();
    e.stopPropagation();
  };
  const onOutside = (e: PointerEvent) => { if (!menu.contains(e.target as Node)) close(); };
  menu.addEventListener('keydown', onKey);
  document.addEventListener('pointerdown', onOutside, true);
  const close = () => {
    if (current?.element !== menu) return;
    current = undefined;
    document.removeEventListener('pointerdown', onOutside, true);
    menu.remove();
    options.returnFocus?.focus();
  };
  current = { element: menu, close };
  focusAt(Math.max(0, options.lines.findIndex(l => l.run)));
  return current;
}

/** The open menu, if any. */
export function openedMenu(): OpenMenu | undefined { return current; }
