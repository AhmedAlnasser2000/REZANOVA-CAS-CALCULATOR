// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { render } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('mathlive', () => ({
  convertLatexToMarkup: vi.fn((latex: string) => `<span class="ML__base">${latex}</span>`),
}));

describe('MathStatic under Trusted Types', () => {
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

  it('writes its markup through the rezanova-html policy', async () => {
    const { installTrustedTypes } = await import('../lib/security/trusted-types');
    installTrustedTypes();
    const { MathStatic } = await import('./MathStatic');
    const { MathNotationProvider } = await import('./MathNotationContext');
    const { container } = render(
      <MathNotationProvider notationMode="rendered">
        <MathStatic latex="x+1" />
      </MathNotationProvider>,
    );
    expect(container.querySelector('[data-notation-mode="rendered"]')?.innerHTML).toBe('<span class="ML__base">x+1</span>');
    expect(made.filter(([policy]) => policy === 'rezanova-html')).toEqual([['rezanova-html', '<span class="ML__base">x+1</span>']]);
  });
});
