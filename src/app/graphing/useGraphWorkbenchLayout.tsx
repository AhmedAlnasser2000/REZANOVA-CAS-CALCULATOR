// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useRef, useState, type CSSProperties } from 'react';
import { GRAPH_RAIL_MAX_WIDTH, GRAPH_RAIL_MIN_WIDTH } from '../../lib/graphing';
import { GraphPaneResizer } from './GraphPaneResizer';
import { useWindowSizeClass } from './graph-size-class';
import { usePhoneLayout } from '../../lib/device/phone-layout';
import type { useGraphWorkspaceController } from './useGraphWorkspaceController';

// The Graph workbench layout (GRAPHING-UI1), by window size class: from
// expanded (840 CSS px) up the expression list is docked beside the graph and
// can be dragged wider; below that it is a drawer over the graph that starts
// closed. The Both view is side by side from medium (600 px) up and stacked,
// Real above Complex, when compact. The list width and both splits are
// remembered in the graph session. Analyze stands beside the graph (APP-FRAME1),
// with a width that is dragged and remembered; only a compact window has it over
// the graph. The lines between the parts are what is dragged.
// On an upright phone, and in any compact window, the list and Analyze are sheets under the graph (GraphSheetTop). On a
// phone's side they stand beside the graph, one at a time, and the list is closed at first.

export const GRAPH_RAIL_DEFAULT_WIDTH = 332;
const ANALYZE_DEFAULT_WIDTH = 380;
/** The widths a session may hold (the contract's). */
const ANALYZE_WIDTHS = [300, 560] as const;
/** What the graph keeps of the window while a panel beside it is dragged wider. */
const GRAPH_LEAST_WIDTH = 320;

type Controller = ReturnType<typeof useGraphWorkspaceController>;

const splitVariables = (prefix: 'both' | 'stack', split: number) => ({
  [`--graph-${prefix}-real`]: `${split}fr`,
  [`--graph-${prefix}-complex`]: `${1 - split}fr`,
}) as Record<string, string>;

/** The Real pane's share for a pointer offset along the panel, kept between a quarter and three quarters. */
const splitAt = (offset: number, size: number) => Math.round(1000 * Math.min(0.75, Math.max(0.25,
  offset / Math.max(1, size)))) / 1000;

export function useGraphWorkbenchLayout(controller: Controller) {
  const { surface } = controller.session;
  const sizeClass = useWindowSizeClass();
  const phone = usePhoneLayout(); const sideways = phone === 'sideways';
  const sheet = !sideways && (sizeClass === 'compact' || phone === 'upright');
  const narrow = !sideways && !sheet && sizeClass === 'medium';
  const stacked = sheet;
  const empty = controller.session.document.items.length === 0;
  // On a phone's side an empty graph opens with its list showing, ready to type (OFFLINE1 decision 20, B).
  const [drawerOpen, setDrawerOpen] = useState(() => sideways && empty);
  const workbenchRef = useRef<HTMLElement>(null);
  const panelRef = useRef<HTMLElement>(null);
  const railWidth = surface.layout?.railWidth ?? GRAPH_RAIL_DEFAULT_WIDTH;
  const bothSplit = surface.layout?.bothSplit ?? 0.5;
  const stackSplit = surface.layout?.bothStackSplit ?? 0.5;
  // Where the list lies over the graph, opening Analyze puts it away: together they would leave a sliver of the graph.
  const [analyzeWasOpen, setAnalyzeWasOpen] = useState(surface.analyzeOpen);
  if (analyzeWasOpen !== surface.analyzeOpen) { setAnalyzeWasOpen(surface.analyzeOpen); if (surface.analyzeOpen && !stacked) setDrawerOpen(false); }
  const byItself = narrow || sideways;
  const railCollapsed = sheet ? false : byItself ? !drawerOpen : surface.expressionRailCollapsed;
  const previewSplit = (prefix: 'both' | 'stack') => (split: number) => {
    for (const [name, value] of Object.entries(splitVariables(prefix, split))) panelRef.current?.style.setProperty(name, value);
  };

  const railResizer = railCollapsed || narrow || sheet || sideways ? null : <GraphPaneResizer
    commit={(width) => controller.updateLayout({ railWidth: width })}
    containerRef={workbenchRef}
    defaultValue={GRAPH_RAIL_DEFAULT_WIDTH}
    label="Resize expression list"
    preview={(width) => workbenchRef.current?.style.setProperty('--graph-rail-width', `${width}px`)}
    toValue={(offset, width) => Math.round(Math.max(GRAPH_RAIL_MIN_WIDTH, Math.min(GRAPH_RAIL_MAX_WIDTH, width / 2, offset)))}
    value={railWidth}
    valueText={`${railWidth} pixels`}
  />;

  const analyzeDocked = !sheet;
  const analyzeResizer = analyzeDocked && !sideways && surface.analyzeOpen ? <GraphPaneResizer
    className="is-analyze"
    commit={(width) => controller.updateAnalyze({ width })}
    containerRef={workbenchRef}
    defaultValue={ANALYZE_DEFAULT_WIDTH}
    label="Resize Analyze panel"
    preview={(width) => workbenchRef.current?.style.setProperty('--graph-analyze-width', `${width}px`)}
    toValue={(offset, width) => Math.round(Math.max(ANALYZE_WIDTHS[0], Math.min(ANALYZE_WIDTHS[1], width - GRAPH_LEAST_WIDTH, width - offset)))}
    value={surface.analyze.width}
    valueText={`${surface.analyze.width} pixels`}
  /> : null;

  const bothDivider = surface.viewPolicy.mode !== 'both' ? null : stacked ? <GraphPaneResizer
    commit={(split) => controller.updateLayout({ bothStackSplit: split })}
    containerRef={panelRef}
    defaultValue={0.5}
    label="Resize Real and Complex panes"
    orientation="horizontal"
    preview={previewSplit('stack')}
    toValue={splitAt}
    value={stackSplit}
    valueText={`Real ${Math.round(stackSplit * 100)} percent`}
  /> : <GraphPaneResizer
    commit={(split) => controller.updateLayout({ bothSplit: split })}
    containerRef={panelRef}
    defaultValue={0.5}
    label="Resize Real and Complex panes"
    preview={previewSplit('both')}
    toValue={splitAt}
    value={bothSplit}
    valueText={`Real ${Math.round(bothSplit * 100)} percent`}
  />;

  return {
    analyzeDocked, analyzeResizer,
    bothDivider,
    panelRef,
    panelClassName: stacked ? ' is-stacked' : '',
    panelStyle: { ...splitVariables('both', bothSplit), ...splitVariables('stack', stackSplit) } as CSSProperties,
    // The empty graph's prompt opens the list on a phone when the list is closed.
    promptOpensRail: sideways && railCollapsed && empty,
    phone,
    railCollapsed,
    railResizer,
    sheet,
    sizeClass,
    toggleRail: byItself ? () => {
      setDrawerOpen(!drawerOpen);
      if (sideways && !drawerOpen && surface.analyzeOpen) controller.updateAnalyze({ open: false });
    } : controller.toggleRail,
    workbenchClassName: `graph-workbench${railCollapsed ? ' is-rail-collapsed' : ''}${narrow ? ' is-rail-drawer' : ''}${
      analyzeDocked && surface.analyzeOpen ? ' is-analyze-docked' : ''}${sheet ? ' is-sheets' : ''}${sideways ? ' is-sideways' : ''}${!narrow && railWidth < 300 ? ' is-rail-narrow' : ''}`,
    workbenchRef,
    // A phone on its side has no line to drag: graphing-sheets.css gives the widths there.
    workbenchStyle: (sideways ? {} : { '--graph-rail-width': `${railWidth}px`, '--graph-analyze-width': `${surface.analyze.width}px` }) as CSSProperties,
  };
}
