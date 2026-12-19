// Phone probe 3: the candidate phone rules, injected for testing only (no app change).
const { chromium, devices } = require('playwright');
const out = '/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/phone';
const CSS = `@media (pointer: coarse) and (max-width: 640px) {
  math-field::part(menu-toggle) { display: none; }
  math-field::part(virtual-keyboard-toggle) { min-width: 36px; min-height: 36px; width: 36px; height: 36px; margin-right: 0; }
  math-field::part(content) { overflow-x: auto; overflow-y: hidden; scrollbar-width: none; }
  math-field::part(container) { touch-action: pan-x pan-y; }
}`;
(async () => {
  const browser = await chromium.launch();
  const ctx = await browser.newContext({ ...devices['Pixel 7'] });
  const page = await ctx.newPage();
  await page.goto('http://localhost:1420/', { waitUntil: 'networkidle' });
  await page.waitForTimeout(1500);
  await page.addStyleTag({ content: CSS });
  const long = 'x^{12}-3x^{11}+5x^{10}-7x^9+11x^8-13x^7+17x^6-19x^5+23x^4-29x^3+31x^2-37x+41=0';
  await page.evaluate(l => { const f = document.querySelector('math-field'); f.mathVirtualKeyboardPolicy = 'manual'; f.setValue(l); }, long);
  await page.waitForTimeout(300);
  const parts = () => page.evaluate(() => { const f = document.querySelector('math-field'); const g = p => { const e = f.shadowRoot.querySelector(`[part~="${p}"]`); const b = e.getBoundingClientRect(); return [Math.round(b.width), Math.round(b.height), e.scrollLeft, e.clientWidth, e.scrollWidth]; }; return { kbToggle: g('virtual-keyboard-toggle'), content: g('content'), kbVisible: window.mathVirtualKeyboard.visible }; });
  console.log('before tap', JSON.stringify(await parts()));
  const box = await page.locator('math-field').first().boundingBox();
  await page.touchscreen.tap(box.x + 40, box.y + box.height / 2);
  await page.waitForTimeout(800);
  console.log('after tapping the field', JSON.stringify(await parts()));
  await page.screenshot({ path: `${out}/candidate-focused.png` });
  // swipe left inside the content with CDP touch events
  const cdp = await ctx.newCDPSession(page);
  const c = await page.evaluate(() => { const e = document.querySelector('math-field').shadowRoot.querySelector('[part~="content"]'); const b = e.getBoundingClientRect(); const cs = getComputedStyle(e); const k = document.querySelector('math-field').shadowRoot.querySelector('[part~="container"]'); return [b.x, b.width, cs.overflowX, getComputedStyle(k).touchAction]; }); console.log('content box and styles', JSON.stringify(c)); const y = box.y + box.height / 2, x0 = c[0] + c[1] - 10, x1 = c[0] + 10;
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: x0, y }] });
  for (let i = 1; i <= 8; i++) await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: x0 + (x1 - x0) * i / 8, y }] });
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await page.waitForTimeout(600);
  console.log('after swipe', JSON.stringify(await parts()));
  await page.screenshot({ path: `${out}/candidate-swiped.png` });
  // the keyboard toggle opens the keyboard on demand
  const t = await page.evaluate(() => { const e = document.querySelector('math-field').shadowRoot.querySelector('[part~="virtual-keyboard-toggle"]'); const b = e.getBoundingClientRect(); return [b.x + b.width / 2, b.y + b.height / 2]; });
  await page.touchscreen.tap(t[0], t[1]);
  await page.waitForTimeout(900);
  console.log('after tapping the keyboard icon', JSON.stringify(await parts()));
  await page.screenshot({ path: `${out}/candidate-keyboard.png` });
  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
