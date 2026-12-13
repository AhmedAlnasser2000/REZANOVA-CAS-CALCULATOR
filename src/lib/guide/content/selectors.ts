// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  CapabilityId,
  GuideArticle,
  GuideHomeEntry,
} from '../../../types/calculator';
import { GUIDE_DOMAIN_CAPABILITY, GUIDE_DOMAINS, getActiveGuideDomains } from '../domains';

import { defineGuideArticle } from './builders';
import { NEW_EQUATION_ARTICLE } from './article-new-equation';

// Guide keeps New Equation's article. OLD-CODE-REMOVAL (2026-12-04) removed the articles of the workspaces that are
// gone (Basics, Algebra, Discrete, Calculus, Linear Algebra, Trigonometry, Statistics, Geometry) and the Mode Guide.
export const GUIDE_ARTICLES: GuideArticle[] = [NEW_EQUATION_ARTICLE].map(defineGuideArticle);

export function getGuideArticle(articleId: string) {
  return GUIDE_ARTICLES.find((article) => article.id === articleId);
}

export function getGuideArticlesForDomain(domainId: GuideArticle['domainId']) {
  const domainArticleIds = GUIDE_DOMAINS.find((domain) => domain.id === domainId)?.articleIds;
  if (domainArticleIds?.length) {
    return domainArticleIds
      .map((articleId) => getGuideArticle(articleId))
      .filter((article): article is GuideArticle => Boolean(article));
  }

  return GUIDE_ARTICLES.filter((article) => article.domainId === domainId);
}

export function getGuideHomeEntries(enabledCapabilities: readonly CapabilityId[]): GuideHomeEntry[] {
  const activeDomains = getActiveGuideDomains(enabledCapabilities);
  const domainEntries = activeDomains.map((domain, index) => ({
    id: domain.id,
    hotkey: `${index + 1}`,
    title: domain.title,
    description: domain.summary,
  }));

  return [
    ...domainEntries,
    {
      id: 'symbolLookup',
      hotkey: `${domainEntries.length + 1}`,
      title: 'Symbol Lookup',
      description: 'Search active symbols, operators, and keyboard pages.',
    },
  ];
}

export const getActiveGuideHomeEntries = getGuideHomeEntries;
export { getActiveGuideDomains };

export function getActiveGuideArticles(enabledCapabilities: readonly CapabilityId[]) {
  const activeDomainIds = new Set(
    getActiveGuideDomains(enabledCapabilities).map((domain) => domain.id),
  );

  return GUIDE_ARTICLES.filter((article) => activeDomainIds.has(article.domainId));
}

export function getDomainTitle(domainId: GuideArticle['domainId']) {
  return GUIDE_DOMAINS.find((domain) => domain.id === domainId)?.title ?? domainId;
}

export function guideArticleIsActive(article: GuideArticle, enabledCapabilities: readonly CapabilityId[]) {
  return enabledCapabilities.includes(GUIDE_DOMAIN_CAPABILITY[article.domainId]);
}
