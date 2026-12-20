// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync, writeFileSync } from 'node:fs';
import { test, expect, type Page } from '@playwright/test';
import { openPageFromTabMenu, openWorkspaceFromMenu, setMathFieldLatex } from './helpers';

// OFFLINE1 (docs/architecture/app-shell/offline1-spec.md): the built app works without a network after one visit, and
// a new version waits for the Reload button. Service workers are blocked for every other spec (playwright.config.ts).
test.use({ serviceWorkers: 'allow' });

const SW_PATH = new URL('../dist/sw.js', import.meta.url);
/** The policy line of the built `_headers`, the file the host serves (the preview server does not read it). */
const POLICY = /^\s*Content-Security-Policy:\s*(.+)$/mu.exec(readFileSync(new URL('../dist/_headers', import.meta.url), 'utf8'))?.[1] ?? '';

/** The first visit: the worker installs every file of this version, then takes the page. */
async function visitOnce(page: Page) {
  await page.goto('/');
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null, null, { timeout: 60_000 });
}

test('the browser title describes the calculator and the workspace replaces the initial heading', async ({ page }) => {
  await page.goto('/');
  await expect(page).toHaveTitle('REZANOVA CAS – Symbolic Calculator, Algebra & Graphing');
  await expect(page.locator('h1')).toHaveText(['Equation']);
  await expect(page.getByRole('heading', { level: 1, name: 'Equation' })).toBeVisible();
});

test('the desktop host keeps the short title after startup', async ({ page }) => {
  await page.addInitScript(() => { Object.defineProperty(window, '__TAURI_INTERNALS__', { value: {} }); });
  await page.goto('/');
  await expect(page).toHaveTitle('REZANOVA CAS');
});

test('the initial calculator document identifies the project without JavaScript', async ({ browser, baseURL }) => {
  const page = await browser.newPage({ javaScriptEnabled: false, baseURL });
  try {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'REZANOVA CAS' })).toBeVisible();
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', 'https://rezanova-cas.com/');
    const software = JSON.parse(await page.locator('script[type="application/ld+json"]').innerText());
    expect(software['@id']).toBe('https://rezanova-cas.com/#software');
    expect(software.name).toBe('REZANOVA CAS');
    await expect(page.locator('meta[name="description"]')).toHaveAttribute('content', software.description);
    await expect(page.getByRole('link', { name: /workspace limits/ })).toHaveAttribute('href', software.sameAs[0] + '#readme');
  } finally {
    await page.close();
  }
});

test('crawler documents reach the network even under an installed worker', async ({ page }) => {
  await visitOnce(page);
  const origin = new URL(page.url()).origin;
  for (const [path, marker] of [
    ['/robots.txt', 'Sitemap: https://rezanova-cas.com/sitemap.xml'],
    ['/sitemap.xml', '<loc>https://rezanova-cas.com/</loc>'],
    ['/llms.txt', '# REZANOVA CAS'],
  ]) {
    const response = await page.goto(origin + path);
    expect(response?.status()).toBe(200);
    expect(response?.fromServiceWorker()).toBe(false);
    expect(await response?.text()).toContain(marker);
    await page.goto('/');
    await expect(page.getByTestId('new-equation-page')).toBeVisible();
  }
});

test('after one visit the app solves, integrates, plots and opens every workspace offline', async ({ page, context }, testInfo) => {
  await visitOnce(page);
  await context.setOffline(true);
  await page.reload();

  // Equation: the input binder and the solver both run from the cache.
  const equation = page.getByTestId('new-equation-page');
  await setMathFieldLatex(page, 'x^2=4', 'new-equation-row-1');
  await equation.getByRole('button', { name: 'Solve', exact: true }).click();
  const answer = page.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-outdated', 'false', { timeout: 60_000 });
  await expect(answer).toContainText('Answer');
  await page.screenshot({ path: testInfo.outputPath('offline-equation.png'), fullPage: true });

  // Integration: its engine's WebAssembly comes from the cache too.
  await openWorkspaceFromMenu(page, 'New Integration');
  const integration = page.getByTestId('new-integration-page');
  await setMathFieldLatex(page, '\\int \\frac{1}{x^2+1}\\,dx', 'new-integration-editor');
  await integration.getByRole('button', { name: 'Integrate', exact: true }).click();
  await expect(integration.getByRole('heading', { name: 'Verified antiderivative' })).toBeVisible({ timeout: 30_000 });

  // Graphing: a curve is sampled and drawn.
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

  // The pages: Guide, Notebook, History and Settings, whose Offline section says this version is saved.
  for (const [item, testId] of [
    ['Open Guide Page', 'guide-page'],
    ['New Notebook', 'notebook-page'],
    ['Open History Page', 'history-page'],
    ['Open Settings Page', 'settings-page'],
  ] as const) {
    await openPageFromTabMenu(page, item);
    await expect(page.getByTestId(testId)).toBeVisible();
  }
  await expect(page.getByTestId('offline-status-ready')).toContainText('Ready offline');
  await page.getByTestId('offline-status-ready').scrollIntoViewIfNeeded();
  await page.screenshot({ path: testInfo.outputPath('offline-settings.png') });
});

test('a page opened offline keeps the security policy it was saved with, in force (TRUSTED-TYPES1 §4.4)', async ({ page, context }) => {
  expect(POLICY).toContain("require-trusted-types-for 'script'");
  await visitOnce(page);

  // The host sends the policy with the page and the worker saves the response whole. The preview server sends no
  // policy, so the saved page is given it here, as it would have arrived.
  const saved = await page.evaluate(async (policy) => {
    const name = (await caches.keys()).find((candidate) => candidate.startsWith('rezanova-') && candidate !== 'rezanova-meta');
    const cache = name ? await caches.open(name) : null;
    const stored = await cache?.match('/');
    if (!cache || !stored) return false;
    const headers = new Headers(stored.headers);
    headers.set('Content-Security-Policy', policy);
    await cache.put('/', new Response(await stored.blob(), { status: stored.status, statusText: stored.statusText, headers }));
    return true;
  }, POLICY);
  expect(saved).toBe(true);

  await context.setOffline(true);
  const response = await page.reload();
  expect(response?.fromServiceWorker()).toBe(true);
  expect(response?.headers()['content-security-policy']).toBe(POLICY);

  // In force, not only listed: text may not become code (from a timer, as page code runs; the test tool's own
  // evaluation is exempt), and a worker starts from its saved file through its named policy.
  const evalOutcome = await page.evaluate(() => new Promise<string>((resolve) => setTimeout(() => {
    try {
      (0, eval)('1');
      resolve('ran');
    } catch (error) {
      resolve((error as Error).name);
    }
  }, 0)));
  expect(evalOutcome).toBe('EvalError');
  await setMathFieldLatex(page, 'x^2=4', 'new-equation-row-1');
  await page.getByTestId('new-equation-page').getByRole('button', { name: 'Solve', exact: true }).click();
  const answer = page.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-outdated', 'false', { timeout: 60_000 });
  await expect(answer).toContainText('Answer');
});

test('a new version waits for Reload, and Reload starts it', async ({ page }, testInfo) => {
  const original = readFileSync(SW_PATH, 'utf8');
  const current = /const VERSION = "([0-9a-f]+)";/.exec(original)?.[1];
  expect(current).toBeTruthy();
  try {
    await visitOnce(page);
    await page.evaluate(() => { (window as unknown as { offlineMarker: number }).offlineMarker = 1; });

    // A new build of the worker is published; the open page asks for it.
    writeFileSync(SW_PATH, original.replace(`const VERSION = "${current}";`, 'const VERSION = "e2e0000000000001";'));
    await page.evaluate(() => navigator.serviceWorker.getRegistration().then((registration) => registration?.update()));
    const notice = page.getByTestId('offline-update-notice');
    await expect(notice).toContainText('A new version of REZANOVA is ready.', { timeout: 60_000 });
    await page.screenshot({ path: testInfo.outputPath('update-notice.png') });

    // Nothing reloads by itself.
    await page.waitForTimeout(2_000);
    expect(await page.evaluate(() => (window as unknown as { offlineMarker?: number }).offlineMarker)).toBe(1);

    // Reload hands over to the new version, then reloads this page once.
    await Promise.all([page.waitForEvent('load'), notice.getByRole('button', { name: 'Reload' }).click()]);
    expect(await page.evaluate(() => (window as unknown as { offlineMarker?: number }).offlineMarker)).toBeUndefined();
    await expect(page.getByTestId('offline-update-notice')).toHaveCount(0);
    const version = await page.evaluate(() => new Promise<string | null>((resolve) => {
      const controller = navigator.serviceWorker.controller;
      if (!controller) { resolve(null); return; }
      const channel = new MessageChannel();
      channel.port1.onmessage = (event) => resolve((event.data as { version?: string }).version ?? null);
      controller.postMessage({ type: 'rezanova:version' }, [channel.port2]);
    }));
    expect(version).toBe('e2e0000000000001');
  } finally {
    writeFileSync(SW_PATH, original);
  }
});

test('a file whose bytes are not this version\'s stops the install, and nothing is cached (spec §12)', async ({ page }) => {
  const manifestPath = new URL('../dist/manifest.webmanifest', import.meta.url);
  const original = readFileSync(manifestPath, 'utf8');
  const version = /const VERSION = "([0-9a-f]+)";/.exec(readFileSync(SW_PATH, 'utf8'))?.[1];
  expect(version).toBeTruthy();
  const state = () => page.evaluate(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    return {
      controlled: navigator.serviceWorker.controller !== null,
      active: Boolean(registration?.active),
      caches: (await caches.keys()).filter((name) => name.startsWith('rezanova-') && name !== 'rezanova-meta'),
    };
  });
  try {
    // One served file differs by a single space from the build the worker was made for.
    writeFileSync(manifestPath, `${original} `);
    await page.goto('/');
    await page.waitForTimeout(8_000);
    expect(await state()).toEqual({ controlled: false, active: false, caches: [] });
  } finally {
    writeFileSync(manifestPath, original);
  }

  // With the right bytes back, the same worker installs.
  await page.evaluate(() => navigator.serviceWorker.getRegistrations().then((all) => Promise.all(all.map((r) => r.unregister()))));
  await visitOnce(page);
  expect(await state()).toEqual({ controlled: true, active: true, caches: [`rezanova-${version}`] });
});

