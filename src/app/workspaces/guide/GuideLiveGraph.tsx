// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { graphPresentationFrameItems, type GraphItemSpecV2, type GraphViewportV1 } from '../../../lib/graphing';
import type { GuideExample } from '../../../types/calculator';
import { GraphExpressionRow } from '../../graphing/GraphExpressionRow';
import { GraphViewportHost } from '../../graphing/GraphViewportHost';
import { complexValuesOn, graphItemSourceLatex } from '../../graphing/graph-document';
import { graphItemTraceRoutes } from '../../graphing/graph-item-routes';
import type { GraphWorkspaceSessionStateV7 } from '../../graphing/graph-workspace-session';
import { GraphMotionContext } from '../../graphing/motion/useGraphLiveLane';
import { useGraphPageMotion } from '../../graphing/motion/useGraphPageMotion';
import { useGraphWorkspaceController } from '../../graphing/useGraphWorkspaceController';
import { guideLiveGraphSession, liveSessionForTab } from './live-graph-session';
import { guideLiveStore } from './live-graph-store';

export type GuideLiveGraphProps = {
  example: GuideExample;
  /** Reset raises it; a new generation is a fresh graph, so nothing from before Reset can be drawn after it. */
  generation: number;
  session: GraphWorkspaceSessionStateV7;
  onChange: (session: GraphWorkspaceSessionStateV7) => void;
  onClose: () => void;
  onOpenInNewTab: (session: GraphWorkspaceSessionStateV7) => void;
  onReset: () => void;
};

/** A row that edits no surface needs no view; it is given this one, which never changes. */
const NO_VIEW: GraphViewportV1 = { coordinateSystem: 'cartesian', xMin: -1, xMax: 1, yMin: -1, yMax: 1 };
const NOT_HERE = 'Open in New Tab to edit this kind of row.';

/** Rows the live graph cannot edit or draw in a fixed 2D view: they need a Graph tab's editors or views. */
function needsGraphTab(item: GraphItemSpecV2) {
  return item.kind === 'piecewise' || (item.kind === 'relation' && item.relation.kind === 'real-surface');
}

/**
 * An example tried in place (GUIDE8): the example's rows as the Graph page's own rows, the slider, and the
 * Graph page's viewport holding a fixed view. Its session lives in memory only (`onChange` hands it to the
 * card), so practice reaches no draft, History, setting or tab.
 */
export function GuideLiveGraph(props: GuideLiveGraphProps) {
  return <GuideLiveGraphRun key={props.generation} {...props} />;
}

type OpenGraphTab = (build: (instanceId: string, title: string) => GraphWorkspaceSessionStateV7) => void;

/**
 * The live example as the article's card shows it: the reader's kept edits (or the example as written),
 * Reset, Close, and Open in New Tab with the reader's current rows. Loaded only when the reader presses
 * Try it here, so reading an article loads and runs no Graphing code.
 */
export function GuideLiveExample({ example, onClose, onOpenGraphTab }: {
  example: GuideExample;
  onClose: () => void;
  onOpenGraphTab: OpenGraphTab;
}) {
  const fresh = useCallback(() => guideLiveGraphSession(example), [example]);
  const [run, setRun] = useState(() => ({ generation: 0, session: guideLiveStore.start(example.id, fresh) }));
  // Leaving the article stops the run; the edits stay for the next Try it here.
  useEffect(() => () => guideLiveStore.close(example.id), [example.id]);
  return <GuideLiveGraph example={example} generation={run.generation} session={run.session}
    onChange={(session) => guideLiveStore.set(example.id, session)}
    onClose={() => { guideLiveStore.close(example.id); onClose(); }}
    onOpenInNewTab={(session) => onOpenGraphTab((instanceId, title) => liveSessionForTab(session, instanceId, title))}
    onReset={() => setRun((current) => ({ generation: current.generation + 1, session: guideLiveStore.reset(example.id, fresh) }))} />;
}

function GuideLiveGraphRun({ example, session, onChange, onClose, onOpenInNewTab, onReset }: GuideLiveGraphProps) {
  const workspaceContext = useMemo(() => ({
    workspaceInstanceId: `guide.live.${example.id}`, workspaceInstanceLabel: example.title,
    workspaceKind: 'guide-live-graph', compartmentId: 'graphing', compartmentLabel: 'Graphing',
  }), [example.id, example.title]);
  const [cssSize, setCssSize] = useState({ width: 640, height: 320 });
  const changeRef = useRef(onChange);
  useLayoutEffect(() => { changeRef.current = onChange; });
  const persist = useCallback((next: GraphWorkspaceSessionStateV7) => changeRef.current(next), []);
  const controller = useGraphWorkspaceController({ cssSize, initialSession: session, onPersistSession: persist, workspaceContext });
  const { controllerRef, motion, saveRealView } = useGraphPageMotion({ controller, cssSize, workspaceContext });
  const { document: graph, surface } = controller.session;
  const rowsRef = useRef<HTMLDivElement | null>(null);
  const regionRef = useRef<HTMLElement | null>(null);
  // Focus comes to the live graph itself, not into a row, so a phone keyboard opens only when a row is tapped.
  useEffect(() => { regionRef.current?.focus({ preventScroll: true }); }, []);
  const presentation = useMemo(() => ({
    version: 2 as const, contentRevision: graph.contentRevision, theme: surface.appearance.theme,
    colorVisionMode: surface.appearance.colorVisionMode, items: graphPresentationFrameItems(graph.items),
  }), [graph.contentRevision, graph.items, surface.appearance]);
  const itemRoutes = useMemo(() => graphItemTraceRoutes(graph.items), [graph.items]);
  const paneView = useMemo(() => ({ ...surface.panes.real, dimension: '2d' as const }), [surface.panes.real]);
  const reportSize = useCallback((size: { width: number; height: number }) => {
    setCssSize((current) => current.width === size.width && current.height === size.height ? current : size);
  }, []);
  // Enter moves to the next row of this graph only.
  const focusNextRow = useCallback((itemId: string) => requestAnimationFrame(() => {
    const rows = [...(rowsRef.current?.querySelectorAll<HTMLElement>('[data-graph-item-id]') ?? [])];
    const index = rows.findIndex((row) => row.dataset.graphItemId === itemId);
    rows[index + 1]?.querySelector<HTMLElement>('math-field')?.focus();
  }), []);
  const notHere = graph.items.some(needsGraphTab) || surface.viewPolicy.mode === 'complex';
  const c = () => controllerRef.current;
  return <GraphMotionContext.Provider value={motion}>
    <section aria-label={`Try it here: ${example.title}`} className="guide-live-graph graph-page"
      data-graph-theme={surface.appearance.theme} data-testid="guide-live-graph" ref={regionRef} tabIndex={-1}>
      <div className="guide-live-graph-rows" ref={rowsRef}>
        {graph.items.map((item) => item.kind === 'note' ? null : <GraphExpressionRow
          appearance={surface.appearance}
          errorVisible={controller.visibleDraftErrors.has(item.itemId)}
          item={item}
          itemId={item.itemId}
          key={item.itemId}
          onBlur={() => {
            // The Graph page drops a row left empty; here rows are fixed (no + Add item), so an empty row stays.
            const current = c().session.document.items.find((candidate) => candidate.itemId === item.itemId);
            if (current && !graphItemSourceLatex(current).trim()) c().endTypingTransaction();
            else c().blurItem(item.itemId);
            c().flushSampling();
          }}
          onChange={(latex) => c().editItem(item.itemId, latex)}
          onSettleParameter={item.kind === 'parameter' ? () => { c().endTypingTransaction(); c().flushSampling(); } : undefined}
          onSubmit={() => { c().endTypingTransaction(); c().flushSampling(); focusNextRow(item.itemId); }}
          onToggle={() => c().toggleItem(item.itemId)}
          onToggleComplexValues={item.kind === 'relation' && item.relation.kind === 'explicit-y'
            ? () => c().setComplexValues(item.itemId, !complexValuesOn(item)) : undefined}
          onUpdateParameter={item.kind === 'parameter' ? (values) => c().updateParameter(item.itemId, values) : undefined}
          onUpdatePresentation={'presentation' in item ? (next) => { c().updatePresentation(item.itemId, next); } : undefined}
          viewport={NO_VIEW}
        />)}
        {notHere ? <p className="guide-live-graph-note" role="status">{NOT_HERE}</p> : null}
      </div>
      <div className="guide-live-graph-view">
        <GraphViewportHost
          document={graph}
          fixedView
          grid={surface.grid}
          itemRoutes={itemRoutes}
          onPaneViewChange={() => undefined}
          onSelectItem={controller.selectItem}
          onSizeChange={reportSize}
          onViewportChange={saveRealView}
          paneView={paneView}
          pending={controller.isScenePending}
          presentation={presentation}
          scene={controller.sampleResult?.scene ?? null}
          sceneViewport={controller.sampleResult?.viewport ?? null}
          selectedItemId={surface.selectedItemId}
          viewport={surface.viewport}
        />
      </div>
      <div className="guide-live-graph-actions">
        <span className={`graph-status is-${controller.status.kind}`} data-testid="guide-live-graph-status">
          <span className="graph-status-dot" aria-hidden="true" />{controller.status.label}
        </span>
        <button className="guide-chip" onClick={onReset} type="button">Reset</button>
        <button className="guide-chip" onClick={() => onOpenInNewTab(c().session)} type="button">Open in New Tab</button>
        <button className="guide-chip" onClick={onClose} type="button">Close</button>
      </div>
    </section>
  </GraphMotionContext.Provider>;
}
