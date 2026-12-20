// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { DEFAULT_LAUNCHER_CATEGORIES } from '../../types/calculator';
import {
  isLauncherEntryAvailable,
  unavailableModeNotice,
  UNAVAILABLE_WORKSPACE_SIGN,
} from './availability';

describe('workspace availability', () => {
  it('opens only Equation and New Integration from the launcher', () => {
    const available = DEFAULT_LAUNCHER_CATEGORIES
      .flatMap((category) => category.entries)
      .filter((entry) => isLauncherEntryAvailable(entry))
      .map((entry) => entry.id)
      .sort();
    expect(available).toEqual(['new-equation', 'new-integration']);
  });

  it('names the refused workspace in its notice', () => {
    expect(unavailableModeNotice('Calculate')).toBe(`Calculate: ${UNAVAILABLE_WORKSPACE_SIGN}`);
  });
});
