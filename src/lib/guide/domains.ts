// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CapabilityId, GuideDomain, GuideDomainId } from '../../types/calculator';

export const GUIDE_DOMAIN_CAPABILITY: Record<GuideDomainId, CapabilityId> = {
  algebra: 'algebra-core',
};

/** Guide's browsable domains: Algebra holds New Equation's article (OLD-CODE-REMOVAL removed the others' articles). */
export const GUIDE_DOMAINS: GuideDomain[] = [
  {
    id: 'algebra',
    title: 'Algebra',
    summary: 'Equations, inequalities and systems, solved exactly in the Equation workspace.',
    articleIds: ['algebra-new-equation'],
  },
];

export function getGuideDomain(domainId: GuideDomainId) {
  return GUIDE_DOMAINS.find((domain) => domain.id === domainId);
}

export function getActiveGuideDomains(enabledCapabilities: readonly CapabilityId[]) {
  return GUIDE_DOMAINS.filter((domain) =>
    enabledCapabilities.includes(GUIDE_DOMAIN_CAPABILITY[domain.id]));
}
