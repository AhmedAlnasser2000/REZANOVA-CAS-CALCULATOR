// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The pure parts of the MathLive extension package (W0A-5 part 5a). The behaviour in a real MathLive field is
// checked in Chromium by prototypes/mathlive/tests/editor.spec.ts.
import { describe, expect, it } from 'vitest';
import { caretOutside, declaredNameShortcut, meaningToken, snappingNames, tokenSpans, type TokenSpan } from './index';

describe('meaning tokens', () => {
  it('writes the token the binder reads', () => {
    expect(meaningToken('elementary-charge', 'e')).toBe('\\htmlData{sym=elementary-charge}{e}');
    expect(() => meaningToken('Elementary charge', 'e')).toThrow();
    expect(() => meaningToken('x}{y', 'e')).toThrow();
  });

  it('finds tokens from element info as MathLive 0.111.4 reports it', () => {
    // F=k\htmlData{sym=elementary-charge}{e}^2, offsets 0..9 (recorded from a real field).
    const data = { sym: 'elementary-charge' };
    const infos = [
      { latex: '' }, { latex: 'F' }, { latex: '=' }, { latex: 'k' },
      { latex: '', data }, { latex: 'e', data }, { latex: '\\htmlData{sym=elementary-charge}{e}', data },
      { latex: '' }, { latex: '2' }, { latex: '^2' },
    ];
    const field = { lastOffset: infos.length - 1, getElementInfo: (k: number) => infos[k] };
    expect(tokenSpans(field as never)).toEqual([{ id: 'elementary-charge', before: 3, end: 6 }]);
    // Two tokens side by side stay two.
    const other = { sym: 'boltzmann' };
    const two = [{ latex: '' }, { latex: '', data }, { latex: 'e', data }, { latex: '\\htmlData{sym=elementary-charge}{e}', data },
      { latex: '', data: other }, { latex: 'k', data: other }, { latex: '\\htmlData{sym=boltzmann}{k}', data: other }];
    expect(tokenSpans({ lastOffset: two.length - 1, getElementInfo: (k: number) => two[k] } as never)).toEqual([
      { id: 'elementary-charge', before: 0, end: 3 }, { id: 'boltzmann', before: 3, end: 6 },
    ]);
  });

  it('keeps the caret outside a token', () => {
    const spans: TokenSpan[] = [{ id: 'elementary-charge', before: 3, end: 6 }];
    expect(caretOutside(spans, 4, 'right')).toBe(6); // an arrow right into it: past it
    expect(caretOutside(spans, 5, 'left')).toBe(3); // an arrow left into it: before it
    expect(caretOutside(spans, 4, undefined)).toBe(3); // a click near its start
    expect(caretOutside(spans, 5, undefined)).toBe(6); // a click near its end
    expect(caretOutside(spans, 3, 'right')).toBe(3); // its edges are outside
    expect(caretOutside(spans, 6, 'left')).toBe(6);
    expect(caretOutside([], 2, 'right')).toBe(2);
  });
});

describe('declared names snapping', () => {
  it('snaps exact multi-letter declared names only', () => {
    const hook = declaredNameShortcut(['mass', 'm', 'k_B', 'v1', 'speed']);
    expect(hook(null as never, 'mass')).toBe('\\mathit{mass}');
    expect(hook(null as never, 'speed')).toBe('\\mathit{speed}');
    expect(hook(null as never, 'mas')).toBe('');
    expect(hook(null as never, 'masses')).toBe('');
    expect(hook(null as never, 'm')).toBe('');
    expect(hook(null as never, 'Mass')).toBe('');
  });

  it('never snaps a name that begins another declared name', () => {
    expect([...snappingNames(['ma', 'mass', 'massive', 'rho'])]).toEqual(['massive', 'rho']);
  });
});
