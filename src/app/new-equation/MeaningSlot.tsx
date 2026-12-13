// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// A `constant` row's meaning slot (W0A-8 CONSTANT1, on the Equation page since W0B-1 WIRING1): typed with suggestions or
// picked from the ▾ list. It shows the constant's name and stores its id, the row's saved form. Typing filters the list,
// the arrows choose, Tab or Enter accepts, Escape closes; leaving the slot keeps an exact name or id as its id, and
// anything else as written, so the binder reports it with the closest constants as fixes. A plain text input: words
// typed in a math field would become products of letters.
import { useId, useMemo, useState, type KeyboardEvent } from 'react';
import { MathStatic } from '../../components/MathStatic';
import { plainBinderText } from './binder-text';
import { exactMeaning, searchMeanings, type MeaningChoice } from '../../lib/mathlive-ext';

export interface MeaningSlotProps {
  /** The row, from 0. */
  readonly row: number;
  /** The stored value: a meaning id, or text the binder does not know. */
  readonly value: string;
  /** The row's name (LaTeX), whose conventional constants come first. */
  readonly symbol: string;
  readonly meanings: readonly MeaningChoice[];
  readonly onCommit: (value: string) => void;
  readonly invalid?: string;
  /** The text box, for the Problems panel's "Row n" (W0B-1 1b). */
  readonly inputRef?: (input: HTMLInputElement | null) => void;
}

export function MeaningSlot({ row, value, symbol, meanings, onCommit, invalid, inputRef }: MeaningSlotProps) {
  const listId = `${useId()}-meanings`;
  const nameOf = (v: string) => meanings.find(m => m.id === v)?.name ?? v;
  const [text, setText] = useState<string | undefined>(undefined);
  const [query, setQuery] = useState<string | undefined>(undefined);
  const [active, setActive] = useState(0);
  const items = useMemo(() => (query === undefined ? [] : searchMeanings(meanings, symbol, query).slice(0, 8)), [meanings, symbol, query]);
  const shown = text ?? nameOf(value);
  const open = items.length > 0;

  const close = () => setQuery(undefined);
  const store = (v: string) => { if (v !== value) onCommit(v); };
  const accept = (k: number) => {
    const m = items[k];
    if (!m) return;
    setText(undefined);
    close();
    store(m.id);
  };
  const keys = (e: KeyboardEvent<HTMLInputElement>) => {
    if (!open) {
      if (e.key === 'ArrowDown') { e.preventDefault(); setQuery(''); setActive(0); }
      return;
    }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      setActive(a => (a + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length);
    } else if (e.key === 'Enter' || e.key === 'Tab') {
      e.preventDefault();
      e.stopPropagation();
      accept(active);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      setText(undefined);
      close();
    }
  };
  const leave = () => {
    close();
    if (text === undefined) return;
    const typed = text.trim(), exact = exactMeaning(meanings, typed);
    setText(undefined);
    if (exact) store(exact.id); else if (typed !== nameOf(value)) store(typed);
  };

  return <span className="ne-meaning-slot" data-invalid={invalid ? 'true' : undefined}>
    <span className="ne-meaning-colon" aria-hidden="true">:</span>
    <input ref={inputRef} className="ne-meaning-input" type="text" autoComplete="off" spellCheck={false} placeholder="a constant"
      data-testid={`new-equation-meaning-${row + 1}`} role="combobox" aria-autocomplete="list" aria-expanded={open}
      aria-controls={listId} aria-activedescendant={open ? `${listId}-${active}` : undefined} aria-label={`Row ${row + 1} meaning`}
      aria-invalid={invalid ? true : undefined} title={invalid === undefined ? undefined : plainBinderText(invalid)}
      value={shown}
      onFocus={e => { e.currentTarget.select(); setQuery(''); setActive(0); }}
      onChange={e => { setText(e.target.value); setQuery(e.target.value); setActive(0); }}
      onKeyDown={keys} onBlur={leave} />
    <button type="button" className="ne-meaning-open" tabIndex={-1} aria-label={`Row ${row + 1}: all constants`}
      onPointerDown={e => e.preventDefault()} onClick={() => { setQuery(''); setActive(0); }}>▾</button>
    {open && <ul className="ne-meaning-list" id={listId} role="listbox" aria-label="Constants">
      {items.map((m, k) => <li key={m.id} id={`${listId}-${k}`} role="option" aria-selected={k === active}
        onPointerDown={e => { e.preventDefault(); accept(k); }}>
        {/* The usual symbols are LaTeX: rendered as maths, as answers are, never shown as raw \pi (PAGE-FIX). */}
        <span>{m.name}</span><small>{m.symbols.length > 0 && <><MathStatic className="ne-meaning-symbols" latex={m.symbols.join(',\\;')} normalizeDisplay={false} /> · </>}{m.id}</small>
      </li>)}
    </ul>}
  </span>;
}
