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
    expressions:'graph/rows', points:'graph/point-edit', styles:'graph/style', grid:'graph/grid', gallery:'graph/gallery', parameters:'graph/slider', playback:'graph/controls', viewport:'graph/view', sets:'graph-types/implicit',
    polar:'graph-types/parameter', piecewise:'graph-types/pieces', trace:'graph-analysis/trace', proof:'graph-analysis/badges',
    mapping:'complex/color', components:'complex/views', roots:'complex/sets', counts:'complex/counts', surfaces:'surfaces/camera', surfaceDomain:'surfaces/domain', threeControls:'graph-3d-controls/mouse', threePoint:'graph-3d-controls/read', threeKeys:'graph-3d-controls/keys', threeWalk:'graph-3d-controls/walk', threeTouch:'graph-3d-controls/touch', threeChange:'graph-3d-controls/change', graphics:'graph-help/graphics', input:'graph-help/input', bounds:'graph-help/bounds', markers:'graph-help/markers',
  },
  'new-integration': {
    integrals:'integrate/input', families:'integrate/scope', compact:'primitive/local', check:'primitive/check',
    export:'derivation/export', files:'derivation/walkthrough', preparation:'derivation/preparation', verify:'derivation/verify', syntax:'integration-help/syntax', limits:'integration-help/limits', verificationFailure:'integration-help/verification',
  },
  notebook:{
    authoring:'write/structure', inspector:'write/inspector', order:'write/reorder', mathTools:'write/math-tools',
    formatting:'format/font', lists:'format/lists', page:'write/layout', pageSetup:'pages/setup', runningMatter:'pages/running',
    pictures:'pages/pictures', floating:'pages/floating', save:'library/save', recovery:'library/recover',
    versions:'library/versions', failures:'library/failures', export:'share/formats', report:'share/report',
  },
  history:{ ledger:'history/ledger', drafts:'history/drafts', filters:'history/filters', selection:'history/select', notices:'history/notices' },
  settings:{
    display:'settings/display', math:'settings/math', runtime:'settings/runtime', frozen:'settings/frozen', general:'settings/general',
    roots:'settings/roots', memory:'settings/memory', privacy:'settings/privacy', language:'settings/language',
    graphing:'graph-3d-controls/sets', notebook:'notebook-settings/view', notebookPending:'notebook-settings/pending',
  },
} as const;

/**
 * The messages the Guide explains, and the section for each. A reader who types one into the Guide's search finds that
 * section. One text can mean different things in two workspaces, so it can stand here twice.
 */
export const EXPLAINED_MESSAGES = [
  ['Choose an unknown to solve for.', GUIDE_COVERAGE['new-equation'].recovery],
  ['Inequalities need real numbers.', GUIDE_COVERAGE['new-equation'].order],
  ['Bounds must be finite, with each minimum below its maximum.', GUIDE_COVERAGE.graphing.bounds],
  ['Unsupported structure', GUIDE_COVERAGE['new-integration'].syntax],
  ['Execution limit reached', GUIDE_COVERAGE['new-integration'].limits],
  ['Verification failed', GUIDE_COVERAGE['new-integration'].verificationFailure],
  ['Verification failed', GUIDE_COVERAGE['new-equation'].verification],
  ['Solved, but too large to show', 'equation-help/too-large'],
  ['Marker search stopped at its time limit', 'graph-analysis/trace-keys'],
  ['Complete piecewise branches', 'graph-help/pending'],
  ['A cut may still be present.', 'complex/counts'],
  ['Artifact exceeds 16 MiB.', 'derivation/walkthrough'],
  ['Saved-file preparation was stopped.', 'derivation/preparation'],
  ['verification-failed: saved integrand differs from current problem', 'derivation/walkthrough'],
  ['Unavailable: being rebuilt', 'welcome/availability'],
  ['Select only prose or only list items to change indentation', GUIDE_COVERAGE.notebook.lists],
  ['Running matter exceeds the current margin band. Content is preserved.', GUIDE_COVERAGE.notebook.runningMatter],
  ['Choose a PNG, JPEG, WebP, or safe SVG image.', GUIDE_COVERAGE.notebook.pictures],
  ['Notebook raster image exceeds the 100 megapixel safety limit.', GUIDE_COVERAGE.notebook.pictures],
  ['Save failed', GUIDE_COVERAGE.notebook.failures],
  ['Notebook record needs recovery', GUIDE_COVERAGE.notebook.failures],
  ['Local Notebook storage is unavailable', GUIDE_COVERAGE.notebook.failures],
  ['Update REZANOVA to open this Notebook', GUIDE_COVERAGE.notebook.failures],
  ['Unsupported early Notebook format', GUIDE_COVERAGE.notebook.failures],
  ['Portable Notebook packages are available in the desktop app', 'share/package'],
  ['History was cleared when Equation was upgraded.', GUIDE_COVERAGE.history.notices],
  ['incompatible History records were removed.', GUIDE_COVERAGE.history.notices],
  ['incompatible History record was removed.', GUIDE_COVERAGE.history.notices],
  ['Editor crashed.', GUIDE_COVERAGE.settings.runtime],
  ['REZANOVA has stopped answering', GUIDE_COVERAGE.settings.frozen],
] as const satisfies readonly (readonly [message: string, path: string])[];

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

/** GUIDE7 checked every row's controls on screen (census) and in the source (scan), and ran every example in Chromium. */
const guide7Checks = 'guide7 census, scan and examples';
/** GUIDE8 drew these rows' graph examples as pictures checked against Graphing, and runs the parabola live in its article. */
const guide8Pictures = 'guide8 pictures';
const guide8Live = 'guide8 live example';

function reviewed(controls: string, instructions: string, recovery: string, evidence: string, ...examples: string[]): AuditItem {
  return { status:'complete', controls, instructions, recovery, examples, evidence: `${evidence}, ${guide7Checks}` };
}

function partial(controls: string, instructions: string, recovery: string, evidence: string, gap: string, ...examples: string[]): AuditItem {
  return { ...reviewed(controls, instructions, recovery, evidence, ...examples), status:'partial', gap };
}

const equation = 'NewEquationPage';
const graph = 'GraphWorkspacePage';
const notebook = 'NotebookPage';
const settings = 'SettingsPage';
// GUIDE6 was written against source, unit and component tests. These rows become complete when the owner's
// browser run of e2e/guide6.spec.ts, and for desktop-only controls his desktop-app check, are recorded.
/** guide6.spec ran in Chromium on 2026-12-19 (GUIDE6 close); desktop-only controls still need the desktop app. */
const browserRun = 'guide6.spec';
const desktopCheck = 'Desktop-app check of desktop-only controls pending (owner)';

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
    reviewed('Cases, assumptions, original exclusions','parameters/cases','parameters/zero-coefficient','NewEquationAnswer','assumption','coefficient','circle-cases','exclusion'),
    reviewed('Conditions written as the sign of an expression in the letters','parameters/signs','parameters/cases','NewEquationAnswer','cubic-signs'),
    reviewed('Declaration menu, slash, keyword, row type, where, unit slot','declarations/commands','input-help/constants','EquationRow','ordered'),
    reviewed('var, param, guards, set membership','declarations/var','declarations/sets','bridge/lower','defined','ordered'),
    reviewed('constant, meaning picker, physical meanings','declarations/meaning','input-help/constants','MeaningSlot','physical'),
    reviewed('let, local names and expansion','declarations/substitution','equation-help/expansion','bridge/convert','defined'),
    reviewed('function, sequence and index refusals','declarations/other','equation-help/repair','bridge/lower'),
    reviewed('Polynomial and rational relations, roots and poles','equation-families/polynomial','answer/display','bridge/convert','quadratic','exclusion'),
    reviewed('Absolute value, principal radicals and extraneous roots','equation-families/radicals','equation-families/distance','bridge/convert','absolute','radical'),
    reviewed('Exponential, logarithmic, trigonometric and inverse branches','equation-families/transcendental','equation-families/branches','bridge/convert','logarithm','growth','sine'),
    reviewed('Constants beside letters, e as Euler’s number','equation-families/constants','answer/outdated','bridge/convert','circle-area'),
    reviewed('Systems, elimination, tuples and families','systems/system','systems/eliminate',equation,'pair'),
    reviewed('Systems with letters, cases, exchangeable unknowns','systems/letters','parameters/cases',equation,'sum-and-product'),
    reviewed('Inequalities, regions, cells and endpoints','systems/interval','systems/region',equation,'closed-interval'),
    reviewed('Logic keys, conjunction, disjunction, negation and quantifiers','logic-rows/syntax','logic-rows/combine','LOGIC_SYMBOLS','positive','witness'),
    reviewed('Exact, Decimal, Both, Copy text and Copy LaTeX','answer/display','answer/residual','NewEquationAnswer','growth'),
    reviewed('Verification, preview, failed checks, conditions, technical reason','answer/status','answer/checks','NewEquationAnswer','exclusion'),
    reviewed('Verified exactly, Certified, Tested not proven','answer/proof','answer/checks','NewEquationAnswer','every-parameter','nested-sine','tested-root'),
    reviewed('Names of shared polynomials, Show and Hide, the place of a root','answer/polynomials','answer/checks','AnswerRows','shared-polynomial'),
    reviewed('Order of the terms of an answer, pairs that differ in a sign','answer/order','answer/display','printer/order.rs'),
    reviewed('Problems, counts, row navigation, Explain, hide, Undo, show','equation-help/repair','input-help/repair','ProblemsPanel'),
    reviewed('Retry, unknown selection, syntax and unsupported input','equation-help/names','equation-help/refusal','useBoundProblem'),
    reviewed('Advanced limits, Work and Memory','equation-help/budget','equation-help/limits',equation),
  ],
  graphing: [
    reviewed('Expressions, notes, points, reorder, undo and redo','graph/rows','graph/point-edit',graph + ', ' + guide8Pictures,'points'),
    reviewed('Item colors, widths, styles, opacity, halo, markers and labels','graph/style','graph-help/input','GraphAppearanceControls'),
    reviewed('Asymptote visibility and complex-value components','graph/style','graph-help/markers','GraphItemDetails, ' + guide8Pictures,'poles'),
    reviewed('Gallery categories, append and new-tab examples','graph/gallery','graph-help/input','GraphExamplesGallery'),
    reviewed('Parameters, slider range, step, playback mode and speed','graph/controls','graph/slider','GraphParameterControls, ' + guide8Live,'parabola'),
    reviewed('Rail, auto-fit, equal axes, zoom, pan, themes and accessible colors','graph/view','graph-help/bounds','GraphToolbar'),
    reviewed('Cartesian, polar, no grid, major, minor, numbers, angles and unit circle','graph/grid','graph-help/bounds','GraphToolbar, ' + guide8Pictures,'rose'),
    reviewed('Implicit regions, polar and parametric curves','graph-types/implicit','graph-types/parameter',graph + ', ' + guide8Pictures,'circle','region','path'),
    reviewed('Piecewise values, conditions, overlap order, apply, cancel, discard and branch styles','graph-types/edit-pieces','graph-help/pending','GraphPiecewiseEditor, ' + guide8Pictures,'jump'),
    reviewed('Coverage strip, gaps, otherwise, endpoints and boundaries','graph-types/pieces','graph-types/edit-pieces','GraphPiecewiseCoverageStrip'),
    reviewed('Trace, Analyze, cards, pin, recenter and search limits','graph-analysis/panel','graph-analysis/trace-keys','GraphAnalyzeOverlay, ' + guide8Pictures,'poles','integrand-view'),
    reviewed('Evidence scope, method, certainty and residual','graph-analysis/badges','graph-analysis/residual','GraphAnalyzeOverlay'),
    reviewed('Real, Complex, Both and component panels','complex/views','complex/color','GraphComplexViewport','complex-map','cuts'),
    reviewed('Complex sets, roots, counts, contours and local assumptions','complex/counts','complex/sets','GraphAnalyzeOverlay','complex-roots'),
    reviewed('Real 3D surface, shape and scale','surfaces/camera','graph-3d-controls/lost','GraphThreeViewport','wave'),
    reviewed('3D mouse, trackpad, touch, keys, walking and arrow buttons','graph-3d-controls/mouse','graph-3d-controls/lost','ThreeViewController, ViewPad, graphing-three-controls.spec'),
    reviewed('3D point reading, axis balls, first view, perspective, height and wireframe','graph-3d-controls/read','graph-3d-controls/lost','useSurfacePicking, AxisBalls, graphing-three-controls.spec'),
    reviewed('Surface bounds, lock and current-view reset','surfaces/domain','graph-help/bounds','GraphSurfaceBoundsEditor'),
    reviewed('GPU selection, precise fallback and graphics diagnostics','graph-help/graphics','graph-help/pending','GraphingSettingsPanel, GraphicsDiagnosticsPanel'),
  ],
  'new-integration': [
    reviewed('Insert Integral, Example, Integrate, Restart and differential','integrate/input','integrate/run','NewIntegrationPage','power','chain'),
    reviewed('Rational and exponential families and unsupported input','integrate/scope','integration-help/syntax','NewIntegrationPage','independent'),
    reviewed('Full and compact formulas, root sums and local logarithms','primitive/terms','primitive/local','NewIntegrationPage','root-sum','rational'),
    reviewed('Conditions, original exclusions, check states, verification details and usage','primitive/conditions','primitive/check','NewIntegrationPage','cancelled-pole'),
    reviewed('Copy LaTeX, Copy conclusion and export preparation','derivation/export','derivation/preparation','NewIntegrationPage','non-elementary'),
    reviewed('Open saved problem in new tab and verify against current input','derivation/verify','derivation/walkthrough','useNewIntegrationRuntime'),
    reviewed('Import size, mismatch, damaged files, clipboard and export failures','derivation/walkthrough','integration-help/files','NewIntegrationPage'),
    reviewed('Stop, restart, unchecked verification and execution limits','integration-help/stopped','integration-help/limits','useNewIntegrationRuntime'),
    reviewed('Verification failure and retained answers','integration-help/verification','integration-help/files','NewIntegrationPage'),
  ],
  notebook: [
    reviewed('Blank, templates, outline, sections, objects, text, math, evidence and academic blocks','write/structure','write/evidence',notebook + ', ' + browserRun),
    reviewed('Block inspector, block order, Outline actions and Math Field Tools','write/inspector','write/reorder','NotebookInspector, NotebookOutline, NotebookAuthoringKeyboard' + ', ' + browserRun),
    reviewed('Home ribbon font, lists, indent, alignment, spacing, styles, undo, redo and save','format/font','format/edit','NotebookRichToolbar, NotebookParagraphControls' + ', ' + browserRun),
    reviewed('Layout paper, orientation, margins, running matter, page breaks, Print and Draft','pages/setup','pages/running','NotebookLayoutControls' + ', ' + browserRun),
    partial('Image insertion, limits, resize, rotate, alternative text, captions and floating placement','pages/pictures','pages/floating','NotebookImageNodeView, media/image, guide6.spec','Rewrite the floating section with Schema 15'),
    partial('File, library, autosave, versions, Trash, save and open failures','library/save','library/failures','useNotebookLibrarySession',desktopCheck),
    partial('Package, PDF, DOCX and Web','share/formats','share/report',notebook,desktopCheck),
  ],
  history: [
    reviewed('Search, workspace filters, timeline, select visible, copy, replay refusal, delete and notices','history/ledger','history/notices','HistoryPage' + ', ' + browserRun),
    reviewed('Draft restoration and limits','history/drafts','offline/updates','guide-page.spec'),
  ],
  settings: [
    reviewed('General, output style, inactive switches, status and offline rows','settings/general','offline/updates',settings + ', ' + browserRun),
    partial('Display, UI scale, math size, result size, contrast and notation','settings/display','offline/updates',settings,desktopCheck),
    reviewed('Math, digits, scientific notation, power and root style, nested-root flattening','settings/math','settings/roots',settings + ', ' + browserRun),
    reviewed('Runtime, calculator memory, autosave modes and interval, editor restart and reset','settings/memory','settings/runtime',settings + ', ' + browserRun),
    reviewed('Notebook view, panels, autosave delay, periodic versions and inactive preferences','notebook-settings/view','notebook-settings/pending','NotebookSettingsPanel' + ', ' + browserRun),
    reviewed('Equation hidden diagnostic rules','equation-help/repair','equation-help/names','ProblemsPanel'),
    reviewed('3D control sets, feel, changed keys and mouse actions','graph-3d-controls/change','graph-3d-controls/lost','GraphControlsPanel, graphing-three-controls.spec'),
    reviewed('Graphing GPU selection and diagnostics','graph-help/graphics','graph-help/pending','GraphingSettingsPanel, GraphicsDiagnosticsPanel'),
    reviewed('Privacy, history notation, reset scope and language','settings/privacy','settings/language',settings + ', ' + browserRun),
  ],
} satisfies Record<keyof typeof GUIDE_COVERAGE, AuditItem[]>;

export const UNAVAILABLE_GUIDE_ITEMS: AuditItem[] =
  ['Calculate','Table','Matrix','Vector','Trigonometry','Geometry','Statistics'].map(controls => ({
    ...reviewed(controls, 'welcome/availability', 'welcome/tabs', 'WorkspaceTabs'), status:'unavailable',
  }));
