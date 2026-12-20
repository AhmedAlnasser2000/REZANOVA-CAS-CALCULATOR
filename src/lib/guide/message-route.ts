// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { MESSAGE_LINKS, type MessageScope } from './coverage';

/** Folds the differences a copied message can carry: compatibility forms, dashes, spacing and case. */
const fold = (text: string) => text.normalize('NFKC').replace(/[—–−]/gu, '-').replace(/\s+/gu, ' ').trim().toLowerCase();

/**
 * The Guide section that explains a message drawn in the given place. A message built at run time
 * ("1 incompatible History record was removed.") matches the routed text it contains; when several
 * routed texts fit, the longest wins, so a specific message beats a general one.
 */
export function messageRoute(text: string, scope: MessageScope): { article: string; section: string } | undefined {
  const shown = fold(text);
  let best: (typeof MESSAGE_LINKS)[number] | undefined;
  for (const link of MESSAGE_LINKS) {
    if (link[2] !== scope || !shown.includes(fold(link[0]))) continue;
    if (!best || link[0].length > best[0].length) best = link;
  }
  if (!best) return undefined;
  const [article, section] = best[1].split('/');
  return { article, section };
}
