// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Integration PORT4 G1: the early answer's presentation. The engine hands over the unchecked answer's primary part
// (the schema-7 `primary` of the document it is about to check); the page presents it as TypeScript's service did
// before the switch to Rust (service.ts, `onCandidate`), with the same presentation functions.
import type { CanonicalResultDocument } from '../../../types/calculator/canonical-result-current';
import { presentIntegrationCandidate } from '../../result-contract/integration-presentation';
import type { IntegrationPreview } from './types';

/** The early answer's presentation, or undefined when the primary part has no formula to show. */
export function previewPresentation(primary: CanonicalResultDocument['primary']): IntegrationPreview['presentation'] | undefined {
  const shown = presentIntegrationCandidate(primary);
  if (shown === undefined) return undefined;
  const full = shown.expanded();
  return {compact: shown.compact, full, copy: shown.copy(), negative: !!shown.negative, terms: shown.terms,
    conditions: shown.conditions, originals: shown.originals,
    ...(shown.generatorDefinition ? {generatorDefinition: shown.generatorDefinition} : {}),
    ...(shown.fallbackDefinition ? {fallbackDefinition: shown.fallbackDefinition} : {}),
    ...(shown.expansionUnavailable() ? {expansionUnavailable: shown.expansionUnavailable()} : {})};
}
