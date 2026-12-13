// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { InlineShortcutDefinitions } from 'mathlive';
import type { ModeId } from '../types/calculator';

type InlineShortcutContext = {
  modeId?: ModeId;
  profile?: 'default' | 'graphing';
  screenHint?: string;
};

function withoutAmbiguousWordShortcuts(
  existing: InlineShortcutDefinitions | undefined,
  excluded: ReadonlySet<string>,
) {
  if (!existing) {
    return {};
  }

  return Object.fromEntries(
    Object.entries(existing).filter(([shortcut]) => !excluded.has(shortcut)),
  );
}

const SET_MEMBERSHIP_WORD_SHORTCUTS = new Set(['in', '!in']);

function safeExistingShortcuts(
  existing: InlineShortcutDefinitions | undefined,
  context?: InlineShortcutContext,
) {
  if (context?.profile === 'graphing') {
    return withoutAmbiguousWordShortcuts(existing, SET_MEMBERSHIP_WORD_SHORTCUTS);
  }
  return existing ?? {};
}

/** Graphing: `cases` (or `piecewise`) starts a two-row piecewise brace; `otherwise` writes the otherwise condition. */
function graphingInlineShortcuts() {
  const cases = '\\begin{cases}#? & #? \\\\ #? & #?\\end{cases}';
  return {
    cases,
    piecewise: cases,
    otherwise: '\\text{otherwise}',
  };
}

export function buildInlineShortcutOverrides(
  existing: InlineShortcutDefinitions | undefined,
  context?: InlineShortcutContext,
): InlineShortcutDefinitions {
  return {
    ...safeExistingShortcuts(existing, context),
    sin: '\\sin',
    cos: '\\cos',
    tan: '\\tan',
    int: '\\int #?\\,dx',
    arcsin: '\\arcsin',
    arccos: '\\arccos',
    arctan: '\\arctan',
    asin: '\\arcsin',
    acos: '\\arccos',
    atan: '\\arctan',
    sinh: '\\sinh',
    cosh: '\\cosh',
    tanh: '\\tanh',
    sech: '\\operatorname{sech}',
    csch: '\\operatorname{csch}',
    coth: '\\operatorname{coth}',
    ln: '\\ln',
    log: '\\log',
    sqrt: '\\sqrt{#?}',
    abs: '\\left|#?\\right|',
    pi: '\\pi',
    ...(context?.profile === 'graphing' ? graphingInlineShortcuts() : {}),
  };
}
