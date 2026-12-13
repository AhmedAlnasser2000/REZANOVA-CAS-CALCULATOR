// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// A `constant` row's meaning slot (W0A-8 CONSTANT1; user decision 2026-12-03): typed with IDE-style suggestions, or
// picked from the ▾ list. It shows the constant's name and stores its id, the row's saved form. Typing filters the
// list, the arrows choose, Tab or Enter accepts, Escape closes; leaving the slot keeps an exact name or id as its
// id, and anything else as written, so the binder reports it with the closest constants as fixes. Ctrl+. (Cmd+.) or
// Alt+Enter opens the row's menu. A plain text input: words typed in a math field would become products of letters.
import { exactMeaning, searchMeanings, type MeaningChoice } from '../../src/lib/mathlive-ext';

export interface MeaningSlotOptions {
  /** The row, from 0. */
  readonly row: number;
  /** The stored value: a meaning id, or text the binder does not know. */
  readonly value: string;
  /** The row's name (LaTeX), whose conventional constants come first. */
  readonly symbol: () => string;
  readonly meanings: () => readonly MeaningChoice[];
  /** Stores a new value (an id, or the text as written). */
  readonly commit: (value: string) => void;
  /** Opens the row's menu (Ctrl+., Alt+Enter). */
  readonly openMenu: () => void;
}

export interface MeaningSlot {
  readonly element: HTMLElement;
  /** Marks the slot with a problem's message, or clears it. */
  mark(message: string | undefined): void;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = ''): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text) e.textContent = text;
  return e;
}

export function meaningSlot(o: MeaningSlotOptions): MeaningSlot {
  const n = o.row + 1;
  const wrap = el('div', 'meaning-slot');
  const input = el('input', 'meaning-input');
  input.type = 'text';
  input.autocomplete = 'off';
  input.spellcheck = false;
  input.placeholder = 'a constant';
  input.dataset.testid = `meaning-${n}`;
  input.setAttribute('role', 'combobox');
  input.setAttribute('aria-autocomplete', 'list');
  input.setAttribute('aria-expanded', 'false');
  input.setAttribute('aria-label', `Row ${n} meaning`);
  const open = el('button', 'meaning-open', '▾');
  open.type = 'button';
  open.tabIndex = -1;
  open.setAttribute('aria-label', `Row ${n}: all constants`);
  const list = el('ul', 'meaning-list');
  list.id = `meaning-list-${n}`;
  list.setAttribute('role', 'listbox');
  list.setAttribute('aria-label', 'Constants');
  list.hidden = true;
  input.setAttribute('aria-controls', list.id);
  wrap.append(el('span', 'meaning-colon', ':'), input, open, list);

  const nameOf = (v: string) => o.meanings().find(m => m.id === v)?.name ?? v;
  let committed = o.value, items: MeaningChoice[] = [], active = 0;
  input.value = nameOf(committed);

  const draw = () => {
    list.replaceChildren(...items.map((m, k) => {
      const li = el('li', 'meaning-option');
      li.id = `${list.id}-${k}`;
      li.setAttribute('role', 'option');
      li.setAttribute('aria-selected', String(k === active));
      const usual = m.symbols.length ? m.symbols.join(', ') : '';
      li.append(el('span', '', m.name), el('small', '', usual ? `${usual} · ${m.id}` : m.id));
      li.addEventListener('pointerdown', e => { e.preventDefault(); accept(k); });
      return li;
    }));
    list.hidden = items.length === 0;
    input.setAttribute('aria-expanded', String(!list.hidden));
    if (list.hidden) input.removeAttribute('aria-activedescendant');
    else input.setAttribute('aria-activedescendant', `${list.id}-${active}`);
  };
  const show = (query: string) => { items = searchMeanings(o.meanings(), o.symbol(), query).slice(0, 8); active = 0; draw(); };
  const close = () => { items = []; draw(); };
  const store = (v: string) => { if (v !== committed) { committed = v; o.commit(v); } };
  const accept = (k: number) => {
    const m = items[k];
    if (!m) return;
    input.value = m.name;
    close();
    store(m.id);
  };

  input.addEventListener('focus', () => { input.select(); show(input.value === nameOf(committed) ? '' : input.value); });
  input.addEventListener('input', () => show(input.value));
  input.addEventListener('keydown', e => {
    if (((e.ctrlKey || e.metaKey) && e.key === '.') || (e.altKey && e.key === 'Enter')) {
      e.preventDefault();
      close();
      o.openMenu();
      return;
    }
    if (list.hidden) {
      if (e.key === 'ArrowDown') { e.preventDefault(); show(''); }
      return;
    }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      active = (active + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
      draw();
    } else if (e.key === 'Enter' || e.key === 'Tab') {
      e.preventDefault();
      accept(active);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      input.value = nameOf(committed);
      close();
    }
  });
  input.addEventListener('blur', () => {
    close();
    const text = input.value.trim(), exact = exactMeaning(o.meanings(), text);
    if (exact) { input.value = exact.name; store(exact.id); } else if (text !== nameOf(committed)) store(text);
  });
  open.addEventListener('pointerdown', e => e.preventDefault());
  open.addEventListener('click', () => { input.focus(); show(''); });

  return {
    element: wrap,
    mark(message) {
      wrap.classList.toggle('meaning-slot--error', message !== undefined);
      input.title = message ?? '';
      if (message) input.setAttribute('aria-invalid', 'true'); else input.removeAttribute('aria-invalid');
    },
  };
}
