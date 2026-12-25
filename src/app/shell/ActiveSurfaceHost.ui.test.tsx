// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import { DEFAULT_SETTINGS } from '../../types/calculator';
import { createWorkspaceInstance } from '../runtime/workspace-instances';
import { ActiveSurfaceHost } from './ActiveSurfaceHost';
import { historyEntryFixture } from '../../test-utils/history-result-document';
import type { ModeId } from '../../types/calculator';
import { createKeyboardContext } from '../../lib/virtual-keyboard/capabilities';
import {
  getGuideListEntries,
  getGuideRouteMeta,
} from '../../lib/guide/navigation';
import type { GuideWorkspaceProps } from '../workspaces/GuideWorkspace';

// The first lazy import of a page's module graph can take seconds on a cold runner, past the 1 s default wait.
const LAZY_PAGE = { timeout: 10_000 };

const modeLabels: Record<ModeId, string> = {
  calculate: 'Calculate',
  equation: 'Equation',
  geometry: 'Geometry',
  guide: 'Guide',
  labs: 'Labs',
  matrix: 'Matrix',
  statistics: 'Statistics',
  table: 'Table',
  trigonometry: 'Trigonometry',
  vector: 'Vector',
};

function guidePageProps(): GuideWorkspaceProps {
  const route = { screen: 'home' } as const;
  const enabledCapabilities = createKeyboardContext('calculate').enabledCapabilities;
  return {
    article: null,
    currentSelectionIndex: 0,
    listEntries: getGuideListEntries(route, enabledCapabilities),
    onCopyGuideExample: vi.fn(),
    onOpenGuideRoute: vi.fn(),
    onSetCurrentSelectionIndex: vi.fn(),
    onSetGuideQuery: vi.fn(),
    route,
    routeMeta: getGuideRouteMeta(route),
    searchQuery: '',
  };
}

function activeSurfaceHostProps() {
  return {
    guide: guidePageProps(),
    history: [],
    modeLabels,
    onCopyResult: vi.fn(),
    onDeleteHistoryEntry: vi.fn(),
    onDeleteSelectedHistoryEntries: vi.fn(),
    onOpenNotebookMathInTool: vi.fn(),
    onPatchSettings: vi.fn(),
    onReplayHistoryEntry: vi.fn(),
    onResetCalculatorMemory: vi.fn(),
    onResetHistory: vi.fn(),
    onOpenSettings: vi.fn(),
    onUpdateGraphSurfaceState: vi.fn(),
    onUpdateNotebookSurfaceState: vi.fn(),
    settings: DEFAULT_SETTINGS,
    symbolicDisplayPrefs: DEFAULT_SETTINGS,
  };
}

describe('ActiveSurfaceHost', () => {
  it('renders Settings as a lazily loaded page surface', async () => {
    render(
      <ActiveSurfaceHost
        {...activeSurfaceHostProps()}
        activeInstance={createWorkspaceInstance('settings', 2)}
      />,
    );

    const pageSurface = await screen.findByTestId('active-surface-page');
    expect(pageSurface).toHaveAttribute('data-surface-kind', 'settings');
    expect(pageSurface).toContainElement(await screen.findByTestId('settings-page', {}, LAZY_PAGE));
  });

  it('opens Settings at Graphing from a 3D graph, and at General the next time (GRAPH-TRUTH1 T2)', async () => {
    const props = activeSurfaceHostProps(); const graph = createWorkspaceInstance('graphing', 3); const settings = createWorkspaceInstance('settings', 4);
    const { rerender } = render(<ActiveSurfaceHost {...props} activeInstance={graph} />);
    fireEvent.click(await screen.findByRole('button', { name: '3D' }, LAZY_PAGE)); fireEvent.click(await screen.findByText('Change controls', {}, LAZY_PAGE)); expect(props.onOpenSettings).toHaveBeenCalledOnce();
    rerender(<ActiveSurfaceHost {...props} activeInstance={settings} />); expect(await screen.findByTestId('graph-controls-settings', {}, LAZY_PAGE)).toBeInTheDocument();
    rerender(<ActiveSurfaceHost {...props} activeInstance={graph} />); rerender(<ActiveSurfaceHost {...props} activeInstance={settings} />);
    await screen.findByTestId('settings-page', {}, LAZY_PAGE); expect(screen.queryByTestId('graph-controls-settings')).toBeNull();
  });

  it('applies page scale and high contrast to page surfaces', async () => {
    render(
      <ActiveSurfaceHost
        {...activeSurfaceHostProps()}
        activeInstance={createWorkspaceInstance('settings', 2)}
        settings={{
          ...DEFAULT_SETTINGS,
          highContrast: true,
          mathScale: 130,
          resultScale: 115,
          uiScale: 150,
        }}
      />,
    );

    const pageSurface = await screen.findByTestId('active-surface-page');
    expect(pageSurface).toHaveClass('is-high-contrast');
    expect(pageSurface.getAttribute('style') ?? '').not.toContain('ui-scale'); // native zoom, never CSS zoom
    expect(pageSurface.getAttribute('style') ?? '').toContain('--math-scale: 1.3');
    expect(pageSurface.getAttribute('style') ?? '').toContain('--result-scale: 1.15');
  });

  it('renders History as a lazily loaded page surface', async () => {
    const onCopyResult = vi.fn();
    render(
      <ActiveSurfaceHost
        {...activeSurfaceHostProps()}
        activeInstance={createWorkspaceInstance('history', 3)}
        onCopyResult={onCopyResult}
        history={[
          historyEntryFixture({
            id: 'history.1',
            inputLatex: 'x+1=2',
            mode: 'equation',
            resultLatex: 'x=1',
            timestamp: '2026-07-01T10:00:00Z',
          }),
        ]}
      />,
    );

    const pageSurface = await screen.findByTestId('active-surface-page');
    expect(pageSurface).toHaveAttribute('data-surface-kind', 'history');
    expect(pageSurface).toContainElement(await screen.findByTestId('history-page', {}, LAZY_PAGE));

    fireEvent.click(screen.getByTestId('history-page-row'));
    fireEvent.click(screen.getByRole('button', { name: 'Copy Result' }));
    expect(onCopyResult).toHaveBeenCalledWith('x=1');
  });

  it('renders Guide as a lazily loaded page surface', async () => {
    render(
      <ActiveSurfaceHost
        {...activeSurfaceHostProps()}
        activeInstance={createWorkspaceInstance('guide-page', 4)}
      />,
    );

    const pageSurface = await screen.findByTestId('active-surface-page');
    expect(pageSurface).toHaveAttribute('data-surface-kind', 'guide');
    expect(pageSurface).toContainElement(await screen.findByTestId('guide-page', {}, LAZY_PAGE));
    expect(await screen.findByTestId('guide-page-main')).toBeInTheDocument();
  });

  it('renders Notebook document tabs as lazily loaded page surfaces', async () => {
    const notebookInstance = createWorkspaceInstance('notebook', 5, {
      idFactory: (kind, order) => `${kind}.${order}`,
    });

    render(
      <ActiveSurfaceHost
        {...activeSurfaceHostProps()}
        activeInstance={notebookInstance}
      />,
    );

    const pageSurface = await screen.findByTestId('active-surface-page');
    expect(pageSurface).toHaveAttribute('data-surface-kind', 'notebook');
    expect(pageSurface).toContainElement(await screen.findByTestId('notebook-page', {}, LAZY_PAGE));
  });
});
