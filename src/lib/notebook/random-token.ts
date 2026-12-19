// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

type RandomSource = {
  randomUUID?: () => string;
  getRandomValues: (bytes: Uint8Array<ArrayBuffer>) => Uint8Array<ArrayBuffer>;
};

/**
 * A token no two calls share, for the identities of documents, snapshots and export jobs. It comes from the
 * platform's cryptographic generator: `randomUUID` where the page is served securely, and otherwise 16 bytes of
 * `getRandomValues`, which every page has. Never `Math.random`, whose values repeat too easily to name a document.
 */
export function randomToken(source: RandomSource = globalThis.crypto): string {
  if (typeof source.randomUUID === 'function') return source.randomUUID();
  const bytes = source.getRandomValues(new Uint8Array(16));
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
}
