// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 (design 5.5), after GUIDE-LINKS1: a reader types a message into the Guide's search and lands on the section
// that explains it. The workspaces draw no links into the Guide (owner, 2026-12-24); the control census
// (e2e/guide7-census.spec.ts) fails when one comes back.

import { expect, test } from '@playwright/test';
import { GUIDE_ARTICLES } from '../src/lib/guide/content';
import { EXPLAINED_MESSAGES } from '../src/lib/guide/coverage';
import { openGuideArticle } from './helpers';

test('every explained message found through the Guide’s search opens its section', async ({ page }) => {
  await page.goto('/');
  for (const [message, path] of EXPLAINED_MESSAGES) {
    const [id, section] = path.split('/');
    await openGuideArticle(page, message, GUIDE_ARTICLES.find(article => article.id === id)!.title);
    await expect(page.locator(`[data-section="${section}"]`), message).toBeInViewport();
  }
});
