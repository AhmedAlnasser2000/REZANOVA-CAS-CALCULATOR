// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { memo } from 'react';
import { render } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { useMathNotation } from '../lib/display/math-notation-context';
import { MathNotationProvider } from './MathNotationContext';

it('draws the formulas again only when the notation changes, not at every render of the app', () => {
  const drawn = vi.fn();
  const Formula = memo(function Formula() { drawn(useMathNotation().notationMode); return null; });
  const app = (mode: 'rendered' | 'latex') => <MathNotationProvider notationMode={mode}><Formula /></MathNotationProvider>;
  const view = render(app('rendered'));
  view.rerender(app('rendered'));
  expect(drawn).toHaveBeenCalledTimes(1);
  view.rerender(app('latex'));
  expect(drawn).toHaveBeenLastCalledWith('latex');
});
