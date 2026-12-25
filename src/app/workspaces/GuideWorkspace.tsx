// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Search } from 'lucide-react';
import { lazy, Suspense, useEffect, useRef, useState, type ComponentType } from 'react';
import { MathStatic } from '../../components/MathStatic';
import { getGuideArticle } from '../../lib/guide/content';
import { SUBJECT_CHAPTERS, WORKSPACE_CHAPTERS } from '../../lib/guide/domains';
import { isPhone } from '../../lib/device/phone';
import { exampleRows } from '../../lib/guide/examples';
import { GUIDE_PICTURE_ALT, isGuidePictureId, loadGuidePicture } from '../../lib/guide/pictures';
import type { GuidePictureData } from '../../lib/guide/pictures/types';
import type { GuideListEntry } from '../../lib/guide/navigation';
import { REBUILT_SYMBOLS } from '../../lib/guide/symbol-list';
import type { GuideArticle, GuideExample, GuideRoute, GuideRouteMeta } from '../../types/calculator';
import type { GraphWorkspaceSessionStateV7 } from '../graphing/graph-workspace-session';
import type { useGuideRuntime } from '../runtime/useGuideRuntime';
import { GuideDiagram } from './GuideDiagram';
import { GuidePicture } from './guide/GuidePicture';
import { GuideSymbols } from './guide/GuideSymbols';
import { guideSymbolGroupsOf, showSymbolGroup } from './guide/symbol-groups';
import { isGuideLiveExample } from './guide/live-graph-store';

export type GuideWorkspaceProps = {
  route: GuideRoute;
  routeMeta: GuideRouteMeta | null;
  listEntries: GuideListEntry[];
  currentSelectionIndex: number;
  searchQuery: string;
  article: GuideArticle | null;
  onOpenGuideRoute: (route: GuideRoute) => void;
  onSetCurrentSelectionIndex: (index: number) => void;
  onSetGuideQuery: (query: string) => void;
  onCopyGuideExample: (example: GuideExample) => void;
  onLaunch?: (example: GuideExample) => void;
  /** Opens a new Graph tab with the session `build` makes for it (a live example's current rows). */
  onOpenGraphTab?: (build: (instanceId: string, title: string) => GraphWorkspaceSessionStateV7) => void;
  reader?: ReturnType<typeof useGuideRuntime>['reader'];
};

type GuideLiveExampleProps = {
  example: GuideExample;
  onClose: () => void;
  onOpenGraphTab: NonNullable<GuideWorkspaceProps['onOpenGraphTab']>;
};

/** When the live graph cannot load (offline before it was cached), the example stays readable and openable. */
function GuideLiveUnavailable() {
  return <p className="guide-live-graph-note" role="status">The live graph could not load. Use Open in New Tab.</p>;
}

// Graphing loads only when a reader presses Try it here (GUIDE8).
const GuideLiveExample = lazy<ComponentType<GuideLiveExampleProps>>(() => import('./guide/GuideLiveGraph')
  .then((module) => ({ default: module.GuideLiveExample }))
  .catch(() => ({ default: GuideLiveUnavailable })));

function WorkedExample({ example, guide }: { example: GuideExample; guide: GuideWorkspaceProps }) {
  const { target } = example;
  const [live, setLive] = useState(false);
  const tryRef = useRef<HTMLButtonElement | null>(null);
  const openGraphTab = guide.onOpenGraphTab;
  const canTry = isGuideLiveExample(example.id) && openGraphTab !== undefined;
  // A drawn picture of the result, made ahead of time (GUIDE8): loading it starts no computation.
  const [picture, setPicture] = useState<GuidePictureData | null>(null);
  useEffect(() => {
    let current = true;
    if (isGuidePictureId(example.id)) void loadGuidePicture(example.id).then((data) => { if (current) setPicture(data); });
    return () => { current = false; };
  }, [example.id]);
  const workspace = target.kind === 'equation' ? 'Equation' : target.kind === 'integration' ? 'Integration' : 'Graphing';
  return <section className="guide-section guide-example" data-section={example.id} tabIndex={-1}>
    <span className="guide-breadcrumb">Worked example · {workspace}</span>
    <h3>{example.title}</h3>
    <p>{example.explanation}</p>
    {target.kind === 'equation' && target.declarations?.map((row,i) => <div key={i}>
      <strong>{row.keyword}</strong> <MathStatic latex={row.main} normalizeDisplay={false} />
      {'where' in row && row.where && <> where <MathStatic latex={row.where} normalizeDisplay={false} /></>}
      {'meaning' in row && <> · meaning {row.meaning}</>}
    </div>)}
    {exampleRows(example).map((latex,index) =>
      <MathStatic key={index} block latex={latex} normalizeDisplay={false} className="guide-math" />)}
    <ol className="guide-bullets">{example.steps.map(step => <li key={step}>{step}</li>)}</ol>
    <p>{example.expected}</p>
    {picture && !live && isGuidePictureId(example.id)
      && <GuidePicture alt={GUIDE_PICTURE_ALT[example.id]} data={picture} />}
    <div className="guide-related-links">
      <button className="guide-chip" onClick={() => guide.onCopyGuideExample(example)}>Copy Input</button>
      {/* While the example is live, its own Open in New Tab carries the reader's current rows instead. */}
      {guide.onLaunch && !live && <button className="guide-chip is-active" onClick={() => guide.onLaunch?.(example)}>Open in New Tab</button>}
      {canTry && !live && <button className="guide-chip" onClick={() => setLive(true)} ref={tryRef}>Try it here</button>}
    </div>
    {live && openGraphTab && <Suspense fallback={<p className="guide-live-graph-note" role="status">Loading the graph…</p>}>
      <GuideLiveExample example={example} onOpenGraphTab={openGraphTab} onClose={() => {
        setLive(false);
        requestAnimationFrame(() => tryRef.current?.focus({ preventScroll: true }));
      }} />
    </Suspense>}
  </section>;
}

export function GuideWorkspace(guide: GuideWorkspaceProps) {
  const { route, routeMeta, listEntries, article, reader, onOpenGuideRoute: open } = guide;
  const home = route.screen === 'home';
  const links = (ids: string[]) => ids.map(id => {
    const linked = getGuideArticle(id);
    return linked && <button className="guide-chip" key={id} onClick={() => open({screen:'article',articleId:id})}>{linked.title}</button>;
  });
  const entries = (start: number, count: number) => <div className="guide-list">
    {listEntries.slice(start,start+count).map((entry,i) => <button key={entry.id}
      className="guide-entry" onClick={() => open(entry.route)}
      onFocus={() => guide.onSetCurrentSelectionIndex(start+i)}>
      <span className="guide-entry-text"><strong>{entry.title}</strong><small>{entry.description}</small></span>
      {'place' in entry && <span className="guide-entry-place">{entry.place}</span>}
    </button>)}
  </div>;
  const finder = route.screen === 'search' || route.screen === 'symbolLookup'; const symbols = route.screen === 'symbolLookup';
  const count = (kind: string, one: string) => { const n = listEntries.filter((entry) => 'resultKind' in entry && entry.resultKind === kind).length; return n ? [`${n} ${one}${n === 1 ? '' : 's'}`] : []; };
  const counts = [...count('article', 'article'), ...count('domain', 'subject'), ...count('symbol', 'symbol')];
  const marked = article && reader?.bookmarks.includes(article.id);
  return <section data-guide-screen={route.screen}
    className={'guide-page-content ' + (article ? 'guide-page-content--article' : 'guide-page-content--menu')}>
    {routeMeta && <header className="guide-panel-header">
      {finder && reader?.visit.fromArticle && <div className="guide-related-links"><button className="guide-chip" onClick={reader.back}>← Back</button></div>}
      {!home && !finder && <div className="guide-related-links">
        {reader && <button className="guide-chip" onClick={reader.back}>← Back</button>}
        <span className="guide-breadcrumb">{routeMeta.breadcrumb.slice(0, article ? -1 : undefined).join(' / ')}</span>
        {article && reader && <button className="guide-chip" aria-pressed={!!marked}
          onClick={() => reader.toggleBookmark(article.id)}>{marked ? 'Remove bookmark' : 'Bookmark'}</button>}
      </div>}
      <h2>{routeMeta.title}</h2>
      {/* A phone has no keys to type a word on, so its page names only where a key is. */}
      <p>{symbols && isPhone() ? 'What each symbol means and where its key is.' : routeMeta.description}</p>
    </header>}
    {home && <>
      {reader && reader.bookmarks.length > 0 && <section><h3>Bookmarks</h3>
        <div className="guide-related-links">{links(reader.bookmarks)}</div></section>}
      <section><h3 id="guide-tasks" tabIndex={-1}>Use REZANOVA</h3>{entries(0, WORKSPACE_CHAPTERS.length)}</section>
      <section><h3 id="guide-subjects" tabIndex={-1}>Explore Mathematics</h3>{entries(WORKSPACE_CHAPTERS.length,SUBJECT_CHAPTERS.length)}</section>
    </>}
    {finder && <label className="guide-search-row">
      <Search aria-hidden="true" size={17} />
      <input type="search" aria-label={symbols ? 'Find a symbol' : 'Search Guide'} className="guide-search-input" value={guide.searchQuery} onChange={e => guide.onSetGuideQuery(e.target.value)}
        placeholder={symbols ? 'Find a symbol: sigma, integral, <=' : 'Try parameters, a message or a formula'} />
    </label>}
    {symbols && !guide.searchQuery && <nav aria-label="Groups of symbols" className="guide-symbol-jump">{guideSymbolGroupsOf(listEntries).filter(({ id }) => id !== REBUILT_SYMBOLS).map(({ id, title }) =>
      <button key={id} onClick={() => showSymbolGroup(id)} type="button">{title}</button>)}</nav>}
    {!home && !article && !listEntries.length && <p role="status" className="guide-count">{guide.searchQuery ? 'No match. Try a shorter phrase or a symbol.' : 'Search by topic, symbol, input or message.'}</p>}
    {route.screen === 'search' && counts.length > 0 && <p role="status" className="guide-count">{counts.join(', ')}</p>}
    {symbols ? listEntries.length > 0 && <GuideSymbols entries={listEntries} filtered={guide.searchQuery.trim() !== ''} onOpen={(row) => open(row.route)} />
      : !home && !article && listEntries.length > 0 && entries(0, listEntries.length)}
    {article && <article className="guide-article">
      <nav aria-label="On this page" className="guide-related-links">
        {[...article.sections,...article.examples].map(part => <button className="guide-chip" key={part.id}
          onClick={() => open({screen:'article',articleId:article.id,section:part.id})}>{part.title}</button>)}
      </nav>
      {article.sections.map(s => s.depth ? <details key={s.id} className="guide-section" data-section={s.id}
        tabIndex={-1}>
        <summary><span className="guide-breadcrumb">{s.depth}</span> · {s.title}</summary>
        {s.diagram && <GuideDiagram kind={s.diagram} />}
        {s.formula && <MathStatic block latex={s.formula} normalizeDisplay={false} className="guide-math" />}
        {s.paragraphs.map(p => <p key={p}>{p}</p>)}
      </details> : <section key={s.id} className="guide-section" data-section={s.id} tabIndex={-1}>
        <h3 className="guide-section-title">{s.title}</h3>
        {s.paragraphs.map(p => <p key={p}>{p}</p>)}
        {s.messages && <details>
          <summary>Messages covered here ({s.messages.length})</summary>
          <ul className="guide-bullets">{s.messages.map(message => <li key={message}>{message}</li>)}</ul>
        </details>}
        {s.diagram && <GuideDiagram kind={s.diagram} />}
      </section>)}
      {article.examples.map(example => <WorkedExample key={example.id} example={example} guide={guide} />)}
      <section><h3>Related reading</h3><div className="guide-related-links">{links(article.relatedArticleIds)}</div></section>
    </article>}
  </section>;
}
