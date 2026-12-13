// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphRendererLifecycleCallbacksV1 } from '../../contracts';
import { GraphThreeRenderer } from './renderer';

export function createGraphThreeRenderer(callbacks: GraphRendererLifecycleCallbacksV1) {
  return new GraphThreeRenderer(callbacks);
}
