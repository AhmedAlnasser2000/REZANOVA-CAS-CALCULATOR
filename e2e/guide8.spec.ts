// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE8: the Guide's graph pictures and its live parabola.
// The pictures are made ahead of time from what Graphing draws: each example is opened in a Graph tab (standard
// rendering, so implicit curves and regions are drawn as SVG), and its drawing is read back as picture data. With
// GUIDE8_PICTURES_WRITE=1 the data is written to src/lib/guide/pictures; otherwise it must equal what is stored.

import { readFileSync, writeFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { GUIDE_ARTICLES } from '../src/lib/guide/content';
import { GUIDE_PICTURE_IDS } from '../src/lib/guide/pictures';
import { extractGuidePicture } from './guide8/picture-extract';
import { launchGuideExample, openGuideArticle, openPageFromTabMenu } from './helpers';

const pictureFile = (id: string) => `src/lib/guide/pictures/${id}.picture.json`;

async function standardRendering(page: Page) {
  await openPageFromTabMenu(page, 'Open Settings Page');
  await page.getByTestId('settings-category-graphing').click();
  await page.getByRole('group', { name: 'GPU rendering' }).getByRole('button', { name: 'Off', exact: true }).click();
}

/** The drawing once two reads a moment apart agree (the last refinement has landed). */
async function settledPicture(page: Page, id: string) {
  const graph = page.getByTestId('graph-page').filter({ visible: true });
  await expect(graph.locator('.graph-status')).toContainText('Ready', { timeout: 60_000 });
  let previous = '';
  for (let attempt = 0; attempt < 20; attempt += 1) {
    const current = JSON.stringify(await extractGuidePicture(page, id));
    if (current === previous) return JSON.parse(current) as unknown;
    previous = current;
    await page.waitForTimeout(500);
  }
  throw new Error(`the drawing of ${id} did not settle`);
}

test('each picture is what Graphing draws', async ({ page }) => {
  test.setTimeout(300_000);
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await standardRendering(page);
  for (const id of GUIDE_PICTURE_IDS) {
    const article = GUIDE_ARTICLES.find((candidate) => candidate.examples.some((example) => example.id === id))!;
    const example = article.examples.find((candidate) => candidate.id === id)!;
    await openGuideArticle(page, example.title, article.title);
    await launchGuideExample(page, id);
    const picture = await settledPicture(page, id);
    if (process.env.GUIDE8_PICTURES_WRITE) writeFileSync(pictureFile(id), `${JSON.stringify(picture)}\n`);
    else expect(picture, `${id}: Graphing now draws something else; regenerate with GUIDE8_PICTURES_WRITE=1`)
      .toEqual(JSON.parse(readFileSync(pictureFile(id), 'utf8')));
  }
});
