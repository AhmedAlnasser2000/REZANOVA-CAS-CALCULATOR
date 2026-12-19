// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { GuideExplain } from './GuideExplain';
import { GuideLinkContext } from './guide-link-context';

it('opens the section of a routed message', () => {
  const open = vi.fn();
  render(<GuideLinkContext.Provider value={open}>
    <GuideExplain message="1 incompatible History record was removed." scope="shell" />
  </GuideLinkContext.Provider>);
  fireEvent.click(screen.getByRole('button', {name:'Explain'}));
  expect(open).toHaveBeenCalledWith('history', 'notices');
});

it('draws nothing for an unrouted message or without the Guide', () => {
  const open = vi.fn();
  const { container } = render(<GuideLinkContext.Provider value={open}>
    <GuideExplain message="Nothing routed here" scope="shell" />
  </GuideLinkContext.Provider>);
  expect(container.innerHTML).toBe('');
  const alone = render(<GuideExplain message="Save failed" scope="notebook" />);
  expect(alone.container.innerHTML).toBe('');
});

it('falls back to the top of an article for a message without a route', () => {
  const open = vi.fn();
  render(<GuideLinkContext.Provider value={open}>
    <GuideExplain message="Invalid input" scope="integration" fallbackArticle="integration-help" />
  </GuideLinkContext.Provider>);
  fireEvent.click(screen.getByRole('button', {name:'Explain'}));
  expect(open).toHaveBeenCalledWith('integration-help', undefined);
});
