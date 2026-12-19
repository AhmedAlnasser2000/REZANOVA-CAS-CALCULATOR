// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { expect, it } from 'vitest';
import { UI_SCALE_STEPS } from '../app-state/ui-scale';
import { normalizeSymbolicDisplayLatex } from '../display/notation/symbolic-display';
import { englishHistory } from '../language/languages/en/history';
import { englishSettings } from '../language/languages/en/settings';
import { NOTEBOOK_MARGIN_PRESETS_PT } from '../notebook/document/page-layout';
import { NOTEBOOK_LIVE_BLOCK_TARGET } from '../notebook/document/performance-fixture';
import {
  NOTEBOOK_FONT_SIZE_MAX, NOTEBOOK_FONT_SIZE_MIN, NOTEBOOK_LINE_SPACINGS, NOTEBOOK_PARAGRAPH_LEFT_INDENTS_PT,
  NOTEBOOK_PARAGRAPH_SPACES_PT,
} from '../notebook/document/types';
import {
  NOTEBOOK_VERSION_HISTORY_MAX_AGE_MS, NOTEBOOK_VERSION_HISTORY_MAX_COUNT, NOTEBOOK_VERSION_REASONS,
} from '../notebook/persistence/contracts';
import {
  DEFAULT_NOTEBOOK_PREFERENCES, NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS, NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS,
} from '../notebook/preferences';
import { SETTINGS_GUIDE_SECTIONS } from '../../app/shell/settings/guide-sections';
import { getGuideArticle } from './content';

/**
 * GUIDE6 (Notebook, History and Settings reference). The manual names controls, limits and messages of pages that
 * compute nothing, so no engine can check it. These checks tie its wording to the pages' own source instead: a label
 * the Guide quotes must exist in the file that draws it, and a number it states must equal the constant behind it.
 * When a control is renamed, removed or given an effect, the failing line points at the section to revise.
 */
const ROOT = path.resolve(import.meta.dirname, '../../..');
const source = (file: string) => readFileSync(path.join(ROOT, file), 'utf8');

function sectionText(sectionPath: string) {
  const [articleId, sectionId] = sectionPath.split('/');
  const part = getGuideArticle(articleId)?.sections.find(s => s.id === sectionId);
  if (!part) throw new Error('No Guide section ' + sectionPath);
  return [part.title, ...part.paragraphs, ...(part.messages ?? [])].join(' ');
}

const articleText = (articleId: string) => {
  const article = getGuideArticle(articleId);
  if (!article) throw new Error('No Guide article ' + articleId);
  return article.sections.map(s => sectionText(articleId + '/' + s.id)).join(' ');
};

const shell = 'src/app/shell/';
const canvas = shell + 'notebook/canvas/';

// [Guide section, the source file that draws the control, the labels and messages quoted from it]
const QUOTED: [string, string, string[]][] = [
  ['write/inspector', shell + 'notebook/NotebookInspector.tsx', ['Block inspector', 'Pin block inspector', 'Close block inspector',
    'Nothing selected', 'Math placement', 'In text', 'Separate equation', 'Preserved source', 'Created directly in math mode',
    'Workspace', 'Open in Tool', 'authoring only']],
  ['write/inspector', shell + 'notebook/NotebookStructuredBlockInspector.tsx', ['Container type', 'Number', 'Label', 'Title',
    'Appearance', 'Custom', 'Reset', 'Automatic', 'Collapsible']],
  ['write/reorder', shell + 'notebook/NotebookInspector.tsx', ['Move Up', 'Move Down', 'Move Into Section', 'Move Out of Section']],
  ['write/reorder', shell + 'notebook/NotebookOutline.tsx', ['Outline', 'Rename', 'Add subsection', 'Make subsection',
    'Promote section', 'Remove section, keep contents', 'Delete section and contents']],
  ['write/math-tools', shell + 'notebook/authoring-keyboard/NotebookAuthoringKeyboard.tsx', ['Math Field Tools',
    'Find a symbol or structure', 'Selected math size', 'Diagonal cancel', 'Reverse diagonal', 'Cross cancel',
    'available for authored documents', 'not sent to calculator tools']],
  ['write/math-tools', 'src/lib/notebook/authoring-keyboard/registry.ts', ['Core', 'Algebra', 'Relations', 'Greek', 'Calculus',
    'Discrete', 'Structures', 'Approximately', 'Implies', 'Equivalent', 'Matrix', 'Column vector', 'Piecewise', 'Aligned work']],
  ['write/evidence', canvas + 'NotebookRichToolbar.tsx', ['Insert evidence', 'Insert']],
  ['format/font', canvas + 'NotebookRichToolbar.tsx', ['Home', 'Font', 'Bold', 'Italic', 'Strikethrough', 'Underline', 'Highlight', 'Text color']],
  ['format/font', canvas + 'NotebookSelectionToolbar.tsx', ['Recent', 'Custom', 'Clear selected color']],
  ['format/font', canvas + 'NotebookFontSizeControl.tsx', ['Decrease font size', 'Increase font size', 'Reset font size']],
  ['format/lists', canvas + 'NotebookParagraphControls.tsx', ['Bullet list', 'Numbered list', 'Bullet styles', 'Disc bullets',
    'Circle bullets', 'Square bullets', 'Dash bullets', 'Numbering styles', 'Decimal numbering', 'Lower-alpha numbering',
    'Lower-roman numbering', 'Increase indent', 'Decrease indent', 'Make list item a subitem', 'Promote list item',
    'Select only prose or only list items to change indentation']],
  ['format/paragraph', canvas + 'NotebookParagraphControls.tsx', ['Align left', 'Align center', 'Align right', 'Justify',
    'Line and paragraph spacing', 'Line spacing', 'Before', 'After', 'Default spacing', 'Already at the minimum indent',
    'Already at the maximum indent']],
  ['format/styles', canvas + 'NotebookRichToolbar.tsx', ['Paragraph style', 'Normal', 'Heading 1', 'Heading 2', 'Heading 3', 'Mixed']],
  ['format/edit', canvas + 'NotebookRichToolbar.tsx', ['Undo', 'Redo', 'Edit']],
  ['format/edit', shell + 'notebook/NotebookOutline.tsx', ['Find in document']],
  ['pages/setup', canvas + 'NotebookLayoutControls.tsx', ['Paper', 'Letter', 'Legal', 'Orientation', 'Portrait', 'Landscape',
    'Margins', 'Normal', 'Narrow', 'Moderate', 'Wide', 'Custom', 'Custom margins']],
  ['pages/running', canvas + 'NotebookLayoutControls.tsx', ['Header & footer']],
  ['pages/running', canvas + 'NotebookRichToolbar.tsx', ['Header & Footer', 'Page number', 'Start at', 'Different first page', 'Close']],
  ['pages/running', canvas + 'NotebookCanvasOverlays.tsx', ['Running matter exceeds the current margin band. Content is preserved.']],
  ['pages/views', canvas + 'NotebookLayoutControls.tsx', ['Print', 'Draft', 'Page break']],
  ['pages/views', shell + 'NotebookPage.tsx', ['Large notebook — Draft view is active to protect responsiveness.']],
  ['pages/pictures', canvas + 'NotebookRichToolbar.tsx', ['Image', 'Picture Format']],
  ['pages/pictures', canvas + 'NotebookImageDetailsDialog.tsx', ['Picture details', 'Alternative text', 'Decorative image', 'Caption',
    'Number this caption automatically as a Figure']],
  ['pages/pictures', 'src/lib/notebook/media/image.ts', ['GIF images are not supported.', 'AVIF images are not supported.',
    'Animated PNG is not supported.', 'Animated WebP is not supported.',
    'Notebook raster image exceeds the 100 megapixel safety limit.', 'Notebook SVG exceeds the 10 MiB safety limit.']],
  ['pages/floating', canvas + 'NotebookFloatingBlockInteraction.ts', ['Float here']],
  ['pages/floating', canvas + 'NotebookDirectMediaCanvasCoordinator.ts', ['Wrap left', 'Normal flow', 'Wrap right', 'Float here']],
  ['pages/floating', canvas + 'NotebookImageNodeView.tsx', ['Move image']],
  ['pages/floating', shell + 'notebook/NotebookObjectLayers.tsx', ['Objects & Layers', 'Front', 'Forward', 'Backward', 'Back']],
  ['library/save', shell + 'NotebookPage.tsx', ['Saving…', 'Saved locally', 'Unsaved changes', 'Save failed']],
  ['library/recover', shell + 'notebook/library/NotebookFileBackstage.tsx', ['File', 'Version History', 'Trash', 'Delete forever']],
  ['library/manage', shell + 'notebook/library/NotebookFileBackstage.tsx', ['Notebook File', 'Open', 'Recent', 'All Notebooks', 'Rename',
    'Duplicate', 'Export portable copy', 'Move to Trash', 'New']],
  ['library/manage', shell + 'notebook/library/useNotebookLibrarySession.ts', ['Untitled Notebook']],
  ['library/versions', shell + 'notebook/library/NotebookFileBackstage.tsx', ['Version History', 'Revision',
    'Up to 50 snapshots from the last 30 days are retained locally.']],
  ['library/failures', shell + 'NotebookPage.tsx', ['Save failed', 'The local copy could not be updated.', 'Retry',
    'Export recovery copy', 'Close without saving', 'Update REZANOVA to open this Notebook', 'Unsupported early Notebook format',
    'Notebook record needs recovery', 'Local Notebook storage is unavailable', 'The original local record has not been rewritten.',
    'Open Notebook Library', 'Export raw recovery', 'not an importable .cwiznb file']],
  ['library/storage', shell + 'notebook/library/NotebookFileBackstage.tsx', ['Import .cwiznb', 'Save portable Notebook (.cwiznb)']],
  ['share/formats', shell + 'notebook/library/NotebookFileBackstage.tsx', ['Print / Save as PDF', 'Export Word (.docx)', 'Export Web package (.zip)']],
  ['share/pdf', shell + 'notebook/publication/NotebookPdfExportDialog.tsx', ['Entire document', 'Physical pages', 'From', 'To',
    'Selected Sections', 'Open system print dialog']],
  ['share/word', shell + 'notebook/publication/NotebookDocxExportDialog.tsx', ['Entire document', 'Selected Sections', 'Save .docx',
    'It cannot be imported as a lossless Notebook.']],
  ['share/web', shell + 'notebook/publication/NotebookWebExportDialog.tsx', ['Entire document', 'Selected Sections', 'Save Web package',
    'It cannot be imported as a Notebook.']],
  ['share/package', shell + 'notebook/library/NotebookFileBackstage.tsx', ['Save portable Notebook (.cwiznb)', 'Import .cwiznb',
    'Portable Notebook packages are available in the desktop app']],
  ['share/report', shell + 'notebook/publication/NotebookDocxExportDialog.tsx', ['Compatibility report',
    'No substitutions or layout approximations are required']],
  ['history/filters', shell + 'HistoryPage.tsx', ['Date range', 'Timeline', 'Expression / Input', 'Result preview', 'Exact', 'Numeric', 'Stored']],
  ['history/select', shell + 'HistoryPage.tsx', ['Select visible entries']],
  ['history/notices', 'src/lib/app-state/history-retirement-wipe.ts', ['History was cleared when Equation was upgraded.']],
  ['history/notices', 'src/lib/app-state/result-cleanup-notice.ts', ['incompatible History']],
  ['history/notices', shell + 'history-result.ts', ["This result can't be shown in History yet."]],
  ['settings/runtime', 'src/components/MathEditor.tsx', ['Restart Editor', 'Editor crashed.']],
  ['settings/runtime', shell + 'SettingsPage.tsx', ['Runtime', 'All engines operational', 'Privacy']],
  ['settings/general', shell + 'SettingsPage.tsx', ['General', 'Runtime Status', 'All engines operational']],
  ['settings/privacy', shell + 'SettingsPage.tsx', ['Rendered Math']],
  ['notebook-settings/view', shell + 'settings/NotebookSettingsPanel.tsx', ['Default view', 'Print Layout', 'Draft']],
  ['notebook-settings/interface', shell + 'settings/NotebookSettingsPanel.tsx', ['Initial Outline', 'Open', 'Collapsed', 'Left rail default',
    'Outline', 'Objects', 'Initial Inspector']],
  ['notebook-settings/pending', shell + 'settings/NotebookSettingsPanel.tsx', ['New Notebooks', 'Object Authoring', 'Interface',
    'Saving and History', 'Images', 'Export']],
];

it('quotes only labels and messages that the pages still show', () => {
  const drift: string[] = [];
  for (const [sectionPath, file, labels] of QUOTED) {
    const guide = sectionText(sectionPath);
    const page = source(file);
    for (const label of labels) {
      if (!page.includes(label)) drift.push(`${file} no longer contains "${label}" (${sectionPath})`);
      if (!guide.includes(label)) drift.push(`${sectionPath} should name "${label}"`);
    }
  }
  expect(drift).toEqual([]);
});

it('states the Notebook formatting and page limits that the document model enforces', () => {
  const font = sectionText('format/font');
  expect(font).toContain(`${NOTEBOOK_FONT_SIZE_MIN}%`);
  expect(font).toContain(`${NOTEBOOK_FONT_SIZE_MAX}%`);
  const paragraph = sectionText('format/paragraph');
  for (const value of NOTEBOOK_LINE_SPACINGS) expect(paragraph).toContain(String(value));
  for (const value of NOTEBOOK_PARAGRAPH_SPACES_PT) expect(paragraph).toContain(String(value));
  const indents = NOTEBOOK_PARAGRAPH_LEFT_INDENTS_PT;
  expect(paragraph).toContain(`steps of ${indents[1] - indents[0]} points, from ${indents[0]} to ${indents.at(-1)} points`);
  const setup = sectionText('pages/setup');
  const { normal, narrow, moderate, wide } = NOTEBOOK_MARGIN_PRESETS_PT;
  expect(setup).toContain(`Normal is ${normal.top} points on every side and Narrow is ${narrow.top}`);
  expect(setup).toContain(`Moderate keeps ${moderate.top} at the top and bottom with ${moderate.left} at the sides`);
  expect(setup).toContain(`Wide keeps ${wide.top} at the top and bottom with ${wide.left} at the sides`);
  for (const preset of [normal, narrow]) expect(new Set(Object.values(preset)).size).toBe(1);
  const large = NOTEBOOK_LIVE_BLOCK_TARGET.toLocaleString('en-US');
  expect(sectionText('pages/views')).toContain(`more than ${large} blocks`);
  expect(sectionText('notebook-settings/view')).toContain(`more than ${large} blocks`);
});

it('states the snapshot rules that the Notebook library applies', () => {
  const versions = sectionText('library/versions');
  const days = NOTEBOOK_VERSION_HISTORY_MAX_AGE_MS / 86_400_000;
  expect(versions).toContain(`Up to ${NOTEBOOK_VERSION_HISTORY_MAX_COUNT} snapshots from the last ${days} days`);
  const reasons: Record<typeof NOTEBOOK_VERSION_REASONS[number], string> = {
    initial: 'when a notebook is created', periodic: 'periodically after a save', 'before-restore': 'before a restore',
    'before-trash': 'before the open notebook moves to Trash', 'before-schema-upgrade': 'before a format upgrade',
  };
  expect(Object.keys(reasons).sort()).toEqual([...NOTEBOOK_VERSION_REASONS].sort());
  for (const phrase of Object.values(reasons)) expect(versions).toContain(phrase);
  expect(sectionText('notebook-settings/pending'))
    .toContain(`keeps ${NOTEBOOK_VERSION_HISTORY_MAX_COUNT} snapshots for ${days} days`);
  const saving = sectionText('notebook-settings/saving');
  expect(saving).toContain(`${NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS.slice(0, -1).join(', ')} or ${NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS.at(-1)} seconds`);
  expect(saving).toContain(`It starts at ${DEFAULT_NOTEBOOK_PREFERENCES.savingHistory.autosaveSeconds}.`);
  expect(saving).toContain(`${NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS.slice(0, -1).join(', ')} or ${NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS.at(-1)} minutes`);
  expect(saving).toContain(`It starts at ${DEFAULT_NOTEBOOK_PREFERENCES.savingHistory.periodicVersionMinutes}.`);
});

// Every Notebook preference, its label in Settings (null when Settings draws no control for it) and the Guide
// section that describes it. `applied` says whether any code outside Settings reads the saved value.
const PREFERENCES: Record<string, { label: string | null; applied: boolean; section: string }> = {
  'newDocuments.defaultViewMode': { label: 'Default view', applied: true, section: 'notebook-settings/view' },
  'interface.initialOutlineState': { label: 'Initial Outline', applied: true, section: 'notebook-settings/interface' },
  'interface.initialInspectorMode': { label: 'Initial Inspector', applied: true, section: 'notebook-settings/interface' },
  'interface.initialObjectsLayersState': { label: 'Left rail default', applied: true, section: 'notebook-settings/interface' },
  'savingHistory.autosaveSeconds': { label: 'Autosave delay', applied: true, section: 'notebook-settings/saving' },
  'savingHistory.periodicVersionMinutes': { label: 'Periodic versions', applied: true, section: 'notebook-settings/saving' },
  ...Object.fromEntries(Object.entries({
    'newDocuments.paper': 'Paper', 'newDocuments.orientation': 'Orientation', 'newDocuments.margins': 'Margins',
    'newDocuments.pageNumbering': 'Page numbers', 'newDocuments.differentFirstPage': 'Different first page',
    'authoring.defaultObjectPlacement': 'New object placement', 'authoring.defaultFloatingAnchor': 'Floating anchor',
    'authoring.defaultWrap': 'Wrap', 'authoring.defaultReference': 'Reference',
    'authoring.defaultObjectWidthPt': 'Default object width', 'authoring.textDistancePt': 'Text distance',
    'authoring.showGuides': 'Guides', 'authoring.showGrid': 'Grid', 'authoring.gridStepPt': 'Grid step',
    'authoring.advancedArrangeVisible': 'Advanced Arrange controls',
    'authoring.showAnchors': null, 'authoring.showBoundaries': null, 'authoring.showCoordinates': null,
    'interface.contextualTabs': 'Contextual tabs', 'interface.statusBarDetail': 'Status bar detail',
    'savingHistory.retainedVersions': 'Retained versions', 'savingHistory.retentionDays': 'Retention window',
    'largeDocuments.openBehavior': 'Large documents',
    'images.defaultWidthPt': 'Default image width', 'images.defaultAlignment': 'Default alignment',
    'images.numberCaptionsByDefault': 'Number captions by default', 'images.warningMode': 'Non-fatal warnings',
    'export.defaultScope': 'Default scope', 'export.rememberChoices': 'Remember export choices',
  }).map(([key, label]) => [key, { label, applied: false, section: 'notebook-settings/pending' }])),
};

function sourceFiles(directory: string): string[] {
  return readdirSync(directory).flatMap(name => {
    const file = path.join(directory, name);
    if (statSync(file).isDirectory()) return sourceFiles(file);
    return /\.tsx?$/u.test(name) && !/\.(test|spec)\./u.test(name) ? [file] : [];
  });
}

it('describes exactly the Notebook preferences that the app applies', () => {
  const keys = Object.entries(DEFAULT_NOTEBOOK_PREFERENCES)
    .flatMap(([group, values]) => Object.keys(values).map(key => `${group}.${key}`));
  expect(Object.keys(PREFERENCES).sort()).toEqual(keys.sort());
  // The settings panel edits every preference, and the schema and defaults only store them.
  const stores = ['src/app/shell/settings/NotebookSettingsPanel.tsx', 'src/lib/notebook/preferences.ts', 'src/lib/app-state/schemas.ts']
    .map(file => path.join(ROOT, file));
  const code = sourceFiles(path.join(ROOT, 'src')).filter(file => !stores.includes(file)).map(file => readFileSync(file, 'utf8'));
  const panel = source('src/app/shell/settings/NotebookSettingsPanel.tsx');
  for (const [key, { label, applied, section }] of Object.entries(PREFERENCES)) {
    const [group, name] = key.split('.');
    const reader = new RegExp(`\\b${group}\\??\\.${name}\\b`, 'u');
    expect(code.some(text => reader.test(text)), `${key} is ${applied ? 'no longer' : 'now'} read outside Settings`).toBe(applied);
    if (label === null) continue;
    expect(panel, key).toContain(`label="${label}"`);
    expect(sectionText(section), `${section} should name "${label}"`).toContain(label);
  }
  const applied = Object.values(PREFERENCES).filter(entry => entry.applied).length;
  expect(getGuideArticle('notebook-settings')!.summary).toContain(applied === 6 ? 'Six preferences take effect' : 'never');
});

it('names the Settings and History controls from the English language pack', () => {
  const settings = articleText('settings');
  // The browser-only zoom hint is a sentence, not a control.
  const fields = Object.values(englishSettings.fields).filter(label => label !== englishSettings.fields.uiScaleBrowserHint);
  for (const label of fields) expect(settings, label).toContain(label);
  for (const group of Object.values(englishSettings.options)) {
    for (const label of Object.values(group)) expect(settings, label).toContain(label);
  }
  for (const label of Object.values(englishSettings.actions).filter(l => l !== englishSettings.actions.useRenderedMath)) {
    expect(settings, label).toContain(label);
  }
  expect(settings).toContain(englishSettings.confirmations.renderedHistoryMathTitle);
  expect(sectionText('settings/display')).toContain(`from ${UI_SCALE_STEPS[0]}% to ${UI_SCALE_STEPS.at(-1)}%`);
  const history = articleText('history');
  // Stop belongs to running rows, which no workspace sends to History.
  const actions = Object.values(englishHistory.actions).filter(label => label !== englishHistory.actions.stop);
  for (const label of actions) expect(history, label).toContain(label);
  expect(history).toContain(englishHistory.filters.search);
  expect(history).toContain(englishHistory.staleAnswer);
  // No workspace writes History: the only writer has no caller outside the persistence layer.
  const callers = sourceFiles(path.join(ROOT, 'src'))
    .filter(file => !file.includes(path.join('lib', 'app-state')) && readFileSync(file, 'utf8').includes('appendHistoryEntry('));
  expect(callers.map(file => path.relative(ROOT, file)), 'history/notices says no workspace writes History').toEqual([]);
});

it('shows the root styles that the Settings preview and the Guide describe', () => {
  const sample = String.raw`\left(\sqrt{x}\right)^{\frac{1}{3}}`;
  const shown = (symbolicDisplayMode: 'roots' | 'powers' | 'auto', flattenNestedRootsWhenSafe: boolean) =>
    normalizeSymbolicDisplayLatex(sample, { symbolicDisplayMode, flattenNestedRootsWhenSafe });
  expect(source('src/app/shell/SettingsPage.tsx')).toContain(String.raw`'\\left(\\sqrt{x}\\right)^{\\frac{1}{3}}'`);
  expect(getGuideArticle('settings')!.sections.find(s => s.id === 'roots')!.formula).toContain(sample);
  expect(shown('roots', true)).toBe(String.raw`\sqrt[6]{x}`);
  expect(shown('roots', false)).toBe(String.raw`\sqrt[3]{\sqrt{x}}`);
  for (const mode of ['powers', 'auto'] as const) for (const flatten of [true, false]) {
    expect(shown(mode, flatten)).toBe(String.raw`x^{\frac{1}{6}}`);
    expect(normalizeSymbolicDisplayLatex(String.raw`\sqrt{x}`, { symbolicDisplayMode: mode, flattenNestedRootsWhenSafe: flatten }))
      .toBe(String.raw`\sqrt{x}`);
    expect(normalizeSymbolicDisplayLatex(String.raw`\sqrt[3]{x}`, { symbolicDisplayMode: mode, flattenNestedRootsWhenSafe: flatten }))
      .toBe(String.raw`\sqrt[3]{x}`);
  }
});

it('links each Settings category and the History page to a Guide section that exists', () => {
  const page = source('src/app/shell/SettingsPage.tsx');
  for (const [category, { article, section }] of Object.entries(SETTINGS_GUIDE_SECTIONS)) {
    expect(page, category).toContain(`id: '${category}',`);
    expect(getGuideArticle(article)?.sections.some(s => s.id === section), `${article}/${section}`).toBe(true);
  }
  expect(page.match(/^ {6}id: '/gmu)).toHaveLength(Object.keys(SETTINGS_GUIDE_SECTIONS).length);
  expect(page).toContain('<GuideLink {...SETTINGS_GUIDE_SECTIONS[activeCategoryId]}');
  expect(source('src/app/shell/HistoryPage.tsx')).toContain('<GuideLink article="history" />');
});

// GUIDE6 close (owner's decision: fix the data-loss defect and the three small ones). Each check below failed on the
// defect it names in docs/architecture/guide/guide6-audit.md.
it('names the app REZANOVA, not its earlier name, in what Notebook shows and writes (defect 7)', () => {
  const shown = [
    'src/app/shell/NotebookPage.tsx',
    'src/app/shell/notebook/library/useNotebookLibrarySession.ts',
    'src/lib/notebook/persistence/contracts.ts',
    'src/lib/notebook/publication/web.ts',
    'src/lib/notebook/publication/docx.ts',
  ];
  for (const file of shown) expect(source(file), file).not.toMatch(/['"`][^'"`\n]*Calcwiz/u);
  expect(source('src/app/shell/NotebookPage.tsx')).toContain("'Update REZANOVA to open this Notebook'");
  expect(sectionText('library/failures')).toContain('Update REZANOVA to open this Notebook');
});

it('describes History Enabled without the quick history button that no longer exists (defect 5)', () => {
  const page = source('src/app/shell/SettingsPage.tsx');
  expect(page).not.toMatch(/quick history/iu);
  expect(page).toContain('hint="Saved for the History page. No current workspace writes History yet."');
});

it('offers Open in Tool only for a workspace that opens: Equation (defect 6)', async () => {
  const { NOTEBOOK_TOOL_TARGETS, canOpenNotebookToolTarget } = await import('../../app/shell/notebook/tool-targets');
  expect(NOTEBOOK_TOOL_TARGETS.filter(target => target.live).map(target => target.id)).toEqual(['equation']);
  expect(canOpenNotebookToolTarget('calculate')).toBe(false);
  // AppMain opens the workspace menu for Equation and refuses every other target with its rebuilding notice.
  expect(source('src/AppMain.tsx')).toMatch(/if \(target === 'equation'\) \{\s+requestWorkspaceCreateMenu\(\);/u);
  expect(sectionText('write/inspector')).toContain('Calculate is being rebuilt and is marked authoring only.');
});
