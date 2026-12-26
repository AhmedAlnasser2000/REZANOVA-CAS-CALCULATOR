// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useSyncExternalStore } from 'react';
import { PHONE_MEDIA_QUERY } from './phone';

/** How a phone is held (APP-FRAME1); `null` on a computer or a tablet. */
export type PhoneLayout = 'upright' | 'sideways' | null;

/**
 * On its side a phone is short and clearly wider than high. The shape decides, not the width: a small phone on its side
 * is 640 px wide, and an upright one gets short when the system's own keyboard takes its half. phone.css uses the same.
 */
export const SIDEWAYS_MEDIA_QUERY = '(pointer: coarse) and (max-height: 640px) and (min-aspect-ratio: 5/4)';

const matches = (query: string) => typeof window !== 'undefined' && Boolean(window.matchMedia?.(query).matches);

export function phoneLayout(): PhoneLayout {
  if (!matches(PHONE_MEDIA_QUERY)) return null;
  return matches(SIDEWAYS_MEDIA_QUERY) ? 'sideways' : 'upright';
}

const subscribe = (changed: () => void) => {
  const lists = [PHONE_MEDIA_QUERY, SIDEWAYS_MEDIA_QUERY].map((query) => window.matchMedia?.(query)).filter((list) => typeof list?.addEventListener === 'function');
  for (const list of lists) list.addEventListener('change', changed);
  return () => { for (const list of lists) list.removeEventListener('change', changed); };
};

/** The layout now, also after the phone is turned. */
export const usePhoneLayout = (): PhoneLayout => useSyncExternalStore(subscribe, phoneLayout, () => null);
