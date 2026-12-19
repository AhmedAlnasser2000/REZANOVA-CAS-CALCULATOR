// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * A phone (OFFLINE1, docs/architecture/app-shell/offline1-spec.md §6): a coarse primary pointer, with the screen's
 * shorter side at most 640 px, so a phone turned sideways is still a phone. Tablets and touch laptops are not phones.
 * src/styles/app/phone.css uses the same two media queries.
 */
export const PHONE_MEDIA_QUERY = '(pointer: coarse) and (max-width: 640px), (pointer: coarse) and (max-height: 640px)';

type MediaHost = { readonly matchMedia?: (query: string) => { readonly matches: boolean } };

export function isPhone(target: MediaHost | undefined = typeof window === 'undefined' ? undefined : window): boolean {
  return Boolean(target?.matchMedia?.(PHONE_MEDIA_QUERY).matches);
}

/**
 * On a phone MathLive does not open its keyboard by itself on focus: src/lib/virtual-keyboard/phone-keyboard-open.ts
 * opens it when a field is touched (PHONE-KEYBOARD-FIX, user 2026-12-19, replacing OFFLINE1 decision 9's icon-only rule).
 */
export function mathKeyboardPolicy(target?: MediaHost): 'auto' | 'manual' {
  return isPhone(target) ? 'manual' : 'auto';
}

/** A touch screen of any size: a coarse primary pointer (phones and tablets). Its hints talk about fingers. */
export function isTouchScreen(target: MediaHost | undefined = typeof window === 'undefined' ? undefined : window): boolean {
  return Boolean(target?.matchMedia?.('(pointer: coarse)').matches);
}
