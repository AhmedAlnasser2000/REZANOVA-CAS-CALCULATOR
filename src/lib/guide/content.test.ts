// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities';
import {
  GUIDE_ARTICLES,
  getActiveGuideArticles,
  getActiveGuideDomains,
  getActiveGuideHomeEntries,
  getGuideArticle,
  getGuideArticlesForDomain,
} from './content';
import { searchGuide } from './search';

describe('guide content', () => {
  // OLD-CODE-REMOVAL (2026-12-04) removed the articles of the workspaces that are gone and the Mode Guide.
  it('keeps only New Equation\'s article, in the Algebra domain', () => {
    expect(GUIDE_ARTICLES.map((article) => article.id)).toEqual(['algebra-new-equation']);
    expect(getActiveGuideDomains(ACTIVE_CAPABILITIES).map((domain) => domain.id)).toEqual(['algebra']);
    expect(getGuideArticlesForDomain('algebra').map((article) => article.id)).toEqual(['algebra-new-equation']);
    for (const removed of ['basics-keyboard', 'calculus-derivatives', 'trig-special-angles', 'linear-algebra-matrix-vector']) {
      expect(getGuideArticle(removed)).toBeUndefined();
    }
  });

  it('exposes the active domains and Symbol Lookup on Guide home', () => {
    expect(getActiveGuideHomeEntries(ACTIVE_CAPABILITIES).map((entry) => entry.id)).toEqual(['algebra', 'symbolLookup']);
  });

  it('keeps New Equation\'s article teaching-first, with no workspace launches', () => {
    const article = getGuideArticle('algebra-new-equation');

    expect(article?.whatItIs.length).toBeGreaterThan(0);
    expect(article?.whatItMeans?.length).toBeGreaterThan(0);
    expect(article?.howToUse.length).toBeGreaterThan(0);
    expect(article?.whereToFindIt).toContain('Menu (Ctrl+K) → New Equation tab');
    expect(article?.examples).toEqual([]);
    expect(JSON.stringify(GUIDE_ARTICLES)).not.toMatch(/launcher|EXE|F1/u);
  });

  it('keeps every article reachable from its domain, its related links live and its title searchable', () => {
    const activeIds = new Set(getActiveGuideArticles(ACTIVE_CAPABILITIES).map((article) => article.id));
    for (const domain of getActiveGuideDomains(ACTIVE_CAPABILITIES)) {
      for (const articleId of domain.articleIds) {
        expect(getGuideArticle(articleId), articleId).toBeDefined();
      }
    }
    for (const article of getActiveGuideArticles(ACTIVE_CAPABILITIES)) {
      for (const articleId of article.relatedArticleIds ?? []) {
        expect(activeIds.has(articleId), `${article.id} links to ${articleId}`).toBe(true);
      }
      expect(searchGuide(article.title, ACTIVE_CAPABILITIES).some((result) => result.id === article.id)).toBe(true);
    }
  });
});
