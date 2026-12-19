// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useContext } from 'react';
import type { MessageScope } from '../../lib/guide/coverage';
import { messageRoute } from '../../lib/guide/message-route';
import { GuideLink } from './GuideLink';
import { GuideLinkContext } from './guide-link-context';

/**
 * The Explain link drawn beside a message the Guide explains. A message without a route gets nothing,
 * or the top of `fallbackArticle` when one is given; nothing is drawn where the Guide cannot open.
 */
export function GuideExplain({ message, scope, fallbackArticle }: { message: string; scope: MessageScope; fallbackArticle?: string }) {
  const open = useContext(GuideLinkContext);
  const route = messageRoute(message, scope) ?? (fallbackArticle ? { article: fallbackArticle, section: undefined } : undefined);
  return open && route ? <span className="guide-explain"><GuideLink article={route.article} section={route.section} label="Explain" className="guide-explain-link" /></span> : null;
}
