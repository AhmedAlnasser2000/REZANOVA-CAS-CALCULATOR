// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle } from '../../../types/calculator';
import { section } from './builders';

export const appArticles: GuideArticle[] = [
  {
    id: 'welcome', domainId: 'start', title: 'Find your way around REZANOVA',
    summary: 'Start in Equation. Open the + menu to add a workspace without replacing the current one.',
    sections: [
      section('tabs', 'Choose a workspace',
        'Use Ctrl+K (Cmd+K on macOS) from anywhere, even inside an expression. Use the arrow keys and Enter to choose a page. Escape dismisses the menu. Choose New Equation tab to solve, New Graph to plot, New Integration for an indefinite integral or New Notebook to keep a document.',
        'Each new computing tab has its own inputs. Switch tabs to compare work. Open the tab actions to rename a computing tab, close it or close others. Read the warning before closing a tab with active work. Tabs are a working space, not an archive.'),
      section('guide', 'Read, try and return',
        'Open Guide Page from +. Search by a task, typed symbol or message. Bookmark an article to keep it on this device. Back retraces links. Home returns to both reading paths. Clear reading data removes your Guide bookmarks and position independently of History.',
        'Copy Input copies mathematical source. For several rows, paste one line into each field. Open in New Tab sets the rows up for you. Choose Solve or Integrate there. A graph begins drawing when opened. Return to the Guide tab to pick up where you left off.'),
      section('availability', 'Unavailable: being rebuilt',
        'Calculate, Table, Matrix, Vector, Trigonometry, Geometry and Statistics cannot be opened yet. Some notation also appears on the keyboard. Use the documentation for the workspace you are actually working in to check what it can evaluate.'),
    ], examples: [], relatedArticleIds: ['keyboard', 'algebra-new-equation', 'graph', 'integrate', 'write', 'history'],
  },
  {
    id: 'keyboard', domainId: 'input', title: 'Type on a phone or keyboard',
    summary: 'Tap the keyboard icon in a math field on a phone. Hold a marked key to find variants.',
    sections: [
      section('touch', 'Where are the extra keys?',
        'Tap in the field to position the cursor. Open the math keyboard with its icon. Start on 123 for digits, fractions, powers and relations. Choose f(x) for functions, abc for letters or αβγ for Greek names. Available keys depend on the workspace.',
        'Hold a key with a corner symbol for more. Slide to the desired variant. If the tip disappears after the first long press, the extra choices still work. Swipe along a long expression to reach the part outside the field.'),
      section('desktop', 'Move through a formula',
        'Fill the highlighted slot in a power or fraction. Use arrow keys to move between slots and back to the main line. To type a term after an exponent, move right out of the superscript first. Check the displayed structure after pasting.',
        'In Equation, Enter solves and Shift+Enter inserts another row. The + Add row button is available on touch screens. Other pages have their own controls. Open Settings with Ctrl+, or the + menu.'),
    ], examples: [], relatedArticleIds: ['notation', 'declarations', 'settings'],
  },
  {
    id: 'notation', domainId: 'input', title: 'Read and enter mathematical notation',
    summary: 'Type in a math field or use a template. Check the rendered grouping before you run the problem.',
    sections: [
      { ...section('grouping', 'What belongs in the denominator?',
        'Type x^2 for a square. In a fraction, place the entire denominator in the lower slot. For a quotient such as 1/(x+1), parentheses keep the sum together. Use a multiplication sign when adjacent letters could suggest a name.',
        'Math input accepts structured notation. LaTeX source such as \\frac{1}{2} represents a fraction and \\sqrt{x} a square root. Copy Input supplies the source of the example. Do not paste prose or a whole document into an expression field.'), keywords:['fraction', 'square root', 'divide', 'exponent', 'parentheses'] },
      section('functions', 'Names, numbers and functions',
        'Use parentheses for a function argument, for example sin(x+1). Compare sin(x)+1, where the addition is outside. In Equation a finite decimal such as 0.5 denotes an exact rational number. Check Names for constants such as e and i and use declarations to remove ambiguity.',
        'In Equation, plain log means natural logarithm. Use the base-10 key for log₁₀. Available names include sin, cos, tan, cot, sec, csc, arcsin, arccos, arctan, sinh, cosh, tanh, exp, ln, lg and lb. Use one argument. A recognized function can still occur in a problem the solver cannot decide.',
        'The Symbols page shows insertion templates and their meanings. A key can be useful for writing in Notebook even when a solver has no method for that input. Graphing can plot a bare expression in x. Equation expects a relation. Integration needs an integral sign and differential.'),
    ], examples: [], relatedArticleIds: ['keyboard', 'declarations', 'equation-families', 'integrate'],
  },
  {
    id: 'offline', domainId: 'start', title: 'Install and work offline',
    summary: 'Visit the web app online first. Check the Offline status under Settings → General before disconnecting.',
    sections: [
      section('install', 'Prepare this device',
        'Open the + menu and choose Install as app where available. Follow the browser prompt or the device instructions. Installation and readiness are separate. Check the cached version and storage status. A device that has never loaded the app needs a connection first.',
        'The manual, diagrams and calculations run locally once the application files are ready. The desktop app runs locally too. External references require a connection.'),
      section('updates', 'Updates and missing data',
        'When an update is ready, preserve your work before reloading. If offline loading fails, reconnect, reopen the app in the same browser profile and recheck the Offline row. Private browsing, denied storage and clearing site data can remove saved material.',
        'An installed app is not a backup. Keep exported copies of important documents and derivations outside the browser. If Guide cannot save bookmarks, you can still read and bookmark during this session.'),
    ], examples: [], relatedArticleIds: ['library', 'derivation', 'history'],
  },
  {
    id: 'write', domainId: 'notebook', title: 'Build a mathematical notebook',
    summary: 'Open New Notebook to put the question, the reasoning and the result in one document.',
    sections: [
      section('structure', 'Start with an outline',
        'Start blank or choose a template. Give the document a title and make a section for each question. Use headings and the outline to return to a section. Keep definitions beside the first expression that uses them.',
        'Type text for the argument and insert a math block for a displayed formula. Use the math field for fractions and powers. Record units, assumptions and the status of any result copied from a solver. Written mathematics alone does not verify a claim.'),
      section('layout', 'Prepare a page',
        'Choose paper size, orientation and margins in page setup. Add a header, footer and page numbers before reviewing page breaks. Insert local images where a diagram clarifies a step. Select an image to resize, crop or rotate it and add a caption. Video is unsupported.',
        'Open in tool can lead to the workspace menu. Keep a copy of the expression to paste. If a destination is being rebuilt, the app shows a notice.'),
    ], examples: [], relatedArticleIds: ['library', 'share', 'notation'],
  },
  {
    id: 'library', domainId: 'notebook', title: 'Save and recover a notebook',
    summary: 'Use the local library for working documents and keep a separate .cwiznb copy for transfer or backup.',
    sections: [
      section('save', 'Before you close a document',
        'Check the save status and the document title in the library. Keep autosave enabled for work in progress. Make a separate package before a large rewrite or a device change. A browser profile and a desktop installation can have different libraries.'),
      section('recover', 'If a page is missing',
        'Check the open document and the library first. Inspect available revisions or a recovery offer before replacing a newer draft. Export the current version before restoring an earlier one. Look in Trash for a deleted notebook and restore it before emptying Trash.',
        'If saving fails, keep the tab open, export a package and check available storage. Reset History cannot restore a notebook.'),
    ], examples: [], relatedArticleIds: ['write', 'share', 'offline'],
  },
  {
    id: 'share', domainId: 'notebook', title: 'Choose an export format',
    summary: 'Open the Notebook file controls and choose the format that fits what the recipient needs to do.',
    sections: [
      section('formats', 'Edit, print or read offline',
        'Use a .cwiznb package to reopen the full notebook in REZANOVA. Try opening your backup before relying on it. Choose PDF for fixed pages and printing, editable DOCX for a word processor, or offline Web for browser reading.',
        'Check equations, captions, page breaks, headers and footers in the exported document. Word processors can reflow pages. Keep the original notebook for subsequent edits.'),
    ], examples: [], relatedArticleIds: ['library', 'write'],
  },
  {
    id: 'history', domainId: 'app', title: 'Where did my result go?',
    summary: 'Equation and Integration restore input drafts. The current computing pages do not add new entries to History.',
    sections: [
      section('drafts', 'Keep work you need',
        'Return to the original tab for a result that is still open. After a restart, look in the restored Equation tabs or reopen New Integration to load its saved problems. Run the draft again to regenerate a result. If you see a restore size warning, export or copy important material before closing.',
        'Record graph expressions, slider values and view settings separately before closing. Use a notebook for a lasting explanation or export an Integration derivation for rechecking.'),
      section('ledger', 'Inspect older entries',
        'Open History Page from +. Search or filter the ledger, then select a row to inspect its input, status and result. Copy available results before deleting individual or selected records. Replaying an old workspace can show an unavailable notice.',
        'Reset History clears entries. Reset Calculator Memory is a separate action. Neither is the way to remove Guide bookmarks.'),
    ], examples: [], relatedArticleIds: ['derivation', 'library', 'settings'],
  },
  {
    id: 'settings', domainId: 'app', title: 'Adjust appearance and defaults',
    summary: 'Open Settings Page from +. Changes affect the app as you make them.',
    sections: [
      section('display', 'Read comfortably',
        'Use Display for Math Size, Result Size and High Contrast. Use UI Scale on desktop or browser zoom on the web. Math Notation switches between Rendered, Plain Text and LaTeX where supported. History has its own notation preference. Large rendered histories may take longer to display.'),
      section('math', 'Choose a representation',
        'In Math, choose output style, approximate digits, numeric notation and scientific format. Compare the previews for powers and roots. Changing the way a value is written does not add precision to an existing numerical estimate.',
        'Check Equation for hidden diagnostic rules and Graphing for plot preferences. Use Notebook for document preferences. Language lists the installed packs. English is currently available.'),
      section('runtime', 'If input stops responding',
        'Preserve important input before restarting the editor under Runtime. Restarting the editor is separate from stopping a computation. Use the running workspace’s Stop button when it offers one. Check Privacy before using reset controls.'),
    ], examples: [], relatedArticleIds: ['history', 'answer', 'offline'],
  },
];
