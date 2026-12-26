// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import {
  buildGraphSampleInputRevisionId,
  graphSamplingApplicationHost,
  releaseGraphSampleResultBuffers,
  runGraphSampleWithOoe,
  type GraphDocumentV4,
  type GraphItemSpecV1,
  type GraphSampleRequestV6,
  type GraphSampleResultV6,
  type GraphViewportV1,
} from '../../lib/graphing';
import { onHandOver } from '../runtime/pending-work';
import type {
  GraphWorkspaceSessionStateV7,
} from './graph-workspace-session';
import {
  buildVisibleGraphItem,
  createGraphNoteItem,
  createGraphParameterItem,
  refreshedGraphPiecewiseDrafts,
  graphItemSource,
  graphItemSourceLatex,
  removeGraphDocumentItem,
  reorderGraphDocumentItem,
  replaceGraphDocumentItem,
  replaceGraphDocumentNote,
  toggleGraphDocumentItem,
  updateGraphParameterItem,
  updateGraphRealSurfaceBounds,
} from './graph-document';
import {
  classifiedGraphItems,
  graphFirstFreeItemNumber,
  graphItemFreeSymbols,
  graphParameterEnvironment,
  graphParameterEnvironmentChanged,
  isFiniteGraphViewport,
  restoredGraphDocument,
  unresolvedGraphSymbols,
} from './graph-controller-support';
import type {
  GraphControllerStatus,
  GraphHistory,
  UseGraphWorkspaceControllerInput,
} from './graph-workspace-controller-types';
import { graphAutoFitViewport } from './graph-auto-fit';
import { graphSessionWithExample, type GraphExample } from './graph-examples';
import { useGraphPiecewiseDrafts } from './useGraphPiecewiseDrafts';
import { useGraphSessionActions } from './useGraphSessionActions';
import { useGraphViewAutoSwitch } from './graph-view-auto-switch';
import { usePiecewiseSuppression } from './usePiecewiseSuppression';
import { enqueueGraphSample, GRAPH_FIRST_PICTURE, graphSampleInputKeys, type GraphQueuedSample } from './graph-sample-queue';
import { createGraphSampleResults } from './graph-sample-results';
import { withinZoomLimit } from './graph-pointer-gesture';

// How long a half-typed row waits before its error message shows (a message wait; the drawing has no waits).
const INVALID_GRACE_MS = 200;
const SESSION_PERSIST_DELAY_MS = 240;
const MAX_UNDO_STEPS = 80;
type Appearance = GraphWorkspaceSessionStateV7['surface']['appearance'];
/** The look an undo or a redo returns to; an edit made before the graph was first seen in 3D leaves its space as it is. */
const restoredAppearance = (to: Appearance, { surface }: GraphWorkspaceSessionStateV7): Appearance => ({ ...to, space: to.space ?? surface.appearance.space });

export function useGraphWorkspaceController({
  cssSize,
  initialSession,
  onPersistSession,
  workspaceContext,
}: UseGraphWorkspaceControllerInput) {
  const [session, setSession] = useState(initialSession);
  const [sampleResult, setSampleResult] = useState<GraphSampleResultV6 | null>(null);
  const [status, setStatus] = useState<GraphControllerStatus>({ kind: 'ready', label: 'Ready' });
  const [visibleDraftErrors, setVisibleDraftErrors] = useState<ReadonlySet<string>>(new Set());
  // New item IDs continue after the highest one the session already holds (restored or loaded from an example).
  const [firstFreeItem] = useState(() => graphFirstFreeItemNumber(initialSession, workspaceContext.workspaceInstanceId));
  const [blankItemId, setBlankItemId] = useState(() => `${workspaceContext.workspaceInstanceId}.item.${firstFreeItem}`);
  const [historyAvailability, setHistoryAvailability] = useState({ canRedo: false, canUndo: false });
  const sessionRef = useRef(session);
  const [results] = useState(() => createGraphSampleResults<GraphSampleResultV6>(releaseGraphSampleResultBuffers));
  // Only an accepted sample of this exact input can survive a failed refinement.
  const drawnKey = useRef<string | null>(null);
  const activeSamplingItemIdRef = useRef<string | null>(null);
  const setActiveSamplingItem = useCallback((itemId: string | null) => {
    activeSamplingItemIdRef.current = itemId;
  }, []);
  const lastSampleViewRef = useRef({
    viewport: initialSession.surface.viewport,
    at: Date.now(),
  });
  const currentMovementRef = useRef({ panVelocityX: 0, panVelocityY: 0, zoomRatio: 1 });
  const workspaceContextRef = useRef(workspaceContext);
  const mountedRef = useRef(true);
  const persistRef = useRef(onPersistSession);
  const persistTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const requestSequenceRef = useRef(0);
  const activeInputRevisionRef = useRef<string | null>(null);
  const samplingInFlightRef = useRef<GraphQueuedSample<GraphWorkspaceSessionStateV7> | null>(null);
  const queuedSamplesRef = useRef<GraphQueuedSample<GraphWorkspaceSessionStateV7>[]>([]);
  const launchSampleRef = useRef<(
    quality: 'preview' | 'settled' | 'polish',
    snapshot: GraphWorkspaceSessionStateV7,
  ) => Promise<void>>(async () => undefined);
  const itemSequenceRef = useRef(firstFreeItem + 1);
  const historyRef = useRef<GraphHistory>({ undo: [], redo: [], typingItemId: null });
  /** A slider is moving: the live lane has the sampling worker, and may stop a run of ours. */
  const liveMotionRef = useRef(false);
  /** The view revision whose first picture the live lane has already drawn; see `setViewport`. */
  const firstPictureDrawnRef = useRef<number | null>(null);
  const setLiveMotion = useCallback((live: boolean) => { liveMotionRef.current = live; }, []);
  const scheduledRevisionsRef = useRef({
    mathematics: initialSession.document.mathematicsRevision,
    parameter: initialSession.surface.parameterRevision,
    viewport: initialSession.surface.viewportRevision,
  });
  const {
    suppressed: suppressedPiecewiseItems,
    release: releasePiecewiseSuppression,
    suppressAfterGrace: suppressPiecewiseAfterGrace,
  } = usePiecewiseSuppression(useMemo(() => session.document.items.map((item) => item.itemId), [session.document.items]));

  const publishHistoryAvailability = useCallback(() => {
    setHistoryAvailability({
      canRedo: historyRef.current.redo.length > 0,
      canUndo: historyRef.current.undo.length > 0,
    });
  }, []);

  useEffect(() => {
    persistRef.current = onPersistSession;
  }, [onPersistSession]);

  useEffect(() => {
    workspaceContextRef.current = workspaceContext;
  }, [workspaceContext]);

  const persistSoon = useCallback((next: GraphWorkspaceSessionStateV7, immediate = false) => {
    if (persistTimerRef.current) clearTimeout(persistTimerRef.current);
    if (immediate) {
      persistTimerRef.current = null;
      persistRef.current(next);
      return;
    }
    persistTimerRef.current = setTimeout(() => {
      persistTimerRef.current = null;
      persistRef.current(sessionRef.current);
    }, SESSION_PERSIST_DELAY_MS);
  }, []);

  // A tab that closes and a page that is left do not wait for the timer.
  useEffect(() => onHandOver(() => { if (persistTimerRef.current) persistSoon(sessionRef.current, true); }), [persistSoon]);

  const commitSession = useCallback((
    next: GraphWorkspaceSessionStateV7,
    immediate = false,
  ) => {
    sessionRef.current = next;
    setSession(next);
    persistSoon(next, immediate);
  }, [persistSoon]);
  const { applyAutoView, autoViewNotice, dismissAutoView, finishAutoView, markManualView, waitWithAutoView } = useGraphViewAutoSwitch({
    commit: commitSession, read: useCallback(() => sessionRef.current, []),
  });

  const selectItem = useCallback((itemId: string | null) => {
    activeSamplingItemIdRef.current = itemId;
    const current = sessionRef.current;
    if (current.surface.selectedItemId === itemId) return;
    commitSession({ ...current, surface: { ...current.surface, selectedItemId: itemId } }, true);
  }, [commitSession]);

  const pushHistory = useCallback((document: GraphDocumentV4, typingItemId: string | null) => {
    const history = historyRef.current;
    if (typingItemId && history.typingItemId === typingItemId) return;
    history.undo = [...history.undo.slice(-(MAX_UNDO_STEPS - 1)), {
      document,
      appearance: sessionRef.current.surface.appearance,
    }];
    history.redo = [];
    history.typingItemId = typingItemId;
    publishHistoryAvailability();
  }, [publishHistoryAvailability]);

  const endTypingTransaction = useCallback(() => {
    finishAutoView();
    if (!historyRef.current.typingItemId) return;
    historyRef.current.typingItemId = null;
    publishHistoryAvailability();
  }, [finishAutoView, publishHistoryAvailability]);

  const nextItemId = useCallback(() => {
    const id = `${workspaceContext.workspaceInstanceId}.item.${itemSequenceRef.current}`;
    itemSequenceRef.current += 1;
    return id;
  }, [workspaceContext.workspaceInstanceId]);

  const editItem = useCallback((itemId: string, sourceLatex: string) => {
    activeSamplingItemIdRef.current = itemId;
    const current = sessionRef.current;
    const previous = current.document.items.find((item) => item.itemId === itemId);
    if (previous?.kind === 'note') return;
    pushHistory(current.document, itemId);
    const item = buildVisibleGraphItem({
      itemId,
      sourceLatex,
      sourceRevision: (previous ? graphItemSource(previous)?.sourceRevision ?? 0 : 0) + 1,
      index: previous
        ? current.document.items.findIndex((candidate) => candidate.itemId === itemId)
        : current.document.items.length,
      previous,
    });
    const document = replaceGraphDocumentItem(current.document, item);
    waitWithAutoView(current);
    const next = {
      ...current,
      document,
      surface: previous?.kind === 'parameter' || item.kind === 'parameter'
        ? { ...current.surface, parameterRevision: current.surface.parameterRevision + 1 }
        : current.surface,
    };
    if (!previous && itemId === blankItemId && sourceLatex.trim()) {
      setBlankItemId(nextItemId());
    }
    activeInputRevisionRef.current = null;
    setVisibleDraftErrors((visible) => {
      if (!visible.has(itemId)) return visible;
      const nextVisible = new Set(visible);
      nextVisible.delete(itemId);
      return nextVisible;
    });
    setStatus({ kind: 'editing', label: 'Updating graph…' });
    commitSession(next);
  }, [blankItemId, commitSession, nextItemId, pushHistory, waitWithAutoView]);

  const removeItem = useCallback((itemId: string) => {
    const current = sessionRef.current;
    const item = current.document.items.find((candidate) => candidate.itemId === itemId);
    if (!item) return;
    pushHistory(current.document, null);
    // A deleted item can be neither selected nor the sampling priority.
    if (activeSamplingItemIdRef.current === itemId) activeSamplingItemIdRef.current = null;
    const surface = item.kind === 'parameter'
      ? { ...current.surface, parameterRevision: current.surface.parameterRevision + 1 }
      : current.surface;
    const next = applyAutoView(current, {
      ...current,
      document: removeGraphDocumentItem(current.document, itemId),
      surface: surface.selectedItemId === itemId ? { ...surface, selectedItemId: null } : surface,
      // A deleted piecewise item takes its open branch draft with it.
      ...(current.authoring ? { authoring: { piecewiseDrafts: current.authoring.piecewiseDrafts.filter((draft) => draft.itemId !== itemId) } } : {}),
    });
    activeInputRevisionRef.current = null;
    releasePiecewiseSuppression(itemId);
    commitSession(next, true);
  }, [applyAutoView, commitSession, pushHistory, releasePiecewiseSuppression]);

  const blurItem = useCallback((itemId: string) => {
    endTypingTransaction();
    const current = sessionRef.current;
    const item = current.document.items.find((candidate) => candidate.itemId === itemId);
    if (item && !graphItemSourceLatex(item).trim()) {
      commitSession(applyAutoView(current, {
        ...current,
        document: removeGraphDocumentItem(current.document, itemId),
      }), true);
      return;
    }
    persistSoon(current, true);
  }, [applyAutoView, commitSession, endTypingTransaction, persistSoon]);

  const addPointSet = useCallback(() => {
    const itemId = blankItemId;
    editItem(itemId, '\\{(0,0)\\}');
    endTypingTransaction();
    return itemId;
  }, [blankItemId, editItem, endTypingTransaction]);

  const addNote = useCallback(() => {
    const current = sessionRef.current;
    const itemId = nextItemId();
    pushHistory(current.document, null);
    commitSession({
      ...current,
      document: replaceGraphDocumentNote(current.document, createGraphNoteItem(itemId)),
    }, true);
    return itemId;
  }, [commitSession, nextItemId, pushHistory]);

  const updateNote = useCallback((itemId: string, text: string) => {
    const current = sessionRef.current;
    const note = current.document.items.find((item) => item.itemId === itemId);
    if (!note || note.kind !== 'note' || text.length > 16_384) return false;
    pushHistory(current.document, itemId);
    commitSession({
      ...current,
      document: replaceGraphDocumentNote(current.document, { ...note, text }),
    });
    return true;
  }, [commitSession, pushHistory]);

  const reorderItem = useCallback((itemId: string, destinationIndex: number) => {
    const current = sessionRef.current;
    const item = current.document.items.find((candidate) => candidate.itemId === itemId);
    if (!item || item.kind !== 'note') return;
    const nextDocument = reorderGraphDocumentItem(current.document, itemId, destinationIndex);
    if (nextDocument === current.document) return;
    pushHistory(current.document, null);
    commitSession({ ...current, document: nextDocument }, true);
  }, [commitSession, pushHistory]);

  const {
    beginPiecewiseDraft,
    commitPiecewiseDraft,
    createPiecewiseDraft,
    mutatePiecewiseDraft,
    removePiecewiseDraft,
    updatePiecewiseDraft,
  } = useGraphPiecewiseDrafts({
    activeInputRevisionRef, activeSamplingItemIdRef, blankItemId, commitSession, nextItemId, pushHistory,
    releasePiecewiseSuppression, sessionRef, setBlankItemId, suppressPiecewiseAfterGrace,
  });

  /** A gallery example: `replace` swaps it in with its view; `add` appends its items. One undo step either way. */
  const loadExample = useCallback((example: GraphExample, mode: 'replace' | 'add') => {
    const current = sessionRef.current;
    pushHistory(current.document, null);
    activeInputRevisionRef.current = null;
    if (mode === 'replace') markManualView();
    commitSession(graphSessionWithExample(current, example, mode, nextItemId), true);
  }, [commitSession, markManualView, nextItemId, pushHistory]);

  const toggleItem = useCallback((itemId: string) => {
    const current = sessionRef.current;
    pushHistory(current.document, null);
    activeInputRevisionRef.current = null;
    commitSession({
      ...current,
      document: toggleGraphDocumentItem(current.document, itemId),
    }, true);
  }, [commitSession, pushHistory]);

  const createParameters = useCallback((symbols: readonly string[]) => {
    const current = sessionRef.current;
    const existing = new Set(current.document.items
      .filter((item): item is Extract<GraphItemSpecV1, { kind: 'parameter' }> => item.kind === 'parameter')
      .map((item) => item.parameter.symbol));
    const created = symbols.filter((symbol) => !existing.has(symbol)).map((symbol) => (
      createGraphParameterItem({ itemId: nextItemId(), symbol })
    ));
    if (created.length === 0) return;
    pushHistory(current.document, null);
    activeInputRevisionRef.current = null;
    commitSession({
      ...current,
      document: {
        ...current.document,
        contentRevision: current.document.contentRevision + 1,
        mathematicsRevision: current.document.mathematicsRevision + 1,
        items: [...current.document.items, ...created],
      },
      surface: {
        ...current.surface,
        parameterRevision: current.surface.parameterRevision + 1,
      },
    }, true);
  }, [commitSession, nextItemId, pushHistory]);

  const updateParameter = useCallback((itemId: string, values: Parameters<typeof updateGraphParameterItem>[0]['values']) => {
    activeSamplingItemIdRef.current = itemId;
    const current = sessionRef.current;
    const document = updateGraphParameterItem({ document: current.document, itemId, values });
    if (!document) return false;
    pushHistory(current.document, itemId);
    activeInputRevisionRef.current = null;
    setStatus({ kind: 'editing', label: 'Updating graph…' });
    commitSession({
      ...current,
      document,
      surface: {
        ...current.surface,
        parameterRevision: current.surface.parameterRevision + 1,
      },
    });
    return true;
  }, [commitSession, pushHistory]);

  const updateSurfaceBounds = useCallback((itemId: string, bounds?: Parameters<typeof updateGraphRealSurfaceBounds>[0]['bounds']) => {
    const current = sessionRef.current;
    const document = updateGraphRealSurfaceBounds({ document: current.document, itemId, bounds });
    if (!document) return false;
    pushHistory(current.document, null);
    commitSession({ ...current, document });
    return true;
  }, [commitSession, pushHistory]);

  const undo = useCallback(() => {
    const history = historyRef.current;
    const snapshot = history.undo.at(-1);
    if (!snapshot) return;
    const current = sessionRef.current;
    history.undo = history.undo.slice(0, -1);
    history.redo = [...history.redo, { document: current.document, appearance: current.surface.appearance }];
    history.typingItemId = null;
    activeInputRevisionRef.current = null;
    const restored = restoredGraphDocument(current.document, snapshot.document);
    commitSession(applyAutoView(current, {
      ...current,
      document: restored,
      ...(current.authoring ? { authoring: { piecewiseDrafts: refreshedGraphPiecewiseDrafts(current.authoring.piecewiseDrafts, restored) } } : {}),
      surface: {
        ...current.surface,
        appearance: restoredAppearance(snapshot.appearance, current),
        parameterRevision: graphParameterEnvironmentChanged(current.document, snapshot.document)
          ? current.surface.parameterRevision + 1
          : current.surface.parameterRevision,
      },
    }), true);
    publishHistoryAvailability();
  }, [applyAutoView, commitSession, publishHistoryAvailability]);

  const redo = useCallback(() => {
    const history = historyRef.current;
    const snapshot = history.redo.at(-1);
    if (!snapshot) return;
    const current = sessionRef.current;
    history.redo = history.redo.slice(0, -1);
    history.undo = [...history.undo, { document: current.document, appearance: current.surface.appearance }];
    history.typingItemId = null;
    activeInputRevisionRef.current = null;
    const restored = restoredGraphDocument(current.document, snapshot.document);
    commitSession(applyAutoView(current, {
      ...current,
      document: restored,
      ...(current.authoring ? { authoring: { piecewiseDrafts: refreshedGraphPiecewiseDrafts(current.authoring.piecewiseDrafts, restored) } } : {}),
      surface: {
        ...current.surface,
        appearance: restoredAppearance(snapshot.appearance, current),
        parameterRevision: graphParameterEnvironmentChanged(current.document, snapshot.document)
          ? current.surface.parameterRevision + 1
          : current.surface.parameterRevision,
      },
    }), true);
    publishHistoryAvailability();
  }, [applyAutoView, commitSession, publishHistoryAvailability]);

  /**
   * Saves the view. `firstPictureDrawn`: the live lane has already drawn this very view at the first picture's
   * quality (a wheel zoom that has just ended), so only the polish is still to come. Every way to a view comes through
   * here, so none leads closer than the numbers can tell apart.
   */
  const setViewport = useCallback((wished: GraphViewportV1, firstPictureDrawn = false) => {
    if (!isFiniteGraphViewport(wished)) return;
    const viewport = withinZoomLimit(wished, cssSize);
    const current = sessionRef.current;
    firstPictureDrawnRef.current = firstPictureDrawn ? current.surface.viewportRevision + 1 : null;
    activeInputRevisionRef.current = null;
    commitSession({
      ...current,
      surface: {
        ...current.surface,
        viewport,
        viewportRevision: current.surface.viewportRevision + 1,
      },
    });
  }, [commitSession, cssSize]);

  const {
    addAssumption,
    removeAssumption,
    setComplexValues,
    toggleRail, updateLayout,
    updateAnalyze,
    settleSpace, updateAppearance, updateBranchPresentation, updatePresentation,
    updateComplexView,
    updateGrid,
    updatePaneView,
    updateViewPolicy: commitViewPolicy,
  } = useGraphSessionActions({
    commitSession,
    pushHistory,
    sessionRef,
    workspaceInstanceId: workspaceContext.workspaceInstanceId,
  });
  const updateViewPolicy = useCallback((mode: 'real' | 'complex' | 'both') => {
    markManualView(); commitViewPolicy(mode);
  }, [commitViewPolicy, markManualView]);

  const autoFit = useCallback(() => {
    setViewport(graphAutoFitViewport(results.newest()?.scene.planarScene ?? null));
  }, [results, setViewport]);

  /** A failed or dropped sample leaves no stale picture: the scene is cleared and the status says why. */
  const clearStaleScene = useCallback((label: string, detail?: string) => {
    drawnKey.current = null;
    results.replace(null);
    setSampleResult(null);
    setStatus({ kind: 'error', label, detail });
  }, [results]);

  const runSample = useCallback(async (
    quality: 'preview' | 'settled' | 'polish',
    snapshot: GraphWorkspaceSessionStateV7,
  ) => {
    const width = Math.max(1, Math.round(cssSize.width));
    const height = Math.max(1, Math.round(cssSize.height));
    const items = classifiedGraphItems(snapshot.document);
    requestSequenceRef.current += 1;
    const sequence = requestSequenceRef.current;
    const activeItemId = activeSamplingItemIdRef.current ?? undefined;
    const activeItem = activeItemId
      ? snapshot.document.items.find((item) => item.itemId === activeItemId)
      : undefined;
    const activeParameterSymbol = activeItem?.kind === 'parameter'
      ? activeItem.parameter.symbol
      : undefined;
    const dependentItemIds = activeParameterSymbol
      ? items.filter((item) => graphItemFreeSymbols(item).has(activeParameterSymbol)).map((item) => item.itemId)
      : [];
    if (quality === 'preview') {
      const previous = lastSampleViewRef.current;
      const elapsedSeconds = Math.max(0.016, (Date.now() - previous.at) / 1_000);
      const previousViewport = previous.viewport;
      const viewport = snapshot.surface.viewport;
      const previousCenterX = (previousViewport.xMin + previousViewport.xMax) / 2;
      const previousCenterY = (previousViewport.yMin + previousViewport.yMax) / 2;
      const centerX = (viewport.xMin + viewport.xMax) / 2;
      const centerY = (viewport.yMin + viewport.yMax) / 2;
      currentMovementRef.current = {
        panVelocityX: (centerX - previousCenterX) / (viewport.xMax - viewport.xMin) * width / elapsedSeconds,
        panVelocityY: (centerY - previousCenterY) / (viewport.yMax - viewport.yMin) * height / elapsedSeconds,
        zoomRatio: (viewport.xMax - viewport.xMin) / (previousViewport.xMax - previousViewport.xMin),
      };
      lastSampleViewRef.current = { viewport, at: Date.now() };
    }
    const request: GraphSampleRequestV6 = {
      version: 6,
      requestId: `${workspaceContext.workspaceInstanceId}.sample.${sequence}`,
      workspaceInstanceId: workspaceContextRef.current.workspaceInstanceId,
      documentId: snapshot.document.documentId,
      revisions: {
        scene: sequence,
        mathematics: snapshot.document.mathematicsRevision,
        viewport: snapshot.surface.viewportRevision,
        parameter: snapshot.surface.parameterRevision,
      },
      items,
      parameterEnvironment: graphParameterEnvironment(snapshot.document),
      viewport: snapshot.surface.viewport,
      cssSize: { width, height },
      overlays: { unitCircle: snapshot.surface.grid.unitCircle },
      quality,
      priority: { ...(activeItemId ? { activeItemId } : {}), dependentItemIds },
      movement: currentMovementRef.current,
    };
    const inputRevisionId = buildGraphSampleInputRevisionId(request);
    const sampleKey = JSON.stringify([request.workspaceInstanceId, request.documentId,
      graphSampleInputKeys(request.revisions, width, height).key, request.viewport, request.overlays]);
    const handleFailure = (label: string, detail?: string) => {
      const latest = sessionRef.current;
      if (!mountedRef.current || sequence !== requestSequenceRef.current
        || latest.document.mathematicsRevision !== request.revisions.mathematics
        || latest.surface.viewportRevision !== request.revisions.viewport
        || latest.surface.parameterRevision !== request.revisions.parameter) return;
      if (quality === 'polish' && drawnKey.current === sampleKey && results.newest()) {
        setStatus({ kind: 'warning', label: 'Refinement stopped. Showing the current graph at lower detail.', detail });
      } else clearStaleScene(label, detail);
    };
    activeInputRevisionRef.current = inputRevisionId;
    const statusTimer = quality === GRAPH_FIRST_PICTURE
      ? setTimeout(() => setStatus({ kind: 'sampling', label: 'Drawing…' }), 120)
      : undefined;
    try {
      const envelope = await runGraphSampleWithOoe(request, {
        // A flush or a re-scheduled pass clears the active id while this run is in flight; the run still
        // draws the current input when the document, view and parameters are unchanged and nothing newer started.
        activeInputRevisionId: () => {
          const latest = sessionRef.current;
          const unchanged = sequence === requestSequenceRef.current
            && latest.document.mathematicsRevision === request.revisions.mathematics
            && latest.surface.viewportRevision === request.revisions.viewport
            && latest.surface.parameterRevision === request.revisions.parameter;
          return unchanged ? inputRevisionId : activeInputRevisionRef.current;
        },
        isWorkspaceInstanceOpen: () => mountedRef.current,
        workspaceInstance: workspaceContextRef.current,
      });
      const latest = sessionRef.current;
      const current = mountedRef.current
        && sequence === requestSequenceRef.current
        && latest.document.mathematicsRevision === request.revisions.mathematics
        && latest.surface.viewportRevision === request.revisions.viewport
        && latest.surface.parameterRevision === request.revisions.parameter
        && envelope.ooe.commitAssessment.legality === 'commitAllowed'
        && envelope.payload.status !== 'cancelled';
      if (!current) {
        if (envelope.ooe.releasedBufferBytes === 0) releaseGraphSampleResultBuffers(envelope.payload);
        // Superseded by a newer request: that one will draw. Dropped while still current: the old
        // picture no longer matches the document, so it is cleared rather than left standing.
        const superseded = !mountedRef.current || sequence !== requestSequenceRef.current
          || latest.document.mathematicsRevision !== request.revisions.mathematics
          || latest.surface.viewportRevision !== request.revisions.viewport
          || latest.surface.parameterRevision !== request.revisions.parameter
          // Stopped for newer work waiting behind it (a resize changes no revision), or by a moving
          // slider's live picture; the motion's rest samples the saved values again.
          || (envelope.payload.status === 'cancelled' && (queuedSamplesRef.current.length > 0 || liveMotionRef.current));
        if (!superseded) handleFailure('Graph sampling was cancelled; nothing is drawn until it runs again. Edit or pan to retry.');
        return;
      }
      results.replace(envelope.payload);
      drawnKey.current = sampleKey;
      setSampleResult(envelope.payload);
      const topologyInconclusive = envelope.payload.stopReasons.some(
        (reason) => reason.code === 'region-topology-inconclusive',
      );
      const piecewiseConditionIssue = envelope.payload.stopReasons.some(
        (reason) => reason.detailCode?.startsWith('piecewise-'),
      );
      const reducedItems = envelope.payload.itemEvidence.filter((item) => (
        item.achievedQuality === 'reduced-detail' || item.achievedQuality === 'unresolved'
      ));
      setStatus((reducedItems.length > 0 || envelope.payload.stopReasons.length > 0) && quality !== 'preview'
        ? {
            kind: 'warning',
            label: topologyInconclusive
              ? 'Uncertain region cells were omitted safely.'
              : piecewiseConditionIssue
                ? 'Review the piecewise branch conditions.'
                : reducedItems.some((item) => item.achievedQuality === 'unresolved')
                  ? 'Some items could not be resolved in this view.'
                  : 'Some items are shown with reduced detail at this zoom.',
          }
        : { kind: 'ready', label: 'Ready' });
    } catch (error) {
      const detail = error instanceof Error ? error.message : String(error);
      handleFailure('Graph sampling stopped safely; nothing is drawn until it succeeds. Edit or pan to retry.', detail);
    } finally {
      if (statusTimer) clearTimeout(statusTimer);
    }
  }, [clearStaleScene, cssSize.height, cssSize.width, results, workspaceContext.workspaceInstanceId]);

  const launchSample = useCallback(async (
    quality: 'preview' | 'settled' | 'polish',
    snapshot: GraphWorkspaceSessionStateV7,
  ) => {
    const next = { quality, snapshot, ...graphSampleInputKeys({
      mathematics: snapshot.document.mathematicsRevision,
      viewport: snapshot.surface.viewportRevision,
      parameter: snapshot.surface.parameterRevision,
    }, cssSize.width, cssSize.height) };
    const inFlight = samplingInFlightRef.current;
    if (inFlight) {
      const { queue, supersede } = enqueueGraphSample(queuedSamplesRef.current, inFlight, next);
      queuedSamplesRef.current = queue;
      if (supersede) graphSamplingApplicationHost.supersedeActive();
      return;
    }
    samplingInFlightRef.current = next;
    try {
      await runSample(quality, snapshot);
    } finally {
      samplingInFlightRef.current = null;
      const queued = queuedSamplesRef.current.shift();
      if (queued && mountedRef.current) {
        void launchSampleRef.current(queued.quality, queued.snapshot);
      }
    }
  }, [cssSize.height, cssSize.width, runSample]);
  launchSampleRef.current = launchSample;

  const flushSampling = useCallback(() => {
    const snapshot = sessionRef.current;
    const result = results.newest();
    const currentPolish = result?.quality === 'polish'
      && result.revisions.mathematics === snapshot.document.mathematicsRevision
      && result.revisions.parameter === snapshot.surface.parameterRevision
      && result.revisions.viewport === snapshot.surface.viewportRevision;
    if (currentPolish) { persistSoon(snapshot, true); return; }
    activeInputRevisionRef.current = null;
    void launchSample(GRAPH_FIRST_PICTURE, snapshot);
    void launchSample('polish', snapshot);
    persistSoon(sessionRef.current, true);
  }, [launchSample, persistSoon, results]);

  const samplingMathematicsRevision = session.document.mathematicsRevision;
  const samplingParameterRevision = session.surface.parameterRevision;
  const samplingViewportRevision = session.surface.viewportRevision;

  // Rows whose error message is showing, for the effects below (they must not run again when a message appears).
  const visibleDraftErrorsRef = useRef(visibleDraftErrors);
  useEffect(() => { visibleDraftErrorsRef.current = visibleDraftErrors; }, [visibleDraftErrors]);

  // A saved change is drawn at once: its first picture, then its polish. Nothing waits on a timer, and a newer
  // change stops what an older one still has running (graph-sample-queue).
  useEffect(() => {
    activeInputRevisionRef.current = null;
    const snapshot = sessionRef.current;
    const previous = scheduledRevisionsRef.current;
    const typed = previous.mathematics !== samplingMathematicsRevision;
    // Only the view changed, and the lane has drawn that view already: its first picture is not sampled twice.
    const firstPictureDrawn = !typed && previous.parameter === samplingParameterRevision
      && firstPictureDrawnRef.current === samplingViewportRevision;
    scheduledRevisionsRef.current = {
      mathematics: samplingMathematicsRevision,
      parameter: samplingParameterRevision,
      viewport: samplingViewportRevision,
    };
    // A row that has just become unfinished keeps its last curve until its error message is due; the effect
    // below then draws the graph without it. Every other change is drawn now, also beside rows already in error.
    const halfTyped = typed && snapshot.document.items.some((item) => (
      item.kind === 'invalid-relation-draft' && !visibleDraftErrorsRef.current.has(item.itemId)));
    if (halfTyped) return;
    if (!firstPictureDrawn) void launchSample(GRAPH_FIRST_PICTURE, snapshot);
    void launchSample('polish', snapshot);
  }, [
    launchSample,
    samplingMathematicsRevision,
    samplingParameterRevision,
    samplingViewportRevision,
  ]);

  // The error message of an unfinished row waits for a pause in the typing (a message wait, kept for now).
  useEffect(() => {
    const invalidIds = sessionRef.current.document.items
      .filter((item) => item.kind === 'invalid-relation-draft')
      .map((item) => item.itemId);
    if (invalidIds.every((itemId) => visibleDraftErrorsRef.current.has(itemId))) return undefined;
    const timer = setTimeout(() => {
      const snapshot = sessionRef.current;
      setVisibleDraftErrors(new Set(invalidIds));
      void launchSampleRef.current(GRAPH_FIRST_PICTURE, snapshot);
      void launchSampleRef.current('polish', snapshot);
    }, INVALID_GRACE_MS);
    return () => clearTimeout(timer);
  }, [samplingMathematicsRevision]);

  useEffect(() => {
    sessionRef.current = session;
  }, [session]);

  // After each render: the results it no longer draws are released (the newest is set where it arrives).
  useEffect(() => { results.settle(sampleResult); }, [results, sampleResult]);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      activeInputRevisionRef.current = null;
      queuedSamplesRef.current = [];
      if (persistTimerRef.current) clearTimeout(persistTimerRef.current);
      persistRef.current(sessionRef.current);
      results.dispose();
    };
  }, [results]);

  const isScenePending = sampleResult !== null && (
    sampleResult.revisions.mathematics !== session.document.mathematicsRevision
    || sampleResult.revisions.viewport !== session.surface.viewportRevision
    || sampleResult.revisions.parameter !== session.surface.parameterRevision
  );

  return useMemo(() => ({
    addNote,
    addAssumption,
    addPointSet,
    createPiecewiseDraft, loadExample,
    beginPiecewiseDraft,
    commitPiecewiseDraft,
    autoFit,
    autoViewNotice,
    dismissAutoView,
    blankItemId,
    blurItem,
    canRedo: historyAvailability.canRedo,
    canUndo: historyAvailability.canUndo,
    createParameters,
    editItem,
    endTypingTransaction,
    flushSampling,
    setLiveMotion,
    isScenePending,
    mutatePiecewiseDraft,
    redo,
    reorderItem,
    removeItem,
    removeAssumption,
    removePiecewiseDraft,
    suppressedPiecewiseItems,
    sampleResult,
    selectItem,
    session,
    setActiveSamplingItem,
    setComplexValues,
    setViewport,
    status,
    toggleItem,
    toggleRail, updateLayout,
    undo,
    unresolvedSymbols: unresolvedGraphSymbols(session.document),
    updateGrid,
    settleSpace,
    updateAppearance,
    updateAnalyze,
    updateComplexView,
    updateNote,
    updateParameter,
    updatePaneView,
    updateBranchPresentation, updatePresentation,
    updateSurfaceBounds,
    updateViewPolicy,
    updatePiecewiseDraft,
    visibleDraftErrors,
  }), [
    addNote,
    addAssumption,
    addPointSet,
    createPiecewiseDraft, loadExample,
    beginPiecewiseDraft,
    commitPiecewiseDraft,
    autoFit,
    autoViewNotice,
    dismissAutoView,
    blankItemId,
    blurItem,
    createParameters,
    editItem,
    endTypingTransaction,
    flushSampling,
    setLiveMotion,
    historyAvailability,
    isScenePending,
    mutatePiecewiseDraft,
    redo,
    reorderItem,
    removeItem,
    removeAssumption,
    removePiecewiseDraft,
    suppressedPiecewiseItems,
    sampleResult,
    selectItem,
    session,
    setActiveSamplingItem,
    setComplexValues,
    setViewport,
    status,
    toggleItem,
    toggleRail, updateLayout,
    undo,
    updateGrid,
    settleSpace,
    updateAppearance,
    updateAnalyze,
    updateComplexView,
    updateNote,
    updateParameter,
    updatePaneView,
    updateBranchPresentation, updatePresentation,
    updateSurfaceBounds,
    updateViewPolicy,
    updatePiecewiseDraft,
    visibleDraftErrors,
  ]);
}
