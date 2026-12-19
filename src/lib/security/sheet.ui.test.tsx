// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, describe, expect, it } from 'vitest';

import { adoptSheet } from './sheet';

type Adopting = { adoptedStyleSheets?: CSSStyleSheet[] };
const rules = (sheet: CSSStyleSheet) => Array.from(sheet.cssRules, (rule) => rule.cssText.replaceAll(/\s+/gu, ' '));

describe('where the browser has script-made stylesheets (every browser the app supports)', () => {
  // jsdom has the stylesheet object but not the document's list of adopted ones; a plain array stands in for it.
  const adopting = document as unknown as Adopting;
  afterEach(() => {
    delete adopting.adoptedStyleSheets;
  });

  it('adds a stylesheet with the given rules and creates no style element', () => {
    adopting.adoptedStyleSheets = [];
    const sheet = adoptSheet(document, '.a { top: 1px; }');
    expect(adopting.adoptedStyleSheets).toHaveLength(1);
    expect(rules(adopting.adoptedStyleSheets[0])).toEqual(['.a { top: 1px; }']);
    expect(document.querySelectorAll('style')).toHaveLength(0);
    sheet.remove();
  });

  it('replaces its rules in place, as often as asked, and can be emptied', () => {
    adopting.adoptedStyleSheets = [];
    const sheet = adoptSheet(document);
    expect(rules(adopting.adoptedStyleSheets[0])).toEqual([]);
    sheet.replace('.a { top: 1px; }\n.b { top: 2px; }');
    expect(rules(adopting.adoptedStyleSheets[0])).toEqual(['.a { top: 1px; }', '.b { top: 2px; }']);
    sheet.replace('');
    expect(rules(adopting.adoptedStyleSheets[0])).toEqual([]);
    expect(adopting.adoptedStyleSheets).toHaveLength(1);
    sheet.remove();
  });

  it('keeps sheets in the order they were added, and removing one leaves the others, including a stranger\'s', () => {
    const stranger = new CSSStyleSheet();
    adopting.adoptedStyleSheets = [stranger];
    const first = adoptSheet(document, '.first { top: 1px; }');
    const second = adoptSheet(document, '.second { top: 2px; }');
    expect(adopting.adoptedStyleSheets.map((sheet) => rules(sheet)[0] ?? 'stranger')).toEqual(['stranger', '.first { top: 1px; }', '.second { top: 2px; }']);
    first.remove();
    expect(adopting.adoptedStyleSheets.map((sheet) => rules(sheet)[0] ?? 'stranger')).toEqual(['stranger', '.second { top: 2px; }']);
    first.remove();
    expect(adopting.adoptedStyleSheets).toHaveLength(2);
    second.remove();
    expect(adopting.adoptedStyleSheets).toEqual([stranger]);
  });

  it('a removed sheet ignores later text instead of coming back', () => {
    adopting.adoptedStyleSheets = [];
    const sheet = adoptSheet(document, '.a { top: 1px; }');
    sheet.remove();
    expect(() => sheet.replace('.b { top: 2px; }')).not.toThrow();
    expect(adopting.adoptedStyleSheets).toEqual([]);
  });

  it('carries the medium it is for', () => {
    adopting.adoptedStyleSheets = [];
    const sheet = adoptSheet(document, '@page { margin: 0; }', 'print');
    expect(adopting.adoptedStyleSheets[0].media.mediaText).toBe('print');
    sheet.remove();
  });
});

describe('where it does not (the test environment, a browser older than the app supports)', () => {
  afterEach(() => {
    document.querySelectorAll('style').forEach((element) => element.remove());
  });

  it('falls back to a style element with the same text, medium and lifetime', () => {
    expect('adoptedStyleSheets' in document).toBe(false);
    const sheet = adoptSheet(document, '.a { top: 1px; }', 'print');
    const element = document.head.querySelector('style');
    expect(element?.textContent).toBe('.a { top: 1px; }');
    expect(element?.media).toBe('print');
    sheet.replace('.b { top: 2px; }');
    expect(element?.textContent).toBe('.b { top: 2px; }');
    sheet.remove();
    expect(document.querySelectorAll('style')).toHaveLength(0);
    expect(() => sheet.replace('.c { top: 3px; }')).not.toThrow();
    expect(document.querySelectorAll('style')).toHaveLength(0);
  });
});
