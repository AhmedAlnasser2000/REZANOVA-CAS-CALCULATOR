// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  CapabilityId,
  EquationScreen,
  KeyboardContext,
  ModeId,
} from '../../types/calculator';

export const ACTIVE_CAPABILITIES = [
  'keyboard-foundation',
  'algebra-core',
  'discrete-core',
  'calculus-core',
  'linear-algebra-core',
  'trigonometry-core',
  'statistics-core',
  'geometry-core',
] as const satisfies readonly CapabilityId[];

export function isCapabilityEnabled(
  enabledCapabilities: readonly CapabilityId[],
  capability: CapabilityId,
) {
  return enabledCapabilities.includes(capability);
}

export function createKeyboardContext(
  mode: ModeId,
  equationScreen?: EquationScreen,
): KeyboardContext {
  return {
    mode,
    equationScreen,
    enabledCapabilities: [...ACTIVE_CAPABILITIES],
  };
}
