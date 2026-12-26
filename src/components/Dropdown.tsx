// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useId, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEventHandler } from 'react';
import { Check, ChevronDown } from 'lucide-react';
import { raiseLayer, useAnchoredLayer } from './anchored-layer';
import { useLightDismiss } from './useLightDismiss';

type DropdownOption<T extends string> = { readonly value: T; readonly label: string };
type DropdownProps<T extends string> = {
  className?: string;
  id?: string;
  /** What the choice is for. */
  'aria-label': string;
  onChange: (value: T) => void;
  onPointerDown?: PointerEventHandler<HTMLButtonElement>;
  options: readonly DropdownOption<T>[];
  value: T;
};

/** Letters typed within this time are one word. */
const WORD_MS = 700;

/**
 * The app's own dropdown (APP-FRAME1): a button that shows the choice, and its list, which opens at the button. It works
 * as the browser's own does: the arrows, Home, End and typed letters move, Enter or Space takes the entry, Escape leaves
 * the choice as it was. The focus stays on the button.
 */
export function Dropdown<T extends string>({ 'aria-label': label, className, id, onChange, onPointerDown, options, value }: DropdownProps<T>) {
  const [open, setOpen] = useState(false); const [at, setAt] = useState(0);
  const listId = useId(); const buttonRef = useRef<HTMLButtonElement | null>(null); const listRef = useRef<HTMLSpanElement | null>(null);
  const typed = useRef({ word: '', when: 0 });
  const chosen = options.findIndex((option) => option.value === value);
  const close = useCallback(() => setOpen(false), []);
  const triggers = useMemo(() => [buttonRef], []);
  useLightDismiss({ nested: true, open, onClose: close, layerRef: listRef, triggerRefs: triggers });

  const openAt = (index: number) => { setAt(Math.max(0, index)); setOpen(true); };
  const take = (index: number) => { close(); const option = options[index]; if (option && option.value !== value) onChange(option.value); };
  const find = (letter: string, from: number, when: number) => {
    const word = when - typed.current.when > WORD_MS ? letter : typed.current.word + letter; typed.current = { word, when };
    const start = word.length === 1 ? from + 1 : from;
    return options.map((_, step) => (start + step) % options.length).find((index) => options[index]!.label.toLowerCase().startsWith(word.toLowerCase()));
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || (event.altKey && !event.key.startsWith('Arrow'))) return;
    const last = options.length - 1; const { key } = event; const letter = key.length === 1 && (key !== ' ' || event.timeStamp - typed.current.when <= WORD_MS);
    if (key === 'Tab') { if (open) take(at); return; }
    const next = key === 'ArrowDown' ? Math.min(at + 1, last) : key === 'ArrowUp' ? Math.max(at - 1, 0) : key === 'Home' ? 0 : key === 'End' ? last : undefined;
    if (letter) { const found = find(key, open ? at : chosen, event.timeStamp); if (found !== undefined) openAt(found); }
    else if (next !== undefined) openAt(open || key === 'Home' || key === 'End' ? next : chosen);
    else if (key === 'Enter' || key === ' ') { if (open) take(at); else openAt(chosen); }
    else return;
    event.preventDefault(); event.stopPropagation();
  };

  return <>
    <button aria-activedescendant={open ? `${listId}-${at}` : undefined} aria-controls={open ? listId : undefined} aria-expanded={open} aria-haspopup="listbox" aria-label={label}
      className={`dropdown${className ? ` ${className}` : ''}`} id={id} onClick={() => (open ? close() : openAt(chosen))} onKeyDown={onKeyDown} onPointerDown={onPointerDown}
      ref={buttonRef} role="combobox" type="button" value={value}>
      <span>{options[chosen]?.label}</span><ChevronDown aria-hidden="true" size={14} />
    </button>
    {open ? <DropdownList at={at} button={buttonRef} chosen={chosen} id={listId} label={label} layerRef={listRef} onMove={setAt} onTake={take} options={options} /> : null}
  </>;
}

/** The open list. It stands in the page beside its button, so a panel that holds the dropdown knows it as its own. */
function DropdownList({ at, button, chosen, id, label, layerRef, onMove, onTake, options }: {
  at: number; button: { readonly current: HTMLElement | null }; chosen: number; id: string; label: string; layerRef: { current: HTMLSpanElement | null };
  onMove: (index: number) => void; onTake: (index: number) => void; options: readonly DropdownOption<string>[];
}) {
  // Before the list gets its place: in the top layer nothing cuts it off, whatever it stands in.
  useLayoutEffect(() => { const list = layerRef.current; if (list && button.current) list.style.minWidth = `${button.current.offsetWidth}px`; raiseLayer(list); }, [button, layerRef]);
  useAnchoredLayer({ findButton: () => button.current, layerRef, sheet: true });
  useLayoutEffect(() => { layerRef.current?.children[at]?.scrollIntoView?.({ block: 'nearest' }); }, [at, layerRef]);
  return <span aria-label={label} className="anchored-layer dropdown-list" id={id} onClick={(event) => event.preventDefault()} onPointerDown={(event) => event.preventDefault()}
    ref={layerRef} role="listbox" style={{ left: 0, top: 0, visibility: 'hidden' }}>
    {options.map((option, index) => <span aria-selected={index === chosen} className={index === at ? 'is-at' : undefined} data-value={option.value} id={`${id}-${index}`} key={option.value}
      onClick={() => onTake(index)} onPointerMove={() => { if (index !== at) onMove(index); }} role="option">
      <Check aria-hidden="true" size={14} />{option.label}
    </span>)}
  </span>;
}
