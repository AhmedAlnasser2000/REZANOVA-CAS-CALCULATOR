// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test } from '@playwright/test';

test('the shared loader runs the engine in real workers: build choice, answers with previews, memory stop, crash, Stop', async ({ page }) => {
  await page.goto('/index.html');
  await expect(page.locator('#status')).toHaveText('ready');
  const r = await page.evaluate(() => (window as unknown as { engineCheck: () => Promise<Record<string, unknown>> }).engineCheck());
  expect(r.build).toBe('simd');
  // An answer, its preview posted first; a refusal (no unknown chosen: the systems gate) has none.
  expect(r.outcomeKind).toBe('success');
  expect(r.order).toEqual(['preview', 'answer']);
  expect(r.error).toBe('No answer (incomplete).');
  expect(r.refusalPreviews).toBe(0);
  // Every response vector in the ordinary file (PORT2b's 1,040, PORT3's 686, PORT4's 1,195 and PARITY1's 2,764 read as
  // the page reads them; the 66 slow ones run nowhere until their gate):
  // the recorded response by meaning, with the schema-7 validator's approval, and a preview before the answer exactly
  // where the record has one.
  expect(r.responses).toEqual({ count: 5695, differ: [], differing: 0, previews: 3472, outOfOrder: 0 });
  console.log(`${(r.responses as { count: number }).count} responses through fresh workers in ${Math.round(r.responsesMs as number)} ms`);
  expect(r.memory).toBe('memory');
  expect(r.crashKind).toBe('crash');
  expect(String(r.crashBuild)).toMatch(/^rezanova-equation \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/u);
  expect(r.stopped).toBe('stopped');
  expect(r.nextKind).toBe('answer');
  // The spinning worker and the one made ready after it: Stop starts nothing new before the next run.
  expect(r.workersForStop).toBe(2);
  expect(r.afterStopMs as number).toBeLessThan(2000);
});
