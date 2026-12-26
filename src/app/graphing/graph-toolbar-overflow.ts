// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Which Graph toolbar controls fit (GRAPHING-UI1). Every control's natural
// width is measured once, in a hidden row that always shows everything, so
// what the bar shows never changes what is measured: the level below depends
// only on those widths and the bar's width, and cannot flip back and forth.
//
// Levels hide, in order: Theme, Accessible colors, 1:1 and Grid & Axes (into
// the "…" menu), then Auto-Fit and Analyze lose their labels, then the choice
// of how a complex map is drawn moves, and last (small windows) Redo and then Undo.

export const GRAPH_TOOLBAR_LEVELS = 8;

export type GraphToolbarWidths = {
  /** Controls that always stay: the list toggle, the 2D/3D and view switches, an auto-switch notice. */
  fixed: number[];
  /** Undo and Redo. */
  history: number[];
  theme: number;
  colors: number;
  equal: number;
  grid: number;
  autofit: number;
  autofitIcon: number;
  analyze: number;
  analyzeIcon: number;
  /** How a complex map is drawn; 0 while no map is shown. */
  display: number;
  more: number;
  gap: number;
  padding: number;
};

/** The width the bar needs at a level. */
export function graphToolbarRequiredWidth(widths: GraphToolbarWidths, level: number) {
  const items = [...widths.fixed, ...(level >= 8 ? [] : level >= 7 ? widths.history.slice(0, 1) : widths.history),
    level >= 5 ? widths.autofitIcon : widths.autofit,
    level >= 5 ? widths.analyzeIcon : widths.analyze];
  if (level < 1) items.push(widths.theme);
  if (level < 2) items.push(widths.colors);
  if (level < 3) items.push(widths.equal);
  if (level < 4) items.push(widths.grid);
  if (level < 6 && widths.display > 0) items.push(widths.display);
  if (level >= 1) items.push(widths.more);
  return items.reduce((sum, width) => sum + width, 0) + widths.gap * Math.max(0, items.length - 1) + widths.padding;
}

/** The fewest controls hidden so that the bar fits (the last level when nothing fits). */
export function graphToolbarLevel(widths: GraphToolbarWidths, available: number) {
  for (let level = 0; level < GRAPH_TOOLBAR_LEVELS; level += 1) {
    if (graphToolbarRequiredWidth(widths, level) <= available) return level;
  }
  return GRAPH_TOOLBAR_LEVELS;
}
