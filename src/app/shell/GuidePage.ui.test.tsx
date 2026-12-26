// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  fireEvent,
  render,
  screen,
} from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { createKeyboardContext } from '../../lib/virtual-keyboard/capabilities';
import { getGuideArticle } from '../../lib/guide/content';
import {
  getGuideListEntries,
  getGuideRouteMeta,
} from '../../lib/guide/navigation';
import type { GuideRoute } from '../../types/calculator';
import type { GuideWorkspaceProps } from '../workspaces/GuideWorkspace';
import { GuidePage } from './GuidePage';
import '../../styles/app/shell.css';
import '../../styles/app/guide.css';

const enabledCapabilities = createKeyboardContext('calculate').enabledCapabilities;

function guideProps(route: GuideRoute = { screen: 'home' }): GuideWorkspaceProps {
  return {
    article: route.screen === 'article' ? getGuideArticle(route.articleId) ?? null : null,
    currentSelectionIndex: 0,
    listEntries: getGuideListEntries(route, enabledCapabilities),
    onCopyGuideExample: vi.fn(),
    onOpenGuideRoute: vi.fn(),
    onSetCurrentSelectionIndex: vi.fn(),
    onSetGuideQuery: vi.fn(),
    route,
    routeMeta: getGuideRouteMeta(route),
    searchQuery: route.screen === 'search' || route.screen === 'symbolLookup'
      ? route.query
      : '',
  };
}

describe('GuidePage', () => {
  it('marks the active route and routes page navigation buttons', () => {
    const guide = guideProps({ screen: 'search', query: 'integral' });

    render(<GuidePage guide={guide} />);

    expect(screen.getByTestId('guide-page')).toBeInTheDocument();
    expect(screen.getByTestId('guide-route-search')).toHaveAttribute('aria-current', 'page');
    expect(screen.getByTestId('guide-route-home')).not.toHaveAttribute('aria-current');
    expect(screen.getByTestId('guide-page-main')).toHaveTextContent(/\d+ articles, \d+ subjects, \d+ symbols/u);

    fireEvent.click(screen.getByTestId('guide-route-symbols'));
    expect(guide.onOpenGuideRoute).toHaveBeenCalledWith({
      screen: 'symbolLookup',
      query: '',
    });

    fireEvent.click(screen.getByTestId('guide-route-search'));
    expect(guide.onOpenGuideRoute).toHaveBeenCalledWith({
      screen: 'search',
      query: 'integral',
    });
  });

  it('treats articles as Guide home reference content and preserves entry focus updates', () => {
    const articleGuide = guideProps({ screen: 'article', articleId: 'algebra-new-equation' });
    const { unmount } = render(<GuidePage guide={articleGuide} />);

    expect(screen.getByTestId('guide-route-home')).toHaveAttribute('aria-current', 'page');
    expect(screen.getByRole('heading', { level: 1, name: 'Guide' })).toBeInTheDocument();
    expect(screen.queryByRole('group', { name: 'Groups of symbols' })).not.toBeInTheDocument();

    unmount();

    const homeGuide = guideProps();
    render(<GuidePage guide={homeGuide} />);

    expect(screen.getByTestId('guide-route-home')).toHaveAttribute('aria-current', 'page');
    const firstEntry = screen.getAllByRole('button', { name: /Getting started/ })[0];

    fireEvent.focus(firstEntry);
    expect(homeGuide.onSetCurrentSelectionIndex).toHaveBeenCalledWith(0);
  });

  it('shows New Equation\'s article with a worked example and no retired modes', () => {
    render(<GuidePage guide={guideProps({ screen: 'article', articleId: 'algebra-new-equation' })} />);

    expect(screen.getByTestId('guide-page-main')).toHaveTextContent('Your first solution');
    expect(screen.getByRole('button', { name: 'Copy Input' })).toBeInTheDocument();
    expect(screen.queryByRole('heading', { name: 'Best Modes' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Open in Tool' })).not.toBeInTheDocument();
    expect(screen.queryByTestId('guide-route-modeGuide')).not.toBeInTheDocument();
  });
});
