// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { handOverPendingWork, onHandOver, onPartHandOver } from './pending-work';

it('asks the parts of a page before the page, whichever came first, until they stop', () => {
  const asked: string[] = []; const stopPage = onHandOver(() => { asked.push('page'); }); const stopPart = onPartHandOver(() => { asked.push('part'); });
  handOverPendingWork(); expect(asked).toEqual(['part', 'page']);
  stopPart(); handOverPendingWork(); expect(asked).toEqual(['part', 'page', 'page']); stopPage(); handOverPendingWork(); expect(asked).toHaveLength(3);
});
