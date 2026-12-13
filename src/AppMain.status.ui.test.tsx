// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { DEFAULT_SETTINGS } from './types/calculator';

describe('AppMain bootstrap status', () => {
  afterEach(() => {
    cleanup();
    vi.resetModules();
    vi.doUnmock('./lib/app-state/tauri');
  });

  it('shows the Equation start page after bootstrap even if background loaders lag', async () => {
    vi.doMock('./lib/app-state/tauri', async () => {
      const actual = await vi.importActual<typeof import('./lib/app-state/tauri')>('./lib/app-state/tauri');

      return {
        ...actual,
        bootApp: vi.fn().mockResolvedValue({
          settings: DEFAULT_SETTINGS,
          historyCount: 0,
          version: 'web-preview',
        }),
        loadHistoryEntriesWithCleanup: vi.fn(() => new Promise<never>(() => {})),
      };
    });

    const { default: AppMain } = await import('./AppMain');
    render(<AppMain />);

    // Equation is the starting workspace (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B).
    await screen.findByTestId('new-equation-page', {}, { timeout: 10_000 });
    await waitFor(() => expect(document.querySelector('.app-shell')).toHaveAttribute('lang', 'en'));
    expect(screen.queryByTestId('main-editor')).not.toBeInTheDocument();
  });
});
