// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CSSProperties } from 'react';
import { MathNotationProvider } from '../../../components/MathNotationContext';
import { MathStatic } from '../../../components/MathStatic';
import { isPhone } from '../../../lib/device/phone';
import type { GuideListEntry } from '../../../lib/guide/navigation';
import { REBUILT_SYMBOLS, type GuideSymbolRow } from '../../../lib/guide/symbol-list';
import { phoneKeyboardLayouts, plainLabel, type PhoneKeycap } from '../../../lib/virtual-keyboard/phone-layout';
import { newEquationKeyboardLayouts } from '../../new-equation/symbols';
import { guideSymbolGroupsOf } from './symbol-groups';

type KeyRow = ReadonlyArray<string | PhoneKeycap>;
/** The label of the keyboard page with each key, as Equation's keyboard has them on this device. */
function keyPlaces(phone: boolean): ReadonlyMap<string, string> {
  const pages = newEquationKeyboardLayouts(); const places = new Map<string, string>(); const held = new Map<string, string>();
  for (const page of (phone ? phoneKeyboardLayouts(pages as Parameters<typeof phoneKeyboardLayouts>[0]) : pages) as ReadonlyArray<string | { label?: string; rows?: readonly KeyRow[]; layers?: ReadonlyArray<{ rows: readonly KeyRow[] }> }>) {
    if (typeof page === 'string') continue;
    for (const key of [...(page.rows ?? []), ...(page.layers ?? []).flatMap((layer) => layer.rows)].flat()) {
      const label = plainLabel(key); if (!places.has(label)) places.set(label, page.label ?? '');
      if (typeof key === 'object' && phone) for (const more of Array.isArray(key.variants) ? key.variants : []) held.set(plainLabel(more), `hold ${label}`);
    }
  }
  // A key that also stands behind another is found faster by holding that one, unless it is on the first page.
  for (const [label, place] of held) if (places.get(label) !== '123' && !/^[a-z]$/u.test(label)) places.set(label, place);
  return places;
}
let known: { phone: boolean; places: ReadonlyMap<string, string> } | null = null;
const placesNow = () => { const phone = isPhone(); if (known?.phone !== phone) known = { phone, places: keyPlaces(phone) }; return known.places; };

function Row({ onOpen, places, row }: { onOpen: () => void; places: ReadonlyMap<string, string>; row: GuideSymbolRow }) {
  const place = places.get(row.keys[0]!);
  return <li><button className="guide-symbol" data-typed={row.typed} onClick={onOpen} type="button">
    <span className="guide-symbol-sign">{row.latex ? <MathStatic latex={row.latex} normalizeDisplay={false} /> : row.keys[0]}</span>
    <span>{row.meaning}</span>
    {row.latex ? <>
      <span className="guide-symbol-typed">{row.typed ? <kbd aria-label={`You type ${row.typed}`}>{row.typed}</kbd> : 'use the key'}</span>
      <span className="guide-symbol-place">{place ?? 'type it'}</span>
    </> : null}
  </button></li>;
}

/** The symbols by what they are for: what each means, what to type for it and which keyboard page has its key. */
export function GuideSymbols({ entries, filtered, onOpen }: { entries: readonly GuideListEntry[]; filtered: boolean; onOpen: (row: GuideSymbolRow) => void }) {
  const places = placesNow(); const groups = guideSymbolGroupsOf(entries);
  const rows = (list: readonly GuideSymbolRow[]) => <ul style={{ '--symbol-rows': Math.ceil(list.length / 2) } as CSSProperties}>
    {list.map((row) => <Row key={row.id} onOpen={() => onOpen(row)} places={places} row={row} />)}</ul>;
  return <MathNotationProvider notationMode="rendered"><div className="guide-symbols">
    <div aria-hidden="true" className="guide-symbols-heads">{[0, 1].map((column) => <div key={column}><span>You type</span><span>Its key is on</span></div>)}</div>
    {groups.map((group) => (group.id === REBUILT_SYMBOLS
      ? <details key={group.id} open={filtered || undefined}><summary>{group.title} ({group.rows.length})</summary>{rows(group.rows)}</details>
      : <section key={group.id}><h3 id={`guide-symbols-${group.id}`} tabIndex={-1}>{group.title}</h3>{rows(group.rows)}</section>))}
  </div></MathNotationProvider>;
}
