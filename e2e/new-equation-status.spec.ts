// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Page } from '@playwright/test';
import { setMathFieldLatex } from './helpers';

// EQUATION-CHECK1 (docs/architecture/equation/check1-spec.md §3): each status of an answer on the real page. "Verified
// exactly" and "Tested, not proven" are the real engine's. No problem we know ends in "Verification failed" or "Not
// checked", so for those two only the delivery changes: the engine worker's last message is replaced by the response the
// engine writes when its check refuses an answer (crates/rezanova-equation/src/service/service.rs, `with_check`).
type Verdict = { status: 'failed' | 'not-checked'; reason: string; at?: string };
const answer = (page: Page) => page.getByTestId('new-equation-answer');

async function deliver(page: Page) {
  await page.addInitScript(() => {
    const w = window as unknown as { equationVerdict?: Verdict };
    const Native = window.Worker;
    window.Worker = class extends Native {
      private callback: Worker['onmessage'] = null;
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        const engine = String(url).includes('engine.worker');
        super.addEventListener('message', event => {
          let data: unknown = event.data;
          if (engine && w.equationVerdict && event.data.type === 'done' && event.data.outcome?.kind === 'answer') {
            const real = JSON.parse(event.data.outcome.text), check = w.equationVerdict;
            const code = check.status === 'failed' ? 'verification-failed' : 'not-checked';
            data = { type: 'done', outcome: { kind: 'answer', status: 0, text: JSON.stringify({ ...real, presentations: undefined, check,
              document: { version: 7, outcomeKind: 'error', title: 'Equation could not be solved', error: `${code}: ${check.reason}`, warnings: [] } }) } };
          }
          this.callback?.call(this, data === event.data ? event : new MessageEvent('message', { data }));
        });
      }
      override get onmessage() { return this.callback; }
      override set onmessage(value: Worker['onmessage']) { this.callback = value; }
    };
  });
}

async function solve(page: Page, latex: string, verdict?: Verdict) {
  await page.evaluate(v => { (window as unknown as { equationVerdict?: Verdict }).equationVerdict = v; }, verdict);
  await setMathFieldLatex(page, latex, 'new-equation-row-1');
  const workspace = page.getByTestId('new-equation-page');
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  await expect(answer(page)).toHaveAttribute('data-outdated', 'false', { timeout: 60000 });
  await expect(workspace.getByRole('button', { name: 'Stop', exact: true })).toBeDisabled({ timeout: 60000 });
}

for (const [name, viewport] of [['desktop', { width: 1280, height: 800 }], ['narrow', { width: 390, height: 844 }]] as const) {
  test(`New Equation: the four statuses of an answer (${name})`, async ({ page }, testInfo) => {
    const picture = (status: string) => answer(page).screenshot({ path: testInfo.outputPath(`${status}-${name}.png`) });
    await page.setViewportSize(viewport);
    await deliver(page);
    await page.goto('/');
    const line = answer(page).getByTestId('new-equation-verified');

    await solve(page, 'x^2=4');
    await expect(line.locator('summary')).toHaveText('✓ Verified exactly');
    await line.locator('summary').click();
    await expect(line).toContainText('the engine proved there are no others');
    await expect(answer(page)).toHaveAttribute('data-checked', 'yes');
    await picture('verified');

    // Its root is certain; that there is no other has no proof.
    await solve(page, '\\sin x+\\ln x+2^x=0');
    await expect(line.locator('summary')).toHaveText('Tested, not proven');
    if (!(await line.getAttribute('open').then(v => v !== null))) await line.locator('summary').click();
    await expect(line).toContainText('The engine has no proof that there are no other solutions.');
    await expect(answer(page)).toHaveAttribute('data-checked', 'tested');
    await picture('tested');

    // The answer stays on the page in both of the next two, with the reason beside it and no "Verified" line.
    await solve(page, 'x^2=9', { status: 'failed', reason: 'a solution does not satisfy the rows', at: 'x = 3' });
    await expect(answer(page).getByRole('alert')).toContainText('Verification failed — At x = 3: a solution does not satisfy the rows.');
    await expect(answer(page)).toHaveAttribute('data-checked', 'failed');
    await expect(line).toHaveCount(0);
    await picture('failed');

    await solve(page, 'x^2=16', { status: 'not-checked', reason: 'there is no check for this kind of answer' });
    await expect(answer(page).getByTestId('new-equation-unchecked')).toHaveText('Not checked');
    await expect(answer(page)).toContainText('Not checked. There is no check for this kind of answer.');
    await expect(answer(page).getByRole('alert')).toHaveCount(0);
    await expect(line).toHaveCount(0);
    await picture('not-checked');
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}

// The equation that began this gate: nine letters beside the unknown. Its check used to run out of memory.
test('New Equation: the diode equation is verified in the browser', async ({ page }, testInfo) => {
  await page.goto('/');
  const workspace = page.getByTestId('new-equation-page');
  await setMathFieldLatex(page, 'I=J\\left(e^{\\frac{qV}{kT}}-1\\right)+g(cv+b^2)', 'new-equation-row-1');
  // Solve for V: the page offers I first.
  await workspace.getByRole('button', { name: 'Solve for V', exact: true }).click();
  await workspace.getByRole('button', { name: 'Stop solving for I' }).click();
  await expect(workspace.getByRole('group', { name: 'Solve for' })).toHaveText(/^Solve forV/i);
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  const line = answer(page).getByTestId('new-equation-verified');
  await expect(line.locator('summary')).toHaveText('✓ Verified exactly', { timeout: 60000 });
  await line.locator('summary').click();
  await expect(line).toContainText('Each case was proved for all of its parameter values');
  await page.screenshot({ path: testInfo.outputPath('diode.png'), fullPage: true });
});
