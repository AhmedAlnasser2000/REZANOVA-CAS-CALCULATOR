// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { convertLatexToMarkup } from 'mathlive';

export const MATH_STATIC_MARKUP_CACHE_MAX_ENTRIES = 500;

type MathStaticMarkupMode = 'inline-math' | 'math';

const markupCache = new Map<string, string>();

function markupCacheKey(displayLatex: string, mode: MathStaticMarkupMode) {
  return `${mode}\u0000${displayLatex}`;
}

function rememberMarkup(key: string, markup: string) {
  markupCache.set(key, markup);

  if (markupCache.size <= MATH_STATIC_MARKUP_CACHE_MAX_ENTRIES) {
    return;
  }

  const oldestKey = markupCache.keys().next().value;
  if (oldestKey !== undefined) {
    markupCache.delete(oldestKey);
  }
}

export function renderCachedMathStaticMarkup(displayLatex: string, block: boolean) {
  const defaultMode: MathStaticMarkupMode = block ? 'math' : 'inline-math';
  const key = markupCacheKey(displayLatex, defaultMode);
  const cachedMarkup = markupCache.get(key);

  if (cachedMarkup !== undefined) {
    markupCache.delete(key);
    markupCache.set(key, cachedMarkup);
    return cachedMarkup;
  }

  let markup: string;
  try {
    markup = convertLatexToMarkup(displayLatex, { defaultMode });
  } catch {
    // MathLive throws on LaTeX it refuses, such as a link with a `javascript:` address. Uncaught, that error
    // unmounted the whole app from one stored History entry (security testing, 2026-12-19; OFFLINE1 spec §11).
    // The source is shown as text instead.
    markup = `<span data-math-static-fallback="source">${escapeHtml(displayLatex)}</span>`;
  }
  rememberMarkup(key, markup);
  return markup;
}

const HTML_ESCAPES: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

function escapeHtml(text: string) {
  return text.replace(/[&<>"']/gu, (character) => HTML_ESCAPES[character]);
}

export function __resetMathStaticMarkupCacheForTests() {
  markupCache.clear();
}

export function __getMathStaticMarkupCacheStatsForTests() {
  return {
    maxEntries: MATH_STATIC_MARKUP_CACHE_MAX_ENTRIES,
    size: markupCache.size,
  };
}
