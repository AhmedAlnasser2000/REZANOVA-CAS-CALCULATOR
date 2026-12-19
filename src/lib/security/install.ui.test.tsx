// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it, vi } from 'vitest';
import { z } from 'zod';

import { freezeObjectPrototype } from './freeze-prototype';
import { installTrustedTypes } from './trusted-types';

vi.mock('./trusted-types', () => ({ installTrustedTypes: vi.fn() }));
// The real freeze would freeze the test runner's own built-in object for every later test in this process.
vi.mock('./freeze-prototype', () => ({ freezeObjectPrototype: vi.fn() }));

it('freezes the built-in object, creates the policies and turns off zod\'s `new Function` probe, at import', async () => {
  expect(z.config().jitless).not.toBe(true);
  await import('./install');
  expect(freezeObjectPrototype).toHaveBeenCalledTimes(1);
  expect(freezeObjectPrototype).toHaveBeenCalledWith();
  expect(installTrustedTypes).toHaveBeenCalledTimes(1);
  expect(z.config().jitless).toBe(true);
});
