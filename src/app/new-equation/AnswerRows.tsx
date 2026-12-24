// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { MathStatic } from '../../components/MathStatic';
import type { EquationNamedPolynomial, EquationPresentationRow, EquationPresentationSnapshot } from '../../lib/new-equation/types';
import { useSteps } from './useSteps';

/** Rows drawn at once. Ordinary answers are shorter; the rest of a large one follows in small steps. */
const FIRST_ROWS = 8;
/** An answer with more rows than this says how far it is while it is drawn. */
const LONG = 100;
/** Terms of an opened polynomial drawn at once. */
const FIRST_TERMS = 4;

const sameRow = (a: EquationPresentationRow, b: EquationPresentationRow) => a === b
  || (a.latex === b.latex && a.role === b.role && a.depth === b.depth && a.text === b.text && a.name?.start === b.name?.start && a.name?.polynomial === b.name?.polynomial);
const samePolynomial = (a: EquationNamedPolynomial, b: EquationNamedPolynomial) => a === b
  || (a.head === b.head && a.folded === b.folded && a.terms.length === b.terms.length && a.terms.every((t, i) => t.every((x, k) => x === b.terms[i][k])));

/** Whether two presentations read the same: then what is drawn stays (the checked answer after its preview). */
function sameAnswer(a: EquationPresentationSnapshot | undefined, b: EquationPresentationSnapshot | undefined): boolean {
  if (!a || !b) return a === b;
  const p = a.polynomials ?? [], q = b.polynomials ?? [];
  return a === b || (a.rows.length === b.rows.length && p.length === q.length
    && a.rows.every((r, i) => sameRow(r, b.rows[i])) && p.every((x, i) => samePolynomial(x, q[i])));
}

/**
 * The answer's rows, and after them the polynomials that the rows mention by name. A large answer is drawn in steps,
 * and a line under it says how far it is.
 */
export function AnswerRows({ shown }: { shown: EquationPresentationSnapshot | undefined }) {
  const [kept, setKept] = useState(shown);
  if (kept !== shown && !sameAnswer(kept, shown)) setKept(shown);
  const answer = sameAnswer(kept, shown) ? kept : shown;
  const rows = answer?.rows ?? [], polynomials = answer?.polynomials ?? [];
  const total = rows.length + polynomials.length;
  const drawn = useSteps(total, FIRST_ROWS, answer);
  // A tapped name leads to its polynomial, which may still have to be drawn.
  const [wanted, setWanted] = useState<number>();
  const arrived = useCallback(() => setWanted(undefined), []);
  return <div className="ne-rows-out" aria-busy={drawn < total || undefined}>
    {rows.slice(0, drawn).map((r, i) => <AnswerRow key={i} row={r} polynomial={r.name && polynomials[r.name.polynomial]} onName={setWanted} />)}
    {drawn < total && total > LONG && <p className="ne-drawing" role="status">{`Drawing the answer: ${Math.min(drawn, rows.length)} of ${rows.length} rows…`}</p>}
    {polynomials.slice(0, Math.max(0, drawn - rows.length)).map((p, i) => <NamedPolynomial key={i} polynomial={p} wanted={wanted === i} onArrived={arrived} />)}
  </div>;
}

const AnswerRow = memo(function AnswerRow({ row, polynomial, onName }: {
  row: EquationPresentationRow; polynomial: EquationNamedPolynomial | undefined; onName: (polynomial: number) => void;
}) {
  return <div className={`ne-out ne-out-${row.role}`} style={{ marginInlineStart: `${row.depth * 1.5}rem` }}>
    {row.role === 'message' ? <p className="ne-message ne-plain">{row.text}</p>
      : row.name && polynomial ? <div className="ne-math ne-named">
        <Inline latex={row.latex.slice(0, row.name.start)} />
        <button type="button" className="ne-name" aria-label={`Go to ${polynomial.nameText}`} onClick={() => onName(row.name!.polynomial)}><Inline latex={polynomial.name} /></button>
        <Inline latex={row.latex.slice(row.name.end)} />
      </div>
        : <MathStatic className="ne-math" latex={row.latex} block normalizeDisplay={false} />}
  </div>;
});

function Inline({ latex }: { latex: string }) {
  return latex ? <MathStatic latex={latex} block={false} normalizeDisplay={false} /> : null;
}

/**
 * p₁(x) = …, wrapped over as many lines as it needs. A very long one is folded behind Show. While its terms are drawn,
 * the chip says Loading; the polynomial appears when it is complete, never in part.
 */
function NamedPolynomial({ polynomial, wanted, onArrived }: { polynomial: EquationNamedPolynomial; wanted: boolean; onArrived: () => void }) {
  const { name, nameText, head, degree, folded, terms } = polynomial;
  const place = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(!folded);
  const drawn = useSteps(open ? terms.length : 0, FIRST_TERMS, polynomial);
  const complete = drawn === terms.length;
  useEffect(() => {
    if (!wanted || !place.current) return;
    place.current.scrollIntoView({ block: 'nearest' });
    place.current.focus({ preventScroll: true });
    onArrived();
  }, [wanted, onArrived]);
  return <div className="ne-polynomial" ref={place} tabIndex={-1} role="group" aria-label={`Polynomial ${nameText}`}>
    {folded && <p className="ne-fold">
      <Inline latex={name} />
      <span>{`: a polynomial of degree ${degree}`}</span>
      <button type="button" className="ne-fold-chip" aria-expanded={open} onClick={() => setOpen(o => !o)}>
        {!open ? 'Show' : complete ? 'Hide' : <><span className="ne-ring" aria-hidden="true" />Loading</>}
      </button>
    </p>}
    {open && <p className="ne-terms" hidden={!complete}>
      <Inline latex={`${head} =`} />
      {terms.slice(0, drawn).map((t, i) => <Term key={i} term={t} first={i === 0} />)}
    </p>}
  </div>;
}

/**
 * A term: the digits are text, so that a number of hundreds of digits wraps and costs nothing to draw. The last digit
 * stays with the power, which the browser would otherwise put on a line of its own.
 */
const Term = memo(function Term({ term: [sign, digits, rest], first }: { term: EquationNamedPolynomial['terms'][number]; first: boolean }) {
  const before = sign === '-' ? (first ? '−' : '−\u00a0') : first ? '' : '+\u00a0';
  return <>{' '}{before}{digits.slice(0, -1)}<span className="ne-power">{digits.slice(-1)}<Inline latex={rest} /></span></>;
});
