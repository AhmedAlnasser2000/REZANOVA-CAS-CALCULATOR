// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  CapabilityId,
  GuideHomeEntry,
  GuideRoute,
  GuideRouteMeta,
  GuideSearchResult,
} from '../../types/calculator';
import {
  getActiveGuideArticles,
  getActiveGuideDomains,
  getActiveGuideHomeEntries,
  getGuideArticle,
  getGuideArticlesForDomain,
} from './content';
import { guideSymbolGroups, type GuideSymbolRow } from './symbol-list';
import { searchGuide } from './search';

export type GuideListEntry =
  | {
      id: string;
      hotkey?: string;
      title: string;
      description: string;
      route: GuideRoute;
    }
  | {
      id: string;
      hotkey?: string;
      title: string;
      description: string;
      route: GuideRoute;
      resultKind: GuideSearchResult['kind'];
      /** Where a result stands: its subject, or that it is one, or that it is a symbol. */
      place: string;
    }
  | {
      id: string;
      hotkey?: string;
      title: string;
      description: string;
      route: GuideRoute;
      symbol: GuideSymbolRow;
      group: { id: string; title: string };
    };

export function getGuideRouteMeta(
  route: GuideRoute,
): GuideRouteMeta {
  switch (route.screen) {
    case 'home':
      return {
        title: 'What would you like to do?',
        breadcrumb: ['Guide', 'Home'],
        description: 'Choose a task or follow a mathematical question.',
        focusTarget: 'menu',
      };
    case 'domain': {
      const domain = getActiveGuideDomains().find((item) => item.id === route.domainId);
      return {
        title: domain?.title ?? 'Domain',
        breadcrumb: ['Guide', domain?.title ?? 'Domain'],
        description: domain?.summary ?? 'Browse articles for this domain.',
        focusTarget: 'menu',
      };
    }
    case 'article': {
      const article = getGuideArticle(route.articleId);
      const domain = article ? getActiveGuideDomains().find((item) => item.id === article.domainId) : undefined;
      return {
        title: article?.title ?? 'Article',
        breadcrumb: ['Guide', domain?.title ?? 'Article', article?.title ?? 'Article'],
        description: article?.summary ?? 'Read this guide article.',
        focusTarget: 'article',
      };
    }
    case 'symbolLookup':
      return {
        title: 'Symbols',
        breadcrumb: ['Guide', 'Symbols'],
        description: 'What each symbol means, what to type for it, and where its key is.',
        focusTarget: 'search',
      };
    case 'search':
      return {
        title: 'Search',
        breadcrumb: ['Guide', 'Search'],
        description: 'Articles, symbols and messages of the app.',
        focusTarget: 'search',
      };
  }
}

function homeEntryToRoute(entry: GuideHomeEntry): GuideRoute {
  if (entry.id === 'symbolLookup') {
    return { screen: 'symbolLookup', query: '' };
  }

  return { screen: 'domain', domainId: entry.id };
}

export function getGuideListEntries(
  route: GuideRoute,
  enabledCapabilities: readonly CapabilityId[],
): GuideListEntry[] {
  switch (route.screen) {
    case 'home':
      return getActiveGuideHomeEntries().map((entry) => ({
        id: entry.id,
        hotkey: entry.hotkey,
        title: entry.title,
        description: entry.description,
        route: homeEntryToRoute(entry),
      }));
    case 'domain':
      return getGuideArticlesForDomain(route.domainId)
        .filter((article) => getActiveGuideArticles().some((candidate) => candidate.id === article.id))
        .map((article, index) => ({
          id: article.id,
          hotkey: `${index + 1}`,
          title: article.title,
          description: article.summary,
          route: { screen: 'article', articleId: article.id } as GuideRoute,
        }));
    case 'symbolLookup':
      return guideSymbolGroups(enabledCapabilities, route.query).flatMap(({ id, title, rows }) => rows.map((symbol) => ({
        id: symbol.id,
        title: symbol.keys.join(' '),
        description: symbol.meaning,
        route: symbol.route,
        symbol,
        group: { id, title },
      })));
    case 'search':
      return searchGuide(route.query, enabledCapabilities).map((result) => ({
        id: `${result.kind}-${result.id}`,
        title: result.title,
        description: result.description,
        route: result.route,
        resultKind: result.kind,
        place: result.kind === 'article' ? getActiveGuideDomains().find((domain) => domain.id === result.domainId)?.title ?? 'Article'
          : result.kind === 'domain' ? 'Subject' : 'Symbol',
      }));
    case 'article':
      return [];
  }
}
