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

// The audit is for maintainers. Each row pairs a user action with its instructions,
// boundary or recovery section and the evidence to revisit when the action changes.
type AuditStatus = 'complete' | 'partial' | 'missing' | 'unavailable';
interface AuditItem {
  status: AuditStatus;
  controls: string;
  instructions: string;
  recovery: string;
  examples: string[];
  evidence: string;
  gap?: string;
}

function reviewed(controls: string, instructions: string, recovery: string, evidence: string, ...examples: string[]): AuditItem {
  return { status:'complete', controls, instructions, recovery, examples, evidence };
}

function partial(controls: string, instructions: string, recovery: string, evidence: string, gap: string, ...examples: string[]): AuditItem {
  return { ...reviewed(controls, instructions, recovery, evidence, ...examples), status:'partial', gap };
}

function missing(controls: string, evidence: string, gap: string): AuditItem {
  return { status:'missing', controls, evidence, gap, instructions:'', recovery:'', examples:[] };
}

const equation = 'NewEquationPage';
const graph = 'GraphWorkspacePage';
const notebook = 'NotebookPage';
const settings = 'SettingsPage';

export const GUIDE_AUDIT = {
  'guide-page': [
    reviewed('Menu, workspace tabs, shortcuts, rename, close', 'welcome/tabs', 'welcome/availability', 'WorkspaceTabs'),
    reviewed('Home, Search, Back, Symbols, bookmarks, reading position and reset', 'welcome/guide', 'offline/updates', 'guide-page.spec'),
    reviewed('Copy Input, Open in New Tab, declaration fields', 'welcome/guide', 'declarations/commands', 'guide-page.spec', 'ordered'),
    partial('Install, offline status, storage, updates', 'offline/install', 'offline/updates', 'useOfflineApp', 'Platform-specific install prompts'),
    reviewed('Touch layers, long press and variants', 'keyboard/touch', 'keyboard/phone-functions', 'phone-layout'),
    reviewed('Slots, paste, cursor movement and grouping', 'keyboard/desktop', 'keyboard/slots', 'EquationRow', 'fraction'),
    reviewed('Fractions, products, powers, labels and decimals', 'notation/grouping', 'notation/powers', 'input-language', 'fraction','radical'),
    reviewed('Log bases, inverse, reciprocal and hyperbolic functions, radians and degrees', 'notation/functions', 'notation/angles', 'bridge/convert', 'sine','logarithm','growth'),
  ],
  'new-equation': [
    reviewed('Math, add, insert, remove, switch row kind, Example', 'algebra-new-equation/rows','algebra-new-equation/edit',equation,'quadratic'),
    reviewed('Solve, Stop, Restart, Solve again, earlier input','algebra-new-equation/again','answer/outdated',equation,'quadratic'),
    reviewed('Real, Complex, Switch to Real','algebra-new-equation/domain','equation-help/real',equation,'imaginary'),
    reviewed('Names, Solve for, Automatic, parameter chips, Readings, Constants','parameters/names','parameters/roles','NamesPanel','coefficient','physical'),
    reviewed('Cases, assumptions, original exclusions','parameters/cases','parameters/zero-coefficient','NewEquationAnswer','assumption','coefficient','exclusion'),
    reviewed('Declaration menu, slash, keyword, row type, where, unit slot','declarations/commands','input-help/constants','EquationRow','ordered'),
    reviewed('var, param, guards, set membership','declarations/var','declarations/sets','bridge/lower','defined','ordered'),
    reviewed('constant, meaning picker, physical meanings','declarations/meaning','input-help/constants','MeaningSlot','physical'),
    reviewed('let, local names and expansion','declarations/substitution','equation-help/expansion','bridge/convert','defined'),
    reviewed('function, sequence and index refusals','declarations/other','equation-help/repair','bridge/lower'),
    reviewed('Polynomial and rational relations, roots and poles','equation-families/polynomial','answer/display','bridge/convert','quadratic','exclusion'),
    reviewed('Absolute value, principal radicals and extraneous roots','equation-families/radicals','equation-families/distance','bridge/convert','absolute','radical'),
    reviewed('Exponential, logarithmic, trigonometric and inverse branches','equation-families/transcendental','equation-families/branches','bridge/convert','logarithm','growth','sine'),
    reviewed('Systems, elimination, tuples and families','systems/system','systems/eliminate',equation,'pair'),
    reviewed('Inequalities, regions, cells and endpoints','systems/interval','systems/region',equation,'closed-interval'),
    reviewed('Logic keys, conjunction, disjunction, negation and quantifiers','logic-rows/syntax','logic-rows/combine','LOGIC_SYMBOLS','positive','witness'),
    reviewed('Exact, Decimal, Both, Copy text and Copy LaTeX','answer/display','answer/residual','NewEquationAnswer','growth'),
    reviewed('Verification, preview, withdrawal, conditions, technical reason','answer/status','answer/checks','NewEquationAnswer','exclusion'),
    reviewed('Problems, counts, row navigation, Explain, hide, Undo, show','equation-help/repair','input-help/repair','ProblemsPanel'),
    reviewed('Retry, unknown selection, syntax and unsupported input','equation-help/names','equation-help/refusal','useBoundProblem'),
    reviewed('Advanced limits, Work and Memory','equation-help/budget','equation-help/limits',equation),
  ],
  graphing: [
    partial('Expressions, notes, point sets, style, visibility, reorder, undo, redo and examples','graph/rows','graph-help/input',graph,'Point-set editing and gallery replacement'),
    reviewed('Parameters, slider range and playback','graph/slider','graph/controls',graph,'parabola'),
    partial('Rail, grid, axes, auto-fit, equal axes, zoom, pan, themes and accessible colors','graph/view','graph-help/bounds','GraphToolbar','Individual axis and grid controls'),
    reviewed('Implicit regions, polar and parametric curves','graph-types/implicit','graph-types/parameter',graph,'circle','rose','path'),
    partial('Piecewise editor, branch conditions and endpoints','graph-types/pieces','graph-help/input',graph,'Checked discontinuous example'),
    partial('Trace, Analyze, badges, markers and search limits','graph-analysis/trace','graph-help/markers',graph,'Marker-by-marker guarantees','poles'),
    partial('Real, Complex, Both, branch cuts, roots and counts','complex/color','complex/sets',graph,'Split pane and contour diagnostics','complex-map'),
    partial('2D, 3D, camera, projection, bounds, height, wireframe, fly and picking','surfaces/camera','graph-help/bounds',graph,'Fly mode keyboard map','wave'),
  ],
  'new-integration': [
    reviewed('Insert Integral, Example, Integrate, Restart and differential','integrate/input','integration-help/syntax','NewIntegrationPage','power'),
    reviewed('Rational and exponential families, unsupported combinations','integrate/scope','integration-help/syntax','NewIntegrationPage','rational','independent'),
    partial('Full and compact formulas, conditions, verification and withdrawal','primitive/local','integration-help/verification','NewIntegrationPage','Reading a full root sum','rational'),
    reviewed('Copy LaTeX, Copy conclusion and export','derivation/export','primitive/check','NewIntegrationPage','non-elementary'),
    partial('Open saved problem and verify current input','derivation/verify','integration-help/verification','NewIntegrationPage','Mismatched file walkthrough'),
    partial('Stop and advanced execution limits','integration-help/limits','integration-help/verification','NewIntegrationPage','Recovery after a cancelled recheck'),
  ],
  notebook: [
    partial('Blank, templates, outline, sections, objects, text, math, evidence and academic blocks','write/structure','write/objects',notebook,'Inspector, reordering and evidence editing'),
    missing('Home ribbon formatting, lists, spacing, styles, undo, redo and find',notebook,'Selection and formatting reference'),
    partial('Layout, Draft, Print, margins, page breaks, running matter, image sizing and captions','write/layout','share/formats',notebook,'Floating placement, crop, wrapping and page references'),
    partial('File, library, autosave, versions, Trash and recovery','library/save','library/recover','useNotebookLibrarySession','Failure and recovery actions'),
    partial('Package, PDF, DOCX and Web','share/formats','library/recover',notebook,'Format-specific fidelity and limitations'),
  ],
  history: [
    partial('Search, workspace filters, timeline, select visible, copy, replay, delete and clear','history/ledger','history/drafts','HistoryPage','Live jobs and selection scope'),
    reviewed('Draft restoration and limits','history/drafts','offline/updates','guide-page.spec'),
  ],
  settings: [
    partial('General, history, output, detailed facts, runtime and offline status','settings/math','offline/updates',settings,'Detailed facts and status fields'),
    reviewed('Display, UI scale, math size, result size, contrast and notation','settings/display','offline/updates',settings),
    partial('Math, digits, scientific notation, power and root previews','settings/math','answer/residual',settings,'Safe flattening preference'),
    partial('Runtime, persistence, autosave, editor restart and reset','settings/runtime','history/drafts',settings,'Autosave modes and intervals'),
    missing('Notebook defaults, object placement, guides, grid, status, saving and versions','NotebookSettingsPanel','Preference-by-preference effects'),
    reviewed('Equation hidden diagnostic rules','equation-help/repair','equation-help/names','ProblemsPanel'),
    partial('Graphing GPU selection and diagnostics','settings/math','graph-help/input','GraphingSettingsPanel','Diagnostics and fallback details'),
    partial('Privacy, history notation, reset and language packs','history/ledger','settings/runtime',settings,'Reset scope and language choice'),
  ],
} satisfies Record<keyof typeof GUIDE_COVERAGE, AuditItem[]>;

export const UNAVAILABLE_GUIDE_ITEMS: AuditItem[] =
  ['Calculate','Table','Matrix','Vector','Trigonometry','Geometry','Statistics'].map(controls => ({
    ...reviewed(controls, 'welcome/availability', 'welcome/tabs', 'WorkspaceTabs'), status:'unavailable',
  }));
