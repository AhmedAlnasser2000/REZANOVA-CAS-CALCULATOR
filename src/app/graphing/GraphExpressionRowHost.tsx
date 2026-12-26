// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { memo, type RefObject } from 'react';
import type { GraphItemSpecV1, GraphPiecewiseConditionEvidenceV1, GraphViewportV1 } from '../../lib/graphing';
import { GraphExpressionRow, type GraphExpressionRowProps } from './GraphExpressionRow';
import { complexValuesOn } from './graph-document';
import type { GraphPiecewiseAuthoringDraftV1 } from './graph-workspace-session';
import type { useGraphWorkspaceController } from './useGraphWorkspaceController';

type GraphWorkspaceController = ReturnType<typeof useGraphWorkspaceController>;

/** A row that edits no surface needs no view; it is given this one, which never changes. */
const NO_VIEW: GraphViewportV1 = { coordinateSystem: 'cartesian', xMin: -1, xMax: 1, yMin: -1, yMax: 1 };

/**
 * One expression row of the page. It renders again only when its own data changes (its item, its error,
 * its warning, its piecewise draft and evidence, the appearance; for a surface row, the view), not on every
 * saved change of the graph: a page with many rows pays for a pan's end or a keystroke in one row, not in all.
 * Its actions reach the controller through a ref, so they are always the newest without being props.
 */
export const GraphExpressionRowHost = memo(function GraphExpressionRowHost({
  appearance, controllerRef, errorVisible, item, itemId, onFocusNextRow, onNeedsRoom, onPromote, piecewiseDraft, piecewiseEvidence,
  runtimeWarning, surfaceViewport,
}: {
  appearance: GraphExpressionRowProps['appearance'];
  controllerRef: RefObject<GraphWorkspaceController>;
  errorVisible: boolean;
  item: GraphItemSpecV1 | null;
  itemId: string;
  /** Moves the focus to the row below (Enter). The same function for every row and every render. */
  onFocusNextRow: (itemId: string) => void;
  /** Something opened inside the row. The same function for every row and render. */
  onNeedsRoom: () => void;
  /** The empty last row got its first character and becomes an item. The same function for every row and render. */
  onPromote: (itemId: string) => void;
  piecewiseDraft: GraphPiecewiseAuthoringDraftV1 | undefined;
  piecewiseEvidence: GraphPiecewiseConditionEvidenceV1 | null;
  runtimeWarning: string | undefined;
  /** The saved view, for a row that edits a surface's bounds; left out for every other row. */
  surfaceViewport: GraphViewportV1 | undefined;
}) {
  const controller = () => controllerRef.current;
  const piecewise = item?.kind === 'piecewise';
  return (
    <GraphExpressionRow
      appearance={appearance}
      errorVisible={errorVisible}
      item={item}
      itemId={itemId}
      onNeedsRoom={onNeedsRoom}
      onBlur={() => {
        if (item) controller().blurItem(itemId);
        controller().flushSampling();
      }}
      onChange={(latex) => {
        if (!item && latex.trim()) onPromote(itemId);
        controller().editItem(itemId, latex);
      }}
      onDelete={item ? () => controller().removeItem(itemId) : undefined}
      onBeginPiecewiseDraft={piecewise ? () => { controller().beginPiecewiseDraft(itemId); } : undefined}
      onCancelPiecewiseDraft={piecewise ? () => controller().removePiecewiseDraft(itemId) : undefined}
      onChangePiecewiseDraft={piecewise
        ? (branchId, field, value) => { controller().updatePiecewiseDraft({ itemId, branchId, field, value }); }
        : undefined}
      onCommitPiecewiseDraft={piecewise ? () => controller().commitPiecewiseDraft(itemId) : undefined}
      onMutatePiecewiseDraft={piecewise ? (edit) => controller().mutatePiecewiseDraft({ itemId, ...edit }) : undefined}
      onUpdateBranchPresentation={piecewise
        ? (branchKey, presentation) => { controller().updateBranchPresentation(itemId, branchKey, presentation); }
        : undefined}
      piecewiseEvidence={piecewise ? piecewiseEvidence : null}
      onSettleParameter={item?.kind === 'parameter'
        ? () => {
            controller().endTypingTransaction();
            controller().flushSampling();
          }
        : undefined}
      onSubmit={() => {
        controller().endTypingTransaction();
        controller().flushSampling();
        onFocusNextRow(itemId);
      }}
      onToggle={item ? () => controller().toggleItem(itemId) : undefined}
      onToggleComplexValues={item?.kind === 'relation' && item.relation.kind === 'explicit-y'
        ? () => controller().setComplexValues(itemId, !complexValuesOn(item)) : undefined}
      onUpdatePresentation={item && 'presentation' in item
        ? (presentation) => { controller().updatePresentation(itemId, presentation); }
        : undefined}
      onUpdateParameter={item?.kind === 'parameter' ? (values) => controller().updateParameter(itemId, values) : undefined}
      runtimeWarning={runtimeWarning}
      piecewiseDraft={piecewiseDraft}
      viewport={surfaceViewport ?? NO_VIEW}
      onUpdateSurfaceBounds={item?.kind === 'relation' && item.relation.kind === 'real-surface'
        ? (bounds) => controller().updateSurfaceBounds(itemId, bounds) : undefined}
    />
  );
});
