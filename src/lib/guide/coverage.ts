// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Review this inventory against the workspace menus and diagnostics when a capability changes.
// The keys here are stable. Display prose belongs in the English articles.

export const GUIDE_COVERAGE = {
  'guide-page': { navigation:'welcome/guide', symbols:'notation/functions', keyboard:'keyboard/touch', installation:'offline/install', updates:'offline/updates' },
  'new-equation': {
    solve:'algebra-new-equation/rows', readings:'input-help/names', declarations:'declarations/var', meaning:'declarations/constant', signatures:'declarations/other',
    domains:'algebra-new-equation/domain', assumptions:'parameters/cases', targets:'parameters/names',
    polynomials:'equation-families/polynomial', radicals:'equation-families/radicals', transcendental:'equation-families/transcendental',
    tuples:'systems/system', regions:'systems/interval', quantifiers:'logic-rows/syntax', verification:'answer/status', display:'answer/display',
    recovery:'equation-help/names', order:'equation-help/real', limits:'equation-help/limits',
  },
  'graphing': {
    expressions:'graph/rows', parameters:'graph/slider', playback:'graph/controls', viewport:'graph/view', sets:'graph-types/implicit',
    polar:'graph-types/parameter', piecewise:'graph-types/pieces', trace:'graph-analysis/trace', proof:'graph-analysis/badges',
    mapping:'complex/color', roots:'complex/sets', surfaces:'surfaces/camera', input:'graph-help/input', bounds:'graph-help/bounds', markers:'graph-help/markers',
  },
  'new-integration': {
    integrals:'integrate/input', families:'integrate/scope', compact:'primitive/local', check:'primitive/check',
    export:'derivation/export', verify:'derivation/verify', syntax:'integration-help/syntax', limits:'integration-help/limits', withdrawal:'integration-help/verification',
  },
  notebook:{ authoring:'write/structure', page:'write/layout', save:'library/save', recovery:'library/recover', export:'share/formats' },
  history:{ ledger:'history/ledger', drafts:'history/drafts' },
  settings:{ display:'settings/display', math:'settings/math', runtime:'settings/runtime' },
} as const;

export const MESSAGE_LINKS = [
  ['Choose an unknown to solve for.', GUIDE_COVERAGE['new-equation'].recovery],
  ['Inequalities need real numbers.', GUIDE_COVERAGE['new-equation'].order],
  ['Bounds must be finite, with each minimum below its maximum.', GUIDE_COVERAGE.graphing.bounds],
  ['Unsupported structure', GUIDE_COVERAGE['new-integration'].syntax],
  ['Execution limit reached', GUIDE_COVERAGE['new-integration'].limits],
  ['Verification failed', GUIDE_COVERAGE['new-integration'].withdrawal],
  ['Unavailable: being rebuilt', 'welcome/availability'],
] as const;
