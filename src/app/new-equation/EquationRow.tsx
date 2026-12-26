// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// One Equation row (W0B-1 WIRING1 part 1a; language spec §10): a math row, or a declaration row with its keyword, its
// main field, `[+ where]` and `[+ unit]` for `var` and `param`, and the meaning slot for `constant`.
// - The kind is chosen in the row's kind list, by a slash command typed at the start of an empty row (/param), or by a
//   keyword and a space there (param␣). Backspace at the start of an empty declaration returns it to a math row.
// - Typing `where ` at the end of a `var` or `param` row opens its `where` field.
// - Each field stores the editor's own LaTeX (`rawValue`), the text the binder reads and its positions refer to.
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';
import type { MathfieldElement, VirtualKeyboardLayout } from 'mathlive';
import { Dropdown } from '../../components/Dropdown';
import { MathEditor } from '../../components/MathEditor';
import type { MeaningEntry, RowInput } from '../../lib/input-language/contract';
import { MeaningSlot } from './MeaningSlot';
import { EQUATION_PHONE_EXTRAS } from './symbols';
import { BinderText } from './BinderText';
import type { RowProblem } from './row-problems';
import {
  hasWhere, KEYWORDS, KIND_LABELS, keywordTyped, kindOf, MAIN_PLACEHOLDERS, mainOf, slashKeyword, whereTyped, withKind, withUnitSlot, type RowKind,
} from './row-kinds';

const KIND_OPTIONS = (['math', ...KEYWORDS] as const).map((value) => ({ value, label: KIND_LABELS[value] }));

interface EquationRowProps {
  readonly index: number;
  readonly row: RowInput;
  readonly problem: RowProblem;
  readonly meanings: readonly MeaningEntry[];
  readonly keyboardLayouts: readonly VirtualKeyboardLayout[];
  readonly mainRef: (field: MathfieldElement | null) => void;
  /** The where field and the meaning box, for the Problems panel's "Row n" (W0B-1 1b). */
  readonly fieldRef?: (field: 'where' | 'meaning', element: HTMLElement | null) => void;
  readonly onChange: (row: RowInput) => void;
  readonly onRemove: () => void;
  readonly onAddBelow: () => void;
  readonly onSubmit: () => void;
  readonly onPointerMove: (e: PointerEvent<HTMLDivElement>) => void;
  readonly onPointerLeave: () => void;
  readonly children?: React.ReactNode;
}

type Focus = 'main' | 'where' | 'unit';
const fieldOf = (target: EventTarget | null) => (target instanceof Element ? target.closest<HTMLElement>('[data-field]')?.dataset.field : undefined);

export function EquationRow(p: EquationRowProps) {
  const { index: i, row } = p;
  const kind = kindOf(row), main = mainOf(row);
  const where = 'math' in row ? null : row.where ?? null;
  const mainField = useRef<MathfieldElement | null>(null), whereField = useRef<MathfieldElement | null>(null);
  const focus = useRef<Focus | undefined>(undefined);
  // A slash command being typed at the start of an empty math row: the letters after the slash.
  const [slash, setSlash] = useState<string | undefined>(undefined);

  useEffect(() => {
    const want = focus.current;
    if (!want) return;
    focus.current = undefined;
    const field = want === 'where' ? whereField.current : mainField.current;
    field?.focus();
    if (want === 'unit' && field && typeof field.executeCommand === 'function') {
      field.executeCommand('moveToMathfieldStart');
      field.executeCommand('moveToNextPlaceholder');
    }
  });

  const change = (next: RowInput, then?: Focus) => { focus.current = then; p.onChange(next); };
  const setKind = (next: RowKind, then: Focus = 'main') => change(withKind(row, next), then);

  const onMain = (latex: string) => {
    const typed = kind === 'math' ? keywordTyped(latex) : undefined;
    if (typed) return change({ ...withKind({ math: '' }, typed) }, 'main');
    const before = hasWhere(kind) ? whereTyped(latex) : undefined;
    if (before !== undefined && !('math' in row)) return change({ ...row, main: before, where: where ?? '' }, 'where');
    change('math' in row ? { math: latex } : { ...row, main: latex });
  };

  const keys = (e: KeyboardEvent<HTMLLIElement>) => {
    const plain = !e.altKey && !e.ctrlKey && !e.metaKey;
    if (e.key === 'Enter' && e.shiftKey && plain) { e.preventDefault(); e.stopPropagation(); p.onAddBelow(); return; }
    const inMain = fieldOf(e.target) === 'main';
    if (slash !== undefined) {
      e.preventDefault();
      e.stopPropagation();
      if (/^[a-z]$/.test(e.key) && plain) setSlash(slash + e.key);
      else if (e.key === 'Backspace') setSlash(slash ? slash.slice(0, -1) : undefined);
      else if (e.key === ' ' || e.key === 'Enter' || e.key === 'Tab') {
        const keyword = slashKeyword(slash);
        setSlash(undefined);
        if (keyword) setKind(keyword);
      } else if (e.key === 'Escape') setSlash(undefined);
      return;
    }
    if (inMain && plain && e.key === '/' && kind === 'math' && main.trim() === '') { e.preventDefault(); e.stopPropagation(); setSlash(''); return; }
    if (inMain && plain && e.key === 'Backspace' && kind !== 'math' && main.trim() === '' && !where) { e.preventDefault(); e.stopPropagation(); setKind('math'); }
  };

  const placeholder = kind === 'math' ? (i === 0 ? 'An equation, inequality or ≠' : 'Another row (optional)') : MAIN_PLACEHOLDERS[kind];
  // Notes stay while the rows are read (PAGE-FIX): the row keeps its place, and the mark sits on the field it names.
  const error = p.problem.error;
  const errorField = error ? p.problem.errorField ?? 'main' : undefined;
  return <li className="ne-row" data-row-kind={error ? 'error' : p.problem.kind} data-error-field={errorField} data-kind={kind} onKeyDownCapture={keys}>
    <span className="ne-row-number" aria-hidden="true">{i + 1}</span>
    <Dropdown className="ne-kind" aria-label={`Row ${i + 1} kind`} value={kind} onChange={setKind} options={KIND_OPTIONS} />
    <div className="ne-row-field">
      <div className="ne-row-line">
        <div className="ne-row-main" data-field="main" onPointerMove={p.onPointerMove} onPointerLeave={p.onPointerLeave}>
          <MathEditor ref={el => { mainField.current = el; p.mainRef(el); }} className="mle-field" value={main} rawValue onChange={onMain} onSubmit={p.onSubmit}
            keyboardLayouts={p.keyboardLayouts} phoneExtras={EQUATION_PHONE_EXTRAS} placeholder={placeholder} dataTestId={`new-equation-row-${i + 1}`} />
          {slash !== undefined && <span className="ne-slash" role="status" data-testid={`new-equation-slash-${i + 1}`}>/{slash}{slashKeyword(slash) ? ` → ${slashKeyword(slash)}` : ''}</span>}
        </div>
        {kind === 'constant' && !('math' in row) && <MeaningSlot row={i} value={row.meaning ?? ''} symbol={main} meanings={p.meanings}
          invalid={errorField === 'meaning' ? error : undefined} inputRef={el => p.fieldRef?.('meaning', el)} onCommit={meaning => change({ ...row, meaning })} />}
      </div>
      {hasWhere(kind) && where !== null && !('math' in row) && <div className="ne-where" data-field="where">
        <span className="ne-where-label">where</span>
        <MathEditor ref={el => { whereField.current = el; p.fieldRef?.('where', el); }} className="ne-where-field mle-field" value={where} rawValue onChange={v => change({ ...row, where: v })} onSubmit={p.onSubmit}
          keyboardLayouts={p.keyboardLayouts} phoneExtras={EQUATION_PHONE_EXTRAS} placeholder="Conditions, such as a < b" dataTestId={`new-equation-where-${i + 1}`} />
        <button className="ne-slot-remove" aria-label={`Remove the where of row ${i + 1}`} onClick={() => change({ keyword: row.keyword, main: row.main }, 'main')}>×</button>
      </div>}
      {hasWhere(kind) && !('math' in row) && <div className="ne-slots">
        {where === null && <button className="ne-slot-add" onClick={() => change({ ...row, where: '' }, 'where')}>+ where</button>}
        <button className="ne-slot-add" onClick={() => change({ ...row, main: withUnitSlot(row.main) }, 'unit')}>+ unit</button>
      </div>}
      {p.children}
      {error && <p className="ne-row-note" role="alert"><BinderText text={error} /></p>}
    </div>
    <button className="ne-remove" aria-label={`Remove row ${i + 1}`} onClick={p.onRemove}>×</button>
  </li>;
}
