// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it, vi } from 'vitest';
import { randomToken } from './random-token';

describe('randomToken', () => {
  it('is the platform UUID where there is one', () => {
    expect(randomToken({ randomUUID: () => '11111111-2222-4333-8444-555555555555', getRandomValues: (bytes) => bytes })).toBe('11111111-2222-4333-8444-555555555555');
    expect(randomToken()).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/u);
  });

  it('without randomUUID (a page not served securely) takes 16 bytes from the same generator, never Math.random', () => {
    const weak = vi.spyOn(Math, 'random');
    const token = randomToken({ getRandomValues: (bytes) => { bytes.set(Uint8Array.from({ length: bytes.length }, (_, index) => index * 17)); return bytes; } });
    expect(token).toBe('00112233445566778899aabbccddeeff');
    expect(new Set(Array.from({ length: 50 }, () => randomToken({ getRandomValues: (bytes) => globalThis.crypto.getRandomValues(bytes) }))).size).toBe(50);
    expect(weak).not.toHaveBeenCalled();
    weak.mockRestore();
  });
});
