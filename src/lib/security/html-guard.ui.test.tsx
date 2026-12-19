// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { convertLatexToMarkup } from 'mathlive';
import { describe, expect, it } from 'vitest';

import { cleaned, findUnsafe, FORBIDDEN_ELEMENTS } from './html-guard';

/** An inert parse, as the policies module does it: a template in a document with no window. */
function parse(html: string): DocumentFragment {
  const template = document.implementation.createHTMLDocument('').createElement('template');
  template.innerHTML = html;
  return template.content;
}

describe('the HTML guard', () => {
  it('names the elements it refuses', () => {
    expect(FORBIDDEN_ELEMENTS).toEqual(['script', 'iframe', 'object', 'embed', 'base', 'meta', 'link']);
  });

  it.each([
    ['<script>1</script>', '<script>'],
    ['<img src=x onerror=1>', 'onerror'],
    // An attribute value holding ">" does not hide the attribute after it.
    ['<img title=">" onerror=1>', 'onerror'],
    ['<a href="javascript:1">x</a>', 'javascript:'],
    ['<a href=" JaVaScRiPt:1">x</a>', 'javascript:'],
    ['<a href="java\tscript:1">x</a>', 'javascript:'],
    ['<iframe srcdoc="x"></iframe>', '<iframe>'],
    ['<p srcdoc="x">x</p>', 'srcdoc'],
    ['<svg><script>1</script></svg>', '<script>'],
    ['<math><mtext><script>1</script></mtext></math>', '<script>'],
    ['<base href="//x">', '<base>'],
    ['<meta http-equiv=refresh content=0>', '<meta>'],
    ['<link rel=stylesheet href=//x>', '<link>'],
    ['<form action="javascript:1"></form>', 'javascript:'],
    ['<button formaction="javascript:1">x</button>', 'javascript:'],
    ['<svg><a xlink:href="javascript:1">x</a></svg>', 'javascript:'],
    ['<object data="x"></object>', '<object>'],
    ['<embed src="x">', '<embed>'],
    ['<b ONCLICK=1>x</b>', 'onclick'],
    ['<template><script>1</script></template>', '<script>'],
  ])('refuses %s and says why', (html, what) => {
    const found = findUnsafe(html, parse);
    expect(found.length).toBeGreaterThan(0);
    expect(found.join(' | ')).toContain(what);
  });

  it.each([
    ['<span>once = 2</span>'],
    ['<span title="a>b">x</span>'],
    ['<style>.a{color:red}</style><span style="top:1px">x</span>'],
    ['<svg><use xlink:href="#svg-commit"/></svg>'],
    ['<td>x</td>'],
    ['<a href="https://example.com/javascript:1">x</a>'],
    ['<p data-onload="1" id="onward">javascript: is only text here</p>'],
    [''],
  ])('accepts %s', (html) => {
    expect(findUnsafe(html, parse)).toEqual([]);
  });

  it.each([
    ['x^2', 'x^2'],
    ['a 2 by 2 matrix', '\\begin{pmatrix}a & b\\\\ c & d\\end{pmatrix}'],
    ['text mode', '\\text{once } x = 2'],
    ['a fraction under a root', '\\sqrt{\\frac{1}{x}}'],
  ])("accepts MathLive's own markup for %s", (_name, latex) => {
    const markup = convertLatexToMarkup(latex);
    expect(markup.length).toBeGreaterThan(20);
    expect(findUnsafe(markup, parse)).toEqual([]);
  });

  it('cleans by removing the unsafe parts and keeping the rest', () => {
    const fragment = parse('<p>a</p><script>1</script><meta charset=utf-8><b onclick=1>b</b>');
    expect(cleaned(fragment)).toBe('<p>a</p><b>b</b>');
  });

  it('cleans addresses and nested finds, and leaves safe attributes alone', () => {
    const fragment = parse(
      '<div class="k"><a href="javascript:1" title="t">x</a><svg><script>1</script><use xlink:href="#a"/></svg><iframe srcdoc="y"></iframe></div>',
    );
    const html = cleaned(fragment);
    expect(html).toBe('<div class="k"><a title="t">x</a><svg><use xlink:href="#a"></use></svg></div>');
    expect(findUnsafe(html, parse)).toEqual([]);
  });

  it('what it cleans has nothing left to find', () => {
    for (const html of ['<img src=x onerror=1>', '<form action="javascript:1"><button formaction="javascript:2">x</button></form>', '<template><script>1</script><b>k</b></template>']) {
      expect(findUnsafe(cleaned(parse(html)), parse)).toEqual([]);
    }
  });
});
