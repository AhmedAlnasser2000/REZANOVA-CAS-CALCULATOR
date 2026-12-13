// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  GraphRendererLifecycleCallbacksV1,
  InteractiveGraph3dRenderer,
  InteractiveGraphFieldRenderer,
} from '../contracts';

export async function createGraphThreeRenderer(
  callbacks: GraphRendererLifecycleCallbacksV1,
): Promise<InteractiveGraph3dRenderer & InteractiveGraphFieldRenderer> {
  const adapter = await import('./three');
  return adapter.createGraphThreeRenderer(callbacks);
}
