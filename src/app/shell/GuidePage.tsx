// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useLayoutEffect, useRef } from 'react';
import {
  BookOpen,
  Keyboard,
  Search,
} from 'lucide-react';
import { GuideWorkspace, type GuideWorkspaceProps } from '../workspaces/GuideWorkspace';

type GuidePageProps = {
  guide: GuideWorkspaceProps;
};

type GuideNavRoute = 'home' | 'search' | 'symbols';

type GuideNavItem = {
  id: GuideNavRoute;
  icon: typeof BookOpen;
  label: string;
  route: (guide: GuideWorkspaceProps) => Parameters<GuideWorkspaceProps['onOpenGuideRoute']>[0];
};

const GUIDE_NAV_ITEMS: GuideNavItem[] = [
  {
    id: 'home',
    icon: BookOpen,
    label: 'Home',
    route: () => ({ screen: 'home' }),
  },
  {
    id: 'search',
    icon: Search,
    label: 'Search',
    route: (guide) => ({
      screen: 'search',
      query: guide.route.screen === 'search' ? guide.route.query : '',
    }),
  },
  {
    id: 'symbols',
    icon: Keyboard,
    label: 'Symbols',
    route: () => ({ screen: 'symbolLookup', query: '' }),
  },
];

function activeGuideNavRoute(route: GuideWorkspaceProps['route']): GuideNavRoute {
  if (route.screen === 'search') {
    return 'search';
  }
  if (route.screen === 'symbolLookup') {
    return 'symbols';
  }
  return 'home';
}

function routeLabel(guide: GuideWorkspaceProps) {
  const { article, route, routeMeta, selectedGuideListEntry } = guide;

  if (route.screen === 'article') {
    return article?.title ?? routeMeta?.title ?? 'Article';
  }
  return selectedGuideListEntry?.title ?? routeMeta?.title ?? 'Guide';
}

function routeDescription(guide: GuideWorkspaceProps) {
  const { article, route, routeMeta, selectedGuideListEntry } = guide;

  if (route.screen === 'article') {
    return article?.summary ?? routeMeta?.description ?? 'Reference article';
  }
  return selectedGuideListEntry?.description ?? routeMeta?.description ?? 'Browse active topics';
}

export function GuidePage({ guide }: GuidePageProps) {
  const main = useRef<HTMLElement>(null);
  const { visit, scroll, expanded, record } = guide.reader ?? {};
  const capturePosition = useCallback((node: HTMLElement) => {
    const top = node.scrollTop;
    const delta = (el: HTMLElement) => el.getBoundingClientRect().top - node.getBoundingClientRect().top;
    const current = Array.from(node.querySelectorAll<HTMLElement>('[data-section]')).reverse().find(el => delta(el) <= 1);
    record?.(top, guide.article ? {
      expanded: Array.from(node.querySelectorAll('details[open]')).flatMap(el =>
        el.closest<HTMLElement>('[data-section]')?.dataset.section ?? []),
      articleId: guide.article.id, section: current?.dataset.section, offset: current ? Math.max(0, -delta(current)) : top,
    } : undefined);
  }, [record, guide.article]);
  useLayoutEffect(() => {
    const node = main.current;
    if (!node || !visit) return;
    const route = visit.route;
    const anchor = route.screen === 'article' ? route.section : undefined;
    const part = anchor && Array.from(node.querySelectorAll<HTMLElement>('[data-section]')).find(el => el.dataset.section === anchor);
    for (const disclosure of node.querySelectorAll('details')) {
      const id = disclosure.closest<HTMLElement>('[data-section]')?.dataset.section;
      disclosure.open = !!id && (expanded?.current ? expanded.current.includes(id) : id === anchor);
    }
    node.scrollTop = scroll?.current ?? (part
      ? node.scrollTop + part.getBoundingClientRect().top - node.getBoundingClientRect().top + (visit.scroll ?? 0)
      : 0);
    if (route.screen === 'search' || route.screen === 'symbolLookup') node.querySelector('input')?.focus({preventScroll:true});
    else (part || node).focus({preventScroll:true});
    capturePosition(node);
    const onToggle = () => capturePosition(node);
    node.addEventListener('toggle', onToggle, true);
    return () => node.removeEventListener('toggle', onToggle, true);
  }, [visit, scroll, expanded, capturePosition]);
  const selectedRouteLabel = routeLabel(guide);
  const selectedRouteDescription = routeDescription(guide);
  const activeRoute = activeGuideNavRoute(guide.route);

  return (
    <section className="app-page app-page--guide" data-testid="guide-page">
      <div className="guide-page-workbench">
        <aside className="guide-page-nav" aria-label="Guide routes">
          <div className="guide-page-title">
            <h1>Guide</h1>
            <p>Help, syntax and mathematics.</p>
          </div>
          <div className="guide-page-route-actions">
            {GUIDE_NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              const isActive = item.id === activeRoute;

              return (
                <button
                  key={item.id}
                  type="button"
                  className={isActive ? 'is-active' : undefined}
                  aria-current={isActive ? 'page' : undefined}
                  data-testid={`guide-route-${item.id}`}
                  onClick={() => guide.onOpenGuideRoute(item.route(guide))}
                >
                  <Icon aria-hidden="true" size={18} />
                  <span>{item.label}</span>
                </button>
              );
            })}
          </div>
          <div className="guide-page-context-card">
            <span>{guide.article ? 'Article' : 'In this view'}</span>
            <strong>{selectedRouteLabel}</strong>
            <p>{selectedRouteDescription}</p>
            <div className="guide-page-route-metadata" aria-label="Guide route details">
              <span>{guide.routeMeta?.breadcrumb.join(' / ') ?? 'Guide'}</span>
              {!guide.article && <span>{guide.listEntries.length} entries</span>}
            </div>
          </div>
        </aside>
        <main ref={main} onScroll={e => capturePosition(e.currentTarget)} tabIndex={-1} className="guide-page-main" data-testid="guide-page-main">
          <GuideWorkspace {...guide} />
        </main>
      </div>
      <footer className="app-page-shell-footer">
        <span role="status">{guide.reader?.sessionOnly ? 'Reading data available this session only' : 'Ready'}</span>
        {guide.reader && <button className="guide-chip" onClick={() => {
          if (window.confirm('Clear Guide bookmarks and reading position on this device?')) guide.reader?.reset();
        }}>Clear reading data</button>}
      </footer>
    </section>
  );
}
