// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Safari (macOS or iOS), not another browser built on WebKit. */
export function isSafari(userAgent: string): boolean {
  return /Safari\//u.test(userAgent) && !/(Chrome|Chromium|CriOS|FxiOS|EdgiOS|Edg|OPR|SamsungBrowser|Android)\//u.test(userAgent);
}

/** Safari's major version from its user agent ("Version/17.4 Safari/…"), or null. */
export function safariMajorVersion(userAgent: string): number | null {
  const match = /Version\/(\d+)/u.exec(userAgent);
  return match ? Number(match[1]) : null;
}

/** iPhone or iPad (iPadOS reports itself as a Mac with touch). */
export function isAppleMobile(target: { readonly userAgent: string; readonly platform?: string; readonly maxTouchPoints?: number }): boolean {
  return /iPhone|iPad|iPod/u.test(target.userAgent) || (target.platform === 'MacIntel' && (target.maxTouchPoints ?? 0) > 1);
}

/**
 * iOS Safari zooms the page into any focused field whose text is under 16 px, and it stays zoomed. On iPhone and iPad
 * only, `maximum-scale=1` stops that, while people can still pinch-zoom the page (iOS ignores the limit for pinches).
 * Android keeps the plain viewport, where the limit would block pinch zoom. OFFLINE1 phone pass.
 */
export function keepIosFromZoomingIntoFields(
  doc: Pick<Document, 'querySelector'>,
  nav: { readonly userAgent: string; readonly platform?: string; readonly maxTouchPoints?: number },
): void {
  if (!isAppleMobile(nav)) return;
  const meta = doc.querySelector('meta[name="viewport"]');
  const content = meta?.getAttribute('content');
  if (!meta || !content || /maximum-scale/u.test(content)) return;
  meta.setAttribute('content', `${content}, maximum-scale=1`);
}
