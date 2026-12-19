// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  GuideArticle,
  GuideHomeEntry,
} from '../../../types/calculator';
import { GUIDE_DOMAINS, getActiveGuideDomains } from '../domains';

import { equationArticles } from './article-new-equation';
import { inputArticle } from './input-rules';
import { appArticles } from './app';
import { graphArticles } from './graphs';
import { integrationArticles } from './integrals';
import { notebookArticles } from './notebook';
import { settingsArticles } from './settings';

export const GUIDE_ARTICLES: GuideArticle[] = [
  ...appArticles, ...notebookArticles, ...settingsArticles, inputArticle, ...equationArticles, ...graphArticles,
  ...integrationArticles,
];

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

export function getGuideHomeEntries(): GuideHomeEntry[] {
  const activeDomains = getActiveGuideDomains();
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

export function getActiveGuideArticles() {
  const activeDomainIds = new Set(
    getActiveGuideDomains().map((domain) => domain.id),
  );

  return GUIDE_ARTICLES.filter((article) => activeDomainIds.has(article.domainId));
}

export function getDomainTitle(domainId: GuideArticle['domainId']) {
  return GUIDE_DOMAINS.find((domain) => domain.id === domainId)?.title ?? domainId;
}

export function guideArticleIsActive(article: GuideArticle) {
  return getActiveGuideArticles().includes(article);
}
