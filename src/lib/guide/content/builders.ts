// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle, GuideExample } from '../../../types/calculator';

export function section(id: string, title: string, ...paragraphs: string[]): GuideArticle['sections'][number] {
  return { id, title, paragraphs };
}

export function example(id: string, title: string, target: GuideExample['target'], explanation: string,
  steps: string[], expected: string, shows: readonly string[]): GuideExample {
  return { id, title, target, explanation, steps, expected, shows };
}

export function why(id: string, title: string, formula: string, ...paragraphs: string[]) {
  return { ...section(id, title, ...paragraphs), depth: 'Why it works' as const, formula };
}

export function deeper(id: string, title: string, ...paragraphs: string[]) {
  return { ...section(id, title, ...paragraphs), depth: 'Go deeper' as const };
}
