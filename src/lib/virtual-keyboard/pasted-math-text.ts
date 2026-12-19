// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Plain text from the clipboard, as maths to insert (the phone edit bar's Paste, OFFLINE1 decision 30). MathLive
 * copies a formula as `$$ … $$`, and text from elsewhere may come as `$…$`, `\(…\)` or `\[…\]`. A paste through the
 * browser's own paste event has MathLive take these marks off; text read from the clipboard by script has not.
 */
const DELIMITERS: readonly (readonly [string, string])[] = [['$$', '$$'], ['\\[', '\\]'], ['\\(', '\\)'], ['$', '$']];

export function withoutMathDelimiters(text: string): string {
  const trimmed = text.trim();
  for (const [open, close] of DELIMITERS) {
    if (trimmed.length >= open.length + close.length && trimmed.startsWith(open) && trimmed.endsWith(close)) {
      return trimmed.slice(open.length, trimmed.length - close.length).trim();
    }
  }
  return trimmed;
}
