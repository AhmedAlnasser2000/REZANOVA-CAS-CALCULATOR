// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Text the binder writes for the page (W0B-1 WIRING1 part 1b): diagnostic messages, readings' texts and the titles of
// switches and fixes. Maths inside such text is wrapped in `\(…\)`, the delimiters LaTeX uses for maths in running
// text, so the page renders the maths and prints the prose. Read as LaTeX tokens (a backslash and the next character
// are one token), maths starts at the token `\(` and ends at the token `\)`. The Rust side is
// `crates/rezanova-input/src/text.rs`; its tests check every text the binder writes. Kept free of imports: the bridge
// uses it too.
export interface TextPart { readonly kind: 'prose' | 'math'; readonly text: string }

/** A binder text as prose and maths, in order. A text that leaves maths open keeps the rest as prose. */
export function splitBinderText(text: string): TextPart[] {
  const parts: TextPart[] = [];
  let prose = '', math = '', inMath = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c !== '\\' || i + 1 >= text.length) {
      if (inMath) math += c; else prose += c;
      continue;
    }
    const token = text.slice(i, i + 2);
    i++;
    if (!inMath && token === '\\(') {
      if (prose) parts.push({ kind: 'prose', text: prose });
      prose = '';
      inMath = true;
    } else if (inMath && token === '\\)') {
      if (math.trim()) parts.push({ kind: 'math', text: math.trim() });
      math = '';
      inMath = false;
    } else if (inMath) {
      math += token;
    } else {
      prose += token;
    }
  }
  if (inMath) prose += `\\(${math}`;
  if (!prose) return parts;
  // Maths left open is prose, joined to the prose before it.
  const last = parts[parts.length - 1];
  if (inMath && last?.kind === 'prose') parts[parts.length - 1] = { kind: 'prose', text: last.text + prose };
  else parts.push({ kind: 'prose', text: prose });
  return parts;
}

/** LaTeX as maths inside a text, as the binder writes it: the tokens `\(` and `\)` inside it become plain brackets. */
export function markMath(latex: string): string {
  let inner = '';
  const t = latex.trim();
  for (let i = 0; i < t.length; i++) {
    if (t[i] !== '\\' || i + 1 >= t.length) { inner += t[i]; continue; }
    const next = t[i + 1];
    inner += next === '(' || next === ')' ? next : `\\${next}`;
    i++;
  }
  return inner.trim() ? `\\(${inner}\\)` : '';
}

/**
 * Why a binder text is malformed, or undefined when it is well formed: the rule `crates/rezanova-input/src/text.rs`'s
 * `well_formed` checks for every text the binder writes. Maths opens with the token `\(` and closes with `\)`, never
 * nested and never empty; prose holds no `\`, `_`, `^`, `{` or `}`. Used where a stored text is read back (W0B-2).
 */
export function binderTextProblem(text: string): string | undefined {
  const chars = [...text];
  let inMath = false, empty = true;
  for (let i = 0; i < chars.length; i++) {
    const c = chars[i];
    if (!inMath) {
      if (c === '\\') {
        const next = chars[++i];
        if (next === '(') { inMath = true; empty = true; } else if (next === ')') return 'closes maths it never opened';
        else return 'has LaTeX in its prose';
      } else if (c === '_' || c === '^' || c === '{' || c === '}') return 'has LaTeX in its prose';
      continue;
    }
    if (c === '\\') {
      const next = chars[++i];
      if (next === ')') { if (empty) return 'has empty maths'; inMath = false; } else if (next === '(') return 'nests maths';
      else empty = false;
    } else if (c.trim() !== '') empty = false;
  }
  return inMath ? 'leaves maths open' : undefined;
}
