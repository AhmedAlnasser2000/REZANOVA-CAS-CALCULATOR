// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { convertLatexToMarkup, MathfieldElement } from 'mathlive';
import { numberKeyboardKeys } from './lib/mathlive-ext/adapter';
import { trustedHtml } from './lib/security/trusted-types';

export const MATHLIVE_SOUNDS_DIRECTORY = null;

type MathLiveRuntimeTarget = {
  soundsDirectory: string | null;
  keypressSound?: null | string | {
    spacebar?: null | string;
    return?: null | string;
    delete?: null | string;
    default?: null | string;
  };
  plonkSound?: string | null;
  createHTML?: (html: string) => unknown;
};

export function configureMathLiveRuntime(
  target: MathLiveRuntimeTarget = MathfieldElement,
) {
  target.soundsDirectory = MATHLIVE_SOUNDS_DIRECTORY;
  target.keypressSound = null;
  target.plonkSound = null;
  // MathLive's documented hook for Trusted Types (TRUSTED-TYPES1 spec §4.1): the HTML it builds for a field
  // goes through our `rezanova-html` policy, which refuses anything that could run or load.
  target.createHTML = trustedHtml;
  numberKeyboardKeys();
}

/**
 * Warms what typed math needs before the first keystroke: the math fonts and
 * MathLive's math-mode typesetting (since MathLive 0.111 it no longer consults
 * Compute Engine while typesetting; it uses it only for MathJSON and the
 * clipboard, when the app has registered one). Placeholders are upright
 * `\text{}` words (MATHFIELD-PLACEHOLDER1), so nothing on screen does this
 * until the user types; without it, the first edit pays for all of it.
 */
export function warmMathLiveTypesetting({
  fonts = globalThis.document?.fonts,
  typeset = (latex: string) => { convertLatexToMarkup(latex); },
  whenIdle = (task: () => void) => (globalThis.requestIdleCallback ? globalThis.requestIdleCallback(task) : setTimeout(task, 0)),
}: {
  fonts?: Pick<FontFaceSet, 'load'>;
  typeset?: (latex: string) => void;
  whenIdle?: (task: () => void) => unknown;
} = {}) {
  for (const font of ['italic 400 1em KaTeX_Math', '400 1em KaTeX_Main']) {
    fonts?.load(font).catch(() => undefined);
  }
  whenIdle(() => {
    try { typeset(String.raw`a\sin(x)+\frac{1}{x}`); } catch { /* warming is best effort */ }
  });
}
