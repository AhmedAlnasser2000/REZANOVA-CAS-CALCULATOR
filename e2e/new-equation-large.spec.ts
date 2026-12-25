// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Browser, type Page } from '@playwright/test';
import { cosinePolynomial, installClipboardCapture, setMathFieldLatex } from './helpers';

// EQUATION-TIDY2 part 5 (docs/architecture/equation/tidy2-spec.md): large answers on the real page. A polynomial that
// the rows share is written once, a very long one is folded, and no step of drawing freezes the page.

/**
 * No single step may keep the page's main thread busy for longer than this. The runners in CI are about half as fast as
 * a normal computer.
 */
const LONGEST_STEP_MS = process.env.CI ? 200 : 100;

// Playwright's own recorder copies the whole page around every action, on the page's main thread: 300 to 400 ms for an
// answer of this size, where the app's longest step takes 74 ms.
test.use({ trace: 'off' });

const answer = (page: Page) => page.getByTestId('new-equation-answer');

const until = (page: Page, ready: () => boolean) => page.waitForFunction(ready, undefined, { polling: 50, timeout: 60000 });
const complete = () => document.querySelector('.ne-rows-out')?.hasAttribute('aria-busy') === false;

type TraceEvent = { name: string; ph: string; pid: number; tid: number; tdur?: number; args: { name?: string } };
/**
 * Does something and holds every task of the page's main thread to the limit. Counted is the processor time of a task,
 * from Chrome's own trace: the browser's long tasks also contain the time in which the page only waits, for a busy
 * computer or for tiles that are drawn without a graphics card. `act` waits with `until`, since each look that a
 * waiting `expect` takes at a large page costs that page hundreds of milliseconds.
 */
async function expectNoFreeze(browser: Browser, page: Page, what: string, act: () => Promise<void>) {
  await browser.startTracing(page, { categories: ['disabled-by-default-devtools.timeline'] });
  await act();
  await page.waitForTimeout(100);
  const events = (JSON.parse((await browser.stopTracing()).toString()) as { traceEvents: TraceEvent[] }).traceEvents;
  const thread = (e: TraceEvent) => `${e.pid}/${e.tid}`;
  const main = new Set(events.filter(e => e.name === 'thread_name' && e.args.name === 'CrRendererMain').map(thread));
  const steps = events.filter(e => e.ph === 'X' && e.name === 'RunTask' && main.has(thread(e))).map(e => Math.round((e.tdur ?? 0) / 1000));
  expect(Math.max(0, ...steps), `${what}: the trace has the page's work`).toBeGreaterThan(0);
  expect(steps.filter(ms => ms > LONGEST_STEP_MS), what).toEqual([]);
}
const drawn = (page: Page) => expect(answer(page).locator('.ne-rows-out')).not.toHaveAttribute('aria-busy', /./, { timeout: 60000 });
const fitsThePage = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

async function solve(page: Page, row: string) {
  await page.goto('/');
  await setMathFieldLatex(page, row, 'new-equation-row-1');
  await page.getByTestId('new-equation-page').getByRole('button', { name: 'Solve', exact: true }).click();
  await expect(answer(page).getByTestId('new-equation-verified').locator('summary')).toHaveText('✓ Verified exactly', { timeout: 90000 });
  await drawn(page);
}

for (const [name, viewport] of [['desktop', { width: 1280, height: 800 }], ['narrow', { width: 390, height: 844 }]] as const) {
  test(`New Equation: a shared polynomial has a name and is folded when it is very long (${name})`, async ({ page }, testInfo) => {
    await installClipboardCapture(page);
    await page.setViewportSize(viewport);
    const p = cosinePolynomial(73);
    await solve(page, `${p.latex}=0`);
    await answer(page).getByRole('button', { name: 'Exact', exact: true }).click();
    await drawn(page);
    const names = answer(page).getByRole('button', { name: 'Go to p₁' });
    await expect(names).toHaveCount(p.degree);
    const polynomial = answer(page).getByRole('group', { name: 'Polynomial p₁' });
    await expect(polynomial).toContainText(`: a polynomial of degree ${p.degree}`);
    await answer(page).screenshot({ path: testInfo.outputPath(`folded-${name}.png`) });
    // A name leads to the polynomial.
    await names.first().click();
    await expect(polynomial).toBeFocused();
    await expect(polynomial).toBeInViewport();
    const chip = polynomial.locator('.ne-fold-chip');
    await expect(chip).toHaveText('Show');
    await chip.click();
    await expect(chip).toHaveText('Hide');
    await expect(polynomial.locator('.ne-power')).toHaveCount(p.text.split(/ [+-] /).length);
    // It wraps, and nothing runs off its box or the page.
    expect(await polynomial.evaluate(e => e.scrollWidth <= e.clientWidth)).toBe(true);
    expect(await fitsThePage(page)).toBe(true);
    await polynomial.screenshot({ path: testInfo.outputPath(`open-${name}.png`) });
    await chip.click();
    await expect(chip).toHaveText('Show');
    // Copy has the polynomial in full, once.
    await answer(page).getByRole('button', { name: 'Copy text', exact: true }).click();
    const text = await page.waitForFunction(() => window.__calcwizClipboardText).then(h => h.jsonValue()) as string;
    expect(text.split('\n')).toHaveLength(2 * p.degree + 1);
    expect(text.split('\n').at(-1)).toBe(`p₁(x) = ${p.text}`);
    expect(text.split('\n')[1].trim()).toBe('the smallest real root of p₁');
  });

  // The largest answer that the benchmark has (Chandrasekhar-7: 512 rows, 7 polynomials of degree 64 with coefficients
  // of hundreds of digits) takes the engine half a minute, so an answer of its size is put in place of a quick one.
  test(`New Equation: the largest answer never freezes the page (${name})`, async ({ browser, page }) => {
    await page.setViewportSize(viewport);
    await page.addInitScript(() => {
      const row = (i: number, style: string) => (i % 8 === 0
        ? { role: 'solution', depth: 0, latex: `\\left(t, u, v, w, x, y, z\\right) \\approx \\left(${style}.${i}, 14093.545279, -39867.01${i}, 41255.320628, 20.0024${i}, 7.5, -${i}.25\\right)`, text: `${i}` }
        : { role: 'definition', depth: 1, latex: `${'tuvwxyz'[i % 8 - 1]}:\\ \\text{the ${i} smallest real root of }p_{${i % 8}}`, text: `${i}`, name: { polynomial: i % 8 - 1, start: `${'tuvwxyz'[i % 8 - 1]}:\\ \\text{the ${i} smallest real root of }`.length, end: `${'tuvwxyz'[i % 8 - 1]}:\\ \\text{the ${i} smallest real root of }p_{${i % 8}}`.length } });
      const large = (style: string) => ({
        rows: Array.from({ length: 512 }, (_, i) => row(i, style)),
        polynomials: Array.from('tuvwxyz', (v, n) => ({
          name: `p_{${n + 1}}`, nameText: `p${n + 1}`, head: `p_{${n + 1}}\\left(${v}\\right)`, degree: 64, folded: true,
          terms: Array.from({ length: 65 }, (_, k) => [k % 2 ? '-' : '+', `${(k * 7919 + n) % 1000}`.repeat(170), k === 64 ? '' : `${v}^{${64 - k}}`]),
        })), copyLatex: style, plainText: style, fallback: false,
      });
      const presentations = { exact: large('1'), decimal: large('2'), both: large('3') };
      const Native = window.Worker;
      window.Worker = class extends Native {
        #heard: ((this: Worker, e: MessageEvent) => unknown) | null = null;
        constructor(url: string | URL, options?: WorkerOptions) {
          super(url, options);
          const engine = String(url).includes('engine.worker');
          super.addEventListener('message', e => {
            const m = e.data as { type: string; text: string; outcome: { kind: string; text: string } };
            const larger = (text: string) => JSON.stringify({ ...JSON.parse(text) as object, presentations });
            let data: unknown = m;
            if (engine && m.type === 'preview') data = { ...m, text: larger(m.text) };
            if (engine && m.type === 'done' && m.outcome.kind === 'answer') data = { ...m, outcome: { ...m.outcome, text: larger(m.outcome.text) } };
            // The check takes a moment, as it does for a real one: first the preview is drawn, then the checked answer comes.
            const pass = () => this.#heard?.call(this, new MessageEvent('message', { data }));
            if (engine && m.type === 'done') setTimeout(pass, 1500); else pass();
          });
        }
        override get onmessage() { return this.#heard; }
        override set onmessage(f) { this.#heard = f; }
      } as typeof Worker;
    });
    await page.goto('/');
    await setMathFieldLatex(page, 'x^2=4', 'new-equation-row-1');
    await expectNoFreeze(browser, page, 'the preview and the checked answer', async () => {
      await page.getByTestId('new-equation-page').getByRole('button', { name: 'Solve', exact: true }).click();
      await until(page, () => document.querySelector('[data-testid="new-equation-verified"]') !== null);
      await until(page, complete);
    });
    await expect(answer(page).locator('.ne-out')).toHaveCount(512);
    const chips = answer(page).locator('.ne-fold-chip');
    await expect(chips).toHaveCount(7);
    for (const i of [0, 6]) {
      await expectNoFreeze(browser, page, `Show, polynomial ${i + 1}`, async () => {
        await chips.nth(i).click();
        await until(page, () => ![...document.querySelectorAll('.ne-fold-chip')].some(c => c.textContent === 'Loading'));
      });
    }
    await expect(chips.nth(0)).toHaveText('Hide');
    await expect(chips.nth(6)).toHaveText('Hide');
    expect(await fitsThePage(page)).toBe(true);
    await expectNoFreeze(browser, page, 'Hide', () => chips.nth(0).click());
    await expectNoFreeze(browser, page, 'another style', async () => {
      await answer(page).getByRole('button', { name: 'Decimal', exact: true }).click();
      await until(page, complete);
    });
  });
}
