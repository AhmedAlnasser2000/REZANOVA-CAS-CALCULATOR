import { useState } from 'react';
import { getSelectedGuideExample } from '../../lib/guide/examples';
import {
  getGuideArticle,
  getGuideModeRef,
} from '../../lib/guide/content';
import {
  clampGuideIndex,
  getGuideListEntries,
  getGuideRouteMeta,
} from '../../lib/guide/navigation';
import type {
  CapabilityId,
  GuideRoute,
} from '../../types/calculator';

type GuideSelectionState = {
  home: number;
  domain: {
    basics: number;
    algebra: number;
    discrete: number;
    calculus: number;
    linearAlgebra: number;
    trigonometry: number;
    statistics: number;
    geometry: number;
  };
  symbolLookup: number;
  modeGuide: number;
  search: number;
  article: Record<string, number>;
};

type UseGuideRuntimeOptions = {
  enabledCapabilities: readonly CapabilityId[];
};

function defaultGuideSelection(): GuideSelectionState {
  return {
    home: 0,
    domain: {
      basics: 0,
      algebra: 0,
      discrete: 0,
      calculus: 0,
      linearAlgebra: 0,
      trigonometry: 0,
      statistics: 0,
      geometry: 0,
    },
    symbolLookup: 0,
    modeGuide: 0,
    search: 0,
    article: {},
  };
}

/** The Guide page's route and per-route selection. */
export function useGuideRuntime({ enabledCapabilities }: UseGuideRuntimeOptions) {
  const [guideRoute, setGuideRoute] = useState<GuideRoute>({ screen: 'home' });
  const [guideSelection, setGuideSelection] =
    useState<GuideSelectionState>(() => defaultGuideSelection());

  const guideRouteMeta = getGuideRouteMeta(guideRoute, enabledCapabilities);
  const guideListEntries = getGuideListEntries(guideRoute, enabledCapabilities);
  const currentGuideSelectionIndex =
    guideRoute.screen === 'home'
      ? guideSelection.home
      : guideRoute.screen === 'domain'
        ? guideSelection.domain[guideRoute.domainId]
        : guideRoute.screen === 'symbolLookup'
          ? guideSelection.symbolLookup
          : guideRoute.screen === 'modeGuide' && !guideRoute.modeId
            ? guideSelection.modeGuide
            : guideRoute.screen === 'search'
              ? guideSelection.search
              : guideRoute.screen === 'article'
                ? (guideSelection.article[guideRoute.articleId] ?? 0)
                : 0;
  const selectedGuideListEntry = guideListEntries.length > 0
    ? guideListEntries[clampGuideIndex(currentGuideSelectionIndex, guideListEntries.length)]
    : undefined;
  const guideArticle =
    guideRoute.screen === 'article'
      ? getGuideArticle(guideRoute.articleId)
      : null;
  const selectedGuideExample =
    guideRoute.screen === 'article'
      ? getSelectedGuideExample(guideArticle ?? undefined, currentGuideSelectionIndex)
      : undefined;
  const guideModeRef =
    guideRoute.screen === 'modeGuide' && guideRoute.modeId
      ? getGuideModeRef(guideRoute.modeId)
      : undefined;
  const guideSearchQuery =
    guideRoute.screen === 'search' || guideRoute.screen === 'symbolLookup'
      ? guideRoute.query
      : '';

  function openGuideRoute(route: GuideRoute) {
    setGuideRoute(route);
  }

  function setCurrentGuideSelectionIndex(index: number) {
    setGuideSelection((currentSelection) => {
      if (guideRoute.screen === 'home') {
        return { ...currentSelection, home: index };
      }

      if (guideRoute.screen === 'domain') {
        return {
          ...currentSelection,
          domain: {
            ...currentSelection.domain,
            [guideRoute.domainId]: index,
          },
        };
      }

      if (guideRoute.screen === 'symbolLookup') {
        return { ...currentSelection, symbolLookup: index };
      }

      if (guideRoute.screen === 'modeGuide' && !guideRoute.modeId) {
        return { ...currentSelection, modeGuide: index };
      }

      if (guideRoute.screen === 'search') {
        return { ...currentSelection, search: index };
      }

      if (guideRoute.screen === 'article') {
        return {
          ...currentSelection,
          article: {
            ...currentSelection.article,
            [guideRoute.articleId]: index,
          },
        };
      }

      return currentSelection;
    });
  }

  function setGuideQuery(query: string) {
    if (guideRoute.screen === 'search') {
      setGuideRoute({ screen: 'search', query });
      return;
    }

    if (guideRoute.screen === 'symbolLookup') {
      setGuideRoute({ screen: 'symbolLookup', query });
    }
  }

  return {
    currentGuideSelectionIndex,
    guideArticle,
    guideListEntries,
    guideModeRef,
    guideRoute,
    guideRouteMeta,
    guideSearchQuery,
    guideSelection,
    openGuideRoute,
    selectedGuideExample,
    selectedGuideListEntry,
    setCurrentGuideSelectionIndex,
    setGuideQuery,
  };
}
