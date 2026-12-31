// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect } from '@playwright/test';

// A frozen page draws nothing, so a worker draws the notice (src/lib/freeze-watch). What the user sees is read from
// the browser's own pictures of the page (a screencast): asking the frozen page itself would wait for it.
test('a page frozen for eight seconds says so while it is frozen, and the notice goes when it answers again', async ({ page }, testInfo) => {
  await page.goto('/');
  await expect(page.getByTestId('new-equation-row-1')).toBeVisible();
  const notice = page.locator('canvas.app-freeze-notice');
  await expect(notice).toBeAttached();
  await expect(notice).toHaveCSS('pointer-events', 'none');
  const box = (await notice.boundingBox())!;

  const cdp = await page.context().newCDPSession(page);
  const pictures: { at: number; data: string }[] = [];
  const start = Date.now();
  cdp.on('Page.screencastFrame', ({ data, sessionId }) => {
    pictures.push({ at: Date.now() - start, data });
    void cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => undefined);
  });
  await cdp.send('Page.startScreencast', { format: 'png', everyNthFrame: 1 });
  // Chromium shows a worker's drawing without the page's help only once the page has taken in the first one.
  await page.waitForTimeout(1_500);
  const frozenAt = Date.now() - start;
  const FROZEN_MS = 11_000;
  await page.evaluate((ms) => { const until = Date.now() + ms; while (Date.now() < until); }, FROZEN_MS);
  await page.waitForTimeout(1_500);
  await cdp.send('Page.stopScreencast');

  /** The colour just inside the notice's top edge, where nothing is written. */
  const colorOf = (data: string) => page.evaluate(async ([png, x, y]) => {
    const picture = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
    const canvas = new OffscreenCanvas(picture.width, picture.height); const pen = canvas.getContext('2d')!;
    pen.drawImage(picture, 0, 0);
    return [...pen.getImageData(x as number, y as number, 1, 1).data].slice(0, 3).join();
  }, [data, box.x + box.width / 2, box.y + 8] as const);

  const during = pictures.filter(({ at }) => at > frozenAt + 6_000 && at < frozenAt + FROZEN_MS - 200);
  expect(during.length, `pictures at ${pictures.map(({ at }) => at).join(', ')}`).toBeGreaterThan(0);
  await testInfo.attach('frozen', { body: Buffer.from(during.at(-1)!.data, 'base64'), contentType: 'image/png' });
  const before = await colorOf(pictures.find(({ at }) => at < frozenAt)!.data);
  expect(await colorOf(during.at(-1)!.data)).not.toBe(before);
  expect(await colorOf(pictures.at(-1)!.data)).toBe(before);
});
