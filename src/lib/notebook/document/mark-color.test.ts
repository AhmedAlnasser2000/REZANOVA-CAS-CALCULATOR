// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import JSZip from 'jszip';
import { describe, expect, it } from 'vitest';

import { createNotebookStoredRecordV1 } from '../persistence/contracts';
import { createInMemoryNotebookAssetPort } from '../persistence/port';
import { buildNotebookPublicationProjection } from '../publication/projection';
import { buildNotebookWebPackage } from '../publication/web';
import { notebookMarkColor, notebookMarkDocxColor } from './mark-color';
import { createNotebookRichDocument, isNotebookRichDocument } from './model';
import { notebookDocumentFromTiptap, notebookDocumentToTiptap } from './tiptap-adapter';
import type { NotebookRichDocument } from './types';

const NOW = '2026-12-19T10:00:00.000Z';

// The app's own palettes (NotebookSelectionToolbar, NotebookRichToolbar) and mark defaults.
const PALETTE = [
  '#edf2e8', '#c5dda9', '#9dcdf0', '#e5c47a', '#efa79a', '#c7b8ef',
  '#40573a', '#24506a', '#66501f', '#663b48', '#245b55', '#504066',
  '#fff2a8', '#b8d49c',
];

const HOSTILE = [
  'red;} * { background: url(https://example.com/t) } .x {',
  'red; background-image: url(https://example.com/t)',
  '#fff2a8;}</style><script>alert(1)</script>',
  'url(https://example.com/t)',
  'var(--surface-page)',
  'expression(alert(1))',
  'rgb(1,2,3);color:red',
  'rgb(1, 2, url(x))',
  'red\\;',
  '#12345',
  '',
];

describe('Notebook mark colours (OFFLINE1 security review)', () => {
  it('keeps every colour the app itself writes, and plain colours from pasted text', () => {
    for (const color of PALETTE) expect(notebookMarkColor(color)).toBe(color);
    for (const color of ['#abc', '#abcd', '#AABBCCDD', 'rgb(255, 242, 168)', 'rgba(0,0,0,0.5)',
      'rgb(10 20 30 / 50%)', 'hsl(120deg 50% 40%)', 'hsla(120, 50%, 40%, .4)', 'red', 'Transparent']) {
      expect(notebookMarkColor(color)).toBe(color);
    }
    expect(notebookMarkColor('  #c5dda9 ')).toBe('#c5dda9');
  });

  it('drops anything that could end a CSS rule, add a declaration or load a URL', () => {
    for (const value of HOSTILE) expect(notebookMarkColor(value)).toBeUndefined();
    for (const value of [undefined, null, 7, {}]) expect(notebookMarkColor(value)).toBeUndefined();
  });

  it('answers at once on values built to make a pattern backtrack (found in security testing)', () => {
    const started = performance.now();
    for (const digits of [400, 5_000, 200_000]) {
      expect(notebookMarkColor(`rgb(${'1'.repeat(digits)}x`)).toBeUndefined();
      expect(notebookMarkColor(`rgb(${'1 '.repeat(digits)}x`)).toBeUndefined();
      expect(notebookMarkColor(`${'a'.repeat(digits)}1`)).toBeUndefined();
      expect(notebookMarkDocxColor(`rgb(${'1'.repeat(digits)}`)).toBeUndefined();
    }
    expect(performance.now() - started).toBeLessThan(500);
    // Adjacent digits are one number, never three.
    expect(notebookMarkColor('rgb(123)')).toBeUndefined();
    expect(notebookMarkColor('rgb(1 2)')).toBeUndefined();
  });

  it('gives Word six hex digits, or nothing', () => {
    expect(notebookMarkDocxColor('#c5dda9')).toBe('c5dda9');
    expect(notebookMarkDocxColor('#abc')).toBe('aabbcc');
    expect(notebookMarkDocxColor('#abcd')).toBe('aabbcc');
    expect(notebookMarkDocxColor('#11223344')).toBe('112233');
    expect(notebookMarkDocxColor('rgb(255, 242, 168)')).toBe('fff2a8');
    expect(notebookMarkDocxColor('rgb(256, 0, 0)')).toBeUndefined();
    expect(notebookMarkDocxColor('red')).toBeUndefined();
    for (const value of HOSTILE) expect(notebookMarkDocxColor(value)).toBeUndefined();
  });

  it('a hostile colour in a saved document still opens, and never reaches the editor', () => {
    const base = createNotebookRichDocument({ now: () => new Date(NOW), title: 'Colours' });
    const document: NotebookRichDocument = {
      ...base,
      content: [{
        type: 'paragraph', id: 'p',
        content: [
          { type: 'text', text: 'bad', marks: [{ type: 'highlight', color: HOSTILE[0] }, { type: 'textStyle', color: HOSTILE[1] }] },
          { type: 'text', text: 'good', marks: [{ type: 'highlight', color: '#40573a' }, { type: 'textStyle', color: '#c5dda9' }] },
        ],
      }],
    };
    expect(isNotebookRichDocument(document)).toBe(true);
    const editor = notebookDocumentToTiptap(document);
    const text = JSON.stringify(editor);
    expect(text).not.toContain('url(');
    expect(text).toContain('#40573a');
    expect(text).toContain('#c5dda9');
    const back = notebookDocumentFromTiptap(editor, document);
    expect(JSON.stringify(back.content)).not.toContain('url(');
  });

  it('the web export writes only checked colours into styles.css', async () => {
    const base = createNotebookRichDocument({ now: () => new Date(NOW), title: 'Colours' });
    const document: NotebookRichDocument = {
      ...base,
      content: [{
        type: 'paragraph', id: 'p',
        content: [
          { type: 'text', text: 'bad', marks: [{ type: 'highlight', color: HOSTILE[0] }, { type: 'textStyle', color: HOSTILE[2] }] },
          { type: 'text', text: 'good', marks: [{ type: 'textStyle', color: '#c5dda9' }] },
        ],
      }],
    };
    const projection = await buildNotebookPublicationProjection({
      assetPort: createInMemoryNotebookAssetPort(),
      compatibilityFindings: [],
      createdAt: NOW,
      layout: { pageCount: 1, fragments: [] },
      record: createNotebookStoredRecordV1(document, { libraryId: 'library.colours', revision: 1, savedAt: NOW }),
      request: { format: 'web', scope: { kind: 'document' } },
    });
    const zip = await JSZip.loadAsync((await buildNotebookWebPackage(projection)).bytes);
    const css = await zip.file('styles.css')!.async('string');
    const html = await zip.file('index.html')!.async('string');
    expect(css).not.toContain('example.com');
    expect(css).not.toContain('</style>');
    expect(html).not.toContain('<script>alert');
    expect(css).toContain('background-color: #fff2a8');
    expect(css).toContain('color: #c5dda9');
  });
});
