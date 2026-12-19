// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

describe('reading a formula from clipboard HTML under Trusted Types', () => {
  const made: Array<[policy: string, text: string]> = [];

  beforeEach(() => {
    vi.resetModules();
    made.length = 0;
    vi.stubGlobal('trustedTypes', {
      createPolicy: (name: string, rules: { createHTML?: (text: string) => string }) => ({
        createHTML: (text: string) => {
          made.push([name, text]);
          return rules.createHTML!(text);
        },
        createScriptURL: (text: string) => text,
      }),
    });
  });
  afterEach(() => vi.unstubAllGlobals());

  it('parses inertly, through its own policy, and still finds the formula beside what a browser adds', async () => {
    const { installTrustedTypes } = await import('../security/trusted-types');
    installTrustedTypes();
    const { buildMathClipboardHtml, createMathClipboardEnvelope, parseMathClipboardHtml } = await import('./envelope');
    const created = createMathClipboardEnvelope({
      canonicalLatex: 'x^2',
      metadata: { surface: 'display', mode: 'equation' },
    });
    if (!created.ok) throw new Error('the test envelope should be valid');
    const pasted = `<meta charset="utf-8"><script>window.__pwned = 1</script>${buildMathClipboardHtml(created.serialized, 'x²')}`;

    const result = parseMathClipboardHtml(pasted);

    expect(result.ok).toBe(true);
    expect(made).toEqual([['rezanova-inert', pasted]]);
    expect((window as unknown as { __pwned?: number }).__pwned).toBeUndefined();
  });
});
