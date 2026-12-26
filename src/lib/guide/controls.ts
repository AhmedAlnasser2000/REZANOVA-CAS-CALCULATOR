// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 (design 5.3): every control the census finds drawn, with the Guide section that explains it or the reason it
// needs none. e2e/guide7-census.spec.ts fails when a drawn control is missing here or a listed one is drawn nowhere;
// src/lib/guide/control-names.test.ts checks that each section mentions its control (by name, or by the `term` the
// section uses for it).

export type CensusPage = 'equation' | 'graphing' | 'integration' | 'notebook' | 'history' | 'settings' | 'guide' | 'tabs';
export type CensusRole = 'button' | 'link' | 'menuitem' | 'tab' | 'checkbox' | 'radio' | 'switch' | 'textbox'
  | 'combobox' | 'slider' | 'spinbutton';

export type GuideControl = { page: CensusPage; role: CensusRole; name: string }
  & ({ section: string; term?: string; reason?: never } | { reason: string; section?: never; term?: never });

type Row = readonly [role: CensusRole, name: string, section: string, term?: string];
const on = (page: CensusPage, rows: readonly Row[]): GuideControl[] =>
  rows.map(([role, name, section, term]) => ({ page, role, name, section, ...(term ? { term } : {}) }));
const because = (page: CensusPage, role: CensusRole, names: readonly string[], reason: string): GuideControl[] =>
  names.map(name => ({ page, role, name, reason }));

/** The math field and its two buttons, drawn by the editor on every page that takes mathematics. */
const MATH_FIELD: readonly Row[] = [
  ['textbox', 'math input field', 'keyboard/touch', 'math field'],
  ['button', 'Toggle Virtual Keyboard Toggle Virtual Keyboard', 'keyboard/touch', 'keyboard icon'],
  ['button', 'Menu Menu', 'keyboard/desktop', 'menu button'],
];

export const GUIDE_CONTROLS: readonly GuideControl[] = [
  ...on('equation', [
    ['combobox', 'Row # kind', 'algebra-new-equation/edit', 'row menu'], ...MATH_FIELD,
    ['button', 'Remove row #', 'algebra-new-equation/edit', '× at the end of a row'],
    ['button', '+ Add row', 'algebra-new-equation/rows'], ['button', 'Solve', 'algebra-new-equation/rows'],
    ['button', '+ Declaration ▾', 'declarations/commands', '+ Declaration'], ['button', 'Example ▾', 'algebra-new-equation/rows', 'Example'],
    ['button', 'Stop', 'answer/status'], ['button', 'Real', 'algebra-new-equation/domain'],
    ['button', 'Complex', 'algebra-new-equation/domain'],
    ['menuitem', 'var', 'declarations/commands'], ['menuitem', 'param', 'declarations/commands'],
    ['menuitem', 'constant', 'declarations/constant'], ['menuitem', 'let', 'declarations/constant'],
    ['menuitem', 'function', 'declarations/other'], ['menuitem', 'sequence', 'declarations/other'],
    ['menuitem', 'index', 'declarations/other'], ['button', '+ where', 'declarations/commands'],
    ['button', '+ unit', 'declarations/commands'], ['button', 'Stop solving for <name>', 'parameters/names', 'Solve for'],
    ['button', 'Row #', 'equation-help/repair', 'Row in Problems'],
    ['button', 'Hide this rule', 'equation-help/repair', 'can be hidden'],
    ['button', 'Exact', 'answer/display'], ['button', 'Decimal', 'answer/display'], ['button', 'Both', 'answer/display'],
    ['button', 'Copy LaTeX', 'answer/display', 'LaTeX'], ['button', 'Copy text', 'answer/display'],
    ['button', 'Go to <polynomial>', 'answer/polynomials', 'the name in a row'],
    ['button', 'Show', 'answer/polynomials'], ['button', 'Hide', 'answer/polynomials'],
  ]),
  ...because('equation', 'menuitem', ['Quadratic', 'System', 'Inequality', 'Trigonometric', 'With an assumption', 'Region',
    'For all (∀)', 'Statement', 'Diode (constants)', 'Parameters (param)'],
  'A sample in Example; algebra-new-equation/rows explains Example and the samples speak for themselves.'),
  ...on('graphing', [
    ['button', 'Collapse expression rail', 'graph/rows', 'expression list'],
    ['button', 'Expand expression rail', 'graph/rows', 'expression list'],
    ['button', 'Undo graph edit', 'graph/point-edit', 'Undo'], ['button', 'Redo graph edit', 'graph/point-edit', 'Redo'],
    ['button', 'Auto-Fit', 'graph/view'], ['button', 'Grid & Axes', 'graph/grid'], ['combobox', 'Graph theme', 'graph/controls'],
    ['button', 'Accessible colors', 'graph/style'], ['button', 'Analyze', 'graph-analysis/panel'],
    ['button', 'Real', 'complex/views'], ['button', 'Complex', 'complex/views'], ['button', 'Both', 'complex/views'],
    ['button', 'Equal axes', 'graph/view'], MATH_FIELD[0], ['button', '+ Add item', 'graph/rows'],
    ['button', 'Browse examples', 'graph/rows'],
    ['button', '#D', 'complex/views', '3D button'], ['button', 'Style graph item', 'graph/style', 'style'],
    ['button', 'Hide graph', 'graph/point-edit', 'hide'], ['button', 'Delete expression', 'graph/point-edit', 'delete'],
    ['combobox', 'Complex map display', 'complex/views'],
    ['button', 'Graph number domain', 'graph/phone', 'one list in the toolbar'], ['button', 'Expression list', 'graph/phone'],
    ['slider', '<parameter> slider', 'graph/slider', 'slider'], ['button', 'Play <parameter>', 'graph/controls', 'Play'],
    ['button', '<parameter> play options', 'graph/controls', 'play-options'],
    ['spinbutton', '<parameter> value', 'graph/controls', 'value'], ['spinbutton', '<parameter> min', 'graph/controls', 'min'],
    ['spinbutton', '<parameter> max', 'graph/controls', 'max'], ['spinbutton', '<parameter> step', 'graph/controls', 'step'],
    ['button', 'Expand surface bounds', 'surfaces/domain', 'surface bounds'], ['button', 'Perspective', 'graph-3d-controls/bar'],
    ['combobox', 'Vertical exaggeration', 'graph-3d-controls/bar'], ['button', 'Wireframe', 'graph-3d-controls/bar'],
    ['button', 'Walk', 'graph-3d-controls/walk'], ['button', 'Look from the top', 'graph-3d-controls/corner'],
    ['button', 'Look from the bottom', 'graph-3d-controls/corner'], ['button', 'Look from the right', 'graph-3d-controls/corner'],
    ['button', 'Look from the left', 'graph-3d-controls/corner', 'the left'], ['button', 'Look from the back', 'graph-3d-controls/corner'],
    ['button', 'Look from the front', 'graph-3d-controls/corner', 'the front'],
    ['button', 'Back to the first view', 'graph-3d-controls/corner'], ['button', 'Change controls', 'graph-3d-controls/sets'],
    ['button', 'Point <coordinates>', 'graph-3d-controls/read', 'click the label'],
    ['button', 'Arrow buttons', 'graph-3d-controls/buttons'], ['button', 'Turn left', 'graph-3d-controls/buttons'],
    ['button', 'Turn right', 'graph-3d-controls/buttons'], ['button', 'Tip up', 'graph-3d-controls/buttons'],
    ['button', 'Tip down', 'graph-3d-controls/buttons'], ['button', 'Zoom in', 'graph-3d-controls/buttons'],
    ['button', 'Zoom out', 'graph-3d-controls/buttons'], ['button', 'More graph controls', 'graph/gallery'], ['button', 'More for this item', 'graph/rows'],
  ]),
  ...on('integration', [
    ...MATH_FIELD,
    ['button', 'Insert Integral', 'integrate/input'], ['button', 'Example', 'integrate/input'],
    ['button', 'Integrate', 'integrate/run'], ['button', 'Stop', 'integration-help/stopped'],
    ['button', 'Open saved problem', 'derivation/verify'], ['button', 'Verify against current problem', 'derivation/verify'],
    ['button', 'Copy LaTeX', 'primitive/terms'], ['button', 'Export derivation', 'derivation/export'],
  ]),
  ...on('notebook', [
    ['button', 'Close Notebook outline', 'write/structure', 'outline'], ['tab', 'Outline', 'write/structure'],
    ['tab', 'Objects', 'write/objects'], ['button', 'Add top-level section', 'write/structure', 'section'],
    ['textbox', 'Find in document', 'format/edit', 'Find'], ['button', 'Text', 'write/structure'],
    ['button', 'Math', 'write/structure'], ['button', 'Evidence', 'write/evidence'],
    ['textbox', 'Notebook title', 'write/structure', 'title'], ['button', 'File', 'library/save'],
    ['tab', 'Home', 'format/font'], ['tab', 'Insert', 'write/objects'], ['tab', 'Layout', 'pages/setup'],
    ['button', 'Bold', 'format/font'], ['button', 'Italic', 'format/font'], ['button', 'Strikethrough', 'format/font'],
    ['button', 'Underline', 'format/font'], ['button', 'Highlight', 'format/font'], ['button', 'Text color', 'format/font'],
    ['button', 'Decrease font size', 'format/font'], ['textbox', 'Selected text font size percent', 'format/font', 'font size'],
    ['button', 'Increase font size', 'format/font'], ['button', 'Reset font size', 'format/font'],
    ['button', 'Bullet list', 'format/lists'], ['button', 'Bullet styles', 'format/lists'],
    ['button', 'Numbered list', 'format/lists'], ['button', 'Numbering styles', 'format/lists'],
    ['button', 'Decrease indent', 'format/lists'], ['button', 'Increase indent', 'format/lists'],
    ['button', 'Align left', 'format/paragraph'], ['button', 'Align center', 'format/paragraph'],
    ['button', 'Align right', 'format/paragraph'], ['button', 'Justify', 'format/paragraph'],
    ['button', 'Line and paragraph spacing', 'format/paragraph'],
    ['button', 'Undo', 'format/edit'], ['button', 'Redo', 'format/edit'],
    ['textbox', 'Notebook rich document', 'write/structure', 'document'], ['button', 'Start from template', 'library/manage'],
    ['button', 'Choose image', 'pages/pictures'], ['button', 'Restore block inspector', 'write/inspector', 'inspector'],
    ['button', 'Add section', 'write/structure', 'section'], ['button', 'Insert academic container', 'write/objects', 'theorem'],
    ['button', 'In text', 'write/inspector'], ['button', 'Separate equation', 'write/inspector'],
    ['button', 'Image', 'pages/pictures'], ['button', 'Insert evidence', 'write/evidence'],
    ['button', 'Insert divider', 'write/objects'], ['combobox', 'Paper size', 'pages/setup', 'Paper'],
    ['combobox', 'Page orientation', 'pages/setup', 'orientation'], ['combobox', 'Page margins', 'pages/setup', 'margins'],
    ['button', 'Edit custom margins', 'pages/setup', 'custom margins'],
    ['button', 'Header, footer, and page numbering', 'pages/running', 'header'], ['button', 'Insert page break', 'pages/views', 'page break'],
    ['button', 'Print', 'pages/views'], ['button', 'Draft', 'pages/views'],
    ['button', 'Front', 'pages/floating'], ['button', 'Forward', 'pages/floating'], ['button', 'Backward', 'pages/floating'],
    ['button', 'Back', 'pages/floating'], ['button', 'Open', 'library/manage'], ['button', 'Version History', 'library/versions'],
    ['button', 'Trash', 'library/recover'],
    ['button', 'Close Notebook File', 'library/save', 'File'],
    ['button', 'New Create a blank local notebook.', 'library/manage', 'New'],
    ['button', 'Open Browse recent and all local notebooks.', 'library/manage', 'Open'],
    ['button', 'Print / Save as PDF Preview compatibility, then use the system print dialog.', 'share/pdf', 'PDF'],
    ['button', 'Export Word (.docx) Create a best-effort editable publication.', 'share/word', 'Word'],
    ['button', 'Export Web package (.zip) Create a self-contained offline publication.', 'share/web', 'Web'],
    ['button', 'Save portable Notebook (.cwiznb) Choose where to save the current in-memory revision.', 'share/package', '.cwiznb'],
    ['button', 'Import .cwiznb Validate and add an independent local copy.', 'share/package', '.cwiznb'],
    ['button', 'Lecture Notes Organize a topic, key ideas, and examples.', 'write/structure', 'Lecture Notes'],
    ['button', 'Worked Example Write a problem, solution, and verification.', 'write/structure', 'Worked Example'],
    ['button', 'Theorem Sheet State results with proofs and notes.', 'write/structure', 'Theorem Sheet'],
    ['button', 'Exercise Set Create exercises with optional hints and answers.', 'write/structure', 'Exercise Set'],
    ['button', 'Toggle Notebook outline', 'write/structure', 'outline'],
    ['button', 'Toggle block inspector', 'write/inspector', 'inspector'],
  ]),
  ...on('history', [
    ['button', 'Delete Selected', 'history/select'],
    ['textbox', 'Search history', 'history/filters', 'search'], ['button', 'All', 'history/filters'],
    ['button', 'Calculate', 'history/filters', 'workspace chips'], ['button', 'Equation', 'history/filters', 'workspace chips'],
    ['combobox', 'Date range', 'history/filters', 'date'], ['button', 'All dates # items', 'history/filters', 'date'],
    ['checkbox', 'Select visible entries', 'history/select'], ['checkbox', 'Select entry', 'history/select'],
    ['button', 'Replay in Current Tab', 'history/ledger'], ['button', 'Open in New Tab', 'history/ledger'],
    ['button', 'Copy Result', 'history/ledger'], ['button', 'Delete', 'history/ledger'],
  ]),
  ...on('settings', [
    ['combobox', 'Settings section', 'welcome/phone'], ['button', 'General', 'settings/general'], ['button', 'Display', 'settings/display'], ['button', 'Math', 'settings/math'],
    ['button', 'Runtime', 'settings/runtime'], ['button', 'Notebook', 'notebook-settings/view'],
    ['button', 'Equation', 'equation-help/repair', 'Settings'], ['switch', 'Show', 'equation-help/repair', 'Settings'], ['button', 'Graphing', 'graph-3d-controls/sets'],
    ['button', 'Privacy', 'settings/privacy'], ['button', 'Language', 'settings/language'],
    ['radio', 'Suggested', 'graph-3d-controls/sets'], ['radio', 'Trackpad', 'graph-3d-controls/sets'],
    ['radio', 'Like Blender', 'graph-3d-controls/sets'], ['radio', 'Like Unity', 'graph-3d-controls/sets'],
    ['button', 'Plain numbers', 'graph/grid'], ['button', 'Multiples of π', 'graph/grid'],
    ['slider', 'Turning speed', 'graph-3d-controls/feel'], ['slider', 'Zoom speed', 'graph-3d-controls/feel'],
    ['button', 'Middle of the picture', 'graph-3d-controls/feel'], ['button', 'Point under the pointer', 'graph-3d-controls/feel'],
    ['switch', 'Light line at the horizon', 'graph-3d-controls/space', 'Horizon line'],
    ['switch', 'Glide', 'graph-3d-controls/feel'], ['switch', 'Turning point', 'graph-3d-controls/feel'],
    ['switch', 'Arrow buttons', 'graph-3d-controls/feel'], ['switch', 'Reverse up and down', 'graph-3d-controls/feel'],
    ['switch', 'Reverse scrolling', 'graph-3d-controls/feel'], ['button', 'Add to <action>', 'graph-3d-controls/change', 'Press Add'],
    ['button', 'Remove <input> from <action>', 'graph-3d-controls/change', 'is Remove'],
    ['button', 'EXACT', 'settings/general'], ['button', 'DECIMAL', 'settings/general'], ['button', 'BOTH', 'settings/general'],
    ['switch', 'History Enabled', 'settings/general'], ['switch', 'Detailed Facts', 'settings/general'],
    ['slider', 'Math Size', 'settings/display'],
    ['slider', 'Result Size', 'settings/display'], ['switch', 'High Contrast', 'settings/display'],
    ['button', 'Rendered', 'settings/display'], ['button', 'Plain Text', 'settings/display'], ['button', 'LaTeX', 'settings/display'],
    ['button', 'Decrease Approximate digits', 'settings/math', 'Approximate digits'],
    ['button', 'Increase Approximate digits', 'settings/math', 'Approximate digits'],
    ['spinbutton', 'Approximate digits', 'settings/math'],
    ['button', 'Decimal', 'settings/math'], ['button', 'Scientific', 'settings/math'], ['button', 'Auto', 'settings/math'],
    ['button', '×#^n', 'settings/math', '×10^n'], ['button', 'e', 'settings/math', 'or e'],
    ['button', 'Prefer Roots', 'settings/roots'], ['button', 'Prefer Powers', 'settings/roots'],
    ['switch', 'Flatten Nested Roots When Safe', 'settings/roots'],
    ['switch', 'Remember my open tabs', 'settings/privacy'], ['button', 'Forget closed tabs', 'settings/privacy'],
    ['switch', 'Save Calculator Memory', 'settings/memory'], ['button', 'After Settled Changes', 'settings/memory'],
    ['button', 'Every N Seconds', 'settings/memory'], ['button', 'Reset Calculator Memory', 'settings/memory'],
    ['button', 'Decrease Autosave Interval', 'settings/memory', 'Autosave Interval'],
    ['button', 'Increase Autosave Interval', 'settings/memory', 'Autosave Interval'],
    ['spinbutton', 'Autosave Interval', 'settings/memory'],
    ['button', 'Print Layout', 'notebook-settings/view'], ['button', 'Draft', 'notebook-settings/view'],
    ['button', 'A#', 'notebook-settings/pending', 'Paper'], ['button', 'Letter', 'notebook-settings/pending', 'Paper'],
    ['button', 'Legal', 'notebook-settings/pending', 'Paper'], ['button', 'Portrait', 'notebook-settings/pending', 'Orientation'],
    ['button', 'Landscape', 'notebook-settings/pending', 'Orientation'],
    ['button', 'Normal', 'notebook-settings/pending', 'Margins'], ['button', 'Narrow', 'notebook-settings/pending', 'Margins'],
    ['button', 'Moderate', 'notebook-settings/pending', 'Margins'], ['button', 'Wide', 'notebook-settings/pending', 'Margins'],
    ['switch', 'Page numbers', 'notebook-settings/pending'], ['switch', 'Different first page', 'notebook-settings/pending'],
    ['button', 'Flow', 'notebook-settings/pending', 'New object placement'],
    ['button', 'Floating', 'notebook-settings/pending', 'New object placement'],
    ['button', 'Paragraph', 'notebook-settings/pending', 'Floating anchor'],
    ['button', 'Page', 'notebook-settings/pending', 'Floating anchor'], ['button', 'Square', 'notebook-settings/pending', 'Wrap'],
    ['button', 'Top/bottom', 'notebook-settings/pending', 'Wrap'], ['button', 'In front', 'notebook-settings/pending', 'Wrap'],
    ['button', 'Behind', 'notebook-settings/pending', 'Wrap'], ['button', 'Margins', 'notebook-settings/pending'],
    ['button', 'Decrease Default object width', 'notebook-settings/pending', 'Default object width'],
    ['button', 'Increase Default object width', 'notebook-settings/pending', 'Default object width'],
    ['spinbutton', 'Default object width', 'notebook-settings/pending'],
    ['button', 'Decrease Text distance', 'notebook-settings/pending', 'Text distance'],
    ['button', 'Increase Text distance', 'notebook-settings/pending', 'Text distance'],
    ['spinbutton', 'Text distance', 'notebook-settings/pending'],
    ['switch', 'Guides', 'notebook-settings/pending'], ['switch', 'Grid', 'notebook-settings/pending'],
    ['button', '# pt', 'notebook-settings/pending', 'Grid step'],
    ['switch', 'Advanced Arrange controls', 'notebook-settings/pending'],
    ['button', 'Open', 'notebook-settings/interface'], ['button', 'Collapsed', 'notebook-settings/interface'],
    ['button', 'Manual', 'notebook-settings/interface'], ['button', 'Pinned', 'notebook-settings/interface'],
    ['button', 'Outline', 'notebook-settings/interface'], ['button', 'Objects', 'notebook-settings/interface'],
    ['button', 'Automatic', 'notebook-settings/pending', 'Contextual tabs'],
    ['button', 'Standard', 'notebook-settings/pending', 'Status bar detail'],
    ['button', 'Coordinates', 'notebook-settings/pending', 'Status bar detail'],
    ['button', '#s', 'notebook-settings/saving', 'seconds'], ['button', '# min', 'notebook-settings/saving', 'minutes'],
    ['button', '#', 'notebook-settings/pending', 'Retained versions'],
    ['button', '# days', 'notebook-settings/pending', 'Retention window'],
    ['button', 'Ask', 'notebook-settings/pending', 'Large documents'], ['button', 'Open Draft', 'notebook-settings/pending', 'Large documents'],
    ['button', 'Left', 'notebook-settings/pending', 'Default alignment'], ['button', 'Center', 'notebook-settings/pending', 'Default alignment'],
    ['button', 'Right', 'notebook-settings/pending', 'Default alignment'], ['switch', 'Number captions by default', 'notebook-settings/pending'],
    ['button', 'Confirm', 'notebook-settings/pending', 'Non-fatal warnings'], ['button', 'Notify', 'notebook-settings/pending', 'Non-fatal warnings'],
    ['button', 'Document', 'notebook-settings/pending', 'Default scope'], ['button', 'Selected sections', 'notebook-settings/pending', 'Default scope'],
    ['switch', 'Remember export choices', 'notebook-settings/pending'],
    ['button', 'Decrease Default image width', 'notebook-settings/pending', 'Default image width'],
    ['button', 'Increase Default image width', 'notebook-settings/pending', 'Default image width'],
    ['spinbutton', 'Default image width', 'notebook-settings/pending'],
    ['button', 'Off', 'graph-help/graphics'], ['button', 'Run check again', 'graph-help/graphics'],
    ['button', 'Reset History', 'settings/privacy'],
    ['button', 'English', 'settings/language'],
  ]),
  ...on('guide', [
    ['button', 'Home', 'welcome/guide'], ['button', 'Search', 'welcome/guide'], ['button', 'Symbols', 'welcome/guide'],
    ['button', '← Back', 'welcome/guide', 'Back'], ['button', 'Bookmark', 'welcome/guide'],
    ['button', 'Copy Input', 'welcome/guide'], ['button', 'Open in New Tab', 'welcome/guide'],
    ['button', 'Clear reading data', 'welcome/guide'], ['textbox', 'Search Guide', 'welcome/guide', 'Search'],
    ['textbox', 'Find a symbol', 'welcome/guide'],
    // GUIDE8: the parabola tried in place shows a Graph tab's own rows, slider and graph.
    ['button', 'Try it here', 'graph/slider'], ['button', 'Reset', 'graph/slider'], ['button', 'Close', 'graph/slider'],
    MATH_FIELD[0], ['button', 'Style graph item', 'graph/style', 'style'], ['button', 'Hide graph', 'graph/point-edit', 'hide'],
    ['button', 'Show item options', 'graph/style'], ['button', 'More for this item', 'graph/rows'],
    ['slider', '<parameter> slider', 'graph/slider', 'slider'], ['button', 'Play <parameter>', 'graph/controls', 'Play'],
    ['button', '<parameter> play options', 'graph/controls', 'play-options'],
    ['spinbutton', '<parameter> value', 'graph/controls', 'value'], ['spinbutton', '<parameter> min', 'graph/controls', 'min'],
    ['spinbutton', '<parameter> max', 'graph/controls', 'max'], ['spinbutton', '<parameter> step', 'graph/controls', 'step'],
  ]),
  ...on('tabs', [
    ['tab', '<tab>', 'welcome/tabs', 'tab'], ['button', 'Open actions for <tab>', 'welcome/tabs', 'tab actions'],
    ['button', 'Close <tab>', 'welcome/tabs', 'close it'], ['button', 'New tab', 'welcome/tabs', 'new tab'],
    ['button', 'Open menu', 'welcome/tabs', 'three lines'], ['menuitem', 'Equation', 'welcome/tabs'], ['menuitem', 'Graphing', 'welcome/tabs'],
    ['menuitem', 'Integration', 'welcome/tabs'], ['menuitem', 'Notebook', 'welcome/tabs'], ['menuitem', 'Guide', 'welcome/guide'],
    ['menuitem', 'Settings', 'keyboard/desktop', 'Open Settings'], ['menuitem', 'History', 'history/ledger'],
    ['menuitem', 'Being rebuilt', 'welcome/availability', 'being rebuilt'], ['menuitem', 'Rename', 'welcome/tabs', 'rename'],
    ['menuitem', 'Close', 'welcome/tabs', 'close it'], ['menuitem', 'Close others', 'welcome/tabs', 'close others'],
    ['menuitem', 'Stop jobs in this tab', 'welcome/tabs', 'active work'],
    ['menuitem', 'Support REZANOVA', 'welcome/tabs'],
    ['button', 'Undo', 'welcome/return'], ['menuitem', 'Undo', 'welcome/return'], ['button', 'Hide this note', 'welcome/return', '× puts the note away'],
    // A phone's title bar and its list of open tabs.
    ['button', '<tab>. Show the open tabs', 'welcome/phone', 'touch the name in it'], ['menuitem', '<tab>', 'welcome/phone', 'list of open tabs'],
    ['menuitem', 'Close <tab>', 'welcome/phone', '× closes it'], ['menuitem', 'Rename <tab>', 'welcome/phone', 'rename the open tab'],
  ]),
];

/** A control the census does not open but the code draws: where it appears, the section that names it, and why. */
export type ElsewhereControl = { name: string; where: string; section: string; term?: string; reason: string };
/** A label written in the code that names no control a reader acts on, with the reason. */
export type ScanException = { name: string; reason: string };
/** A source file whose components the app never renders; the scan skips it and a check keeps that true. */
export type UnrenderedSource = { file: string; components: readonly string[]; reason: string };

type Elsewhere = readonly [name: string, section: string, term?: string];
const reached = (where: string, reason: string, rows: readonly Elsewhere[]): ElsewhereControl[] =>
  rows.map(([name, section, term]) => ({ name, where, section, reason, ...(term ? { term } : {}) }));

const OPENED_BY_A_CONTROL = 'Opened by a control the census lists; the census reads the page as it first appears.';
const NEEDS_DATA = 'Needs content or a selection the census does not create.';
const ON_FAILURE = 'Drawn only when something fails.';

export const CONTROLS_ELSEWHERE: readonly ElsewhereControl[] = [
  ...reached('Graphing: Analyze panel', OPENED_BY_A_CONTROL, [
    ['Close Analyze', 'graph-analysis/panel', 'Analyze'], ['Graph-local complex assumption', 'complex/counts', 'assumption'],
    ['Add', 'complex/counts', 'assumption'],
  ]),
  ...reached('Graphing: the entries of Complex map display', OPENED_BY_A_CONTROL, [
    ['Domain color', 'complex/views'], ['#×# components', 'complex/views', '2×2 components'],
  ]),
  ...reached('Graphing: a curve’s style popover (its color button)', OPENED_BY_A_CONTROL, [
    ['Default', 'graph/controls', 'color button'], ['Close', 'graph/controls', 'color button'],
    ['Custom curve color', 'graph/controls', 'color button'], ['Curve width', 'graph/controls', 'width'],
    ['Thin', 'graph/controls', 'width'], ['Strong', 'graph/controls', 'width'], ['Curve line style', 'graph/controls', 'line style'],
    ['Solid', 'graph/controls', 'line style'], ['Dashed', 'graph/controls', 'line style'], ['Dotted', 'graph/controls', 'line style'],
    ['Curve opacity', 'graph/controls', 'opacity'], ['Region opacity', 'graph/controls', 'region opacity'],
    ['Curve labels', 'graph/controls', 'labels'], ['Always', 'graph/controls', 'labels'], ['Never', 'graph/controls', 'labels'],
    ['Show complex values', 'graph/style'], ['Show complex values where this curve is not real', 'graph/style', 'Show complex values'],
  ]),
  ...reached('Graphing: Examples gallery', OPENED_BY_A_CONTROL, [
    ['Close examples', 'graph/gallery', 'gallery'], ['Add to this graph', 'graph/gallery'], ['Open in new graph tab', 'graph/gallery'],
    ['Examples…', 'graph/gallery'],
  ]),
  ...reached('Graphing: a piecewise function’s branch editor', NEEDS_DATA, [
    ['Add otherwise', 'graph-types/edit-pieces', 'otherwise'], ['Remove otherwise', 'graph-types/edit-pieces', 'otherwise'],
    ['Move up', 'graph-types/edit-pieces'], ['Move down', 'graph-types/edit-pieces'], ['Duplicate', 'graph-types/edit-pieces'],
    ['Default colour', 'graph-types/edit-pieces', 'colour'], ['+ Branch', 'graph-types/edit-pieces'], ['Apply', 'graph-types/edit-pieces'],
  ]),
  ...reached('Graphing: a 3D surface’s view and bounds', NEEDS_DATA, [
    ['Use current view', 'surfaces/domain'],
  ]),
  ...reached('Settings → Graphing: a control the person has changed or is changing', OPENED_BY_A_CONTROL, [
    ['Undo my changes', 'graph-3d-controls/change'], ['Leave it', 'graph-3d-controls/change'],
    ['Show that row', 'graph-3d-controls/change'],
  ]),
  ...reached('Graphing: grid settings, notes, sliders and the + Add item menu', OPENED_BY_A_CONTROL, [
    ['Close grid settings', 'graph/grid', 'grid'], ['Graph note', 'graph/rows', 'Note'], ['Delete note', 'graph/rows', 'Note'],
    ['Note', 'graph/rows'], ['Piecewise Function', 'graph/rows'], ['Point Set', 'graph/rows'],
    ['Drag to reorder. Press Space, then use arrow keys.', 'graph/rows', 'reorder handle'],
    ['Create all sliders', 'graph/slider', 'Create all sliders'], ['Open the expression list', 'graph/rows', 'expression list'],
    ['Switch to Polar grid', 'graph/grid', 'Polar'],
  ]),
  ...reached('Graphing: a 3D view that cannot start', ON_FAILURE, [['Retry #D', 'graph-help/graphics', 'Retry 3D']]),
  ...reached('Equation: an outdated answer, a failed reading, a hidden rule', NEEDS_DATA, [
    ['Solve again', 'answer/outdated'], ['Retry', 'equation-help/limits', 'retry'], ['Switch to Real', 'equation-help/real'],
    ['Show this rule', 'equation-help/repair', 'show a rule'], ['Show all', 'equation-help/repair', 'Settings → Equation'],
  ]),
  ...reached('History: the date range list', OPENED_BY_A_CONTROL, [['All time', 'history/filters', 'Date range']]),
  ...reached('Notebook: recovery after a failed open or save', ON_FAILURE, [
    ['Open Notebook Library', 'library/failures'], ['Export raw recovery', 'library/failures'],
    ['Export recovery copy', 'library/failures'], ['Close without saving', 'library/failures'],
  ]),
  ...reached('Notebook: the outline and Block inspector panels', NEEDS_DATA, [
    ['Block inspector', 'write/inspector'], ['Close block inspector', 'write/inspector', 'Block inspector'],
    ['Restore inspector', 'write/inspector'], ['Workspace', 'write/inspector'],
    ['Restore Notebook outline', 'write/structure', 'Restore outline'], ['Restore outline', 'write/structure'],
    ['Close outline', 'write/structure'], ['Close Notebook drawer', 'write/structure', 'outside a drawer'],
    ['Move Into Section', 'write/reorder'], ['Move Out of Section', 'write/reorder'],
    ['Drag to reorder', 'write/reorder', 'In Outline drag'], ['Rename section', 'write/reorder', 'Rename'],
    ['Add text', 'write/structure', 'Text adds a paragraph'], ['Add display math', 'write/structure', 'display math'],
    ['Add evidence placeholder', 'write/structure', 'evidence placeholder'],
    ['Academic container type', 'write/inspector', 'type'], ['Container number', 'write/inspector', 'number'],
    ['Container label', 'write/inspector', 'label'], ['Inspector section title', 'write/inspector', 'edit its Title'],
    ['Custom accent color', 'write/inspector', 'accent color'], ['Reset accent color', 'write/inspector', 'Reset returns'],
    ['Collapsible', 'write/inspector'],
  ]),
  ...reached('Notebook: Math Field Tools, beside a focused math field', NEEDS_DATA, [
    ['Move Math Field Tools', 'write/math-tools', 'Drag the panel'], ['Drag Math Field Tools', 'write/math-tools', 'Drag the panel'],
    ['Undo math', 'write/math-tools', 'Undo'], ['Redo math', 'write/math-tools', 'Redo'],
    ['Move math cursor left', 'write/math-tools', 'cursor'], ['Move cursor left', 'write/math-tools', 'cursor'],
    ['Move math cursor right', 'write/math-tools', 'cursor'], ['Move cursor right', 'write/math-tools', 'cursor'],
    ['Delete previous math character', 'write/math-tools', 'delete'], ['Delete previous character', 'write/math-tools', 'delete'],
    ['Cancel selected math diagonally', 'write/math-tools', 'Diagonal cancel'],
    ['More mathematical cancellation options', 'write/math-tools', 'cancellation options'],
    ['Mathematical cancellation options', 'write/math-tools', 'cancellation options'], ['Diagonal cancel', 'write/math-tools'],
    ['Reverse diagonal', 'write/math-tools'], ['Cross cancel', 'write/math-tools'],
  ]),
  ...reached('Notebook: a picture, its Picture Format tab and its details', NEEDS_DATA, [
    ['Cancel', 'pages/pictures', 'Cancel closes Picture details'], ['Move image', 'pages/floating', 'Move image'],
    ['Resize image with arrow keys. Hold Shift for # pt.', 'pages/pictures', 'resize'], ['Rotate image', 'pages/pictures', 'rotate'],
    ['Rotate image with arrow keys. Hold Shift for # degrees.', 'pages/pictures', 'rotate'],
    ['Picture Format', 'pages/pictures'],
    ['Dismiss image error', 'pages/pictures', 'dismisses it'],
  ]),
  ...reached('Notebook: Layout, Home and section controls that appear with a selection', NEEDS_DATA, [
    ['Custom…', 'pages/setup', 'Custom'], ['Custom margins', 'pages/setup'], ['Move separate equation', 'write/reorder', 'grip'],
    ['Default spacing', 'format/paragraph', 'spacing'],
    ['Starting page number', 'pages/running', 'page number'], ['Header & Footer', 'pages/running', 'header'],
    ['Paragraph style', 'format/styles', 'style'], ['Paragraph styles', 'format/styles', 'style'],
    ['Academic containers', 'write/objects', 'theorem'], ['Drag section', 'write/reorder', 'grip'],
    ['Section title', 'write/structure', 'section'],
  ]),
  ...reached('Notebook: the toolbar over selected text', NEEDS_DATA, [
    ['Bold selection', 'format/font', 'selected text'], ['Italicize selection', 'format/font', 'selected text'],
    ['Strikethrough selection', 'format/font', 'selected text'], ['Underline selection', 'format/font', 'selected text'],
    ['Highlight selection', 'format/font', 'selected text'], ['Color selected text', 'format/font', 'selected text'],
    ['Notebook selection colors', 'format/font', 'selected text'], ['Clear selected color', 'format/font'],
    ['Clear color', 'format/font', 'clear'],
  ]),
  ...reached('Notebook: File → Open and Trash with stored notebooks', NEEDS_DATA, [
    ['Clear selection', 'library/manage'], ['Rename', 'library/manage'], ['Delete forever', 'library/recover'],
    ['Notebook actions', 'library/manage', 'Right-click one notebook'], ['Export portable copy', 'library/manage'], ['Move to Trash', 'library/manage'],
  ]),
  ...reached('Notebook: the PDF, Word and Web export dialogs', OPENED_BY_A_CONTROL, [
    ['Close PDF preview', 'share/pdf', 'preview'], ['PDF from page', 'share/pdf', 'From and To'],
    ['PDF to page', 'share/pdf', 'From and To'], ['Open system print dialog', 'share/pdf'],
    ['Close Word export', 'share/word', 'Word'], ['Close Web export', 'share/web', 'Web'],
  ]),
  ...reached('The app’s notices and a crashed math field', ON_FAILURE, [
    ['Dismiss', 'history/notices'], ['Restart Editor', 'settings/runtime'],
  ]),
];

export const CONTROL_SCAN_EXCEPTIONS: readonly ScanException[] = [
  { name: 'Far things look smaller', reason: 'The hover text of the 3D view’s Perspective button, which is listed under its own name.' },
  { name: 'Move through the graph with the keyboard', reason: 'The hover text of the 3D view’s Walk button, which is listed under its own name.' },
];

export const UNRENDERED_SOURCES: readonly UnrenderedSource[] = [
  {
    file: 'src/app/shell/notebook/canvas/NotebookPictureFormatControls.tsx',
    components: ['NotebookPictureFormatControls'],
    reason: 'Size, alignment, wrap, crop and rotate controls for a picture that no page renders; the Picture Format tab '
      + 'shows only the two buttons that open Picture details, as the Guide says.',
  },
];
