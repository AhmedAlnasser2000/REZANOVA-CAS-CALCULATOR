// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle, GuideExample } from '../../../types/calculator';

export function section(id: string, title: string, ...paragraphs: string[]): GuideArticle['sections'][number] {
  return { id, title, paragraphs };
}

export function example(id: string, title: string, target: GuideExample['target'], explanation: string,
  steps: string[], expected: string): GuideExample {
  return { id, title, target, explanation, steps, expected };
}
