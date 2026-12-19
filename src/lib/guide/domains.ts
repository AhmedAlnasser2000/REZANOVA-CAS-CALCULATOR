// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideDomain, GuideDomainId } from '../../types/calculator';

function chapter(id: GuideDomainId, title: string, summary: string, ...articleIds: string[]): GuideDomain {
  return { id, title, summary, articleIds };
}

// The two reading paths share article IDs. A keyboard key never grants a solver capability.
export const WORKSPACE_CHAPTERS = [
  chapter('start', 'Getting started', 'Open a tab, work on a phone or install the app.', 'welcome', 'keyboard', 'offline'),
  chapter('input', 'Mathematical input', 'Type expressions, name quantities and read symbols.', 'notation', 'keyboard', 'declarations', 'logic-rows', 'input-help'),
  chapter('algebra', 'Equation', 'Solve relations and understand their conditions.', 'algebra-new-equation', 'parameters', 'declarations', 'equation-families', 'systems', 'logic-rows', 'answer'),
  chapter('graphs', 'Graphing', 'Draw curves, explore surfaces and trace a point.', 'graph', 'graph-types', 'graph-analysis', 'complex', 'surfaces'),
  chapter('integrals', 'New Integration', 'Enter an integral, check a primitive and save a derivation.', 'integrate', 'primitive', 'derivation'),
  chapter('notebook', 'Notebook', 'Write, format, lay out, recover and share your work.', 'write', 'format', 'pages', 'library', 'share'),
  chapter('app', 'Settings and History', 'Find earlier work and adjust your display.', 'history', 'settings', 'notebook-settings', 'offline'),
  chapter('help', 'Troubleshooting', 'Find a message and the next step.', 'equation-help', 'graph-help', 'integration-help', 'input-help', 'offline'),
];
export const SUBJECT_CHAPTERS = [
  chapter('functions', 'Algebra and functions', 'What changes as a parameter moves?', 'parameters', 'equation-families', 'graph', 'complex'),
  chapter('logic', 'Logic and sets', 'What does it mean for every point to satisfy a condition?', 'logic-rows', 'systems', 'answer'),
  chapter('geometry', 'Curves and surfaces', 'How many ways can you describe a circle?', 'graph-types', 'graph-analysis', 'surfaces'),
  chapter('calculus', 'Calculus', 'How can differentiation check an integral?', 'integrate', 'primitive', 'derivation'),
];
export const GUIDE_DOMAINS = [...WORKSPACE_CHAPTERS, ...SUBJECT_CHAPTERS];

export function getGuideDomain(domainId: GuideDomainId) {
  return GUIDE_DOMAINS.find(domain => domain.id === domainId);
}
export function getActiveGuideDomains() {
  return GUIDE_DOMAINS;
}
