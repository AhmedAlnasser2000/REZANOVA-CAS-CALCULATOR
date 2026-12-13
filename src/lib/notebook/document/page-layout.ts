// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  NotebookHeaderFooterSettings,
  NotebookImagePlacement,
  NotebookLegacyHeaderFooterSettings,
  NotebookPageMarginsPt,
  NotebookPageOrientation,
  NotebookPageSetup,
  NotebookPaperSize,
  NotebookRunningMatterRegions,
} from './types';

export const NOTEBOOK_MIN_WRAPPED_TEXT_COLUMN_PT = 180;
export const NOTEBOOK_IMAGE_WRAP_GAP_PT = 12;
export const NOTEBOOK_MIN_RENDERED_TEXT_COLUMN_PX = 240;
export const NOTEBOOK_IMAGE_WRAP_GAP_PX = 18;

export const NOTEBOOK_PAPER_DIMENSIONS_PT: Record<NotebookPaperSize, {
  width: number;
  height: number;
}> = {
  a4: { width: 595.28, height: 841.89 },
  letter: { width: 612, height: 792 },
  legal: { width: 612, height: 1008 },
};

export const NOTEBOOK_MARGIN_PRESETS_PT = {
  normal: { top: 72, right: 72, bottom: 72, left: 72 },
  narrow: { top: 36, right: 36, bottom: 36, left: 36 },
  moderate: { top: 72, right: 54, bottom: 72, left: 54 },
  wide: { top: 72, right: 144, bottom: 72, left: 144 },
} as const satisfies Record<string, NotebookPageMarginsPt>;

export type NotebookMarginPreset = keyof typeof NOTEBOOK_MARGIN_PRESETS_PT;

export const DEFAULT_NOTEBOOK_PAGE_SETUP: NotebookPageSetup = {
  paperSize: 'a4',
  orientation: 'portrait',
  marginsPt: { ...NOTEBOOK_MARGIN_PRESETS_PT.normal },
};

export const DEFAULT_NOTEBOOK_HEADER_FOOTER_V10: NotebookLegacyHeaderFooterSettings = {
  headerText: '',
  footerText: '',
  differentFirstPage: false,
  pageNumbering: {
    enabled: false,
    position: 'center',
    startAt: 1,
  },
};

export function createEmptyNotebookRunningMatterRegions(): NotebookRunningMatterRegions {
  return {
    left: [{ type: 'paragraph' as const }],
    center: [{ type: 'paragraph' as const }],
    right: [{ type: 'paragraph' as const }],
  };
}

export const DEFAULT_NOTEBOOK_HEADER_FOOTER: NotebookHeaderFooterSettings = {
  defaultHeader: createEmptyNotebookRunningMatterRegions(),
  defaultFooter: createEmptyNotebookRunningMatterRegions(),
  firstPageHeader: createEmptyNotebookRunningMatterRegions(),
  firstPageFooter: createEmptyNotebookRunningMatterRegions(),
  differentFirstPage: false,
  pageNumberStart: 1,
};

export function notebookPageDimensionsPt(
  paperSize: NotebookPaperSize,
  orientation: NotebookPageOrientation,
) {
  const dimensions = NOTEBOOK_PAPER_DIMENSIONS_PT[paperSize];
  return orientation === 'portrait'
    ? dimensions
    : { width: dimensions.height, height: dimensions.width };
}

export function notebookPageGeometry(setup: NotebookPageSetup) {
  const dimensions = notebookPageDimensionsPt(setup.paperSize, setup.orientation);
  return {
    ...dimensions,
    usableWidth: dimensions.width - setup.marginsPt.left - setup.marginsPt.right,
    usableHeight: dimensions.height - setup.marginsPt.top - setup.marginsPt.bottom,
  };
}

export function notebookMarginPreset(
  margins: NotebookPageMarginsPt,
): NotebookMarginPreset | 'custom' {
  const preset = Object.entries(NOTEBOOK_MARGIN_PRESETS_PT).find(([, value]) =>
    value.top === margins.top
    && value.right === margins.right
    && value.bottom === margins.bottom
    && value.left === margins.left);
  return preset?.[0] as NotebookMarginPreset | undefined ?? 'custom';
}

export function notebookEffectiveImagePlacement(
  setup: NotebookPageSetup,
  placement: NotebookImagePlacement = 'normal',
  widthPercent = 100,
  renderedContentWidthPx?: number,
): NotebookImagePlacement {
  if (placement !== 'square-left' && placement !== 'square-right') {
    return placement;
  }
  const clampedWidth = Math.max(10, Math.min(100, widthPercent));
  return clampedWidth <= notebookMaximumWrappedMediaWidthPercent(setup, renderedContentWidthPx)
    ? placement
    : 'normal';
}

export function notebookMaximumWrappedMediaWidthPercent(
  setup: NotebookPageSetup,
  renderedContentWidthPx?: number,
) {
  const { usableWidth } = notebookPageGeometry(setup);
  const physicalMaximum = ((
    usableWidth - NOTEBOOK_MIN_WRAPPED_TEXT_COLUMN_PT - NOTEBOOK_IMAGE_WRAP_GAP_PT
  ) / usableWidth) * 100;
  const renderedMaximum = renderedContentWidthPx === undefined
    ? 100
    : ((
      renderedContentWidthPx
      - NOTEBOOK_MIN_RENDERED_TEXT_COLUMN_PX
      - NOTEBOOK_IMAGE_WRAP_GAP_PX
    ) / renderedContentWidthPx) * 100;
  return Math.max(0, Math.min(100, physicalMaximum, renderedMaximum));
}
