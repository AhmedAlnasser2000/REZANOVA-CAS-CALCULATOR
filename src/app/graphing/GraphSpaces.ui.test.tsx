// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { useState } from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { GraphRendererPresentationFrame, GraphSpaceV1 } from '../../lib/graphing';
import { choose } from '../../test-utils/choose';
import { GraphSpaceContext } from './graph-space-context';
import { createGraphWorkspaceSessionState, type GraphWorkspaceSessionStateV7 } from './graph-workspace-session';
import GraphWorkspacePage from './GraphWorkspacePage';

// The space of a 3D graph: chosen in the toolbar's Theme list, kept by the graph, remembered for the next one (APP-FRAME1 F3b).

const { renderer } = vi.hoisted(() => ({ renderer: {
  capabilities: { rendererId: 'three-webgl', interactive: true, hitTesting: true, regionFill: true, polarGrid: false, contextRecovery: true, maximumVertices: 350_000 },
  mount: vi.fn(), resize: vi.fn(), setView: vi.fn(), setScene: vi.fn(), setPresentation: vi.fn(), setCamera: vi.fn(), clear: vi.fn(), dispose: vi.fn(),
  hitTest: vi.fn(() => null), getSurfaceGrid: vi.fn(() => null), handleContextRestored: vi.fn(),
} }));
vi.mock('../../lib/graphing', async (importOriginal) => ({ ...(await importOriginal<typeof import('../../lib/graphing')>()), createGraphThreeRenderer: vi.fn(async () => renderer) }));

const workspaceContext = { workspaceInstanceId: 'graphing.2', workspaceInstanceLabel: 'Graphing', workspaceKind: 'graphing', compartmentId: 'graphing' as const, compartmentLabel: 'Graphing' };
const themes = () => screen.getByRole('combobox', { name: 'Graph theme' });
const names = () => { fireEvent.click(themes()); const all = screen.getAllByRole('option').map((option) => option.textContent); fireEvent.keyDown(themes(), { key: 'Escape' }); return all; };
const drawn = () => (vi.mocked(renderer.setPresentation).mock.calls as unknown as Array<[GraphRendererPresentationFrame]>).at(-1)?.[0];

function open(last: GraphSpaceV1, session = createGraphWorkspaceSessionState('graphing.2', 'Graphing')) {
  const saved = { now: session }; const onChoose = vi.fn(); const onHorizonLine = vi.fn();
  const Page = () => {
    const [chosen, setChosen] = useState(last); const [horizonLine, setHorizonLine] = useState(false);
    return <GraphSpaceContext value={{ last: chosen, onChoose: (space) => { onChoose(space); setChosen(space); }, horizonLine, onHorizonLine: (shown) => { onHorizonLine(shown); setHorizonLine(shown); } }}>
      <GraphWorkspacePage onUpdateSession={(next: GraphWorkspaceSessionStateV7) => { saved.now = next; }} session={session} workspaceContext={workspaceContext} />
    </GraphSpaceContext>;
  };
  return { onChoose, onHorizonLine, saved, ...render(<Page />) };
}
const to = async (dimension: '2D' | '3D') => { fireEvent.click(screen.getByRole('button', { name: dimension })); if (dimension === '3D') await waitFor(() => expect(screen.getByTestId('graph-three-viewport')).toHaveAttribute('data-ready', 'true')); };

describe('the spaces of a 3D graph', () => {
  beforeEach(() => vi.clearAllMocks());

  it('opens a new 3D graph in the space chosen last and remembers a new choice', async () => {
    const { onChoose, saved } = open('evening'); expect(saved.now.surface.appearance.space).toBeNull(); await to('3D');
    expect(themes()).toHaveTextContent('Evening'); expect(drawn()).toMatchObject({ space: 'evening' }); await waitFor(() => expect(saved.now.surface.appearance.space).toBe('evening'));
    // Taking the last space is no choice of the person, and nothing to undo.
    expect(onChoose).not.toHaveBeenCalled(); expect(screen.getByRole('button', { name: 'Undo graph edit' })).toBeDisabled();
    choose(themes(), 'day'); expect(onChoose).toHaveBeenCalledExactlyOnceWith('day'); expect(drawn()).toMatchObject({ space: 'day' }); await waitFor(() => expect(saved.now.surface.appearance.space).toBe('day'));
    fireEvent.click(screen.getByRole('button', { name: 'Undo graph edit' })); expect(themes()).toHaveTextContent('Evening');
  });

  it('lists the backgrounds in 2D and the spaces in 3D, and keeps both choices', async () => {
    open('studio'); expect(names()).toEqual(['Technical', 'Paper', 'Aurora', 'Luminous']); choose(themes(), 'paper'); await to('3D');
    expect(names()).toEqual(['Studio', 'Day', 'Evening', 'Dark']); choose(themes(), 'dark'); await to('2D');
    expect(themes()).toHaveTextContent('Paper'); await to('3D'); expect(themes()).toHaveTextContent('Dark');
  });

  it('keeps the space a graph has, whatever was chosen last', async () => {
    const session = createGraphWorkspaceSessionState('graphing.2', 'Graphing'); session.surface.appearance.space = 'dark'; open('day', session); await to('3D'); expect(themes()).toHaveTextContent('Dark');
  });

  it('shows a light line at the horizon of every 3D graph for who asks for it', async () => {
    const theme = document.documentElement.style; theme.setProperty('--paint-graph-space-day-horizon', 'rgb(1, 2, 3)'); theme.setProperty('--paint-graph-space-day-horizon-line', 'rgb(4, 5, 6)');
    const { onHorizonLine } = open('day'); const line = () => screen.queryByRole('checkbox', { name: 'Horizon line' });
    fireEvent.click(screen.getByRole('button', { name: 'Grid & Axes' })); expect(line()).toBeNull(); fireEvent.click(screen.getByRole('button', { name: 'Grid & Axes' })); await to('3D');
    expect(drawn()).toMatchObject({ spaceColors: { horizonLine: false, horizon: 'rgb(1, 2, 3)' } });
    fireEvent.click(screen.getByRole('button', { name: 'Grid & Axes' })); expect(line()).not.toBeChecked(); fireEvent.click(line()!);
    expect(onHorizonLine).toHaveBeenCalledExactlyOnceWith(true); await waitFor(() => expect(drawn()).toMatchObject({ spaceColors: { horizonLine: true, horizon: 'rgb(4, 5, 6)' } })); expect(line()).toBeChecked();
    // A preference of the person, not a change of this graph.
    expect(screen.getByRole('button', { name: 'Undo graph edit' })).toBeDisabled(); theme.removeProperty('--paint-graph-space-day-horizon'); theme.removeProperty('--paint-graph-space-day-horizon-line');
  });
});
