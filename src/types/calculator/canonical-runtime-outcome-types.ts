// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ModeId } from './mode-types';
import type { RuntimeAdvisories } from './runtime-policy-types';
import type { CurrentCanonicalRuntimeResult } from './canonical-result-runtime';

export type PromptOutcome = {
  kind: 'prompt';
  title: string;
  message: string;
  targetMode: ModeId;
  carryLatex: string;
  warnings: string[];
  runtimeAdvisories?: RuntimeAdvisories;
};

/** A runtime outcome: a prompt (control flow) or a result with a current (schema 7) canonical document. */
export type CanonicalRuntimeOutcome = CurrentCanonicalRuntimeResult | PromptOutcome;
