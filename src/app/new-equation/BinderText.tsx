// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { MathStatic } from '../../components/MathStatic';
import { splitBinderText } from '../../lib/input-language/text';

/**
 * A text the binder wrote (a message, a reading, a fix title) with its maths rendered and its prose as text (W0B-1
 * WIRING1 part 1b). The maths comes marked as `\(…\)` (`src/lib/input-language/text.ts`), so no raw LaTeX reaches the
 * page. Each maths part carries its own spoken label, so a screen reader reads the sentence in order.
 */
export function BinderText({ text, className }: { readonly text: string; readonly className?: string }) {
  return <span className={className ? `ne-binder-text ${className}` : 'ne-binder-text'}>
    {splitBinderText(text).map((part, i) => part.kind === 'math'
      ? <MathStatic key={i} className="ne-binder-math" latex={part.text} block={false} normalizeDisplay={false} />
      : <span key={i}>{part.text}</span>)}
  </span>;
}

