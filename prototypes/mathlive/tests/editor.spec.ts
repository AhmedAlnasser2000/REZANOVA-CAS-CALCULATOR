// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0A-5 MATHLIVE1 part 5a on real MathLive (the pinned version), in Chromium:
// - the phantom fence of MathLive 0.108.3 stays fixed for every fence spelling;
// - meanings stored in tokens survive editing: the caret never rests inside a token, typing beside one stays
//   outside, Backspace removes the whole token, copy and paste keep it, and the binder reads the meaning;
// - declared names snap to one token, and the binder reads the token as the declared name.
import { expect, test, type Page } from '@playwright/test';
import { bindRows } from './bind';

const TOKEN = String.raw`\htmlData{sym=elementary-charge}{e}`;

async function open(page: Page) {
  await page.goto('/editor.html');
  await page.evaluate(() => window.ready);
}
const value = (page: Page, id = 'field') => page.evaluate(i => (document.getElementById(i) as HTMLElement & { getValue(): string }).getValue(), id);
async function setValue(page: Page, latex: string, id = 'field') {
  await page.evaluate(([i, v]) => (document.getElementById(i) as HTMLElement & { setValue(v: string): void }).setValue(v), [id, latex]);
}
/** The caret offsets of the field's meaning tokens, as the package reads them. */
const spans = (page: Page) => page.evaluate(() => window.ext.tokenSpans(document.getElementById('field') as never));
const position = (page: Page) => page.evaluate(() => (document.getElementById('field') as HTMLElement & { position: number }).position);
/**
 * Clicks a field and waits until its keyboard sink has the focus. MathLive moves the focus there about 100 ms after
 * the click; keys typed before that are lost, although `hasFocus()` already reports true.
 */
async function focusField(page: Page, id = 'field') {
  await page.locator(`#${id}`).click();
  await expect.poll(() => page.evaluate(i => {
    const f = document.getElementById(i);
    return document.activeElement === f && f?.shadowRoot?.activeElement != null;
  }, id)).toBe(true);
}
async function focusAt(page: Page, offset: number | 'end') {
  await focusField(page);
  await page.evaluate(o => {
    const f = document.getElementById('field') as HTMLElement & { position: number; lastOffset: number };
    f.position = o === 'end' ? f.lastOffset : o;
  }, offset);
}
/** Puts the caret at `from`, then moves it to `to`, as an arrow key or a click would. */
async function moveCaret(page: Page, from: number | 'end', to: number | 'end') {
  await focusAt(page, from);
  await page.evaluate(o => {
    const f = document.getElementById('field') as HTMLElement & { position: number; lastOffset: number };
    f.position = o === 'end' ? f.lastOffset : o;
  }, to);
}
async function guard(page: Page) {
  await page.evaluate(() => { window.ext.keepCaretOutsideTokens(document.getElementById('field') as never); });
}

test('the phantom fence stays fixed for every fence spelling', async ({ page }) => {
  await open(page);
  const fences = ['(', '[', '\\{', '|', '\\langle', '\\lfloor', '\\lceil', '\\lbrace', '\\vert', '\\lVert'];
  for (const open of fences) {
    const result = await page.evaluate(fence => {
      // A fresh field per fence, so one stuck field cannot carry over to the next.
      const old = document.getElementById('field') as HTMLElement;
      const f = document.createElement('math-field') as HTMLElement & { setValue(v: string): void; getValue(): string };
      f.id = 'field';
      old.replaceWith(f);
      f.setValue(`x=\\left${fence}`);
      const set = f.getValue();
      f.setValue('');
      const empty = f.getValue();
      f.setValue('y=2');
      return { set, empty, next: f.getValue() };
    }, open);
    expect(result, open).toEqual({ set: `x=\\left${open}`, empty: '', next: 'y=2' });
  }
});

test('a meaning token round-trips and reports its meaning', async ({ page }) => {
  await open(page);
  await setValue(page, `F=k${TOKEN}^2`);
  expect(await value(page)).toBe(`F=k${TOKEN}^2`);
  expect(await spans(page)).toEqual([{ id: 'elementary-charge', before: 3, end: 6 }]);
  expect(await page.evaluate(() => window.ext.meaningAt(document.getElementById('field') as never, 5))).toBe('elementary-charge');
  expect(await page.evaluate(() => window.ext.meaningAt(document.getElementById('field') as never, 2))).toBeUndefined();
});

test('without the guard, MathLive lets typing and Backspace into a token (why the guard exists)', async ({ page }) => {
  await open(page);
  await setValue(page, `k${TOKEN}+1`);
  await focusAt(page, 3); // inside the token, just after its glyph
  await page.keyboard.type('x');
  expect(await value(page)).toBe(String.raw`k\htmlData{sym=elementary-charge}{ex}+1`);
  await setValue(page, `k${TOKEN}+1`);
  await focusAt(page, 3);
  await page.keyboard.press('Backspace');
  expect(await value(page)).toBe(String.raw`k\htmlData{sym=elementary-charge}{}+1`);
});

test('with the guard, the caret never rests inside a token', async ({ page }) => {
  await open(page);
  await guard(page);
  await setValue(page, `F=k${TOKEN}^2+${TOKEN}`);
  const tokens = await spans(page);
  expect(tokens).toHaveLength(2);
  const inside = (p: number) => tokens.some(s => p > s.before && p < s.end);
  // Arrow keys across the whole row, both ways.
  await focusAt(page, 0);
  const seen: number[] = [];
  for (let k = 0; k < 14; k++) { await page.keyboard.press('ArrowRight'); seen.push(await position(page)); }
  for (let k = 0; k < 14; k++) { await page.keyboard.press('ArrowLeft'); seen.push(await position(page)); }
  expect(seen.filter(inside)).toEqual([]);
  expect(seen).toContain(tokens[0].end);
  expect(seen).toContain(tokens[0].before);
  // Setting the caret inside (as a click can) moves it to the nearer edge.
  for (const s of tokens) {
    for (let p = s.before + 1; p < s.end; p++) {
      await focusAt(page, p);
      expect(inside(await position(page)), `offset ${p}`).toBe(false);
    }
  }
});

test('with the guard, a mouse click on a marked letter leaves the caret outside its token', async ({ page }) => {
  await open(page);
  await guard(page);
  await setValue(page, `F=k${TOKEN}^2`);
  const [token] = await spans(page);
  const box = await page.evaluate(o => {
    const b = (document.getElementById('field') as HTMLElement & { getElementInfo(o: number): { bounds?: DOMRect } }).getElementInfo(o)?.bounds;
    return b ? { x: b.left, y: b.top, w: b.width, h: b.height } : null;
  }, token.end - 1); // the glyph inside the token
  expect(box).not.toBeNull();
  for (const fraction of [0.2, 0.5, 0.8]) {
    await page.mouse.click(box!.x + box!.w * fraction, box!.y + box!.h / 2);
    await expect.poll(() => position(page)).not.toBe(-1);
    const at = await position(page);
    expect(at > token.before && at < token.end, `click at ${fraction}: offset ${at}`).toBe(false);
  }
  await page.keyboard.type('x');
  expect(await value(page)).not.toContain('{ex}');
  expect(await value(page)).not.toContain('{xe}');
});

test('with the guard, typing beside a token stays outside and Backspace removes it whole', async ({ page }) => {
  await open(page);
  await guard(page);
  // k\htmlData{…}{e}: offset 1 is before the token, 2 and 3 are inside, 4 is after it.
  await setValue(page, `k${TOKEN}`);
  await focusAt(page, 'end');
  await page.keyboard.type('x');
  expect(await value(page)).toBe(`k${TOKEN}x`);
  await setValue(page, `k${TOKEN}`);
  await moveCaret(page, 1, 3); // moving right into it lands after it
  expect(await position(page)).toBe(4);
  await page.keyboard.type('x');
  expect(await value(page)).toBe(`k${TOKEN}x`);
  await setValue(page, `k${TOKEN}+1`);
  await moveCaret(page, 1, 3);
  await page.keyboard.press('Backspace');
  expect(await value(page)).toBe('k+1');
  await setValue(page, `k${TOKEN}`);
  await moveCaret(page, 'end', 2); // moving left into it lands before it
  expect(await position(page)).toBe(1);
  await page.keyboard.type('y');
  expect(await value(page)).toBe(`ky${TOKEN}`);
});

test('copy and paste keep a meaning token', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await open(page);
  await setValue(page, `I=I_0\\left(${TOKEN}^{x}-1\\right)`);
  await focusField(page);
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.press('ControlOrMeta+c');
  await focusField(page, 'other');
  await page.keyboard.press('ControlOrMeta+v');
  const source = await value(page);
  expect(source).toContain(TOKEN);
  await expect.poll(() => value(page, 'other')).toBe(source);
});

test('the binder reads the meaning a field stores', async ({ page }) => {
  await open(page);
  await guard(page);
  await setValue(page, `F=k${TOKEN}^2`);
  await focusAt(page, 'end');
  await page.keyboard.type('+e');
  const latex = await value(page);
  expect(latex).toBe(`F=k${TOKEN}^2+e`);
  const problem = await bindRows([{ math: latex }]);
  const constants = problem.symbols.filter(s => s.kind.k === 'constant').map(s => (s.kind as { id: string }).id).sort();
  expect(constants).toEqual(['elementary-charge', 'euler-e']);
  expect(problem.diagnostics.map(d => d.rule)).toContain('two-meanings');
});

test('declared names snap to one token, and the binder reads it as the name', async ({ page }) => {
  await open(page);
  await page.evaluate(() => {
    const f = document.getElementById('field') as HTMLElement & { onInlineShortcut: unknown };
    f.onInlineShortcut = window.ext.declaredNameShortcut(['mass', 'ma', 'massive', 'k']);
  });
  const typed = async (keys: string) => {
    await setValue(page, '');
    await focusField(page);
    await page.keyboard.type(keys, { delay: 25 });
    return value(page);
  };
  expect(await typed('massive=2')).toBe(String.raw`\mathit{massive}=2`);
  expect(await typed('mas=2')).toBe('mas=2');
  expect(await typed('ma+1')).toBe('ma+1'); // ma begins mass and massive: never snaps
  expect(await typed('kmassive')).toBe(String.raw`k\mathit{massive}`);
  // Backspace right after a snap removes the token's last letter, inside it (MathLive 0.111.4); the shortened word
  // is no longer the declared name, so the binder no longer reads it as one.
  await setValue(page, '');
  await focusField(page);
  await page.keyboard.type('massive', { delay: 25 });
  await page.keyboard.press('Backspace');
  expect(await value(page)).toBe(String.raw`\mathit{massiv}`);

  const latex = await typed('massive\\cdot a=F');
  const problem = await bindRows([{ keyword: 'param', main: 'massive' }, { math: latex }]);
  const massive = problem.symbols.find(s => s.key === 'm a s s i v e');
  expect(massive?.origin.k).toBe('declared');
  expect(massive?.uses).toBe(1);
  expect(problem.diagnostics.filter(d => d.level === 'error')).toEqual([]);
});
