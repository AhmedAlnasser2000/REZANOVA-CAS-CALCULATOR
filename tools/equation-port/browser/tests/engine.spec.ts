import { expect, test } from '@playwright/test';

test('the shared loader runs the engine in real workers: build choice, answer, memory stop, crash, Stop', async ({ page }) => {
  await page.goto('/index.html');
  await expect(page.locator('#status')).toHaveText('ready');
  const r = await page.evaluate(() => (window as unknown as { engineCheck: () => Promise<Record<string, unknown>> }).engineCheck());
  expect(r.build).toBe('simd');
  expect(r.error).toBe('Not solved by the Rust engine yet.');
  expect(r.memory).toBe('memory');
  expect(r.crashKind).toBe('crash');
  expect(String(r.crashBuild)).toMatch(/^rezanova-equation \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/u);
  expect(r.stopped).toBe('stopped');
  expect(r.nextKind).toBe('answer');
  // The spinning worker and the one made ready after it: Stop starts nothing new before the next run.
  expect(r.workersForStop).toBe(2);
  expect(r.afterStopMs as number).toBeLessThan(2000);
});
