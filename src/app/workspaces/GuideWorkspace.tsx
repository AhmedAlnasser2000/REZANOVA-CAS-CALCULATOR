// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { getGuideArticle } from '../../lib/guide/content';
import type { GuideListEntry } from '../../lib/guide/navigation';
import type { GuideArticle, GuideRoute, GuideRouteMeta } from '../../types/calculator';

export type GuideWorkspaceProps = {
  route: GuideRoute;
  routeMeta: GuideRouteMeta | null;
  listEntries: GuideListEntry[];
  currentSelectionIndex: number;
  searchQuery: string;
  article: GuideArticle | null;
  selectedGuideListEntry?: GuideListEntry;
  onOpenGuideRoute: (route: GuideRoute) => void;
  onSetCurrentSelectionIndex: (index: number) => void;
  onSetGuideQuery: (query: string) => void;
  onCopyGuideExample: (example: GuideArticle['examples'][number]) => void;
};

export function GuideWorkspace({
  route,
  routeMeta,
  listEntries,
  currentSelectionIndex,
  searchQuery,
  article,
  onOpenGuideRoute,
  onSetCurrentSelectionIndex,
  onSetGuideQuery,
  onCopyGuideExample,
}: GuideWorkspaceProps) {
  const articleLike = route.screen === 'article';
  const panelClassName =
    `guide-page-content ${articleLike ? 'guide-page-content--article' : 'guide-page-content--menu'}`;

  return (
    <section className={panelClassName} data-guide-screen={route.screen}>
      {routeMeta ? (
        <div className="equation-panel-header guide-panel-header">
          <div className="equation-panel-copy">
            <div className="guide-breadcrumbs">
              {routeMeta.breadcrumb.map((segment) => (
                <span key={`${route.screen}-workspace-${segment}`} className="guide-breadcrumb">
                  {segment}
                </span>
              ))}
            </div>
            <div className="card-title-row">
              <strong>{routeMeta.title}</strong>
              <span className="guide-result-kind">{articleLike ? 'Article' : 'Reference'}</span>
            </div>
            <p className="equation-hint">{routeMeta.description}</p>
          </div>
        </div>
      ) : null}

      {(route.screen === 'home'
        || route.screen === 'domain'
        || route.screen === 'symbolLookup'
        || route.screen === 'search') ? (
          <>
            {(route.screen === 'search' || route.screen === 'symbolLookup') ? (
              <label className="guide-search-row guide-search-row-panel">
                <span>{route.screen === 'symbolLookup' ? 'Filter symbols' : 'Search guide'}</span>
                <input
                  className="guide-search-input"
                  value={searchQuery}
                  onChange={(event) => onSetGuideQuery(event.target.value)}
                  placeholder={route.screen === 'symbolLookup' ? 'sum, sigma, nCr, integral...' : 'Search domains, articles and symbols...'}
                />
              </label>
            ) : null}
            <div className="guide-list" tabIndex={-1}>
              {listEntries.length === 0 ? (
                <div className="guide-empty">
                  <strong>No guide entries found</strong>
                  <span>No active guide entries match this view yet.</span>
                </div>
              ) : listEntries.map((entry, index) => (
                <button
                  key={entry.id}
                  className={`guide-entry ${index === currentSelectionIndex ? 'is-selected' : ''}`}
                  onClick={() => onOpenGuideRoute(entry.route)}
                  onFocus={() => onSetCurrentSelectionIndex(index)}
                  onMouseEnter={() => onSetCurrentSelectionIndex(index)}
                >
                  <span className="launcher-entry-hotkey">{entry.hotkey ?? `${index + 1}`}</span>
                  <span className="launcher-entry-content">
                    <strong>{entry.title}</strong>
                    <small>{entry.description}</small>
                  </span>
                  {'resultKind' in entry && entry.resultKind ? (
                    <span className="guide-result-kind">{entry.resultKind}</span>
                  ) : null}
                </button>
              ))}
            </div>
          </>
        ) : null}

      {route.screen === 'article' && article ? (
        <div className="guide-article">
          <section className="editor-card guide-section guide-teaching-panel">
            <h3 className="guide-section-title">What It Is</h3>
            <ul className="guide-bullets">
              {article.whatItIs.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
          {article.whatItMeans?.length ? (
            <section className="editor-card guide-section guide-meaning-panel">
              <h3 className="guide-section-title">What It Means</h3>
              <ul className="guide-bullets">
                {article.whatItMeans.map((item) => (
                  <li key={item}>{item}</li>
                ))}
              </ul>
            </section>
          ) : null}
          <section className="editor-card guide-section guide-teaching-panel">
            <h3 className="guide-section-title">How To Use It</h3>
            <ul className="guide-bullets">
              {article.howToUse.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
          <section className="editor-card guide-section">
            <h3 className="guide-section-title">Concepts</h3>
            <ul className="guide-bullets">
              {article.concepts.map((concept) => (
                <li key={concept}>{concept}</li>
              ))}
            </ul>
          </section>
          <section className="editor-card guide-section">
            <h3 className="guide-section-title">Where To Find It</h3>
            <ul className="guide-bullets">
              {article.whereToFindIt.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
          {article.examples.length > 0 ? (
          <section className="editor-card guide-section">
            <h3 className="guide-section-title">Worked Examples</h3>
            <div className="guide-example-list">
              {article.examples.map((example, index) => (
                <article
                  key={example.id}
                  className={`guide-example ${index === currentSelectionIndex ? 'is-selected' : ''}`}
                  onMouseEnter={() => onSetCurrentSelectionIndex(index)}
                >
                  <div className="card-title-row">
                    <strong>{example.title}</strong>
                    {index === currentSelectionIndex ? (
                      <span className="guide-result-kind">Selected</span>
                    ) : null}
                  </div>
                  <p>{example.explanation}</p>
                  <ol className="guide-steps">
                    {example.steps.map((step) => (
                      <li key={step} className="guide-step">{step}</li>
                    ))}
                  </ol>
                  <p className="guide-expected">Expected: {example.expected}</p>
                  <div className="display-card-actions">
                    <button type="button" onClick={() => onCopyGuideExample(example)}>Copy Expr</button>
                  </div>
                </article>
              ))}
            </div>
          </section>
          ) : null}
          <section className="editor-card guide-section">
            <h3 className="guide-section-title">Common Mistakes</h3>
            <ul className="guide-bullets">
              {article.pitfalls.map((pitfall) => (
                <li key={pitfall}>{pitfall}</li>
              ))}
            </ul>
          </section>
          {article.exactVsNumeric?.length ? (
            <section className="editor-card guide-section">
              <h3 className="guide-section-title">Exact vs Numeric</h3>
              <ul className="guide-bullets">
                {article.exactVsNumeric.map((item) => (
                  <li key={item}>{item}</li>
                ))}
              </ul>
            </section>
          ) : null}
          {article.relatedArticleIds?.length ? (
            <section className="editor-card guide-section">
              <h3 className="guide-section-title">Related Topics</h3>
              <div className="guide-related-links">
                {article.relatedArticleIds.map((articleId) => {
                  const relatedArticle = getGuideArticle(articleId);
                  if (!relatedArticle) {
                    return null;
                  }

                  return (
                    <button
                      key={articleId}
                      className="guide-chip"
                      onClick={() => onOpenGuideRoute({ screen: 'article', articleId })}
                    >
                      {relatedArticle.title}
                    </button>
                  );
                })}
              </div>
            </section>
          ) : null}
        </div>
      ) : null}

    </section>
  );
}
