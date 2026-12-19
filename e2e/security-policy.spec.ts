// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import { test, expect, type BrowserContext, type Page } from '@playwright/test';
import { openPageFromTabMenu, openWorkspaceFromMenu, setMathFieldLatex } from './helpers';

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.4): the built app with its real policy
// ENFORCED. The preview server does not read `_headers`, so every response is given the policy line of the built
// `dist/_headers`, the very file the host serves. Any policy report or page error fails the test.
const POLICY = /^\s*Content-Security-Policy:\s*(.+)$/mu.exec(readFileSync(new URL('../dist/_headers', import.meta.url), 'utf8'))?.[1] ?? '';

type Report = { directive: string; blocked: string; sample: string };
type Watched = Window & { __reports?: Report[]; __catchAllAddresses?: string[]; __catchAllHtml?: string[]; __catchAllChanged?: string[]; __pwned?: number };
type KeyboardWindow = Window & { mathVirtualKeyboard: { show(): void; hide(): void; visible: boolean } };

async function enforcePolicy(context: BrowserContext) {
  await context.route('**/*', async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, headers: { ...response.headers(), 'content-security-policy': POLICY } });
  });
  await context.addInitScript(() => {
    const watched = window as Watched;
    watched.__reports = [];
    document.addEventListener('securitypolicyviolation', (event) => {
      watched.__reports!.push({ directive: event.effectiveDirective, blocked: event.blockedURI, sample: event.sample.slice(0, 120) });
    });
    // Our own code must go through its named policies; this records everything the catch-all is asked for.
    watched.__catchAllAddresses = [];
    watched.__catchAllHtml = [];
    watched.__catchAllChanged = [];
    type Rules = { createHTML?: (text: string) => string; createScriptURL?: (text: string) => string };
    const factory = (window as unknown as { trustedTypes?: { createPolicy(name: string, rules: Rules): unknown } }).trustedTypes;
    if (factory) {
      const create = factory.createPolicy.bind(factory);
      factory.createPolicy = (name, rules) => create(name, name !== 'default' ? rules : {
        ...rules,
        createHTML: (text: string) => {
          watched.__catchAllHtml!.push(text);
          const result = rules.createHTML!(text);
          // What the guard had to change: nothing the app or its libraries write themselves.
          if (result !== text) watched.__catchAllChanged!.push(text);
          return result;
        },
        createScriptURL: (text: string) => {
          watched.__catchAllAddresses!.push(text);
          return rules.createScriptURL!(text);
        },
      });
    }
  });
}

const reports = (page: Page) => page.evaluate(() => (window as Watched).__reports ?? []);

test.beforeEach(async ({ context }) => {
  expect(POLICY).toContain("require-trusted-types-for 'script'");
  expect(POLICY).toContain('trusted-types default rezanova-html rezanova-script-url rezanova-inert');
  await enforcePolicy(context);
});

// A request still in flight when a test ends must not fail it.
test.afterEach(async ({ context }) => {
  await context.unrouteAll({ behavior: 'ignoreErrors' });
});

test('every workspace works under the enforced policy, with no report and no page error', async ({ page }) => {
  const pageErrors: string[] = [];
  page.on('pageerror', (error) => pageErrors.push(error.message));

  const response = await page.goto('/');
  expect(response?.headers()['content-security-policy']).toBe(POLICY);
  expect(await page.evaluate(() => 'trustedTypes' in window)).toBe(true);

  // Equation: the binder's worker and the solver's worker both start from trusted addresses.
  const equation = page.getByTestId('new-equation-page');
  await setMathFieldLatex(page, 'x^2=4', 'new-equation-row-1');
  await equation.getByRole('button', { name: 'Solve', exact: true }).click();
  const answer = page.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-outdated', 'false', { timeout: 60_000 });
  await expect(answer).toContainText('Answer');
  // Our own renderer writes the answer through `rezanova-html`: the catch-all never saw that markup. Both sides
  // are compared as the browser writes them back, since it re-spells what it was given.
  const rendered = await page.evaluate(() => {
    const seen = [...(window as Watched).__catchAllHtml!];
    const holder = document.implementation.createHTMLDocument('').createElement('template');
    const throughCatchAll = new Set(seen.map((text) => {
      holder.innerHTML = text;
      return holder.innerHTML;
    }));
    const written = Array.from(document.querySelectorAll('[data-notation-mode="rendered"]'), (element) => element.innerHTML);
    return { onPage: written.length, throughCatchAll: written.filter((markup) => throughCatchAll.has(markup)).length };
  });
  expect(rendered.onPage).toBeGreaterThan(0);
  expect(rendered.throughCatchAll).toBe(0);

  // MathLive's keyboard: its largest write, through the catch-all.
  await page.getByTestId('new-equation-row-1').click();
  await page.evaluate(() => (window as unknown as KeyboardWindow).mathVirtualKeyboard.show());
  const layer = page.locator('.ML__keyboard .MLK__layer.is-visible');
  await expect(layer).toBeVisible();
  await layer.locator('.MLK__row > div').filter({ hasText: /^7/u }).first().click();
  await expect.poll(() => page.getByTestId('new-equation-row-1').evaluate((field) => (field as HTMLElement & { value: string }).value)).toContain('7');
  await page.evaluate(() => (window as unknown as KeyboardWindow).mathVirtualKeyboard.hide());

  // Integration.
  await openWorkspaceFromMenu(page, 'New Integration');
  const integration = page.getByTestId('new-integration-page');
  await setMathFieldLatex(page, '\\int \\frac{1}{x^2+1}\\,dx', 'new-integration-editor');
  await integration.getByRole('button', { name: 'Integrate', exact: true }).click();
  await expect(integration.getByRole('heading', { name: 'Verified antiderivative' })).toBeVisible({ timeout: 30_000 });

  // Graphing, 2D then 3D: the sampling and analysis workers.
  await openPageFromTabMenu(page, 'New Graph');
  await expect(page.getByTestId('graph-page')).toBeVisible();
  const field = page.locator('.graph-expression-rail math-field').last();
  await field.evaluate((element) => {
    const mathField = element as HTMLElement & { setValue: (value: string) => void };
    mathField.focus();
    mathField.setValue('x^2-4');
    mathField.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  });
  await expect(page.getByText('1 visible item')).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId('graph-viewport')).toHaveAttribute('data-scene-pending', 'false', { timeout: 30_000 });
  await page.getByRole('group', { name: 'Graph dimension' }).getByRole('button', { name: '3D' }).click();
  await expect(page.getByTestId('graph-three-viewport')).toBeVisible();

  // Notebook: a typed line, then HTML pasted as a browser or Word would write it.
  await openPageFromTabMenu(page, 'New Notebook');
  await expect(page.getByTestId('notebook-page')).toBeVisible();
  const editor = page.locator('.ProseMirror').first();
  await editor.click();
  await page.keyboard.type('typed line');
  await expect(editor).toContainText('typed line');
  await editor.evaluate((element) => {
    const data = new DataTransfer();
    data.setData('text/html', '<meta charset=utf-8><p>pasted words</p><script>window.__pwned = 1</script>');
    data.setData('text/plain', 'pasted words');
    element.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
  });
  await expect(editor).toContainText('pasted words');
  expect(await page.evaluate(() => (window as Watched).__pwned)).toBeUndefined();

  // The style lock: Notebook lays its pages out and sizes the printed page through stylesheets made by script,
  // and its editor's base rules come from our own stylesheet file. No <style> element is left on the page.
  await expect(page.getByText('Page 1 of 1')).toBeVisible();
  await page.getByRole('button', { name: 'File', exact: true }).click();
  await page.getByRole('dialog', { name: 'Notebook File' }).getByRole('button', { name: /Print \/ Save as PDF/u }).click();
  const printDialog = page.getByRole('dialog', { name: 'Print or save Notebook as PDF' });
  await expect(page.getByTestId('notebook-print-projection')).toBeVisible();
  await expect(page.locator('.notebook-print-page')).toHaveCount(1);
  await printDialog.getByRole('button', { name: 'Close PDF preview' }).click();
  await expect(printDialog).toHaveCount(0);
  expect(await page.evaluate(() => ({
    styleElements: document.querySelectorAll('style').length,
    editorWraps: getComputedStyle(document.querySelector('.ProseMirror')!).whiteSpace,
  }))).toEqual({ styleElements: 0, editorWraps: 'break-spaces' });

  for (const [item, testId] of [
    ['Open Guide Page', 'guide-page'],
    ['Open History Page', 'history-page'],
    ['Open Settings Page', 'settings-page'],
  ] as const) {
    await openPageFromTabMenu(page, item);
    await expect(page.getByTestId(testId)).toBeVisible();
  }

  // The guard changed nothing that the app or its libraries wrote themselves; the only text it had to clean, if
  // the editor wrote it at all, is the hostile paste above.
  const changed = await page.evaluate(() => (window as Watched).__catchAllChanged ?? []);
  expect(changed.filter((text) => !text.includes('window.__pwned'))).toEqual([]);

  expect(await reports(page)).toEqual([]);
  expect(pageErrors).toEqual([]);
  // Every worker above was started by our own code, through `rezanova-script-url`, never through the catch-all.
  expect(await page.evaluate(() => (window as Watched).__catchAllAddresses)).toEqual([]);
});

test("hostile strings are refused at the browser's own API", async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('new-equation-page')).toBeVisible();

  // The probes run from a timer, as page code does. Run directly, they would sit inside the test tool's own
  // evaluation, where the browser lifts the ban on eval.
  const outcome = await page.evaluate(() => new Promise((resolve) => setTimeout(() => {
    const watched = window as Watched;
    const attempt = (run: () => unknown) => {
      try {
        run();
        return 'ran';
      } catch (error) {
        return (error as Error).name;
      }
    };
    const text = '1';
    document.body.insertAdjacentHTML('beforeend', '<img id="probe-image" src="/favicon.svg" onerror="window.__pwned = 1" onload="window.__pwned = 2"><script id="probe-script">window.__pwned = 3</script>');
    const image = document.getElementById('probe-image');
    // The style lock: a <style> element that reaches the page is refused; a stylesheet made by script applies.
    const hostileStyle = document.createElement('style');
    hostileStyle.textContent = '#probe-image { letter-spacing: 5px }';
    document.head.append(hostileStyle);
    const ownSheet = new CSSStyleSheet();
    ownSheet.replaceSync('#probe-image { text-indent: 7px }');
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, ownSheet];
    resolve({
      hostileStyleApplied: image ? getComputedStyle(image).letterSpacing : null,
      ownSheetApplied: image ? getComputedStyle(image).textIndent : null,
      evalText: attempt(() => (0, eval)(text)),
      newFunction: attempt(() => new Function(text)),
      foreignWorker: attempt(() => new Worker('https://evil.test/w.js')),
      // The page's own scheme and an allowed path: only the host is wrong.
      foreignHostWorker: attempt(() => new Worker(`${location.protocol}//evil.test/assets/w.js`)),
      sourcePathWorker: attempt(() => new Worker('/src/x.js')),
      dataWorker: attempt(() => new Worker('data:text/javascript,1')),
      otherPolicy: attempt(() => (window as unknown as { trustedTypes: { createPolicy(name: string, rules: object): unknown } }).trustedTypes.createPolicy('other', {})),
      // Prototype pollution: nothing may be planted on the object every object inherits from...
      // (Strict code, as the app's modules are: there a refused assignment throws instead of being ignored.)
      pollution: attempt(() => { 'use strict'; (Object.prototype as Record<string, unknown>).isAdmin = true; }),
      pollutedObject: ({} as Record<string, unknown>).isAdmin,
      replaceMethod: attempt(() => { 'use strict'; Object.prototype.toString = () => 'hostile'; }),
      // ...while an object may still override an inherited method for itself, as Compute Engine's numbers do.
      ownOverride: attempt(() => {
        'use strict';
        const own: { toString?: () => string } = {};
        own.toString = () => 'mine';
        if (String(own) !== 'mine') throw new Error('the override was not kept');
      }),
      imageKept: image !== null,
      imageHandlers: image ? [image.getAttribute('onerror'), image.getAttribute('onload')] : null,
      scriptWritten: document.getElementById('probe-script') !== null,
      pwned: watched.__pwned,
    });
  }, 0)));

  expect(outcome).toEqual({
    hostileStyleApplied: 'normal',
    ownSheetApplied: '7px',
    evalText: 'EvalError',
    newFunction: 'EvalError',
    foreignWorker: 'TypeError',
    foreignHostWorker: 'TypeError',
    sourcePathWorker: 'TypeError',
    dataWorker: 'TypeError',
    otherPolicy: 'TypeError',
    pollution: 'TypeError',
    pollutedObject: undefined,
    replaceMethod: 'TypeError',
    ownOverride: 'ran',
    imageKept: true,
    imageHandlers: [null, null],
    scriptWritten: false,
    pwned: undefined,
  });
});

test("the catch-all's guard is cheap on MathLive's largest write", async ({ page }, testInfo) => {
  await page.goto('/');
  await page.getByTestId('new-equation-row-1').click();
  await page.evaluate(() => (window as unknown as KeyboardWindow).mathVirtualKeyboard.show());
  await expect(page.locator('.ML__keyboard .MLK__layer.is-visible')).toBeVisible();

  const measured = await page.evaluate(() => {
    const markup = document.querySelector('.ML__keyboard')!.outerHTML;
    const policy = (window as unknown as { trustedTypes: { defaultPolicy: { createHTML(text: string): unknown } } }).trustedTypes.defaultPolicy;
    const started = performance.now();
    for (let run = 0; run < 200; run += 1) policy.createHTML(markup);
    return { bytes: markup.length, milliseconds: performance.now() - started };
  });

  testInfo.annotations.push({ type: 'guard cost', description: `200 runs on ${measured.bytes} characters: ${measured.milliseconds.toFixed(0)} ms` });
  console.log(`guard cost: 200 runs on ${measured.bytes} characters took ${measured.milliseconds.toFixed(0)} ms`);
  expect(measured.bytes).toBeGreaterThan(10_000);
  expect(measured.milliseconds).toBeLessThan(400);
});
