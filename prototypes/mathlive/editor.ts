// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The editor-checks page: real MathLive (the pinned version) configured as the app configures it, with the
// extension package on `window.ext` for the Playwright checks.
import 'mathlive';
import 'mathlive/fonts.css';
import type { MathfieldElement } from 'mathlive';
import * as ext from '../../src/lib/mathlive-ext';
import { configureMathLiveRuntime } from '../../src/mathlive-runtime';

declare global {
  interface Window {
    ext: typeof ext;
    ready: Promise<void>;
  }
}

configureMathLiveRuntime();
window.ext = ext;
window.ready = customElements.whenDefined('math-field').then(() => {
  for (const id of ['field', 'other']) {
    const field = document.getElementById(id) as MathfieldElement;
    // As MathEditor sets it for the app's fields.
    field.smartFence = true;
  }
});
