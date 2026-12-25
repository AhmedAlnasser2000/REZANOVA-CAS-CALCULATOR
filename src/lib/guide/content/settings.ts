// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle } from '../../../types/calculator';
import { section, why } from './builders';

// GUIDE6. Every control named here is checked against its source file in ../guide6.test.ts.
// A control that exists but does nothing yet is described as such (owner decision, 2026-12-19).
export const settingsArticles: GuideArticle[] = [
  {
    id: 'history', domainId: 'app', title: 'Where did my result go?',
    summary: 'Equation and Integration restore input drafts. The current workspaces do not add entries to History, so it holds earlier records only.',
    sections: [
      section('drafts', 'Keep work you need',
        'Return to the original tab for a result that is still open. After a restart, look in the restored Equation tabs or reopen Integration to load its saved problems. Run the draft again to regenerate a result. If you see a restore size warning, export or copy important material before closing.',
        'Record graph expressions, slider values and view settings separately before closing. Use a notebook for a lasting explanation or export an Integration derivation for rechecking.'),
      section('ledger', 'Inspect older entries',
        'Choose History in the menu behind the three lines. Search or filter the ledger, then select a row to inspect its Input, Result, Approx value and Facts. Copy Result copies the result, or the approximate value or the input when there is no result. Delete removes the selected record.',
        'Replay in Current Tab and Open in New Tab are shown, but every stored record comes from a workspace that is being rebuilt. Both answer with that workspace’s name and its rebuilding notice. Reset History in Settings → Privacy clears entries. Reset Calculator Memory is a separate action. Neither is the way to remove Guide bookmarks.'),
      section('filters', 'Search and filter the ledger',
        'Search history matches the workspace name, the input, the result, its title and approximate value, and the detail text of a record. Case is ignored. The workspace chips show All and one chip for each workspace that has records. Date range and the Timeline panel narrow the ledger to one day.',
        'The ledger columns are Workspace, Expression / Input, Result preview, Time and Status. Status reads Exact, Numeric or Stored. The footer shows which rows are displayed out of the rows that match. Settings → Privacy sets History Page Notation for the row previews.'),
      section('select', 'Select and delete records',
        'Click a row to inspect it. The click also ticks that row and clears every other tick. Ctrl-click or Cmd-click toggles one row and keeps the rest. Shift-click replaces the ticks with a range within the current filter. Each row also has a Select entry checkbox. Select visible entries ticks only the rows currently drawn in the scrolling list, roughly a screenful. It does not tick every row that matches the filter.',
        'Ticks survive a change of search, workspace or date. Delete Selected removes only the ticked records that the current filter shows. A ticked record the filter hides stays ticked and is not deleted, and Delete Selected is unavailable while every ticked record is hidden. History offers no undo for a deletion.'),
      { ...section('notices', 'Why History is empty or shorter',
        'No current workspace writes to History. Equation, Graphing, Integration and Notebook keep their own work, as Keep work you need explains. The page therefore shows only records stored by earlier versions.',
        'A one-time notice says that History was cleared when Equation was upgraded. Another gives the number of incompatible History records removed, when stored records use a format this version cannot read. Dismiss closes either notice. The History page can display running jobs, but no workspace sends it any in this version.'),
        messages: ['History was cleared when Equation was upgraded.', 'incompatible History records were removed.',
          'incompatible History record was removed.',
          "This result can't be shown in History yet.", 'Replay this entry to refresh its saved answer.'] },
    ], examples: [], relatedArticleIds: ['derivation', 'library', 'settings'],
  },
  {
    id: 'settings', domainId: 'app', title: 'Adjust appearance and defaults',
    summary: 'Choose Settings in the menu behind the three lines. Changes affect the app as you make them.',
    sections: [
      section('display', 'Read comfortably',
        'Use Display for Math Size, Result Size and High Contrast. Use UI Scale on desktop or browser zoom on the web. Math Notation switches between Rendered, Plain Text and LaTeX where supported. History has its own notation preference. Large rendered histories may take longer to display.',
        'Math Size and Result Size step through 100%, 115%, 130% and 145%. In the desktop app UI Scale is a slider from 80% to 200%. In a browser that row shows the zoom shortcut instead.'),
      section('math', 'Choose a representation',
        'In General choose the output style. In Math choose Approximate digits, Notation and Scientific format. Compare the previews for powers and roots. Changing the way a value is written does not add precision to an existing numerical estimate.',
        'Approximate digits runs from 0 to 20 and starts at 6. Notation is Decimal, Scientific or Auto. Scientific format is ×10^n or e.',
        'Check Equation for hidden diagnostic rules. Graphing holds the numbers on the axes, plain or in multiples of π, the controls of 3D graphs, which Control a 3D graph explains, and GPU rendering and graphics diagnostics. Auto can fall back to CPU rendering. Off uses CPU rendering. The display preference leaves the mathematics unchanged. Use Notebook for document preferences. Language lists the installed packs. English is currently available.'),
      { ...section('runtime', 'If input stops responding',
        'A math field that fails is replaced by a Restart Editor button. Copy any input you can still see, then restart it. Settings has no editor restart of its own. Restarting the editor is separate from stopping a computation. Use the running workspace’s Stop button when it offers one.',
        'The Runtime category holds calculator memory, described under Calculator memory and autosave. Its All engines operational card is fixed text and does not test the engines. Check Privacy before using reset controls.'),
        messages: ['Editor crashed.'] },
      section('general', 'General: output, offline and status',
        'Output Style chooses EXACT, DECIMAL or BOTH. It sets how a new Equation tab starts. An Equation answer keeps its own Exact, Decimal and Both control.',
        'The Offline card reports whether this version is saved on this device, and whether the browser protects your data when disk space runs low. Install and work offline explains each state. The desktop app always works offline.',
        'Three items in General have no effect in this version. History Enabled is saved, but no current workspace writes History. Detailed Facts is saved, but no result view reads it. Runtime Status always reads All engines operational. The pill beside each category summarizes your current choice.'),
      why('roots', 'Power and root style', String.raw`\left(\sqrt{x}\right)^{\frac{1}{3}}=\sqrt[6]{x}=x^{\frac{1}{6}}\quad(x\ge 0)`,
        'Power / Root Style chooses how an exact result is written. Prefer Powers and Auto write the sample as x to the power one sixth, and leave a plain square or cube root as a root. Prefer Roots writes it as a root.',
        'Flatten Nested Roots When Safe acts under Prefer Roots. Switched on, which is how it starts, a root of a root becomes one root, here a sixth root. Switched off, the cube root of the square root stays nested. Preview Input and Preview Output on the page show the same sample.',
        'The forms are equal because the exponents multiply: one half times one third is one sixth. Over the real numbers that needs x ≥ 0, which the inner square root already requires. These settings change how a formula is displayed. They never change a value or the conditions attached to a result.'),
      section('memory', 'Calculator memory and autosave',
        'Save Calculator Memory keeps a snapshot of your settings and History on this device and reloads it at the next start. Notebooks, Equation drafts and Integration problems are saved by their own pages and are not part of it.',
        'Autosave Mode has two choices. After Settled Changes saves one second after the last change, but not more often than every 20 seconds. Every N Seconds saves on the Autosave Interval, which cannot go below 20 seconds. A save is also attempted when the page closes.',
        'Reset Calculator Memory deletes the stored snapshot only. Your current settings and History stay in the running app. They are saved again at your next change, at the next interval or when the page closes. The same switch and reset also appear under Privacy.'),
      section('privacy', 'Privacy and reset',
        'History Page Notation sets how rows on the History page are previewed: Rendered Math, Plain Text or LaTeX. It starts as LaTeX. Choosing Rendered Math asks you to confirm under Rendered History Math May Lag, because rendering many rows can slow a large history.',
        'Reset History empties the History page and the stored records. It does not touch notebooks, drafts, Guide bookmarks or settings. History and calculator memory are stored locally on this device.'),
      section('language', 'Language',
        'Language lists English only. The page notes that Arabic and right-to-left localization remain a later milestone. There are no language packs to install in this version.'),
    ], examples: [], relatedArticleIds: ['history', 'answer', 'offline', 'notebook-settings'],
  },
  {
    id: 'notebook-settings', domainId: 'app', title: 'Notebook preferences',
    summary: 'Open Settings and choose Notebook. Six preferences take effect in this version. The others are saved but not yet applied.',
    sections: [
      section('view', 'How a notebook opens',
        'Default view chooses Print Layout or Draft for newly opened Notebook sessions. It does not change a Notebook tab that is already open. A notebook with more than 5,000 blocks stays in Draft whatever you choose.'),
      section('interface', 'Panels beside the page',
        'Initial Outline opens the left rail Open or Collapsed. Left rail default shows Outline or Objects first. Initial Inspector chooses Auto, Manual, Pinned or Collapsed for Block inspector. Auto opens it for math, academic containers and sections. Collapsed keeps it closed only until you select one of those, and then behaves like Auto. These also apply when a Notebook tab opens.'),
      section('saving', 'Autosave delay and versions',
        'Autosave delay sets how soon after your last edit the notebook saves: 0.5, 0.75, 1.5 or 3 seconds. It starts at 0.75. Periodic versions sets how often a snapshot is added to Version History after a save: every 5, 10, 15 or 30 minutes. It starts at 5.'),
      section('pending', 'Preferences that do not apply yet',
        'The remaining preferences are saved with your settings, but nothing in Notebook reads them in this version. Changing them has no effect on documents, pictures or exports.',
        'Under New Notebooks these are Paper, Orientation, Margins, Page numbers and Different first page. Set those for each document on the Layout tab instead. Under Object Authoring they are New object placement, Floating anchor, Wrap, Reference, Default object width, Text distance, Guides, Grid, Grid step and Advanced Arrange controls.',
        'Under Interface they are Contextual tabs and Status bar detail. Under Saving and History they are Retained versions, Retention window and Large documents. Version History keeps 50 snapshots for 30 days whatever those say. Everything under Images and Export is inactive too: Default image width, Default alignment, Number captions by default, Non-fatal warnings, Default scope and Remember export choices.'),
    ], examples: [], relatedArticleIds: ['settings', 'write', 'library', 'pages'],
  },
];
