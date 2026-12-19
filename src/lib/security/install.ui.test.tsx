// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it, vi } from 'vitest';
import { z } from 'zod';

import { installTrustedTypes } from './trusted-types';

vi.mock('./trusted-types', () => ({ installTrustedTypes: vi.fn() }));

it('creates the policies and turns off zod\'s `new Function` probe, at import', async () => {
  expect(z.config().jitless).not.toBe(true);
  await import('./install');
  expect(installTrustedTypes).toHaveBeenCalledTimes(1);
  expect(z.config().jitless).toBe(true);
});
