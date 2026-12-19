// Phone probe 2: where a long or tall input overflows, and what scrolls (read-only investigation).
const { chromium, devices } = require('playwright');
(async () => {
  const browser = await chromium.launch();
  const ctx = await browser.newContext({ ...devices['Pixel 7'] });
  const page = await ctx.newPage();
  await page.goto('http://localhost:1420/', { waitUntil: 'networkidle' });
  await page.waitForTimeout(1500);
  for (const latex of ['x^{12}-3x^{11}+5x^{10}-7x^9+11x^8-13x^7+17x^6-19x^5+23x^4-29x^3+31x^2-37x+41=0', '\\frac{\\frac{\\frac{1}{x+1}}{\\frac{2}{x+2}}}{\\frac{\\frac{3}{x+3}}{\\frac{4}{x+4}}}=\\sqrt{\\frac{\\frac{5}{x}}{\\frac{6}{x^2}}}']) {
    const r = await page.evaluate(async (latex) => {
      const f = document.querySelector('math-field');
      f.setValue(latex);
      await new Promise(res => setTimeout(res, 400));
      const out = { field: [f.clientWidth, f.scrollWidth, f.clientHeight, f.scrollHeight, getComputedStyle(f).overflowX, getComputedStyle(f).overflowY] };
      for (const p of ['container', 'content']) {
        const el = f.shadowRoot.querySelector(`[part~="${p}"]`);
        const cs = getComputedStyle(el);
        out[p] = [el.clientWidth, el.scrollWidth, el.clientHeight, el.scrollHeight, cs.overflowX, cs.overflowY, cs.touchAction];
      }
      // ancestors with overflow
      const anc = []; let a = f.parentElement;
      while (a && anc.length < 6) { const cs = getComputedStyle(a); anc.push([a.className.toString().slice(0, 40), a.clientWidth, a.scrollWidth, cs.overflowX, cs.overflowY]); a = a.parentElement; }
      out.ancestors = anc;
      return out;
    }, latex);
    console.log(JSON.stringify(r));
  }
  await page.screenshot({ path: '/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/phone/Pixel7-long.png' });
  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
