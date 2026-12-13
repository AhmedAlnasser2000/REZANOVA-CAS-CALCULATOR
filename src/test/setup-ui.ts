// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeAll, vi } from 'vitest';

class MockMathFieldElement extends HTMLElement {
  private latexValue = '';

  readOnly = false;

  smartFence = true;

  smartSuperscript = true;

  inlineShortcuts: Record<string, string> = {};

  placeholder = '';

  mathVirtualKeyboardPolicy = 'auto';

  position = 0;

  lastOffset = 0;

  selectionIsCollapsed = true;

  commandLog: string[] = [];

  getValue() {
    return this.latexValue;
  }

  setValue(value: string) {
    this.latexValue = value;
    this.lastOffset = value.length;
    this.position = Math.min(this.position, this.lastOffset);
    this.setAttribute('data-value', value);
  }

  executeCommand(command: string) {
    this.commandLog.push(command);
    if (command === 'moveToPreviousChar') {
      if (this.position <= 0) {
        return false;
      }
      this.position -= 1;
      return true;
    }
    if (command === 'moveToNextChar') {
      if (this.position >= this.lastOffset) {
        return false;
      }
      this.position += 1;
      return true;
    }
    return true;
  }

  insert(value: string) {
    this.latexValue = `${this.latexValue.slice(0, this.position)}${value}${this.latexValue.slice(this.position)}`;
    this.position += value.length;
    this.lastOffset = this.latexValue.length;
    this.setAttribute('data-value', this.latexValue);
    this.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }
}

// jsdom has no layout. Since prosemirror-view 1.43, ProseMirror places the caret for
// a click itself: it asks the document what lies under the pointer
// (`elementFromPoint`, `caretPositionFromPoint`) and prevents the browser's default.
// jsdom cannot answer, and some Notebook tests stub `elementFromPoint` to return the
// whole editor, so test clicks landed in the wrong place (NOTEBOOK-UI-TESTS1). While a
// mouse-down or mouse-up is being delivered, both hit tests answer with the element the
// test clicked, as a browser would; the caret goes at the end of its text, where
// user-event placed it before. Each file's own stub is restored straight after, so
// pointer-move code (drags) keeps the stubs its tests rely on. `Selection.modify`,
// which ProseMirror uses to settle the caret's side, is absent from jsdom.
function caretAtEndOfText(target: Node) {
  const walker = document.createTreeWalker(target, NodeFilter.SHOW_TEXT);
  let last: Text | null = null;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if ((node as Text).data.length > 0) last = node as Text;
  }
  if (last) return { offsetNode: last as Node, offset: last.data.length };
  // No text, such as an empty paragraph (`<p><br></p>`): a browser puts the caret at
  // the start of the innermost last element, not between blocks.
  let element = target instanceof Element ? target : target.parentElement;
  while (element?.lastElementChild && element.lastElementChild.tagName !== 'BR') {
    element = element.lastElementChild;
  }
  return { offsetNode: (element ?? target) as Node, offset: 0 };
}

function answerHitTestsWhileDelivering(event: Event) {
  const target = event.target instanceof Node ? event.target : null;
  if (!target) return;
  const element = target instanceof Element ? target : target.parentElement;
  const ownStubs = ['elementFromPoint', 'caretPositionFromPoint'].map(
    (name) => [name, Object.getOwnPropertyDescriptor(document, name)] as const,
  );
  Object.defineProperty(document, 'elementFromPoint', { configurable: true, value: () => element });
  Object.defineProperty(document, 'caretPositionFromPoint', {
    configurable: true,
    value: () => caretAtEndOfText(target),
  });
  // Dispatch is synchronous, so this runs once every handler of the event has finished.
  queueMicrotask(() => {
    for (const [name, descriptor] of ownStubs) {
      if (descriptor) Object.defineProperty(document, name, descriptor);
      else Reflect.deleteProperty(document, name);
    }
  });
}

beforeAll(() => {
  document.addEventListener('mousedown', answerHitTestsWhileDelivering, true);
  document.addEventListener('mouseup', answerHitTestsWhileDelivering, true);
  if (!('modify' in Selection.prototype)) {
    Object.defineProperty(Selection.prototype, 'modify', { configurable: true, value() {} });
  }

  if (!customElements.get('math-field')) {
    customElements.define('math-field', MockMathFieldElement);
  }

  if (!window.mathVirtualKeyboard) {
    const virtualKeyboard = new EventTarget() as unknown as Window['mathVirtualKeyboard'];
    (virtualKeyboard as { layouts: unknown; editToolbar: string }).layouts = [];
    (virtualKeyboard as { layouts: unknown; editToolbar: string }).editToolbar = 'default';
    window.mathVirtualKeyboard = virtualKeyboard;
  }

  if (!window.matchMedia) {
    Object.defineProperty(window, 'matchMedia', {
      writable: true,
      value: vi.fn().mockImplementation((query: string) => ({
        matches: false,
        media: query,
        onchange: null,
        addListener: vi.fn(),
        removeListener: vi.fn(),
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
        dispatchEvent: vi.fn(),
      })),
    });
  }

  Object.defineProperty(navigator, 'clipboard', {
    configurable: true,
    value: {
      writeText: vi.fn().mockResolvedValue(undefined),
      readText: vi.fn().mockResolvedValue(''),
    },
  });

  document.execCommand = vi.fn().mockReturnValue(true);
});

afterEach(() => {
  cleanup();
});
