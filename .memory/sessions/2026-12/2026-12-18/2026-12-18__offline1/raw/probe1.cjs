// Phone probe: how MathLive behaves on touch today (read-only investigation for OFFLINE1).
const { chromium, webkit, devices } = require('playwright');
const out = '/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/phone';
(async () => {
  for (const [engine, name] of [[chromium, 'Pixel 7'], [webkit, 'iPhone 15']]) {
    const browser = await engine.launch();
    const ctx = await browser.newContext({ ...devices[name] });
    const page = await ctx.newPage();
    await page.goto('http://localhost:1420/', { waitUntil: 'networkidle' });
    await page.waitForTimeout(1500);
    const tag = name.replace(/\s/g, '');
    await page.screenshot({ path: `${out}/${tag}-start.png` });
    const fields = await page.$$('math-field');
    console.log(name, 'math-fields:', fields.length);
    const info = await page.evaluate(() => [...document.querySelectorAll('math-field')].slice(0, 3).map(f => {
      const r = f.getBoundingClientRect();
      const ta = f.shadowRoot && f.shadowRoot.querySelector('textarea, [contenteditable], input');
      const parts = {};
      for (const p of ['virtual-keyboard-toggle', 'menu-toggle', 'container', 'content']) {
        const el = f.shadowRoot && f.shadowRoot.querySelector(`[part~="${p}"]`);
        if (el) { const b = el.getBoundingClientRect(); parts[p] = [Math.round(b.width), Math.round(b.height), getComputedStyle(el).overflowX, getComputedStyle(el).touchAction]; }
      }
      return { w: Math.round(r.width), h: Math.round(r.height), policy: f.mathVirtualKeyboardPolicy, inputmode: ta && ta.getAttribute('inputmode'), tag: ta && ta.tagName, parts };
    }));
    console.log(JSON.stringify(info));
    if (fields.length) {
      await fields[0].tap();
      await page.waitForTimeout(1200);
      const kb = await page.evaluate(() => {
        const k = document.querySelector('.ML__keyboard') || document.querySelector('math-virtual-keyboard');
        const vk = window.mathVirtualKeyboard;
        return { visible: vk ? vk.visible : null, rect: vk && vk.boundingRect ? [Math.round(vk.boundingRect.height)] : null, el: !!k };
      });
      console.log('after tap', JSON.stringify(kb), 'viewport', JSON.stringify(page.viewportSize()));
      await page.screenshot({ path: `${out}/${tag}-tap.png` });
    }
    await browser.close();
  }
})().catch(e => { console.error(e); process.exit(1); });
