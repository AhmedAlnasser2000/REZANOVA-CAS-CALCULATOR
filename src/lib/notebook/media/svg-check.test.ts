// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { inspectNotebookImage } from './image';

const inspect = (source: string) => inspectNotebookImage(new TextEncoder().encode(source));
const NS = 'xmlns="http://www.w3.org/2000/svg"';
const long = (count: number) => ' '.repeat(count);

describe('the safety check of an SVG picture', () => {
  // GitHub code scanning #58: the check ended a tag at a `>` inside quotes and never read what followed.
  it.each([
    ['a script hidden after a > in quotes', `<svg ${NS} onload="alert(1)/*>*/"></svg>`],
    ['one behind an innocent attribute with a >', `<svg ${NS} aria-label="a>b" onload="alert(1)"/>`],
    ['one in single quotes', `<svg ${NS} aria-label='a>b' onload='alert(1)'/>`],
    ['one with the quotes of the other kind inside', `<svg ${NS} aria-label="it's > this" onload='alert("1")'/>`],
    ['a script element after a > in quotes', `<svg ${NS}><g aria-label=">"><script>alert(1)</script></g></svg>`],
    ['a script element with a prefix', `<svg ${NS} xmlns:s="http://www.w3.org/2000/svg"><s:script>alert(1)</s:script></svg>`],
    ['an outside address written with character codes', `<svg ${NS}><rect fill="u&#114;l(https://example.com/x)"/></svg>`],
    ['an outside address in a style, written with character codes', `<svg ${NS}><style>rect{fill:ur&#x6c;(https://example.com/x)}</style></svg>`],
    ['an address that never ends', `<svg ${NS}><rect fill="url(https://example.com/x"/></svg>`],
  ])('refuses %s', (_name, source) => {
    expect(() => inspect(source)).toThrow(/^Notebook SVG/u);
  });

  it.each([
    ['an attribute without a value', `<svg ${NS} hidden></svg>`],
    ['an attribute without quotes', `<svg ${NS} width=5></svg>`],
    ['a quote that never closes', `<svg ${NS} width="5></svg>`],
    ['a tag inside a tag', `<svg ${NS} width="<g>"></svg>`],
    ['two attributes run together', `<svg ${NS} x="1"onload="1"></svg>`],
    ['tags closed in the wrong order', `<svg ${NS}><g><a></g></a></svg>`],
    ['a tag never closed', `<svg ${NS}><g></svg>`],
    ['two pictures in one file', `<svg ${NS}></svg><svg ${NS}></svg>`],
    ['a comment never closed', `<svg ${NS}><!-- </svg>`],
    ['a comment that a web page would end sooner', `<svg ${NS}><!--><g id="a"/>--></svg>`],
    ['a lone <', `<svg ${NS}>a < b</svg>`],
  ])('refuses what is not well-formed: %s', (_name, source) => {
    expect(() => inspect(source)).toThrow(/^Notebook SVG/u);
  });

  it.each([
    ['a > in a label', `<svg ${NS} aria-label="a > b"><title>1 &gt; 0</title></svg>`],
    ['comments, also with tags in them', `<svg ${NS}><!-- <g onclick="no"> was here --><rect width="1" height='2' /></svg>`],
    ['a style in a CDATA section', `<svg ${NS}><style><![CDATA[ g > rect { fill: url(#paint) } ]]></style><g><rect/></g></svg>`],
    ['line breaks between attributes', `<svg\n  ${NS}\n  viewBox = "0 0 1 1"\n>\n</svg\n>\n`],
    ['references inside the picture', `<svg ${NS} xmlns:xlink="http://www.w3.org/1999/xlink"><defs><g id="a"/></defs><use xlink:href="#a"/><rect fill="url( '#a' )"/></svg>`],
    ['a comment before the picture', `<!-- made by hand -->\n<svg ${NS}/>`],
  ])('takes %s', (_name, source) => {
    expect(inspect(source).mimeType).toBe('image/svg+xml');
  });

  // GitHub code scanning #59: the time grew with the square of the length (and the cube, for `url(`).
  it.each([
    ['spaces in a tag', `<svg ${NS}><g ${long(400_000)}<`],
    ['spaces in an address', `<svg ${NS}><rect fill="url(${long(400_000)}"/></svg>`],
    ['many open addresses', `<svg ${NS}><rect fill="${'url('.repeat(100_000)}"/></svg>`],
    ['spaces after a name', `<svg ${NS}><g x${long(400_000)}/></svg>`],
  ])('answers at once however long the file is: %s', (_name, source) => {
    const start = performance.now();
    expect(() => inspect(source)).toThrow(/^Notebook SVG/u);
    expect(performance.now() - start).toBeLessThan(1_000);
  });

  it('answers at once on the file the code scanning named, whose tag is only a comment', () => {
    const start = performance.now();
    expect(inspect(`<svg ${NS}><!--<g ${long(400_000)}<--></svg>`).mimeType).toBe('image/svg+xml');
    expect(performance.now() - start).toBeLessThan(1_000);
  });
});
